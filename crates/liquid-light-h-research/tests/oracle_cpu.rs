use liquid_light_h_research::RunCard;
use liquid_light_h_research::oracle_cpu::{
    OracleDisposition, enforce_dense_envelope, solve_fixed_gap_card,
};

fn card() -> liquid_light_h_research::ResolvedRunCard {
    RunCard::parse_and_validate(include_bytes!("fixtures/run-cards/v1/tiny-fixed.toml")).unwrap()
}

#[test]
fn rest_and_nontrivial_initial_guesses_accept_atomically_and_replay() {
    let card = card();
    let rest = solve_fixed_gap_card(&card, &[0.5, 0.0, 0.0, 0.0]).unwrap();
    assert_eq!(rest.disposition, OracleDisposition::Accepted);
    let a = solve_fixed_gap_card(&card, &[0.4, 0.2, 0.3, 0.1]).unwrap();
    let b = solve_fixed_gap_card(&card, &[0.4, 0.2, 0.3, 0.1]).unwrap();
    assert_eq!(a.disposition, OracleDisposition::Accepted);
    assert_eq!(
        a.checkpoint.as_ref().unwrap().accepted_q1,
        b.checkpoint.as_ref().unwrap().accepted_q1
    );
    let checkpoint = a.checkpoint.unwrap();
    assert!((checkpoint.accepted_q1[0] - 0.5).abs() < 1e-10);
    assert!((checkpoint.accepted_inventory - checkpoint.expected_inventory).abs() < 1e-12);
    assert!(
        checkpoint.accepted_energy
            <= checkpoint.old_energy + card.card().solver.maximum_energy_increase
    );
    assert!(checkpoint.gauge_residual.abs() <= 1e-10);
}

#[test]
fn failure_keeps_checkpoint_absent_and_old_card_state_unchanged() {
    let bytes =
        std::str::from_utf8(include_bytes!("fixtures/run-cards/v1/tiny-fixed.toml")).unwrap();
    let limited = bytes.replace("maximum_iterations = 12", "maximum_iterations = 1");
    let card = RunCard::parse_and_validate(limited.as_bytes()).unwrap();
    let result = solve_fixed_gap_card(&card, &[0.01, 10.0, 5.0, 2.0]).unwrap();
    assert_ne!(result.disposition, OracleDisposition::Accepted);
    assert!(result.checkpoint.is_none());
    assert_eq!(card.card().state.q1_old, [0.5]);
}

#[test]
fn solved_envelope_rejects_before_allocation() {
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
}

#[test]
fn committed_canonical_rest_card_accepts_with_frozen_calibration() {
    let card = RunCard::parse_and_validate(include_bytes!(
        "fixtures/run-cards/v1/wp3-canonical-rest.toml"
    ))
    .unwrap();
    assert_eq!(
        card.card().solver.calibration_id,
        "tiny-fixed-calibration-v1"
    );
    let result = solve_fixed_gap_card(&card, &[0.4, 0.2, 0.3, 0.1]).unwrap();
    assert_eq!(result.disposition, OracleDisposition::Accepted);
    assert_eq!(result.calibration_id, "tiny-fixed-calibration-v1");
}
