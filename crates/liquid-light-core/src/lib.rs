//! Data contracts shared across the lab. No window or GPU objects belong here.

use serde::{Deserialize, Serialize};
use std::{fmt, fs, path::Path, time::Duration};
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AssetId(pub String);

impl fmt::Display for AssetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl AssetId {
    /// Validate the stable identifier syntax.
    ///
    /// # Errors
    /// Returns [`ValidationError::InvalidId`] when the value is not lowercase kebab-case.
    pub fn validate(&self, field: &'static str) -> Result<(), ValidationError> {
        let valid = !self.0.is_empty()
            && self
                .0
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if valid {
            Ok(())
        } else {
            Err(ValidationError::InvalidId {
                field,
                value: self.0.clone(),
            })
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MaterialBasis {
    Approximate,
    Illustrative,
    Artistic,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Viscosity {
    pub dynamic_pa_s: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OpticalProperties {
    pub absorption_rgb_per_m: [f32; 3],
    pub scattering_rgb_per_m: [f32; 3],
    pub refractive_index: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThermalProperties {
    pub reference_temperature_k: f32,
    pub expansion_per_k: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PhaseProperties {
    pub surface_tension_n_per_m: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ArtisticProperties {
    pub tint_rgb: [f32; 3],
    pub distortion: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MaterialConfig {
    pub id: AssetId,
    pub display_name: String,
    pub basis: MaterialBasis,
    pub density_kg_m3: f32,
    pub viscosity: Viscosity,
    pub optics: OpticalProperties,
    pub thermal: ThermalProperties,
    pub phase: PhaseProperties,
    pub artistic: ArtisticProperties,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Precision {
    F16,
    F32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QualityProfile {
    pub id: AssetId,
    pub illustrative: bool,
    pub simulation_dimensions: [u32; 3],
    pub output_dimensions: [u32; 2],
    pub fixed_hz: u32,
    pub max_catch_up_steps: u32,
    pub precision: Precision,
    pub pressure_iterations: u32,
    pub optics_steps: u32,
    pub particle_limit: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum RepresentationDescriptor {
    Grid2D {
        width: u32,
        height: u32,
    },
    HeightField2D {
        width: u32,
        height: u32,
    },
    VolumeField3D {
        width: u32,
        height: u32,
        depth: u32,
    },
    ParticleGrid3D {
        width: u32,
        height: u32,
        depth: u32,
        max_particles: u32,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorldConfig {
    pub id: AssetId,
    pub material: AssetId,
    pub quality_profile: AssetId,
    pub seed: u64,
    pub representation: RepresentationDescriptor,
}

pub trait Validate {
    /// Check semantic constraints after deserialization.
    ///
    /// # Errors
    /// Returns a field-specific validation error for invalid configuration.
    fn validate(&self) -> Result<(), ValidationError>;
}

#[derive(Debug, Error, PartialEq)]
pub enum ValidationError {
    #[error("{field} must be a lowercase kebab-case identifier, got {value:?}")]
    InvalidId { field: &'static str, value: String },
    #[error("{field} must be finite and {rule}")]
    InvalidNumber {
        field: &'static str,
        rule: &'static str,
    },
    #[error("{field} must be greater than zero")]
    InvalidDimension { field: &'static str },
    #[error("3D representation requires simulation depth greater than one")]
    InconsistentRepresentation,
}

fn finite_nonnegative(value: f32, field: &'static str) -> Result<(), ValidationError> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(ValidationError::InvalidNumber {
            field,
            rule: "non-negative",
        })
    }
}

impl Validate for MaterialConfig {
    fn validate(&self) -> Result<(), ValidationError> {
        self.id.validate("material.id")?;
        if self.display_name.trim().is_empty() {
            return Err(ValidationError::InvalidId {
                field: "material.display_name",
                value: self.display_name.clone(),
            });
        }
        finite_nonnegative(self.density_kg_m3, "density_kg_m3")?;
        if self.density_kg_m3 == 0.0 {
            return Err(ValidationError::InvalidNumber {
                field: "density_kg_m3",
                rule: "positive",
            });
        }
        finite_nonnegative(self.viscosity.dynamic_pa_s, "viscosity.dynamic_pa_s")?;
        for value in self
            .optics
            .absorption_rgb_per_m
            .into_iter()
            .chain(self.optics.scattering_rgb_per_m)
        {
            finite_nonnegative(value, "optics.rgb_per_m")?;
        }
        finite_nonnegative(self.optics.refractive_index, "optics.refractive_index")?;
        finite_nonnegative(
            self.thermal.reference_temperature_k,
            "thermal.reference_temperature_k",
        )?;
        finite_nonnegative(self.thermal.expansion_per_k, "thermal.expansion_per_k")?;
        finite_nonnegative(
            self.phase.surface_tension_n_per_m,
            "phase.surface_tension_n_per_m",
        )?;
        for value in self.artistic.tint_rgb {
            finite_nonnegative(value, "artistic.tint_rgb")?;
        }
        finite_nonnegative(self.artistic.distortion, "artistic.distortion")
    }
}

impl Validate for QualityProfile {
    fn validate(&self) -> Result<(), ValidationError> {
        self.id.validate("profile.id")?;
        if self.simulation_dimensions.contains(&0) {
            return Err(ValidationError::InvalidDimension {
                field: "simulation_dimensions",
            });
        }
        if self.output_dimensions.contains(&0) {
            return Err(ValidationError::InvalidDimension {
                field: "output_dimensions",
            });
        }
        if self.fixed_hz == 0 {
            return Err(ValidationError::InvalidDimension { field: "fixed_hz" });
        }
        if self.max_catch_up_steps == 0 {
            return Err(ValidationError::InvalidDimension {
                field: "max_catch_up_steps",
            });
        }
        Ok(())
    }
}

impl Validate for WorldConfig {
    fn validate(&self) -> Result<(), ValidationError> {
        self.id.validate("scene.id")?;
        self.material.validate("scene.material")?;
        self.quality_profile.validate("scene.quality_profile")?;
        let depth = self.simulation_depth();
        match self.representation {
            RepresentationDescriptor::Grid2D { width, height }
            | RepresentationDescriptor::HeightField2D { width, height }
                if width > 0 && height > 0 =>
            {
                Ok(())
            }
            RepresentationDescriptor::VolumeField3D {
                width,
                height,
                depth,
            } if width > 0 && height > 0 && depth > 1 => Ok(()),
            RepresentationDescriptor::ParticleGrid3D {
                width,
                height,
                depth,
                max_particles,
            } if width > 0 && height > 0 && depth > 1 && max_particles > 0 => Ok(()),
            RepresentationDescriptor::VolumeField3D { .. }
            | RepresentationDescriptor::ParticleGrid3D { .. }
                if depth <= 1 =>
            {
                Err(ValidationError::InconsistentRepresentation)
            }
            _ => Err(ValidationError::InvalidDimension {
                field: "representation",
            }),
        }
    }
}

impl WorldConfig {
    fn simulation_depth(&self) -> u32 {
        match self.representation {
            RepresentationDescriptor::Grid2D { .. }
            | RepresentationDescriptor::HeightField2D { .. } => 1,
            RepresentationDescriptor::VolumeField3D { depth, .. }
            | RepresentationDescriptor::ParticleGrid3D { depth, .. } => depth,
        }
    }
}

/// Load, deserialize, and semantically validate one TOML asset.
///
/// # Errors
/// Returns a read, parse, or validation error with source-path context.
pub fn load_toml<T: serde::de::DeserializeOwned + Validate>(path: &Path) -> Result<T, LoadError> {
    let text = fs::read_to_string(path).map_err(|source| LoadError::Read {
        path: path.to_owned(),
        source,
    })?;
    let value: T = toml::from_str(&text).map_err(|source| LoadError::Parse {
        path: path.to_owned(),
        source,
    })?;
    value.validate().map_err(LoadError::Validation)?;
    Ok(value)
}

#[derive(Debug, Error)]
pub enum LoadError {
    #[error("could not read {path}: {source}")]
    Read {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    #[error("invalid TOML in {path}: {source}")]
    Parse {
        path: std::path::PathBuf,
        source: toml::de::Error,
    },
    #[error("invalid configuration: {0}")]
    Validation(ValidationError),
}

#[derive(Clone, Copy, Debug)]
pub struct FixedStepConfig {
    pub step: Duration,
    pub max_catch_up_steps: u32,
}

#[derive(Debug)]
pub struct FixedStepAccumulator {
    config: FixedStepConfig,
    remainder: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepSchedule {
    pub steps: u32,
    pub interpolation: f32,
    pub discarded: Duration,
}

impl FixedStepAccumulator {
    /// Create a bounded fixed-step accumulator.
    ///
    /// # Panics
    /// Panics when the step is zero or no catch-up steps are allowed.
    #[must_use]
    pub fn new(config: FixedStepConfig) -> Self {
        assert!(!config.step.is_zero() && config.max_catch_up_steps > 0);
        Self {
            config,
            remainder: Duration::ZERO,
        }
    }
    pub fn push(&mut self, elapsed: Duration) -> StepSchedule {
        self.remainder = self.remainder.saturating_add(elapsed);
        let available = u32::try_from(
            (self.remainder.as_nanos() / self.config.step.as_nanos()).min(u128::from(u32::MAX)),
        )
        .unwrap_or(u32::MAX);
        let steps = available.min(self.config.max_catch_up_steps);
        self.remainder -= self.config.step * steps;
        let discarded = if available > steps {
            let whole_steps = self.remainder.as_nanos() / self.config.step.as_nanos();
            let value = self.config.step * u32::try_from(whole_steps).unwrap_or(u32::MAX);
            self.remainder = Duration::from_nanos(
                u64::try_from(self.remainder.as_nanos() % self.config.step.as_nanos()).unwrap_or(0),
            );
            value
        } else {
            Duration::ZERO
        };
        StepSchedule {
            steps,
            interpolation: self.remainder.as_secs_f32() / self.config.step.as_secs_f32(),
            discarded,
        }
    }
    pub fn reset(&mut self) {
        self.remainder = Duration::ZERO;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn material() -> MaterialConfig {
        MaterialConfig {
            id: AssetId("test-material".into()),
            display_name: "Test".into(),
            basis: MaterialBasis::Illustrative,
            density_kg_m3: 1.0,
            viscosity: Viscosity { dynamic_pa_s: 1.0 },
            optics: OpticalProperties {
                absorption_rgb_per_m: [0.0; 3],
                scattering_rgb_per_m: [0.0; 3],
                refractive_index: 1.0,
            },
            thermal: ThermalProperties {
                reference_temperature_k: 1.0,
                expansion_per_k: 0.0,
            },
            phase: PhaseProperties {
                surface_tension_n_per_m: 0.0,
            },
            artistic: ArtisticProperties {
                tint_rgb: [1.0; 3],
                distortion: 0.0,
            },
        }
    }
    #[test]
    fn bounded_clock_retains_fraction() {
        let mut clock = FixedStepAccumulator::new(FixedStepConfig {
            step: Duration::from_millis(10),
            max_catch_up_steps: 2,
        });
        let s = clock.push(Duration::from_millis(35));
        assert_eq!(s.steps, 2);
        assert_eq!(s.discarded, Duration::from_millis(10));
        assert!((s.interpolation - 0.5).abs() < 0.001);
    }
    #[test]
    fn malformed_id_rejected() {
        assert!(AssetId("Bad id".into()).validate("id").is_err());
    }
    #[test]
    fn missing_viscosity_is_parse_error() {
        let text = "id='x'\ndisplay_name='x'\nbasis='artistic'\ndensity_kg_m3=1";
        assert!(toml::from_str::<MaterialConfig>(text).is_err());
    }
    #[test]
    fn invalid_physical_coefficients_are_rejected() {
        let mut value = material();
        value.viscosity.dynamic_pa_s = -1.0;
        assert!(value.validate().is_err());
        value.viscosity.dynamic_pa_s = f32::NAN;
        assert!(value.validate().is_err());
    }
    #[test]
    fn invalid_profile_dimensions_and_rates_are_rejected() {
        let value = QualityProfile {
            id: AssetId("test".into()),
            illustrative: true,
            simulation_dimensions: [0, 1, 1],
            output_dimensions: [1, 1],
            fixed_hz: 0,
            max_catch_up_steps: 1,
            precision: Precision::F32,
            pressure_iterations: 0,
            optics_steps: 0,
            particle_limit: 0,
        };
        assert!(value.validate().is_err());
    }
    #[test]
    fn inconsistent_three_dimensional_representation_is_rejected() {
        let value = WorldConfig {
            id: AssetId("test".into()),
            material: AssetId("test".into()),
            quality_profile: AssetId("test".into()),
            seed: 1,
            representation: RepresentationDescriptor::VolumeField3D {
                width: 8,
                height: 8,
                depth: 1,
            },
        };
        assert_eq!(
            value.validate(),
            Err(ValidationError::InconsistentRepresentation)
        );
    }
}
