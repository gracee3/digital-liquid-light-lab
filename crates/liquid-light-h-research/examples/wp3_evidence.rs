use std::fs;
use std::path::{Path, PathBuf};

use liquid_light_h_research::RunCard;
use liquid_light_h_research::calibration_cpu::run_calibration_study;
use liquid_light_h_research::canonical_cpu::generate_canonical_suite;
use liquid_light_h_research::evidence_cpu::to_evidence_json;
use liquid_light_h_research::newton_cpu::NewtonResult;
use liquid_light_h_research::oracle_cpu::{
    FixedGapCheckpoint, FixedGapEvidenceSink, OracleDisposition, solve_fixed_gap_card,
};
use serde::Serialize;

struct FileEvidenceSink {
    path: PathBuf,
}

#[derive(Serialize)]
struct CandidateEvidence<'a> {
    checkpoint: &'a FixedGapCheckpoint,
    newton: &'a NewtonResult,
}

impl FixedGapEvidenceSink for FileEvidenceSink {
    fn persist_candidate(
        &mut self,
        _card: &liquid_light_h_research::ResolvedRunCard,
        checkpoint: &FixedGapCheckpoint,
        newton: &NewtonResult,
    ) -> Result<String, liquid_light_h_research::ResearchError> {
        let payload = to_evidence_json(&CandidateEvidence { checkpoint, newton })?;
        atomic_write(&self.path, payload.as_bytes()).map_err(|error| {
            liquid_light_h_research::ResearchError::new(
                "evidence-write-failed-v1",
                error.to_string(),
            )
        })?;
        Ok(self.path.display().to_string())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::args_os()
        .nth(1)
        .ok_or("output directory is required")?;
    let output = PathBuf::from(output);
    if !output
        .to_string_lossy()
        .contains("target/h-research/evidence/wp3-fixed-gap")
    {
        return Err("output must be below target/h-research/evidence/wp3-fixed-gap".into());
    }
    fs::create_dir_all(&output)?;
    let calibration = RunCard::parse_and_validate(include_bytes!(
        "../tests/fixtures/run-cards/v1/wp3-calibration-two-cell-relaxation.toml"
    ))?;
    let study = run_calibration_study(&calibration)?;
    if !study.plateau_below_independent_changes {
        return Err("calibration plateau was not independently separated".into());
    }
    atomic_write(
        &output.join("calibration-study.json"),
        to_evidence_json(&study)?.as_bytes(),
    )?;
    atomic_write(
        &output.join("calibration-card.toml"),
        calibration.canonical_bytes(),
    )?;

    let cards = generate_canonical_suite(
        &calibration,
        include_bytes!("../tests/fixtures/run-cards/v1/wp3-canonical-suite.toml"),
    )?;
    for generated in cards {
        let run_id = &generated.resolved.card().identity.run_id;
        atomic_write(
            &output.join(format!("{run_id}.resolved.toml")),
            generated.canonical_bytes.as_bytes(),
        )?;
        let mut sink = FileEvidenceSink {
            path: output.join(format!("{run_id}.candidate.json")),
        };
        let result = solve_fixed_gap_card(&generated.resolved, &mut sink);
        if result.disposition != OracleDisposition::Accepted {
            return Err(format!("{run_id} rejected: {:?}", result.failure_code).into());
        }
        atomic_write(
            &output.join(format!("{run_id}.result.json")),
            to_evidence_json(&result)?.as_bytes(),
        )?;
    }
    Ok(())
}

fn atomic_write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, bytes)?;
    fs::rename(temporary, path)
}
