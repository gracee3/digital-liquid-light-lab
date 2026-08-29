use serde::Serialize;

use crate::contract::{ResearchError, ResolvedRunCard};
use crate::moving_residual_cpu::{MovingGapStep, MovingResidualEvaluation};
use crate::operators_cpu::{cell_inner, face_inner, free_energy};
use crate::residual_cpu::Unknowns;

pub const POTENTIAL_EVENT_ID: &str = "h-between-state-potential-event-v1";
pub const MOVING_WORK_BUDGET_ID: &str = "h-moving-work-budget-v1";

#[derive(Debug, Clone, Serialize)]
pub struct PotentialWorkEvent {
    pub contract_id: &'static str,
    pub before: Vec<f64>,
    pub after: Vec<f64>,
    pub before_bits: Vec<u64>,
    pub after_bits: Vec<u64>,
    pub energy_before: f64,
    pub energy_after: f64,
    pub direct_energy_jump: f64,
    pub density_integral_work: f64,
    pub identity_defect_signed: f64,
    pub normalized_identity_defect: f64,
    pub normalization_contract: &'static str,
    pub ordering: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct MovingWorkBudget {
    pub contract_id: &'static str,
    pub old_energy_at_fixed_step_potential: f64,
    pub accepted_energy: f64,
    pub energy_delta: f64,
    pub chemical_increment: f64,
    pub gap_conjugate_increment: f64,
    pub chain_defect_signed: f64,
    pub chain_defect_normalized: f64,
    pub darcy_dissipation: f64,
    pub phase_dissipation: f64,
    pub force_work: f64,
    pub source_work: f64,
    pub gap_work_chi_component: f64,
    pub gap_work_pressure_component: f64,
    pub gap_work_direct: f64,
    pub gap_work_power: f64,
    pub raw_budget_signed: f64,
    pub defect_corrected_budget_signed: f64,
    pub raw_budget_normalized: f64,
    pub defect_corrected_budget_normalized: f64,
    pub energy_reference: f64,
    pub time_reference: f64,
    pub normalization_contract: &'static str,
}

pub fn evaluate_potential_event(
    card: &ResolvedRunCard,
) -> Result<PotentialWorkEvent, ResearchError> {
    let c = card.card();
    let moving = c.moving_gap.as_ref().ok_or_else(|| {
        ResearchError::new(
            "moving-gap-controls-missing-v1",
            "potential event requires moving-gap controls",
        )
    })?;
    let before = &moving.potential_event.before;
    let after = &moving.potential_event.after;
    let energy_before = free_energy(
        card.grid(),
        &c.step.b_old,
        &c.state.q1_old,
        before,
        c.inputs.c_gamma,
        c.inputs.ell,
        c.inputs.rho0,
        c.inputs.delta_rho,
    )?;
    let energy_after = free_energy(
        card.grid(),
        &c.step.b_old,
        &c.state.q1_old,
        after,
        c.inputs.c_gamma,
        c.inputs.ell,
        c.inputs.rho0,
        c.inputs.delta_rho,
    )?;
    let mut density_integral_work = 0.0;
    for cell in 0..card.grid().cell_count() {
        density_integral_work += card.grid().cell_area()
            * (c.inputs.rho0 * c.step.b_old[cell] + c.inputs.delta_rho * c.state.q1_old[cell])
            * (after[cell] - before[cell]);
    }
    let direct_energy_jump = energy_after - energy_before;
    let identity_defect_signed = direct_energy_jump - density_integral_work;
    let normalized_identity_defect = identity_defect_signed.abs()
        / (direct_energy_jump.abs() + density_integral_work.abs() + moving.energy_reference);
    if [
        energy_before,
        energy_after,
        direct_energy_jump,
        density_integral_work,
        identity_defect_signed,
        normalized_identity_defect,
    ]
    .iter()
    .any(|value| !value.is_finite())
    {
        return Err(ResearchError::new(
            "potential-event-nonfinite-v1",
            "potential event ledger is nonfinite",
        ));
    }
    Ok(PotentialWorkEvent {
        contract_id: POTENTIAL_EVENT_ID,
        before: before.clone(),
        after: after.clone(),
        before_bits: before.iter().map(|value| value.to_bits()).collect(),
        after_bits: after.iter().map(|value| value.to_bits()).collect(),
        energy_before,
        energy_after,
        direct_energy_jump,
        density_integral_work,
        identity_defect_signed,
        normalized_identity_defect,
        normalization_contract: "h-moving-work-normalization-v1",
        ordering: "fixed-state-potential-event-before-fixed-potential-schedule-r-v1",
    })
}

pub fn evaluate_moving_work_budget(
    card: &ResolvedRunCard,
    step: &MovingGapStep,
    unknowns: &Unknowns,
    residual: &MovingResidualEvaluation,
) -> Result<MovingWorkBudget, ResearchError> {
    let c = card.card();
    let old_energy = free_energy(
        card.grid(),
        &step.b_old,
        &step.q1_old,
        &step.potential,
        step.material.c_gamma,
        step.material.ell,
        step.material.rho0,
        step.material.delta_rho,
    )?;
    let accepted_energy = free_energy(
        card.grid(),
        &step.b_next,
        &unknowns.q1_next,
        &step.potential,
        step.material.c_gamma,
        step.material.ell,
        step.material.rho0,
        step.material.delta_rho,
    )?;
    let q_increment = unknowns
        .q1_next
        .iter()
        .zip(&step.q1_old)
        .map(|(next, old)| next - old)
        .collect::<Vec<_>>();
    let b_increment = step.history().delta_b();
    let chemical_increment = cell_inner(card.grid(), &residual.mu_average, &q_increment)?;
    let gap_conjugate_increment = cell_inner(card.grid(), &residual.chi_average, b_increment)?;
    let energy_delta = accepted_energy - old_energy;
    let chain_defect_signed = energy_delta - chemical_increment - gap_conjugate_increment;

    let mut darcy_dissipation = 0.0;
    let mut phase_dissipation = 0.0;
    for face in card.grid().interior_face_indices() {
        let descriptor = &card.grid().faces()[face];
        let measure = descriptor.area() * descriptor.distance();
        darcy_dissipation +=
            measure * residual.total_flux[face].powi(2) / residual.permeability_face[face];
        phase_dissipation +=
            measure * residual.diffusive_flux[face].powi(2) / residual.mobility_face[face];
    }
    let force_work = face_inner(card.grid(), &step.force, &residual.total_flux)?;
    let source_work = cell_inner(card.grid(), &residual.mu_average, &step.source)?;
    let mut gap_work_chi_component = 0.0;
    let mut gap_work_pressure_component = 0.0;
    for cell in 0..card.grid().cell_count() {
        let delta_v = step.history().gap().delta_v()[cell];
        gap_work_chi_component += residual.chi_average[cell] * delta_v;
        gap_work_pressure_component -= unknowns.pressure[cell] * delta_v;
    }
    let gap_work_direct = gap_work_chi_component + gap_work_pressure_component;
    let gap_work_power = gap_work_direct / step.dt;
    let raw_budget_signed = energy_delta / step.dt + darcy_dissipation + phase_dissipation
        - force_work
        - gap_work_power
        - source_work;
    let defect_corrected_budget_signed = raw_budget_signed - chain_defect_signed / step.dt;
    let moving = c.moving_gap.as_ref().expect("validated moving card");
    let chain_defect_normalized = normalized_chain_defect(
        energy_delta,
        chemical_increment,
        gap_conjugate_increment,
        chain_defect_signed,
        moving.energy_reference,
    )?;
    let raw_budget_normalized = normalized_energy_budget(
        raw_budget_signed,
        energy_delta / step.dt,
        darcy_dissipation,
        phase_dissipation,
        force_work,
        gap_work_power,
        source_work,
        0.0,
        moving.energy_reference / moving.time_reference,
    )?;
    let defect_corrected_budget_normalized = normalized_energy_budget(
        defect_corrected_budget_signed,
        energy_delta / step.dt,
        darcy_dissipation,
        phase_dissipation,
        force_work,
        gap_work_power,
        source_work,
        chain_defect_signed / step.dt,
        moving.energy_reference / moving.time_reference,
    )?;
    let values = [
        old_energy,
        accepted_energy,
        energy_delta,
        chemical_increment,
        gap_conjugate_increment,
        chain_defect_signed,
        darcy_dissipation,
        phase_dissipation,
        force_work,
        source_work,
        gap_work_chi_component,
        gap_work_pressure_component,
        gap_work_direct,
        gap_work_power,
        raw_budget_signed,
        defect_corrected_budget_signed,
        chain_defect_normalized,
        raw_budget_normalized,
        defect_corrected_budget_normalized,
    ];
    if values.iter().any(|value| !value.is_finite()) {
        return Err(ResearchError::new(
            "moving-work-budget-nonfinite-v1",
            "moving work budget is nonfinite",
        ));
    }
    if c.inputs.potential != step.potential {
        return Err(ResearchError::new(
            "potential-ordering-invalid-v1",
            "Schedule R potential changed after the control event",
        ));
    }
    Ok(MovingWorkBudget {
        contract_id: MOVING_WORK_BUDGET_ID,
        old_energy_at_fixed_step_potential: old_energy,
        accepted_energy,
        energy_delta,
        chemical_increment,
        gap_conjugate_increment,
        chain_defect_signed,
        chain_defect_normalized,
        darcy_dissipation,
        phase_dissipation,
        force_work,
        source_work,
        gap_work_chi_component,
        gap_work_pressure_component,
        gap_work_direct,
        gap_work_power,
        raw_budget_signed,
        defect_corrected_budget_signed,
        raw_budget_normalized,
        defect_corrected_budget_normalized,
        energy_reference: moving.energy_reference,
        time_reference: moving.time_reference,
        normalization_contract: "h-moving-work-normalization-v1",
    })
}

pub fn normalized_energy_budget(
    signed_residual: f64,
    energy_rate: f64,
    darcy_dissipation: f64,
    phase_dissipation: f64,
    force_work: f64,
    gap_work: f64,
    source_work: f64,
    chain_rate: f64,
    reference_power: f64,
) -> Result<f64, ResearchError> {
    let inputs = [
        signed_residual,
        energy_rate,
        darcy_dissipation,
        phase_dissipation,
        force_work,
        gap_work,
        source_work,
        chain_rate,
        reference_power,
    ];
    if inputs.iter().any(|value| !value.is_finite()) || reference_power <= 0.0 {
        return Err(ResearchError::new(
            "moving-work-normalization-invalid-v1",
            "budget normalization inputs must be finite with positive reference power",
        ));
    }
    let denominator = energy_rate.abs()
        + darcy_dissipation.abs()
        + phase_dissipation.abs()
        + force_work.abs()
        + gap_work.abs()
        + source_work.abs()
        + chain_rate.abs()
        + reference_power;
    let value = signed_residual.abs() / denominator;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(ResearchError::new(
            "moving-work-normalization-invalid-v1",
            "budget normalization produced a nonfinite value",
        ))
    }
}

pub fn normalized_chain_defect(
    energy_delta: f64,
    chemical_increment: f64,
    gap_conjugate_increment: f64,
    chain_defect_signed: f64,
    energy_reference: f64,
) -> Result<f64, ResearchError> {
    if [
        energy_delta,
        chemical_increment,
        gap_conjugate_increment,
        chain_defect_signed,
        energy_reference,
    ]
    .iter()
    .any(|value| !value.is_finite())
        || energy_reference <= 0.0
    {
        return Err(ResearchError::new(
            "moving-work-normalization-invalid-v1",
            "chain normalization inputs must be finite with positive reference energy",
        ));
    }
    let denominator = energy_delta.abs()
        + chemical_increment.abs()
        + gap_conjugate_increment.abs()
        + energy_reference;
    let value = chain_defect_signed.abs() / denominator;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(ResearchError::new(
            "moving-work-normalization-invalid-v1",
            "chain normalization produced a nonfinite value",
        ))
    }
}
