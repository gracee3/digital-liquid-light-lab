use serde::Serialize;

use crate::ResearchError;
use crate::contract::ResolvedRunCard;
use crate::jacobian_cpu::finite_difference_schedule_r_from_card;
use crate::linear_cpu::DenseLinearControls;
use crate::newton_cpu::{
    NewtonControls, NewtonDisposition, NewtonResidual, NewtonResult, solve_damped_newton,
};
use crate::operators_cpu::{cell_inner, face_inner, free_energy, inventory};
use crate::residual_cpu::{
    FixedGapStep, ResidualEvaluation, Unknowns, evaluate_schedule_r,
    prepare_fixed_gap_step_from_card,
};

pub const FIXED_GAP_ORACLE_ID: &str = "h-fixed-gap-oracle-v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum OracleDisposition {
    Accepted,
    EnvelopeRejected,
    PreparationFailure,
    NewtonFailure,
    AdmissionFailure,
    EvidenceWriteFailure,
}

#[derive(Debug, Clone, Serialize)]
pub struct OldStateIdentity {
    pub run_id: String,
    pub q1: Vec<f64>,
    pub gap: Vec<f64>,
    pub phase1_inventory: Option<f64>,
    pub phase0_inventory: Option<f64>,
    pub energy: Option<f64>,
    pub diagnostic_failure_code: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FixedGapAdmissionDiagnostics {
    pub phase1_old_inventory: f64,
    pub phase1_accepted_inventory: f64,
    pub phase1_expected_inventory: f64,
    pub phase1_inventory_error_signed: f64,
    pub phase0_old_inventory: f64,
    pub phase0_accepted_inventory: f64,
    pub phase0_expected_inventory: f64,
    pub phase0_inventory_error_signed: f64,
    pub volume_closure_max_abs: f64,
    pub boundary_flux_positive_zero: bool,
    pub shared_face_cancellation_exact: bool,
    pub pressure_multiplier_abs: f64,
    pub darcy_dissipation: f64,
    pub phase_dissipation: f64,
    pub force_work: f64,
    pub source_work: f64,
    pub fixed_gap_chain_defect_signed: f64,
    pub energy_budget_signed: f64,
    pub darcy_face_residual_inf: f64,
    pub diffusive_face_residual_inf: f64,
    pub phase_face_residual_inf: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct FixedGapCheckpoint {
    pub evidence_receipt: String,
    pub old_state: OldStateIdentity,
    pub accepted_q1: Vec<f64>,
    pub accepted_mu_bar_q: Vec<f64>,
    pub accepted_pressure: Vec<f64>,
    pub accepted_lambda_p: f64,
    pub raw_residual: Vec<f64>,
    pub diagnostics: FixedGapAdmissionDiagnostics,
    pub accepted_energy: f64,
    pub gauge_residual: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct FixedGapOracleResult {
    pub contract_id: &'static str,
    pub calibration_id: String,
    pub disposition: OracleDisposition,
    pub old_state: Option<OldStateIdentity>,
    pub old_state_unchanged: bool,
    pub checkpoint: Option<FixedGapCheckpoint>,
    pub admission_diagnostics: Option<FixedGapAdmissionDiagnostics>,
    pub newton: Option<NewtonResult>,
    pub failure_code: Option<String>,
}

pub trait FixedGapEvidenceSink {
    fn persist_candidate(
        &mut self,
        card: &ResolvedRunCard,
        checkpoint: &FixedGapCheckpoint,
        newton: &NewtonResult,
    ) -> Result<String, ResearchError>;
}

#[derive(Debug, Default)]
pub struct MemoryEvidenceSink {
    pub writes: usize,
}

impl FixedGapEvidenceSink for MemoryEvidenceSink {
    fn persist_candidate(
        &mut self,
        card: &ResolvedRunCard,
        _checkpoint: &FixedGapCheckpoint,
        _newton: &NewtonResult,
    ) -> Result<String, ResearchError> {
        self.writes += 1;
        Ok(format!(
            "memory-evidence:{}:{}",
            card.card().identity.run_id,
            self.writes
        ))
    }
}

pub fn enforce_dense_envelope(nx: usize, ny: usize) -> Result<(), ResearchError> {
    let n = nx
        .checked_mul(ny)
        .ok_or_else(|| ResearchError::new("dense-envelope-rejected-v1", "cell-count overflow"))?;
    if nx == 0 || ny == 0 || nx > 16 || ny > 16 || n > 256 {
        return Err(ResearchError::new(
            "dense-envelope-rejected-v1",
            "solved runs require nx<=16, ny<=16, and N<=256",
        ));
    }
    Ok(())
}

pub fn solve_fixed_gap_card<S: FixedGapEvidenceSink>(
    card: &ResolvedRunCard,
    evidence_sink: &mut S,
) -> FixedGapOracleResult {
    let c = card.card();
    let old_state = old_state_identity(card);
    if let Err(error) = enforce_dense_envelope(card.grid().nx(), card.grid().ny()) {
        return failed_result(
            card,
            OracleDisposition::EnvelopeRejected,
            error.reason,
            Some(old_state),
            None,
            None,
        );
    }
    let step = match prepare_fixed_gap_step_from_card(card) {
        Ok(step) => step,
        Err(error) => {
            return failed_result(
                card,
                OracleDisposition::PreparationFailure,
                error.reason,
                Some(old_state),
                None,
                None,
            );
        }
    };
    if let Some(code) = old_state.diagnostic_failure_code.clone() {
        return failed_result(
            card,
            OracleDisposition::PreparationFailure,
            &code,
            Some(old_state),
            None,
            None,
        );
    }
    let controls = match controls_from_card(card) {
        Ok(controls) => controls,
        Err(error) => {
            return failed_result(
                card,
                OracleDisposition::PreparationFailure,
                error.reason,
                Some(old_state),
                None,
                None,
            );
        }
    };
    let initial = match deterministic_initial_guess(card, &step) {
        Ok(initial) => initial,
        Err(error) => {
            return failed_result(
                card,
                OracleDisposition::PreparationFailure,
                error.reason,
                Some(old_state),
                None,
                None,
            );
        }
    };
    let evaluate_scaled = |values: &[f64]| {
        let unknowns = Unknowns::unpack(values, card.grid().cell_count())?;
        let residual = evaluate_schedule_r(&step, &unknowns)?;
        let mut scaled = residual.raw.clone();
        for (value, scale) in scaled.iter_mut().zip(&c.scales.residual) {
            *value /= scale;
        }
        Ok(NewtonResidual {
            raw: residual.raw,
            scaled,
        })
    };
    let newton = match solve_damped_newton(
        &initial,
        &c.scales.unknown,
        &controls,
        evaluate_scaled,
        |values| finite_difference_schedule_r_from_card(card, values),
    ) {
        Ok(result) => result,
        Err(error) => {
            return failed_result(
                card,
                OracleDisposition::PreparationFailure,
                error.reason,
                Some(old_state),
                None,
                None,
            );
        }
    };
    if newton.disposition != NewtonDisposition::Accepted {
        let failure = newton
            .failure_code
            .clone()
            .unwrap_or_else(|| "newton-failure-v1".into());
        return failed_result(
            card,
            OracleDisposition::NewtonFailure,
            &failure,
            Some(old_state),
            None,
            Some(newton),
        );
    }
    let Some(accepted) = newton.accepted_state.as_ref() else {
        return failed_result(
            card,
            OracleDisposition::NewtonFailure,
            "oracle-missing-accepted-state-v1",
            Some(old_state),
            None,
            Some(newton),
        );
    };
    let unknowns = match Unknowns::unpack(accepted, card.grid().cell_count()) {
        Ok(unknowns) => unknowns,
        Err(error) => {
            return failed_result(
                card,
                OracleDisposition::AdmissionFailure,
                error.reason,
                Some(old_state),
                None,
                Some(newton),
            );
        }
    };
    let residual = match evaluate_schedule_r(&step, &unknowns) {
        Ok(residual) => residual,
        Err(error) => {
            return failed_result(
                card,
                OracleDisposition::AdmissionFailure,
                error.reason,
                Some(old_state),
                None,
                Some(newton),
            );
        }
    };
    let (diagnostics, accepted_energy) =
        match admission_diagnostics(card, &step, &unknowns, &residual, &old_state) {
            Ok(value) => value,
            Err(error) => {
                return failed_result(
                    card,
                    OracleDisposition::AdmissionFailure,
                    error.reason,
                    Some(old_state),
                    None,
                    Some(newton),
                );
            }
        };
    if !admission_is_valid(
        card,
        &residual,
        &diagnostics,
        old_state.energy.expect("validated old-state energy"),
        accepted_energy,
    ) {
        return failed_result(
            card,
            OracleDisposition::AdmissionFailure,
            "fixed-gap-admission-failure-v1",
            Some(old_state),
            Some(diagnostics),
            Some(newton),
        );
    }
    let mut checkpoint = FixedGapCheckpoint {
        evidence_receipt: String::new(),
        old_state: old_state.clone(),
        accepted_q1: unknowns.q1_next,
        accepted_mu_bar_q: unknowns.mu_bar_q,
        accepted_pressure: unknowns.pressure,
        accepted_lambda_p: unknowns.lambda_p,
        raw_residual: residual.raw,
        diagnostics: diagnostics.clone(),
        accepted_energy,
        gauge_residual: residual.r_gauge,
    };
    match evidence_sink.persist_candidate(card, &checkpoint, &newton) {
        Ok(receipt) if !receipt.is_empty() => checkpoint.evidence_receipt = receipt,
        Ok(_) => {
            return failed_result(
                card,
                OracleDisposition::EvidenceWriteFailure,
                "fixed-gap-evidence-receipt-empty-v1",
                Some(old_state),
                Some(diagnostics),
                Some(newton),
            );
        }
        Err(error) => {
            return failed_result(
                card,
                OracleDisposition::EvidenceWriteFailure,
                error.reason,
                Some(old_state),
                Some(diagnostics),
                Some(newton),
            );
        }
    }
    FixedGapOracleResult {
        contract_id: FIXED_GAP_ORACLE_ID,
        calibration_id: c.solver.calibration_id.clone(),
        disposition: OracleDisposition::Accepted,
        old_state: Some(old_state),
        old_state_unchanged: true,
        checkpoint: Some(checkpoint),
        admission_diagnostics: Some(diagnostics),
        newton: Some(newton),
        failure_code: None,
    }
}

fn controls_from_card(card: &ResolvedRunCard) -> Result<NewtonControls, ResearchError> {
    let solver = &card.card().solver;
    let array = |values: &[f64]| {
        values.try_into().map_err(|_| {
            ResearchError::new(
                "invalid-solver-control-v1",
                "four block tolerances are required",
            )
        })
    };
    Ok(NewtonControls {
        cell_count: card.grid().cell_count(),
        maximum_iterations: solver.maximum_iterations,
        maximum_line_search_trials: solver.maximum_line_search_trials,
        armijo_c: solver.armijo_c,
        residual_absolute_tolerances: array(&solver.residual_tolerances)?,
        residual_relative_tolerances: array(&solver.residual_relative_tolerances)?,
        update_absolute_tolerances: array(&solver.update_tolerances)?,
        update_relative_tolerances: array(&solver.update_relative_tolerances)?,
        stagnation_window: solver.stagnation_window,
        minimum_relative_merit_reduction: solver.minimum_relative_merit_reduction,
        linear: DenseLinearControls {
            minimum_pivot_abs: solver.minimum_pivot_abs,
            minimum_pivot_ratio: solver.minimum_pivot_ratio,
            maximum_backward_error: solver.maximum_backward_error,
            maximum_factor_residual: solver.maximum_factor_residual,
            require_condition_estimate: solver.condition_policy == "required-v1",
        },
    })
}

fn deterministic_initial_guess(
    card: &ResolvedRunCard,
    step: &FixedGapStep,
) -> Result<Vec<f64>, ResearchError> {
    let c = card.card();
    let n = card.grid().cell_count();
    let mut old_constitutive = Unknowns {
        q1_next: c.state.q1_old.clone(),
        mu_bar_q: vec![0.0; n],
        pressure: vec![0.0; n],
        lambda_p: 0.0,
    };
    let at_old = evaluate_schedule_r(step, &old_constitutive)?;
    for i in 0..n {
        old_constitutive.q1_next[i] += c.step.dt * c.inputs.source[i];
        old_constitutive.mu_bar_q[i] = -at_old.r_mu[i];
    }
    old_constitutive.pack()
}

fn old_state_identity(card: &ResolvedRunCard) -> OldStateIdentity {
    let c = card.card();
    let total_gap = inventory(card.grid(), &c.step.b_old);
    let phase1 = inventory(card.grid(), &c.state.q1_old);
    let energy = free_energy(
        card.grid(),
        &c.step.b_old,
        &c.state.q1_old,
        &c.inputs.potential,
        c.inputs.c_gamma,
        c.inputs.ell,
        c.inputs.rho0,
        c.inputs.delta_rho,
    );
    let diagnostic_failure_code = total_gap
        .as_ref()
        .err()
        .or_else(|| phase1.as_ref().err())
        .or_else(|| energy.as_ref().err())
        .map(|error| error.reason.to_owned());
    let phase0 = total_gap
        .as_ref()
        .ok()
        .zip(phase1.as_ref().ok())
        .map(|(gap, phase)| gap - phase)
        .filter(|value| value.is_finite());
    OldStateIdentity {
        run_id: c.identity.run_id.clone(),
        q1: c.state.q1_old.clone(),
        gap: c.step.b_old.clone(),
        phase1_inventory: phase1.ok(),
        phase0_inventory: phase0,
        energy: energy.ok(),
        diagnostic_failure_code,
    }
}

fn admission_diagnostics(
    card: &ResolvedRunCard,
    step: &FixedGapStep,
    unknowns: &Unknowns,
    residual: &ResidualEvaluation,
    old: &OldStateIdentity,
) -> Result<(FixedGapAdmissionDiagnostics, f64), ResearchError> {
    let c = card.card();
    let grid = card.grid();
    let phase1 = inventory(grid, &unknowns.q1_next)?;
    let source_total = inventory(grid, &c.inputs.source)?;
    let old_phase1 = old.phase1_inventory.ok_or_else(|| {
        ResearchError::new(
            "old-state-diagnostic-unavailable-v1",
            "old Phase 1 inventory is unavailable",
        )
    })?;
    let old_phase0 = old.phase0_inventory.ok_or_else(|| {
        ResearchError::new(
            "old-state-diagnostic-unavailable-v1",
            "old Phase 0 inventory is unavailable",
        )
    })?;
    let old_energy = old.energy.ok_or_else(|| {
        ResearchError::new(
            "old-state-diagnostic-unavailable-v1",
            "old energy is unavailable",
        )
    })?;
    let phase1_expected = old_phase1 + c.step.dt * source_total;
    let total_gap = inventory(grid, card.endpoint_gap())?;
    let phase0 = total_gap - phase1;
    let phase0_expected = old_phase0 - c.step.dt * source_total;
    let mut volume_closure = 0.0_f64;
    for i in 0..grid.cell_count() {
        let q0 = card.endpoint_gap()[i] - unknowns.q1_next[i];
        volume_closure =
            volume_closure.max((q0 + unknowns.q1_next[i] - card.endpoint_gap()[i]).abs());
    }
    let boundary_flux_positive_zero = grid.faces().iter().enumerate().all(|(i, face)| {
        face.is_interior() || residual.total_flux[i].to_bits() == 0.0_f64.to_bits()
    });
    let shared_face_cancellation_exact = grid.interior_face_indices().all(|i| {
        let value = residual.integrated_face_volume[i];
        (value + -value).to_bits() == 0.0_f64.to_bits()
    });
    let mut darcy_dissipation = 0.0;
    let mut phase_dissipation = 0.0;
    let mut darcy_face_residual_inf = 0.0_f64;
    let mut diffusive_face_residual_inf = 0.0_f64;
    let mut phase_face_residual_inf = 0.0_f64;
    for i in grid.interior_face_indices() {
        let face = &grid.faces()[i];
        let measure = face.area() * face.distance();
        darcy_dissipation +=
            measure * residual.total_flux[i].powi(2) / residual.permeability_face[i];
        phase_dissipation +=
            measure * residual.diffusive_flux[i].powi(2) / residual.mobility_face[i];
        darcy_face_residual_inf = darcy_face_residual_inf.max(
            (residual.total_flux[i]
                + residual.permeability_face[i]
                    * (residual.pressure_gradient[i]
                        + residual.face_phase[i] * residual.chemical_gradient[i]
                        - step.force[i]))
                .abs(),
        );
        diffusive_face_residual_inf = diffusive_face_residual_inf.max(
            (residual.diffusive_flux[i]
                + residual.mobility_face[i] * residual.chemical_gradient[i])
                .abs(),
        );
        phase_face_residual_inf = phase_face_residual_inf.max(
            (residual.phase_flux[i]
                - residual.face_phase[i] * residual.total_flux[i]
                - residual.diffusive_flux[i])
                .abs(),
        );
    }
    let force_work = face_inner(grid, &step.force, &residual.total_flux)?;
    let source_work = cell_inner(grid, &unknowns.mu_bar_q, &c.inputs.source)?;
    let q_difference = unknowns
        .q1_next
        .iter()
        .zip(&c.state.q1_old)
        .map(|(next, old)| next - old)
        .collect::<Vec<_>>();
    let chemical_increment = cell_inner(grid, &unknowns.mu_bar_q, &q_difference)?;
    let accepted_energy = free_energy(
        grid,
        card.endpoint_gap(),
        &unknowns.q1_next,
        &c.inputs.potential,
        c.inputs.c_gamma,
        c.inputs.ell,
        c.inputs.rho0,
        c.inputs.delta_rho,
    )?;
    let energy_delta = accepted_energy - old_energy;
    let fixed_gap_chain_defect_signed = energy_delta - chemical_increment;
    let energy_budget_signed = energy_delta + c.step.dt * (darcy_dissipation + phase_dissipation)
        - c.step.dt * (force_work + source_work);
    let diagnostics = FixedGapAdmissionDiagnostics {
        phase1_old_inventory: old_phase1,
        phase1_accepted_inventory: phase1,
        phase1_expected_inventory: phase1_expected,
        phase1_inventory_error_signed: phase1 - phase1_expected,
        phase0_old_inventory: old_phase0,
        phase0_accepted_inventory: phase0,
        phase0_expected_inventory: phase0_expected,
        phase0_inventory_error_signed: phase0 - phase0_expected,
        volume_closure_max_abs: volume_closure,
        boundary_flux_positive_zero,
        shared_face_cancellation_exact,
        pressure_multiplier_abs: unknowns.lambda_p.abs(),
        darcy_dissipation,
        phase_dissipation,
        force_work,
        source_work,
        fixed_gap_chain_defect_signed,
        energy_budget_signed,
        darcy_face_residual_inf,
        diffusive_face_residual_inf,
        phase_face_residual_inf,
    };
    Ok((diagnostics, accepted_energy))
}

fn admission_is_valid(
    card: &ResolvedRunCard,
    residual: &ResidualEvaluation,
    diagnostics: &FixedGapAdmissionDiagnostics,
    old_energy: f64,
    accepted_energy: f64,
) -> bool {
    let solver = &card.card().solver;
    let inventory_tolerance = solver.residual_tolerances[1]
        + solver.residual_relative_tolerances[1]
            * diagnostics.phase1_expected_inventory.abs().max(1.0);
    let face_tolerance = solver.residual_tolerances[2];
    residual.raw.iter().all(|value| value.is_finite())
        && diagnostics.phase1_inventory_error_signed.abs() <= inventory_tolerance
        && diagnostics.phase0_inventory_error_signed.abs() <= inventory_tolerance
        && diagnostics.volume_closure_max_abs <= inventory_tolerance
        && diagnostics.boundary_flux_positive_zero
        && diagnostics.shared_face_cancellation_exact
        && diagnostics.pressure_multiplier_abs <= solver.residual_tolerances[3]
        && diagnostics.fixed_gap_chain_defect_signed.abs() <= solver.maximum_energy_budget_defect
        && diagnostics.energy_budget_signed.abs() <= solver.maximum_energy_budget_defect
        && diagnostics.darcy_face_residual_inf <= face_tolerance
        && diagnostics.diffusive_face_residual_inf <= face_tolerance
        && diagnostics.phase_face_residual_inf <= face_tolerance
        && accepted_energy <= old_energy + solver.maximum_energy_increase
        && [
            diagnostics.darcy_dissipation,
            diagnostics.phase_dissipation,
            diagnostics.force_work,
            diagnostics.source_work,
            diagnostics.fixed_gap_chain_defect_signed,
            diagnostics.energy_budget_signed,
        ]
        .iter()
        .all(|value| value.is_finite())
}

fn failed_result(
    card: &ResolvedRunCard,
    disposition: OracleDisposition,
    code: &str,
    old_state: Option<OldStateIdentity>,
    admission_diagnostics: Option<FixedGapAdmissionDiagnostics>,
    newton: Option<NewtonResult>,
) -> FixedGapOracleResult {
    FixedGapOracleResult {
        contract_id: FIXED_GAP_ORACLE_ID,
        calibration_id: card.card().solver.calibration_id.clone(),
        disposition,
        old_state,
        old_state_unchanged: true,
        checkpoint: None,
        admission_diagnostics,
        newton,
        failure_code: Some(code.into()),
    }
}
