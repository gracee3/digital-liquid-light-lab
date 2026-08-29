use serde::{Deserialize, Serialize};

use crate::calibration_cpu::resized_card_for_test;
use crate::contract::{ResearchError, ResolvedRunCard, RunCard};
use crate::newton_cpu::NewtonResult;
use crate::oracle_cpu::{
    FixedGapCheckpoint, FixedGapEvidenceSink, FixedGapOracleResult, MemoryEvidenceSink,
    OracleDisposition, solve_fixed_gap_card,
};

pub const CANONICAL_SUITE_ID: &str = "h-wp3-canonical-suite-v1";

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CanonicalSuite {
    pub contract: String,
    pub failure_contract: String,
    pub calibration_card_sha256: String,
    pub calibration_evidence_sha256: String,
    pub source_commit: String,
    pub scenarios: Vec<CanonicalScenario>,
    pub deferrals: Vec<CoverageDeferral>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CoverageDeferral {
    pub test_id: String,
    pub disposition: String,
    pub reason: String,
    pub next_gate: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CanonicalScenario {
    pub run_id: String,
    pub test_ids: Vec<String>,
    pub q1_old: Vec<f64>,
    pub potential: Vec<f64>,
    pub source: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct GeneratedCanonicalCard {
    pub test_ids: Vec<String>,
    pub canonical_bytes: String,
    pub resolved: ResolvedRunCard,
}

#[derive(Debug, Clone, Serialize)]
pub struct RejectedInputEvidence {
    pub test_id: &'static str,
    pub case_id: &'static str,
    pub solver_invoked: bool,
    pub old_q1_bits_before: Vec<u64>,
    pub old_q1_bits_after: Vec<u64>,
    pub old_state_unchanged: bool,
    pub failure_code: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct OracleFailureEvidence {
    pub test_id: &'static str,
    pub case_id: &'static str,
    pub resolved_card_bytes: String,
    pub result: FixedGapOracleResult,
}

#[derive(Debug, Clone, Serialize)]
pub struct OracleFailureSuite {
    pub contract_id: &'static str,
    pub nonfinite_preflight: RejectedInputEvidence,
    pub envelope_failure: OracleFailureEvidence,
    pub preparation_failure: OracleFailureEvidence,
    pub old_state_diagnostic_failure: OracleFailureEvidence,
    pub iteration_cap_failure: OracleFailureEvidence,
    pub admission_failure: OracleFailureEvidence,
    pub evidence_write_failure: OracleFailureEvidence,
}

pub fn generate_canonical_suite(
    calibration_card: &ResolvedRunCard,
    suite_bytes: &[u8],
) -> Result<Vec<GeneratedCanonicalCard>, ResearchError> {
    let suite = parse_canonical_suite(suite_bytes)?;
    if suite.contract != CANONICAL_SUITE_ID
        || suite.failure_contract != "h-wp3-oracle-failure-suite-v1"
        || suite.source_commit.is_empty()
        || !is_sha256(&suite.calibration_card_sha256)
        || !is_sha256(&suite.calibration_evidence_sha256)
        || suite.scenarios.len() < 7
        || suite.deferrals.len() != 1
        || suite.deferrals[0].test_id != "test-11"
        || suite.deferrals[0].disposition != "not-evaluated-wp3-v1"
        || suite.deferrals[0].reason.is_empty()
        || suite.deferrals[0].next_gate.is_empty()
    {
        return Err(ResearchError::new(
            "invalid-canonical-suite-v1",
            "suite identity, hashes, provenance, or breadth is invalid",
        ));
    }
    let n = calibration_card.grid().cell_count();
    let mut generated = Vec::new();
    for scenario in suite.scenarios {
        if scenario.run_id.is_empty()
            || scenario.test_ids.is_empty()
            || scenario.q1_old.len() != n
            || scenario.potential.len() != n
            || scenario.source.len() != n
            || scenario
                .q1_old
                .iter()
                .chain(&scenario.potential)
                .chain(&scenario.source)
                .any(|value| !value.is_finite())
        {
            return Err(ResearchError::new(
                "invalid-canonical-suite-v1",
                "scenario fields do not match the calibration grid",
            ));
        }
        let mut card = calibration_card.card().clone();
        card.identity.run_id.clone_from(&scenario.run_id);
        card.provenance.test_id = scenario.test_ids.join("+");
        card.provenance.generator = CANONICAL_SUITE_ID.into();
        card.provenance
            .source_commit
            .clone_from(&suite.source_commit);
        card.state.q1_old = scenario.q1_old;
        card.inputs.potential = scenario.potential;
        card.inputs.source = scenario.source;
        card.solver
            .calibration_card_sha256
            .clone_from(&suite.calibration_card_sha256);
        card.solver
            .calibration_evidence_sha256
            .clone_from(&suite.calibration_evidence_sha256);
        let mut canonical_bytes = toml::to_string(&card).map_err(|error| {
            ResearchError::new("canonical-card-serialization-v1", error.to_string())
        })?;
        if !canonical_bytes.ends_with('\n') {
            canonical_bytes.push('\n');
        }
        let resolved = RunCard::parse_and_validate(canonical_bytes.as_bytes())?;
        generated.push(GeneratedCanonicalCard {
            test_ids: scenario.test_ids,
            canonical_bytes,
            resolved,
        });
    }
    Ok(generated)
}

pub fn parse_canonical_suite(suite_bytes: &[u8]) -> Result<CanonicalSuite, ResearchError> {
    let suite_text = std::str::from_utf8(suite_bytes)
        .map_err(|_| ResearchError::new("invalid-canonical-suite-v1", "suite is not UTF-8"))?;
    toml::from_str(suite_text)
        .map_err(|error| ResearchError::new("invalid-canonical-suite-v1", error.to_string()))
}

pub fn run_oracle_failure_suite(
    calibration_card: &ResolvedRunCard,
) -> Result<OracleFailureSuite, ResearchError> {
    let mut nonfinite = calibration_card.card().clone();
    nonfinite.identity.run_id = "wp3-test15-nonfinite-preflight-v1".into();
    nonfinite.state.q1_old[0] = f64::NAN;
    let old_q1_bits_before = nonfinite
        .state
        .q1_old
        .iter()
        .map(|value| value.to_bits())
        .collect::<Vec<_>>();
    let nonfinite_bytes = serialize_card(&nonfinite)?;
    let failure_code = RunCard::parse_and_validate(nonfinite_bytes.as_bytes())
        .expect_err("nonfinite card must reject")
        .reason
        .to_owned();
    let old_q1_bits_after = nonfinite
        .state
        .q1_old
        .iter()
        .map(|value| value.to_bits())
        .collect::<Vec<_>>();
    let nonfinite_preflight = RejectedInputEvidence {
        test_id: "test-15",
        case_id: "nonfinite-card-preflight-v1",
        solver_invoked: false,
        old_state_unchanged: old_q1_bits_before == old_q1_bits_after,
        old_q1_bits_before,
        old_q1_bits_after,
        failure_code,
    };

    let mut envelope = resized_card_for_test(calibration_card, 17)?;
    envelope.identity.run_id = "wp3-test15-envelope-rejection-v1".into();
    let envelope_failure = execute_failure_case("dense-envelope-v1", &envelope)?;
    if envelope_failure.result.disposition != OracleDisposition::EnvelopeRejected {
        return Err(ResearchError::new(
            "failure-suite-mismatch-v1",
            "envelope case did not report envelope rejection",
        ));
    }

    let mut preparation = calibration_card.card().clone();
    preparation.identity.run_id = "wp3-test15-preparation-rejection-v1".into();
    preparation.step.delta_v = vec![0.01, -0.01];
    preparation.step.b_next = preparation
        .step
        .b_old
        .iter()
        .zip(&preparation.step.delta_v)
        .map(|(old, delta)| old + delta / calibration_card.grid().cell_area())
        .collect();
    let preparation_failure = execute_failure_case("moving-gap-preparation-v1", &preparation)?;
    if preparation_failure.result.disposition != OracleDisposition::PreparationFailure {
        return Err(ResearchError::new(
            "failure-suite-mismatch-v1",
            "preparation case did not report preparation failure",
        ));
    }

    let mut old_state_diagnostic = calibration_card.card().clone();
    old_state_diagnostic.identity.run_id = "wp3-test15-old-state-diagnostic-rejection-v1".into();
    old_state_diagnostic.inputs.c_gamma = -1.0;
    let old_state_diagnostic_failure =
        execute_failure_case("old-state-diagnostic-v1", &old_state_diagnostic)?;
    if old_state_diagnostic_failure.result.disposition != OracleDisposition::PreparationFailure
        || old_state_diagnostic_failure
            .result
            .old_state
            .as_ref()
            .and_then(|identity| identity.diagnostic_failure_code.as_deref())
            != Some("invalid-material-domain-v1")
    {
        return Err(ResearchError::new(
            "failure-suite-mismatch-v1",
            "old-state diagnostic case did not retain its identified failure",
        ));
    }

    let mut iteration = calibration_card.card().clone();
    iteration.identity.run_id = "wp3-test15-iteration-cap-v1".into();
    iteration.solver.maximum_iterations = 1;
    iteration.solver.residual_tolerances.fill(1.0e-14);
    iteration.solver.residual_relative_tolerances.fill(1.0e-14);
    iteration.solver.update_tolerances.fill(1.0e-14);
    iteration.solver.update_relative_tolerances.fill(1.0e-14);
    let iteration_cap_failure = execute_failure_case("newton-iteration-cap-v1", &iteration)?;
    if iteration_cap_failure.result.disposition != OracleDisposition::NewtonFailure
        || iteration_cap_failure.result.failure_code.as_deref() != Some("newton-iteration-cap-v1")
    {
        return Err(ResearchError::new(
            "failure-suite-mismatch-v1",
            "iteration case did not report the Newton iteration cap",
        ));
    }

    let mut admission = calibration_card.card().clone();
    admission.identity.run_id = "wp3-test15-admission-rejection-v1".into();
    admission.solver.maximum_energy_budget_defect = 0.0;
    let admission_failure = execute_failure_case("post-solve-admission-v1", &admission)?;
    if admission_failure.result.disposition != OracleDisposition::AdmissionFailure {
        return Err(ResearchError::new(
            "failure-suite-mismatch-v1",
            "admission case did not report post-solve rejection",
        ));
    }

    let evidence_card_bytes = serialize_card(calibration_card.card())?;
    let mut rejecting_sink = RejectingEvidenceSink;
    let evidence_result = solve_fixed_gap_card(calibration_card, &mut rejecting_sink);
    if evidence_result.disposition != OracleDisposition::EvidenceWriteFailure {
        return Err(ResearchError::new(
            "failure-suite-mismatch-v1",
            "evidence case did not report evidence-write rejection",
        ));
    }
    let evidence_write_failure = OracleFailureEvidence {
        test_id: "test-15",
        case_id: "evidence-write-before-checkpoint-v1",
        resolved_card_bytes: evidence_card_bytes,
        result: evidence_result,
    };

    for evidence in [
        &envelope_failure,
        &preparation_failure,
        &old_state_diagnostic_failure,
        &iteration_cap_failure,
        &admission_failure,
        &evidence_write_failure,
    ] {
        if evidence.result.old_state.is_none()
            || !evidence.result.old_state_unchanged
            || evidence.result.checkpoint.is_some()
        {
            return Err(ResearchError::new(
                "failure-suite-atomicity-v1",
                format!("{} lacks complete unchanged-old evidence", evidence.case_id),
            ));
        }
    }

    Ok(OracleFailureSuite {
        contract_id: "h-wp3-oracle-failure-suite-v1",
        nonfinite_preflight,
        envelope_failure,
        preparation_failure,
        old_state_diagnostic_failure,
        iteration_cap_failure,
        admission_failure,
        evidence_write_failure,
    })
}

struct RejectingEvidenceSink;

impl FixedGapEvidenceSink for RejectingEvidenceSink {
    fn persist_candidate(
        &mut self,
        _card: &ResolvedRunCard,
        _checkpoint: &FixedGapCheckpoint,
        _newton: &NewtonResult,
    ) -> Result<String, ResearchError> {
        Err(ResearchError::new(
            "test15-evidence-write-failed-v1",
            "intentional evidence sink rejection",
        ))
    }
}

fn execute_failure_case(
    case_id: &'static str,
    card: &RunCard,
) -> Result<OracleFailureEvidence, ResearchError> {
    let resolved_card_bytes = serialize_card(card)?;
    let resolved = RunCard::parse_and_validate(resolved_card_bytes.as_bytes())?;
    let mut sink = MemoryEvidenceSink::default();
    let result = solve_fixed_gap_card(&resolved, &mut sink);
    Ok(OracleFailureEvidence {
        test_id: "test-15",
        case_id,
        resolved_card_bytes,
        result,
    })
}

fn serialize_card(card: &RunCard) -> Result<String, ResearchError> {
    let mut bytes = toml::to_string(card).map_err(|error| {
        ResearchError::new("canonical-card-serialization-v1", error.to_string())
    })?;
    if !bytes.ends_with('\n') {
        bytes.push('\n');
    }
    Ok(bytes)
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
