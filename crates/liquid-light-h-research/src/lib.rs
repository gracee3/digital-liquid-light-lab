//! Disposable, serial `f64` Candidate H research residual/Jacobian slice.
#![forbid(unsafe_code)]
// The compact disposable research API preserves equation-shaped signatures and exact
// representability comparisons. Its implementation record documents all failure modes.
#![allow(
    clippy::cast_precision_loss,
    clippy::float_cmp,
    clippy::if_not_else,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    clippy::needless_range_loop,
    clippy::similar_names,
    clippy::struct_excessive_bools,
    clippy::too_many_arguments,
    clippy::too_many_lines
)]

pub mod calibration_cpu;
pub mod canonical_cpu;
pub mod contract;
pub mod evidence_cpu;
pub mod gap_cpu;
pub mod jacobian_cpu;
pub mod linear_cpu;
pub mod moving_oracle_cpu;
pub mod moving_residual_cpu;
pub mod newton_cpu;
pub mod operators_cpu;
pub mod oracle_cpu;
pub mod quadrature_cpu;
pub mod residual_cpu;
pub mod work_budget_cpu;

pub use contract::{CertifiedGapIncrement, Grid, ResearchError, ResolvedRunCard, RunCard};
pub use gap_cpu::{AdmittedGapHistory, compile_gap_history};
pub use jacobian_cpu::{
    controls_from_card, finite_difference_jacobian, finite_difference_schedule_r_from_card,
    verify_directional_derivative,
};
pub use residual_cpu::{
    assemble_integrated_continuity, evaluate_schedule_r, prepare_fixed_gap_step_diagnostic,
    prepare_fixed_gap_step_from_card,
};
