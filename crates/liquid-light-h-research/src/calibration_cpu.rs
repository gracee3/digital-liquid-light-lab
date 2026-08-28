use serde::Serialize;

use crate::contract::{Grid, ResearchError, ResolvedRunCard, RunCard};
use crate::operators_cpu::free_energy;
use crate::oracle_cpu::{MemoryEvidenceSink, OracleDisposition, solve_fixed_gap_card};

pub const CALIBRATION_STUDY_ID: &str = "h-wp3-calibration-study-v1";

#[derive(Debug, Clone, Serialize)]
pub struct CalibrationLevel {
    pub derived_run_id: String,
    pub tolerance: f64,
    pub derived_card_bytes: String,
    pub accepted_q1: Vec<f64>,
    pub accepted_energy: f64,
    pub energy_budget_signed: f64,
    pub terminal_scaled_residual_inf: [f64; 4],
    pub iteration_records: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct TimeStepProbe {
    pub derived_run_id: String,
    pub dt: f64,
    pub derived_card_bytes: String,
    pub accepted_q1: Vec<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CalibrationStudy {
    pub contract_id: &'static str,
    pub calibration_id: String,
    pub base_canonical_bytes: String,
    pub tolerance_levels: Vec<CalibrationLevel>,
    pub time_step_probes: Vec<TimeStepProbe>,
    pub plateau_state_inf: f64,
    pub time_step_separation_inf: f64,
    pub grid_energy_separation_abs: f64,
    pub plateau_below_independent_changes: bool,
}

pub fn run_calibration_study(card: &ResolvedRunCard) -> Result<CalibrationStudy, ResearchError> {
    if card.grid().nx() != 2 || card.grid().ny() != 1 {
        return Err(ResearchError::new(
            "invalid-calibration-card-v1",
            "calibration study requires the committed two-cell card",
        ));
    }
    let solver = &card.card().solver;
    let mut tolerance_levels = Vec::new();
    for (index, tolerance) in solver
        .calibration_tolerance_levels
        .iter()
        .copied()
        .enumerate()
    {
        let mut variant = card.card().clone();
        variant.identity.run_id = format!("{}-tolerance-{index}", solver.calibration_id);
        variant.solver.residual_tolerances.fill(tolerance);
        variant.solver.residual_relative_tolerances.fill(tolerance);
        variant.solver.update_tolerances.fill(tolerance);
        variant.solver.update_relative_tolerances.fill(tolerance);
        variant.solver.maximum_energy_budget_defect =
            solver.maximum_energy_budget_defect.max(100.0 * tolerance);
        let (resolved, bytes) = resolve_derived(&variant)?;
        let mut sink = MemoryEvidenceSink::default();
        let result = solve_fixed_gap_card(&resolved, &mut sink);
        if result.disposition != OracleDisposition::Accepted {
            return Err(ResearchError::new(
                "calibration-level-rejected-v1",
                format!(
                    "tolerance {tolerance} rejected as {:?}: {:?}",
                    result.disposition, result.failure_code
                ),
            ));
        }
        let checkpoint = result.checkpoint.ok_or_else(|| {
            ResearchError::new(
                "calibration-level-rejected-v1",
                "accepted calibration level lacks checkpoint",
            )
        })?;
        let newton = result.newton.ok_or_else(|| {
            ResearchError::new(
                "calibration-level-rejected-v1",
                "accepted calibration level lacks Newton evidence",
            )
        })?;
        let terminal = newton.terminal.scaled_residual_block_inf.ok_or_else(|| {
            ResearchError::new(
                "calibration-level-rejected-v1",
                "accepted calibration level lacks terminal residual",
            )
        })?;
        tolerance_levels.push(CalibrationLevel {
            derived_run_id: resolved.card().identity.run_id.clone(),
            tolerance,
            derived_card_bytes: bytes,
            accepted_q1: checkpoint.accepted_q1,
            accepted_energy: checkpoint.accepted_energy,
            energy_budget_signed: checkpoint.diagnostics.energy_budget_signed,
            terminal_scaled_residual_inf: terminal,
            iteration_records: newton.iterations.len(),
        });
    }
    let mut time_step_probes = Vec::new();
    for (index, dt) in solver
        .calibration_time_step_levels
        .iter()
        .copied()
        .enumerate()
    {
        let mut variant = card.card().clone();
        variant.identity.run_id = format!("{}-dt-{index}", solver.calibration_id);
        variant.step.dt = dt;
        let (resolved, bytes) = resolve_derived(&variant)?;
        let mut sink = MemoryEvidenceSink::default();
        let result = solve_fixed_gap_card(&resolved, &mut sink);
        if result.disposition != OracleDisposition::Accepted {
            return Err(ResearchError::new(
                "calibration-time-probe-rejected-v1",
                format!("dt {dt} rejected as {:?}", result.disposition),
            ));
        }
        time_step_probes.push(TimeStepProbe {
            derived_run_id: resolved.card().identity.run_id.clone(),
            dt,
            derived_card_bytes: bytes,
            accepted_q1: result.checkpoint.expect("accepted checkpoint").accepted_q1,
        });
    }
    let plateau_state_inf = vector_difference_inf(
        &tolerance_levels[tolerance_levels.len() - 2].accepted_q1,
        &tolerance_levels[tolerance_levels.len() - 1].accepted_q1,
    );
    let time_step_separation_inf = vector_difference_inf(
        &time_step_probes[0].accepted_q1,
        &time_step_probes[time_step_probes.len() - 1].accepted_q1,
    );
    let grid_energy_separation_abs = independent_grid_energy_separation(card)?;
    let independent_floor = time_step_separation_inf.min(grid_energy_separation_abs);
    let plateau_below_independent_changes = independent_floor.is_finite()
        && independent_floor > 0.0
        && plateau_state_inf <= 0.1 * independent_floor;
    Ok(CalibrationStudy {
        contract_id: CALIBRATION_STUDY_ID,
        calibration_id: solver.calibration_id.clone(),
        base_canonical_bytes: std::str::from_utf8(card.canonical_bytes())
            .map_err(|_| {
                ResearchError::new("invalid-calibration-card-v1", "base card is not UTF-8")
            })?
            .into(),
        tolerance_levels,
        time_step_probes,
        plateau_state_inf,
        time_step_separation_inf,
        grid_energy_separation_abs,
        plateau_below_independent_changes,
    })
}

fn resolve_derived(card: &RunCard) -> Result<(ResolvedRunCard, String), ResearchError> {
    let mut text = toml::to_string(&card).map_err(|error| {
        ResearchError::new("calibration-card-serialization-v1", error.to_string())
    })?;
    if !text.ends_with('\n') {
        text.push('\n');
    }
    let resolved = RunCard::parse_and_validate(text.as_bytes())?;
    Ok((resolved, text))
}

fn independent_grid_energy_separation(card: &ResolvedRunCard) -> Result<f64, ResearchError> {
    let material = &card.card().inputs;
    let coarse = free_energy(
        card.grid(),
        &[1.0, 1.0],
        &[0.4, 0.6],
        &[0.0, 0.0],
        material.c_gamma,
        material.ell,
        material.rho0,
        material.delta_rho,
    )?;
    let fine_grid = Grid::new_uniform_equal_area(4, 1, 0.25, card.grid().hy())?;
    let fine = free_energy(
        &fine_grid,
        &[1.0; 4],
        &[0.4, 0.4 + 0.2 / 3.0, 0.4 + 0.4 / 3.0, 0.6],
        &[0.0; 4],
        material.c_gamma,
        material.ell,
        material.rho0,
        material.delta_rho,
    )?;
    Ok((fine - coarse).abs())
}

fn vector_difference_inf(a: &[f64], b: &[f64]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max)
}
