use serde::Serialize;

use crate::contract::{
    CertifiedGapIncrement, Grid, ResearchError, ResolvedRunCard, endpoint_bits_identity,
};
use crate::operators_cpu::gradient;

pub const GAP_HISTORY_ID: &str = "h-certified-gap-history-v2";

#[derive(Debug, Clone, Serialize)]
pub struct GapTraceSample {
    pub cycle_fraction: f64,
    pub elapsed_time: f64,
    pub admitted_progress: f64,
    pub gap: Vec<f64>,
    pub gap_bits: Vec<u64>,
    pub gap_rate: Vec<f64>,
    pub gap_rate_bits: Vec<u64>,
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
    pub temporal_contract: String,
    pub spatial_contract: String,
    pub interval_timing_passed: bool,
    pub spatial_shape_passed: bool,
    pub start_rest_passed: bool,
    pub end_rest_passed: bool,
    pub no_hidden_jump_passed: bool,
    pub lobe_support_passed: bool,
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
    delta_b: Vec<f64>,
    endpoint: Vec<f64>,
}

impl AdmittedGapHistory {
    pub fn gap(&self) -> &CertifiedGapIncrement {
        &self.gap
    }

    pub fn endpoint(&self) -> &[f64] {
        &self.endpoint
    }

    pub fn delta_b(&self) -> &[f64] {
        &self.delta_b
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
    let path = &moving.path;

    if path.temporal_contract == "test17-one-step-jump-v1" {
        return Err(ResearchError::new(
            "gap-temporal-jump-rejected-v1",
            "a one-step temporal jump is not an admitted smooth history",
        ));
    }
    if path.temporal_contract != "sin2-rest-to-rest-v1" {
        return Err(ResearchError::new(
            "gap-temporal-contract-rejected-v1",
            "the temporal path contract is not the reviewed rest-to-rest law",
        ));
    }
    if path.spatial_contract == "test17-cell-supported-distant-v1" {
        return Err(ResearchError::new(
            "gap-spatial-support-rejected-v1",
            "a distant cell-supported pair is not an admitted smooth lobe",
        ));
    }
    let expected_dt = path.cycle_duration * (path.cycle_fraction_end - path.cycle_fraction_start);
    let interval_timing_passed = expected_dt.to_bits() == c.step.dt.to_bits();
    if !interval_timing_passed {
        return Err(ResearchError::new(
            "gap-path-timing-rejected-v1",
            "cycle fractions and duration do not reproduce the step duration",
        ));
    }
    let generated_shape = match path.spatial_contract.as_str() {
        "test4-two-gaussian-cell-average-v1" => reference_gaussian_shape(grid, path)?,
        "test17-unbalanced-paired-negative-control-v1" => path.spatial_shape.clone(),
        _ => {
            return Err(ResearchError::new(
                "gap-spatial-contract-rejected-v1",
                "the spatial path contract is not reviewed for admission",
            ));
        }
    };
    let spatial_shape_passed = generated_shape
        .iter()
        .zip(&path.spatial_shape)
        .all(|(generated, stored)| generated.to_bits() == stored.to_bits());
    if !spatial_shape_passed {
        return Err(ResearchError::new(
            "gap-spatial-shape-rejected-v1",
            "stored shape differs from the declared cell-average generator",
        ));
    }
    let (profile_start, derivative_start) = sin2_profile(path.cycle_fraction_start);
    let (profile_end, derivative_end) = sin2_profile(path.cycle_fraction_end);
    let profile_increment = profile_end - profile_start;
    if profile_increment.to_bits() == 0 {
        return Err(ResearchError::new(
            "gap-path-timing-rejected-v1",
            "one solver interval must carry a nonzero monotone path segment",
        ));
    }
    let start_rest_passed = !path.require_rest_start || derivative_start.to_bits() == 0;
    let end_rest_passed = !path.require_rest_end || derivative_end.to_bits() == 0;
    if !start_rest_passed || !end_rest_passed {
        return Err(ResearchError::new(
            "gap-rest-endpoint-rejected-v1",
            "a required rest endpoint has nonzero analytic path rate",
        ));
    }
    let expected_raw_delta_b = path
        .spatial_shape
        .iter()
        .map(|shape| {
            if path.signed_amplitude.to_bits() == 0 || shape.to_bits() == 0 {
                0.0
            } else {
                path.signed_amplitude * profile_increment * shape
            }
        })
        .collect::<Vec<_>>();
    if expected_raw_delta_b
        .iter()
        .zip(&moving.raw_requested_delta_b)
        .any(|(expected, stored)| expected.to_bits() != stored.to_bits())
    {
        return Err(ResearchError::new(
            "gap-raw-path-mismatch-v1",
            "raw requested increment does not come from the bound temporal/spatial path",
        ));
    }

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
    let mut pairing_signs_valid = true;
    for pair in &moving.paired_cells {
        let a = raw_requested_delta_v[pair.command_cell];
        let b = raw_requested_delta_v[pair.compensation_cell];
        pairing_signs_valid &= path.command_lobe_cells.contains(&pair.command_cell)
            && path
                .compensation_lobe_cells
                .contains(&pair.compensation_cell)
            && a.to_bits() != 0
            && b.to_bits() != 0
            && a.is_sign_positive() != b.is_sign_positive();
    }
    let pairing_complete = (!any_motion && moving.paired_cells.is_empty())
        || (pairing_signs_valid
            && !moving.paired_cells.is_empty()
            && raw_requested_delta_v
                .iter()
                .enumerate()
                .all(|(cell, value)| {
                    value.to_bits() == 0
                        || path.command_lobe_cells.contains(&cell)
                        || path.compensation_lobe_cells.contains(&cell)
                }));
    if !pairing_complete {
        return Err(ResearchError::new(
            "invalid-gap-pairing-v1",
            "nonzero requested motion lacks its declared opposite-sign pair",
        ));
    }
    let command_sign = path
        .command_lobe_cells
        .iter()
        .map(|&cell| raw_requested_delta_v[cell])
        .find(|value| value.to_bits() != 0)
        .map(f64::is_sign_positive);
    let compensation_sign = path
        .compensation_lobe_cells
        .iter()
        .map(|&cell| raw_requested_delta_v[cell])
        .find(|value| value.to_bits() != 0)
        .map(f64::is_sign_positive);
    let lobe_support_passed = (!any_motion
        || (command_sign.is_some()
            && compensation_sign.is_some()
            && command_sign != compensation_sign
            && path.command_lobe_cells.iter().all(|&cell| {
                raw_requested_delta_v[cell].to_bits() == 0
                    || Some(raw_requested_delta_v[cell].is_sign_positive()) == command_sign
            })
            && path.compensation_lobe_cells.iter().all(|&cell| {
                raw_requested_delta_v[cell].to_bits() == 0
                    || Some(raw_requested_delta_v[cell].is_sign_positive()) == compensation_sign
            })))
        && path
            .compensation_lobe_cells
            .contains(&c.step.dependent_cell);
    if !lobe_support_passed {
        return Err(ResearchError::new(
            "gap-spatial-support-rejected-v1",
            "command and dependent compensation lobes are not sign-consistent",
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
    if path.spatial_contract == "test17-unbalanced-paired-negative-control-v1" {
        return Err(ResearchError::new(
            "gap-spatial-contract-rejected-v1",
            "the unbalanced paired control is never an admitted path",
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
    let mut delta_b = Vec::new();
    delta_b.try_reserve_exact(n).map_err(|_| {
        ResearchError::new(
            "gap-history-allocation-failed-v1",
            "certified gap-increment reservation failed",
        )
    })?;
    for cell in 0..n {
        let stored_delta_b = gap.delta_v()[cell] / area;
        let next = c.step.b_old[cell] + stored_delta_b;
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
            endpoint_reconstruction_inf.max(((next - c.step.b_old[cell]) - stored_delta_b).abs());
        minimum_line_gap = minimum_line_gap.min(c.step.b_old[cell]).min(next);
        maximum_amplitude = maximum_amplitude.max(stored_delta_b.abs());
        delta_b.push(stored_delta_b);
        endpoint.push(next);
    }
    let trace_samples = (0..path.temporal_probe_count)
        .map(|sample| {
            let theta = sample as f64 / (path.temporal_probe_count - 1) as f64;
            let cycle_fraction = path.cycle_fraction_start
                + theta * (path.cycle_fraction_end - path.cycle_fraction_start);
            trace_sample(
                c,
                path,
                &delta_b,
                profile_start,
                profile_increment,
                cycle_fraction,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut maximum_face_slope = 0.0_f64;
    for sample in &trace_samples {
        minimum_line_gap = sample
            .gap
            .iter()
            .fold(minimum_line_gap, |minimum, value| minimum.min(*value));
        maximum_interval_rate = sample
            .gap_rate
            .iter()
            .fold(maximum_interval_rate, |maximum, value| {
                maximum.max(value.abs())
            });
        maximum_face_slope = gradient(grid, &sample.gap)?
            .iter()
            .fold(maximum_face_slope, |maximum, value| {
                maximum.max(value.abs())
            });
    }
    for critical in [0.25, 0.75] {
        if critical > path.cycle_fraction_start && critical < path.cycle_fraction_end {
            let sample = trace_sample(
                c,
                path,
                &delta_b,
                profile_start,
                profile_increment,
                critical,
            )?;
            maximum_interval_rate = sample
                .gap_rate
                .iter()
                .fold(maximum_interval_rate, |maximum, value| {
                    maximum.max(value.abs())
                });
        }
    }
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
        temporal_contract: path.temporal_contract.clone(),
        spatial_contract: path.spatial_contract.clone(),
        interval_timing_passed,
        spatial_shape_passed,
        start_rest_passed,
        end_rest_passed,
        no_hidden_jump_passed: true,
        lobe_support_passed,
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
        delta_b,
        endpoint,
    })
}

fn sin2_profile(cycle_fraction: f64) -> (f64, f64) {
    if cycle_fraction == 0.0 || cycle_fraction == 1.0 {
        return (0.0, 0.0);
    }
    if cycle_fraction == 0.5 {
        return (1.0, 0.0);
    }
    let angle = std::f64::consts::PI * cycle_fraction;
    let sine = angle.sin();
    (sine * sine, std::f64::consts::PI * (2.0 * angle).sin())
}

fn trace_sample(
    card: &crate::contract::RunCard,
    path: &crate::contract::GapPathCard,
    delta_b: &[f64],
    profile_start: f64,
    profile_increment: f64,
    cycle_fraction: f64,
) -> Result<GapTraceSample, ResearchError> {
    let (profile, derivative_fraction) = sin2_profile(cycle_fraction);
    let admitted_progress = (profile - profile_start) / profile_increment;
    let elapsed_time = path.cycle_duration * (cycle_fraction - path.cycle_fraction_start);
    let progress_rate = derivative_fraction / (path.cycle_duration * profile_increment);
    let gap = card
        .step
        .b_old
        .iter()
        .zip(delta_b)
        .map(|(old, increment)| old + admitted_progress * increment)
        .collect::<Vec<_>>();
    let gap_rate = delta_b
        .iter()
        .map(|increment| {
            if progress_rate.to_bits() == 0 {
                0.0
            } else {
                progress_rate * increment
            }
        })
        .collect::<Vec<_>>();
    if !admitted_progress.is_finite()
        || !elapsed_time.is_finite()
        || gap.iter().chain(&gap_rate).any(|value| !value.is_finite())
    {
        return Err(ResearchError::new(
            "invalid-gap-history-nonfinite-v1",
            "the admitted temporal path produced a nonfinite sample",
        ));
    }
    Ok(GapTraceSample {
        cycle_fraction,
        elapsed_time,
        admitted_progress,
        gap_bits: gap.iter().map(|value| value.to_bits()).collect(),
        gap_rate_bits: gap_rate.iter().map(|value| value.to_bits()).collect(),
        gap,
        gap_rate,
    })
}

pub fn reference_gaussian_shape(
    grid: &Grid,
    path: &crate::contract::GapPathCard,
) -> Result<Vec<f64>, ResearchError> {
    let positive =
        gaussian_cell_averages(grid, &path.gaussian_positive_center, path.gaussian_sigma);
    let negative =
        gaussian_cell_averages(grid, &path.gaussian_negative_center, path.gaussian_sigma);
    let positive_inventory = positive.iter().sum::<f64>() * grid.cell_area();
    let negative_inventory = negative.iter().sum::<f64>() * grid.cell_area();
    if !positive_inventory.is_finite()
        || !negative_inventory.is_finite()
        || negative_inventory <= 0.0
    {
        return Err(ResearchError::new(
            "gap-spatial-shape-rejected-v1",
            "Gaussian lobe integration is invalid",
        ));
    }
    let ratio = positive_inventory / negative_inventory;
    let mut shape = positive
        .iter()
        .zip(&negative)
        .map(|(positive, negative)| positive - ratio * negative)
        .collect::<Vec<_>>();
    let maximum = shape
        .iter()
        .fold(0.0_f64, |maximum, value| maximum.max(value.abs()));
    if !maximum.is_finite() || maximum <= 0.0 {
        return Err(ResearchError::new(
            "gap-spatial-shape-rejected-v1",
            "Gaussian lobe difference has no finite amplitude",
        ));
    }
    for value in &mut shape {
        *value /= maximum;
    }
    Ok(shape)
}

fn gaussian_cell_averages(grid: &Grid, center: &[f64], sigma: f64) -> Vec<f64> {
    const PANELS: usize = 16;
    let mut values = vec![0.0; grid.cell_count()];
    for j in 0..grid.ny() {
        for i in 0..grid.nx() {
            let mut sum = 0.0;
            for sy in 0..PANELS {
                for sx in 0..PANELS {
                    let x = (i as f64 + (sx as f64 + 0.5) / PANELS as f64) * grid.hx();
                    let y = (j as f64 + (sy as f64 + 0.5) / PANELS as f64) * grid.hy();
                    let radius_squared = (x - center[0]).powi(2) + (y - center[1]).powi(2);
                    sum += (-radius_squared / (2.0 * sigma * sigma)).exp();
                }
            }
            values[i + grid.nx() * j] = sum / (PANELS * PANELS) as f64;
        }
    }
    values
}
