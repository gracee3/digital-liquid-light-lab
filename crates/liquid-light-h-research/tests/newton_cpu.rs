use liquid_light_h_research::ResearchError;
use liquid_light_h_research::jacobian_cpu::{
    DenseJacobian, FdBlockControl, FdControls, finite_difference_jacobian,
};
use liquid_light_h_research::linear_cpu::DenseLinearControls;
use liquid_light_h_research::newton_cpu::{
    NewtonControls, NewtonDisposition, NewtonResidual, solve_damped_newton,
};

fn newton_controls() -> NewtonControls {
    NewtonControls {
        cell_count: 1,
        maximum_iterations: 20,
        maximum_line_search_trials: 12,
        armijo_c: 1e-4,
        residual_absolute_tolerances: [1e-10; 4],
        residual_relative_tolerances: [1e-10; 4],
        update_absolute_tolerances: [1e-10; 4],
        update_relative_tolerances: [1e-10; 4],
        stagnation_window: 4,
        minimum_relative_merit_reduction: 1e-14,
        linear: DenseLinearControls {
            minimum_pivot_abs: 1e-14,
            minimum_pivot_ratio: 1e-14,
            maximum_backward_error: 1e-12,
            maximum_factor_residual: 1e-12,
            require_condition_estimate: false,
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

#[allow(clippy::unnecessary_wraps)]
fn residual(values: Vec<f64>) -> Result<NewtonResidual, ResearchError> {
    Ok(NewtonResidual::identical(values))
}

#[test]
fn analytic_nonlinear_root_uses_actual_damping_and_replays() {
    let evaluate = |z: &[f64]| residual(vec![z[0] * z[0] - 1.0, z[1], z[2], z[3]]);
    let solve_once = || {
        solve_damped_newton(
            &[0.1, 0.2, -0.1, 0.3],
            &[1.0; 4],
            &newton_controls(),
            evaluate,
            |z| {
                finite_difference_jacobian(z, &fd(), |x| {
                    Ok(vec![x[0] * x[0] - 1.0, x[1], x[2], x[3]])
                })
            },
        )
        .unwrap()
    };
    let a = solve_once();
    let b = solve_once();
    assert_eq!(a.disposition, NewtonDisposition::Accepted);
    assert_eq!(a.accepted_state, b.accepted_state);
    assert!(
        a.iterations
            .iter()
            .flat_map(|iteration| &iteration.line_search)
            .any(|trial| trial.outcome == "newton-armijo-admissible-v1" && trial.alpha < 1.0)
    );
    assert!(a.terminal.raw_residual_block_inf.is_some());
    assert!(a.terminal.scaled_residual_block_inf.is_some());
}

#[test]
fn exact_root_has_terminal_and_iteration_evidence_even_with_window_one() {
    let mut controls = newton_controls();
    controls.stagnation_window = 1;
    let result = solve_damped_newton(
        &[1.0, 0.0, 0.0, 0.0],
        &[1.0; 4],
        &controls,
        |z| residual(vec![z[0] - 1.0, z[1], z[2], z[3]]),
        |_| Ok(identity_jacobian()),
    )
    .unwrap();
    assert_eq!(result.disposition, NewtonDisposition::Accepted);
    assert_eq!(result.iterations.len(), 1);
    assert!(
        result
            .terminal
            .scaled_update_block_inf
            .iter()
            .all(|value| value.to_bits() == 0.0_f64.to_bits())
    );
    assert_eq!(result.terminal.merit, Some(0.0));
}

#[test]
fn domain_inadmissible_trials_do_not_collapse_into_globalization_failure() {
    let mut controls = newton_controls();
    controls.maximum_line_search_trials = 3;
    let result = solve_damped_newton(
        &[0.0; 4],
        &[1.0; 4],
        &controls,
        |z| {
            if z[0] > 0.1 {
                Err(ResearchError::new(
                    "invalid-test-domain-v1",
                    "trial outside test domain",
                ))
            } else {
                residual(vec![z[0] - 2.0, z[1], z[2], z[3]])
            }
        },
        |_| Ok(identity_jacobian()),
    )
    .unwrap();
    assert_eq!(
        result.disposition,
        NewtonDisposition::InadmissibleTrial,
        "{result:?}"
    );
    assert_eq!(
        result.failure_code.as_deref(),
        Some("newton-all-trials-inadmissible-v1")
    );
    assert!(result.accepted_state.is_none());
}

#[test]
fn failed_globalization_is_distinct_and_commits_no_state() {
    let result = solve_damped_newton(
        &[0.0; 4],
        &[1.0; 4],
        &newton_controls(),
        |_| residual(vec![1.0; 4]),
        |_| Ok(identity_jacobian()),
    )
    .unwrap();
    assert_eq!(
        result.disposition,
        NewtonDisposition::LineSearchExhausted,
        "{result:?}"
    );
    assert!(result.accepted_state.is_none());
    assert!(result.terminal.raw_residual_block_inf.is_some());
}

#[test]
fn nonunit_scales_map_the_update_through_the_declared_units() {
    let scales = [2.0, 3.0, 4.0, 5.0];
    let jacobian = DenseJacobian {
        data: vec![
            2.0, 0.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 0.0, 4.0, 0.0, 0.0, 0.0, 0.0, 5.0,
        ],
        ..identity_jacobian()
    };
    let result = solve_damped_newton(
        &[0.0; 4],
        &scales,
        &newton_controls(),
        |z| residual(vec![z[0] - 1.0, z[1] - 2.0, z[2] - 3.0, z[3] - 4.0]),
        |_| Ok(jacobian.clone()),
    )
    .unwrap();
    assert_eq!(result.disposition, NewtonDisposition::Accepted);
    assert_eq!(result.accepted_state.unwrap(), [1.0, 2.0, 3.0, 4.0]);
}

#[test]
fn linear_iteration_and_schema_cap_failures_remain_separate() {
    let singular = DenseJacobian {
        data: vec![0.0; 16],
        ..identity_jacobian()
    };
    let linear = solve_damped_newton(
        &[0.0; 4],
        &[1.0; 4],
        &newton_controls(),
        |_| residual(vec![1.0; 4]),
        |_| Ok(singular.clone()),
    )
    .unwrap();
    assert_eq!(linear.disposition, NewtonDisposition::LinearFailure);
    assert_eq!(
        linear.failure_code.as_deref(),
        Some("linear-singular-or-rank-deficient")
    );

    let mut capped = newton_controls();
    capped.maximum_iterations = 1;
    let evaluator = |z: &[f64]| residual(vec![z[0] * z[0] - 2.0, z[1], z[2], z[3]]);
    let capped_result =
        solve_damped_newton(&[10.0, 0.0, 0.0, 0.0], &[1.0; 4], &capped, evaluator, |z| {
            finite_difference_jacobian(z, &fd(), |x| Ok(vec![x[0] * x[0] - 2.0, x[1], x[2], x[3]]))
        })
        .unwrap();
    assert_eq!(capped_result.disposition, NewtonDisposition::IterationCap);

    let mut invalid = newton_controls();
    invalid.maximum_iterations = 51;
    assert_eq!(
        solve_damped_newton(
            &[0.0; 4],
            &[1.0; 4],
            &invalid,
            |_| residual(vec![0.0; 4]),
            |_| Ok(identity_jacobian()),
        )
        .unwrap_err()
        .reason,
        "invalid-newton-control-v1"
    );
}
