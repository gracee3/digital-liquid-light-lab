use std::fs;
use std::path::{Path, PathBuf};

use liquid_light_h_research::RunCard;
use liquid_light_h_research::calibration_cpu::run_calibration_study;
use liquid_light_h_research::canonical_cpu::{
    generate_canonical_suite, parse_canonical_suite, run_oracle_failure_suite,
};
use liquid_light_h_research::evidence_cpu::to_evidence_json;
use liquid_light_h_research::newton_cpu::NewtonResult;
use liquid_light_h_research::oracle_cpu::{
    FixedGapCheckpoint, FixedGapEvidenceSink, FixedGapOracleResult, OracleDisposition,
    solve_fixed_gap_card,
};
use liquid_light_h_research::residual_cpu::{
    Unknowns, evaluate_schedule_r, prepare_fixed_gap_step_from_card,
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

#[derive(Serialize)]
struct Test3PairEvidence {
    contract_id: &'static str,
    zero_run_id: String,
    tilt_run_id: String,
    q1_difference_inf: f64,
    total_flux_difference_inf: f64,
    phase_flux_difference_inf: f64,
    mean_zero_pressure_difference_inf: f64,
    accepted_energy_difference_signed: f64,
    common_potential_integral: f64,
    paired_comparison_passed: bool,
    potential_jump_subcase: &'static str,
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

    let suite_bytes = include_bytes!("../tests/fixtures/run-cards/v1/wp3-canonical-suite.toml");
    let suite = parse_canonical_suite(suite_bytes)?;
    atomic_write(
        &output.join("canonical-suite-manifest.json"),
        to_evidence_json(&suite)?.as_bytes(),
    )?;
    let cards = generate_canonical_suite(&calibration, suite_bytes)?;
    let mut results = Vec::new();
    for generated in &cards {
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
        results.push(result);
    }
    let test3_pair = compare_test3_pair(&cards, &results)?;
    atomic_write(
        &output.join("test3-density-matched-pair.json"),
        to_evidence_json(&test3_pair)?.as_bytes(),
    )?;
    let failures = run_oracle_failure_suite(&calibration)?;
    atomic_write(
        &output.join("test15-oracle-failures.json"),
        to_evidence_json(&failures)?.as_bytes(),
    )?;
    Ok(())
}

fn compare_test3_pair(
    cards: &[liquid_light_h_research::canonical_cpu::GeneratedCanonicalCard],
    results: &[FixedGapOracleResult],
) -> Result<Test3PairEvidence, Box<dyn std::error::Error>> {
    let zero_index = cards
        .iter()
        .position(|card| {
            card.resolved.card().identity.run_id
                == "wp3-canonical-density-matched-zero-potential-v1"
        })
        .ok_or("zero-potential Test 3 card is missing")?;
    let tilt_index = cards
        .iter()
        .position(|card| {
            card.resolved.card().identity.run_id == "wp3-canonical-density-matched-tilt-v1"
        })
        .ok_or("tilt Test 3 card is missing")?;
    let zero_checkpoint = results[zero_index]
        .checkpoint
        .as_ref()
        .ok_or("zero-potential checkpoint is missing")?;
    let tilt_checkpoint = results[tilt_index]
        .checkpoint
        .as_ref()
        .ok_or("tilt checkpoint is missing")?;
    let zero_residual = checkpoint_residual(&cards[zero_index].resolved, zero_checkpoint)?;
    let tilt_residual = checkpoint_residual(&cards[tilt_index].resolved, tilt_checkpoint)?;
    let grid = cards[zero_index].resolved.grid();
    let common_potential_integral = cards[tilt_index]
        .resolved
        .card()
        .inputs
        .potential
        .iter()
        .map(|potential| grid.cell_area() * potential)
        .sum::<f64>();
    let evidence = Test3PairEvidence {
        contract_id: "h-wp3-test3-density-matched-pair-v1",
        zero_run_id: cards[zero_index].resolved.card().identity.run_id.clone(),
        tilt_run_id: cards[tilt_index].resolved.card().identity.run_id.clone(),
        q1_difference_inf: difference_inf(
            &zero_checkpoint.accepted_q1,
            &tilt_checkpoint.accepted_q1,
        ),
        total_flux_difference_inf: difference_inf(
            &zero_residual.total_flux,
            &tilt_residual.total_flux,
        ),
        phase_flux_difference_inf: difference_inf(
            &zero_residual.phase_flux,
            &tilt_residual.phase_flux,
        ),
        mean_zero_pressure_difference_inf: difference_inf(
            &zero_checkpoint.accepted_pressure,
            &tilt_checkpoint.accepted_pressure,
        ),
        accepted_energy_difference_signed: tilt_checkpoint.accepted_energy
            - zero_checkpoint.accepted_energy,
        common_potential_integral,
        paired_comparison_passed: false,
        potential_jump_subcase: "not-evaluated-wp3-deferred-to-wp4-v1",
    };
    let paired_comparison_passed = evidence.q1_difference_inf == 0.0
        && evidence.total_flux_difference_inf == 0.0
        && evidence.phase_flux_difference_inf == 0.0
        && evidence.mean_zero_pressure_difference_inf == 0.0
        && evidence.accepted_energy_difference_signed.abs() < 1.0e-14
        && evidence.common_potential_integral == 0.0;
    Ok(Test3PairEvidence {
        paired_comparison_passed,
        ..evidence
    })
}

fn checkpoint_residual(
    card: &liquid_light_h_research::ResolvedRunCard,
    checkpoint: &FixedGapCheckpoint,
) -> Result<liquid_light_h_research::residual_cpu::ResidualEvaluation, Box<dyn std::error::Error>> {
    let step = prepare_fixed_gap_step_from_card(card)?;
    let unknowns = Unknowns {
        q1_next: checkpoint.accepted_q1.clone(),
        mu_bar_q: checkpoint.accepted_mu_bar_q.clone(),
        pressure: checkpoint.accepted_pressure.clone(),
        lambda_p: checkpoint.accepted_lambda_p,
    };
    Ok(evaluate_schedule_r(&step, &unknowns)?)
}

fn difference_inf(left: &[f64], right: &[f64]) -> f64 {
    left.iter()
        .zip(right)
        .map(|(left, right)| (left - right).abs())
        .fold(0.0, f64::max)
}

fn atomic_write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, bytes)?;
    fs::rename(temporary, path)
}
