use liquid_light_h_research::contract::{endpoint_bits_identity, path_shape_bits_identity};
use liquid_light_h_research::gap_cpu::{compile_gap_history, reference_gaussian_shape};
use liquid_light_h_research::moving_oracle_cpu::{
    MemoryMovingEvidenceSink, MovingGapEvidenceSink, MovingOracleDisposition, solve_moving_gap_card,
};
use liquid_light_h_research::moving_residual_cpu::{
    IntegratedFaceVolume, evaluate_schedule_r_moving, evaluate_variations_at_theta,
    prepare_moving_gap_step_from_card,
};
use liquid_light_h_research::operators_cpu::harmonic_positive;
use liquid_light_h_research::quadrature_cpu::{GL8_NODES, GL8_WEIGHTS, integrate_monomial};
use liquid_light_h_research::residual_cpu::{
    Unknowns, evaluate_schedule_r, prepare_fixed_gap_step_from_card,
};
use liquid_light_h_research::work_budget_cpu::{
    evaluate_moving_work_budget, evaluate_potential_event, normalized_chain_defect,
    normalized_energy_budget,
};
use liquid_light_h_research::{
    CertifiedGapIncrement, Grid, ResearchError, ResolvedRunCard, RunCard,
};

const MOVING_CARD: &[u8] = include_bytes!("fixtures/run-cards/v1/wp4-canonical-moving.toml");

fn card() -> ResolvedRunCard {
    RunCard::parse_and_validate(MOVING_CARD).expect("canonical moving card")
}

fn mutate_card(mutator: impl FnOnce(&mut RunCard)) -> Result<ResolvedRunCard, ResearchError> {
    let resolved = card();
    let mut changed = resolved.card().clone();
    mutator(&mut changed);
    let bytes = toml::to_string(&changed).expect("serialize mutated card");
    RunCard::parse_and_validate(bytes.as_bytes())
}

fn constant_phase_solution(card: &ResolvedRunCard) -> Unknowns {
    let c = card.card();
    let b_mid = c
        .step
        .b_old
        .iter()
        .zip(&c.step.b_next)
        .map(|(old, next)| 0.5 * (old + next))
        .collect::<Vec<_>>();
    let permeability = b_mid
        .iter()
        .map(|gap| gap.powi(3) / 12.0)
        .collect::<Vec<_>>();
    let k_face = harmonic_positive(card.grid(), &permeability).expect("positive harmonic K");
    let face = card
        .grid()
        .interior_face_indices()
        .next()
        .expect("interior face");
    let target_flux = -c.step.delta_v[0] / (c.step.dt * card.grid().faces()[face].area());
    let pressure_difference = -target_flux * card.grid().faces()[face].distance() / k_face[face];
    Unknowns {
        q1_next: c.step.b_next.iter().map(|gap| 0.4 * gap).collect(),
        mu_bar_q: vec![0.48; 2],
        pressure: vec![-0.5 * pressure_difference, 0.5 * pressure_difference],
        lambda_p: 0.0,
    }
}

#[test]
fn gl8_constants_are_symmetric_positive_and_exact_through_degree_fifteen() {
    for index in 0..4 {
        assert_eq!(
            GL8_NODES[index].to_bits(),
            (-GL8_NODES[7 - index]).to_bits()
        );
        assert_eq!(
            GL8_WEIGHTS[index].to_bits(),
            GL8_WEIGHTS[7 - index].to_bits()
        );
    }
    assert!(
        GL8_WEIGHTS
            .iter()
            .all(|weight| weight.is_finite() && *weight > 0.0)
    );
    assert!((GL8_WEIGHTS.iter().sum::<f64>() - 2.0).abs() < 2.0e-15);
    for degree in 0..=15 {
        let actual = integrate_monomial(1, degree).expect("bounded monomial integral");
        let expected = 1.0 / f64::from(degree + 1);
        assert!((actual - expected).abs() < 3.0e-15, "degree {degree}");
    }
}

