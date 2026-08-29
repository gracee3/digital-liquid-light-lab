use serde::Serialize;

use crate::contract::{CertifiedGapIncrement, Grid, ResearchError, ResolvedRunCard};
use crate::gap_cpu::{AdmittedGapHistory, compile_gap_history};
use crate::operators_cpu::{
    divergence, gradient, harmonic_positive, interpolate, interpolation_adjoint, quartic_w,
};
use crate::quadrature_cpu::{AvfQuadrature, integrate_avf};
use crate::residual_cpu::{
    Material, ResidualEvaluation, Unknowns, evaluate_schedule_r, prepare_fixed_gap_step_diagnostic,
};

pub const MOVING_RESIDUAL_ID: &str = "h-moving-schedule-r-residual-v1";

#[derive(Debug, Clone, Serialize)]
pub struct MovingGapStep {
    pub grid: Grid,
    pub dt: f64,
    pub b_old: Vec<f64>,
    pub b_next: Vec<f64>,
    pub q1_old: Vec<f64>,
    pub potential: Vec<f64>,
    pub force: Vec<f64>,
    pub source: Vec<f64>,
    pub material: MovingMaterial,
    history: AdmittedGapHistory,
}

impl MovingGapStep {
    pub fn history(&self) -> &AdmittedGapHistory {
        &self.history
    }

