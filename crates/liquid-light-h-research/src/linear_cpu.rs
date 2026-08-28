use faer::linalg::solvers::{PartialPivLu, Solve};
use faer::{Mat, Par, get_global_parallelism, set_global_parallelism};
use serde::Serialize;

use crate::ResearchError;

pub const DENSE_LINEAR_RESULT_ID: &str = "h-dense-linear-result-v1";
pub const MAX_DENSE_UNKNOWNS: usize = 769;

#[derive(Debug, Clone, Copy)]
pub struct DenseLinearControls {
    pub minimum_pivot_abs: f64,
    pub minimum_pivot_ratio: f64,
    pub maximum_backward_error: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum LinearDisposition {
    Admissible,
    SingularPivot,
    PivotRatioRejected,
    BackwardErrorRejected,
    NonfiniteFactor,
    NonfiniteSolution,
}

#[derive(Debug, Clone, Serialize)]
pub struct DenseLinearDiagnostics {
    pub parallelism: &'static str,
    pub matrix_inf_norm: f64,
    pub rhs_inf_norm: f64,
    pub solution_inf_norm: Option<f64>,
    pub residual_inf_norm: Option<f64>,
    pub normalized_backward_error: Option<f64>,
    pub pivot_min_abs: f64,
    pub pivot_max_abs: f64,
    pub pivot_ratio: f64,
    pub element_growth_heuristic: f64,
    pub element_growth_label: &'static str,
    pub condition_provenance: &'static str,
    pub permutation: Vec<usize>,
    pub lower_factor_row_major: Vec<f64>,
    pub upper_factor_row_major: Vec<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DenseLinearResult {
    pub contract_id: &'static str,
    pub disposition: LinearDisposition,
    pub solution: Option<Vec<f64>>,
    pub diagnostics: DenseLinearDiagnostics,
}

pub fn solve_dense_partial_pivot(
    matrix: &[f64],
    rhs: &[f64],
    controls: DenseLinearControls,
) -> Result<DenseLinearResult, ResearchError> {
    validate_inputs(matrix, rhs, controls)?;
    let n = rhs.len();
    set_global_parallelism(Par::Seq);
    if get_global_parallelism() != Par::Seq {
        return Err(ResearchError::new(
            "linear-parallelism-rejected-v1",
            "faer global parallelism is not sequential",
        ));
    }
    let a = Mat::from_fn(n, n, |i, j| matrix[i * n + j]);
    let factor = PartialPivLu::new(a.as_ref());
    let lower = factor.L();
    let upper = factor.U();
    let lower_factor_row_major = flatten(lower, n);
    let upper_factor_row_major = flatten(upper, n);
    let permutation = factor.P().arrays().0.to_vec();
    if !is_permutation(&permutation, n) {
        return Err(ResearchError::new(
            "linear-invalid-permutation-v1",
            "faer exposed a non-permutation",
        ));
    }
    let pivots = (0..n).map(|i| upper[(i, i)].abs()).collect::<Vec<_>>();
    let pivot_min_abs = pivots.iter().copied().fold(f64::INFINITY, f64::min);
    let pivot_max_abs = pivots.iter().copied().fold(0.0_f64, f64::max);
    let pivot_ratio = if pivot_max_abs == 0.0 {
        0.0
    } else {
        pivot_min_abs / pivot_max_abs
    };
    let matrix_max_abs = matrix.iter().copied().map(f64::abs).fold(0.0_f64, f64::max);
    let upper_max_abs = upper_factor_row_major
        .iter()
        .copied()
        .map(f64::abs)
        .fold(0.0_f64, f64::max);
    let element_growth_heuristic = if matrix_max_abs == 0.0 {
        0.0
    } else {
        upper_max_abs / matrix_max_abs
    };
    let matrix_inf_norm = matrix_inf_norm(matrix, n);
    let rhs_inf_norm = vector_inf_norm(rhs);
    let base_diagnostics =
        |solution_inf_norm, residual_inf_norm, backward| DenseLinearDiagnostics {
            parallelism: "faer-Par-Seq",
            matrix_inf_norm,
            rhs_inf_norm,
            solution_inf_norm,
            residual_inf_norm,
            normalized_backward_error: backward,
            pivot_min_abs,
            pivot_max_abs,
            pivot_ratio,
            element_growth_heuristic,
            element_growth_label: "max-abs-U-over-max-abs-A-heuristic-v1",
            condition_provenance: "not-computed",
            permutation: permutation.clone(),
            lower_factor_row_major: lower_factor_row_major.clone(),
            upper_factor_row_major: upper_factor_row_major.clone(),
        };
    if lower_factor_row_major
        .iter()
        .chain(&upper_factor_row_major)
        .any(|v| !v.is_finite())
    {
        return Ok(rejected(
            LinearDisposition::NonfiniteFactor,
            base_diagnostics(None, None, None),
        ));
    }
    if pivot_min_abs < controls.minimum_pivot_abs || pivot_min_abs == 0.0 {
        return Ok(rejected(
            LinearDisposition::SingularPivot,
            base_diagnostics(None, None, None),
        ));
    }
    if pivot_ratio < controls.minimum_pivot_ratio {
        return Ok(rejected(
            LinearDisposition::PivotRatioRejected,
            base_diagnostics(None, None, None),
        ));
    }
    let rhs_matrix = Mat::from_fn(n, 1, |i, _| rhs[i]);
    let solved = factor.solve(rhs_matrix);
    let solution = (0..n).map(|i| solved[(i, 0)]).collect::<Vec<_>>();
    if solution.iter().any(|v| !v.is_finite()) {
        return Ok(rejected(
            LinearDisposition::NonfiniteSolution,
            base_diagnostics(None, None, None),
        ));
    }
    let solution_inf_norm = vector_inf_norm(&solution);
    let residual_inf_norm = recomputed_residual_inf(matrix, rhs, &solution, n);
    let denominator = matrix_inf_norm * solution_inf_norm + rhs_inf_norm;
    let backward = if denominator == 0.0 {
        if residual_inf_norm == 0.0 {
            0.0
        } else {
            f64::INFINITY
        }
    } else {
        residual_inf_norm / denominator
    };
    let diagnostics = base_diagnostics(
        Some(solution_inf_norm),
        Some(residual_inf_norm),
        Some(backward),
    );
    if !residual_inf_norm.is_finite()
        || !backward.is_finite()
        || backward > controls.maximum_backward_error
    {
        return Ok(rejected(
            LinearDisposition::BackwardErrorRejected,
            diagnostics,
        ));
    }
    Ok(DenseLinearResult {
        contract_id: DENSE_LINEAR_RESULT_ID,
        disposition: LinearDisposition::Admissible,
        solution: Some(solution),
        diagnostics,
    })
}

fn rejected(
    disposition: LinearDisposition,
    diagnostics: DenseLinearDiagnostics,
) -> DenseLinearResult {
    DenseLinearResult {
        contract_id: DENSE_LINEAR_RESULT_ID,
        disposition,
        solution: None,
        diagnostics,
    }
}

fn validate_inputs(
    matrix: &[f64],
    rhs: &[f64],
    c: DenseLinearControls,
) -> Result<(), ResearchError> {
    if rhs.is_empty()
        || rhs.len() > MAX_DENSE_UNKNOWNS
        || rhs.len().checked_mul(rhs.len()) != Some(matrix.len())
    {
        return Err(ResearchError::new(
            "linear-invalid-dimension-v1",
            "matrix must be square within the dense envelope",
        ));
    }
    if matrix.iter().chain(rhs).any(|v| !v.is_finite()) {
        return Err(ResearchError::new(
            "linear-nonfinite-input-v1",
            "matrix and RHS must be finite",
        ));
    }
    if !c.minimum_pivot_abs.is_finite()
        || c.minimum_pivot_abs < 0.0
        || !c.minimum_pivot_ratio.is_finite()
        || c.minimum_pivot_ratio < 0.0
        || !c.maximum_backward_error.is_finite()
        || c.maximum_backward_error < 0.0
    {
        return Err(ResearchError::new(
            "linear-invalid-control-v1",
            "linear controls must be finite and nonnegative",
        ));
    }
    Ok(())
}

fn flatten(matrix: faer::MatRef<'_, f64>, n: usize) -> Vec<f64> {
    (0..n)
        .flat_map(|i| (0..n).map(move |j| matrix[(i, j)]))
        .collect()
}
fn is_permutation(p: &[usize], n: usize) -> bool {
    let mut seen = vec![false; n];
    for &i in p {
        if i >= n || seen[i] {
            return false;
        }
        seen[i] = true;
    }
    true
}
fn vector_inf_norm(x: &[f64]) -> f64 {
    x.iter().copied().map(f64::abs).fold(0.0_f64, f64::max)
}
fn matrix_inf_norm(a: &[f64], n: usize) -> f64 {
    (0..n)
        .map(|i| a[i * n..(i + 1) * n].iter().map(|v| v.abs()).sum::<f64>())
        .fold(0.0, f64::max)
}
fn recomputed_residual_inf(a: &[f64], b: &[f64], x: &[f64], n: usize) -> f64 {
    (0..n)
        .map(|i| ((0..n).map(|j| a[i * n + j] * x[j]).sum::<f64>() - b[i]).abs())
        .fold(0.0, f64::max)
}
