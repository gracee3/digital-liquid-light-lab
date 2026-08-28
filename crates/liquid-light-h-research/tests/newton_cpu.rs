use liquid_light_h_research::jacobian_cpu::{
    DenseJacobian, FdBlockControl, FdControls, finite_difference_jacobian,
};
use liquid_light_h_research::linear_cpu::DenseLinearControls;
use liquid_light_h_research::newton_cpu::{NewtonControls, NewtonDisposition, solve_damped_newton};

fn newton_controls() -> NewtonControls {
    NewtonControls {
        cell_count: 1,
        maximum_iterations: 20,
        maximum_line_search_trials: 12,
        armijo_c: 1e-4,
        residual_tolerances: [1e-10; 4],
        update_tolerances: [1e-10; 4],
        stagnation_window: 4,
        minimum_relative_merit_reduction: 1e-14,
        linear: DenseLinearControls {
            minimum_pivot_abs: 1e-14,
            minimum_pivot_ratio: 1e-14,
            maximum_backward_error: 1e-12,
        },
    }
}
fn fd() -> FdControls {
    FdControls {
        unknown_scales: vec![1.0; 4],
        residual_scales: vec![1.0; 4],
        columns: (0..4)
            .map(|i| FdBlockControl {
                semantic_id: format!("x-{i}"),
                absolute: 1e-5,
                relative: 1e-5,
                ulps: 8,
                multipliers: vec![1.0, 0.5, 2.0],
                cancellation_limit: 0.0,
                sensitivity_limit: 1.0,
            })
            .collect(),
    }
}
fn identity_jacobian() -> DenseJacobian {
    DenseJacobian {
        contract_id: "test",
        rows: 4,
        columns: 4,
        data: vec![
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
        evidence: vec![],
        evidence_authority: "test",
    }
}

#[test]
fn analytic_nonlinear_root_is_damped_and_replayable() {
    let evaluate = |z: &[f64]| Ok(vec![z[0] * z[0] - 1.0, z[1], z[2], z[3]]);
    let solve_once = || {
        solve_damped_newton(
            &[2.0, 0.2, -0.1, 0.3],
            &[1.0; 4],
            &newton_controls(),
            evaluate,
            |z| finite_difference_jacobian(z, &fd(), evaluate),
        )
        .unwrap()
    };
    let a = solve_once();
    let b = solve_once();
    assert_eq!(a.disposition, NewtonDisposition::Accepted);
    assert_eq!(a.accepted_state, b.accepted_state);
    let x = a.accepted_state.unwrap();
    assert!((x[0] - 1.0).abs() < 1e-10 && x[1..].iter().all(|v| v.abs() < 1e-10));
    assert!(
        a.iterations
            .iter()
            .flat_map(|i| &i.line_search)
            .all(|t| t.alpha > 0.0 && t.alpha <= 1.0)
    );
}

#[test]
fn failed_globalization_is_distinct_and_commits_no_state() {
    let result = solve_damped_newton(
        &[0.0; 4],
        &[1.0; 4],
        &newton_controls(),
        |_| Ok(vec![1.0; 4]),
        |_| Ok(identity_jacobian()),
    )
    .unwrap();
    assert_eq!(result.disposition, NewtonDisposition::LineSearchExhausted);
    assert!(result.accepted_state.is_none());
    assert_eq!(
        result.failure_code.as_deref(),
        Some("newton-line-search-exhausted-v1")
    );
}

#[test]
fn linear_and_iteration_failures_remain_separate() {
    let singular = DenseJacobian {
        data: vec![0.0; 16],
        ..identity_jacobian()
    };
    let linear = solve_damped_newton(
        &[0.0; 4],
        &[1.0; 4],
        &newton_controls(),
        |_| Ok(vec![1.0; 4]),
        |_| Ok(singular.clone()),
    )
    .unwrap();
    assert_eq!(linear.disposition, NewtonDisposition::LinearFailure);
    let mut capped = newton_controls();
    capped.maximum_iterations = 1;
    let evaluator = |z: &[f64]| Ok(vec![z[0] * z[0] - 2.0, z[1], z[2], z[3]]);
    let capped_result =
        solve_damped_newton(&[10.0, 0.0, 0.0, 0.0], &[1.0; 4], &capped, evaluator, |z| {
            finite_difference_jacobian(z, &fd(), evaluator)
        })
        .unwrap();
    assert_eq!(capped_result.disposition, NewtonDisposition::IterationCap);
    assert!(capped_result.accepted_state.is_none());
}
