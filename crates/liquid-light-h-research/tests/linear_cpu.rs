use liquid_light_h_research::linear_cpu::{
    DenseLinearControls, LinearDisposition, solve_dense_partial_pivot,
};

fn controls() -> DenseLinearControls {
    DenseLinearControls {
        minimum_pivot_abs: 1e-14,
        minimum_pivot_ratio: 1e-12,
        maximum_backward_error: 1e-12,
    }
}

#[test]
fn pivoted_system_exposes_factors_permutation_and_backward_error() {
    let result = solve_dense_partial_pivot(&[0.0, 2.0, 1.0, 3.0], &[4.0, 7.0], controls()).unwrap();
    assert_eq!(result.disposition, LinearDisposition::Admissible);
    let x = result.solution.unwrap();
    assert!((x[0] - 1.0).abs() < 1e-14 && (x[1] - 2.0).abs() < 1e-14);
    assert_eq!(result.diagnostics.parallelism, "faer-Par-Seq");
    assert_eq!(result.diagnostics.permutation, [1, 0]);
    assert_eq!(result.diagnostics.lower_factor_row_major.len(), 4);
    assert_eq!(result.diagnostics.upper_factor_row_major.len(), 4);
    assert!(result.diagnostics.normalized_backward_error.unwrap() <= 1e-15);
    assert_eq!(result.diagnostics.condition_provenance, "not-computed");
}

#[test]
fn singular_and_policy_rejections_never_return_updates() {
    let singular =
        solve_dense_partial_pivot(&[1.0, 2.0, 2.0, 4.0], &[1.0, 2.0], controls()).unwrap();
    assert_eq!(singular.disposition, LinearDisposition::SingularPivot);
    assert!(singular.solution.is_none());
    let mut strict = controls();
    strict.minimum_pivot_ratio = 0.9;
    let rejected = solve_dense_partial_pivot(&[1e-6, 0.0, 0.0, 1.0], &[1.0, 1.0], strict).unwrap();
    assert_eq!(rejected.disposition, LinearDisposition::PivotRatioRejected);
    assert!(rejected.solution.is_none());
}

#[test]
fn invalid_inputs_and_dense_envelope_fail_before_factorization() {
    assert_eq!(
        solve_dense_partial_pivot(&[f64::NAN], &[1.0], controls())
            .unwrap_err()
            .reason,
        "linear-nonfinite-input-v1"
    );
    assert_eq!(
        solve_dense_partial_pivot(&[1.0, 2.0], &[1.0], controls())
            .unwrap_err()
            .reason,
        "linear-invalid-dimension-v1"
    );
    assert_eq!(
        solve_dense_partial_pivot(&[], &[], controls())
            .unwrap_err()
            .reason,
        "linear-invalid-dimension-v1"
    );
}
