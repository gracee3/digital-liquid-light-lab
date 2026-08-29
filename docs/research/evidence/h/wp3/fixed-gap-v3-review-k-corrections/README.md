# WP3 fixed-gap final-loop correction capsule

This capsule supersedes `fixed-gap-v2-review-j-corrections` for final WP3 closure. Its
implementation disposition is **pending independent final closure review**. It does not
authorize WP4.

The exact evidence source is `52cff4d285576dd6bff63d8586d685ebaf765084`. Raw
evidence is retained at
`target/h-research/evidence/wp3-fixed-gap/52cff4d285576dd6bff63d8586d685ebaf765084/`.
The calibration card hash is
`ff4e8a45afcf49113521ffbdbcb12cf7a67c5c39b320398b006ee578a015f30c`; its study
hash is `ddb5861f0b8b96cd7988578cb6a53e698df680ee8d96f27c871d512ac584718d`.

The tracked capsule retains the exact calibration study, canonical-suite manifest,
density-matched Test 3 comparison, complete oracle-level Test 15 failure evidence, and
all eight byte-canonical resolved cards. `diagnostics.toml` is a compact summary;
`raw-artifacts.sha256` binds every untracked raw artifact; `artifacts.sha256` binds the
tracked capsule. The finding-by-finding rationale is in the
[Review K correction record](../../../../implementation/h-wp3-review-k-correction-record.md).

Measured values here apply only to the recorded source, toolchain, target, CPU, and
serial reduction policy. They are not universal convergence or production claims. GPU
discovery, desktop execution, moving-gap solves, Test 11, pigment, performance, and WP4+
work did not occur in this correction.
