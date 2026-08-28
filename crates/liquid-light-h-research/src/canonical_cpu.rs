use serde::{Deserialize, Serialize};

use crate::contract::{ResearchError, ResolvedRunCard, RunCard};

pub const CANONICAL_SUITE_ID: &str = "h-wp3-canonical-suite-v1";

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CanonicalSuite {
    pub contract: String,
    pub calibration_card_sha256: String,
    pub calibration_evidence_sha256: String,
    pub source_commit: String,
    pub scenarios: Vec<CanonicalScenario>,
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

pub fn generate_canonical_suite(
    calibration_card: &ResolvedRunCard,
    suite_bytes: &[u8],
) -> Result<Vec<GeneratedCanonicalCard>, ResearchError> {
    let suite_text = std::str::from_utf8(suite_bytes)
        .map_err(|_| ResearchError::new("invalid-canonical-suite-v1", "suite is not UTF-8"))?;
    let suite: CanonicalSuite = toml::from_str(suite_text)
        .map_err(|error| ResearchError::new("invalid-canonical-suite-v1", error.to_string()))?;
    if suite.contract != CANONICAL_SUITE_ID
        || suite.source_commit.is_empty()
        || !is_sha256(&suite.calibration_card_sha256)
        || !is_sha256(&suite.calibration_evidence_sha256)
        || suite.scenarios.len() < 5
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

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
