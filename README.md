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
cargo run -p liquid-light-desktop -- --preview plate --max-fps 30
cargo run -p liquid-light-desktop -- --exit-after-frames 5
```

Editable configuration defaults to `assets/`. Override it with `LIQUID_LIGHT_ASSET_ROOT=/path` or `--asset-root /path`. Invalid or missing assets fail before window creation. The default `plate` preview is a deterministic kinematic preview, not a fluid solver, Candidate H result, benchmark, or WP7 conformance result. Hold the primary button and drag right/up to yaw/pitch; release gives bounded damped inertia. Pointer motion without the button is inert. R resets exactly and Escape exits. `--preview analytic` retains the bootstrap regression mode; `--max-fps` accepts 1–240 and defaults to 30.

For a Plasma Wayland session on the ThinkPad, run either command in a ThinkPad terminal (Waypipe transports both frames and ordinary window input inside SSH; there is no input daemon or extra listening port):

```sh
# Direct Ethernet, when 192.168.253.1/30 is active
waypipe ssh emmy@192.168.253.1 'cd /home/emmy/digital-liquid-light-lab-worktrees/interactive-wayland-plate && CARGO_TARGET_DIR=/home/emmy/workspace/digital-liquid-light-lab-build/interactive-wayland-plate cargo run -p liquid-light-desktop -- --preview plate --max-fps 30'

# Tailscale
waypipe ssh emmy@100.117.168.42 'cd /home/emmy/digital-liquid-light-lab-worktrees/interactive-wayland-plate && CARGO_TARGET_DIR=/home/emmy/workspace/digital-liquid-light-lab-build/interactive-wayland-plate cargo run -p liquid-light-desktop -- --preview plate --max-fps 30'
```

## Layout

- `liquid-light-core`: validated configuration, representation descriptors, fixed timing
- `liquid-light-instrument`: portable input samples and actions
- `liquid-light-sim`: narrow backend contract and analytic pipeline proof
- `liquid-light-gpu`: adapter/device/surface ownership
- `liquid-light-render`: WGSL render pipeline
- `liquid-light-desktop`: winit lifecycle and vertical-slice composition

## Direction and status

The intended hardware direction is a single discrete desktop GPU, with portable wgpu limits and a mobile-balanced profile shaping later work. RTX 3090 numbers are reference targets only and are unmeasured here. This branch descends exactly from architecture bootstrap `66e91b4`; paused Candidate H commit `fe48f231`, its Review Q acceptance, unaccepted WP5 work, branches, evidence, and bundle are a separate untouched lineage. The next solver milestone remains a GPU-resident 2D incompressible-fluid slice.

See [architecture](docs/architecture.md), [roadmap](docs/roadmap.md), and [performance protocol](docs/performance.md). Licensing is intentionally undecided; no license is granted by this repository at present.
