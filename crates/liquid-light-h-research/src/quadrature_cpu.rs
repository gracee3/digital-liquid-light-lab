use serde::Serialize;

use crate::ResearchError;

pub const GL8_ID: &str = "composite-gl8-panel-doubling-v1";
pub const GL8_NODES: [f64; 8] = [
    -0.960_289_856_497_536_3,
    -0.796_666_477_413_626_7,
    -0.525_532_409_916_329,
    -0.183_434_642_495_649_8,
    0.183_434_642_495_649_8,
    0.525_532_409_916_329,
    0.796_666_477_413_626_7,
    0.960_289_856_497_536_3,
];
pub const GL8_WEIGHTS: [f64; 8] = [
    0.101_228_536_290_376_26,
    0.222_381_034_453_374_48,
    0.313_706_645_877_887_27,
    0.362_683_783_378_362,
    0.362_683_783_378_362,
    0.313_706_645_877_887_27,
    0.222_381_034_453_374_48,
    0.101_228_536_290_376_26,
];

#[derive(Debug, Clone, Serialize)]
pub struct QuadratureNodeEvidence {
    pub panel: usize,
    pub node: usize,
    pub theta: f64,
    pub theta_bits: u64,
    pub mapped_weight: f64,
    pub mapped_weight_bits: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AvfQuadrature {
    pub contract_id: &'static str,
    pub panels: usize,
    pub mu: Vec<f64>,
    pub chi: Vec<f64>,
    pub nodes: Vec<QuadratureNodeEvidence>,
    pub evaluations: usize,
}

pub fn integrate_avf<F>(
    panels: usize,
    cell_count: usize,
    mut evaluate: F,
) -> Result<AvfQuadrature, ResearchError>
where
    F: FnMut(f64) -> Result<(Vec<f64>, Vec<f64>), ResearchError>,
{
    if panels == 0 || panels > 1024 || !panels.is_power_of_two() || cell_count == 0 {
        return Err(ResearchError::new(
            "invalid-quadrature-control-v1",
            "GL8 panels must be a power of two in 1..=1024",
        ));
    }
    let node_count = panels.checked_mul(8).ok_or_else(|| {
        ResearchError::new(
            "quadrature-dimension-overflow-v1",
            "quadrature node count overflow",
        )
    })?;
    let mut mu = vec![0.0; cell_count];
    let mut chi = vec![0.0; cell_count];
    let mut nodes = Vec::new();
    nodes.try_reserve_exact(node_count).map_err(|_| {
        ResearchError::new(
            "quadrature-allocation-failed-v1",
            "quadrature evidence reservation failed",
        )
    })?;
    let panel_scale = 1.0 / (2.0 * panels as f64);
    for panel in 0..panels {
        let center = (panel as f64 + 0.5) / panels as f64;
        for node in 0..8 {
            let theta = center + GL8_NODES[node] * panel_scale;
            let mapped_weight = GL8_WEIGHTS[node] * panel_scale;
            let (mu_sample, chi_sample) = evaluate(theta)?;
            if mu_sample.len() != cell_count
                || chi_sample.len() != cell_count
                || mu_sample
                    .iter()
                    .chain(&chi_sample)
                    .any(|value| !value.is_finite())
            {
                return Err(ResearchError::new(
                    "quadrature-integrand-invalid-v1",
                    "AVF integrand dimensions or finite domain changed",
                ));
            }
            for cell in 0..cell_count {
                mu[cell] += mapped_weight * mu_sample[cell];
                chi[cell] += mapped_weight * chi_sample[cell];
            }
            nodes.push(QuadratureNodeEvidence {
                panel,
                node,
                theta,
                theta_bits: theta.to_bits(),
                mapped_weight,
                mapped_weight_bits: mapped_weight.to_bits(),
            });
        }
    }
    if mu.iter().chain(&chi).any(|value| !value.is_finite()) {
        return Err(ResearchError::new(
            "quadrature-output-nonfinite-v1",
            "AVF quadrature output is nonfinite",
        ));
    }
    Ok(AvfQuadrature {
        contract_id: GL8_ID,
        panels,
        mu,
        chi,
        nodes,
        evaluations: node_count,
    })
}

pub fn integrate_monomial(panels: usize, degree: u32) -> Result<f64, ResearchError> {
    if degree > 64 {
        return Err(ResearchError::new(
            "invalid-quadrature-probe-v1",
            "monomial probe degree exceeds the bounded test envelope",
        ));
    }
    let exponent = i32::try_from(degree).map_err(|_| {
        ResearchError::new(
            "invalid-quadrature-probe-v1",
            "monomial exponent conversion failed",
        )
    })?;
    let quadrature = integrate_avf(panels, 1, |theta| {
        Ok((vec![theta.powi(exponent)], vec![0.0]))
    })?;
    Ok(quadrature.mu[0])
}
