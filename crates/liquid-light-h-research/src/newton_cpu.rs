use serde::Serialize;

use crate::ResearchError;
use crate::jacobian_cpu::DenseJacobian;
use crate::linear_cpu::{
    DenseLinearControls, DenseLinearDiagnostics, LinearDisposition, solve_dense_partial_pivot,
};

pub const NEWTON_RESULT_ID: &str = "h-damped-newton-result-v1";
pub const MAX_NEWTON_ITERATIONS: usize = 50;

#[derive(Debug, Clone)]
pub struct NewtonControls {
    pub cell_count: usize,
    pub maximum_iterations: usize,
    pub maximum_line_search_trials: usize,
    pub armijo_c: f64,
    pub residual_absolute_tolerances: [f64; 4],
    pub residual_relative_tolerances: [f64; 4],
    pub update_absolute_tolerances: [f64; 4],
    pub update_relative_tolerances: [f64; 4],
    pub stagnation_window: usize,
    pub minimum_relative_merit_reduction: f64,
    pub linear: DenseLinearControls,
}

#[derive(Debug, Clone)]
pub struct NewtonResidual {
    pub raw: Vec<f64>,
    pub scaled: Vec<f64>,
}

impl NewtonResidual {
    pub fn identical(values: Vec<f64>) -> Self {
        Self {
            raw: values.clone(),
            scaled: values,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum NewtonDisposition {
    Accepted,
    InadmissibleBaseState,
    InadmissibleTrial,
    FdFailure,
    LinearFailure,
    LineSearchExhausted,
    Stagnation,
    IterationCap,
    NonfiniteState,
}

#[derive(Debug, Clone, Serialize)]
pub struct LineSearchEvidence {
    pub trial_index: usize,
    pub alpha: f64,
    pub raw_residual_block_inf: Option<[f64; 4]>,
    pub scaled_residual_block_inf: Option<[f64; 4]>,
    pub merit: Option<f64>,
    pub outcome: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NewtonIterationEvidence {
    pub iteration: usize,
    pub base_merit: Option<f64>,
    pub raw_residual_block_inf: Option<[f64; 4]>,
    pub scaled_residual_block_inf: Option<[f64; 4]>,
    pub scaled_update_block_inf: [f64; 4],
    pub line_search: Vec<LineSearchEvidence>,
    pub linear_disposition: Option<LinearDisposition>,
    pub linear_diagnostics: Option<DenseLinearDiagnostics>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NewtonTerminalEvidence {
    pub state: Vec<f64>,
    pub raw_residual_block_inf: Option<[f64; 4]>,
    pub scaled_residual_block_inf: Option<[f64; 4]>,
    pub scaled_update_block_inf: [f64; 4],
    pub merit: Option<f64>,
    pub outcome: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NewtonResult {
    pub contract_id: &'static str,
    pub disposition: NewtonDisposition,
    pub accepted_state: Option<Vec<f64>>,
    pub failure_code: Option<String>,
    pub iterations: Vec<NewtonIterationEvidence>,
    pub terminal: NewtonTerminalEvidence,
}

pub fn solve_damped_newton<E, J>(
    initial: &[f64],
    unknown_scales: &[f64],
    controls: &NewtonControls,
    mut evaluate: E,
    mut jacobian: J,
) -> Result<NewtonResult, ResearchError>
where
    E: FnMut(&[f64]) -> Result<NewtonResidual, ResearchError>,
    J: FnMut(&[f64]) -> Result<DenseJacobian, ResearchError>,
{
    validate_controls(initial, unknown_scales, controls)?;
    let mut current = initial.to_vec();
    let mut last_update = [0.0; 4];
    let mut evidence = Vec::new();
    let mut accepted_merits: Vec<f64> = Vec::new();
    let mut initial_residual_blocks = None;
    let state_reference = block_inf(initial, controls.cell_count);

    for iteration in 0..=controls.maximum_iterations {
        let residual = match evaluate(&current) {
            Ok(value) if valid_residual(&value, current.len()) => value,
            Ok(_) => {
                return Ok(failed(
                    NewtonDisposition::NonfiniteState,
                    "newton-base-residual-nonfinite-v1",
                    current,
                    None,
                    last_update,
                    evidence,
                ));
            }
            Err(error) => {
                let (disposition, code) = classify_base_error(&error);
                return Ok(failed(
                    disposition,
                    code,
                    current,
                    None,
                    last_update,
                    evidence,
                ));
            }
        };
        let raw_blocks = block_inf(&residual.raw, controls.cell_count);
        let scaled_blocks = block_inf(&residual.scaled, controls.cell_count);
        let merit = 0.5 * residual.scaled.iter().map(|v| v * v).sum::<f64>();
        if !merit.is_finite() {
            return Ok(failed(
                NewtonDisposition::NonfiniteState,
                "newton-merit-nonfinite-v1",
                current,
                Some((&raw_blocks, &scaled_blocks, merit)),
                last_update,
                evidence,
            ));
        }
        let initial_blocks = *initial_residual_blocks.get_or_insert(scaled_blocks);
        if meets(
            &scaled_blocks,
            &controls.residual_absolute_tolerances,
            &controls.residual_relative_tolerances,
            &initial_blocks,
        ) && meets(
            &last_update,
            &controls.update_absolute_tolerances,
            &controls.update_relative_tolerances,
            &state_reference,
        ) {
            evidence.push(base_evidence(
                iteration,
                merit,
                raw_blocks,
                scaled_blocks,
                last_update,
            ));
            return Ok(NewtonResult {
                contract_id: NEWTON_RESULT_ID,
                disposition: NewtonDisposition::Accepted,
                accepted_state: Some(current.clone()),
                failure_code: None,
                iterations: evidence,
                terminal: terminal(
                    current,
                    Some((&raw_blocks, &scaled_blocks, merit)),
                    last_update,
                    "newton-accepted-v1",
                ),
            });
        }

        if accepted_merits.len() >= controls.stagnation_window {
            let old = accepted_merits[accepted_merits.len() - controls.stagnation_window];
            let relative = if old == 0.0 { 0.0 } else { (old - merit) / old };
            if !relative.is_finite() || relative < controls.minimum_relative_merit_reduction {
                evidence.push(base_evidence(
                    iteration,
                    merit,
                    raw_blocks,
                    scaled_blocks,
                    last_update,
                ));
                return Ok(failed(
                    NewtonDisposition::Stagnation,
                    "newton-stagnation-v1",
                    current,
                    Some((&raw_blocks, &scaled_blocks, merit)),
                    last_update,
                    evidence,
                ));
            }
        }
        if iteration == controls.maximum_iterations {
            evidence.push(base_evidence(
                iteration,
                merit,
                raw_blocks,
                scaled_blocks,
                last_update,
            ));
            return Ok(failed(
                NewtonDisposition::IterationCap,
                "newton-iteration-cap-v1",
                current,
                Some((&raw_blocks, &scaled_blocks, merit)),
                last_update,
                evidence,
            ));
        }

        let jac = match jacobian(&current) {
            Ok(value)
                if value.rows == current.len()
                    && value.columns == current.len()
                    && value.data.iter().all(|v| v.is_finite()) =>
            {
                value
            }
            Ok(_) => {
                evidence.push(base_evidence(
                    iteration,
                    merit,
                    raw_blocks,
                    scaled_blocks,
                    last_update,
                ));
                return Ok(failed(
                    NewtonDisposition::FdFailure,
                    "newton-jacobian-invalid-v1",
                    current,
                    Some((&raw_blocks, &scaled_blocks, merit)),
                    last_update,
                    evidence,
                ));
            }
            Err(error) => {
                evidence.push(base_evidence(
                    iteration,
                    merit,
                    raw_blocks,
                    scaled_blocks,
                    last_update,
                ));
                return Ok(failed(
                    NewtonDisposition::FdFailure,
                    error.reason,
                    current,
                    Some((&raw_blocks, &scaled_blocks, merit)),
                    last_update,
                    evidence,
                ));
            }
        };
        let rhs = residual.scaled.iter().map(|v| -*v).collect::<Vec<_>>();
        let linear = solve_dense_partial_pivot(&jac.data, &rhs, controls.linear);
        let linear_disposition = linear.disposition.clone();
        let linear_diagnostics = linear.diagnostics.clone();
        let Some(delta_scaled) = linear.solution else {
            evidence.push(NewtonIterationEvidence {
                iteration,
                base_merit: Some(merit),
                raw_residual_block_inf: Some(raw_blocks),
                scaled_residual_block_inf: Some(scaled_blocks),
                scaled_update_block_inf: last_update,
                line_search: Vec::new(),
                linear_disposition: Some(linear_disposition.clone()),
                linear_diagnostics: Some(linear_diagnostics),
            });
            return Ok(failed(
                NewtonDisposition::LinearFailure,
                linear_code(&linear_disposition),
                current,
                Some((&raw_blocks, &scaled_blocks, merit)),
                last_update,
                evidence,
            ));
        };

        let residual_norm_sq = 2.0 * merit;
        let mut line_search = Vec::new();
        let mut admitted = None;
        let mut domain_rejections = 0;
        let mut nonfinite_rejections = 0;
        let mut finite_armijo_rejections = 0;
        for trial_index in 0..controls.maximum_line_search_trials {
            let alpha = (0..trial_index).fold(1.0, |value, _| 0.5 * value);
            let trial = current
                .iter()
                .zip(unknown_scales)
                .zip(&delta_scaled)
                .map(|((&x, &scale), &dy)| x + alpha * scale * dy)
                .collect::<Vec<_>>();
            if trial.iter().any(|v| !v.is_finite()) {
                nonfinite_rejections += 1;
                line_search.push(trial_evidence(
                    trial_index,
                    alpha,
                    None,
                    "newton-trial-state-nonfinite-v1",
                ));
                continue;
            }
            match evaluate(&trial) {
                Ok(value) if valid_residual(&value, current.len()) => {
                    let trial_raw = block_inf(&value.raw, controls.cell_count);
                    let trial_scaled = block_inf(&value.scaled, controls.cell_count);
                    let trial_merit = 0.5 * value.scaled.iter().map(|v| v * v).sum::<f64>();
                    if trial_merit.is_finite()
                        && trial_merit <= merit - controls.armijo_c * alpha * residual_norm_sq
                    {
                        line_search.push(LineSearchEvidence {
                            trial_index,
                            alpha,
                            raw_residual_block_inf: Some(trial_raw),
                            scaled_residual_block_inf: Some(trial_scaled),
                            merit: Some(trial_merit),
                            outcome: "newton-armijo-admissible-v1".into(),
                        });
                        admitted = Some(trial);
                        break;
                    }
                    finite_armijo_rejections += 1;
                    line_search.push(LineSearchEvidence {
                        trial_index,
                        alpha,
                        raw_residual_block_inf: Some(trial_raw),
                        scaled_residual_block_inf: Some(trial_scaled),
                        merit: trial_merit.is_finite().then_some(trial_merit),
                        outcome: if trial_merit.is_finite() {
                            "newton-armijo-rejected-v1".into()
                        } else {
                            nonfinite_rejections += 1;
                            "newton-trial-merit-nonfinite-v1".into()
                        },
                    });
                }
                Ok(_) => {
                    nonfinite_rejections += 1;
                    line_search.push(trial_evidence(
                        trial_index,
                        alpha,
                        None,
                        "newton-trial-residual-nonfinite-v1",
                    ));
                }
                Err(error) => {
                    if error.reason.contains("nonfinite") {
                        nonfinite_rejections += 1;
                    } else {
                        domain_rejections += 1;
                    }
                    line_search.push(trial_evidence(trial_index, alpha, None, error.reason));
                }
            }
        }
        let Some(next) = admitted else {
            evidence.push(NewtonIterationEvidence {
                iteration,
                base_merit: Some(merit),
                raw_residual_block_inf: Some(raw_blocks),
                scaled_residual_block_inf: Some(scaled_blocks),
                scaled_update_block_inf: last_update,
                line_search,
                linear_disposition: Some(linear_disposition),
                linear_diagnostics: Some(linear_diagnostics),
            });
            let (disposition, code) = if finite_armijo_rejections > 0 {
                (
                    NewtonDisposition::LineSearchExhausted,
                    "newton-line-search-exhausted-v1",
                )
            } else if domain_rejections > 0 {
                (
                    NewtonDisposition::InadmissibleTrial,
                    "newton-all-trials-inadmissible-v1",
                )
            } else if nonfinite_rejections > 0 {
                (
                    NewtonDisposition::NonfiniteState,
                    "newton-all-trials-nonfinite-v1",
                )
            } else {
                (
                    NewtonDisposition::LineSearchExhausted,
                    "newton-line-search-exhausted-v1",
                )
            };
            return Ok(failed(
                disposition,
                code,
                current,
                Some((&raw_blocks, &scaled_blocks, merit)),
                last_update,
                evidence,
            ));
        };
        let alpha = line_search.last().map_or(1.0, |trial| trial.alpha);
        last_update = block_inf(
            &delta_scaled.iter().map(|v| alpha * v).collect::<Vec<_>>(),
            controls.cell_count,
        );
        evidence.push(NewtonIterationEvidence {
            iteration,
            base_merit: Some(merit),
            raw_residual_block_inf: Some(raw_blocks),
            scaled_residual_block_inf: Some(scaled_blocks),
            scaled_update_block_inf: last_update,
            line_search,
            linear_disposition: Some(linear_disposition),
            linear_diagnostics: Some(linear_diagnostics),
        });
        accepted_merits.push(merit);
        current = next;
    }
    unreachable!()
}

fn valid_residual(value: &NewtonResidual, dimension: usize) -> bool {
    value.raw.len() == dimension
        && value.scaled.len() == dimension
        && value.raw.iter().chain(&value.scaled).all(|v| v.is_finite())
}

fn classify_base_error(error: &ResearchError) -> (NewtonDisposition, &'static str) {
    if error.reason.contains("nonfinite") {
        (
            NewtonDisposition::NonfiniteState,
            "newton-base-state-nonfinite-v1",
        )
    } else {
        (
            NewtonDisposition::InadmissibleBaseState,
            "newton-base-state-inadmissible-v1",
        )
    }
}

fn linear_code(disposition: &LinearDisposition) -> &'static str {
    match disposition {
        LinearDisposition::LinearInputNonfinite => "linear-input-nonfinite",
        LinearDisposition::LinearFactorizationFailed => "linear-factorization-failed",
        LinearDisposition::LinearSingularOrRankDeficient => "linear-singular-or-rank-deficient",
        LinearDisposition::LinearSolutionNonfinite => "linear-solution-nonfinite",
        LinearDisposition::LinearResidualExcessive => "linear-residual-excessive",
        LinearDisposition::LinearRequiredDiagnosticUnavailable => {
            "linear-required-diagnostic-unavailable"
        }
        LinearDisposition::LinearSolveAdmissible => "linear-solve-admissible",
    }
}

fn trial_evidence(
    trial_index: usize,
    alpha: f64,
    merit: Option<f64>,
    outcome: impl Into<String>,
) -> LineSearchEvidence {
    LineSearchEvidence {
        trial_index,
        alpha,
        raw_residual_block_inf: None,
        scaled_residual_block_inf: None,
        merit,
        outcome: outcome.into(),
    }
}

fn base_evidence(
    iteration: usize,
    merit: f64,
    raw: [f64; 4],
    scaled: [f64; 4],
    update: [f64; 4],
) -> NewtonIterationEvidence {
    NewtonIterationEvidence {
        iteration,
        base_merit: Some(merit),
        raw_residual_block_inf: Some(raw),
        scaled_residual_block_inf: Some(scaled),
        scaled_update_block_inf: update,
        line_search: Vec::new(),
        linear_disposition: None,
        linear_diagnostics: None,
    }
}

fn terminal(
    state: Vec<f64>,
    residual: Option<(&[f64; 4], &[f64; 4], f64)>,
    update: [f64; 4],
    outcome: impl Into<String>,
) -> NewtonTerminalEvidence {
    NewtonTerminalEvidence {
        state,
        raw_residual_block_inf: residual.map(|(raw, _, _)| *raw),
        scaled_residual_block_inf: residual.map(|(_, scaled, _)| *scaled),
        scaled_update_block_inf: update,
        merit: residual.map(|(_, _, merit)| merit),
        outcome: outcome.into(),
    }
}

fn failed(
    disposition: NewtonDisposition,
    code: &str,
    state: Vec<f64>,
    residual: Option<(&[f64; 4], &[f64; 4], f64)>,
    update: [f64; 4],
    iterations: Vec<NewtonIterationEvidence>,
) -> NewtonResult {
    NewtonResult {
        contract_id: NEWTON_RESULT_ID,
        disposition,
        accepted_state: None,
        failure_code: Some(code.into()),
        iterations,
        terminal: terminal(state, residual, update, code),
    }
}

fn meets(
    values: &[f64; 4],
    absolute: &[f64; 4],
    relative: &[f64; 4],
    reference: &[f64; 4],
) -> bool {
    values
        .iter()
        .zip(absolute)
        .zip(relative)
        .zip(reference)
        .all(|(((value, absolute), relative), reference)| {
            *value <= *absolute + *relative * reference.abs()
        })
}

fn block_inf(values: &[f64], n: usize) -> [f64; 4] {
    let range_max = |start: usize, end: usize| {
        values[start..end]
            .iter()
            .map(|v| v.abs())
            .fold(0.0_f64, f64::max)
    };
    [
        range_max(0, n),
        range_max(n, 2 * n),
        range_max(2 * n, 3 * n),
        values[3 * n].abs(),
    ]
}

fn validate_controls(
    initial: &[f64],
    scales: &[f64],
    c: &NewtonControls,
) -> Result<(), ResearchError> {
    if c.cell_count == 0
        || c.cell_count.checked_mul(3).and_then(|x| x.checked_add(1)) != Some(initial.len())
        || scales.len() != initial.len()
        || initial.iter().any(|v| !v.is_finite())
        || scales.iter().any(|v| !v.is_finite() || *v <= 0.0)
    {
        return Err(ResearchError::new(
            "invalid-newton-dimension-v1",
            "state/scales do not match 3N+1",
        ));
    }
    if c.maximum_iterations == 0
        || c.maximum_iterations > MAX_NEWTON_ITERATIONS
        || c.maximum_line_search_trials == 0
        || c.stagnation_window == 0
        || !c.armijo_c.is_finite()
        || c.armijo_c <= 0.0
        || c.armijo_c >= 1.0
        || c.residual_absolute_tolerances
            .iter()
            .chain(&c.residual_relative_tolerances)
            .chain(&c.update_absolute_tolerances)
            .chain(&c.update_relative_tolerances)
            .any(|v| !v.is_finite() || *v < 0.0)
        || !c.minimum_relative_merit_reduction.is_finite()
        || c.minimum_relative_merit_reduction < 0.0
    {
        return Err(ResearchError::new(
            "invalid-newton-control-v1",
            "Newton controls violate their domain",
        ));
    }
    Ok(())
}
