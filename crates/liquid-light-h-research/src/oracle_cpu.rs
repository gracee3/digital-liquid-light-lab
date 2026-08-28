use serde::Serialize;

use crate::ResearchError;
use crate::contract::ResolvedRunCard;
use crate::jacobian_cpu::finite_difference_schedule_r_from_card;
use crate::linear_cpu::DenseLinearControls;
use crate::newton_cpu::{NewtonControls, NewtonDisposition, NewtonResult, solve_damped_newton};
use crate::operators_cpu::{free_energy, inventory};
use crate::residual_cpu::{Unknowns, evaluate_schedule_r, prepare_fixed_gap_step_from_card};

pub const FIXED_GAP_ORACLE_ID: &str = "h-fixed-gap-oracle-v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum OracleDisposition {
    Accepted,
    NewtonFailure,
    AdmissionFailure,
    EnvelopeRejected,
}

#[derive(Debug, Clone, Serialize)]
pub struct FixedGapCheckpoint {
    pub old_q1: Vec<f64>,
    pub accepted_q1: Vec<f64>,
    pub accepted_mu_bar_q: Vec<f64>,
    pub accepted_pressure: Vec<f64>,
    pub accepted_lambda_p: f64,
    pub raw_residual: Vec<f64>,
    pub old_inventory: f64,
    pub accepted_inventory: f64,
    pub expected_inventory: f64,
    pub old_energy: f64,
    pub accepted_energy: f64,
    pub gauge_residual: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct FixedGapOracleResult {
    pub contract_id: &'static str,
    pub calibration_id: String,
    pub disposition: OracleDisposition,
    pub checkpoint: Option<FixedGapCheckpoint>,
    pub newton: Option<NewtonResult>,
    pub failure_code: Option<String>,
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

pub fn solve_fixed_gap_card(
    card: &ResolvedRunCard,
    initial: &[f64],
) -> Result<FixedGapOracleResult, ResearchError> {
    enforce_dense_envelope(card.grid().nx(), card.grid().ny())?;
    let c = card.card();
    let n = card.grid().cell_count();
    let residual_tolerances: [f64; 4] =
        c.solver
            .residual_tolerances
            .clone()
            .try_into()
            .map_err(|_| {
                ResearchError::new(
                    "invalid-solver-control-v1",
                    "four residual block tolerances required",
                )
            })?;
    let update_tolerances: [f64; 4] =
        c.solver.update_tolerances.clone().try_into().map_err(|_| {
            ResearchError::new(
                "invalid-solver-control-v1",
                "four update block tolerances required",
            )
        })?;
    let controls = NewtonControls {
        cell_count: n,
        maximum_iterations: c.solver.maximum_iterations,
        maximum_line_search_trials: c.solver.maximum_line_search_trials,
        armijo_c: c.solver.armijo_c,
        residual_tolerances,
        update_tolerances,
        stagnation_window: c.solver.stagnation_window,
        minimum_relative_merit_reduction: c.solver.minimum_relative_merit_reduction,
        linear: DenseLinearControls {
            minimum_pivot_abs: c.solver.minimum_pivot_abs,
            minimum_pivot_ratio: c.solver.minimum_pivot_ratio,
            maximum_backward_error: c.solver.maximum_backward_error,
        },
    };
    let step = prepare_fixed_gap_step_from_card(card)?;
    let evaluate_scaled = |values: &[f64]| {
        let unknowns = Unknowns::unpack(values, n)?;
        let mut residual = evaluate_schedule_r(&step, &unknowns)?.raw;
        for (value, scale) in residual.iter_mut().zip(&c.scales.residual) {
            *value /= scale;
        }
        Ok(residual)
    };
    let newton = solve_damped_newton(
        initial,
        &c.scales.unknown,
        &controls,
        evaluate_scaled,
        |values| finite_difference_schedule_r_from_card(card, values),
    )?;
    if newton.disposition != NewtonDisposition::Accepted {
        let failure = newton
            .failure_code
            .clone()
            .unwrap_or_else(|| "newton-failure-v1".into());
        return Ok(FixedGapOracleResult {
            contract_id: FIXED_GAP_ORACLE_ID,
            calibration_id: c.solver.calibration_id.clone(),
            disposition: OracleDisposition::NewtonFailure,
            checkpoint: None,
            newton: Some(newton),
            failure_code: Some(failure),
        });
    }
    let accepted = newton.accepted_state.as_ref().ok_or_else(|| {
        ResearchError::new(
            "oracle-missing-accepted-state-v1",
            "accepted Newton result lacks state",
        )
    })?;
    let unknowns = Unknowns::unpack(accepted, n)?;
    let residual = evaluate_schedule_r(&step, &unknowns)?;
    let old_inventory = inventory(card.grid(), &c.state.q1_old)?;
    let accepted_inventory = inventory(card.grid(), &unknowns.q1_next)?;
    let source_total = inventory(card.grid(), &c.inputs.source)?;
    let expected_inventory = old_inventory + c.step.dt * source_total;
    let old_energy = free_energy(
        card.grid(),
        card.endpoint_gap(),
        &c.state.q1_old,
        &c.inputs.potential,
        c.inputs.c_gamma,
        c.inputs.ell,
        c.inputs.rho0,
        c.inputs.delta_rho,
    )?;
    let accepted_energy = free_energy(
        card.grid(),
        card.endpoint_gap(),
        &unknowns.q1_next,
        &c.inputs.potential,
        c.inputs.c_gamma,
        c.inputs.ell,
        c.inputs.rho0,
        c.inputs.delta_rho,
    )?;
    let inventory_error = (accepted_inventory - expected_inventory).abs();
    let inventory_scale = expected_inventory.abs().max(1.0);
    let admission_ok = residual.raw.iter().all(|v| v.is_finite())
        && inventory_error <= c.solver.residual_tolerances[1] * inventory_scale
        && residual.r_gauge.abs() <= c.solver.residual_tolerances[3]
        && accepted_energy <= old_energy + c.solver.maximum_energy_increase;
    if !admission_ok {
        return Ok(FixedGapOracleResult {
            contract_id: FIXED_GAP_ORACLE_ID,
            calibration_id: c.solver.calibration_id.clone(),
            disposition: OracleDisposition::AdmissionFailure,
            checkpoint: None,
            newton: Some(newton),
            failure_code: Some("fixed-gap-admission-failure-v1".into()),
        });
    }
    let checkpoint = FixedGapCheckpoint {
        old_q1: c.state.q1_old.clone(),
        accepted_q1: unknowns.q1_next,
        accepted_mu_bar_q: unknowns.mu_bar_q,
        accepted_pressure: unknowns.pressure,
        accepted_lambda_p: unknowns.lambda_p,
        raw_residual: residual.raw,
        old_inventory,
        accepted_inventory,
        expected_inventory,
        old_energy,
        accepted_energy,
        gauge_residual: residual.r_gauge,
    };
    Ok(FixedGapOracleResult {
        contract_id: FIXED_GAP_ORACLE_ID,
        calibration_id: c.solver.calibration_id.clone(),
        disposition: OracleDisposition::Accepted,
        checkpoint: Some(checkpoint),
        newton: Some(newton),
        failure_code: None,
    })
}
