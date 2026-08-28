# WP3 `faer` dependency audit

Status: **bounded dependency admitted for WP3 implementation**

Date: 2026-08-28

The exact dependency is `faer = 0.24.4`, with default features disabled and only
`std,linalg` enabled. The crate declares Rust 1.84.0 and MIT licensing; the project
toolchain is Rust 1.97.1. The resolved graph is checked to exclude `rayon`, sparse,
random, and NPY features. Project-owned wrappers must record and require `Par::Seq`;
library success alone is not an admissible solve.

The inspected 0.24.4 API exposes `PartialPivLu::new`, its `L`, `U`, and row-permutation
`P`, plus the project-required solve interface. This is sufficient to recompute the
linear residual, expose permutation/factor/pivot diagnostics, and apply project-owned
failure gates. `nalgebra` is therefore not admitted.

This audit establishes dependency compatibility only. It is not a solver result,
performance measurement, or production approval.
