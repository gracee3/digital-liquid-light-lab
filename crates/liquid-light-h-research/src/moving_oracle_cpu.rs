use serde::Serialize;

use crate::ResearchError;
use crate::contract::ResolvedRunCard;
use crate::jacobian_cpu::{
    controls_from_card as fd_controls_from_card, finite_difference_jacobian,
};
use crate::linear_cpu::DenseLinearControls;
use crate::moving_residual_cpu::{
    MovingGapStep, MovingResidualEvaluation, evaluate_schedule_r_moving,
    prepare_moving_gap_step_from_card,
};
use crate::newton_cpu::{
    NewtonControls, NewtonDisposition, NewtonResidual, NewtonResult, solve_damped_newton,
};
use crate::operators_cpu::{free_energy, inventory};
use crate::oracle_cpu::{OldStateIdentity, enforce_dense_envelope};
use crate::quadrature_cpu::AvfQuadrature;
use crate::residual_cpu::Unknowns;
use crate::work_budget_cpu::{
    MovingWorkBudget, PotentialWorkEvent, evaluate_moving_work_budget, evaluate_potential_event,
};

pub const MOVING_GAP_ORACLE_ID: &str = "h-moving-gap-oracle-v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum MovingOracleDisposition {
    Accepted,
    EnvelopeRejected,
    PotentialEventFailure,
    GapAdmissionFailure,
    NewtonFailure,
    QuadratureExhausted,
    AdmissionFailure,
    EvidenceWriteFailure,
}

