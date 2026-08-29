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
pub struct InteractivePlateFrame {
    pub pitch: f32,
    pub yaw: f32,
    pub angular_speed: f32,
    pub interpolated_time_s: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RenderRepresentation {
    AnalyticPreview(AnalyticPreviewFrame),
    InteractivePlate(InteractivePlateFrame),
}

pub trait SimulationBackend {
    fn reset(&mut self, seed: u64);
    fn advance(&mut self, fixed_step: Duration, input: &mut InstrumentSample);
    fn descriptor(&self) -> RepresentationDescriptor;
    fn render_state(&self, interpolation: f32) -> RenderRepresentation;
}

const MAX_PITCH: f32 = 70.0_f32.to_radians();
const MAX_SPEED: f32 = 8.0;
const DAMPING: f32 = 3.5;

#[derive(Debug)]
pub struct InteractivePlateBackend {
    pitch: f32,
    yaw: f32,
    previous_pitch: f32,
    previous_yaw: f32,
    velocity: [f32; 2],
    time_s: f32,
    step_s: f32,
}

impl InteractivePlateBackend {
    #[must_use]
    pub fn new() -> Self {
        Self {
            pitch: 0.0,
            yaw: 0.0,
            previous_pitch: 0.0,
            previous_yaw: 0.0,
            velocity: [0.0; 2],
            time_s: 0.0,
            step_s: 0.0,
        }
    }
}
impl Default for InteractivePlateBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl SimulationBackend for InteractivePlateBackend {
    fn reset(&mut self, _: u64) {
        *self = Self::new();
    }
    fn advance(&mut self, fixed_step: Duration, input: &mut InstrumentSample) {
        self.previous_pitch = self.pitch;
        self.previous_yaw = self.yaw;
        self.step_s = fixed_step.as_secs_f32();
        self.time_s += self.step_s;
        if let Some(pointer) = input.pointer.filter(|p| p.primary_down) {
            let requested = [
                pointer.accumulated_delta[1] * std::f32::consts::PI / self.step_s,
                pointer.accumulated_delta[0] * std::f32::consts::PI / self.step_s,
            ];
            let length = requested[0].hypot(requested[1]);
            let scale = if length > MAX_SPEED {
                MAX_SPEED / length
            } else {
                1.0
            };
            self.velocity = [requested[0] * scale, requested[1] * scale];
        } else {
            let damping = (-DAMPING * self.step_s).exp();
            self.velocity[0] *= damping;
            self.velocity[1] *= damping;
        }
        self.pitch = (self.pitch + self.velocity[0] * self.step_s).clamp(-MAX_PITCH, MAX_PITCH);
        self.yaw = wrap_angle(self.yaw + self.velocity[1] * self.step_s);
    }
    fn descriptor(&self) -> RepresentationDescriptor {
        RepresentationDescriptor::HeightField2D {
            width: 2,
            height: 2,
        }
    }
    fn render_state(&self, interpolation: f32) -> RenderRepresentation {
        let a = interpolation.clamp(0.0, 1.0);
        RenderRepresentation::InteractivePlate(InteractivePlateFrame {
            pitch: self.previous_pitch + (self.pitch - self.previous_pitch) * a,
            yaw: wrap_angle(self.previous_yaw + wrap_angle(self.yaw - self.previous_yaw) * a),
            angular_speed: self.velocity[0].hypot(self.velocity[1]),
            interpolated_time_s: self.time_s + a * self.step_s,
        })
    }
}
fn wrap_angle(value: f32) -> f32 {
    (value + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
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
            pointer: None,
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
    #[test]
    fn plate_is_deterministic_bounded_damped_and_resettable() {
        let mut a = InteractivePlateBackend::new();
        let mut i = input();
        i.pointer = Some(liquid_light_instrument::PointerSample {
            position: [0.5; 2],
            accumulated_delta: [10.0, 10.0],
            primary_down: true,
        });
        a.advance(Duration::from_millis(10), &mut i);
        let RenderRepresentation::InteractivePlate(first) = a.render_state(1.0) else {
            panic!()
        };
        assert!(first.pitch <= MAX_PITCH && first.angular_speed <= MAX_SPEED + f32::EPSILON);
        i.pointer = None;
        a.advance(Duration::from_millis(10), &mut i);
        let RenderRepresentation::InteractivePlate(damped) = a.render_state(1.0) else {
            panic!()
        };
        assert!(damped.angular_speed < first.angular_speed);
        a.reset(1);
        assert_eq!(
            a.render_state(0.0),
            InteractivePlateBackend::new().render_state(0.0)
        );
    }
    #[test]
    fn yaw_wraps_and_interpolation_is_finite() {
        assert!(wrap_angle(std::f32::consts::TAU).abs() < 1e-6);
        let frame = InteractivePlateBackend::new().render_state(0.5);
        let RenderRepresentation::InteractivePlate(frame) = frame else {
            panic!()
        };
        assert!(frame.pitch.is_finite() && frame.yaw.is_finite());
    }
}