#[test]
fn gap_compiler_retains_raw_pair_correction_endpoint_and_admitted_trace() {
    let card = card();
    let history = compile_gap_history(&card).expect("admitted paired history");
    assert_eq!(history.raw_trace_id, "wp4-uniform-phase-request-v1");
    assert_eq!(history.pairing_id, "wp4-cell0-press-cell1-lift-v1");
    assert_eq!(history.admitted_trace_id, "wp4-uniform-phase-admitted-v1");
    assert_eq!(history.raw_requested_delta_b, [-0.01, 0.01]);
    assert_eq!(history.raw_requested_delta_v, [-0.005, 0.005]);
    assert_eq!(history.gap().delta_v(), &[-0.005, 0.005]);
    assert_eq!(
        history.diagnostics.admitted_volume_sum_bits,
        0.0_f64.to_bits()
    );
    assert_eq!(
        history.dependent_correction_signed.to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(history.endpoint(), &[0.99, 1.01]);
    assert_eq!(history.endpoint_hash, endpoint_bits_identity(&[0.99, 1.01]));
    assert_eq!(history.trace_samples.len(), 9);
    assert!(history.diagnostics.start_rest_passed);
    assert!(history.diagnostics.end_rest_passed);
    assert!(history.diagnostics.no_hidden_jump_passed);
    assert!(history.diagnostics.spatial_shape_passed);
    assert!(
        history
            .trace_samples
            .first()
            .unwrap()
            .gap_rate
            .iter()
            .all(|value| value.to_bits() == 0.0_f64.to_bits())
    );
    assert!(
        history
            .trace_samples
            .last()
            .unwrap()
            .gap_rate
            .iter()
            .all(|value| value.to_bits() == 0.0_f64.to_bits())
    );
    assert!(history.diagnostics.pairing_complete);
    assert!(history.diagnostics.positivity_passed);
    assert!(history.diagnostics.shallow_slow_passed);
}

#[test]
fn hda003_native_bits_and_awkward_rates_remain_diagnostic_only() {
    let grid = Grid::new_uniform_equal_area(3, 1, 1.0 / 3.0, 1.0).unwrap();
    let volume_unit = 2_f64.powi(-20);
    let gap = CertifiedGapIncrement::dependent_last(
        3,
        2,
        &[(0, 0.1 * volume_unit), (1, 0.2 * volume_unit)],
    )
    .unwrap();
    assert_eq!(gap.delta_v()[0].to_bits(), (0.1 * volume_unit).to_bits());
    assert_eq!(gap.delta_v()[1].to_bits(), (0.2 * volume_unit).to_bits());
    assert_eq!(
        gap.delta_v()[2].to_bits(),
        (-(0.1 * volume_unit + 0.2 * volume_unit)).to_bits()
    );
    assert!(gap.structural_sum_zero());
    let rate_sum_tenth = gap.delta_v().iter().map(|value| value / 0.1).sum::<f64>();
    let rate_sum_sixtieth = gap
        .delta_v()
        .iter()
        .map(|value| value / (1.0 / 60.0))
        .sum::<f64>();
    assert_eq!(
        (rate_sum_tenth / volume_unit).to_bits(),
        (-2_f64.powi(-51)).to_bits()
    );
    assert_eq!(
        (rate_sum_sixtieth / volume_unit).to_bits(),
        (-2_f64.powi(-48)).to_bits()
    );
    assert_eq!(grid.interior_face_indices().count(), 2);

    let mut flux = vec![0.0; grid.face_count()];
    let interior = grid.interior_face_indices().collect::<Vec<_>>();
    flux[interior[0]] = -0.25 * volume_unit / grid.faces()[interior[0]].area();
    flux[interior[1]] = 0.375 * volume_unit / grid.faces()[interior[1]].area();
    let expected = [
        (
            0.1,
            [
                0x3e73_3333_3333_3334,
                0x3e90_cccc_cccc_cccd,
                0xbe95_9999_9999_999a,
            ],
        ),
        (
            1.0 / 60.0,
            [
                0x3e78_8888_8888_8889,
                0x3e8a_eeee_eeee_eef0,
                0xbe93_9999_9999_999a,
            ],
        ),
    ];
    for (dt, expected_bits) in expected {
        let integrated = IntegratedFaceVolume::from_total_flux(&grid, dt, &flux).unwrap();
        let row = integrated.scatter_certified(&grid, &gap, dt, 0.0).unwrap();
        assert_eq!(
            row.iter().map(|value| value.to_bits()).collect::<Vec<_>>(),
            expected_bits
        );
        assert!(integrated.boundary_positive_zero);
        assert!(integrated.shared_face_cancellation_exact);
        assert!(grid.faces().iter().enumerate().all(|(index, face)| {
            face.is_interior() || integrated.values()[index].to_bits() == 0.0_f64.to_bits()
        }));
    }
}

#[test]
fn certified_delta_b_drives_avf_line_and_chain_without_endpoint_resubtraction() {
    let card = mutate_card(|card| {
        card.step.b_old = vec![0.03125, 0.03125];
        card.step.b_next = card
            .step
            .b_old
            .iter()
            .zip(&card.step.delta_v)
            .map(|(old, increment)| old + increment / 0.5)
            .collect();
        card.state.q1_old = card.step.b_old.iter().map(|gap| 0.4 * gap).collect();
        let moving = card.moving_gap.as_mut().unwrap();
        moving.minimum_gap = 0.02;
        moving.endpoint_hash = endpoint_bits_identity(&card.step.b_next);
    })
    .expect("awkward endpoint card");
    let step = prepare_moving_gap_step_from_card(&card).unwrap();
    let history = step.history();
    let endpoint_difference = card
        .card()
        .step
        .b_next
        .iter()
        .zip(&card.card().step.b_old)
        .map(|(next, old)| next - old)
        .collect::<Vec<_>>();
    assert_ne!(
        history.delta_b()[0].to_bits(),
        endpoint_difference[0].to_bits()
    );
    assert_ne!(
        history.delta_b()[1].to_bits(),
        endpoint_difference[1].to_bits()
    );
    let theta = 0.055;
    let line = step.certified_line_gap(theta).unwrap();
    let mut differs_from_resubtraction = false;
    for cell in 0..2 {
        let expected = card.card().step.b_old[cell] + theta * history.delta_b()[cell];
        let resubtracted = card.card().step.b_old[cell] + theta * endpoint_difference[cell];
        assert_eq!(line[cell].to_bits(), expected.to_bits());
        differs_from_resubtraction |= line[cell].to_bits() != resubtracted.to_bits();
    }
    assert!(differs_from_resubtraction);

    let unknowns = Unknowns {
        q1_next: vec![
            0.3 * card.card().step.b_next[0],
            0.6 * card.card().step.b_next[1],
        ],
        mu_bar_q: vec![0.1, -0.2],
        pressure: vec![-0.1, 0.1],
        lambda_p: 0.0,
    };
    let residual = evaluate_schedule_r_moving(&step, &unknowns, 2).unwrap();
    let work = evaluate_moving_work_budget(&card, &step, &unknowns, &residual).unwrap();
    let expected_gap_increment = card.grid().cell_area()
        * residual
            .chi_average
            .iter()
            .zip(history.delta_b())
            .map(|(chi, increment)| chi * increment)
            .sum::<f64>();
    let wrong_gap_increment = card.grid().cell_area()
        * residual
            .chi_average
            .iter()
            .zip(&endpoint_difference)
            .map(|(chi, increment)| chi * increment)
            .sum::<f64>();
    assert_eq!(
        work.gap_conjugate_increment.to_bits(),
        expected_gap_increment.to_bits()
    );
    assert_ne!(
        work.gap_conjugate_increment.to_bits(),
        wrong_gap_increment.to_bits()
    );
}

#[test]
fn jump_and_distant_cell_supported_paths_are_distinct_admission_failures() {
    let jump = mutate_card(|card| {
        card.moving_gap.as_mut().unwrap().path.temporal_contract =
            "test17-one-step-jump-v1".to_owned();
    })
    .expect("jump negative-control card");
    assert_eq!(
        compile_gap_history(&jump).unwrap_err().reason,
        "gap-temporal-jump-rejected-v1"
    );

    let distant = three_cell_card("test17-cell-supported-distant-v1", vec![1.0, 0.0, -1.0]);
    assert_eq!(
        compile_gap_history(&distant).unwrap_err().reason,
        "gap-spatial-support-rejected-v1"
    );
}

#[test]
fn normalized_chain_and_budget_gates_are_invariant_under_unit_scale() {
    let chain = normalized_chain_defect(3.0, -1.5, 0.25, 1.25, 2.0).unwrap();
    let scaled_chain = normalized_chain_defect(300.0, -150.0, 25.0, 125.0, 200.0).unwrap();
    assert!((chain - scaled_chain).abs() < f64::EPSILON);

    let budget = normalized_energy_budget(0.2, 3.0, 0.7, 0.4, -0.5, 0.8, -0.1, 0.2, 2.0).unwrap();
    let scaled_budget =
        normalized_energy_budget(20.0, 300.0, 70.0, 40.0, -50.0, 80.0, -10.0, 20.0, 200.0).unwrap();
    assert!((budget - scaled_budget).abs() < 4.0 * f64::EPSILON);

    let card = card();
    let mut sink = MemoryMovingEvidenceSink::default();
    let result = solve_moving_gap_card(&card, &mut sink);
    let checkpoint = result.checkpoint.unwrap();
    assert!(checkpoint.work_budget.chain_defect_normalized.is_finite());
    assert!(
        checkpoint
            .work_budget
            .defect_corrected_budget_normalized
            .is_finite()
    );
    assert_eq!(
        checkpoint.work_budget.normalization_contract,
        "h-moving-work-normalization-v1"
    );
}

#[test]
fn three_cell_independent_energy_derivatives_discriminate_mu_and_i_star_chi() {
    let shape = vec![1.0, -1.913_929_153_172_443_2e-16, -0.999_999_999_999_999_8];
    let card = three_cell_card("test4-two-gaussian-cell-average-v1", shape);
    let step = prepare_moving_gap_step_from_card(&card).unwrap();
    let q1_next = vec![0.31, 0.47, 0.68];
    let theta = 0.37;
    let (mu, chi) = evaluate_variations_at_theta(&step, &q1_next, theta).unwrap();
    let b = step.certified_line_gap(theta).unwrap();
    let q = step
        .q1_old
        .iter()
        .zip(&q1_next)
        .map(|(old, next)| old + theta * (next - old))
        .collect::<Vec<_>>();
    let h = 1.0e-6;
    for cell in 0..3 {
        let mut q_plus = q.clone();
        let mut q_minus = q.clone();
        q_plus[cell] += h;
        q_minus[cell] -= h;
        let mu_anchor = (independent_energy(card.grid(), &b, &q_plus, 1.0, 0.2)
            - independent_energy(card.grid(), &b, &q_minus, 1.0, 0.2))
            / (2.0 * h * card.grid().cell_area());
        let mut b_plus = b.clone();
        let mut b_minus = b.clone();
        b_plus[cell] += h;
        b_minus[cell] -= h;
        let chi_anchor = (independent_energy(card.grid(), &b_plus, &q, 1.0, 0.2)
            - independent_energy(card.grid(), &b_minus, &q, 1.0, 0.2))
            / (2.0 * h * card.grid().cell_area());
        assert!((mu[cell] - mu_anchor).abs() < 2.0e-8, "mu cell {cell}");
        assert!((chi[cell] - chi_anchor).abs() < 2.0e-8, "chi cell {cell}");
    }
    assert!((chi[0] - chi[1]).abs() > 1.0e-3);
}

#[test]
fn rapid_sharp_global_and_positive_floor_histories_fail_distinctly() {
    let rapid = mutate_card(|card| {
        card.moving_gap.as_mut().unwrap().maximum_rate = 0.05;
    })
    .expect("valid rapid negative-control card");
    assert_eq!(
        compile_gap_history(&rapid).unwrap_err().reason,
        "gap-rate-rejected-v1"
    );

    let sharp = mutate_card(|card| {
        card.moving_gap.as_mut().unwrap().maximum_face_slope = 0.01;
    })
    .expect("valid sharp negative-control card");
    assert_eq!(
        compile_gap_history(&sharp).unwrap_err().reason,
        "gap-slope-rejected-v1"
    );

    let global = mutate_card(|card| {
        card.step.b_next = vec![0.999, 1.001];
        card.step.delta_v = vec![-0.0005, 0.0005];
        let moving = card.moving_gap.as_mut().unwrap();
        moving.raw_requested_delta_b = vec![-0.001, 0.003];
        moving.path.spatial_contract = "test17-unbalanced-paired-negative-control-v1".to_owned();
        moving.path.signed_amplitude = -0.001;
        moving.path.spatial_shape = vec![1.0, -3.0];
        moving.path.spatial_shape_hash = path_shape_bits_identity(&moving.path.spatial_shape);
        moving.endpoint_hash = endpoint_bits_identity(&card.step.b_next);
    })
    .expect("valid global-volume negative-control card");
    assert_eq!(
        compile_gap_history(&global).unwrap_err().reason,
        "gap-global-volume-rejected-v1"
    );

    let positive_floor = mutate_card(|card| {
        card.moving_gap.as_mut().unwrap().minimum_gap = 0.995;
    })
    .expect("valid positivity-floor negative-control card");
    assert_eq!(
        compile_gap_history(&positive_floor).unwrap_err().reason,
        "gap-positivity-rejected-v1"
    );
}

#[test]
fn moving_schedule_r_uses_shared_integrated_face_value_and_direct_gap_work() {
    let card = card();
    let step = prepare_moving_gap_step_from_card(&card).expect("moving step");
    let unknowns = constant_phase_solution(&card);
    let residual = evaluate_schedule_r_moving(&step, &unknowns, 1).expect("moving residual");
    assert!(residual.raw.iter().all(|value| value.abs() < 2.0e-15));
    let face = card.grid().interior_face_indices().next().unwrap();
    assert_eq!(
        residual.integrated_face_volume.values()[face].to_bits(),
        0.005_f64.to_bits()
    );
    assert!(residual.integrated_face_volume.boundary_positive_zero);
    assert!(
        residual
            .integrated_face_volume
            .shared_face_cancellation_exact
    );
    assert_eq!(residual.quadrature.as_ref().unwrap().panels, 1);
    assert!(
        residual
            .mu_average
            .iter()
            .all(|value| (*value - 0.48).abs() < 2.0e-16)
    );
    assert!(
        residual
            .chi_average
            .iter()
            .all(|value| (*value - 0.096).abs() < 2.0e-16)
    );

    let work = evaluate_moving_work_budget(&card, &step, &unknowns, &residual)
        .expect("moving work budget");
    assert!(work.chain_defect_signed.abs() < 2.0e-16);
    assert!(work.gap_work_direct > 0.0);
    assert!((work.gap_work_direct - card.card().step.dt * work.darcy_dissipation).abs() < 5.0e-16);
    assert!(work.raw_budget_signed.abs() < 5.0e-16);
    assert!(work.defect_corrected_budget_signed.abs() < 5.0e-16);
}

#[test]
fn fixed_gap_branch_is_the_existing_analytic_residual_without_quadrature() {
    let fixed_card = mutate_card(|card| {
        card.step.b_next.clone_from(&card.step.b_old);
        card.step.delta_v = vec![0.0, 0.0];
        let moving = card.moving_gap.as_mut().unwrap();
        moving.raw_requested_delta_b = vec![0.0, 0.0];
        moving.path.signed_amplitude = 0.0;
        moving.paired_cells.clear();
        moving.endpoint_hash = endpoint_bits_identity(&card.step.b_next);
    })
    .expect("fixed reduction card");
    let moving_step = prepare_moving_gap_step_from_card(&fixed_card).expect("moving wrapper");
    let fixed_step = prepare_fixed_gap_step_from_card(&fixed_card).expect("fixed step");
    let unknowns = Unknowns {
        q1_next: vec![0.4, 0.4],
        mu_bar_q: vec![0.48, 0.48],
        pressure: vec![0.0, 0.0],
        lambda_p: 0.0,
    };
    let moving = evaluate_schedule_r_moving(&moving_step, &unknowns, 8).unwrap();
    let fixed = evaluate_schedule_r(&fixed_step, &unknowns).unwrap();
    assert_eq!(moving.raw.len(), fixed.raw.len());
    for (moving, fixed) in moving.raw.iter().zip(&fixed.raw) {
        assert!((moving - fixed).abs() <= f64::EPSILON);
    }
    assert!(moving.quadrature.is_none());
}

#[test]
fn potential_event_is_separate_ordered_and_density_matched() {
    let tilted = mutate_card(|card| {
        card.inputs.potential = vec![2.0, 2.0];
        let event = &mut card.moving_gap.as_mut().unwrap().potential_event;
        event.before = vec![0.0, 0.0];
        event.after = vec![2.0, 2.0];
    })
    .expect("potential-event card");
    let event = evaluate_potential_event(&tilted).expect("potential event");
    assert!((event.direct_energy_jump - 2.0).abs() < 5.0e-16);
    assert!((event.density_integral_work - 2.0).abs() < 5.0e-16);
    assert!(event.identity_defect_signed.abs() < 5.0e-16);
    assert_eq!(
        event.ordering,
        "fixed-state-potential-event-before-fixed-potential-schedule-r-v1"
    );

    let base = card();
    let base_step = prepare_moving_gap_step_from_card(&base).unwrap();
    let tilted_step = prepare_moving_gap_step_from_card(&tilted).unwrap();
    let unknowns = constant_phase_solution(&base);
    let base_residual = evaluate_schedule_r_moving(&base_step, &unknowns, 1).unwrap();
    let tilted_residual = evaluate_schedule_r_moving(&tilted_step, &unknowns, 1).unwrap();
    assert_eq!(base_residual.mu_average, tilted_residual.mu_average);
    assert_eq!(base_residual.total_flux, tilted_residual.total_flux);
}

#[test]
fn moving_oracle_accepts_only_after_refinement_and_replays() {
    let card = card();
    let mut first_sink = MemoryMovingEvidenceSink::default();
    let first = solve_moving_gap_card(&card, &mut first_sink);
    assert_eq!(first.disposition, MovingOracleDisposition::Accepted);
    assert_eq!(first_sink.writes, 1);
    assert_eq!(first.quadrature_solves.len(), 2);
    assert_eq!(
        first.quadrature_solves[0]
            .accepted_quadrature
            .as_ref()
            .unwrap()
            .evaluations,
        8
    );
    assert_eq!(
        first.quadrature_solves[1]
            .accepted_quadrature
            .as_ref()
            .unwrap()
            .evaluations,
        16
    );
    let checkpoint = first.checkpoint.as_ref().expect("atomic checkpoint");
    assert_eq!(checkpoint.quadrature_panels, 2);
    assert!(checkpoint.quadrature_comparison.solution_passed);
    assert!(checkpoint.quadrature_comparison.derivative_passed);
    assert!(checkpoint.quadrature_comparison.chain_abs_passed);
    assert!(checkpoint.quadrature_comparison.chain_change_passed);
    assert_eq!(
        checkpoint.diagnostics.pigment_disposition,
        "not-evaluated-wp4-v1"
    );

    let mut replay_sink = MemoryMovingEvidenceSink::default();
    let replay = solve_moving_gap_card(&card, &mut replay_sink);
    assert_eq!(
        format!("{:?}", first.checkpoint),
        format!("{:?}", replay.checkpoint),
        "accepted checkpoint must replay byte-for-byte"
    );
}

#[test]
fn accepted_press_then_lift_path_returns_uniform_carrier_without_repair() {
    let forward_card = card();
    let mut forward_sink = MemoryMovingEvidenceSink::default();
    let forward = solve_moving_gap_card(&forward_card, &mut forward_sink);
    let forward_checkpoint = forward.checkpoint.as_ref().expect("accepted press");
    let reverse = mutate_card(|card| {
        card.identity.run_id = "wp4-canonical-uniform-phase-lift-return-v1".to_owned();
        card.step.b_old = vec![0.99, 1.01];
        card.step.b_next = vec![1.0, 1.0];
        card.step.delta_v = vec![0.005, -0.005];
        card.state.q1_old = forward_checkpoint.accepted_q1.clone();
        let moving = card.moving_gap.as_mut().unwrap();
        moving.raw_trace_id = "wp4-uniform-phase-return-request-v1".to_owned();
        moving.admitted_trace_id = "wp4-uniform-phase-return-admitted-v1".to_owned();
        moving.raw_requested_delta_b = vec![0.01, -0.01];
        moving.path.cycle_fraction_start = 0.5;
        moving.path.cycle_fraction_end = 1.0;
        moving.endpoint_hash = endpoint_bits_identity(&card.step.b_next);
    })
    .expect("reverse path card");
    let mut reverse_sink = MemoryMovingEvidenceSink::default();
    let returned = solve_moving_gap_card(&reverse, &mut reverse_sink);
    assert_eq!(returned.disposition, MovingOracleDisposition::Accepted);
    let checkpoint = returned.checkpoint.as_ref().unwrap();
    assert_eq!(checkpoint.gap_history.endpoint(), &[1.0, 1.0]);
    assert!(
        checkpoint
            .accepted_q1
            .iter()
            .all(|value| (*value - 0.4).abs() < 2.0e-12)
    );
    assert_eq!(
        checkpoint.gap_history.dependent_correction_signed.to_bits(),
        0.0_f64.to_bits()
    );
}

#[test]
fn source_force_and_gap_work_remain_separate_ledger_entries() {
    let forced = mutate_card(|card| {
        card.identity.run_id = "wp4-nonuniform-source-force-ledger-v1".to_owned();
        card.state.q1_old = vec![0.3, 0.5];
        card.inputs.source = vec![0.01, -0.01];
        card.inputs.force[1] = 0.02;
    })
    .expect("source-force card");
    let mut sink = MemoryMovingEvidenceSink::default();
    let result = solve_moving_gap_card(&forced, &mut sink);
    assert_eq!(
        result.disposition,
        MovingOracleDisposition::Accepted,
        "failure={:?}",
        result.failure_code
    );
    let work = &result.checkpoint.as_ref().unwrap().work_budget;
    assert_ne!(work.force_work.to_bits(), 0.0_f64.to_bits());
    assert_ne!(work.source_work.to_bits(), 0.0_f64.to_bits());
    assert_ne!(work.gap_work_direct.to_bits(), 0.0_f64.to_bits());
    assert_eq!(
        work.gap_work_direct.to_bits(),
        (work.gap_work_chi_component + work.gap_work_pressure_component).to_bits()
    );
}

#[test]
fn quadrature_cap_failure_discards_every_intermediate_candidate() {
    let exhausted = mutate_card(|card| {
        card.state.q1_old = vec![0.3, 0.5];
        let moving = card.moving_gap.as_mut().unwrap();
        moving.maximum_panels = 2;
        moving.solution_change_tolerance = 0.0;
        moving.derivative_difference_tolerance = 0.0;
        moving.chain_defect_normalized_tolerance = 0.0;
        moving.chain_change_normalized_tolerance = 0.0;
    })
    .expect("strict quadrature negative-control card");
    let mut sink = MemoryMovingEvidenceSink::default();
    let result = solve_moving_gap_card(&exhausted, &mut sink);
    assert_eq!(
        result.disposition,
        MovingOracleDisposition::QuadratureExhausted,
        "failure={:?}",
        result.failure_code
    );
    assert_eq!(result.quadrature_solves.len(), 2);
    let coarse_chain = result.quadrature_solves[0]
        .accepted_chain_defect_signed
        .unwrap();
    let refined_chain = result.quadrature_solves[1]
        .accepted_chain_defect_signed
        .unwrap();
    assert!(coarse_chain < 0.0);
    assert!(refined_chain < 0.0);
    assert_ne!(coarse_chain.to_bits(), refined_chain.to_bits());
    let comparison = result.quadrature_solves[1]
        .comparison_to_previous
        .as_ref()
        .unwrap();
    assert!(comparison.mu_difference_relative_inf > 0.0);
    assert!(comparison.chi_difference_relative_inf > 0.0);
    assert!(comparison.chain_defect_change_abs > 0.0);
    let refined_state = result.quadrature_solves[1]
        .newton
        .accepted_state
        .as_ref()
        .unwrap();
    let unknowns = Unknowns::unpack(refined_state, exhausted.grid().cell_count()).unwrap();
    let step = prepare_moving_gap_step_from_card(&exhausted).unwrap();
    let residual = evaluate_schedule_r_moving(&step, &unknowns, 2).unwrap();
    let work = evaluate_moving_work_budget(&exhausted, &step, &unknowns, &residual).unwrap();
    assert!(work.chain_defect_signed < 0.0);
    assert!(
        ((work.raw_budget_signed - work.defect_corrected_budget_signed)
            - work.chain_defect_signed / exhausted.card().step.dt)
            .abs()
            < 2.0e-16
    );
    assert!(result.checkpoint.is_none());
    assert!(result.old_state_unchanged);
    assert_eq!(sink.writes, 0);
}

struct RejectEvidence;

impl MovingGapEvidenceSink for RejectEvidence {
    fn persist_candidate(
        &mut self,
        _card: &ResolvedRunCard,
        _checkpoint: &liquid_light_h_research::moving_oracle_cpu::MovingGapCheckpoint,
        _solves: &[liquid_light_h_research::moving_oracle_cpu::QuadratureSolveEvidence],
    ) -> Result<String, ResearchError> {
        Err(ResearchError::new(
            "moving-evidence-write-injected-v1",
            "test injection",
        ))
    }
}

#[test]
fn failed_solve_or_evidence_never_commits_candidate_state() {
    let capped = mutate_card(|card| {
        for column in &mut card.finite_difference.columns {
            column.cancellation_limit = 2.0;
        }
    })
    .expect("iteration-capped card");
    let mut memory = MemoryMovingEvidenceSink::default();
    let failed = solve_moving_gap_card(&capped, &mut memory);
    assert_ne!(failed.disposition, MovingOracleDisposition::Accepted);
    assert!(failed.checkpoint.is_none());
    assert!(failed.old_state_unchanged);
    assert_eq!(memory.writes, 0);

    let mut reject = RejectEvidence;
    let evidence_failed = solve_moving_gap_card(&card(), &mut reject);
    assert_eq!(
        evidence_failed.disposition,
        MovingOracleDisposition::EvidenceWriteFailure
    );
    assert!(evidence_failed.checkpoint.is_none());
    assert!(evidence_failed.old_state_unchanged);
    assert_eq!(
        evidence_failed.failure_code.as_deref(),
        Some("moving-evidence-write-injected-v1")
    );
}

#[test]
fn nonfinite_moving_controls_are_rejected_before_any_solve() {
    let error = mutate_card(|card| {
        card.moving_gap.as_mut().unwrap().maximum_rate = f64::NAN;
    })
    .unwrap_err();
    assert_eq!(error.reason, "invalid-moving-gap-control-v1");
}

fn three_cell_card(spatial_contract: &str, spatial_shape: Vec<f64>) -> ResolvedRunCard {
    let mut changed = card().card().clone();
    changed.identity.run_id = format!("wp4-three-cell-{spatial_contract}");
    changed.grid.nx = 3;
    changed.grid.ny = 1;
    changed.grid.hx = 1.0 / 3.0;
    changed.grid.hy = 1.0;
    let grid = Grid::new_uniform_equal_area(3, 1, 1.0 / 3.0, 1.0).unwrap();
    changed.step.b_old = vec![1.0; 3];
    changed.step.dependent_cell = 2;
    changed.step.nondependent_order = vec![0, 1];
    changed.state.q1_old = vec![0.23, 0.52, 0.74];
    changed.inputs.potential = vec![0.0; 3];
    changed.inputs.source = vec![0.0; 3];
    changed.inputs.force = vec![0.0; grid.face_count()];
    let unknowns = 10;
    changed.scales.unknown = vec![1.0; unknowns];
    changed.scales.residual = vec![1.0; unknowns];
    let column = changed.finite_difference.columns[0].clone();
    changed.finite_difference.columns = (0..unknowns)
        .map(|index| {
            let mut column = column.clone();
            column.semantic_id = format!("three-cell-probe-{index}");
            column
        })
        .collect();
    let moving = changed.moving_gap.as_mut().unwrap();
    moving.potential_event.before = vec![0.0; 3];
    moving.potential_event.after = vec![0.0; 3];
    spatial_contract.clone_into(&mut moving.path.spatial_contract);
    moving.path.spatial_shape = spatial_shape;
    if spatial_contract == "test4-two-gaussian-cell-average-v1" {
        moving.path.spatial_shape = reference_gaussian_shape(&grid, &moving.path).unwrap();
    }
    moving.path.spatial_shape_hash = path_shape_bits_identity(&moving.path.spatial_shape);
    moving.path.signed_amplitude = -0.01;
    moving.raw_requested_delta_b = moving
        .path
        .spatial_shape
        .iter()
        .map(|shape| {
            if shape.to_bits() == 0 {
                0.0
            } else {
                moving.path.signed_amplitude * shape
            }
        })
        .collect();
    let command_sign = moving.raw_requested_delta_b[0].is_sign_positive();
    moving.path.command_lobe_cells = moving
        .raw_requested_delta_b
        .iter()
        .enumerate()
        .filter(|(_, value)| value.to_bits() != 0 && value.is_sign_positive() == command_sign)
        .map(|(cell, _)| cell)
        .collect();
    moving.path.compensation_lobe_cells = moving
        .raw_requested_delta_b
        .iter()
        .enumerate()
        .filter(|(_, value)| value.to_bits() != 0 && value.is_sign_positive() != command_sign)
        .map(|(cell, _)| cell)
        .collect();
    moving.paired_cells = vec![liquid_light_h_research::contract::GapPairCard {
        command_cell: 0,
        compensation_cell: 2,
    }];
    let raw_volume = moving
        .raw_requested_delta_b
        .iter()
        .map(|increment| grid.cell_area() * increment)
        .collect::<Vec<_>>();
    let gap =
        CertifiedGapIncrement::dependent_last(3, 2, &[(0, raw_volume[0]), (1, raw_volume[1])])
            .unwrap();
    changed.step.delta_v = gap.delta_v().to_vec();
    changed.step.b_next = changed
        .step
        .b_old
        .iter()
        .zip(gap.delta_v())
        .map(|(old, increment)| old + increment / grid.cell_area())
        .collect();
    changed.moving_gap.as_mut().unwrap().endpoint_hash =
        endpoint_bits_identity(&changed.step.b_next);
    let bytes = toml::to_string(&changed).unwrap();
    RunCard::parse_and_validate(bytes.as_bytes()).expect("three-cell card")
}

fn independent_energy(grid: &Grid, b: &[f64], q: &[f64], c_gamma: f64, ell: f64) -> f64 {
    let phi = q
        .iter()
        .zip(b)
        .map(|(amount, gap)| amount / gap)
        .collect::<Vec<_>>();
    let mut energy = 0.0;
    for cell in 0..grid.cell_count() {
        let value = phi[cell];
        let w = value * value * (1.0 - value) * (1.0 - value);
        energy += grid.cell_area() * c_gamma * b[cell] * w / ell;
    }
    for face_index in grid.interior_face_indices() {
        let face = &grid.faces()[face_index];
        let lower = face.lower().unwrap();
        let higher = face.higher().unwrap();
        let interpolated_gap = 0.5 * (b[lower] + b[higher]);
        let phase_gradient = (phi[higher] - phi[lower]) / face.distance();
        energy += c_gamma
            * ell
            * 0.5
            * face.area()
            * face.distance()
            * interpolated_gap
            * phase_gradient
            * phase_gradient;
    }
    energy
}
