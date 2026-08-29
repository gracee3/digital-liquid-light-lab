use serde::Serialize;

use crate::contract::{
    CertifiedGapIncrement, ResearchError, ResolvedRunCard, endpoint_bits_identity,
};
use crate::operators_cpu::gradient;

pub const GAP_HISTORY_ID: &str = "h-certified-gap-history-v1";

#[derive(Debug, Clone, Serialize)]
pub struct GapTraceSample {
    pub theta: f64,
    pub gap: Vec<f64>,
    pub gap_bits: Vec<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GapAdmissionDiagnostics {
    pub raw_requested_volume_signed: f64,
    pub admitted_volume_sum_bits: u64,
    pub dependent_correction_signed: f64,
    pub dependent_correction_l1: f64,
    pub dependent_correction_inf: f64,
    pub endpoint_reconstruction_inf: f64,
    pub minimum_line_gap: f64,
    pub maximum_amplitude: f64,
    pub maximum_face_slope: f64,
    pub maximum_interval_rate: f64,
    pub declared_shallow_ratio: f64,
    pub declared_delta_gradient: f64,
    pub declared_inertial_convection: f64,
    pub declared_inertial_time: f64,
    pub pairing_complete: bool,
    pub positivity_passed: bool,
    pub amplitude_passed: bool,
    pub slope_passed: bool,
    pub rate_passed: bool,
    pub shallow_slow_passed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdmittedGapHistory {
    pub contract_id: &'static str,
    pub raw_trace_id: String,
    pub pairing_id: String,
    pub admitted_trace_id: String,
    pub raw_requested_delta_b: Vec<f64>,
    pub raw_requested_delta_v: Vec<f64>,
    pub dependent_cell: usize,
    pub nondependent_order: Vec<usize>,
    pub dependent_correction_signed: f64,
    pub endpoint_hash: String,
    pub endpoint_bits: Vec<u64>,
    pub trace_samples: Vec<GapTraceSample>,
    pub diagnostics: GapAdmissionDiagnostics,
    gap: CertifiedGapIncrement,
    endpoint: Vec<f64>,
}

impl AdmittedGapHistory {
    pub fn gap(&self) -> &CertifiedGapIncrement {
        &self.gap
    }

    pub fn endpoint(&self) -> &[f64] {
        &self.endpoint
    }

    pub fn is_fixed(&self) -> bool {
        self.gap.delta_v().iter().all(|value| *value == 0.0)
    }
}

pub fn compile_gap_history(card: &ResolvedRunCard) -> Result<AdmittedGapHistory, ResearchError> {
    let c = card.card();
    let moving = c.moving_gap.as_ref().ok_or_else(|| {
        ResearchError::new(
            "moving-gap-controls-missing-v1",
            "moving Schedule R requires resolved moving-gap controls",
        )
    })?;
    let grid = card.grid();
    let n = grid.cell_count();
    let area = grid.cell_area();

    let mut raw_requested_delta_v = Vec::new();
    raw_requested_delta_v.try_reserve_exact(n).map_err(|_| {
        ResearchError::new(
            "gap-history-allocation-failed-v1",
            "raw requested volume reservation failed",
        )
    })?;
    for value in &moving.raw_requested_delta_b {
        let volume = area * value;
        if !volume.is_finite() {
            return Err(ResearchError::new(
                "invalid-gap-history-nonfinite-v1",
                "requested volume is nonfinite",
            ));
        }
        raw_requested_delta_v.push(volume);
    }

    let any_motion = raw_requested_delta_v
        .iter()
        .any(|value| value.to_bits() != 0);
    let mut paired = vec![false; n];
    let mut pairing_signs_valid = true;
    for pair in &moving.paired_cells {
        paired[pair.command_cell] = true;
        paired[pair.compensation_cell] = true;
        let a = raw_requested_delta_v[pair.command_cell];
        let b = raw_requested_delta_v[pair.compensation_cell];
        pairing_signs_valid &=
            a.to_bits() != 0 && b.to_bits() != 0 && a.is_sign_positive() != b.is_sign_positive();
    }
    let pairing_complete = (!any_motion && moving.paired_cells.is_empty())
        || (pairing_signs_valid
            && !moving.paired_cells.is_empty()
            && raw_requested_delta_v
                .iter()
                .enumerate()
                .all(|(cell, value)| value.to_bits() == 0 || paired[cell]));
    if !pairing_complete {
        return Err(ResearchError::new(
            "invalid-gap-pairing-v1",
            "nonzero requested motion lacks its declared opposite-sign pair",
        ));
    }

    let values = c
        .step
        .nondependent_order
        .iter()
        .map(|&cell| (cell, raw_requested_delta_v[cell]))
        .collect::<Vec<_>>();
    let gap = CertifiedGapIncrement::dependent_last(n, c.step.dependent_cell, &values)?;
    if gap.delta_v() != c.step.delta_v.as_slice() {
        return Err(ResearchError::new(
            "invalid-gap-certificate-v1",
            "resolved increment differs from the raw dependent-last compilation",
        ));
    }
    let dependent = c.step.dependent_cell;
    let dependent_correction_signed = gap.delta_v()[dependent] - raw_requested_delta_v[dependent];
    let raw_requested_volume_signed = raw_requested_delta_v.iter().sum::<f64>();
    if !raw_requested_volume_signed.is_finite() || !dependent_correction_signed.is_finite() {
        return Err(ResearchError::new(
            "invalid-gap-history-nonfinite-v1",
            "gap reduction is nonfinite",
        ));
    }
    let correction_l1 = dependent_correction_signed.abs();
    let correction_inf = correction_l1;
    if correction_l1 > moving.maximum_dependent_correction_l1
        || correction_inf > moving.maximum_dependent_correction_inf
    {
        return Err(ResearchError::new(
            "gap-global-volume-rejected-v1",
            "dependent correction exceeds the declared paired-trace residue",
        ));
    }

    let mut endpoint = Vec::new();
    endpoint.try_reserve_exact(n).map_err(|_| {
        ResearchError::new(
            "gap-history-allocation-failed-v1",
            "endpoint reservation failed",
        )
    })?;
    let mut endpoint_reconstruction_inf = 0.0_f64;
    let mut minimum_line_gap = f64::INFINITY;
    let mut maximum_amplitude = 0.0_f64;
    let mut maximum_interval_rate = 0.0_f64;
    for cell in 0..n {
        let delta_b = gap.delta_v()[cell] / area;
        let next = c.step.b_old[cell] + delta_b;
        if !next.is_finite() {
            return Err(ResearchError::new(
                "invalid-gap-history-nonfinite-v1",
                format!("endpoint is nonfinite at cell {cell}"),
            ));
        }
        if next.to_bits() != card.endpoint_gap()[cell].to_bits() {
            return Err(ResearchError::new(
                "invalid-gap-endpoint-v1",
                "moving endpoint is not the once-formed resolved endpoint",
            ));
        }
        endpoint_reconstruction_inf =
            endpoint_reconstruction_inf.max(((next - c.step.b_old[cell]) - delta_b).abs());
        minimum_line_gap = minimum_line_gap.min(c.step.b_old[cell]).min(next);
        maximum_amplitude = maximum_amplitude.max(delta_b.abs());
        maximum_interval_rate = maximum_interval_rate.max((delta_b / c.step.dt).abs());
        endpoint.push(next);
    }
    let old_slope = gradient(grid, &c.step.b_old)?;
    let next_slope = gradient(grid, &endpoint)?;
    let maximum_face_slope = old_slope
        .iter()
        .chain(&next_slope)
        .fold(0.0_f64, |value, slope| value.max(slope.abs()));
    let positivity_passed = minimum_line_gap >= moving.minimum_gap;
    let amplitude_passed = maximum_amplitude <= moving.maximum_amplitude;
    let slope_passed = maximum_face_slope <= moving.maximum_face_slope;
    let rate_passed = maximum_interval_rate <= moving.maximum_rate;
    let shallow_slow_passed = moving.declared_shallow_ratio <= moving.maximum_shallow_ratio
        && moving.declared_delta_gradient <= moving.maximum_delta_gradient
        && moving.declared_inertial_convection <= moving.maximum_inertial_convection
        && moving.declared_inertial_time <= moving.maximum_inertial_time;
    if !positivity_passed {
        return Err(ResearchError::new(
            "gap-positivity-rejected-v1",
            "a line-state gap is below the declared positive minimum",
        ));
    }
    if !amplitude_passed {
        return Err(ResearchError::new(
            "gap-amplitude-rejected-v1",
            "gap amplitude exceeds the declared envelope",
        ));
    }
    if !slope_passed {
        return Err(ResearchError::new(
            "gap-slope-rejected-v1",
            "gap face slope exceeds the declared envelope",
        ));
    }
    if !rate_passed {
        return Err(ResearchError::new(
            "gap-rate-rejected-v1",
            "gap interval rate exceeds the declared envelope",
        ));
    }
    if !shallow_slow_passed {
        return Err(ResearchError::new(
            "gap-regime-rejected-v1",
            "declared shallow or low-inertia eligibility exceeds its envelope",
        ));
    }
    let endpoint_hash = endpoint_bits_identity(&endpoint);
    if endpoint_hash != moving.endpoint_hash {
        return Err(ResearchError::new(
            "invalid-gap-endpoint-hash-v1",
            "compiled endpoint identity differs from the run card",
        ));
    }

    let trace_samples = [0.0, 0.5, 1.0]
        .into_iter()
        .map(|theta| {
            let gap = c
                .step
                .b_old
                .iter()
                .zip(gap.delta_v())
                .map(|(old, delta_v)| old + theta * delta_v / area)
                .collect::<Vec<_>>();
            GapTraceSample {
                theta,
                gap_bits: gap.iter().map(|value| value.to_bits()).collect(),
                gap,
            }
        })
        .collect();
    let diagnostics = GapAdmissionDiagnostics {
        raw_requested_volume_signed,
        admitted_volume_sum_bits: (gap.nondependent_sum() + gap.delta_v()[dependent]).to_bits(),
        dependent_correction_signed,
        dependent_correction_l1: correction_l1,
        dependent_correction_inf: correction_inf,
        endpoint_reconstruction_inf,
        minimum_line_gap,
        maximum_amplitude,
        maximum_face_slope,
        maximum_interval_rate,
        declared_shallow_ratio: moving.declared_shallow_ratio,
        declared_delta_gradient: moving.declared_delta_gradient,
        declared_inertial_convection: moving.declared_inertial_convection,
        declared_inertial_time: moving.declared_inertial_time,
        pairing_complete,
        positivity_passed,
        amplitude_passed,
        slope_passed,
        rate_passed,
        shallow_slow_passed,
    };
    Ok(AdmittedGapHistory {
        contract_id: GAP_HISTORY_ID,
        raw_trace_id: moving.raw_trace_id.clone(),
        pairing_id: moving.pairing_id.clone(),
        admitted_trace_id: moving.admitted_trace_id.clone(),
        raw_requested_delta_b: moving.raw_requested_delta_b.clone(),
        raw_requested_delta_v,
        dependent_cell: dependent,
        nondependent_order: gap.nondependent_order().to_vec(),
        dependent_correction_signed,
        endpoint_hash,
        endpoint_bits: endpoint.iter().map(|value| value.to_bits()).collect(),
        trace_samples,
        diagnostics,
        gap,
        endpoint,
    })
}
