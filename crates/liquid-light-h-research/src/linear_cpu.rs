use faer::linalg::solvers::{PartialPivLu, Solve};
use faer::{Mat, Par, get_global_parallelism, set_global_parallelism};
use serde::Serialize;
use std::cmp::Ordering;

pub const DENSE_LINEAR_RESULT_ID: &str = "h-dense-linear-result-v1";
pub const MAX_DENSE_UNKNOWNS: usize = 769;

#[derive(Debug, Clone, Copy)]
pub struct DenseLinearControls {
    pub minimum_pivot_abs: f64,
    pub minimum_pivot_ratio: f64,
    pub maximum_backward_error: f64,
    pub maximum_factor_residual: f64,
    pub require_condition_estimate: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum LinearDisposition {
    LinearInputNonfinite,
    LinearFactorizationFailed,
    LinearSingularOrRankDeficient,
    LinearSolutionNonfinite,
    LinearResidualExcessive,
    LinearRequiredDiagnosticUnavailable,
    LinearSolveAdmissible,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum ConditionEstimate {
    Computed {
        method: String,
        value: f64,
        provenance: String,
    },
    NotComputed {
        reason: String,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct DenseLinearDiagnostics {
    pub parallelism: &'static str,
    pub matrix_inf_norm: Option<f64>,
    pub rhs_inf_norm: Option<f64>,
    pub solution_inf_norm: Option<f64>,
    pub residual_inf_norm: Option<f64>,
    pub normalized_backward_error: Option<f64>,
    pub pivot_min_abs: Option<f64>,
    pub pivot_max_abs: Option<f64>,
    pub pivot_ratio_heuristic: Option<f64>,
    pub element_growth_heuristic: Option<f64>,
    pub element_growth_label: &'static str,
    pub condition_estimate: ConditionEstimate,
    pub permutation: Option<Vec<usize>>,
    pub permutation_valid: Option<bool>,
    pub factor_residual_inf_norm: Option<f64>,
    pub lower_factor_row_major: Option<Vec<f64>>,
    pub upper_factor_row_major: Option<Vec<f64>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DenseLinearResult {
    pub contract_id: &'static str,
    pub disposition: LinearDisposition,
    pub failure_detail: Option<String>,
    pub solution: Option<Vec<f64>>,
    pub diagnostics: DenseLinearDiagnostics,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FactorArtifactValidation {
    pub permutation_valid: bool,
    pub factor_entries_finite: bool,
    pub factor_residual_inf_norm: Option<f64>,
    pub admissible: bool,
}

/// Validates the project-owned, row-major factor evidence boundary independently
/// of the upstream factor object. The permutation convention is `P * A = L * U`.
pub fn validate_factor_artifacts(
    matrix: &[f64],
    n: usize,
    permutation: &[usize],
    lower: &[f64],
    upper: &[f64],
    maximum_factor_residual: f64,
) -> FactorArtifactValidation {
    let permutation_valid = is_permutation(permutation, n);
    let dimensions_valid = n > 0
        && n.checked_mul(n) == Some(matrix.len())
        && lower.len() == matrix.len()
        && upper.len() == matrix.len();
    let factor_entries_finite = lower.iter().chain(upper).all(|v| v.is_finite());
    if !dimensions_valid
        || !permutation_valid
        || !factor_entries_finite
        || !maximum_factor_residual.is_finite()
        || maximum_factor_residual < 0.0
    {
        return FactorArtifactValidation {
            permutation_valid,
            factor_entries_finite,
            factor_residual_inf_norm: None,
            admissible: false,
        };
    }
    let mut residual = 0.0_f64;
    for i in 0..n {
        let mut row_sum = 0.0;
        for j in 0..n {
            let lu = (0..n)
                .map(|k| lower[i * n + k] * upper[k * n + j])
                .sum::<f64>();
            row_sum += (matrix[permutation[i] * n + j] - lu).abs();
        }
        residual = residual.max(row_sum);
    }
    FactorArtifactValidation {
        permutation_valid,
        factor_entries_finite,
        factor_residual_inf_norm: residual.is_finite().then_some(residual),
        admissible: residual.is_finite() && residual <= maximum_factor_residual,
    }
}

pub fn solve_dense_partial_pivot(
    matrix: &[f64],
    rhs: &[f64],
    controls: DenseLinearControls,
) -> DenseLinearResult {
    let mut diagnostics = empty_diagnostics();
    if rhs.is_empty()
        || rhs.len() > MAX_DENSE_UNKNOWNS
        || rhs.len().checked_mul(rhs.len()) != Some(matrix.len())
        || !controls_valid(controls)
    {
        return rejected(
            LinearDisposition::LinearFactorizationFailed,
            "invalid dense dimensions or controls",
            diagnostics,
        );
    }
    let n = rhs.len();
    if matrix.iter().chain(rhs).any(|v| !v.is_finite()) {
        return rejected(
            LinearDisposition::LinearInputNonfinite,
            "matrix or right-hand side is nonfinite",
            diagnostics,
        );
    }
    diagnostics.matrix_inf_norm = Some(matrix_inf_norm(matrix, n));
    diagnostics.rhs_inf_norm = Some(vector_inf_norm(rhs));

    set_global_parallelism(Par::Seq);
    if get_global_parallelism() != Par::Seq {
        return rejected(
            LinearDisposition::LinearFactorizationFailed,
            "faer global parallelism is not sequential",
            diagnostics,
        );
    }
    let a = Mat::from_fn(n, n, |i, j| matrix[i * n + j]);
    let factor = PartialPivLu::new(a.as_ref());
    let lower_view = factor.L();
    let upper_view = factor.U();
    let lower = flatten_lower(lower_view, n);
    let upper = flatten_upper(upper_view, n);
    let permutation = factor.P().arrays().0.to_vec();
    let pivots = (0..n).map(|i| upper[i * n + i].abs()).collect::<Vec<_>>();
    let pivot_min_abs = pivots.iter().copied().fold(f64::INFINITY, f64::min);
    let pivot_max_abs = pivots.iter().copied().fold(0.0_f64, f64::max);
    let pivot_ratio = if pivot_max_abs == 0.0 {
        0.0
    } else {
        pivot_min_abs / pivot_max_abs
    };
    diagnostics.pivot_min_abs = pivot_min_abs.is_finite().then_some(pivot_min_abs);
    diagnostics.pivot_max_abs = pivot_max_abs.is_finite().then_some(pivot_max_abs);
    diagnostics.pivot_ratio_heuristic = pivot_ratio.is_finite().then_some(pivot_ratio);
    if !pivot_min_abs.is_finite()
        || pivot_min_abs == 0.0
        || pivot_min_abs < controls.minimum_pivot_abs
        || !pivot_ratio.is_finite()
        || pivot_ratio < controls.minimum_pivot_ratio
    {
        diagnostics.permutation = Some(permutation);
        diagnostics.permutation_valid = Some(true);
        diagnostics.lower_factor_row_major = Some(lower);
        diagnostics.upper_factor_row_major = Some(upper);
        return rejected(
            LinearDisposition::LinearSingularOrRankDeficient,
            "pivot rank predicate rejected the factorization",
            diagnostics,
        );
    }
    let validation = validate_factor_artifacts(
        matrix,
        n,
        &permutation,
        &lower,
        &upper,
        controls.maximum_factor_residual,
    );
    diagnostics.permutation = Some(permutation.clone());
    diagnostics.permutation_valid = Some(validation.permutation_valid);
    diagnostics.factor_residual_inf_norm = validation.factor_residual_inf_norm;
    diagnostics.lower_factor_row_major = Some(lower.clone());
    diagnostics.upper_factor_row_major = Some(upper.clone());
    if !validation.factor_entries_finite {
        return rejected(
            LinearDisposition::LinearFactorizationFailed,
            "factor entries are nonfinite",
            diagnostics,
        );
    }
    if !validation.admissible {
        return rejected(
            LinearDisposition::LinearFactorizationFailed,
            "permutation or factor reconstruction failed validation",
            diagnostics,
        );
    }

    let matrix_max_abs = matrix.iter().copied().map(f64::abs).fold(0.0_f64, f64::max);
    let upper_max_abs = upper.iter().copied().map(f64::abs).fold(0.0_f64, f64::max);
    let growth = if matrix_max_abs == 0.0 {
        0.0
    } else {
        upper_max_abs / matrix_max_abs
    };
    diagnostics.element_growth_heuristic = Some(growth);
    if controls.require_condition_estimate {
        return rejected(
            LinearDisposition::LinearRequiredDiagnosticUnavailable,
            "the pinned faer wrapper does not compute a condition estimate",
            diagnostics,
        );
    }

    let rhs_matrix = Mat::from_fn(n, 1, |i, _| rhs[i]);
    let solved = factor.solve(rhs_matrix);
    let solution = (0..n).map(|i| solved[(i, 0)]).collect::<Vec<_>>();
    if solution.iter().any(|v| !v.is_finite()) {
        return rejected(
            LinearDisposition::LinearSolutionNonfinite,
            "linear solution is nonfinite",
            diagnostics,
        );
    }
    let solution_inf_norm = vector_inf_norm(&solution);
    let residual_inf_norm = recomputed_residual_inf(matrix, rhs, &solution, n);
    let matrix_inf_norm = diagnostics.matrix_inf_norm.unwrap_or(f64::INFINITY);
    let rhs_inf_norm = diagnostics.rhs_inf_norm.unwrap_or(f64::INFINITY);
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
    diagnostics.solution_inf_norm = Some(solution_inf_norm);
    diagnostics.residual_inf_norm = Some(residual_inf_norm);
    diagnostics.normalized_backward_error = Some(backward);
    if !residual_inf_norm.is_finite()
        || !backward.is_finite()
        || backward > controls.maximum_backward_error
    {
        return rejected(
            LinearDisposition::LinearResidualExcessive,
            "recomputed residual or normalized backward error was excessive",
            diagnostics,
        );
    }
    DenseLinearResult {
        contract_id: DENSE_LINEAR_RESULT_ID,
        disposition: LinearDisposition::LinearSolveAdmissible,
        failure_detail: None,
        solution: Some(solution),
        diagnostics,
    }
}

fn rejected(
    disposition: LinearDisposition,
    detail: impl Into<String>,
    diagnostics: DenseLinearDiagnostics,
) -> DenseLinearResult {
    DenseLinearResult {
        contract_id: DENSE_LINEAR_RESULT_ID,
        disposition,
        failure_detail: Some(detail.into()),
        solution: None,
        diagnostics,
    }
}

fn empty_diagnostics() -> DenseLinearDiagnostics {
    DenseLinearDiagnostics {
        parallelism: "faer-Par-Seq",
        matrix_inf_norm: None,
        rhs_inf_norm: None,
        solution_inf_norm: None,
        residual_inf_norm: None,
        normalized_backward_error: None,
        pivot_min_abs: None,
        pivot_max_abs: None,
        pivot_ratio_heuristic: None,
        element_growth_heuristic: None,
        element_growth_label: "max-abs-U-over-max-abs-A-heuristic-v1",
        condition_estimate: ConditionEstimate::NotComputed {
            reason: "not provided by pinned faer partial-pivot LU wrapper".into(),
        },
        permutation: None,
        permutation_valid: None,
        factor_residual_inf_norm: None,
        lower_factor_row_major: None,
        upper_factor_row_major: None,
    }
}

fn controls_valid(c: DenseLinearControls) -> bool {
    c.minimum_pivot_abs.is_finite()
        && c.minimum_pivot_abs >= 0.0
        && c.minimum_pivot_ratio.is_finite()
        && c.minimum_pivot_ratio >= 0.0
        && c.maximum_backward_error.is_finite()
        && c.maximum_backward_error >= 0.0
        && c.maximum_factor_residual.is_finite()
        && c.maximum_factor_residual >= 0.0
}

fn flatten_lower(matrix: faer::MatRef<'_, f64>, n: usize) -> Vec<f64> {
    (0..n)
        .flat_map(|i| {
            (0..n).map(move |j| match i.cmp(&j) {
                Ordering::Greater => matrix[(i, j)],
                Ordering::Equal => 1.0,
                Ordering::Less => 0.0,
            })
        })
        .collect()
}

fn flatten_upper(matrix: faer::MatRef<'_, f64>, n: usize) -> Vec<f64> {
    (0..n)
        .flat_map(|i| (0..n).map(move |j| if i <= j { matrix[(i, j)] } else { 0.0 }))
        .collect()
}

fn is_permutation(p: &[usize], n: usize) -> bool {
    if p.len() != n {
        return false;
    }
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
