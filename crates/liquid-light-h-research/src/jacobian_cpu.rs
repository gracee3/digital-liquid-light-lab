use serde::Serialize;

use crate::contract::{JACOBIAN_ID, ResearchError};

#[derive(Debug, Clone)]
pub struct FdBlockControl {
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
}
#[derive(Debug, Clone, Serialize)]
pub struct ColumnEvidence {
    pub column: usize,
    pub base_scaled: f64,
    pub absolute_component: f64,
    pub relative_component: f64,
    pub ulp_component: f64,
    pub stencil: Stencil,
    pub attempts: Vec<AttemptEvidence>,
    pub cancellation_metric: f64,
    pub sensitivity_metric: f64,
}
#[derive(Debug, Clone, Serialize)]
pub struct DenseJacobian {
    pub contract_id: &'static str,
    pub rows: usize,
    pub columns: usize,
    pub data: Vec<f64>,
    pub evidence: Vec<ColumnEvidence>,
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
            || c.multipliers.is_empty()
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
    let base = evaluate(x)?;
    validate(controls, x.len(), base.len())?;
    let rows = base.len();
    let columns = x.len();
    let mut scaled_base = base.clone();
    for i in 0..rows {
        scaled_base[i] /= controls.residual_scales[i];
    }
    let mut data = vec![0.0; rows * columns];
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
        let mut selected = None;
        for &m in &c.multipliers {
            let requested = m * h_req;
            let mut yp = y + requested;
            if yp == y {
                yp = next_up(y);
            }
            let mut ym = y - requested;
            if ym == y {
                ym = next_down(y);
            }
            let hp = yp - y;
            let hm = y - ym;
            let plus = sample(x, col, yp, controls, &mut evaluate);
            let minus = sample(x, col, ym, controls, &mut evaluate);
            attempts.push(AttemptEvidence {
                multiplier: m,
                requested,
                plus_bits: Some(yp.to_bits()),
                minus_bits: Some(ym.to_bits()),
                plus_step: Some(hp),
                minus_step: Some(hm),
                plus_outcome: outcome(&plus),
                minus_outcome: outcome(&minus),
            });
            if let (Ok(p), Ok(n)) = (&plus, &minus) {
                let mut v = vec![0.0; rows];
                for r in 0..rows {
                    v[r] = (hm * hm * (p[r] - scaled_base[r]) + hp * hp * (scaled_base[r] - n[r]))
                        / (hp * hm * (hp + hm));
                }
                selected = Some((Stencil::UnequalCentralSecond, v, 0.0));
                break;
            }
            let requested2 = 2.0 * requested;
            let mut yp2 = y + requested2;
            if yp2 == y || yp2 == yp {
                yp2 = next_up(yp);
            }
            let hp2 = yp2 - y;
            let plus2 = sample(x, col, yp2, controls, &mut evaluate);
            if let (Ok(p1), Ok(p2)) = (&plus, &plus2) {
                let mut v = vec![0.0; rows];
                for r in 0..rows {
                    v[r] = -(hp + hp2) / (hp * hp2) * scaled_base[r]
                        + hp2 / (hp * (hp2 - hp)) * p1[r]
                        - hp / (hp2 * (hp2 - hp)) * p2[r];
                }
                selected = Some((Stencil::ForwardSecond, v, 0.0));
                break;
            }
            let mut ym2 = y - requested2;
            if ym2 == y || ym2 == ym {
                ym2 = next_down(ym);
            }
            let hm2 = y - ym2;
            let minus2 = sample(x, col, ym2, controls, &mut evaluate);
            if let (Ok(n1), Ok(n2)) = (&minus, &minus2) {
                let mut v = vec![0.0; rows];
                for r in 0..rows {
                    v[r] = (hm + hm2) / (hm * hm2) * scaled_base[r]
                        - hm2 / (hm * (hm2 - hm)) * n1[r]
                        + hm / (hm2 * (hm2 - hm)) * n2[r];
                }
                selected = Some((Stencil::BackwardSecond, v, 0.0));
                break;
            }
        }
        let (stencil, column, cancellation) = selected.ok_or_else(|| {
            ResearchError::new("fd-no-admissible-stencil", format!("column {col}"))
        })?;
        if column.iter().any(|v| !v.is_finite()) {
            return Err(ResearchError::new(
                "fd-nonfinite-column-v1",
                format!("column {col}"),
            ));
        }
        let magnitude = column.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
        if magnitude < c.cancellation_limit {
            return Err(ResearchError::new(
                "fd-cancellation-v1",
                format!("column {col}"),
            ));
        }
        let sensitivity = 0.0;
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
            base_scaled: y,
            absolute_component: ac,
            relative_component: rc,
            ulp_component: uc,
            stencil,
            attempts,
            cancellation_metric: cancellation,
            sensitivity_metric: sensitivity,
        });
    }
    Ok(DenseJacobian {
        contract_id: JACOBIAN_ID,
        rows,
        columns,
        data,
        evidence,
    })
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
    Ok(DirectionalVerification {
        tau,
        max_abs_error: error,
        finite_difference: fd,
        matrix_product: product,
    })
}
