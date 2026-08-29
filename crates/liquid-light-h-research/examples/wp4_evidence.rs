#![allow(clippy::assigning_clones, clippy::too_many_lines)]

use std::fs;
use std::path::{Path, PathBuf};

use liquid_light_h_research::contract::endpoint_bits_identity;
use liquid_light_h_research::evidence_cpu::to_evidence_json;
use liquid_light_h_research::moving_oracle_cpu::{
    MovingGapCheckpoint, MovingGapEvidenceSink, MovingGapOracleResult, MovingOracleDisposition,
    QuadratureSolveEvidence, solve_moving_gap_card,
};
use liquid_light_h_research::moving_residual_cpu::{
    evaluate_schedule_r_moving, prepare_moving_gap_step_from_card,
};
use liquid_light_h_research::quadrature_cpu::{GL8_NODES, GL8_WEIGHTS, integrate_monomial};
use liquid_light_h_research::residual_cpu::{
    Unknowns, assemble_integrated_continuity, evaluate_schedule_r, prepare_fixed_gap_step_from_card,
};
use liquid_light_h_research::{CertifiedGapIncrement, Grid, ResolvedRunCard, RunCard};
use serde::Serialize;

struct FileEvidenceSink {
    path: PathBuf,
}

#[derive(Serialize)]
struct CandidateEvidence<'a> {
    checkpoint: &'a MovingGapCheckpoint,
    quadrature_solves: &'a [QuadratureSolveEvidence],
}

impl MovingGapEvidenceSink for FileEvidenceSink {
    fn persist_candidate(
        &mut self,
        _card: &ResolvedRunCard,
        checkpoint: &MovingGapCheckpoint,
        solves: &[QuadratureSolveEvidence],
    ) -> Result<String, liquid_light_h_research::ResearchError> {
        let payload = to_evidence_json(&CandidateEvidence {
            checkpoint,
            quadrature_solves: solves,
        })?;
        atomic_write(&self.path, payload.as_bytes()).map_err(|error| {
            liquid_light_h_research::ResearchError::new(
                "evidence-write-failed-v1",
                error.to_string(),
            )
        })?;
        Ok(self.path.display().to_string())
    }
}

#[derive(Serialize)]
struct PotentialComparison {
    contract_id: &'static str,
    base_run_id: String,
    event_run_id: String,
    q1_difference_inf: f64,
    total_flux_difference_inf: f64,
    phase_flux_difference_inf: f64,
    pressure_difference_inf: f64,
    potential_work: f64,
    direct_energy_jump: f64,
    event_identity_defect_signed: f64,
    density_matched_relative_null_passed: bool,
}

#[derive(Serialize)]
struct FixedReductionEvidence {
    contract_id: &'static str,
    residual_difference_inf: f64,
    moving_branch_used_quadrature: bool,
}

#[derive(Serialize)]
struct Gl8Evidence {
    contract_id: &'static str,
    node_bits: Vec<u64>,
    weight_bits: Vec<u64>,
    symmetric: bool,
    positive: bool,
    weight_sum: f64,
    monomial_errors_0_through_15: Vec<f64>,
}

#[derive(Serialize)]
struct Hda003Evidence {
    contract_id: &'static str,
    delta_v_bits: Vec<u64>,
    structural_sum_bits: u64,
    divided_rate_sum_dt_tenth: f64,
    divided_rate_sum_dt_sixtieth: f64,
    integrated_rows_dt_tenth: Vec<f64>,
    integrated_rows_dt_sixtieth: Vec<f64>,
    exterior_positive_zero: bool,
}

#[derive(Serialize)]
struct FailureEvidence {
    case_id: String,
    disposition: String,
    reason: String,
    old_state_unchanged: bool,
    checkpoint_absent: bool,
}

