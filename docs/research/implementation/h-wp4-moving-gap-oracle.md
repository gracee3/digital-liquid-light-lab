# Candidate H WP4 moving-gap CPU oracle

Status: **Review M corrections implemented; pending independent correction-closure review**

Date: 2026-08-28

## Scope and authority

This WP4 extension implements the CPU-only moving-gap portion of Schedule R inside
`liquid-light-h-research`. It extends the independently accepted WP3 serial `f64`
dense oracle; it does not change `SimulationBackend`, product crates, renderer/WGSL,
GPU state, Candidate M, or the production-solver decision. Pigment is explicitly
`not-evaluated-wp4-v1`.

The governing specifications remain the discrete state/operator, time-coupling,
invariant/gate, reference-test, run-card/evidence, and work-package documents. The
implemented moving-gap variation and work accounting are project-original research
adaptations, not universal guarantees.

## Frozen implementation contracts

- `h-moving-gap-controls-v2` adds a path-bound moving contract while preserving every
  WP1–WP3 card. A moving card records the analytic temporal profile and cycle interval,
  fixed Test 4 cell-averaged Gaussian lobe geometry, exact spatial-shape bit identity,
  explicit command/compensation cells, rest requirements, sampling rule, raw request,
  dependent-last correction, endpoint identity, envelope controls, potential event,
  GL8 continuation controls, normalization scales, and pigment deferral. Unknown,
  one-step-jump, and distant cell-supported path identities are rejected rather than
  reinterpreted.
- `h-certified-gap-history-v2` evaluates the declared `sin2-rest-to-rest-v1` path and
  Test 4 Gaussian cell averages, derives the interval timing, endpoint derivatives,
  rate extrema, positivity, slope, and pairing predicates, then converts the raw
  cell-average increments to volumes. It constructs the dependent value once, forms
  the endpoint once, and retains raw/admitted path samples and their native bits. It
  never clips, smooths, moves the dependent cell, or reconstructs volume from a rounded
  rate.
- `composite-gl8-panel-doubling-v1` uses the fixed eight standard nodes and positive
  weights on deterministic panels `1,2,4,...`. Every fixed-panel nonlinear solve is
  atomic. The refined state evaluates both panel counts on that same line state and
  separately compares state change, both derivative arrays, signed chain defect, and
  chain-defect change.
- `h-moving-schedule-r-residual-v1` holds the post-event potential fixed at every
  nonlinear/FD/quadrature evaluation. It evaluates the finite-dimensional `mu` and
  `chi_b` variations at the same GL8 nodes. Its AVF line consumes the immutable
  certified `delta_b`, not an endpoint re-subtraction. One opaque, project-owned
  integrated-face-volume object forms each interior `dt*A_f*F_f` once, stores positive
  exact zero on exterior faces, and scatters the stored value with opposite signs.
- `h-moving-work-budget-v1` reports direct endpoint energy, chemical and gap-conjugate
  increments, signed chain defect, Darcy and phase dissipation, force and source work,
  direct `sum((chi_b-p)*DeltaV)`, and separate raw and defect-corrected budgets. The
  potential jump is the separate preceding
  `h-between-state-potential-event-v1` ledger entry. The gap-chain term consumes the
  same certified `delta_b` as the AVF path. `h-moving-work-normalization-v1` retains
  physical values while gating normalized chain absolute/change, potential-event
  identity, and final defect-corrected budget values using serialized positive
  energy/time references and frozen thresholds.
- `h-moving-gap-oracle-v1` retains the WP3 dense envelope (`nx<=16`, `ny<=16`,
  `N<=256`), serial `faer-Par-Seq` Newton/linear evidence, and no-commit-on-failure
  semantics. A nonempty evidence receipt is required before a checkpoint is exposed.

## Preregistered canonical controls

The tracked `wp4-canonical-moving.toml` card freezes the small `2x1` uniform-phase
press/lift case before canonical evidence. It binds the first half of a duration-`0.2`
`sin2-rest-to-rest-v1` cycle to the deterministic Test 4 two-Gaussian cell-average
shape, with a signed amplitude of `-0.01`, exact rest endpoints, and the declared
command/compensation cells. Its requested gap increments are `[-0.01,0.01]`, `dt=0.1`,
minimum gap `0.9`, maximum amplitude `0.02`, maximum face slope `0.05`, maximum rate
`0.16`, and maximum dependent correction `1e-15` in both reported norms. The declared
shallow/slope/inertia eligibility values are bounded by the serialized conservative
`0.1` envelope. Panel continuation is capped at eight; state, derivative, normalized
chain, normalized chain-change, potential-event, and normalized corrected-budget
thresholds are serialized in the same card. These are bounded research controls, not
universal H-regime limits.

## Test and evidence obligations

The WP4 tests independently cover GL8 symmetry, positivity, total weight, and polynomial
exactness through degree 15; exact raw/dependent/endpoint/path provenance; smooth
rest-to-rest forward/reverse continuity; one-step-jump and three-cell distant-support
rejection; the HDA-003 native bits and prohibited divided-rate witnesses through the
production integrated-face object at both awkward time steps; single-object shared-face
continuity; immutable certified-increment AVF/chain use; normalized-gate scale
invariance; fixed-gap analytic reduction without quadrature; constant-phase moving
algebra; direct gap-work sign and budget closure; potential-event ordering and
density-matched null; nonzero source/force/gap ledger separation; panel doubling and a
stricter cap failure; signed chain-defect convention; a separately derived three-cell
nonuniform finite-difference energy anchor for cellwise `mu` and `chi_b`; deterministic
replay; rapid, sharp, material-global-volume, positive-floor, nonfinite, FD, and
evidence-write failures; and unchanged old state with no checkpoint after any failure.

The production divide/remultiply continuity mutation, endpoint-re-subtraction
AVF/chain mutation, and essential `I*`-sign mutation each fail their targeted committed
test and were exactly reverted. The finding-by-finding status is recorded in the
[Review M correction record](h-wp4-review-m-correction-record.md).

Canonical evidence must be generated at the frozen implementation source SHA beneath
`target/h-research/evidence/wp4-moving-gap/<sha>/`, hashed there, and copied only as a
small tracked decision capsule. No result is accepted until an independent one-file
review reaches the exact WP4 gate conclusion.

## Evidence-encoder correction before canonical execution

The first generator attempt at source `503438749fd2b48a9479cee2a2925914bb08d4e2`
stopped while serializing native bit evidence: the inherited TOML-value-backed JSON
encoder cannot represent `u64` values above `i64::MAX`. It produced no promoted
capsule or decision. The correction replaces that adapter with exactly
`serde_json=1.0.145`, retaining full unsigned integers and deterministic Serde field
order. This dependency is evidence serialization only; it is not in the residual,
quadrature, Newton, or dense-linear numerical path. Canonical evidence must use the
superseding correction SHA and record this failed attempt rather than relabeling it.
