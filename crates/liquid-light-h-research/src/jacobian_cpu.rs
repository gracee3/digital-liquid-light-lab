use serde::Serialize;

use crate::contract::{JACOBIAN_ID, ResearchError, ResolvedRunCard};
use crate::residual_cpu::{Unknowns, evaluate_schedule_r, prepare_fixed_gap_step_from_card};

#[derive(Debug, Clone)]
pub struct FdBlockControl {
    pub semantic_id: String,
    pub absolute: f64,
    pub relative: f64,
    pub ulps: u64,
    pub multipliers: Vec<f64>,
    pub cancellation_limit: f64,
    pub sensitivity_limit: f64,
}
#[derive(Debug, Clone)]
pub struct FdControls {
    pub unknown_scales: Vec<f64>,
    pub residual_scales: Vec<f64>,
    pub columns: Vec<FdBlockControl>,
}

pub fn controls_from_card(card: &ResolvedRunCard) -> FdControls {
    let c = card.card();
    FdControls {
        unknown_scales: c.scales.unknown.clone(),
        residual_scales: c.scales.residual.clone(),
        columns: c
            .finite_difference
            .columns
            .iter()
            .map(|x| FdBlockControl {
                semantic_id: x.semantic_id.clone(),
                absolute: x.absolute,
                relative: x.relative,
                ulps: x.ulps,
                multipliers: x.multipliers.clone(),
                cancellation_limit: x.cancellation_limit,
                sensitivity_limit: x.sensitivity_limit,
            })
            .collect(),
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Stencil {
    UnequalCentralSecond,
    ForwardSecond,
    BackwardSecond,
}
#[derive(Debug, Clone, Serialize)]
pub struct AttemptEvidence {
    pub multiplier: f64,
    pub requested: f64,
    pub plus_bits: Option<u64>,
    pub minus_bits: Option<u64>,
    pub plus_step: Option<f64>,
    pub minus_step: Option<f64>,
    pub plus_outcome: String,
    pub minus_outcome: String,
    pub plus2_bits: Option<u64>,
    pub minus2_bits: Option<u64>,
    pub plus2_step: Option<f64>,
    pub minus2_step: Option<f64>,
    pub plus2_outcome: String,
    pub minus2_outcome: String,
    pub plus_substituted: bool,
    pub minus_substituted: bool,
    pub plus2_substituted: bool,
    pub minus2_substituted: bool,
    pub evaluation_order: Vec<&'static str>,
    pub plus_scaled_residual: Option<Vec<f64>>,
    pub minus_scaled_residual: Option<Vec<f64>>,
    pub plus2_scaled_residual: Option<Vec<f64>>,
    pub minus2_scaled_residual: Option<Vec<f64>>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ColumnEvidence {
    pub column: usize,
    pub semantic_id: String,
    pub base_bits: u64,
    pub base_scaled: f64,
    pub absolute_component: f64,
    pub relative_component: f64,
    pub ulp_component: f64,
    pub stencil: Stencil,
    pub formal_order: u8,
    pub attempts: Vec<AttemptEvidence>,
    pub cancellation_metric: f64,
    pub sensitivity_metric: f64,
    pub column_values: Vec<f64>,
    pub evaluation_count: usize,
    pub cancellation_contract: &'static str,
    pub sensitivity_contract: &'static str,
    pub selected_attempt: usize,
    pub selected_multiplier: f64,
    pub sensitivity_attempt: usize,
    pub sensitivity_multiplier: f64,
}
#[derive(Debug, Clone, Serialize)]
pub struct DenseJacobian {
    pub contract_id: &'static str,
    pub rows: usize,
    pub columns: usize,
    pub data: Vec<f64>,
    pub evidence: Vec<ColumnEvidence>,
    pub evidence_authority: &'static str,
}
#[derive(Debug, Clone, Serialize)]
pub struct DirectionalVerification {
    pub tau: f64,
    pub max_abs_error: f64,
    pub finite_difference: Vec<f64>,
    pub matrix_product: Vec<f64>,
}

fn next_up(x: f64) -> f64 {
    if x.is_nan() || x == f64::INFINITY {
        x
    } else if x == 0.0 {
        f64::from_bits(1)
    } else {
        let b = x.to_bits();
        f64::from_bits(if x > 0.0 { b + 1 } else { b - 1 })
    }
}
fn next_down(x: f64) -> f64 {
    if x.is_nan() || x == f64::NEG_INFINITY {
        x
    } else if x == 0.0 {
        -f64::from_bits(1)
    } else {
        let b = x.to_bits();
        f64::from_bits(if x > 0.0 { b - 1 } else { b + 1 })
    }
}
fn validate(controls: &FdControls, n: usize, rows: usize) -> Result<(), ResearchError> {
    if controls.unknown_scales.len() != n
        || controls.residual_scales.len() != rows
        || controls.columns.len() != n
    {
        return Err(ResearchError::new(
            "invalid-fd-control-v1",
            "control dimensions differ from function dimensions",
        ));
    }
    if controls
        .unknown_scales
        .iter()
        .chain(controls.residual_scales.iter())
        .any(|v| !v.is_finite() || *v <= 0.0)
    {
        return Err(ResearchError::new(
            "invalid-fd-control-v1",
            "scales must be finite and positive",
        ));
    }
    for c in &controls.columns {
        if !c.absolute.is_finite()
            || c.absolute < 0.0
            || !c.relative.is_finite()
            || c.relative < 0.0
            || c.semantic_id.is_empty()
            || c.multipliers.len() < 2
            || c.multipliers.iter().any(|v| !v.is_finite() || *v <= 0.0)
            || !c.cancellation_limit.is_finite()
            || c.cancellation_limit < 0.0
            || !c.sensitivity_limit.is_finite()
            || c.sensitivity_limit < 0.0
        {
            return Err(ResearchError::new(
                "invalid-fd-control-v1",
                "invalid explicit column control",
            ));
        }
    }
    Ok(())
}

pub fn finite_difference_jacobian<F>(
    x: &[f64],
    controls: &FdControls,
    mut evaluate: F,
) -> Result<DenseJacobian, ResearchError>
where
    F: FnMut(&[f64]) -> Result<Vec<f64>, ResearchError>,
{
    if x.iter().any(|v| !v.is_finite()) {
        return Err(ResearchError::new(
            "invalid-state-nonfinite-v1",
            "finite-difference base point is nonfinite",
        ));
    }
    validate(controls, x.len(), controls.residual_scales.len())?;
    let base = evaluate(x)?;
    if base.len() != controls.residual_scales.len() {
        return Err(ResearchError::new(
            "invalid-residual-length-v1",
            "base residual length mismatch",
        ));
    }
    if base.iter().any(|v| !v.is_finite()) {
        return Err(ResearchError::new(
            "fd-nonfinite-base-v1",
            "base residual is nonfinite",
        ));
    }
    let rows = base.len();
    let columns = x.len();
    let mut scaled_base = base.clone();
    for i in 0..rows {
        scaled_base[i] /= controls.residual_scales[i];
    }
    let entries = rows.checked_mul(columns).ok_or_else(|| {
        ResearchError::new(
            "jacobian-dimension-overflow-v1",
            "matrix dimension arithmetic overflow",
        )
    })?;
    let mut data = Vec::new();
    data.try_reserve_exact(entries).map_err(|_| {
        ResearchError::new(
            "jacobian-allocation-failed-v1",
            "matrix storage reservation failed",
        )
    })?;
    data.resize(entries, 0.0);
    let mut evidence = Vec::with_capacity(columns);
    for col in 0..columns {
        let y = x[col] / controls.unknown_scales[col];
        let c = &controls.columns[col];
        let ulp = (next_up(y) - y).abs();
        let ac = c.absolute;
        let rc = c.relative * y.abs().max(1.0);
        let uc = (c.ulps as f64) * ulp;
        let h_req = ac.max(rc).max(uc);
        if !h_req.is_finite() || h_req <= 0.0 {
            return Err(ResearchError::new(
                "fd-ineffective-step-v1",
                format!("column {col}"),
            ));
        }
        let mut attempts = Vec::new();
        let mut candidates: Vec<(Stencil, Vec<f64>, f64, usize, f64)> = Vec::new();
        let mut evaluation_count = 0;
        for &m in &c.multipliers {
            let requested = m * h_req;
            let mut yp = y + requested;
            let plus_substituted = yp == y;
            if plus_substituted {
                yp = next_up(y);
            }
            let mut ym = y - requested;
            let minus_substituted = ym == y;
            if minus_substituted {
                ym = next_down(y);
            }
            let hp = yp - y;
            let hm = y - ym;
            let plus = sample(x, col, yp, controls, &mut evaluate);
            let minus = sample(x, col, ym, controls, &mut evaluate);
            evaluation_count += 2;
            let requested2 = 2.0 * requested;
            let mut yp2 = y + requested2;
            let plus2_substituted = yp2 == y || yp2 == yp;
            if plus2_substituted {
                yp2 = next_up(yp);
            }
            let hp2 = yp2 - y;
            let plus2 = sample(x, col, yp2, controls, &mut evaluate);
            let mut ym2 = y - requested2;
            let minus2_substituted = ym2 == y || ym2 == ym;
            if minus2_substituted {
                ym2 = next_down(ym);
            }
            let hm2 = y - ym2;
            let minus2 = sample(x, col, ym2, controls, &mut evaluate);
            evaluation_count += 2;
            if let (Ok(p), Ok(n)) = (&plus, &minus) {
                let mut v = vec![0.0; rows];
                let mut numerator_norm = 0.0_f64;
                let mut participant_norm = 0.0_f64;
                for r in 0..rows {
                    let terms = [
                        hm * hm * p[r],
                        (hp * hp - hm * hm) * scaled_base[r],
                        -hp * hp * n[r],
                    ];
                    let numerator = terms.iter().sum::<f64>();
                    numerator_norm = numerator_norm.max(numerator.abs());
                    participant_norm = participant_norm.max(terms.iter().map(|v| v.abs()).sum());
                    v[r] = numerator / (hp * hm * (hp + hm));
                }
                let ratio = if participant_norm == 0.0 {
                    if numerator_norm == 0.0 { 1.0 } else { 0.0 }
                } else {
                    numerator_norm / participant_norm
                };
                candidates.push((Stencil::UnequalCentralSecond, v, ratio, attempts.len(), m));
            } else if let (Ok(p1), Ok(p2)) = (&plus, &plus2) {
                let mut v = vec![0.0; rows];
                let mut numerator_norm = 0.0_f64;
                let mut participant_norm = 0.0_f64;
                for r in 0..rows {
                    let terms = [
                        -(hp + hp2) * (hp2 - hp) * scaled_base[r],
                        hp2 * hp2 * p1[r],
                        -hp * hp * p2[r],
                    ];
                    let denominator = hp * hp2 * (hp2 - hp);
                    let numerator = terms.iter().sum::<f64>();
                    numerator_norm = numerator_norm.max(numerator.abs());
                    participant_norm = participant_norm.max(terms.iter().map(|v| v.abs()).sum());
                    v[r] = numerator / denominator;
                }
                let ratio = if participant_norm == 0.0 {
                    if numerator_norm == 0.0 { 1.0 } else { 0.0 }
                } else {
                    numerator_norm / participant_norm
                };
                candidates.push((Stencil::ForwardSecond, v, ratio, attempts.len(), m));
            } else if let (Ok(n1), Ok(n2)) = (&minus, &minus2) {
                let mut v = vec![0.0; rows];
                let mut numerator_norm = 0.0_f64;
                let mut participant_norm = 0.0_f64;
                for r in 0..rows {
                    let terms = [
                        (hm + hm2) * (hm2 - hm) * scaled_base[r],
                        -hm2 * hm2 * n1[r],
                        hm * hm * n2[r],
                    ];
                    let denominator = hm * hm2 * (hm2 - hm);
                    let numerator = terms.iter().sum::<f64>();
                    numerator_norm = numerator_norm.max(numerator.abs());
                    participant_norm = participant_norm.max(terms.iter().map(|v| v.abs()).sum());
                    v[r] = numerator / denominator;
                }
                let ratio = if participant_norm == 0.0 {
                    if numerator_norm == 0.0 { 1.0 } else { 0.0 }
                } else {
                    numerator_norm / participant_norm
                };
                candidates.push((Stencil::BackwardSecond, v, ratio, attempts.len(), m));
            }
            attempts.push(AttemptEvidence {
                multiplier: m,
                requested,
                plus_bits: Some(yp.to_bits()),
                minus_bits: Some(ym.to_bits()),
                plus_step: Some(hp),
                minus_step: Some(hm),
                plus_outcome: outcome(&plus),
                minus_outcome: outcome(&minus),
                plus2_bits: Some(yp2.to_bits()),
                minus2_bits: Some(ym2.to_bits()),
                plus2_step: Some(hp2),
                minus2_step: Some(hm2),
                plus2_outcome: outcome(&plus2),
                minus2_outcome: outcome(&minus2),
                plus_substituted,
                minus_substituted,
                plus2_substituted,
                minus2_substituted,
                evaluation_order: vec!["plus", "minus", "plus-doubled", "minus-doubled"],
                plus_scaled_residual: plus.as_ref().ok().cloned(),
                minus_scaled_residual: minus.as_ref().ok().cloned(),
                plus2_scaled_residual: plus2.as_ref().ok().cloned(),
                minus2_scaled_residual: minus2.as_ref().ok().cloned(),
            });
        }
        let (stencil, column, cancellation, selected_attempt, selected_multiplier) =
            candidates.first().cloned().ok_or_else(|| {
                ResearchError::new("fd-no-admissible-stencil", format!("column {col}"))
            })?;
        if column.iter().any(|v| !v.is_finite()) {
            return Err(ResearchError::new(
                "fd-nonfinite-column-v1",
                format!("column {col}"),
            ));
        }
        if cancellation < c.cancellation_limit {
            return Err(ResearchError::new(
                "fd-cancellation-v1",
                format!("column {col}"),
            ));
        }
        let alternate = candidates.get(1).ok_or_else(|| {
            ResearchError::new("fd-step-sensitivity-missing-v1", format!("column {col}"))
        })?;
        let difference = column
            .iter()
            .zip(&alternate.1)
            .fold(0.0_f64, |a, (x, y)| a.max((x - y).abs()));
        let scale = column
            .iter()
            .chain(alternate.1.iter())
            .fold(0.0_f64, |a, v| a.max(v.abs()));
        let sensitivity = if scale == 0.0 {
            0.0
        } else {
            difference / scale
        };
        if sensitivity > c.sensitivity_limit {
            return Err(ResearchError::new(
                "fd-step-sensitivity-v1",
                format!("column {col}"),
            ));
        }
        for r in 0..rows {
            data[r * columns + col] = column[r];
        }
        evidence.push(ColumnEvidence {
            column: col,
            semantic_id: c.semantic_id.clone(),
            base_bits: x[col].to_bits(),
            base_scaled: y,
            absolute_component: ac,
            relative_component: rc,
            ulp_component: uc,
            stencil,
            formal_order: 2,
            attempts,
            cancellation_metric: cancellation,
            sensitivity_metric: sensitivity,
            column_values: column,
            evaluation_count,
            cancellation_contract: "fd-cancellation-weighted-ratio-v1",
            sensitivity_contract: "fd-step-sensitivity-relative-inf-v1",
            selected_attempt,
            selected_multiplier,
            sensitivity_attempt: alternate.3,
            sensitivity_multiplier: alternate.4,
        });
    }
    Ok(DenseJacobian {
        contract_id: JACOBIAN_ID,
        rows,
        columns,
        data,
        evidence,
        evidence_authority: "diagnostic-non-authoritative",
    })
}

pub fn finite_difference_schedule_r_from_card(
    card: &ResolvedRunCard,
    x: &[f64],
) -> Result<DenseJacobian, ResearchError> {
    let step = prepare_fixed_gap_step_from_card(card)?;
    let n = card.grid().cell_count();
    let controls = controls_from_card(card);
    let mut result = finite_difference_jacobian(x, &controls, |values| {
        let unknowns = Unknowns::unpack(values, n)?;
        Ok(evaluate_schedule_r(&step, &unknowns)?.raw)
    })?;
    result.evidence_authority = "resolved-run-card-authoritative";
    Ok(result)
}

fn sample<F>(
    x: &[f64],
    column: usize,
    y: f64,
    controls: &FdControls,
    evaluate: &mut F,
) -> Result<Vec<f64>, ResearchError>
where
    F: FnMut(&[f64]) -> Result<Vec<f64>, ResearchError>,
{
    let mut point = x.to_vec();
    point[column] = y * controls.unknown_scales[column];
    let mut value = evaluate(&point)?;
    if value.len() != controls.residual_scales.len() {
        return Err(ResearchError::new(
            "invalid-residual-length-v1",
            "sample residual length changed",
        ));
    }
    for (i, v) in value.iter_mut().enumerate() {
        *v /= controls.residual_scales[i];
    }
    if value.iter().any(|v| !v.is_finite()) {
        return Err(ResearchError::new(
            "fd-nonfinite-sample-v1",
            "sample is nonfinite",
        ));
    }
    Ok(value)
}
fn outcome<T>(result: &Result<T, ResearchError>) -> String {
    match result {
        Ok(_) => "admissible".into(),
        Err(e) => e.reason.into(),
    }
}

pub fn verify_directional_derivative<F>(
    jac: &DenseJacobian,
    x: &[f64],
    unknown_scales: &[f64],
    residual_scales: &[f64],
    direction: &[f64],
    tau: f64,
    mut evaluate: F,
) -> Result<DirectionalVerification, ResearchError>
where
    F: FnMut(&[f64]) -> Result<Vec<f64>, ResearchError>,
{
    if x.len() != jac.columns
        || direction.len() != jac.columns
        || unknown_scales.len() != jac.columns
        || residual_scales.len() != jac.rows
        || !tau.is_finite()
        || tau <= 0.0
        || x.iter()
            .chain(direction)
            .chain(unknown_scales)
            .chain(residual_scales)
            .any(|v| !v.is_finite())
        || unknown_scales
            .iter()
            .chain(residual_scales)
            .any(|v| *v <= 0.0)
        || jac.data.iter().any(|v| !v.is_finite())
    {
        return Err(ResearchError::new(
            "invalid-fd-control-v1",
            "directional dimensions or tau invalid",
        ));
    }
    let mut plus = x.to_vec();
    let mut minus = x.to_vec();
    for i in 0..x.len() {
        plus[i] += tau * unknown_scales[i] * direction[i];
        minus[i] -= tau * unknown_scales[i] * direction[i];
    }
    let rp = evaluate(&plus)?;
    let rm = evaluate(&minus)?;
    if rp.len() != jac.rows || rm.len() != jac.rows {
        return Err(ResearchError::new(
            "invalid-residual-length-v1",
            "directional residual length mismatch",
        ));
    }
    if rp.iter().chain(&rm).any(|v| !v.is_finite()) {
        return Err(ResearchError::new(
            "fd-nonfinite-directional-sample-v1",
            "directional residual is nonfinite",
        ));
    }
    let mut fd = vec![0.0; jac.rows];
    let mut product = vec![0.0; jac.rows];
    let mut error = 0.0_f64;
    for r in 0..jac.rows {
        fd[r] = (rp[r] - rm[r]) / (2.0 * tau * residual_scales[r]);
        for c in 0..jac.columns {
            product[r] += jac.data[r * jac.columns + c] * direction[c];
        }
        error = error.max((fd[r] - product[r]).abs());
    }
    if fd.iter().chain(&product).any(|v| !v.is_finite()) || !error.is_finite() {
        return Err(ResearchError::new(
            "fd-nonfinite-directional-column-v1",
            "directional result is nonfinite",
        ));
    }
    Ok(DirectionalVerification {
        tau,
        max_abs_error: error,
        finite_difference: fd,
        matrix_product: product,
    })
}