#[derive(Serialize)]
struct CanonicalSummary {
    contract_id: &'static str,
    evidence_source: String,
    canonical_run_id: String,
    accepted_panels: usize,
    quadrature_evaluations: usize,
    chain_defect_signed: f64,
    raw_budget_signed: f64,
    corrected_budget_signed: f64,
    gap_work_direct: f64,
    force_work: f64,
    source_work: f64,
    press_return_q1_error_inf: f64,
    strict_quadrature_disposition: String,
    strict_quadrature_reason: String,
    pigment_disposition: &'static str,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("output directory is required")?,
    );
    let source = std::env::args()
        .nth(2)
        .ok_or("exact evidence source SHA is required")?;
    if source.len() != 40 || !source.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("evidence source must be a full hexadecimal commit SHA".into());
    }
    if !output
        .to_string_lossy()
        .contains("target/h-research/evidence/wp4-moving-gap")
    {
        return Err("output must be below target/h-research/evidence/wp4-moving-gap".into());
    }
    fs::create_dir_all(&output)?;

    let template = RunCard::parse_and_validate(include_bytes!(
        "../tests/fixtures/run-cards/v1/wp4-canonical-moving.toml"
    ))?;
    let canonical = variant(&template, &source, |_| {})?;
    let canonical_result = run_and_write(&output, "wp4-canonical-moving", &canonical)?;
    require_accepted(&canonical_result, "canonical moving")?;
    let canonical_checkpoint = canonical_result
        .checkpoint
        .as_ref()
        .ok_or("missing checkpoint")?;

    let reverse = variant(&canonical, &source, |card| {
        card.identity.run_id = "wp4-canonical-uniform-phase-lift-return-v1".to_owned();
        card.provenance.test_id = "wp4-test-4-return-path".to_owned();
        card.step.b_old = vec![0.99, 1.01];
        card.step.b_next = vec![1.0, 1.0];
        card.step.delta_v = vec![0.005, -0.005];
        card.state.q1_old = canonical_checkpoint.accepted_q1.clone();
        let moving = card.moving_gap.as_mut().expect("moving card");
        moving.raw_trace_id = "wp4-return-request-v1".to_owned();
        moving.admitted_trace_id = "wp4-return-admitted-v1".to_owned();
        moving.raw_requested_delta_b = vec![0.01, -0.01];
        moving.endpoint_hash = endpoint_bits_identity(&card.step.b_next);
    })?;
    let reverse_result = run_and_write(&output, "wp4-canonical-return", &reverse)?;
    require_accepted(&reverse_result, "canonical return")?;

    let event_card = variant(&canonical, &source, |card| {
        card.identity.run_id = "wp4-density-matched-potential-event-v1".to_owned();
        card.provenance.test_id = "wp4-test-3-between-state-potential-event".to_owned();
        card.inputs.potential = vec![2.0, 2.0];
        let event = &mut card
            .moving_gap
            .as_mut()
            .expect("moving card")
            .potential_event;
        event.before = vec![0.0, 0.0];
        event.after = vec![2.0, 2.0];
    })?;
    let event_result = run_and_write(&output, "wp4-potential-event", &event_card)?;
    require_accepted(&event_result, "potential event")?;
    let potential_comparison =
        compare_potential_pair(&canonical, &canonical_result, &event_card, &event_result)?;
    atomic_write(
        &output.join("potential-event-comparison.json"),
        to_evidence_json(&potential_comparison)?.as_bytes(),
    )?;

    let source_force = variant(&canonical, &source, |card| {
        card.identity.run_id = "wp4-nonuniform-source-force-ledger-v1".to_owned();
        card.provenance.test_id = "wp4-test-10-source-force-work-separation".to_owned();
        card.state.q1_old = vec![0.3, 0.5];
        card.inputs.source = vec![0.01, -0.01];
        card.inputs.force[1] = 0.02;
    })?;
    let source_force_result = run_and_write(&output, "wp4-source-force-ledger", &source_force)?;
    require_accepted(&source_force_result, "source-force ledger")?;

    let strict = variant(&canonical, &source, |card| {
        card.identity.run_id = "wp4-strict-quadrature-cap-v1".to_owned();
        card.provenance.test_id = "wp4-test-10-strict-quadrature-negative-control".to_owned();
        card.state.q1_old = vec![0.3, 0.5];
        let moving = card.moving_gap.as_mut().expect("moving card");
        moving.maximum_panels = 2;
        moving.solution_change_tolerance = 0.0;
        moving.derivative_difference_tolerance = 0.0;
        moving.chain_defect_tolerance = 0.0;
        moving.chain_change_tolerance = 0.0;
    })?;
    let strict_result = run_and_write(&output, "wp4-strict-quadrature", &strict)?;
    if strict_result.disposition != MovingOracleDisposition::QuadratureExhausted {
        return Err("strict quadrature negative control did not exhaust".into());
    }

    write_fixed_reduction(&output, &canonical, &source)?;
    write_gl8_evidence(&output)?;
    write_hda003_evidence(&output)?;
    write_failure_evidence(&output, &canonical, &source)?;

    let reverse_checkpoint = reverse_result.checkpoint.as_ref().ok_or("missing return")?;
    let source_force_checkpoint = source_force_result
        .checkpoint
        .as_ref()
        .ok_or("missing source-force checkpoint")?;
    let summary = CanonicalSummary {
        contract_id: "h-wp4-canonical-summary-v1",
        evidence_source: source,
        canonical_run_id: canonical.card().identity.run_id.clone(),
        accepted_panels: canonical_checkpoint.quadrature_panels,
        quadrature_evaluations: canonical_checkpoint.accepted_quadrature.evaluations,
        chain_defect_signed: canonical_checkpoint.work_budget.chain_defect_signed,
        raw_budget_signed: canonical_checkpoint.work_budget.raw_budget_signed,
        corrected_budget_signed: canonical_checkpoint
            .work_budget
            .defect_corrected_budget_signed,
        gap_work_direct: canonical_checkpoint.work_budget.gap_work_direct,
        force_work: source_force_checkpoint.work_budget.force_work,
        source_work: source_force_checkpoint.work_budget.source_work,
        press_return_q1_error_inf: difference_inf(&reverse_checkpoint.accepted_q1, &[0.4, 0.4]),
        strict_quadrature_disposition: format!("{:?}", strict_result.disposition),
        strict_quadrature_reason: strict_result.failure_code.unwrap_or_default(),
        pigment_disposition: "not-evaluated-wp4-v1",
    };
    atomic_write(
        &output.join("canonical-summary.json"),
        to_evidence_json(&summary)?.as_bytes(),
    )?;
    Ok(())
}

