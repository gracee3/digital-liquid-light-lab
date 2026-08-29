use serde::Serialize;

use crate::contract::{FdColumnCard, ResearchError, ResolvedRunCard, RunCard};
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
    pub accepted_energy: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct GridProbe {
    pub contract_id: &'static str,
    pub diagnostic_id: &'static str,
    pub coarse_run_id: String,
    pub coarse_card_bytes: String,
    pub coarse_accepted_q1: Vec<f64>,
    pub coarse_accepted_energy: f64,
    pub fine_run_id: String,
    pub fine_card_bytes: String,
    pub fine_accepted_q1: Vec<f64>,
    pub fine_accepted_energy: f64,
    pub energy_separation_abs: f64,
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
    pub plateau_energy_abs: f64,
    pub time_step_energy_separation_abs: f64,
    pub grid_energy_separation_abs: f64,
    pub grid_probe: GridProbe,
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
        let checkpoint = result.checkpoint.expect("accepted checkpoint");
        time_step_probes.push(TimeStepProbe {
            derived_run_id: resolved.card().identity.run_id.clone(),
            dt,
            derived_card_bytes: bytes,
            accepted_q1: checkpoint.accepted_q1,
            accepted_energy: checkpoint.accepted_energy,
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
    let plateau_energy_abs = (tolerance_levels[tolerance_levels.len() - 2].accepted_energy
        - tolerance_levels[tolerance_levels.len() - 1].accepted_energy)
        .abs();
    let time_step_energy_separation_abs = (time_step_probes[0].accepted_energy
        - time_step_probes[time_step_probes.len() - 1].accepted_energy)
        .abs();
    let grid_probe = solved_grid_energy_separation(card)?;
    let grid_energy_separation_abs = grid_probe.energy_separation_abs;
    let independent_floor = time_step_energy_separation_abs.min(grid_energy_separation_abs);
    let plateau_below_independent_changes = independent_floor.is_finite()
        && independent_floor > 0.0
        && plateau_energy_abs <= 0.1 * independent_floor;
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
        plateau_energy_abs,
        time_step_energy_separation_abs,
        grid_energy_separation_abs,
        grid_probe,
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

fn solved_grid_energy_separation(card: &ResolvedRunCard) -> Result<GridProbe, ResearchError> {
    let mut coarse_card = card.card().clone();
    coarse_card.identity.run_id = format!("{}-grid-coarse", card.card().solver.calibration_id);
    let (coarse, coarse_bytes) = resolve_derived(&coarse_card)?;
    let mut coarse_sink = MemoryEvidenceSink::default();
    let coarse_result = solve_fixed_gap_card(&coarse, &mut coarse_sink);
    if coarse_result.disposition != OracleDisposition::Accepted {
        return Err(ResearchError::new(
            "calibration-grid-probe-rejected-v1",
            format!("coarse solve rejected as {:?}", coarse_result.disposition),
        ));
    }
    let coarse_checkpoint = coarse_result.checkpoint.expect("accepted checkpoint");

    let fine_card = refined_linear_profile_card(card)?;
    let (fine, fine_bytes) = resolve_derived(&fine_card)?;
    let mut fine_sink = MemoryEvidenceSink::default();
    let fine_result = solve_fixed_gap_card(&fine, &mut fine_sink);
    if fine_result.disposition != OracleDisposition::Accepted {
        return Err(ResearchError::new(
            "calibration-grid-probe-rejected-v1",
            format!("fine solve rejected as {:?}", fine_result.disposition),
        ));
    }
    let fine_checkpoint = fine_result.checkpoint.expect("accepted checkpoint");
    let energy_separation_abs =
        (fine_checkpoint.accepted_energy - coarse_checkpoint.accepted_energy).abs();
    if !energy_separation_abs.is_finite() || energy_separation_abs <= 0.0 {
        return Err(ResearchError::new(
            "calibration-grid-probe-unseparated-v1",
            "solved coarse/fine energy diagnostic did not separate",
        ));
    }
    Ok(GridProbe {
        contract_id: "h-wp3-solved-grid-probe-v1",
        diagnostic_id: "accepted-free-energy-absolute-difference-v1",
        coarse_run_id: coarse.card().identity.run_id.clone(),
        coarse_card_bytes: coarse_bytes,
        coarse_accepted_q1: coarse_checkpoint.accepted_q1,
        coarse_accepted_energy: coarse_checkpoint.accepted_energy,
        fine_run_id: fine.card().identity.run_id.clone(),
        fine_card_bytes: fine_bytes,
        fine_accepted_q1: fine_checkpoint.accepted_q1,
        fine_accepted_energy: fine_checkpoint.accepted_energy,
        energy_separation_abs,
    })
}

fn refined_linear_profile_card(card: &ResolvedRunCard) -> Result<RunCard, ResearchError> {
    let mut fine = card.card().clone();
    fine.identity.run_id = format!("{}-grid-fine", card.card().solver.calibration_id);
    fine.grid.nx = 4;
    fine.grid.hx = 0.25;
    fine.step.b_old = vec![1.0; 4];
    fine.step.b_next = vec![1.0; 4];
    fine.step.delta_v = vec![0.0, 0.0, 0.0, -0.0];
    fine.step.dependent_cell = 3;
    fine.step.nondependent_order = vec![0, 1, 2];
    // These are exact cell averages of phi(x)=0.3+0.4*x on the same [0,1] domain
    // represented by the two-cell values [0.4,0.6].
    fine.state.q1_old = vec![0.35, 0.45, 0.55, 0.65];
    fine.inputs.potential = vec![0.0; 4];
    fine.inputs.source = vec![0.0; 4];
    fine.inputs.force = vec![0.0; 13];
    fine.scales.unknown = vec![1.0; 13];
    fine.scales.residual = vec![1.0; 13];
    fine.finite_difference.columns = expanded_fd_columns(card)?;
    Ok(fine)
}

pub fn resized_card_for_test(card: &ResolvedRunCard, nx: usize) -> Result<RunCard, ResearchError> {
    if nx < 2 {
        return Err(ResearchError::new(
            "invalid-derived-card-v1",
            "derived test card requires at least two cells",
        ));
    }
    let mut resized = card.card().clone();
    resized.grid.nx = nx;
    resized.grid.hx = 1.0 / nx as f64;
    resized.step.b_old = vec![1.0; nx];
    resized.step.b_next = vec![1.0; nx];
    resized.step.delta_v = vec![0.0; nx];
    resized.step.delta_v[nx - 1] = -0.0;
    resized.step.dependent_cell = nx - 1;
    resized.step.nondependent_order = (0..nx - 1).collect();
    resized.state.q1_old = (0..nx)
        .map(|index| 0.3 + 0.4 * (index as f64 + 0.5) / nx as f64)
        .collect();
    resized.inputs.potential = vec![0.0; nx];
    resized.inputs.source = vec![0.0; nx];
    let face_count = (nx + 1)
        .checked_add(2 * nx)
        .ok_or_else(|| ResearchError::new("invalid-derived-card-v1", "face overflow"))?;
    resized.inputs.force = vec![0.0; face_count];
    let unknowns = 3 * nx + 1;
    resized.scales.unknown = vec![1.0; unknowns];
    resized.scales.residual = vec![1.0; unknowns];
    resized.finite_difference.columns = expanded_fd_columns_for_n(card, nx)?;
    Ok(resized)
}

fn expanded_fd_columns(card: &ResolvedRunCard) -> Result<Vec<FdColumnCard>, ResearchError> {
    expanded_fd_columns_for_n(card, 4)
}

fn expanded_fd_columns_for_n(
    card: &ResolvedRunCard,
    n: usize,
) -> Result<Vec<FdColumnCard>, ResearchError> {
    let source = &card.card().finite_difference.columns;
    if source.len() < 7 {
        return Err(ResearchError::new(
            "invalid-derived-card-v1",
            "base finite-difference controls are incomplete",
        ));
    }
    let prototype = |index: usize, semantic_id: String| {
        let mut column = source[index].clone();
        column.semantic_id = semantic_id;
        column
    };
    let mut columns = Vec::with_capacity(3 * n + 1);
    for index in 0..n {
        columns.push(prototype(0, format!("q1-next-{index}")));
    }
    for index in 0..n {
        columns.push(prototype(2, format!("mu-bar-q-{index}")));
    }
    for index in 0..n {
        columns.push(prototype(4, format!("pressure-{index}")));
    }
    columns.push(prototype(source.len() - 1, "lambda-p".into()));
    Ok(columns)
}

fn vector_difference_inf(a: &[f64], b: &[f64]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max)
}
