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
solver or performance result exists yet. [ADR 0006](docs/adr/0006-closed-saturated-thin-gap-cell.md)
selects a closed, saturated, two-liquid, variable-gap apparatus for the first research
backend; it does not select the solver family. The bounded continuum work now consists
of a [common contract](docs/research/mathematics/common-continuum-contract.md),
[Candidate H](docs/research/mathematics/candidate-h-continuum-spec.md),
[Candidate M](docs/research/mathematics/candidate-m-continuum-spec.md), and a
[specialist checklist](docs/research/mathematics/mathematical-review-checklist.md).
H is conditionally specified; M retains an explicit depth-averaging blocker. Production
solver implementation and the discrete-invariant task remain frozen until the stated
continuum prerequisites are resolved.

Canonical planning: [pre-planning dossier](digital-liquid-light-preplanning-dossier.md),
[cross-review synthesis](docs/research/cross-review-synthesis.md),
[apparatus ADR](docs/adr/0006-closed-saturated-thin-gap-cell.md),
[solver bake-off brief](docs/research/solver-bakeoff-brief.md),
[continuum mathematics](docs/research/mathematics/common-continuum-contract.md),
[architecture](docs/architecture.md), [roadmap](docs/roadmap.md), and
[performance protocol](docs/performance.md). Licensing is intentionally undecided; no
license is granted by this repository at present.
