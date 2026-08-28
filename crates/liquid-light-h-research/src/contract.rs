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
    pub(crate) fn new(reason: &'static str, detail: impl Into<String>) -> Self {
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
    pub axis: FaceAxis,
    pub lower: Option<usize>,
    pub higher: Option<usize>,
    pub area: f64,
    pub distance: f64,
    pub exterior_flux: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Grid {
    pub nx: usize,
    pub ny: usize,
    pub hx: f64,
    pub hy: f64,
    pub cell_area: f64,
    pub faces: Vec<Face>,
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
        let cell_area = hx * hy;
        if !cell_area.is_finite() {
            return Err(ResearchError::new(
                "invalid-grid-spacing-v1",
                "cell area is nonfinite",
            ));
        }
        let mut faces = Vec::with_capacity((nx + 1) * ny + nx * (ny + 1));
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
        Ok(Self {
            nx,
            ny,
            hx,
            hy,
            cell_area,
            faces,
        })
    }
    pub const fn cell_count(&self) -> usize {
        self.nx * self.ny
    }
    pub fn interior_face_indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.faces
            .iter()
            .enumerate()
            .filter(|(_, f)| f.lower.is_some() && f.higher.is_some())
            .map(|(i, _)| i)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunCard {
    pub schema: String,
    pub identity: Identity,
    pub grid: GridCard,
    pub evidence: EvidenceCard,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Identity {
    pub run_id: String,
    pub canonical_sha256: String,
}

#[derive(Debug, Clone, Deserialize)]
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

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceCard {
    pub root: String,
}

impl RunCard {
    pub fn parse_and_validate(bytes: &[u8]) -> Result<(Self, Grid), ResearchError> {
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
        if card.identity.canonical_sha256.len() != 64
            || !card
                .identity
                .canonical_sha256
                .bytes()
                .all(|b| b.is_ascii_hexdigit())
        {
            return Err(ResearchError::new(
                "invalid-run-card-digest-v1",
                "SHA-256 tag must contain 64 hexadecimal digits",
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
        Ok((card, grid))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CertifiedGapIncrement {
    pub delta_v: Vec<f64>,
    pub dependent_cell: usize,
    pub nondependent_order: Vec<usize>,
    pub nondependent_sum: f64,
    pub structural_sum_zero: bool,
}

impl CertifiedGapIncrement {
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
