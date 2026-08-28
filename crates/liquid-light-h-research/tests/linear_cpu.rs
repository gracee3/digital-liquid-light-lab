use liquid_light_h_research::linear_cpu::{
    ConditionEstimate, DenseLinearControls, LinearDisposition, solve_dense_partial_pivot,
    validate_factor_artifacts,
};

fn controls() -> DenseLinearControls {
    DenseLinearControls {
        minimum_pivot_abs: 1e-14,
        minimum_pivot_ratio: 1e-12,
        maximum_backward_error: 1e-12,
        maximum_factor_residual: 1e-12,
        require_condition_estimate: false,
    }
}

#[test]
fn pivoted_system_exposes_validated_factors_permutation_and_backward_error() {
    let identity = solve_dense_partial_pivot(&[1.0, 0.0, 0.0, 1.0], &[1.0, 1.0], controls());
    assert_eq!(
        identity.disposition,
        LinearDisposition::LinearSolveAdmissible,
        "{identity:?}"
    );
    let result = solve_dense_partial_pivot(&[0.0, 2.0, 1.0, 3.0], &[4.0, 7.0], controls());
    assert_eq!(result.disposition, LinearDisposition::LinearSolveAdmissible);
    let x = result.solution.unwrap();
    assert!((x[0] - 1.0).abs() < 1e-14 && (x[1] - 2.0).abs() < 1e-14);
    assert_eq!(result.diagnostics.parallelism, "faer-Par-Seq");
    assert_eq!(result.diagnostics.permutation, Some(vec![1, 0]));
    assert_eq!(result.diagnostics.permutation_valid, Some(true));
    assert_eq!(
        result
            .diagnostics
            .lower_factor_row_major
            .as_ref()
            .unwrap()
            .len(),
        4
    );
    assert!(result.diagnostics.normalized_backward_error.unwrap() <= 1e-15);
    assert!(matches!(
        result.diagnostics.condition_estimate,
        ConditionEstimate::NotComputed { .. }
    ));
}

#[test]
fn stable_input_rank_and_required_diagnostic_outcomes_return_no_update() {
    let nonfinite = solve_dense_partial_pivot(&[f64::NAN], &[1.0], controls());
    assert_eq!(
        nonfinite.disposition,
        LinearDisposition::LinearInputNonfinite
    );
    let invalid = solve_dense_partial_pivot(&[1.0, 2.0], &[1.0], controls());
    assert_eq!(
        invalid.disposition,
        LinearDisposition::LinearFactorizationFailed
    );
    let singular = solve_dense_partial_pivot(&[1.0, 2.0, 2.0, 4.0], &[1.0, 2.0], controls());
    assert_eq!(
        singular.disposition,
        LinearDisposition::LinearSingularOrRankDeficient
    );
    let mut condition_required = controls();
    condition_required.require_condition_estimate = true;
    let unavailable = solve_dense_partial_pivot(&[1.0], &[2.0], condition_required);
    assert_eq!(
        unavailable.disposition,
        LinearDisposition::LinearRequiredDiagnosticUnavailable
    );
    for result in [nonfinite, invalid, singular, unavailable] {
        assert!(result.solution.is_none());
        assert!(result.failure_detail.is_some());
    }
}

#[test]
fn invalid_permutation_factor_and_reconstruction_are_independently_rejected() {
    let a = [2.0, 0.0, 0.0, 3.0];
    let l = [1.0, 0.0, 0.0, 1.0];
    let u = a;
    let valid = validate_factor_artifacts(&a, 2, &[0, 1], &l, &u, 0.0);
    assert!(valid.admissible);
    let permutation = validate_factor_artifacts(&a, 2, &[0, 0], &l, &u, 0.0);
    assert!(!permutation.permutation_valid && !permutation.admissible);
    let nonfinite = validate_factor_artifacts(&a, 2, &[0, 1], &[1.0, 0.0, 0.0, f64::NAN], &u, 0.0);
    assert!(!nonfinite.factor_entries_finite && !nonfinite.admissible);
    let inconsistent = validate_factor_artifacts(&a, 2, &[0, 1], &l, &[2.0, 0.0, 0.0, 4.0], 0.0);
    assert!(!inconsistent.admissible);
}

#[test]
fn excessive_backward_error_is_a_stable_rejection() {
    let mut strict = controls();
    strict.maximum_backward_error = 0.0;
    let result = solve_dense_partial_pivot(
        &[0.10, 0.20, 0.30, 0.40, 1.10, -0.30, 0.70, 0.20, 0.90],
        &[0.17, -0.33, 0.81],
        strict,
    );
    assert_eq!(
        result.disposition,
        LinearDisposition::LinearResidualExcessive
    );
    assert!(result.solution.is_none());
}

#[test]
fn nonfinite_solution_is_never_admitted() {
    let mut permissive = controls();
    permissive.minimum_pivot_abs = 0.0;
    permissive.minimum_pivot_ratio = 0.0;
    permissive.maximum_factor_residual = 1.0;
    let result = solve_dense_partial_pivot(&[1e-308], &[1e308], permissive);
    assert_ne!(result.disposition, LinearDisposition::LinearSolveAdmissible);
    assert!(result.solution.is_none());
    assert!(matches!(
        result.disposition,
        LinearDisposition::LinearSolutionNonfinite
            | LinearDisposition::LinearSingularOrRankDeficient
    ));
}
