# Digital Liquid Light Lab

An experimental Rust/WGSL laboratory for interactive, instrument-driven liquid-light systems. The bootstrap is an architecture and GPU-presentation proof: it does **not** contain a fluid solver, calibrated material model, or benchmark result.

## Vision and boundaries

The project aims to make expressive liquid simulation respond continuously to desktop and mobile instruments while keeping evolving simulation fields on one GPU. Typed input samples feed a fixed-step simulation boundary; render representations cross into an independent renderer; the window host owns lifecycle only.

```mermaid
flowchart LR
  I[Instrument sources] --> S[Fixed-step SimulationBackend]
  S --> R[Render representation]
  R --> V[Independent renderer]
  V --> G[wgpu surface / window]
  A[Validated TOML assets] --> S
  A --> V
```

## Run

Rust `1.97.1` is selected by `rust-toolchain.toml`.

```sh
just validate
just doctor
cargo run -p liquid-light-desktop
cargo run -p liquid-light-desktop -- --exit-after-frames 5
```

Editable configuration defaults to `assets/`. Override it with `LIQUID_LIGHT_ASSET_ROOT=/path` or `--asset-root /path`. Invalid or missing assets fail before window creation. Controls: WASD/arrows tilt the plate, Space emits one disturbance (key repeat is ignored), R deterministically resets, and Escape exits.

## Layout

- `liquid-light-core`: validated configuration, representation descriptors, fixed timing
- `liquid-light-instrument`: portable input samples and actions
- `liquid-light-sim`: narrow backend contract and analytic pipeline proof
- `liquid-light-gpu`: adapter/device/surface ownership
- `liquid-light-render`: WGSL render pipeline
- `liquid-light-desktop`: winit lifecycle and vertical-slice composition

## Direction and status

The intended hardware direction is one desktop GPU with portable `wgpu` limits. No
production solver or performance result exists yet. [ADR 0006](docs/adr/0006-closed-saturated-thin-gap-cell.md)
selects a closed, saturated, two-liquid, variable-gap apparatus for the first research
backend; it does not select the solver family. The bounded continuum work consists of a
[common contract](docs/research/mathematics/common-continuum-contract.md),
[Candidate H](docs/research/mathematics/candidate-h-continuum-spec.md),
[Candidate M](docs/research/mathematics/candidate-m-continuum-spec.md), a
[specialist checklist](docs/research/mathematics/mathematical-review-checklist.md), and
the independent [H readiness audit](docs/research/mathematics/review-h-continuum-readiness.md).
The audit records H1: H may proceed to a discrete-invariant specification under its
narrowed formal work and smooth shallow/slow gap claims. M retains an explicit
depth-averaging blocker.

[ADR 0007](docs/adr/0007-sequence-candidate-h-research-backend.md) and the
[H-first gate](docs/research/h-first-research-backend-gate.md) sequence a disposable H
research backend. The discrete packet now fixes its
[state and operators](docs/research/numerics/h-discrete-state-and-operators.md),
[time coupling](docs/research/numerics/h-time-coupling-and-solves.md),
[invariants and gates](docs/research/numerics/h-discrete-invariants-and-gates.md), and
[reference tests](docs/research/numerics/h-reference-test-specification.md). Its
[independent numerical audit](docs/research/reviews/review-c-h-discrete-numerics.md)
required six bounded corrections. The targeted
[closure review](docs/research/reviews/review-d-h-discrete-correction-closure.md) closed
five and identified one remaining integrated-assembly correction. The final targeted
[HDA-003 review](docs/research/reviews/review-e-hda003-integrated-continuity-closure.md)
closed that correction and confirmed that all required discrete-specification
corrections are closed. The corrected
[readiness review](docs/research/numerics/h-discrete-readiness-review.md) and
[correction record](docs/research/numerics/h-discrete-audit-correction-record.md) are
now followed by the bounded
[disposable implementation plan](docs/research/implementation/h-disposable-implementation-plan.md)
and its research-boundary [ADR 0008](docs/adr/0008-candidate-h-research-implementation-boundaries.md).
[Review F](docs/research/reviews/review-f-h-disposable-implementation-plan.md) required
eight bounded plan corrections. Their
[correction record](docs/research/implementation/h-plan-audit-correction-record.md)
maps the incorporated text while retaining the review's independent authorship.

Candidate H WP1–WP4 is implemented and independently accepted for bounded research
progression at the remotely verified WP4 gate
`5960b5e2643d2f2886de274ea32b98c32039128b`. The result is a serial `f64`, dense,
fixed- and moving-gap CPU research oracle within `nx<=16`, `ny<=16`, and `N<=256`.
It is not manufactured-convergence evidence, a benchmark, GPU backend, production
solver selection, or universal regime claim. See the WP4
[implementation record](docs/research/implementation/h-wp4-moving-gap-oracle.md),
[Review M](docs/research/reviews/review-m-h-wp4-moving-gap-oracle.md),
[final closure](docs/research/reviews/review-n-h-wp4-review-m-correction-closure.md),
[superseding evidence capsule](docs/research/evidence/h/wp4/moving-gap-v2-review-m-corrections/README.md),
[correction record](docs/research/implementation/h-wp4-review-m-correction-record.md),
and [campaign ledger](docs/research/implementation/h-cpu-oracle-campaign-ledger.md).

Only bounded WP5 continuum-generator, independence, and scale-gate research may proceed
next. Above-envelope dense solves, sparse-path additions, GPU work, renderer migration,
numerical or performance claims, visual scoring, H/M comparison, and production-solver
selection remain unauthorized. The H/M
comparison protocol remains deferred while M is not continuum-ready; production
implementation remains frozen pending later numerical, optical/performer, and
production-ADR gates.

Canonical planning: [pre-planning dossier](digital-liquid-light-preplanning-dossier.md),
[cross-review synthesis](docs/research/cross-review-synthesis.md),
[apparatus ADR](docs/adr/0006-closed-saturated-thin-gap-cell.md),
[H sequencing ADR](docs/adr/0007-sequence-candidate-h-research-backend.md),
[H continuum audit](docs/research/mathematics/review-h-continuum-readiness.md),
[H research gate](docs/research/h-first-research-backend-gate.md),
[H discrete readiness](docs/research/numerics/h-discrete-readiness-review.md),
[H disposable implementation plan](docs/research/implementation/h-disposable-implementation-plan.md),
[H implementation-plan Review F](docs/research/reviews/review-f-h-disposable-implementation-plan.md),
[H plan-audit correction record](docs/research/implementation/h-plan-audit-correction-record.md),
[H implementation-boundary ADR](docs/adr/0008-candidate-h-research-implementation-boundaries.md),
[solver bake-off brief](docs/research/solver-bakeoff-brief.md),
[continuum mathematics](docs/research/mathematics/common-continuum-contract.md),
[architecture](docs/architecture.md), [roadmap](docs/roadmap.md), and
[performance protocol](docs/performance.md). Licensing is intentionally undecided; no
license is granted by this repository at present.