#[derive(Debug, Clone, Serialize)]
pub struct QuadratureComparison {
    pub coarse_panels: usize,
    pub refined_panels: usize,
    pub solution_change_relative_inf: f64,
    pub mu_difference_relative_inf: f64,
    pub chi_difference_relative_inf: f64,
    pub coarse_chain_defect_signed: f64,
    pub refined_chain_defect_signed: f64,
    pub chain_defect_change_abs: f64,
    pub coarse_chain_defect_normalized: f64,
    pub refined_chain_defect_normalized: f64,
    pub chain_defect_normalized_change_abs: f64,
    pub solution_passed: bool,
    pub derivative_passed: bool,
    pub chain_abs_passed: bool,
    pub chain_change_passed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct MovingAdmissionDiagnostics {
    pub phase1_inventory_error_signed: f64,
    pub phase0_inventory_error_signed: f64,
    pub volume_closure_max_abs: f64,
    pub boundary_flux_positive_zero: bool,
    pub shared_face_cancellation_exact: bool,
    pub pressure_multiplier_abs: f64,
    pub darcy_face_residual_inf: f64,
    pub diffusive_face_residual_inf: f64,
    pub phase_face_residual_inf: f64,
    pub pigment_disposition: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct QuadratureSolveEvidence {
    pub panels: usize,
    pub newton: NewtonResult,
    pub accepted_quadrature: Option<AvfQuadrature>,
    pub accepted_chain_defect_signed: Option<f64>,
    pub comparison_to_previous: Option<QuadratureComparison>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MovingGapCheckpoint {
    pub evidence_receipt: String,
    pub old_state: OldStateIdentity,
    pub potential_event: PotentialWorkEvent,
    pub gap_history: crate::gap_cpu::AdmittedGapHistory,
    pub accepted_q1: Vec<f64>,
    pub accepted_mu_bar_q: Vec<f64>,
    pub accepted_pressure: Vec<f64>,
    pub accepted_lambda_p: f64,
    pub raw_residual: Vec<f64>,
    pub quadrature_panels: usize,
    pub accepted_quadrature: AvfQuadrature,
    pub quadrature_comparison: QuadratureComparison,
    pub work_budget: MovingWorkBudget,
    pub diagnostics: MovingAdmissionDiagnostics,
}

#[derive(Debug, Clone, Serialize)]
pub struct MovingGapOracleResult {
    pub contract_id: &'static str,
    pub disposition: MovingOracleDisposition,
    pub old_state: OldStateIdentity,
    pub old_state_unchanged: bool,
    pub potential_event: Option<PotentialWorkEvent>,
    pub gap_history: Option<crate::gap_cpu::AdmittedGapHistory>,
    pub quadrature_solves: Vec<QuadratureSolveEvidence>,
    pub checkpoint: Option<MovingGapCheckpoint>,
    pub failure_code: Option<String>,
}

pub trait MovingGapEvidenceSink {
    fn persist_candidate(
        &mut self,
        card: &ResolvedRunCard,
        checkpoint: &MovingGapCheckpoint,
        solves: &[QuadratureSolveEvidence],
    ) -> Result<String, ResearchError>;
}

#[derive(Debug, Default)]
pub struct MemoryMovingEvidenceSink {
    pub writes: usize,
}

impl MovingGapEvidenceSink for MemoryMovingEvidenceSink {
    fn persist_candidate(
        &mut self,
        card: &ResolvedRunCard,
        _checkpoint: &MovingGapCheckpoint,
        _solves: &[QuadratureSolveEvidence],
    ) -> Result<String, ResearchError> {
        self.writes += 1;
        Ok(format!(
            "memory-moving-evidence:{}:{}",
            card.card().identity.run_id,
            self.writes
        ))
    }
}

pub fn solve_moving_gap_card<S: MovingGapEvidenceSink>(
    card: &ResolvedRunCard,
    evidence_sink: &mut S,
) -> MovingGapOracleResult {
    let old_state = moving_old_state_identity(card);
    if let Err(error) = enforce_dense_envelope(card.grid().nx(), card.grid().ny()) {
        return failed(
            old_state,
            MovingOracleDisposition::EnvelopeRejected,
            error.reason,
            None,
            None,
            Vec::new(),
        );
    }
    let potential_event = match evaluate_potential_event(card) {
        Ok(event)
            if event.normalized_identity_defect
                <= card
                    .card()
                    .moving_gap
                    .as_ref()
                    .expect("moving card")
                    .potential_event_normalized_tolerance =>
        {
            event
        }
        Ok(_) => {
            return failed(
                old_state,
                MovingOracleDisposition::PotentialEventFailure,
                "potential-event-identity-failure-v1",
                None,
                None,
                Vec::new(),
            );
        }
        Err(error) => {
            return failed(
                old_state,
                MovingOracleDisposition::PotentialEventFailure,
                error.reason,
                None,
                None,
                Vec::new(),
            );
        }
    };
    let step = match prepare_moving_gap_step_from_card(card) {
        Ok(step) => step,
        Err(error) => {
            return failed(
                old_state,
                MovingOracleDisposition::GapAdmissionFailure,
                error.reason,
                Some(potential_event),
                None,
                Vec::new(),
            );
        }
    };
    if step.history().is_fixed() {
        return failed(
            old_state,
            MovingOracleDisposition::GapAdmissionFailure,
            "moving-oracle-requires-nonzero-gap-v1",
            Some(potential_event),
            Some(step.history().clone()),
            Vec::new(),
        );
    }
    let moving_controls = card.card().moving_gap.as_ref().expect("validated above");
    let controls = match newton_controls_from_card(card) {
        Ok(controls) => controls,
        Err(error) => {
            return failed(
                old_state,
                MovingOracleDisposition::GapAdmissionFailure,
                error.reason,
                Some(potential_event),
                Some(step.history().clone()),
                Vec::new(),
            );
        }
    };
    let mut initial = match moving_initial_guess(card, &step) {
        Ok(initial) => initial,
        Err(error) => {
            return failed(
                old_state,
                MovingOracleDisposition::GapAdmissionFailure,
                error.reason,
                Some(potential_event),
                Some(step.history().clone()),
                Vec::new(),
            );
        }
    };
    let mut panel = 1_usize;
    let mut previous_state: Option<Vec<f64>> = None;
    let mut solves = Vec::new();
    loop {
        let newton = match solve_at_panels(card, &step, panel, &initial, &controls) {
            Ok(result) => result,
            Err(error) => {
                return failed(
                    old_state,
                    MovingOracleDisposition::NewtonFailure,
                    error.reason,
                    Some(potential_event),
                    Some(step.history().clone()),
                    solves,
                );
            }
        };
        if newton.disposition != NewtonDisposition::Accepted {
            let code = newton
                .failure_code
                .clone()
                .unwrap_or_else(|| "moving-newton-failure-v1".to_owned());
            solves.push(QuadratureSolveEvidence {
                panels: panel,
                newton,
                accepted_quadrature: None,
                accepted_chain_defect_signed: None,
                comparison_to_previous: None,
            });
            return failed(
                old_state,
                MovingOracleDisposition::NewtonFailure,
                &code,
                Some(potential_event),
                Some(step.history().clone()),
                solves,
            );
        }
        let accepted = newton
            .accepted_state
            .as_ref()
            .expect("accepted Newton result has an accepted state")
            .clone();
        if let Some(coarse_state) = previous_state.as_ref() {
            let unknowns = match Unknowns::unpack(&accepted, card.grid().cell_count()) {
                Ok(unknowns) => unknowns,
                Err(error) => {
                    return failed(
                        old_state,
                        MovingOracleDisposition::AdmissionFailure,
                        error.reason,
                        Some(potential_event),
                        Some(step.history().clone()),
                        solves,
                    );
                }
            };
            let refined = match evaluate_schedule_r_moving(&step, &unknowns, panel) {
                Ok(value) => value,
                Err(error) => {
                    return failed(
                        old_state,
                        MovingOracleDisposition::AdmissionFailure,
                        error.reason,
                        Some(potential_event),
                        Some(step.history().clone()),
                        solves,
                    );
                }
            };
            let coarse = match evaluate_schedule_r_moving(&step, &unknowns, panel / 2) {
                Ok(value) => value,
                Err(error) => {
                    return failed(
                        old_state,
                        MovingOracleDisposition::AdmissionFailure,
                        error.reason,
                        Some(potential_event),
                        Some(step.history().clone()),
                        solves,
                    );
                }
            };
            let refined_work = match evaluate_moving_work_budget(card, &step, &unknowns, &refined) {
                Ok(value) => value,
                Err(error) => {
                    return failed(
                        old_state,
                        MovingOracleDisposition::AdmissionFailure,
                        error.reason,
                        Some(potential_event),
                        Some(step.history().clone()),
                        solves,
                    );
                }
            };
            let coarse_work = match evaluate_moving_work_budget(card, &step, &unknowns, &coarse) {
                Ok(value) => value,
                Err(error) => {
                    return failed(
                        old_state,
                        MovingOracleDisposition::AdmissionFailure,
                        error.reason,
                        Some(potential_event),
                        Some(step.history().clone()),
                        solves,
                    );
                }
            };
            let comparison = compare_quadrature(
                card,
                coarse_state,
                &accepted,
                &coarse,
                &refined,
                &coarse_work,
                &refined_work,
            );
            let comparison_passed = comparison.solution_passed
                && comparison.derivative_passed
                && comparison.chain_abs_passed
                && comparison.chain_change_passed;
            solves.push(QuadratureSolveEvidence {
                panels: panel,
                newton,
                accepted_quadrature: refined.quadrature.clone(),
                accepted_chain_defect_signed: Some(refined_work.chain_defect_signed),
                comparison_to_previous: Some(comparison.clone()),
            });
            if comparison_passed {
                let diagnostics =
                    match moving_admission_diagnostics(card, &step, &unknowns, &refined) {
                        Ok(value) => value,
                        Err(error) => {
                            return failed(
                                old_state,
                                MovingOracleDisposition::AdmissionFailure,
                                error.reason,
                                Some(potential_event),
                                Some(step.history().clone()),
                                solves,
                            );
                        }
                    };
                if !admission_passes(card, &diagnostics, &refined_work) {
                    return failed(
                        old_state,
                        MovingOracleDisposition::AdmissionFailure,
                        "moving-gap-admission-failure-v1",
                        Some(potential_event),
                        Some(step.history().clone()),
                        solves,
                    );
                }
                let mut checkpoint = MovingGapCheckpoint {
                    evidence_receipt: String::new(),
                    old_state: old_state.clone(),
                    potential_event: potential_event.clone(),
                    gap_history: step.history().clone(),
                    accepted_q1: unknowns.q1_next,
                    accepted_mu_bar_q: unknowns.mu_bar_q,
                    accepted_pressure: unknowns.pressure,
                    accepted_lambda_p: unknowns.lambda_p,
                    raw_residual: refined.raw,
                    quadrature_panels: panel,
                    accepted_quadrature: refined
                        .quadrature
                        .expect("nonzero moving step has GL8 evidence"),
                    quadrature_comparison: comparison,
                    work_budget: refined_work,
                    diagnostics,
                };
                match evidence_sink.persist_candidate(card, &checkpoint, &solves) {
                    Ok(receipt) if !receipt.is_empty() => checkpoint.evidence_receipt = receipt,
                    Ok(_) => {
                        return failed(
                            old_state,
                            MovingOracleDisposition::EvidenceWriteFailure,
                            "moving-evidence-receipt-empty-v1",
                            Some(potential_event),
                            Some(step.history().clone()),
                            solves,
                        );
                    }
                    Err(error) => {
                        return failed(
                            old_state,
                            MovingOracleDisposition::EvidenceWriteFailure,
                            error.reason,
                            Some(potential_event),
                            Some(step.history().clone()),
                            solves,
                        );
                    }
                }
                return MovingGapOracleResult {
                    contract_id: MOVING_GAP_ORACLE_ID,
                    disposition: MovingOracleDisposition::Accepted,
                    old_state,
                    old_state_unchanged: true,
                    potential_event: Some(potential_event),
                    gap_history: Some(step.history().clone()),
                    quadrature_solves: solves,
                    checkpoint: Some(checkpoint),
                    failure_code: None,
                };
            }
        } else {
            let unknowns = match Unknowns::unpack(&accepted, card.grid().cell_count()) {
                Ok(unknowns) => unknowns,
                Err(error) => {
                    return failed(
                        old_state,
                        MovingOracleDisposition::AdmissionFailure,
                        error.reason,
                        Some(potential_event),
                        Some(step.history().clone()),
                        solves,
                    );
                }
            };
            let evaluation = match evaluate_schedule_r_moving(&step, &unknowns, panel) {
                Ok(value) => value,
                Err(error) => {
                    return failed(
                        old_state,
                        MovingOracleDisposition::AdmissionFailure,
                        error.reason,
                        Some(potential_event),
                        Some(step.history().clone()),
                        solves,
                    );
                }
            };
            let work = match evaluate_moving_work_budget(card, &step, &unknowns, &evaluation) {
                Ok(value) => value,
                Err(error) => {
                    return failed(
                        old_state,
                        MovingOracleDisposition::AdmissionFailure,
                        error.reason,
                        Some(potential_event),
                        Some(step.history().clone()),
                        solves,
                    );
                }
            };
            solves.push(QuadratureSolveEvidence {
                panels: panel,
                newton,
                accepted_quadrature: evaluation.quadrature,
                accepted_chain_defect_signed: Some(work.chain_defect_signed),
                comparison_to_previous: None,
            });
        }
        if panel >= moving_controls.maximum_panels {
            return failed(
                old_state,
                MovingOracleDisposition::QuadratureExhausted,
                "moving-quadrature-exhausted-v1",
                Some(potential_event),
                Some(step.history().clone()),
                solves,
            );
        }
        previous_state = Some(accepted.clone());
        initial = accepted;
        panel *= 2;
    }
}

fn solve_at_panels(
    card: &ResolvedRunCard,
    step: &MovingGapStep,
    panels: usize,
    initial: &[f64],
    controls: &NewtonControls,
) -> Result<NewtonResult, ResearchError> {
    let n = card.grid().cell_count();
    let c = card.card();
    let evaluate = |values: &[f64]| {
        let unknowns = Unknowns::unpack(values, n)?;
        let residual = evaluate_schedule_r_moving(step, &unknowns, panels)?;
        let scaled = residual
            .raw
            .iter()
            .zip(&c.scales.residual)
            .map(|(value, scale)| value / scale)
            .collect();
        Ok(NewtonResidual {
            raw: residual.raw,
            scaled,
        })
    };
    let fd_controls = fd_controls_from_card(card);
    solve_damped_newton(initial, &c.scales.unknown, controls, evaluate, |values| {
        let mut jacobian = finite_difference_jacobian(values, &fd_controls, |sample| {
            let unknowns = Unknowns::unpack(sample, n)?;
            Ok(evaluate_schedule_r_moving(step, &unknowns, panels)?.raw)
        })?;
        jacobian.evidence_authority = "resolved-moving-run-card-authoritative";
        Ok(jacobian)
    })
}

fn moving_initial_guess(
    card: &ResolvedRunCard,
    step: &MovingGapStep,
) -> Result<Vec<f64>, ResearchError> {
    let n = card.grid().cell_count();
    let mut unknowns = Unknowns {
        q1_next: (0..n)
            .map(|cell| {
                step.q1_old[cell] * step.b_next[cell] / step.b_old[cell]
                    + step.dt * step.source[cell]
            })
            .collect(),
        mu_bar_q: vec![0.0; n],
        pressure: vec![0.0; n],
        lambda_p: 0.0,
    };
    let initial = evaluate_schedule_r_moving(step, &unknowns, 1)?;
    for cell in 0..n {
        unknowns.mu_bar_q[cell] = -initial.r_mu[cell];
    }
    unknowns.pack()
}

fn compare_quadrature(
    card: &ResolvedRunCard,
    coarse_state: &[f64],
    refined_state: &[f64],
    coarse: &MovingResidualEvaluation,
    refined: &MovingResidualEvaluation,
    coarse_work: &MovingWorkBudget,
    refined_work: &MovingWorkBudget,
) -> QuadratureComparison {
    let controls = card.card().moving_gap.as_ref().expect("moving card");
    let solution_change_relative_inf =
        relative_scaled_state_difference(coarse_state, refined_state, &card.card().scales.unknown);
    let mu_difference_relative_inf = relative_inf(&coarse.mu_average, &refined.mu_average);
    let chi_difference_relative_inf = relative_inf(&coarse.chi_average, &refined.chi_average);
    let chain_defect_change_abs =
        (refined_work.chain_defect_signed - coarse_work.chain_defect_signed).abs();
    let chain_defect_normalized_change_abs =
        (refined_work.chain_defect_normalized - coarse_work.chain_defect_normalized).abs();
    QuadratureComparison {
        coarse_panels: coarse.quadrature.as_ref().map_or(0, |value| value.panels),
        refined_panels: refined.quadrature.as_ref().map_or(0, |value| value.panels),
        solution_change_relative_inf,
        mu_difference_relative_inf,
        chi_difference_relative_inf,
        coarse_chain_defect_signed: coarse_work.chain_defect_signed,
        refined_chain_defect_signed: refined_work.chain_defect_signed,
        chain_defect_change_abs,
        coarse_chain_defect_normalized: coarse_work.chain_defect_normalized,
        refined_chain_defect_normalized: refined_work.chain_defect_normalized,
        chain_defect_normalized_change_abs,
        solution_passed: solution_change_relative_inf <= controls.solution_change_tolerance,
        derivative_passed: mu_difference_relative_inf.max(chi_difference_relative_inf)
            <= controls.derivative_difference_tolerance,
        chain_abs_passed: refined_work.chain_defect_normalized
            <= controls.chain_defect_normalized_tolerance,
        chain_change_passed: chain_defect_normalized_change_abs
            <= controls.chain_change_normalized_tolerance,
    }
}

fn relative_scaled_state_difference(coarse: &[f64], refined: &[f64], scales: &[f64]) -> f64 {
    coarse
        .iter()
        .zip(refined)
        .zip(scales)
        .fold(0.0_f64, |value, ((coarse, refined), scale)| {
            let a = coarse / scale;
            let b = refined / scale;
            value.max((a - b).abs() / a.abs().max(b.abs()).max(1.0))
        })
}

fn relative_inf(a: &[f64], b: &[f64]) -> f64 {
    let difference = a
        .iter()
        .zip(b)
        .fold(0.0_f64, |value, (a, b)| value.max((a - b).abs()));
    let scale = a
        .iter()
        .chain(b)
        .fold(0.0_f64, |value, sample| value.max(sample.abs()));
    if scale == 0.0 {
        0.0
    } else {
        difference / scale
    }
}

fn moving_admission_diagnostics(
    card: &ResolvedRunCard,
    step: &MovingGapStep,
    unknowns: &Unknowns,
    residual: &MovingResidualEvaluation,
) -> Result<MovingAdmissionDiagnostics, ResearchError> {
    let old_phase1 = inventory(card.grid(), &step.q1_old)?;
    let accepted_phase1 = inventory(card.grid(), &unknowns.q1_next)?;
    let source_total = inventory(card.grid(), &step.source)?;
    let old_total = inventory(card.grid(), &step.b_old)?;
    let accepted_total = inventory(card.grid(), &step.b_next)?;
    let phase1_expected = old_phase1 + step.dt * source_total;
    let old_phase0 = old_total - old_phase1;
    let accepted_phase0 = accepted_total - accepted_phase1;
    let phase0_expected = old_phase0 - step.dt * source_total;
    let mut volume_closure_max_abs = 0.0_f64;
    let mut darcy_face_residual_inf = 0.0_f64;
    let mut diffusive_face_residual_inf = 0.0_f64;
    let mut phase_face_residual_inf = 0.0_f64;
    for cell in 0..card.grid().cell_count() {
        let q0 = step.b_next[cell] - unknowns.q1_next[cell];
        volume_closure_max_abs =
            volume_closure_max_abs.max((q0 + unknowns.q1_next[cell] - step.b_next[cell]).abs());
    }
    for face in card.grid().interior_face_indices() {
        darcy_face_residual_inf = darcy_face_residual_inf.max(
            (residual.total_flux[face]
                + residual.permeability_face[face]
                    * (residual.pressure_gradient[face]
                        + residual.face_phase[face] * residual.chemical_gradient[face]
                        - step.force[face]))
                .abs(),
        );
        diffusive_face_residual_inf = diffusive_face_residual_inf.max(
            (residual.diffusive_flux[face]
                + residual.mobility_face[face] * residual.chemical_gradient[face])
                .abs(),
        );
        phase_face_residual_inf = phase_face_residual_inf.max(
            (residual.phase_flux[face]
                - residual.face_phase[face] * residual.total_flux[face]
                - residual.diffusive_flux[face])
                .abs(),
        );
    }
    Ok(MovingAdmissionDiagnostics {
        phase1_inventory_error_signed: accepted_phase1 - phase1_expected,
        phase0_inventory_error_signed: accepted_phase0 - phase0_expected,
        volume_closure_max_abs,
        boundary_flux_positive_zero: residual.integrated_face_volume.boundary_positive_zero,
        shared_face_cancellation_exact: residual
            .integrated_face_volume
            .shared_face_cancellation_exact,
        pressure_multiplier_abs: unknowns.lambda_p.abs(),
        darcy_face_residual_inf,
        diffusive_face_residual_inf,
        phase_face_residual_inf,
        pigment_disposition: "not-evaluated-wp4-v1",
    })
}

fn admission_passes(
    card: &ResolvedRunCard,
    diagnostics: &MovingAdmissionDiagnostics,
    work: &MovingWorkBudget,
) -> bool {
    let solver = &card.card().solver;
    let inventory_tolerance =
        solver.residual_tolerances[1] + solver.residual_relative_tolerances[1];
    let face_tolerance = solver.residual_tolerances[2];
    diagnostics.phase1_inventory_error_signed.abs() <= inventory_tolerance
        && diagnostics.phase0_inventory_error_signed.abs() <= inventory_tolerance
        && diagnostics.volume_closure_max_abs <= inventory_tolerance
        && diagnostics.boundary_flux_positive_zero
        && diagnostics.shared_face_cancellation_exact
        && diagnostics.pressure_multiplier_abs <= solver.residual_tolerances[3]
        && diagnostics.darcy_face_residual_inf <= face_tolerance
        && diagnostics.diffusive_face_residual_inf <= face_tolerance
        && diagnostics.phase_face_residual_inf <= face_tolerance
        && work.defect_corrected_budget_normalized
            <= card
                .card()
                .moving_gap
                .as_ref()
                .expect("moving card")
                .corrected_budget_normalized_tolerance
        && work.chain_defect_normalized
            <= card
                .card()
                .moving_gap
                .as_ref()
                .expect("moving card")
                .chain_defect_normalized_tolerance
}

fn newton_controls_from_card(card: &ResolvedRunCard) -> Result<NewtonControls, ResearchError> {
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

fn moving_old_state_identity(card: &ResolvedRunCard) -> OldStateIdentity {
    let c = card.card();
    let before = c
        .moving_gap
        .as_ref()
        .map_or(c.inputs.potential.as_slice(), |moving| {
            moving.potential_event.before.as_slice()
        });
    let total_gap = inventory(card.grid(), &c.step.b_old);
    let phase1 = inventory(card.grid(), &c.state.q1_old);
    let energy = free_energy(
        card.grid(),
        &c.step.b_old,
        &c.state.q1_old,
        before,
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

fn failed(
    old_state: OldStateIdentity,
    disposition: MovingOracleDisposition,
    code: &str,
    potential_event: Option<PotentialWorkEvent>,
    gap_history: Option<crate::gap_cpu::AdmittedGapHistory>,
    quadrature_solves: Vec<QuadratureSolveEvidence>,
) -> MovingGapOracleResult {
    MovingGapOracleResult {
        contract_id: MOVING_GAP_ORACLE_ID,
        disposition,
        old_state,
        old_state_unchanged: true,
        potential_event,
        gap_history,
        quadrature_solves,
        checkpoint: None,
        failure_code: Some(code.to_owned()),
    }
}