    pub fn certified_line_gap(&self, theta: f64) -> Result<Vec<f64>, ResearchError> {
        if !theta.is_finite() || !(0.0..=1.0).contains(&theta) {
            return Err(ResearchError::new(
                "invalid-quadrature-node-v1",
                "line parameter is outside [0,1]",
            ));
        }
        let gap = self
            .b_old
            .iter()
            .zip(self.history.delta_b())
            .map(|(old, increment)| old + theta * increment)
            .collect::<Vec<_>>();
        if gap.iter().any(|value| !value.is_finite() || *value <= 0.0) {
            return Err(ResearchError::new(
                "invalid-gap-domain-v1",
                "certified line gap is nonfinite or nonpositive",
            ));
        }
        Ok(gap)
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct MovingMaterial {
    pub eta0: f64,
    pub eta1: f64,
    pub mobility: f64,
    pub c_gamma: f64,
    pub ell: f64,
    pub delta_rho: f64,
    pub rho0: f64,
    pub enforce_phase_bounds: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct IntegratedFaceVolume {
    values: Vec<f64>,
    pub boundary_positive_zero: bool,
    pub shared_face_cancellation_exact: bool,
}

impl IntegratedFaceVolume {
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    pub fn from_total_flux(
        grid: &Grid,
        dt: f64,
        total_flux: &[f64],
    ) -> Result<Self, ResearchError> {
        if total_flux.len() != grid.face_count()
            || !dt.is_finite()
            || dt <= 0.0
            || total_flux.iter().any(|value| !value.is_finite())
        {
            return Err(ResearchError::new(
                "invalid-continuity-input-v1",
                "integrated face-volume inputs are invalid",
            ));
        }
        let mut values = vec![0.0; grid.face_count()];
        for (face_index, face) in grid.faces().iter().enumerate() {
            values[face_index] = if face.is_interior() {
                dt * face.area() * total_flux[face_index]
            } else {
                if total_flux[face_index].to_bits() != 0 {
                    return Err(ResearchError::new(
                        "invalid-boundary-flux-v1",
                        "exterior total flux must be positive exact zero",
                    ));
                }
                0.0
            };
            if !values[face_index].is_finite() {
                return Err(ResearchError::new(
                    "nonfinite-residual-v1",
                    "integrated face volume is nonfinite",
                ));
            }
        }
        let boundary_positive_zero = grid.faces().iter().enumerate().all(|(index, face)| {
            face.is_interior() || values[index].to_bits() == 0.0_f64.to_bits()
        });
        let shared_face_cancellation_exact = grid
            .interior_face_indices()
            .all(|index| (values[index] + -values[index]).to_bits() == 0.0_f64.to_bits());
        Ok(Self {
            values,
            boundary_positive_zero,
            shared_face_cancellation_exact,
        })
    }

    pub fn scatter_certified(
        &self,
        grid: &Grid,
        gap: &CertifiedGapIncrement,
        dt: f64,
        lambda_p: f64,
    ) -> Result<Vec<f64>, ResearchError> {
        let delta_v = gap.delta_v();
        if delta_v.len() != grid.cell_count() || !lambda_p.is_finite() {
            return Err(ResearchError::new(
                "invalid-continuity-input-v1",
                "continuity scatter inputs are invalid",
            ));
        }
        let mut row = delta_v.to_vec();
        for (index, face) in grid.faces().iter().enumerate() {
            let value = self.values[index];
            if let Some(lower) = face.lower() {
                row[lower] += value;
            }
            if let Some(higher) = face.higher() {
                row[higher] -= value;
            }
        }
        let border = dt * grid.cell_area() * lambda_p;
        for value in &mut row {
            *value += border;
        }
        if row.iter().any(|value| !value.is_finite()) {
            return Err(ResearchError::new(
                "nonfinite-residual-v1",
                "continuity scatter produced a nonfinite row",
            ));
        }
        Ok(row)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct MovingResidualEvaluation {
    pub contract_id: &'static str,
    pub raw: Vec<f64>,
    pub r_mu: Vec<f64>,
    pub r_phase: Vec<f64>,
    pub r_cont: Vec<f64>,
    pub r_gauge: f64,
    pub total_flux: Vec<f64>,
    pub diffusive_flux: Vec<f64>,
    pub phase_flux: Vec<f64>,
    pub permeability_face: Vec<f64>,
    pub mobility_face: Vec<f64>,
    pub face_phase: Vec<f64>,
    pub pressure_gradient: Vec<f64>,
    pub chemical_gradient: Vec<f64>,
    pub integrated_face_volume: IntegratedFaceVolume,
    pub mu_average: Vec<f64>,
    pub chi_average: Vec<f64>,
    pub quadrature: Option<AvfQuadrature>,
    pub evidence_authority: &'static str,
}

pub fn prepare_moving_gap_step_from_card(
    card: &ResolvedRunCard,
) -> Result<MovingGapStep, ResearchError> {
    let history = compile_gap_history(card)?;
    let c = card.card();
    if !c.inputs.eta0.is_finite()
        || !c.inputs.eta1.is_finite()
        || c.inputs.eta0 <= 0.0
        || c.inputs.eta1 <= 0.0
        || !c.inputs.mobility.is_finite()
        || c.inputs.mobility <= 0.0
        || !c.inputs.c_gamma.is_finite()
        || c.inputs.c_gamma < 0.0
        || !c.inputs.ell.is_finite()
        || c.inputs.ell <= 0.0
        || !c.inputs.delta_rho.is_finite()
        || !c.inputs.rho0.is_finite()
    {
        return Err(ResearchError::new(
            "unsupported-material-law-v1",
            "moving Schedule R requires finite material data and positive viscosity, mobility, and ell",
        ));
    }
    if history.endpoint() != card.endpoint_gap() {
        return Err(ResearchError::new(
            "invalid-gap-endpoint-v1",
            "compiled moving endpoint differs from the resolved endpoint",
        ));
    }
    Ok(MovingGapStep {
        grid: card.grid().clone(),
        dt: c.step.dt,
        b_old: c.step.b_old.clone(),
        b_next: card.endpoint_gap().to_vec(),
        q1_old: c.state.q1_old.clone(),
        potential: c.inputs.potential.clone(),
        force: c.inputs.force.clone(),
        source: c.inputs.source.clone(),
        material: MovingMaterial {
            eta0: c.inputs.eta0,
            eta1: c.inputs.eta1,
            mobility: c.inputs.mobility,
            c_gamma: c.inputs.c_gamma,
            ell: c.inputs.ell,
            delta_rho: c.inputs.delta_rho,
            rho0: c.inputs.rho0,
            enforce_phase_bounds: c.inputs.enforce_phase_bounds,
        },
        history,
    })
}

pub fn evaluate_schedule_r_moving(
    step: &MovingGapStep,
    unknowns: &Unknowns,
    panels: usize,
) -> Result<MovingResidualEvaluation, ResearchError> {
    let n = step.grid.cell_count();
    validate_unknowns(unknowns, n)?;
    if step.history.is_fixed() {
        return evaluate_fixed_reduction(step, unknowns);
    }

    let mut old_phi = vec![0.0; n];
    let mut next_phi = vec![0.0; n];
    let mut mid_phi = vec![0.0; n];
    let mut mid_gap = vec![0.0; n];
    let mut permeability = vec![0.0; n];
    let mut beta = vec![0.0; n];
    for cell in 0..n {
        old_phi[cell] = step.q1_old[cell] / step.b_old[cell];
        next_phi[cell] = unknowns.q1_next[cell] / step.b_next[cell];
        if step.material.enforce_phase_bounds
            && (!(0.0..=1.0).contains(&old_phi[cell]) || !(0.0..=1.0).contains(&next_phi[cell]))
        {
            return Err(ResearchError::new(
                "invalid-phase-domain-v1",
                format!("phase bound at cell {cell}"),
            ));
        }
        mid_phi[cell] = 0.5 * (old_phi[cell] + next_phi[cell]);
        mid_gap[cell] = 0.5 * (step.b_old[cell] + step.b_next[cell]);
        let eta = step.material.eta0 + (step.material.eta1 - step.material.eta0) * mid_phi[cell];
        if !eta.is_finite() || eta <= 0.0 {
            return Err(ResearchError::new(
                "invalid-coefficient-domain-v1",
                format!("viscosity at cell {cell}"),
            ));
        }
        permeability[cell] = mid_gap[cell].powi(3) / (12.0 * eta);
        beta[cell] = mid_gap[cell] * step.material.mobility;
    }
    let permeability_face = harmonic_positive(&step.grid, &permeability)?;
    let mobility_face = harmonic_positive(&step.grid, &beta)?;
    let face_phase = interpolate(&step.grid, &mid_phi)?;
    let pressure_gradient = gradient(&step.grid, &unknowns.pressure)?;
    let chemical_gradient = gradient(&step.grid, &unknowns.mu_bar_q)?;
    let mut total_flux = vec![0.0; step.grid.face_count()];
    let mut diffusive_flux = vec![0.0; step.grid.face_count()];
    let mut phase_flux = vec![0.0; step.grid.face_count()];
    for face in step.grid.interior_face_indices() {
        total_flux[face] = -permeability_face[face]
            * (pressure_gradient[face] + face_phase[face] * chemical_gradient[face]
                - step.force[face]);
        diffusive_flux[face] = -mobility_face[face] * chemical_gradient[face];
        phase_flux[face] = face_phase[face] * total_flux[face] + diffusive_flux[face];
    }
    let integrated_face_volume =
        IntegratedFaceVolume::from_total_flux(&step.grid, step.dt, &total_flux)?;
    let r_cont = integrated_face_volume.scatter_certified(
        &step.grid,
        step.history.gap(),
        step.dt,
        unknowns.lambda_p,
    )?;
    let phase_divergence = divergence(&step.grid, &phase_flux)?;
    let r_phase = (0..n)
        .map(|cell| {
            (unknowns.q1_next[cell] - step.q1_old[cell]) / step.dt + phase_divergence[cell]
                - step.source[cell]
        })
        .collect::<Vec<_>>();
    let quadrature = integrate_avf(panels, n, |theta| {
        evaluate_variations_at_theta(step, &unknowns.q1_next, theta)
    })?;
    let r_mu = unknowns
        .mu_bar_q
        .iter()
        .zip(&quadrature.mu)
        .map(|(unknown, derivative)| unknown - derivative)
        .collect::<Vec<_>>();
    let r_gauge = unknowns
        .pressure
        .iter()
        .map(|pressure| step.grid.cell_area() * pressure)
        .sum::<f64>();
    let mut raw = Vec::with_capacity(3 * n + 1);
    raw.extend_from_slice(&r_mu);
    raw.extend_from_slice(&r_phase);
    raw.extend_from_slice(&r_cont);
    raw.push(r_gauge);
    if raw.iter().any(|value| !value.is_finite()) {
        return Err(ResearchError::new(
            "nonfinite-residual-v1",
            "moving Schedule R residual is nonfinite",
        ));
    }
    Ok(MovingResidualEvaluation {
        contract_id: MOVING_RESIDUAL_ID,
        raw,
        r_mu,
        r_phase,
        r_cont,
        r_gauge,
        total_flux,
        diffusive_flux,
        phase_flux,
        permeability_face,
        mobility_face,
        face_phase,
        pressure_gradient,
        chemical_gradient,
        integrated_face_volume,
        mu_average: quadrature.mu.clone(),
        chi_average: quadrature.chi.clone(),
        quadrature: Some(quadrature),
        evidence_authority: "resolved-run-card-authoritative",
    })
}

pub fn evaluate_variations_at_theta(
    step: &MovingGapStep,
    q1_next: &[f64],
    theta: f64,
) -> Result<(Vec<f64>, Vec<f64>), ResearchError> {
    if !theta.is_finite() || !(0.0..=1.0).contains(&theta) {
        return Err(ResearchError::new(
            "invalid-quadrature-node-v1",
            "line parameter is outside [0,1]",
        ));
    }
    let n = step.grid.cell_count();
    let gap = step.certified_line_gap(theta)?;
    let mut phi = vec![0.0; n];
    for cell in 0..n {
        let q = step.q1_old[cell] + theta * (q1_next[cell] - step.q1_old[cell]);
        if !gap[cell].is_finite() || gap[cell] <= 0.0 || !q.is_finite() {
            return Err(ResearchError::new(
                "invalid-gap-domain-v1",
                format!("invalid line state at cell {cell}"),
            ));
        }
        phi[cell] = q / gap[cell];
        if !phi[cell].is_finite()
            || (step.material.enforce_phase_bounds && !(0.0..=1.0).contains(&phi[cell]))
        {
            return Err(ResearchError::new(
                "invalid-phase-domain-v1",
                format!("invalid line phase at cell {cell}"),
            ));
        }
    }
    let interpolated_gap = interpolate(&step.grid, &gap)?;
    let phase_gradient = gradient(&step.grid, &phi)?;
    let mut weighted_gradient = vec![0.0; step.grid.face_count()];
    let mut gradient_squared = vec![0.0; step.grid.face_count()];
    for face in step.grid.interior_face_indices() {
        weighted_gradient[face] = interpolated_gap[face] * phase_gradient[face];
        gradient_squared[face] = phase_gradient[face] * phase_gradient[face];
    }
    let capillary_divergence = divergence(&step.grid, &weighted_gradient)?;
    let squared_gradient_adjoint = interpolation_adjoint(&step.grid, &gradient_squared)?;
    let mut mu = vec![0.0; n];
    let mut chi = vec![0.0; n];
    for cell in 0..n {
        let value = phi[cell];
        let w = quartic_w(value);
        let w_prime = 2.0 * value * (1.0 - value) * (1.0 - 2.0 * value);
        mu[cell] = step.material.c_gamma
            * (w_prime / step.material.ell
                - step.material.ell * capillary_divergence[cell] / gap[cell])
            + step.material.delta_rho * step.potential[cell];
        chi[cell] = step.material.c_gamma
            * ((w - value * w_prime) / step.material.ell
                + step.material.ell * value * capillary_divergence[cell] / gap[cell]
                + 0.5 * step.material.ell * squared_gradient_adjoint[cell])
            + step.material.rho0 * step.potential[cell];
    }
    if mu.iter().chain(&chi).any(|value| !value.is_finite()) {
        return Err(ResearchError::new(
            "quadrature-integrand-nonfinite-v1",
            "moving variation is nonfinite",
        ));
    }
    Ok((mu, chi))
}

fn evaluate_fixed_reduction(
    step: &MovingGapStep,
    unknowns: &Unknowns,
) -> Result<MovingResidualEvaluation, ResearchError> {
    let fixed = prepare_fixed_gap_step_diagnostic(
        step.grid.clone(),
        step.dt,
        step.b_old.clone(),
        step.history.gap(),
        step.q1_old.clone(),
        step.potential.clone(),
        step.force.clone(),
        step.source.clone(),
        Material {
            eta0: step.material.eta0,
            eta1: step.material.eta1,
            mobility: step.material.mobility,
            c_gamma: step.material.c_gamma,
            ell: step.material.ell,
            delta_rho: step.material.delta_rho,
            enforce_phase_bounds: step.material.enforce_phase_bounds,
        },
    )?;
    let residual: ResidualEvaluation = evaluate_schedule_r(&fixed, unknowns)?;
    let (_, chi_average) = evaluate_variations_at_theta(step, &unknowns.q1_next, 0.5)?;
    let integrated_face_volume =
        IntegratedFaceVolume::from_total_flux(&step.grid, step.dt, &residual.total_flux)?;
    let mu_average = unknowns
        .mu_bar_q
        .iter()
        .zip(&residual.r_mu)
        .map(|(unknown, residual)| unknown - residual)
        .collect();
    Ok(MovingResidualEvaluation {
        contract_id: MOVING_RESIDUAL_ID,
        raw: residual.raw,
        r_mu: residual.r_mu,
        r_phase: residual.r_phase,
        r_cont: residual.r_cont,
        r_gauge: residual.r_gauge,
        total_flux: residual.total_flux,
        diffusive_flux: residual.diffusive_flux,
        phase_flux: residual.phase_flux,
        permeability_face: residual.permeability_face,
        mobility_face: residual.mobility_face,
        face_phase: residual.face_phase,
        pressure_gradient: residual.pressure_gradient,
        chemical_gradient: residual.chemical_gradient,
        integrated_face_volume,
        mu_average,
        chi_average,
        quadrature: None,
        evidence_authority: "resolved-run-card-authoritative-fixed-gap-reduction",
    })
}

fn validate_unknowns(unknowns: &Unknowns, n: usize) -> Result<(), ResearchError> {
    if unknowns.q1_next.len() != n || unknowns.mu_bar_q.len() != n || unknowns.pressure.len() != n {
        return Err(ResearchError::new(
            "invalid-packing-v1",
            "moving unknown block length mismatch",
        ));
    }
    if unknowns
        .q1_next
        .iter()
        .chain(&unknowns.mu_bar_q)
        .chain(&unknowns.pressure)
        .chain(std::iter::once(&unknowns.lambda_p))
        .any(|value| !value.is_finite())
    {
        return Err(ResearchError::new(
            "invalid-state-nonfinite-v1",
            "moving unknown is nonfinite",
        ));
    }
    Ok(())
}
