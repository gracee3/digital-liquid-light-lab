//! Window-system-independent control samples.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    #[must_use]
    pub fn normalized_or_zero(self) -> Self {
        let length = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if length > f32::EPSILON && length.is_finite() {
            Self {
                x: self.x / length,
                y: self.y / length,
                z: self.z / length,
            }
        } else {
            Self::default()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Contact {
    pub id: u64,
    pub position: [f32; 2],
    pub pressure: Option<f32>,
}

/// Window-pointer state in logical viewport-normalized coordinates.
/// X is right-positive and Y is up-positive.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PointerSample {
    pub position: [f32; 2],
    pub accumulated_delta: [f32; 2],
    pub primary_down: bool,
}

/// Accumulates host pointer events and divides motion exactly across fixed steps.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PointerAccumulator {
    position: [f32; 2],
    delta: [f32; 2],
    primary_down: bool,
}

impl PointerAccumulator {
    #[allow(clippy::cast_possible_truncation)] // winit f64 coordinates become bounded f32 input samples.
    pub fn moved(&mut self, physical: [f64; 2], viewport: [u32; 2]) {
        if viewport[0] == 0 || viewport[1] == 0 {
            return;
        }
        let next = [
            (physical[0] / f64::from(viewport[0])) as f32,
            1.0 - (physical[1] / f64::from(viewport[1])) as f32,
        ];
        if self.primary_down {
            self.delta[0] += next[0] - self.position[0];
            self.delta[1] += next[1] - self.position[1];
        }
        self.position = next;
    }
    pub fn set_primary(&mut self, down: bool) {
        self.primary_down = down;
        if !down {
            self.delta = [0.0; 2];
        }
    }
    pub fn cancel(&mut self) {
        self.set_primary(false);
    }
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // Fixed-step catch-up counts are small and explicitly bounded.
    pub fn distribute(&mut self, remaining_steps: u32) -> PointerSample {
        let divisor = remaining_steps.max(1) as f32;
        let share = [self.delta[0] / divisor, self.delta[1] / divisor];
        self.delta[0] -= share[0];
        self.delta[1] -= share[1];
        PointerSample {
            position: self.position,
            accumulated_delta: share,
            primary_down: self.primary_down,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum DiscreteAction {
    Impulse { strength: f32 },
    Injection { amount: f32 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InstrumentSample {
    /// Monotonic nanoseconds relative to the producer's private epoch.
    pub monotonic_ns: u64,
    pub tilt: Vec3,
    pub gravity: Vec3,
    pub orientation_xyzw: Option<[f32; 4]>,
    pub pressure: Option<f32>,
    pub acceleration_m_s2: Vec3,
    pub angular_velocity_rad_s: Vec3,
    pub contacts: Vec<Contact>,
    pub controls: BTreeMap<String, f32>,
    pub actions: Vec<DiscreteAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pointer: Option<PointerSample>,
}

impl InstrumentSample {
    #[must_use]
    pub fn normalized(mut self) -> Self {
        self.tilt = self.tilt.normalized_or_zero();
        self.gravity = self.gravity.normalized_or_zero();
        self.pressure = self.pressure.map(|v| v.clamp(0.0, 1.0));
        for value in self.controls.values_mut() {
            *value = value.clamp(-1.0, 1.0);
        }
        self
    }
    #[must_use]
    pub fn gravity_from_acceleration(acceleration_m_s2: Vec3) -> Vec3 {
        acceleration_m_s2.normalized_or_zero()
    }
    pub fn take_actions(&mut self) -> Vec<DiscreteAction> {
        std::mem::take(&mut self.actions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> InstrumentSample {
        InstrumentSample {
            monotonic_ns: 0,
            tilt: Vec3 {
                x: 3.,
                y: 0.,
                z: 4.,
            },
            gravity: Vec3::default(),
            orientation_xyzw: None,
            pressure: Some(2.),
            acceleration_m_s2: Vec3::default(),
            angular_velocity_rad_s: Vec3::default(),
            contacts: vec![],
            controls: BTreeMap::new(),
            actions: vec![DiscreteAction::Impulse { strength: 1. }],
            pointer: None,
        }
    }
    #[test]
    fn normalizes_and_clamps() {
        let s = sample().normalized();
        assert!((s.tilt.x - 0.6).abs() < 1e-6);
        assert_eq!(s.pressure, Some(1.));
    }
    #[test]
    fn actions_are_one_shot() {
        let mut s = sample();
        assert_eq!(s.take_actions().len(), 1);
        assert!(s.take_actions().is_empty());
    }
    #[test]
    fn gravity_conversion_is_normalized() {
        assert_eq!(
            InstrumentSample::gravity_from_acceleration(Vec3 {
                x: 0.,
                y: -9.81,
                z: 0.
            }),
            Vec3 {
                x: 0.,
                y: -1.,
                z: 0.
            }
        );
    }
    #[test]
    fn pointer_normalizes_and_distributes_without_drift() {
        let mut p = PointerAccumulator::default();
        p.moved([100.0, 50.0], [200, 100]);
        p.set_primary(true);
        p.moved([140.0, 30.0], [200, 100]);
        for sample in [p.distribute(2), p.distribute(1)] {
            assert!((sample.accumulated_delta[0] - 0.1).abs() < 1e-6);
            assert!((sample.accumulated_delta[1] - 0.1).abs() < 1e-6);
        }
    }
    #[test]
    fn release_and_cancel_clear_drag_motion() {
        let mut p = PointerAccumulator::default();
        p.set_primary(true);
        p.moved([50.0, 50.0], [100, 100]);
        p.set_primary(false);
        assert!(!p.distribute(1).primary_down);
        assert!(
            p.distribute(1)
                .accumulated_delta
                .iter()
                .all(|v| v.abs() < f32::EPSILON)
        );
        p.set_primary(true);
        p.cancel();
        assert!(!p.distribute(1).primary_down);
    }
}
