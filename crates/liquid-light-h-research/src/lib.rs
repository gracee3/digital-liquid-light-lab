//! Disposable, serial `f64` Candidate H research residual/Jacobian slice.
#![forbid(unsafe_code)]

pub mod contract;
pub mod jacobian_cpu;
pub mod operators_cpu;
pub mod residual_cpu;

pub use contract::{CertifiedGapIncrement, Grid, ResearchError, RunCard};
pub use jacobian_cpu::{finite_difference_jacobian, verify_directional_derivative};
pub use residual_cpu::{
    assemble_integrated_continuity, evaluate_schedule_r, prepare_fixed_gap_step,
};