fn variant(
    base: &ResolvedRunCard,
    source: &str,
    mutate: impl FnOnce(&mut RunCard),
) -> Result<ResolvedRunCard, Box<dyn std::error::Error>> {
    let mut card = base.card().clone();
    card.provenance.source_commit = source.to_owned();
    mutate(&mut card);
    let bytes = toml::to_string(&card)?;
    Ok(RunCard::parse_and_validate(bytes.as_bytes())?)
}

fn run_and_write(
    output: &Path,
    stem: &str,
    card: &ResolvedRunCard,
) -> Result<MovingGapOracleResult, Box<dyn std::error::Error>> {
    atomic_write(
        &output.join(format!("{stem}.resolved.toml")),
        card.canonical_bytes(),
    )?;
    let mut sink = FileEvidenceSink {
        path: output.join(format!("{stem}.candidate.json")),
    };
    let result = solve_moving_gap_card(card, &mut sink);
    atomic_write(
        &output.join(format!("{stem}.result.json")),
        to_evidence_json(&result)?.as_bytes(),
    )?;
    Ok(result)
}

fn require_accepted(
    result: &MovingGapOracleResult,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if result.disposition != MovingOracleDisposition::Accepted {
        return Err(format!("{label} rejected: {:?}", result.failure_code).into());
    }
    Ok(())
}

fn compare_potential_pair(
    base_card: &ResolvedRunCard,
    base: &MovingGapOracleResult,
    event_card: &ResolvedRunCard,
    event: &MovingGapOracleResult,
) -> Result<PotentialComparison, Box<dyn std::error::Error>> {
    let base_checkpoint = base.checkpoint.as_ref().ok_or("base checkpoint missing")?;
    let event_checkpoint = event
        .checkpoint
        .as_ref()
        .ok_or("event checkpoint missing")?;
    let base_residual = checkpoint_residual(base_card, base_checkpoint)?;
    let event_residual = checkpoint_residual(event_card, event_checkpoint)?;
    let potential = event
        .potential_event
        .as_ref()
        .ok_or("potential entry missing")?;
    let evidence = PotentialComparison {
        contract_id: "h-wp4-density-matched-potential-comparison-v1",
        base_run_id: base_card.card().identity.run_id.clone(),
        event_run_id: event_card.card().identity.run_id.clone(),
        q1_difference_inf: difference_inf(
            &base_checkpoint.accepted_q1,
            &event_checkpoint.accepted_q1,
        ),
        total_flux_difference_inf: difference_inf(
            &base_residual.total_flux,
            &event_residual.total_flux,
        ),
        phase_flux_difference_inf: difference_inf(
            &base_residual.phase_flux,
            &event_residual.phase_flux,
        ),
        pressure_difference_inf: difference_inf(
            &base_checkpoint.accepted_pressure,
            &event_checkpoint.accepted_pressure,
        ),
        potential_work: potential.density_integral_work,
        direct_energy_jump: potential.direct_energy_jump,
        event_identity_defect_signed: potential.identity_defect_signed,
        density_matched_relative_null_passed: false,
    };
    Ok(PotentialComparison {
        density_matched_relative_null_passed: evidence.q1_difference_inf == 0.0
            && evidence.total_flux_difference_inf == 0.0
            && evidence.phase_flux_difference_inf == 0.0
            && evidence.pressure_difference_inf == 0.0
            && evidence.event_identity_defect_signed.abs() < 1.0e-14,
        ..evidence
    })
}

