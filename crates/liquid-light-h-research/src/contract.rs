use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const RUN_CARD_SCHEMA: &str = "dlll.h-run-card.v1";
pub const JACOBIAN_ID: &str = "h-fd-jacobian-v1";
pub const DEFAULT_EVIDENCE_ROOT: &str = "target/h-research/evidence";

#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize)]
#[error("{reason}: {detail}")]
pub struct ResearchError {
    pub reason: &'static str,
    pub detail: String,
}

impl ResearchError {
    pub fn new(reason: &'static str, detail: impl Into<String>) -> Self {
        Self {
            reason,
            detail: detail.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum FaceAxis {
    X,
    Y,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Face {
    axis: FaceAxis,
    lower: Option<usize>,
    higher: Option<usize>,
    area: f64,
    distance: f64,
    exterior_flux: f64,
}

impl Face {
    pub const fn axis(&self) -> FaceAxis {
        self.axis
    }
    pub const fn lower(&self) -> Option<usize> {
        self.lower
    }
    pub const fn higher(&self) -> Option<usize> {
        self.higher
    }
    pub const fn area(&self) -> f64 {
        self.area
    }
    pub const fn distance(&self) -> f64 {
        self.distance
    }
    pub const fn exterior_flux(&self) -> f64 {
        self.exterior_flux
    }
    pub const fn is_interior(&self) -> bool {
        self.lower.is_some() && self.higher.is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Grid {
    nx: usize,
    ny: usize,
    hx: f64,
    hy: f64,
    cell_area: f64,
    faces: Vec<Face>,
}

impl Grid {
    pub fn new_uniform_equal_area(
        nx: usize,
        ny: usize,
        hx: f64,
        hy: f64,
    ) -> Result<Self, ResearchError> {
        if nx == 0 || ny == 0 {
            return Err(ResearchError::new(
                "invalid-grid-dimension-v1",
                "nx and ny must be positive",
            ));
        }
        if !hx.is_finite() || !hy.is_finite() || hx <= 0.0 || hy <= 0.0 {
            return Err(ResearchError::new(
                "invalid-grid-spacing-v1",
                "hx and hy must be finite and positive",
            ));
        }
        let cell_count = nx.checked_mul(ny).ok_or_else(|| {
            ResearchError::new(
                "invalid-grid-dimension-v1",
                "cell-count arithmetic overflow",
            )
        })?;
        let x_faces = nx.checked_add(1).and_then(|v| v.checked_mul(ny));
        let y_faces = ny.checked_add(1).and_then(|v| v.checked_mul(nx));
        let face_count = x_faces
            .and_then(|x| y_faces.and_then(|y| x.checked_add(y)))
            .ok_or_else(|| {
                ResearchError::new(
                    "invalid-grid-dimension-v1",
                    "face-count arithmetic overflow",
                )
            })?;
        let cell_area = hx * hy;
        if !cell_area.is_finite() || cell_area <= 0.0 {
            return Err(ResearchError::new(
                "invalid-grid-spacing-v1",
                "cell area is nonfinite",
            ));
        }
        let mut faces = Vec::new();
        faces.try_reserve_exact(face_count).map_err(|_| {
            ResearchError::new(
                "grid-allocation-failed-v1",
                "face storage reservation failed",
            )
        })?;
        for j in 0..ny {
            for i in 0..=nx {
                faces.push(Face {
                    axis: FaceAxis::X,
                    lower: (i > 0).then(|| (i - 1) + nx * j),
                    higher: (i < nx).then(|| i + nx * j),
                    area: hy,
                    distance: hx,
                    exterior_flux: 0.0,
                });
            }
        }
        for j in 0..=ny {
            for i in 0..nx {
                faces.push(Face {
                    axis: FaceAxis::Y,
                    lower: (j > 0).then(|| i + nx * (j - 1)),
                    higher: (j < ny).then(|| i + nx * j),
                    area: hx,
                    distance: hy,
                    exterior_flux: 0.0,
                });
            }
        }
        debug_assert_eq!(cell_count, nx * ny);
        Ok(Self {
            nx,
            ny,
            hx,
            hy,
            cell_area,
            faces,
        })
    }
    pub const fn nx(&self) -> usize {
        self.nx
    }
    pub const fn ny(&self) -> usize {
        self.ny
    }
    pub const fn hx(&self) -> f64 {
        self.hx
    }
    pub const fn hy(&self) -> f64 {
        self.hy
    }
    pub const fn cell_area(&self) -> f64 {
        self.cell_area
    }
    pub fn faces(&self) -> &[Face] {
        &self.faces
    }
    pub const fn cell_count(&self) -> usize {
        self.nx * self.ny
    }
    pub fn face_count(&self) -> usize {
        self.faces.len()
    }
    pub fn interior_face_indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.faces
            .iter()
            .enumerate()
            .filter(|(_, f)| f.lower.is_some() && f.higher.is_some())
            .map(|(i, _)| i)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RunCard {
    pub schema: String,
    pub identity: Identity,
    pub grid: GridCard,
    pub evidence: EvidenceCard,
    pub provenance: ProvenanceCard,
    pub step: StepCard,
    pub state: StateCard,
    pub inputs: InputsCard,
    pub scales: ScalesCard,
    pub finite_difference: FiniteDifferenceCard,
    pub reduction: ReductionCard,
    pub failure: FailureCard,
    pub solver: SolverCard,
    #[serde(default)]
    pub moving_gap: Option<MovingGapCard>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Identity {
    pub run_id: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProvenanceCard {
    pub test_id: String,
    pub generator: String,
    pub source_commit: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StepCard {
    pub dt: f64,
    pub b_old: Vec<f64>,
    pub b_next: Vec<f64>,
    pub delta_v: Vec<f64>,
    pub dependent_cell: usize,
    pub nondependent_order: Vec<usize>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StateCard {
    pub q1_old: Vec<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct InputsCard {
    pub potential: Vec<f64>,
    pub force: Vec<f64>,
    pub source: Vec<f64>,
    pub eta0: f64,
    pub eta1: f64,
    pub mobility: f64,
    pub c_gamma: f64,
    pub ell: f64,
    pub delta_rho: f64,
    pub rho0: f64,
    pub enforce_phase_bounds: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ScalesCard {
    pub unknown: Vec<f64>,
    pub residual: Vec<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FdColumnCard {
    pub semantic_id: String,
    pub absolute: f64,
    pub relative: f64,
    pub ulps: u64,
    pub multipliers: Vec<f64>,
    pub cancellation_limit: f64,
    pub sensitivity_limit: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FiniteDifferenceCard {
    pub contract: String,
    pub columns: Vec<FdColumnCard>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReductionCard {
    pub continuity: String,
    pub gauge: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FailureCard {
    pub policy: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SolverCard {
    pub calibration_id: String,
    pub calibration_tolerance_levels: Vec<f64>,
    pub calibration_time_step_levels: Vec<f64>,
    pub calibration_grid_probe: String,
    pub calibration_card_sha256: String,
    pub calibration_evidence_sha256: String,
    pub linear_contract: String,
    pub linear_library: String,
    pub linear_version: String,
    pub linear_features: Vec<String>,
    pub linear_parallelism: String,
    pub required_diagnostics: Vec<String>,
    pub condition_policy: String,
    pub initial_guess_policy: String,
    pub retry_policy: String,
    pub solver_evidence: String,
    pub maximum_iterations: usize,
    pub maximum_line_search_trials: usize,
    pub armijo_c: f64,
    pub residual_tolerances: Vec<f64>,
    pub residual_relative_tolerances: Vec<f64>,
    pub update_tolerances: Vec<f64>,
    pub update_relative_tolerances: Vec<f64>,
    pub stagnation_window: usize,
    pub minimum_relative_merit_reduction: f64,
    pub minimum_pivot_abs: f64,
    pub minimum_pivot_ratio: f64,
    pub maximum_backward_error: f64,
    pub maximum_factor_residual: f64,
    pub maximum_energy_increase: f64,
    pub maximum_energy_budget_defect: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GapPairCard {
    pub command_cell: usize,
    pub compensation_cell: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PotentialEventCard {
    pub contract: String,
    pub before: Vec<f64>,
    pub after: Vec<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GapPathCard {
    pub temporal_contract: String,
    pub spatial_contract: String,
    pub cell_average_contract: String,
    pub cycle_id: String,
    pub cycle_duration: f64,
    pub cycle_fraction_start: f64,
    pub cycle_fraction_end: f64,
    pub signed_amplitude: f64,
    pub spatial_shape: Vec<f64>,
    pub spatial_shape_hash: String,
    pub gaussian_positive_center: Vec<f64>,
    pub gaussian_negative_center: Vec<f64>,
    pub gaussian_sigma: f64,
    pub temporal_probe_count: usize,
    pub require_rest_start: bool,
    pub require_rest_end: bool,
    pub command_lobe_cells: Vec<usize>,
    pub compensation_lobe_cells: Vec<usize>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MovingGapCard {
    pub contract: String,
    pub raw_trace_id: String,
    pub pairing_id: String,
    pub admitted_trace_id: String,
    pub raw_requested_delta_b: Vec<f64>,
    pub paired_cells: Vec<GapPairCard>,
    pub path: GapPathCard,
    pub endpoint_hash: String,
    pub endpoint_hash_contract: String,
    pub minimum_gap: f64,
    pub maximum_amplitude: f64,
    pub maximum_face_slope: f64,
    pub maximum_rate: f64,
    pub maximum_dependent_correction_l1: f64,
    pub maximum_dependent_correction_inf: f64,
    pub maximum_shallow_ratio: f64,
    pub maximum_delta_gradient: f64,
    pub maximum_inertial_convection: f64,
    pub maximum_inertial_time: f64,
    pub declared_shallow_ratio: f64,
    pub declared_delta_gradient: f64,
    pub declared_inertial_convection: f64,
    pub declared_inertial_time: f64,
    pub quadrature_contract: String,
    pub initial_guess_policy: String,
    pub outer_continuation_policy: String,
    pub maximum_panels: usize,
    pub solution_change_tolerance: f64,
    pub derivative_difference_tolerance: f64,
    pub normalization_contract: String,
    pub energy_reference: f64,
    pub time_reference: f64,
    pub chain_defect_normalized_tolerance: f64,
    pub chain_change_normalized_tolerance: f64,
    pub corrected_budget_normalized_tolerance: f64,
    pub potential_event_normalized_tolerance: f64,
    pub potential_event: PotentialEventCard,
    pub pigment_disposition: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GridCard {
    pub nx: usize,
    pub ny: usize,
    pub hx: f64,
    pub hy: f64,
    #[serde(default)]
    pub cell_areas: Option<Vec<f64>>,
    #[serde(default)]
    pub x_edges: Option<Vec<f64>>,
    #[serde(default)]
    pub y_edges: Option<Vec<f64>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceCard {
    pub root: String,
    pub format: String,
}

#[derive(Debug, Clone)]
pub struct ResolvedRunCard {
    card: RunCard,
    grid: Grid,
    canonical_bytes: Vec<u8>,
    gap: CertifiedGapIncrement,
    endpoint_gap: Vec<f64>,
}

impl ResolvedRunCard {
    pub fn card(&self) -> &RunCard {
        &self.card
    }
    pub fn grid(&self) -> &Grid {
        &self.grid
    }
    pub fn canonical_bytes(&self) -> &[u8] {
        &self.canonical_bytes
    }
    pub fn gap(&self) -> &CertifiedGapIncrement {
        &self.gap
    }
    pub fn endpoint_gap(&self) -> &[f64] {
        &self.endpoint_gap
    }
}

impl RunCard {
    pub fn parse_and_validate(bytes: &[u8]) -> Result<ResolvedRunCard, ResearchError> {
        let text = std::str::from_utf8(bytes).map_err(|_| {
            ResearchError::new("invalid-run-card-schema-v1", "run card is not UTF-8")
        })?;
        if text.contains('\r') {
            return Err(ResearchError::new(
                "invalid-run-card-schema-v1",
                "canonical bytes must use LF",
            ));
        }
        let card: Self = toml::from_str(text)
            .map_err(|e| ResearchError::new("invalid-run-card-schema-v1", e.to_string()))?;
        if card.schema != RUN_CARD_SCHEMA {
            return Err(ResearchError::new(
                "invalid-run-card-schema-v1",
                "unsupported schema",
            ));
        }
        if card.identity.run_id.is_empty()
            || card.provenance.test_id.is_empty()
            || card.provenance.generator.is_empty()
            || card.provenance.source_commit.is_empty()
        {
            return Err(ResearchError::new(
                "invalid-run-card-provenance-v1",
                "identity and provenance fields must be nonempty",
            ));
        }
        if card.grid.cell_areas.is_some()
            || card.grid.x_edges.is_some()
            || card.grid.y_edges.is_some()
        {
            return Err(ResearchError::new(
                "unsupported-grid-unequal-area-v1",
                "schema v1 forbids per-cell areas and nonuniform edges",
            ));
        }
        if card.evidence.root != DEFAULT_EVIDENCE_ROOT {
            return Err(ResearchError::new(
                "invalid-evidence-root-v1",
                "raw evidence root differs from the schema default",
            ));
        }
        let grid =
            Grid::new_uniform_equal_area(card.grid.nx, card.grid.ny, card.grid.hx, card.grid.hy)?;
        let n = grid.cell_count();
        let unknowns = n
            .checked_mul(3)
            .and_then(|v| v.checked_add(1))
            .ok_or_else(|| {
                ResearchError::new("invalid-run-card-scales-v1", "unknown dimension overflow")
            })?;
        if !card.step.dt.is_finite()
            || card.step.dt <= 0.0
            || card.step.b_old.len() != n
            || card.step.delta_v.len() != n
            || card.step.b_next.len() != n
            || card.state.q1_old.len() != n
            || card.inputs.potential.len() != n
            || card.inputs.source.len() != n
            || card.inputs.force.len() != grid.face_count()
            || card.scales.unknown.len() != unknowns
            || card.scales.residual.len() != unknowns
            || card.finite_difference.columns.len() != unknowns
        {
            return Err(ResearchError::new(
                "invalid-run-card-dimensions-v1",
                "resolved card dimensions are inconsistent",
            ));
        }
        if card.step.b_old.iter().any(|v| !v.is_finite() || *v <= 0.0)
            || card.step.b_next.iter().any(|v| !v.is_finite() || *v <= 0.0)
            || card
                .step
                .delta_v
                .iter()
                .chain(card.state.q1_old.iter())
                .chain(card.inputs.potential.iter())
                .chain(card.inputs.force.iter())
                .chain(card.inputs.source.iter())
                .any(|v| !v.is_finite())
        {
            return Err(ResearchError::new(
                "invalid-run-card-state-v1",
                "card contains nonfinite or nonpositive state",
            ));
        }
        if card.finite_difference.contract != JACOBIAN_ID
            || card.reduction.continuity != "dependent-last-integrated-face-v1"
            || card.reduction.gauge != "cell-area-left-to-right-v1"
            || card.failure.policy != "reject-no-repair-v1"
            || card.evidence.format != "h-evidence-json-v1"
        {
            return Err(ResearchError::new(
                "invalid-run-card-contract-v1",
                "versioned contract identifier mismatch",
            ));
        }
        if card.solver.calibration_id.is_empty()
            || card.solver.calibration_tolerance_levels.len() < 3
            || card.solver.calibration_time_step_levels.len() < 2
            || card
                .solver
                .calibration_tolerance_levels
                .windows(2)
                .any(|pair| pair[1] >= pair[0])
            || card
                .solver
                .calibration_time_step_levels
                .windows(2)
                .any(|pair| pair[1] <= pair[0])
            || card.solver.calibration_grid_probe != "solved-linear-profile-energy-2x1-4x1-v1"
            || !hash_or_calibration_placeholder(&card.solver.calibration_card_sha256)
            || !hash_or_calibration_placeholder(&card.solver.calibration_evidence_sha256)
            || card.solver.linear_contract != "h-dense-linear-result-v1"
            || card.solver.linear_library != "faer"
            || card.solver.linear_version != "0.24.4"
            || card.solver.linear_features != ["std", "linalg"]
            || card.solver.linear_parallelism != "faer-Par-Seq"
            || card.solver.required_diagnostics
                != [
                    "permutation-and-factor-reconstruction",
                    "pivot-ratio-heuristic",
                    "element-growth-heuristic",
                    "recomputed-residual",
                    "normalized-backward-error",
                ]
            || card.solver.condition_policy != "not-required-record-not-computed-v1"
            || card.solver.initial_guess_policy
                != "old-q-plus-admitted-source-old-constitutive-mean-zero-pressure-v1"
            || card.solver.retry_policy != "new-card-or-recorded-dt-reduction-only-v1"
            || card.solver.solver_evidence != "h-newton-evidence-v1"
            || card.solver.maximum_iterations == 0
            || card.solver.maximum_iterations > 50
            || card.solver.maximum_line_search_trials == 0
            || card.solver.stagnation_window == 0
            || card.solver.residual_tolerances.len() != 4
            || card.solver.residual_relative_tolerances.len() != 4
            || card.solver.update_tolerances.len() != 4
            || card.solver.update_relative_tolerances.len() != 4
            || !card.solver.armijo_c.is_finite()
            || card.solver.armijo_c <= 0.0
            || card.solver.armijo_c >= 1.0
            || card
                .solver
                .residual_tolerances
                .iter()
                .chain(&card.solver.calibration_tolerance_levels)
                .chain(&card.solver.calibration_time_step_levels)
                .chain(&card.solver.residual_relative_tolerances)
                .chain(&card.solver.update_tolerances)
                .chain(&card.solver.update_relative_tolerances)
                .any(|v| !v.is_finite() || *v <= 0.0)
            || [
                card.solver.minimum_relative_merit_reduction,
                card.solver.minimum_pivot_abs,
                card.solver.minimum_pivot_ratio,
                card.solver.maximum_backward_error,
                card.solver.maximum_factor_residual,
                card.solver.maximum_energy_increase,
                card.solver.maximum_energy_budget_defect,
            ]
            .iter()
            .any(|v| !v.is_finite() || *v < 0.0)
        {
            return Err(ResearchError::new(
                "invalid-solver-control-v1",
                "solver controls violate the serialized domain",
            ));
        }
        if let Some(moving) = &card.moving_gap {
            let finite_nonnegative = [
                moving.maximum_amplitude,
                moving.maximum_face_slope,
                moving.maximum_rate,
                moving.maximum_dependent_correction_l1,
                moving.maximum_dependent_correction_inf,
                moving.maximum_shallow_ratio,
                moving.maximum_delta_gradient,
                moving.maximum_inertial_convection,
                moving.maximum_inertial_time,
                moving.declared_shallow_ratio,
                moving.declared_delta_gradient,
                moving.declared_inertial_convection,
                moving.declared_inertial_time,
                moving.solution_change_tolerance,
                moving.derivative_difference_tolerance,
                moving.chain_defect_normalized_tolerance,
                moving.chain_change_normalized_tolerance,
                moving.corrected_budget_normalized_tolerance,
                moving.potential_event_normalized_tolerance,
            ];
            let path = &moving.path;
            if moving.contract != "h-moving-gap-controls-v2"
                || moving.raw_trace_id.is_empty()
                || moving.pairing_id.is_empty()
                || moving.admitted_trace_id.is_empty()
                || moving.raw_requested_delta_b.len() != n
                || path.spatial_shape.len() != n
                || path.spatial_shape_hash != path_shape_bits_identity(&path.spatial_shape)
                || path.cell_average_contract != "midpoint-16x16-cell-average-v1"
                || path.cycle_id.is_empty()
                || !path.cycle_duration.is_finite()
                || path.cycle_duration <= 0.0
                || !path.cycle_fraction_start.is_finite()
                || !path.cycle_fraction_end.is_finite()
                || !(0.0..=1.0).contains(&path.cycle_fraction_start)
                || !(0.0..=1.0).contains(&path.cycle_fraction_end)
                || path.cycle_fraction_end <= path.cycle_fraction_start
                || !path.signed_amplitude.is_finite()
                || path.spatial_shape.iter().any(|value| !value.is_finite())
                || path.gaussian_positive_center.len() != 2
                || path.gaussian_negative_center.len() != 2
                || path
                    .gaussian_positive_center
                    .iter()
                    .chain(&path.gaussian_negative_center)
                    .any(|value| !value.is_finite() || !(0.0..=1.0).contains(value))
                || !path.gaussian_sigma.is_finite()
                || path.gaussian_sigma <= 0.0
                || path.temporal_probe_count < 3
                || path.temporal_probe_count > 4097
                || path.temporal_probe_count % 2 == 0
                || moving.potential_event.contract != "h-between-state-potential-event-v1"
                || moving.potential_event.before.len() != n
                || moving.potential_event.after.len() != n
                || moving.endpoint_hash_contract != "endpoint-f64-bits-v1"
                || moving.endpoint_hash != endpoint_bits_identity(&card.step.b_next)
                || !moving.minimum_gap.is_finite()
                || moving.minimum_gap <= 0.0
                || finite_nonnegative
                    .iter()
                    .any(|value| !value.is_finite() || *value < 0.0)
                || moving.maximum_panels < 2
                || moving.maximum_panels > 1024
                || !moving.maximum_panels.is_power_of_two()
                || moving.quadrature_contract != "composite-gl8-panel-doubling-v1"
                || moving.initial_guess_policy
                    != "old-phase-fraction-on-admitted-endpoint-plus-source-v1"
                || moving.outer_continuation_policy != "one-two-four-uncommitted-until-refined-v1"
                || moving.normalization_contract != "h-moving-work-normalization-v1"
                || !moving.energy_reference.is_finite()
                || moving.energy_reference <= 0.0
                || !moving.time_reference.is_finite()
                || moving.time_reference <= 0.0
                || moving.pigment_disposition != "not-evaluated-wp4-v1"
                || moving
                    .raw_requested_delta_b
                    .iter()
                    .chain(&moving.potential_event.before)
                    .chain(&moving.potential_event.after)
                    .any(|value| !value.is_finite())
                || moving
                    .potential_event
                    .after
                    .iter()
                    .zip(&card.inputs.potential)
                    .any(|(after, fixed)| after.to_bits() != fixed.to_bits())
            {
                return Err(ResearchError::new(
                    "invalid-moving-gap-control-v1",
                    "moving-gap controls violate the serialized domain",
                ));
            }
            let mut used = vec![false; n];
            for pair in &moving.paired_cells {
                if pair.command_cell >= n
                    || pair.compensation_cell >= n
                    || pair.command_cell == pair.compensation_cell
                    || used[pair.command_cell]
                    || used[pair.compensation_cell]
                {
                    return Err(ResearchError::new(
                        "invalid-gap-pairing-v1",
                        "paired cells must be distinct, in range, and nonoverlapping",
                    ));
                }
                used[pair.command_cell] = true;
                used[pair.compensation_cell] = true;
            }
            let mut lobe_membership = vec![0_u8; n];
            for &cell in &path.command_lobe_cells {
                if cell >= n || lobe_membership[cell] != 0 {
                    return Err(ResearchError::new(
                        "invalid-gap-path-lobe-v1",
                        "command-lobe cells must be distinct and in range",
                    ));
                }
                lobe_membership[cell] = 1;
            }
            for &cell in &path.compensation_lobe_cells {
                if cell >= n || lobe_membership[cell] != 0 {
                    return Err(ResearchError::new(
                        "invalid-gap-path-lobe-v1",
                        "compensation-lobe cells must be distinct and in range",
                    ));
                }
                lobe_membership[cell] = 2;
            }
            if path.command_lobe_cells.is_empty()
                || path.compensation_lobe_cells.is_empty()
                || !path
                    .compensation_lobe_cells
                    .contains(&card.step.dependent_cell)
                || path
                    .spatial_shape
                    .iter()
                    .enumerate()
                    .any(|(cell, value)| value.to_bits() != 0 && lobe_membership[cell] == 0)
            {
                return Err(ResearchError::new(
                    "invalid-gap-path-lobe-v1",
                    "path lobes do not cover motion or the dependent compensation cell",
                ));
            }
        }
        if card.step.nondependent_order.len() + 1 != n {
            return Err(ResearchError::new(
                "invalid-gap-certificate-v1",
                "nondependent order length mismatch",
            ));
        }
        let values: Vec<_> = card
            .step
            .nondependent_order
            .iter()
            .map(|&i| (i, card.step.delta_v[i]))
            .collect();
        let gap = CertifiedGapIncrement::dependent_last(n, card.step.dependent_cell, &values)?;
        if gap.delta_v() != card.step.delta_v.as_slice() {
            return Err(ResearchError::new(
                "invalid-gap-certificate-v1",
                "stored gap values differ from certified construction",
            ));
        }
        for i in 0..n {
            let formed = card.step.b_old[i] + card.step.delta_v[i] / grid.cell_area();
            if !formed.is_finite()
                || formed <= 0.0
                || formed.to_bits() != card.step.b_next[i].to_bits()
            {
                return Err(ResearchError::new(
                    "invalid-gap-endpoint-v1",
                    "stored endpoint differs from the once-formed certified endpoint",
                ));
            }
        }
        let endpoint_gap = card.step.b_next.clone();
        Ok(ResolvedRunCard {
            card,
            grid,
            canonical_bytes: bytes.to_vec(),
            gap,
            endpoint_gap,
        })
    }
}

fn hash_or_calibration_placeholder(value: &str) -> bool {
    value == "calibration-self"
        || (value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()))
}

pub fn endpoint_bits_identity(values: &[f64]) -> String {
    let mut identity = String::from("endpoint-f64-bits-v1");
    for value in values {
        use std::fmt::Write;
        write!(&mut identity, ":{:016x}", value.to_bits())
            .expect("writing to a String cannot fail");
    }
    identity
}

pub fn path_shape_bits_identity(values: &[f64]) -> String {
    let mut identity = String::from("gap-path-shape-f64-bits-v1");
    for value in values {
        use std::fmt::Write;
        write!(&mut identity, ":{:016x}", value.to_bits())
            .expect("writing to a String cannot fail");
    }
    identity
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CertifiedGapIncrement {
    delta_v: Vec<f64>,
    dependent_cell: usize,
    nondependent_order: Vec<usize>,
    nondependent_sum: f64,
    structural_sum_zero: bool,
}

impl CertifiedGapIncrement {
    pub fn delta_v(&self) -> &[f64] {
        &self.delta_v
    }
    pub const fn dependent_cell(&self) -> usize {
        self.dependent_cell
    }
    pub fn nondependent_order(&self) -> &[usize] {
        &self.nondependent_order
    }
    pub const fn nondependent_sum(&self) -> f64 {
        self.nondependent_sum
    }
    pub const fn structural_sum_zero(&self) -> bool {
        self.structural_sum_zero
    }
    pub fn dependent_last(
        cell_count: usize,
        dependent_cell: usize,
        values: &[(usize, f64)],
    ) -> Result<Self, ResearchError> {
        if cell_count == 0 || dependent_cell >= cell_count {
            return Err(ResearchError::new(
                "invalid-gap-certificate-v1",
                "invalid dependent cell",
            ));
        }
        let mut delta_v = vec![f64::NAN; cell_count];
        let mut order = Vec::with_capacity(cell_count.saturating_sub(1));
        let mut sum = 0.0;
        for &(cell, value) in values {
            if cell >= cell_count
                || cell == dependent_cell
                || !value.is_finite()
                || !delta_v[cell].is_nan()
            {
                return Err(ResearchError::new(
                    "invalid-gap-certificate-v1",
                    "invalid, duplicate, dependent, or nonfinite entry",
                ));
            }
            delta_v[cell] = value;
            order.push(cell);
            sum += value;
        }
        if values.len() + 1 != cell_count
            || delta_v
                .iter()
                .enumerate()
                .any(|(i, v)| i != dependent_cell && v.is_nan())
        {
            return Err(ResearchError::new(
                "invalid-gap-certificate-v1",
                "certificate must specify every nondependent cell",
            ));
        }
        delta_v[dependent_cell] = -sum;
        let structural_sum_zero = (sum + delta_v[dependent_cell]).to_bits() == 0.0f64.to_bits();
        Ok(Self {
            delta_v,
            dependent_cell,
            nondependent_order: order,
            nondependent_sum: sum,
            structural_sum_zero,
        })
    }
}
