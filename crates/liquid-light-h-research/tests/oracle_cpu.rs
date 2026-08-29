use liquid_light_h_research::calibration_cpu::run_calibration_study;
use liquid_light_h_research::canonical_cpu::{
    generate_canonical_suite, parse_canonical_suite, run_oracle_failure_suite,
};
use liquid_light_h_research::newton_cpu::NewtonResult;
use liquid_light_h_research::oracle_cpu::{
    FixedGapCheckpoint, FixedGapEvidenceSink, MemoryEvidenceSink, OracleDisposition,
    enforce_dense_envelope, solve_fixed_gap_card,
};
use liquid_light_h_research::residual_cpu::{
    Unknowns, evaluate_schedule_r, prepare_fixed_gap_step_from_card,
};
use liquid_light_h_research::{ResearchError, RunCard};

fn card() -> liquid_light_h_research::ResolvedRunCard {
    RunCard::parse_and_validate(include_bytes!("fixtures/run-cards/v1/tiny-fixed.toml")).unwrap()
}

#[test]
fn card_owned_initial_guess_accepts_atomically_and_replays() {
    let card = card();
    let mut first_sink = MemoryEvidenceSink::default();
    let mut second_sink = MemoryEvidenceSink::default();
    let first = solve_fixed_gap_card(&card, &mut first_sink);
    let second = solve_fixed_gap_card(&card, &mut second_sink);
    assert_eq!(first.disposition, OracleDisposition::Accepted);
    assert_eq!(first_sink.writes, 1);
    assert_eq!(
        first.checkpoint.as_ref().unwrap().accepted_q1,
        second.checkpoint.as_ref().unwrap().accepted_q1
    );
    assert_eq!(
        first.newton.as_ref().unwrap().iterations.len(),
        second.newton.as_ref().unwrap().iterations.len()
    );
    let checkpoint = first.checkpoint.unwrap();
    assert!(checkpoint.diagnostics.phase1_inventory_error_signed.abs() < 1e-12);
    assert!(checkpoint.diagnostics.phase0_inventory_error_signed.abs() < 1e-12);
    assert!(checkpoint.diagnostics.boundary_flux_positive_zero);
    assert!(checkpoint.diagnostics.shared_face_cancellation_exact);
    assert_eq!(
        checkpoint
            .diagnostics
            .fixed_gap_chain_defect_signed
            .to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        checkpoint.diagnostics.energy_budget_signed.to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(checkpoint.gauge_residual.to_bits(), 0.0_f64.to_bits());
}

struct FailingSink;

impl FixedGapEvidenceSink for FailingSink {
    fn persist_candidate(
        &mut self,
        _card: &liquid_light_h_research::ResolvedRunCard,
        _checkpoint: &FixedGapCheckpoint,
        _newton: &NewtonResult,
    ) -> Result<String, ResearchError> {
        Err(ResearchError::new(
            "test-evidence-write-failed-v1",
            "intentional sink rejection",
        ))
    }
}

#[test]
fn evidence_failure_rejects_before_checkpoint_and_preserves_old_state_identity() {
    let card = card();
    let old = card.card().state.q1_old.clone();
    let result = solve_fixed_gap_card(&card, &mut FailingSink);
    assert_eq!(result.disposition, OracleDisposition::EvidenceWriteFailure);
    assert!(result.checkpoint.is_none());
    assert!(result.old_state_unchanged);
    assert_eq!(result.old_state.as_ref().unwrap().q1, old);
    assert_eq!(card.card().state.q1_old, old);
    assert_eq!(
        result.failure_code.as_deref(),
        Some("test-evidence-write-failed-v1")
    );
}

#[test]
fn solved_envelope_and_iteration_schema_caps_reject_before_solve() {
    assert!(enforce_dense_envelope(16, 16).is_ok());
    assert_eq!(
        enforce_dense_envelope(17, 1).unwrap_err().reason,
        "dense-envelope-rejected-v1"
    );
    assert_eq!(
        enforce_dense_envelope(1, 17).unwrap_err().reason,
        "dense-envelope-rejected-v1"
    );
    assert_eq!(
        enforce_dense_envelope(usize::MAX, 2).unwrap_err().reason,
        "dense-envelope-rejected-v1"
    );
    let text = std::str::from_utf8(include_bytes!("fixtures/run-cards/v1/tiny-fixed.toml"))
        .unwrap()
        .replace("maximum_iterations = 12", "maximum_iterations = 51");
    assert_eq!(
        RunCard::parse_and_validate(text.as_bytes())
            .unwrap_err()
            .reason,
        "invalid-solver-control-v1"
    );
}

#[test]
fn committed_canonical_rest_card_binds_the_calibration_identity() {
    let card = RunCard::parse_and_validate(include_bytes!(
        "fixtures/run-cards/v1/wp3-canonical-rest.toml"
    ))
    .unwrap();
    assert_eq!(
        card.card().solver.calibration_id,
        "wp3-calibration-two-cell-relaxation-v1"
    );
    assert_eq!(card.card().solver.linear_library, "faer");
    assert_eq!(card.card().solver.linear_features, ["std", "linalg"]);
    let mut sink = MemoryEvidenceSink::default();
    let result = solve_fixed_gap_card(&card, &mut sink);
    assert_eq!(result.disposition, OracleDisposition::Accepted);
    assert_eq!(
        result.calibration_id,
        "wp3-calibration-two-cell-relaxation-v1"
    );
}

#[test]
fn two_cell_relaxation_calibration_is_nontrivial_and_admissible() {
    let card = RunCard::parse_and_validate(include_bytes!(
        "fixtures/run-cards/v1/wp3-calibration-two-cell-relaxation.toml"
    ))
    .unwrap();
    let mut sink = MemoryEvidenceSink::default();
    let result = solve_fixed_gap_card(&card, &mut sink);
    assert_eq!(
        result.disposition,
        OracleDisposition::Accepted,
        "{result:?}"
    );
    let checkpoint = result.checkpoint.unwrap();
    assert_ne!(checkpoint.accepted_q1, card.card().state.q1_old);
    assert!(checkpoint.accepted_energy < checkpoint.old_state.energy.unwrap());
    assert!(checkpoint.diagnostics.darcy_dissipation >= 0.0);
    assert!(checkpoint.diagnostics.phase_dissipation > 0.0);
    assert!(checkpoint.diagnostics.energy_budget_signed.abs() < 1e-8);
}

#[test]
fn nested_tolerance_plateau_is_below_independent_time_and_grid_changes() {
    let card = RunCard::parse_and_validate(include_bytes!(
        "fixtures/run-cards/v1/wp3-calibration-two-cell-relaxation.toml"
    ))
    .unwrap();
    let study = run_calibration_study(&card).unwrap();
    assert_eq!(study.tolerance_levels.len(), 4);
    assert_eq!(study.time_step_probes.len(), 2);
    assert!(study.plateau_below_independent_changes, "{study:?}");
    assert!(study.plateau_state_inf < study.time_step_separation_inf);
    assert!(study.plateau_energy_abs < study.time_step_energy_separation_abs);
    assert!(study.plateau_energy_abs < study.grid_energy_separation_abs);
    assert_eq!(
        study.grid_probe.diagnostic_id,
        "accepted-free-energy-absolute-difference-v1"
    );
    assert_eq!(study.grid_probe.coarse_accepted_q1.len(), 2);
    assert_eq!(study.grid_probe.fine_accepted_q1.len(), 4);
    assert!(
        (study.grid_probe.coarse_accepted_energy - study.grid_probe.fine_accepted_energy).abs()
            > 0.0
    );
}

#[test]
fn canonical_suite_covers_exactly_labeled_fixed_gap_cases_and_test3_pair() {
    let calibration = RunCard::parse_and_validate(include_bytes!(
        "fixtures/run-cards/v1/wp3-calibration-two-cell-relaxation.toml"
    ))
    .unwrap();
    let generated = generate_canonical_suite(
        &calibration,
        include_bytes!("fixtures/run-cards/v1/wp3-canonical-suite.toml"),
    )
    .unwrap();
    assert_eq!(generated.len(), 7);
    let suite = parse_canonical_suite(include_bytes!(
        "fixtures/run-cards/v1/wp3-canonical-suite.toml"
    ))
    .unwrap();
    assert_eq!(suite.deferrals.len(), 1);
    assert_eq!(suite.deferrals[0].test_id, "test-11");
    assert_eq!(suite.deferrals[0].disposition, "not-evaluated-wp3-v1");
    let mut accepted = Vec::new();
    for item in &generated {
        let mut sink = MemoryEvidenceSink::default();
        let result = solve_fixed_gap_card(&item.resolved, &mut sink);
        assert_eq!(
            result.disposition,
            OracleDisposition::Accepted,
            "{}: {result:?}",
            item.resolved.card().identity.run_id
        );
        let checkpoint = result.checkpoint.unwrap();
        assert!(checkpoint.diagnostics.boundary_flux_positive_zero);
        assert!(checkpoint.diagnostics.shared_face_cancellation_exact);
        assert!(checkpoint.diagnostics.phase1_inventory_error_signed.abs() < 1e-8);
        assert!(checkpoint.diagnostics.phase0_inventory_error_signed.abs() < 1e-8);
        accepted.push(checkpoint);
    }
    assert_eq!(accepted[0].accepted_q1, [0.5, 0.5]);
    assert_eq!(accepted[1].accepted_q1, [0.0, 0.0]);
    assert_eq!(accepted[2].accepted_q1, accepted[3].accepted_q1);
    assert_eq!(
        accepted[2]
            .diagnostics
            .phase1_inventory_error_signed
            .to_bits(),
        accepted[3]
            .diagnostics
            .phase1_inventory_error_signed
            .to_bits()
    );
    assert!((accepted[2].accepted_energy - accepted[3].accepted_energy).abs() < 1.0e-14);
    assert!(accepted[4].accepted_energy < accepted[4].old_state.energy.unwrap());
    assert_ne!(accepted[5].accepted_q1, [0.5, 0.5]);

    let zero_step = prepare_fixed_gap_step_from_card(&generated[2].resolved).unwrap();
    let tilt_step = prepare_fixed_gap_step_from_card(&generated[3].resolved).unwrap();
    let zero_unknowns = Unknowns {
        q1_next: accepted[2].accepted_q1.clone(),
        mu_bar_q: accepted[2].accepted_mu_bar_q.clone(),
        pressure: accepted[2].accepted_pressure.clone(),
        lambda_p: accepted[2].accepted_lambda_p,
    };
    let tilt_unknowns = Unknowns {
        q1_next: accepted[3].accepted_q1.clone(),
        mu_bar_q: accepted[3].accepted_mu_bar_q.clone(),
        pressure: accepted[3].accepted_pressure.clone(),
        lambda_p: accepted[3].accepted_lambda_p,
    };
    let zero_residual = evaluate_schedule_r(&zero_step, &zero_unknowns).unwrap();
    let tilt_residual = evaluate_schedule_r(&tilt_step, &tilt_unknowns).unwrap();
    assert_eq!(zero_residual.total_flux, tilt_residual.total_flux);
    assert_eq!(zero_residual.phase_flux, tilt_residual.phase_flux);
    assert_eq!(accepted[2].accepted_pressure, accepted[3].accepted_pressure);

    let gauge_card = &generated[6].resolved;
    let checkpoint = &accepted[6];
    let step = prepare_fixed_gap_step_from_card(gauge_card).unwrap();
    let baseline = Unknowns {
        q1_next: checkpoint.accepted_q1.clone(),
        mu_bar_q: checkpoint.accepted_mu_bar_q.clone(),
        pressure: checkpoint.accepted_pressure.clone(),
        lambda_p: checkpoint.accepted_lambda_p,
    };
    let mut shifted = baseline.clone();
    for pressure in &mut shifted.pressure {
        *pressure += 17.0;
    }
    let baseline_residual = evaluate_schedule_r(&step, &baseline).unwrap();
    let shifted_residual = evaluate_schedule_r(&step, &shifted).unwrap();
    assert!(
        baseline_residual
            .total_flux
            .iter()
            .zip(&shifted_residual.total_flux)
            .all(|(baseline, shifted)| (baseline - shifted).abs() < 1e-14)
    );
    assert!((baseline_residual.r_gauge - shifted_residual.r_gauge).abs() > 1.0);

    for _ in 0..32 {
        let mut sink = MemoryEvidenceSink::default();
        let phase0 = solve_fixed_gap_card(&generated[1].resolved, &mut sink);
        assert_eq!(phase0.checkpoint.unwrap().accepted_q1, [0.0, 0.0]);
    }
}

#[test]
fn test15_oracle_failure_suite_identifies_and_preserves_old_state() {
    let calibration = RunCard::parse_and_validate(include_bytes!(
        "fixtures/run-cards/v1/wp3-calibration-two-cell-relaxation.toml"
    ))
    .unwrap();
    let suite = run_oracle_failure_suite(&calibration).unwrap();
    assert!(!suite.nonfinite_preflight.solver_invoked);
    assert!(suite.nonfinite_preflight.old_state_unchanged);
    assert_eq!(
        suite.nonfinite_preflight.failure_code,
        "invalid-run-card-state-v1"
    );
    for case in [
        suite.envelope_failure,
        suite.preparation_failure,
        suite.old_state_diagnostic_failure,
        suite.iteration_cap_failure,
        suite.admission_failure,
        suite.evidence_write_failure,
    ] {
        assert!(case.result.old_state.is_some(), "{}", case.case_id);
        assert!(case.result.old_state_unchanged, "{}", case.case_id);
        assert!(case.result.checkpoint.is_none(), "{}", case.case_id);
        let resolved = RunCard::parse_and_validate(case.resolved_card_bytes.as_bytes()).unwrap();
        let identity = case.result.old_state.unwrap();
        assert!(!identity.run_id.is_empty());
        assert_eq!(identity.run_id, resolved.card().identity.run_id);
        assert_eq!(identity.q1, resolved.card().state.q1_old);
        assert_eq!(identity.gap, resolved.card().step.b_old);
    }
}