fn checkpoint_residual(
    card: &ResolvedRunCard,
    checkpoint: &MovingGapCheckpoint,
) -> Result<
    liquid_light_h_research::moving_residual_cpu::MovingResidualEvaluation,
    Box<dyn std::error::Error>,
> {
    let step = prepare_moving_gap_step_from_card(card)?;
    let unknowns = Unknowns {
        q1_next: checkpoint.accepted_q1.clone(),
        mu_bar_q: checkpoint.accepted_mu_bar_q.clone(),
        pressure: checkpoint.accepted_pressure.clone(),
        lambda_p: checkpoint.accepted_lambda_p,
    };
    Ok(evaluate_schedule_r_moving(
        &step,
        &unknowns,
        checkpoint.quadrature_panels,
    )?)
}

fn write_fixed_reduction(
    output: &Path,
    canonical: &ResolvedRunCard,
    source: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let fixed = variant(canonical, source, |card| {
        card.identity.run_id = "wp4-fixed-gap-reduction-v1".to_owned();
        card.provenance.test_id = "wp4-fixed-gap-reduction".to_owned();
        card.step.b_next.clone_from(&card.step.b_old);
        card.step.delta_v = vec![0.0, 0.0];
        let moving = card.moving_gap.as_mut().expect("moving card");
        moving.raw_requested_delta_b = vec![0.0, 0.0];
        moving.paired_cells.clear();
        moving.endpoint_hash = endpoint_bits_identity(&card.step.b_next);
    })?;
    atomic_write(
        &output.join("wp4-fixed-gap-reduction.resolved.toml"),
        fixed.canonical_bytes(),
    )?;
    let unknowns = Unknowns {
        q1_next: vec![0.4, 0.4],
        mu_bar_q: vec![0.48, 0.48],
        pressure: vec![0.0, 0.0],
        lambda_p: 0.0,
    };
    let moving_step = prepare_moving_gap_step_from_card(&fixed)?;
    let fixed_step = prepare_fixed_gap_step_from_card(&fixed)?;
    let moving = evaluate_schedule_r_moving(&moving_step, &unknowns, 8)?;
    let analytic = evaluate_schedule_r(&fixed_step, &unknowns)?;
    let evidence = FixedReductionEvidence {
        contract_id: "h-wp4-fixed-gap-reduction-v1",
        residual_difference_inf: difference_inf(&moving.raw, &analytic.raw),
        moving_branch_used_quadrature: moving.quadrature.is_some(),
    };
    atomic_write(
        &output.join("fixed-gap-reduction.json"),
        to_evidence_json(&evidence)?.as_bytes(),
    )?;
    Ok(())
}

fn write_gl8_evidence(output: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let evidence = Gl8Evidence {
        contract_id: "h-gl8-constant-and-polynomial-evidence-v1",
        node_bits: GL8_NODES.iter().map(|value| value.to_bits()).collect(),
        weight_bits: GL8_WEIGHTS.iter().map(|value| value.to_bits()).collect(),
        symmetric: (0..4).all(|index| {
            GL8_NODES[index].to_bits() == (-GL8_NODES[7 - index]).to_bits()
                && GL8_WEIGHTS[index].to_bits() == GL8_WEIGHTS[7 - index].to_bits()
        }),
        positive: GL8_WEIGHTS.iter().all(|weight| *weight > 0.0),
        weight_sum: GL8_WEIGHTS.iter().sum(),
        monomial_errors_0_through_15: (0..=15)
            .map(|degree| Ok(integrate_monomial(1, degree)? - 1.0 / f64::from(degree + 1)))
            .collect::<Result<Vec<_>, liquid_light_h_research::ResearchError>>()?,
    };
    atomic_write(
        &output.join("gl8-constants-and-polynomials.json"),
        to_evidence_json(&evidence)?.as_bytes(),
    )?;
    Ok(())
}

