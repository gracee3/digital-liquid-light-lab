//! Simulation boundary and deterministic analytic pipeline proof.
//! `AnalyticPreviewBackend` is deliberately not a fluid solver.

use liquid_light_core::RepresentationDescriptor;
use liquid_light_instrument::{DiscreteAction, InstrumentSample};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnalyticPreviewFrame {
    pub interpolated_time_s: f32,
    pub tilt: [f32; 2],
    pub impulse_envelope: f32,
    pub seed: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RenderRepresentation {
    AnalyticPreview(AnalyticPreviewFrame),
}

pub trait SimulationBackend {
    fn reset(&mut self, seed: u64);
    fn advance(&mut self, fixed_step: Duration, input: &mut InstrumentSample);
    fn descriptor(&self) -> RepresentationDescriptor;
    fn render_state(&self, interpolation: f32) -> RenderRepresentation;
}

#[derive(Debug)]
pub struct AnalyticPreviewBackend {
    seed: u64,
    time_s: f32,
    step_s: f32,
    previous_tilt: [f32; 2],
    tilt: [f32; 2],
    impulse: f32,
}

impl AnalyticPreviewBackend {
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            time_s: 0.0,
            step_s: 0.,
            previous_tilt: [0.; 2],
            tilt: [0.; 2],
            impulse: 0.,
        }
    }
}

impl SimulationBackend for AnalyticPreviewBackend {
    fn reset(&mut self, seed: u64) {
        *self = Self::new(seed);
    }
    fn advance(&mut self, fixed_step: Duration, input: &mut InstrumentSample) {
        self.previous_tilt = self.tilt;
        self.tilt = [input.tilt.x, input.tilt.y];
        self.step_s = fixed_step.as_secs_f32();
        self.time_s += self.step_s;
        self.impulse = (self.impulse - fixed_step.as_secs_f32() * 1.8).max(0.);
        for action in input.take_actions() {
            if let DiscreteAction::Impulse { strength } = action {
                self.impulse = (self.impulse + strength).clamp(0., 1.);
            }
        }
    }
    fn descriptor(&self) -> RepresentationDescriptor {
        RepresentationDescriptor::HeightField2D {
            width: 1,
            height: 1,
        }
    }
    fn render_state(&self, interpolation: f32) -> RenderRepresentation {
        let a = interpolation.clamp(0., 1.);
        let tilt = [
            self.previous_tilt[0] + (self.tilt[0] - self.previous_tilt[0]) * a,
            self.previous_tilt[1] + (self.tilt[1] - self.previous_tilt[1]) * a,
        ];
        RenderRepresentation::AnalyticPreview(AnalyticPreviewFrame {
            interpolated_time_s: self.time_s + a * self.step_s,
            tilt,
            impulse_envelope: self.impulse,
            seed: self.seed,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_light_instrument::Vec3;
    use std::collections::BTreeMap;
    fn input() -> InstrumentSample {
        InstrumentSample {
            monotonic_ns: 0,
            tilt: Vec3 {
                x: 1.,
                y: 0.,
                z: 0.,
            },
            gravity: Vec3::default(),
            orientation_xyzw: None,
            pressure: None,
            acceleration_m_s2: Vec3::default(),
            angular_velocity_rad_s: Vec3::default(),
            contacts: vec![],
            controls: BTreeMap::new(),
            actions: vec![DiscreteAction::Impulse { strength: 1. }],
        }
    }
    #[test]
    fn reset_and_replay_are_deterministic() {
        let mut a = AnalyticPreviewBackend::new(7);
        let mut i = input();
        a.advance(Duration::from_millis(10), &mut i);
        let expected = a.render_state(0.5);
        a.reset(7);
        let mut i = input();
        a.advance(Duration::from_millis(10), &mut i);
        assert_eq!(a.render_state(0.5), expected);
    }
}
