use serde::Serialize;

use crate::contract::{CertifiedGapIncrement, Grid, ResearchError, ResolvedRunCard};
use crate::operators_cpu::{
    divergence, gradient, harmonic_positive, interpolate, quartic_divided_difference,
    variable_coefficient,
};

#[derive(Debug, Clone, Serialize)]
pub struct FixedGapStep {
    pub grid: Grid,
    pub dt: f64,
    pub b: Vec<f64>,
    pub q1_old: Vec<f64>,
    pub potential: Vec<f64>,
    pub force: Vec<f64>,
    pub source: Vec<f64>,
    pub material: Material,
    gap: CertifiedGapIncrement,
    connected_card: bool,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Material {
    pub eta0: f64,
    pub eta1: f64,
    pub mobility: f64,
    pub c_gamma: f64,
    pub ell: f64,
    pub delta_rho: f64,
    pub enforce_phase_bounds: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Unknowns {
    pub q1_next: Vec<f64>,
    pub mu_bar_q: Vec<f64>,
    pub pressure: Vec<f64>,
    pub lambda_p: f64,
}

impl Unknowns {
    pub fn pack(&self) -> Result<Vec<f64>, ResearchError> {
        let n = self.q1_next.len();
        if self.mu_bar_q.len() != n || self.pressure.len() != n {
            return Err(ResearchError::new(
                "invalid-packing-v1",
                "unknown blocks differ in length",
            ));
        }
        let mut x = Vec::with_capacity(3 * n + 1);
        x.extend_from_slice(&self.q1_next);
        x.extend_from_slice(&self.mu_bar_q);
        x.extend_from_slice(&self.pressure);
        x.push(self.lambda_p);
        Ok(x)
    }
    pub fn unpack(x: &[f64], n: usize) -> Result<Self, ResearchError> {
        if x.len() != 3 * n + 1 {
            return Err(ResearchError::new(
                "invalid-packing-v1",
                format!("expected {}, got {}", 3 * n + 1, x.len()),
            ));
        }
        Ok(Self {
            q1_next: x[..n].to_vec(),
            mu_bar_q: x[n..2 * n].to_vec(),
            pressure: x[2 * n..3 * n].to_vec(),
            lambda_p: x[3 * n],
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ResidualEvaluation {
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
    pub integrated_face_volume: Vec<f64>,
    pub evidence_authority: &'static str,
}

pub fn prepare_fixed_gap_step_diagnostic(
    grid: Grid,
    dt: f64,
    b_old: Vec<f64>,
    gap: &CertifiedGapIncrement,
    q1_old: Vec<f64>,
    potential: Vec<f64>,
    force: Vec<f64>,
    source: Vec<f64>,
    material: Material,
) -> Result<FixedGapStep, ResearchError> {
    let n = grid.cell_count();
    if !dt.is_finite() || dt <= 0.0 {
        return Err(ResearchError::new(
            "invalid-time-step-v1",
            "dt must be finite and positive",
        ));
    }
    if gap.delta_v().len() != n {
        return Err(ResearchError::new(
            "invalid-field-length-v1",
            "gap increment length mismatch",
        ));
    }
    if gap.delta_v().iter().any(|v| *v != 0.0) {
        return Err(ResearchError::new(
            "unsupported-moving-gap-residual-v1",
            "full Schedule R supports fixed gap only",
        ));
    }
    if b_old.len() != n
        || q1_old.len() != n
        || potential.len() != n
        || source.len() != n
        || force.len() != grid.face_count()
    {
        return Err(ResearchError::new(
            "invalid-field-length-v1",
            "step field length mismatch",
        ));
    }
    if b_old.iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return Err(ResearchError::new(
            "invalid-gap-domain-v1",
            "fixed endpoint gap must be finite and positive",
        ));
    }
    if q1_old
        .iter()
        .chain(potential.iter())
        .chain(source.iter())
        .chain(force.iter())
        .any(|v| !v.is_finite())
    {
        return Err(ResearchError::new(
            "invalid-state-nonfinite-v1",
            "prescribed field is nonfinite",
        ));
    }
    if !material.eta0.is_finite()
        || !material.eta1.is_finite()
        || material.eta0 <= 0.0
        || material.eta1 <= 0.0
        || !material.mobility.is_finite()
        || material.mobility <= 0.0
        || !material.c_gamma.is_finite()
        || !material.ell.is_finite()
        || material.ell <= 0.0
        || !material.delta_rho.is_finite()
    {
        return Err(ResearchError::new(
            "unsupported-material-law-v1",
            "only finite affine viscosity and positive constant mobility are supported",
        ));
    }
    Ok(FixedGapStep {
        grid,
        dt,
        b: b_old,
        q1_old,
        potential,
        force,
        source,
        material,
        gap: gap.clone(),
        connected_card: false,
    })
}

pub fn prepare_fixed_gap_step_from_card(
    card: &ResolvedRunCard,
) -> Result<FixedGapStep, ResearchError> {
    let c = card.card();
    let mut step = prepare_fixed_gap_step_diagnostic(
        card.grid().clone(),
        c.step.dt,
        c.step.b_old.clone(),
        card.gap(),
        c.state.q1_old.clone(),
        c.inputs.potential.clone(),
        c.inputs.force.clone(),
        c.inputs.source.clone(),
        Material {
            eta0: c.inputs.eta0,
            eta1: c.inputs.eta1,
            mobility: c.inputs.mobility,
            c_gamma: c.inputs.c_gamma,
            ell: c.inputs.ell,
            delta_rho: c.inputs.delta_rho,
            enforce_phase_bounds: c.inputs.enforce_phase_bounds,
        },
    )?;
    if step.b.as_slice() != card.endpoint_gap() {
        return Err(ResearchError::new(
            "invalid-gap-endpoint-v1",
            "fixed-gap endpoint is not the resolved card endpoint",
        ));
    }
    step.connected_card = true;
    Ok(step)
}

pub fn assemble_integrated_continuity(
    grid: &Grid,
    gap: &CertifiedGapIncrement,
    dt: f64,
    total_flux: &[f64],
    lambda_p: f64,
) -> Result<Vec<f64>, ResearchError> {
    if gap.delta_v().len() != grid.cell_count() || total_flux.len() != grid.face_count() {
        return Err(ResearchError::new(
            "invalid-field-length-v1",
            "continuity field length mismatch",
        ));
    }
    if !gap.structural_sum_zero() {
        return Err(ResearchError::new(
            "invalid-gap-certificate-v1",
            "dependent-last certificate is not exact",
        ));
    }
    if !dt.is_finite()
        || dt <= 0.0
        || !lambda_p.is_finite()
        || total_flux.iter().any(|v| !v.is_finite())
    {
        return Err(ResearchError::new(
            "invalid-continuity-input-v1",
            "dt, lambda, and flux must be finite and dt positive",
        ));
    }
    let mut integrated = vec![0.0; grid.face_count()];
    for (i, f) in grid.faces().iter().enumerate() {
        integrated[i] = if f.is_interior() {
            dt * f.area() * total_flux[i]
        } else {
            if total_flux[i].to_bits() != 0 {
                return Err(ResearchError::new(
                    "invalid-boundary-flux-v1",
                    "exterior total flux must be positive exact zero",
                ));
            }
            0.0_f64
        };
        if !integrated[i].is_finite() {
            return Err(ResearchError::new(
                "nonfinite-residual-v1",
                "integrated face volume is nonfinite",
            ));
        }
    }
    assemble_integrated_continuity_from_volumes(grid, gap, dt, &integrated, lambda_p)
}

fn assemble_integrated_continuity_from_volumes(
    grid: &Grid,
    gap: &CertifiedGapIncrement,
    dt: f64,
    integrated: &[f64],
    lambda_p: f64,
) -> Result<Vec<f64>, ResearchError> {
    if integrated.len() != grid.face_count() {
        return Err(ResearchError::new(
            "invalid-field-length-v1",
            "integrated face length mismatch",
        ));
    }
    let mut row = gap.delta_v().to_vec();
    for (i, f) in grid.faces().iter().enumerate() {
        let dv = integrated[i];
        if let Some(l) = f.lower() {
            row[l] += dv;
        }
        if let Some(h) = f.higher() {
            row[h] -= dv;
        }
    }
    let border = dt * grid.cell_area() * lambda_p;
    for value in &mut row {
        *value += border;
    }
    if row.iter().any(|v| !v.is_finite()) {
        return Err(ResearchError::new(
            "nonfinite-residual-v1",
            "continuity row is nonfinite",
        ));
    }
    Ok(row)
}

pub fn evaluate_schedule_r(
    step: &FixedGapStep,
    x: &Unknowns,
) -> Result<ResidualEvaluation, ResearchError> {
    let n = step.grid.cell_count();
    if x.q1_next.len() != n || x.mu_bar_q.len() != n || x.pressure.len() != n {
        return Err(ResearchError::new(
            "invalid-packing-v1",
            "unknown block length mismatch",
        ));
    }
    if x.q1_next
        .iter()
        .chain(x.mu_bar_q.iter())
        .chain(x.pressure.iter())
        .chain(std::iter::once(&x.lambda_p))
        .any(|v| !v.is_finite())
    {
        return Err(ResearchError::new(
            "invalid-state-nonfinite-v1",
            "unknown is nonfinite",
        ));
    }
    let mut old_phi = vec![0.0; n];
    let mut next_phi = vec![0.0; n];
    let mut mid_phi = vec![0.0; n];
    let mut eta = vec![0.0; n];
    let mut permeability = vec![0.0; n];
    let mut beta = vec![0.0; n];
    for i in 0..n {
        old_phi[i] = step.q1_old[i] / step.b[i];
        next_phi[i] = x.q1_next[i] / step.b[i];
        if step.material.enforce_phase_bounds && (next_phi[i] < 0.0 || next_phi[i] > 1.0) {
            return Err(ResearchError::new(
                "invalid-phase-domain-v1",
                format!("phase bound at cell {i}"),
            ));
        }
        mid_phi[i] = 0.5 * (old_phi[i] + next_phi[i]);
        eta[i] = step.material.eta0 + (step.material.eta1 - step.material.eta0) * mid_phi[i];
        if !eta[i].is_finite() || eta[i] <= 0.0 {
            return Err(ResearchError::new(
                "invalid-coefficient-domain-v1",
                format!("viscosity at cell {i}"),
            ));
        }
        permeability[i] = step.b[i].powi(3) / (12.0 * eta[i]);
        beta[i] = step.b[i] * step.material.mobility;
    }
    let k_face = harmonic_positive(&step.grid, &permeability)?;
    let beta_face = harmonic_positive(&step.grid, &beta)?;
    let face_phi = interpolate(&step.grid, &mid_phi)?;
    let gp = gradient(&step.grid, &x.pressure)?;
    let gm = gradient(&step.grid, &x.mu_bar_q)?;
    let mut total_flux = vec![0.0; step.grid.face_count()];
    let mut diffusive_flux = vec![0.0; step.grid.face_count()];
    let mut phase_flux = vec![0.0; step.grid.face_count()];
    let mut integrated = vec![0.0; step.grid.face_count()];
    for i in step.grid.interior_face_indices() {
        total_flux[i] = -k_face[i] * (gp[i] + face_phi[i] * gm[i] - step.force[i]);
        diffusive_flux[i] = -beta_face[i] * gm[i];
        phase_flux[i] = face_phi[i] * total_flux[i] + diffusive_flux[i];
        integrated[i] = step.dt * step.grid.faces()[i].area() * total_flux[i];
    }
    let ib = interpolate(&step.grid, &step.b)?;
    let gmid = gradient(&step.grid, &mid_phi)?;
    let mut weighted = vec![0.0; step.grid.face_count()];
    for i in step.grid.interior_face_indices() {
        weighted[i] = ib[i] * gmid[i];
    }
    let cap_div = divergence(&step.grid, &weighted)?;
    let mut r_mu = vec![0.0; n];
    for i in 0..n {
        let exact = step.material.c_gamma
            * (quartic_divided_difference(old_phi[i], next_phi[i]) / step.material.ell
                - step.material.ell * cap_div[i] / step.b[i])
            + step.material.delta_rho * step.potential[i];
        r_mu[i] = x.mu_bar_q[i] - exact;
    }
    let phase_div = divergence(&step.grid, &phase_flux)?;
    let mut r_phase = vec![0.0; n];
    for i in 0..n {
        r_phase[i] = (x.q1_next[i] - step.q1_old[i]) / step.dt + phase_div[i] - step.source[i];
    }
    let r_cont = assemble_integrated_continuity_from_volumes(
        &step.grid,
        &step.gap,
        step.dt,
        &integrated,
        x.lambda_p,
    )?;
    let mut r_gauge = 0.0;
    for &p in &x.pressure {
        r_gauge += step.grid.cell_area() * p;
    }
    let mut raw = Vec::with_capacity(3 * n + 1);
    raw.extend_from_slice(&r_mu);
    raw.extend_from_slice(&r_phase);
    raw.extend_from_slice(&r_cont);
    raw.push(r_gauge);
    if raw.iter().any(|v| !v.is_finite()) {
        return Err(ResearchError::new(
            "nonfinite-residual-v1",
            "Schedule R residual is nonfinite",
        ));
    }
    Ok(ResidualEvaluation {
        raw,
        r_mu,
        r_phase,
        r_cont,
        r_gauge,
        total_flux,
        diffusive_flux,
        phase_flux,
        permeability_face: k_face,
        mobility_face: beta_face,
        face_phase: face_phi,
        pressure_gradient: gp,
        chemical_gradient: gm,
        integrated_face_volume: integrated,
        evidence_authority: if step.connected_card {
            "resolved-run-card-authoritative"
        } else {
            "diagnostic-non-authoritative"
        },
    })
}

pub fn elliptic_action(
    step: &FixedGapStep,
    coefficient: &[f64],
    field: &[f64],
) -> Result<Vec<f64>, ResearchError> {
    variable_coefficient(&step.grid, coefficient, field)
}