fn write_hda003_evidence(output: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let grid = Grid::new_uniform_equal_area(3, 1, 1.0 / 3.0, 1.0)?;
    let volume_unit = 2_f64.powi(-20);
    let gap = CertifiedGapIncrement::dependent_last(
        3,
        2,
        &[(0, 0.1 * volume_unit), (1, 0.2 * volume_unit)],
    )?;
    let mut flux = vec![0.0; grid.face_count()];
    let interior = grid.interior_face_indices().collect::<Vec<_>>();
    flux[interior[0]] = -0.25 * volume_unit / grid.faces()[interior[0]].area();
    flux[interior[1]] = 0.375 * volume_unit / grid.faces()[interior[1]].area();
    let rows_tenth = assemble_integrated_continuity(&grid, &gap, 0.1, &flux, 0.0)?;
    let rows_sixtieth = assemble_integrated_continuity(&grid, &gap, 1.0 / 60.0, &flux, 0.0)?;
    let evidence = Hda003Evidence {
        contract_id: "h-wp4-hda003-evidence-v1",
        delta_v_bits: gap.delta_v().iter().map(|value| value.to_bits()).collect(),
        structural_sum_bits: (gap.nondependent_sum() + gap.delta_v()[2]).to_bits(),
        divided_rate_sum_dt_tenth: gap.delta_v().iter().map(|value| value / 0.1).sum(),
        divided_rate_sum_dt_sixtieth: gap.delta_v().iter().map(|value| value / (1.0 / 60.0)).sum(),
        integrated_rows_dt_tenth: rows_tenth,
        integrated_rows_dt_sixtieth: rows_sixtieth,
        exterior_positive_zero: grid
            .faces()
            .iter()
            .enumerate()
            .all(|(index, face)| face.is_interior() || flux[index].to_bits() == 0.0_f64.to_bits()),
    };
    atomic_write(
        &output.join("hda003-integrated-continuity.json"),
        to_evidence_json(&evidence)?.as_bytes(),
    )?;
    Ok(())
}

fn write_failure_evidence(
    output: &Path,
    canonical: &ResolvedRunCard,
    source: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        (
            "rapid",
            variant(canonical, source, |card| {
                card.moving_gap.as_mut().unwrap().maximum_rate = 0.05;
            })?,
        ),
        (
            "sharp",
            variant(canonical, source, |card| {
                card.moving_gap.as_mut().unwrap().maximum_face_slope = 0.01;
            })?,
        ),
        (
            "positive-floor",
            variant(canonical, source, |card| {
                card.moving_gap.as_mut().unwrap().minimum_gap = 0.995;
            })?,
        ),
        (
            "global-volume",
            variant(canonical, source, |card| {
                card.step.b_next = vec![0.999, 1.001];
                card.step.delta_v = vec![-0.0005, 0.0005];
                let moving = card.moving_gap.as_mut().unwrap();
                moving.raw_requested_delta_b = vec![-0.001, 0.003];
                moving.endpoint_hash = endpoint_bits_identity(&card.step.b_next);
            })?,
        ),
    ];
    let mut evidence = Vec::new();
    for (case_id, card) in cases {
        atomic_write(
            &output.join(format!("failure-{case_id}.resolved.toml")),
            card.canonical_bytes(),
        )?;
        let mut sink = FileEvidenceSink {
            path: output.join(format!("failure-{case_id}.candidate.json")),
        };
        let result = solve_moving_gap_card(&card, &mut sink);
        evidence.push(FailureEvidence {
            case_id: case_id.to_owned(),
            disposition: format!("{:?}", result.disposition),
            reason: result.failure_code.unwrap_or_default(),
            old_state_unchanged: result.old_state_unchanged,
            checkpoint_absent: result.checkpoint.is_none(),
        });
    }
    let raw = std::str::from_utf8(canonical.canonical_bytes())?
        .replace("maximum_rate = 0.11", "maximum_rate = nan");
    let error = RunCard::parse_and_validate(raw.as_bytes()).expect_err("nonfinite card");
    evidence.push(FailureEvidence {
        case_id: "nonfinite-control".to_owned(),
        disposition: "RunCardRejected".to_owned(),
        reason: error.reason.to_owned(),
        old_state_unchanged: true,
        checkpoint_absent: true,
    });
    atomic_write(
        &output.join("gap-and-failure-suite.json"),
        to_evidence_json(&evidence)?.as_bytes(),
    )?;
    Ok(())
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
