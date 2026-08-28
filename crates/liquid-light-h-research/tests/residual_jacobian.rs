#![allow(clippy::float_cmp, clippy::many_single_char_names)]

use liquid_light_h_research::jacobian_cpu::{FdBlockControl, FdControls, Stencil};
use liquid_light_h_research::residual_cpu::{Material, Unknowns};
use liquid_light_h_research::{
    CertifiedGapIncrement, Grid, ResearchError, RunCard, assemble_integrated_continuity,
    evaluate_schedule_r, finite_difference_jacobian, finite_difference_jacobian_from_card,
    prepare_fixed_gap_step_diagnostic, prepare_fixed_gap_step_from_card,
    verify_directional_derivative,
};

fn controls(n: usize) -> FdControls {
    FdControls {
        unknown_scales: vec![1.0; n],
        residual_scales: vec![1.0; n],
        columns: (0..n)
            .map(|_| FdBlockControl {
                semantic_id: "test-variable".into(),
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
fn material() -> Material {
    Material {
        eta0: 1.0,
        eta1: 2.0,
        mobility: 0.4,
        c_gamma: 1.2,
        ell: 0.3,
        delta_rho: 0.0,
        enforce_phase_bounds: true,
    }
}

#[test]
fn exact_rest_state_packing_gauge_and_repeatability() {
    let g = Grid::new_uniform_equal_area(2, 2, 0.5, 0.25).unwrap();
    let n = g.cell_count();
    let gap =
        CertifiedGapIncrement::dependent_last(n, n - 1, &[(0, 0.0), (1, 0.0), (2, 0.0)]).unwrap();
    let step = prepare_fixed_gap_step_diagnostic(
        g.clone(),
        0.1,
        vec![1.0; n],
        &gap,
        vec![0.5; n],
        vec![0.0; n],
        vec![0.0; g.face_count()],
        vec![0.0; n],
        material(),
    )
    .unwrap();
    let mu =
        liquid_light_h_research::operators_cpu::quartic_divided_difference(0.5, 0.5) * 1.2 / 0.3;
    let x = Unknowns {
        q1_next: vec![0.5; n],
        mu_bar_q: vec![mu; n],
        pressure: vec![0.0; n],
        lambda_p: 0.0,
    };
    assert_eq!(x.pack().unwrap().len(), 3 * n + 1);
    let a = evaluate_schedule_r(&step, &x).unwrap();
    let b = evaluate_schedule_r(&step, &x).unwrap();
    assert_eq!(a.raw, b.raw);
    assert!(a.raw.iter().all(|v| v.to_bits() == 0));
    assert_eq!(a.raw[3 * n].to_bits(), 0);
}

#[test]
fn moving_gap_rejected_only_by_full_residual() {
    let g = Grid::new_uniform_equal_area(2, 1, 1.0, 1.0).unwrap();
    let gap = CertifiedGapIncrement::dependent_last(2, 1, &[(0, 0.1)]).unwrap();
    let flux = vec![0.0; g.face_count()];
    assert_eq!(
        assemble_integrated_continuity(&g, &gap, 0.1, &flux, 0.0).unwrap(),
        gap.delta_v()
    );
    let e = prepare_fixed_gap_step_diagnostic(
        g.clone(),
        0.1,
        vec![1.0; 2],
        &gap,
        vec![0.5; 2],
        vec![0.0; 2],
        flux,
        vec![0.0; 2],
        material(),
    )
    .unwrap_err();
    assert_eq!(e.reason, "unsupported-moving-gap-residual-v1");
}

#[test]
fn hda003_stored_bits_rates_and_shared_faces() {
    let g = Grid::new_uniform_equal_area(3, 1, 1.0 / 3.0, 1.0).unwrap();
    let va = 2f64.powi(-20);
    let gap = CertifiedGapIncrement::dependent_last(3, 2, &[(0, 0.1 * va), (1, 0.2 * va)]).unwrap();
    assert_eq!(gap.delta_v()[0].to_bits(), (0.1 * va).to_bits());
    assert_eq!(gap.delta_v()[1].to_bits(), (0.2 * va).to_bits());
    assert!(gap.structural_sum_zero());
    let rate1 = gap.delta_v().iter().map(|v| v / 0.1).sum::<f64>() / va;
    let rate2 = gap.delta_v().iter().map(|v| v / (1.0 / 60.0)).sum::<f64>() / va;
    assert_eq!(rate1, -2f64.powi(-51));
    assert_eq!(rate2, -2f64.powi(-48));
    let mut flux = vec![0.0; g.face_count()];
    let interior: Vec<_> = g.interior_face_indices().collect();
    // This residual's `Delta V + incidence(g)` is the sign-reflection of the
    // review's pressure right-side display `-Delta V + g`.
    flux[interior[0]] = -0.25 * va / g.faces()[interior[0]].area();
    flux[interior[1]] = 0.375 * va / g.faces()[interior[1]].area();
    let rows = assemble_integrated_continuity(&g, &gap, 0.1, &flux, 0.0).unwrap();
    let structural = gap.delta_v().iter().sum::<f64>();
    assert_eq!(structural, 0.0);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0] + (rows[1] + rows[2]), 0.0);
    let awkward = assemble_integrated_continuity(&g, &gap, 1.0 / 60.0, &flux, 0.0).unwrap();
    assert_eq!(
        (awkward[0] + (awkward[1] + awkward[2])) / va,
        2f64.powi(-56)
    );
}

#[test]
fn central_jacobian_row_major_and_directional() {
    let x = vec![0.3, -0.7];
    let c = controls(2);
    let f = |z: &[f64]| Ok(vec![z[0] * z[0] + 3.0 * z[1], z[0] * z[1]]);
    let j = finite_difference_jacobian(&x, &c, f).unwrap();
    assert_eq!((j.rows, j.columns, j.data.len()), (2, 2, 4));
    assert!(
        j.evidence
            .iter()
            .all(|e| e.stencil == Stencil::UnequalCentralSecond)
    );
    assert!((j.data[0] - 0.6).abs() < 1e-10);
    assert!((j.data[1] - 3.0).abs() < 1e-10);
    assert!((j.data[2] + 0.7).abs() < 1e-10);
    assert!((j.data[3] - 0.3).abs() < 1e-10);
    let v =
        verify_directional_derivative(&j, &x, &[1.0; 2], &[1.0; 2], &[0.4, -0.2], 1e-5, f).unwrap();
    assert!(v.max_abs_error < 1e-9);
}

#[test]
fn one_sided_near_boundary_and_doubled_rejection() {
    let x = vec![0.0];
    let c = controls(1);
    let f = |z: &[f64]| {
        if z[0] < 0.0 {
            Err(ResearchError::new("invalid-phase-domain-v1", "negative"))
        } else {
            Ok(vec![z[0] * z[0] + z[0]])
        }
    };
    let j = finite_difference_jacobian(&x, &c, f).unwrap();
    assert_eq!(j.evidence[0].stencil, Stencil::ForwardSecond);
    assert!((j.data[0] - 1.0).abs() < 1e-9);
    let impossible = |z: &[f64]| {
        if z[0] == 0.0 {
            Ok(vec![0.0])
        } else {
            Err(ResearchError::new(
                "invalid-phase-domain-v1",
                "all displaced points invalid",
            ))
        }
    };
    assert_eq!(
        finite_difference_jacobian(&x, &c, impossible)
            .unwrap_err()
            .reason,
        "fd-no-admissible-stencil"
    );
}

#[test]
fn finite_difference_failures_are_stable() {
    let x = vec![1.0];
    let mut c = controls(1);
    c.columns[0].absolute = 0.0;
    c.columns[0].relative = 0.0;
    c.columns[0].ulps = 0;
    assert_eq!(
        finite_difference_jacobian(&x, &c, |z| Ok(z.to_vec()))
            .unwrap_err()
            .reason,
        "fd-ineffective-step-v1"
    );
    let c = controls(1);
    assert_eq!(
        finite_difference_jacobian(&x, &c, |z| Ok(vec![if z[0] == 1.0 {
            0.0
        } else {
            f64::NAN
        }]))
        .unwrap_err()
        .reason,
        "fd-no-admissible-stencil"
    );
}

#[test]
fn dense_envelope_accounting_is_structural_only() {
    let n = 16 * 16;
    let side = 3 * n + 1;
    assert_eq!(side, 769);
    assert_eq!(side * side, 591_361);
    assert_eq!(side * side * size_of::<f64>(), 4_730_888);
    assert_eq!(1 + 2 * side, 1_539);
}

#[test]
fn backward_stencil_and_complete_evidence_are_independent() {
    let x = vec![-0.2];
    let c = controls(1);
    let f = |z: &[f64]| {
        if z[0] > -0.2 {
            Err(ResearchError::new("domain", "positive direction"))
        } else {
            Ok(vec![3.0 * z[0] * z[0] + 2.0 * z[0]])
        }
    };
    let j = finite_difference_jacobian(&x, &c, f).unwrap();
    assert_eq!(j.evidence[0].stencil, Stencil::BackwardSecond);
    assert!((j.data[0] - 0.8).abs() < 1e-9);
    assert_eq!(j.evidence[0].formal_order, 2);
    assert_eq!(
        j.evidence[0].attempts[0].evaluation_order,
        ["plus", "minus", "plus-doubled", "minus-doubled"]
    );
    assert!(j.evidence[0].attempts[0].minus2_bits.is_some());
    assert_eq!(j.evidence[0].column_values, j.data);
    assert!(j.evidence[0].evaluation_count >= 8);
}

#[test]
fn first_sample_valid_doubled_sample_rejection_is_recorded() {
    let x = vec![0.0];
    let mut c = controls(1);
    c.columns[0].absolute = 0.1;
    c.columns[0].relative = 0.0;
    c.columns[0].multipliers = vec![1.0, 0.5, 0.25];
    let f = |z: &[f64]| {
        if z[0] < 0.0 || z[0] > 0.15 {
            Err(ResearchError::new("domain", "outside"))
        } else {
            Ok(vec![z[0] + z[0] * z[0]])
        }
    };
    let j = finite_difference_jacobian(&x, &c, f).unwrap();
    assert_eq!(j.evidence[0].stencil, Stencil::ForwardSecond);
    assert_eq!(j.evidence[0].attempts[0].plus_outcome, "admissible");
    assert_eq!(j.evidence[0].attempts[0].plus2_outcome, "domain");
}

#[test]
fn grid_and_public_operators_reject_overflow_underflow_and_nonfinite() {
    assert_eq!(
        Grid::new_uniform_equal_area(usize::MAX, 2, 1.0, 1.0)
            .unwrap_err()
            .reason,
        "invalid-grid-dimension-v1"
    );
    assert_eq!(
        Grid::new_uniform_equal_area(1, 1, f64::MIN_POSITIVE, f64::MIN_POSITIVE)
            .unwrap_err()
            .reason,
        "invalid-grid-spacing-v1"
    );
    for &(nx, ny) in &[(1, 1), (1, 3), (3, 1), (2, 3)] {
        assert!(Grid::new_uniform_equal_area(nx, ny, 0.5, 0.25).is_ok());
    }
    let g = Grid::new_uniform_equal_area(1, 1, 1.0, 1.0).unwrap();
    assert_eq!(
        assemble_integrated_continuity(
            &g,
            &CertifiedGapIncrement::dependent_last(1, 0, &[]).unwrap(),
            f64::NAN,
            &[0.0; 4],
            0.0
        )
        .unwrap_err()
        .reason,
        "invalid-continuity-input-v1"
    );
    assert_eq!(
        liquid_light_h_research::operators_cpu::cell_inner(&g, &[f64::NAN], &[1.0])
            .unwrap_err()
            .reason,
        "invalid-state-nonfinite-v1"
    );
}

#[test]
fn evidence_reconstructs_samples_attempts_and_adjacent_substitution() {
    let x = vec![1.0];
    let mut c = controls(1);
    c.columns[0].absolute = f64::from_bits(1);
    c.columns[0].relative = 0.0;
    c.columns[0].ulps = 0;
    c.columns[0].multipliers = vec![1.0, 2.0];
    let j = finite_difference_jacobian(&x, &c, |z| Ok(vec![2.0 * z[0] + 1.0])).unwrap();
    let e = &j.evidence[0];
    assert!(e.attempts[0].plus_substituted && e.attempts[0].minus_substituted);
    assert_ne!(e.attempts[0].plus_step, e.attempts[0].minus_step);
    assert_eq!(e.attempts[0].plus_bits, Some(0x3ff0_0000_0000_0001));
    assert_eq!(e.attempts[0].minus_bits, Some(0x3fef_ffff_ffff_ffff));
    assert!(
        e.attempts
            .iter()
            .all(|a| a.plus_scaled_residual.is_some() && a.minus_scaled_residual.is_some())
    );
    assert_eq!(
        e.selected_multiplier,
        c.columns[0].multipliers[e.selected_attempt]
    );
    assert_eq!(
        e.sensitivity_multiplier,
        c.columns[0].multipliers[e.sensitivity_attempt]
    );
}

#[test]
fn cancellation_and_sensitivity_fail_with_distinct_reasons() {
    let x = vec![1.0];
    let mut cancellation = controls(1);
    cancellation.columns[0].cancellation_limit = 0.5;
    assert_eq!(
        finite_difference_jacobian(&x, &cancellation, |z| Ok(vec![1e20 + z[0]]))
            .unwrap_err()
            .reason,
        "fd-cancellation-v1"
    );
    let mut sensitivity = controls(1);
    sensitivity.columns[0].sensitivity_limit = 0.0;
    assert_eq!(
        finite_difference_jacobian(&[0.3], &sensitivity, |z| Ok(vec![z[0].powi(3)]))
            .unwrap_err()
            .reason,
        "fd-step-sensitivity-v1"
    );
}

#[test]
fn connected_card_controls_schedule_r_and_direct_columns() {
    let card = RunCard::parse_and_validate(include_bytes!("fixtures/run-cards/v1/tiny-fixed.toml"))
        .unwrap();
    assert_eq!(card.endpoint_gap(), &[1.0]);
    let step = prepare_fixed_gap_step_from_card(&card).unwrap();
    let mu =
        liquid_light_h_research::operators_cpu::quartic_divided_difference(0.5, 0.5) * 1.2 / 0.3;
    let x = vec![0.5, mu, 0.0, 0.0];
    let j = finite_difference_jacobian_from_card(&card, &x, |z| {
        let u = Unknowns::unpack(z, 1)?;
        Ok(evaluate_schedule_r(&step, &u)?.raw)
    })
    .unwrap();
    assert_eq!(j.evidence_authority, "resolved-run-card-authoritative");
    assert!((j.data[2 * 4 + 3] - 0.0125).abs() < 1e-12);
    assert!((j.data[3 * 4 + 2] - 0.125).abs() < 1e-12);
    let r = evaluate_schedule_r(&step, &Unknowns::unpack(&x, 1).unwrap()).unwrap();
    assert_eq!(r.evidence_authority, "resolved-run-card-authoritative");
}
