use serde::Serialize;

use crate::ResearchError;
use crate::jacobian_cpu::DenseJacobian;
use crate::linear_cpu::{
    DenseLinearControls, DenseLinearDiagnostics, LinearDisposition, solve_dense_partial_pivot,
};

pub const NEWTON_RESULT_ID: &str = "h-damped-newton-result-v1";

#[derive(Debug, Clone)]
pub struct NewtonControls {
    pub cell_count: usize,
    pub maximum_iterations: usize,
    pub maximum_line_search_trials: usize,
    pub armijo_c: f64,
    pub residual_tolerances: [f64; 4],
    pub update_tolerances: [f64; 4],
    pub stagnation_window: usize,
    pub minimum_relative_merit_reduction: f64,
    pub linear: DenseLinearControls,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum NewtonDisposition {
    Accepted,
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
    pub merit: Option<f64>,
    pub outcome: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NewtonIterationEvidence {
    pub iteration: usize,
    pub base_merit: f64,
    pub residual_block_inf: [f64; 4],
    pub scaled_update_block_inf: [f64; 4],
    pub line_search: Vec<LineSearchEvidence>,
    pub linear_disposition: Option<LinearDisposition>,
    pub linear_diagnostics: Option<DenseLinearDiagnostics>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NewtonResult {
    pub contract_id: &'static str,
    pub disposition: NewtonDisposition,
    pub accepted_state: Option<Vec<f64>>,
    pub failure_code: Option<String>,
    pub iterations: Vec<NewtonIterationEvidence>,
}

pub fn solve_damped_newton<E, J>(
    initial: &[f64],
    unknown_scales: &[f64],
    controls: &NewtonControls,
    mut evaluate: E,
    mut jacobian: J,
) -> Result<NewtonResult, ResearchError>
where
    E: FnMut(&[f64]) -> Result<Vec<f64>, ResearchError>,
    J: FnMut(&[f64]) -> Result<DenseJacobian, ResearchError>,
{
    validate_controls(initial, unknown_scales, controls)?;
    let mut current = initial.to_vec();
    let mut last_update = [0.0; 4];
    let mut evidence = Vec::new();
    let mut merit_history = Vec::new();
    for iteration in 0..=controls.maximum_iterations {
        let residual = match evaluate(&current) {
            Ok(v) if v.len() == current.len() && v.iter().all(|x| x.is_finite()) => v,
            Ok(_) => {
                return Ok(failed(
                    NewtonDisposition::NonfiniteState,
                    "nonfinite-residual-v1",
                    evidence,
                ));
            }
            Err(e) => {
                return Ok(failed(
                    NewtonDisposition::NonfiniteState,
                    e.reason,
                    evidence,
                ));
            }
        };
        let residual_blocks = block_inf(&residual, controls.cell_count);
        let merit = 0.5 * residual.iter().map(|v| v * v).sum::<f64>();
        if !merit.is_finite() {
            return Ok(failed(
                NewtonDisposition::NonfiniteState,
                "nonfinite-merit-v1",
                evidence,
            ));
        }
        if meets(&residual_blocks, &controls.residual_tolerances)
            && meets(&last_update, &controls.update_tolerances)
        {
            return Ok(NewtonResult {
                contract_id: NEWTON_RESULT_ID,
                disposition: NewtonDisposition::Accepted,
                accepted_state: Some(current),
                failure_code: None,
                iterations: evidence,
            });
        }
        if iteration == controls.maximum_iterations {
            return Ok(failed(
                NewtonDisposition::IterationCap,
                "newton-iteration-cap-v1",
                evidence,
            ));
        }
        let jac = match jacobian(&current) {
            Ok(j) if j.rows == current.len() && j.columns == current.len() => j,
            Ok(_) => {
                return Err(ResearchError::new(
                    "newton-jacobian-dimension-v1",
                    "Jacobian is not square with the state",
                ));
            }
            Err(e) => return Ok(failed(NewtonDisposition::FdFailure, e.reason, evidence)),
        };
        let rhs = residual.iter().map(|v| -*v).collect::<Vec<_>>();
        let linear = solve_dense_partial_pivot(&jac.data, &rhs, controls.linear)?;
        let linear_disposition = linear.disposition.clone();
        let linear_diagnostics = linear.diagnostics.clone();
        let Some(delta_scaled) = linear.solution else {
            evidence.push(NewtonIterationEvidence {
                iteration,
                base_merit: merit,
                residual_block_inf: residual_blocks,
                scaled_update_block_inf: last_update,
                line_search: Vec::new(),
                linear_disposition: Some(linear_disposition),
                linear_diagnostics: Some(linear_diagnostics),
            });
            return Ok(failed(
                NewtonDisposition::LinearFailure,
                "newton-linear-failure-v1",
                evidence,
            ));
        };
        let residual_norm_sq = 2.0 * merit;
        let mut line_search = Vec::new();
        let mut admitted = None;
        for trial_index in 0..controls.maximum_line_search_trials {
            let alpha = (0..trial_index).fold(1.0, |value, _| 0.5 * value);
            let trial = current
                .iter()
                .zip(unknown_scales)
                .zip(&delta_scaled)
                .map(|((&x, &scale), &dy)| x + alpha * scale * dy)
                .collect::<Vec<_>>();
            if trial.iter().any(|v| !v.is_finite()) {
                line_search.push(LineSearchEvidence {
                    trial_index,
                    alpha,
                    merit: None,
                    outcome: "nonfinite-trial-v1".into(),
                });
                continue;
            }
            match evaluate(&trial) {
                Ok(r) if r.len() == current.len() && r.iter().all(|v| v.is_finite()) => {
                    let trial_merit = 0.5 * r.iter().map(|v| v * v).sum::<f64>();
                    if trial_merit <= merit - controls.armijo_c * alpha * residual_norm_sq {
                        line_search.push(LineSearchEvidence {
                            trial_index,
                            alpha,
                            merit: Some(trial_merit),
                            outcome: "armijo-admissible-v1".into(),
                        });
                        admitted = Some((trial, trial_merit, alpha));
                        break;
                    }
                    line_search.push(LineSearchEvidence {
                        trial_index,
                        alpha,
                        merit: Some(trial_merit),
                        outcome: "armijo-rejected-v1".into(),
                    });
                }
                Ok(_) => line_search.push(LineSearchEvidence {
                    trial_index,
                    alpha,
                    merit: None,
                    outcome: "nonfinite-trial-residual-v1".into(),
                }),
                Err(e) => line_search.push(LineSearchEvidence {
                    trial_index,
                    alpha,
                    merit: None,
                    outcome: e.reason.into(),
                }),
            }
        }
        let Some((next, next_merit, alpha)) = admitted else {
            evidence.push(NewtonIterationEvidence {
                iteration,
                base_merit: merit,
                residual_block_inf: residual_blocks,
                scaled_update_block_inf: last_update,
                line_search,
                linear_disposition: Some(linear_disposition),
                linear_diagnostics: Some(linear_diagnostics),
            });
            return Ok(failed(
                NewtonDisposition::LineSearchExhausted,
                "newton-line-search-exhausted-v1",
                evidence,
            ));
        };
        last_update = block_inf(
            &delta_scaled.iter().map(|v| alpha * v).collect::<Vec<_>>(),
            controls.cell_count,
        );
        evidence.push(NewtonIterationEvidence {
            iteration,
            base_merit: merit,
            residual_block_inf: residual_blocks,
            scaled_update_block_inf: last_update,
            line_search,
            linear_disposition: Some(linear_disposition),
            linear_diagnostics: Some(linear_diagnostics),
        });
        merit_history.push(merit);
        current = next;
        if merit_history.len() >= controls.stagnation_window {
            let old = merit_history[merit_history.len() - controls.stagnation_window];
            let relative = if old == 0.0 {
                0.0
            } else {
                (old - next_merit) / old
            };
            if !relative.is_finite() || relative < controls.minimum_relative_merit_reduction {
                return Ok(failed(
                    NewtonDisposition::Stagnation,
                    "newton-stagnation-v1",
                    evidence,
                ));
            }
        }
    }
    unreachable!()
}

fn failed(
    disposition: NewtonDisposition,
    code: &str,
    iterations: Vec<NewtonIterationEvidence>,
) -> NewtonResult {
    NewtonResult {
        contract_id: NEWTON_RESULT_ID,
        disposition,
        accepted_state: None,
        failure_code: Some(code.into()),
        iterations,
    }
}
fn meets(values: &[f64; 4], tolerances: &[f64; 4]) -> bool {
    values.iter().zip(tolerances).all(|(v, t)| v <= t)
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
        || c.maximum_line_search_trials == 0
        || c.stagnation_window == 0
        || !c.armijo_c.is_finite()
        || c.armijo_c <= 0.0
        || c.armijo_c >= 1.0
        || c.residual_tolerances
            .iter()
            .chain(&c.update_tolerances)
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
