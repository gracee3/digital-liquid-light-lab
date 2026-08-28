# Disposable Candidate H Implementation Plan

Status: **Review F bounded corrections incorporated; targeted closure verification
pending.** Implementation not authorized.

Date: 2026-08-28

Baseline: `c283fca9723bb86377c8852d0d6029616a8fd02b`

## 1. Decision and authority

[Review E](../reviews/review-e-hda003-integrated-continuity-closure.md) closes
HDA-003 and confirms that all six required discrete-specification corrections are
closed. That finding authorizes this implementation **plan**. It does not authorize
implementation. The governing mathematics remains the five-document
[discrete packet](../numerics/h-discrete-readiness-review.md), including its exact
`3N + 1` Schedule R residual, certified integrated-volume continuity, failure
semantics, and numerical gates.

[Review F](../reviews/review-f-h-disposable-implementation-plan.md) found eight bounded
required corrections. They are incorporated and mapped in the
[plan-audit correction record](h-plan-audit-correction-record.md), but Review F is not
closed by the authors of this packet. A targeted independent closure review is pending.

The planned outcome is one disposable, low-resolution Candidate H research backend
for the existing native Linux desktop application. The research tools comprise a
serial `f64` CPU oracle and a portable WGSL `f32` GPU path. They share only the
declarative semantics listed in section 4.1. Their numerical implementations are
separately authored and must not share or generate executable operator, residual, or
reduction logic.

This plan does not modify the continuum or discrete contract; select H for production;
select a production solver; authorize Rust, WGSL, or manifest work; make a performance
claim; or begin optical, performer, or H/M evaluation.

## 2. Product boundary

Exactly one product host is in scope: the existing native Linux desktop application.
The implementation must retain one adapter, one device, one queue, and one GPU. The
existing Intel Iris Xe/Vulkan route is the development and basic-validation floor.
Later measurements on one RTX adapter may be proposed by a separately authorized
measurement task, but this plan neither assumes nor predicts them.

The CPU oracle and headless research harness are development instruments within the
workspace, not additional shipped applications. Android, iOS, browsers, dual-GPU or
distributed execution, Candidate M, full 3D, and production-quality optical rendering
are excluded.

## 3. Repository inventory at the planning baseline

### 3.1 Workspace and dependency graph

The baseline is a six-member Rust 2024 workspace pinned to Rust `1.97.1`:

| Member | Current role | Direct internal dependencies | Candidate H mapping |
| --- | --- | --- | --- |
| `liquid-light-core` | Strict TOML loading, validated material/quality/scene data, representation descriptors, fixed-step clock | None | Retain generic product configuration. Do not put Schedule R state here. |
| `liquid-light-instrument` | Portable samples, controls, and one-shot actions | None | Existing performer input remains outside the first H slice. A later host adapter converts an accepted control sample to a prescribed run-card event. |
| `liquid-light-sim` | `SimulationBackend`, analytic preview, renderer-facing representation | `core`, `instrument` | Retain the backend boundary; later add only backend-neutral accepted/failed-step and read-only representation concepts needed by H. |
| `liquid-light-gpu` | Surface-bound `wgpu` instance, adapter, device, queue, capabilities, window, and surface configuration | None | Retain the actual Stage 0 desktop context. It must not acquire H equations or solver buffers; the removable WP7--WP8 headless host is a distinct research-only module. |
| `liquid-light-render` | Analytic-preview WGSL render pipeline | `gpu`, `sim` | Later change command encoding and add read-only scientific views only in the desktop-integration package. It must not see mutable H state. |
| `liquid-light-desktop` | `winit` lifecycle, asset composition, input sampling, fixed-step scheduling, rendering, presentation | all five libraries | Remains the only product host and eventual owner of frame submission. It does not own H solver internals. |

The present graph has no numerical linear-algebra dependency. Workspace dependencies
are pinned: `wgpu 30.0.1`, `winit 0.30.12`, `naga 30.0.1`, `serde 1.0.229`,
`toml 1.1.4`, `thiserror 2.0.20`, `bytemuck 1.25.2`, `pollster 1.0.1`,
`tracing 0.1.44`, and `tracing-subscriber 0.3.23`. `wgpu` currently uses its default
features (`dx12`, `gles`, `metal`, `parking_lot`, `std`, `vulkan`, `web`, `webgpu`, and
`wgsl` in the resolved feature graph); the runtime device request asks for
`Features::empty()` and uses adapter-resolved downlevel limits. No manifest or lockfile
change is part of this plan.

One later, private workspace member is sufficient:

```text
crates/liquid-light-h-research/
  shared semantic contract
  CPU oracle and headless tests
  GPU conformance and research backend modules, added only at their gates
```

Creating separate `h-contract`, `h-oracle`, and `h-gpu` crates is rejected for the
disposable phase. One removable research crate provides a clear quarantine without
turning every experimental seam into a durable public API. Generic lifecycle types
belong in `liquid-light-sim` only when the desktop integration actually needs them.

### 3.2 Existing contracts and ownership

At the baseline, `SimulationBackend` supplies deterministic reset, fixed-duration
advance with an `InstrumentSample`, a representation descriptor, and a
`RenderRepresentation`. Its only implementation is `AnalyticPreviewBackend`; that
preview is a pipeline proof, not a fluid solver or benchmark. The H backend must remain
behind this boundary, although a research-only step interface may sit below the trait
to expose explicit accepted/failed Schedule R results.

The current `advance` method returns no outcome and receives no command encoder, so it
cannot express the required GPU attempt honestly. WP10 must review a backend-neutral
semantic split (syntax deliberately not frozen here):

```text
prepare_step(fixed_dt, instrument_snapshot)
    -> opaque PreparedBackendStep | preparation FailedStep
perform_or_encode(prepared_step, host_encoder_if_gpu)
    -> PendingStepId | immediate CPU outcome
collect_outcome(PendingStepId)
    -> Accepted { accepted_state_id } | Failed { prior_state_id, reason_id }
render_state(accepted_state_id, interpolation)
    -> GPU-object-free RenderRepresentation
```

The desktop orchestrates preparation; the H-owned control adapter is the only code that
turns an input snapshot into an H run-card step, so H fields do not leak into generic
product crates. The analytic preview can implement preparation/acceptance trivially.
Exact Rust trait shape, lifetimes, and asynchronous token handling are WP10 API-review
decisions, but an unobservable `advance -> ()` is not an acceptable H integration.

The exact Stage 0 command path is not the desired later topology:

```text
desktop Running owns GpuContext
  -> GpuContext::new(window) creates Instance and Surface,
     requests Adapter/Device/Queue, configures Surface
  -> Renderer::new uses Device to create shader, initialized uniform buffer,
     bind-group resources, and render pipeline
  -> each frame desktop acquires SurfaceTexture and creates its view
  -> Renderer::render calls Queue::write_buffer for the preview uniform
  -> Renderer::render creates CommandEncoder, records the render pass,
     finishes, and calls Queue::submit
  -> desktop calls Queue::present on the SurfaceTexture
  -> resize/reconfigure is performed by GpuContext through Surface::configure
```

There is no Stage 0 diagnostic-copy, mapping, or polling path. Thus
`liquid-light-gpu::GpuContext` currently owns the instance, surface, adapter, device,
queue, surface configuration, and window; the desktop owns the aggregate composition,
surface acquisition, and presentation schedule; and the renderer currently owns the
per-frame queue upload, encoder creation, recording, finish, and submission. WP10 must
deliberately move **all** normal-frame queue/encoder/submission authority—including the
current `Queue::write_buffer`—to the desktop. This future state is not described as
implemented at this baseline.

The renderer already consumes a GPU-object-free `RenderRepresentation` and never
samples input or advances simulation. Candidate H will preserve the semantic boundary
and the GPU-object-free representation: it carries accepted-state, field, and derived-
view identity, not a `wgpu` handle. At integration time the desktop brokers the matching
borrowed read-only texture view separately, as it already brokers the surface target.
Renderer access to mutable solver buffers is forbidden.

WP7 and WP8 do not depend on this migration. Their surface-free research harness lives
inside the removable H research crate and owns a separate research-only instance,
adapter, device, queue, encoder/submission, polling, mapping, and readback lifecycle.
It has no window, surface, renderer, desktop, or presentation dependency and supplies
borrowed resources/encoders to H numerical modules. Its submissions are bounded
diagnostic research exceptions and establish no desktop frame design.

### 3.3 Schemas, data, tests, and validation

`liquid-light-core` currently validates TOML material, quality-profile, and scene
schemas. Materials and quality numerics use `f32`; quality profiles include 2D/3D
dimensions, a fixed rate, catch-up cap, an `F16`/`F32` precision enum, pressure-iteration
count, optical steps, and particle limit. A scene names one material and quality
profile, a deterministic seed, and a `Grid2D`, height-field, volume-field, or particle-
grid representation descriptor. Materials carry density, viscosity, optical, thermal,
phase, and artistic sections. Those are product bootstrap assets, not a Schedule R run
card. Candidate H therefore receives a separate versioned research run card rather
than silently widening these schemas.

The baseline asset directory also contains mobile-named and experimental-3D quality
profiles. They are inventory facts only: this plan does not load, extend, validate as H
targets, or remove them. Candidate H's sole product target remains the native Linux
desktop in a 2D thin-gap domain.

Repository data consists of reviewed TOML under `assets/`; shader source is embedded
from the render crate. The desktop resolves the asset root from its standard `assets/`
location or the explicit `LIQUID_LIGHT_ASSET_ROOT`/`--asset-root` override; strict
deserialization and semantic validation fail before window creation. No binary state or
numerical evidence format exists. Tests are inline Rust unit tests plus a desktop
asset-validation test and shader-parse test. There is no external numerical-fixture
framework or validation script beyond `justfile`. The canonical gate runs formatting,
workspace check, workspace tests, and Clippy with warnings denied. The planning
worktree began with a clean index and no tracked or untracked changes.

## 4. Four-layer implementation architecture

### 4.1 Shared research contract

The shared contract defines meanings, not memory layout. It is specified in
[the run-card and evidence contract](h-run-card-and-evidence-contract.md) and includes:

- uniform Cartesian geometry, cell and face index identities, orientation signs,
  closed-face identity, units, and authoritative deterministic traversal orders;
- Schedule R meanings for prescribed old state, certified gap increment, unknown
  vector, derived phase/coefficient fields, one total face flux, residual components,
  and accepted versus rejected state;
- material parameters, fixed-within-step potentials, source events, prescribed gap
  history, quadrature controls, solver controls, and reduction-tree identifiers;
- normalized diagnostics, raw and defect-corrected energy/work accounting, invariant
  gates, test identity, evidence provenance, and the mandatory tracked decision capsule
  required before untracked raw evidence can support a gate or claim; and
- explicit `AcceptedState` or reason-coded `FailedStep`, with no partially committed
  state.

Conceptual, intentionally non-compilable interface:

```text
ResearchStepContract::prepare(old_state, run_card_step)
    -> AdmissiblePreparedStep | PreparationFailure

HStepEngine::attempt(prepared_step)
    -> AcceptedState { state, diagnostics, evidence }
     | FailedStep { old_state_unchanged, reason, diagnostics, evidence }

HDiagnosticRepresentation::derive(accepted_state, requested_fields)
    -> GPU-object-free descriptor + host-brokered derived-view identity
```

CPU and GPU implementations must consume the same reviewed fixture and emit the same
diagnostic vocabulary. Bitwise equality between `f64` and `f32` is neither required nor
expected; each result records backend, precision, and reduction identity.

#### Mandatory numerical-independence boundary

The permissible shared layer is deliberately non-executable numerical metadata:

- units, field names, and domain terminology;
- run-card and evidence schemas;
- grid dimensions, canonical cell/face indexing, orientation, and reduction-tree
  descriptions;
- plain data-transfer structures, canonical input traces, and fixture inputs; and
- diagnostic names plus accepted/failed result schemas.

The CPU and GPU paths **must not** call, include, generate, macro-expand, translate, or
otherwise derive from one shared executable implementation of interpolation,
gradients, divergence, coefficients, fluxes, quadrature, energy terms, Schedule R
residuals, or reductions. A single Rust source translated to WGSL, a macro that emits
both paths, and expected values produced by the routine under test are all prohibited.
The two numerical paths are separately authored from the written discrete
specification and receive a dependency/call-graph independence review before any GPU
conformance claim.

CPU/GPU agreement is only one observation. Where practical, each comparison also uses
a third anchor whose expected value is independent of both implementations:
hand-computable microgrids, analytic constant/rest states, conservation or paired-face
cancellation identities, the independent continuum manufactured solution, or the
HDA-003 integrated-continuity regressions. Every generated fixture records whether its
expected value came from an analytic formula, a hand calculation, an independently
reviewed generator, or another named source. Agreement without that provenance cannot
establish correctness.

### 4.2 Deterministic CPU reference oracle

The [oracle plan](h-reference-oracle-plan.md) selects a serial `f64` residual oracle
with a project-owned damped-Newton root driver, dense finite-difference Jacobian, and
partial-pivoting dense direct solve for its bounded small-grid envelope. The first
slice stops at residual and Jacobian verification; a complete Newton solve belongs to
the next package. WP1 and WP2 use a project-owned row-major dense array and add no
linear-algebra dependency; `faer` is first eligible for review when WP3 actually needs
factorization.

The oracle is authoritative for semantic and algebraic comparison only within a named
run card. It is not a performance backend, does not implement the shipped simulator,
does not own a GPU, and may not become a desktop fallback on GPU failure. Reference
accepted states are evidence artifacts, not production truth independent of the
approved discrete contract.

### 4.3 GPU conformance and research backend

The [GPU plan](h-gpu-conformance-and-solver-plan.md) first isolates tiny-fixture kernels
for every operator, flux, energy term, quadrature, residual component, reduction, and
diagnostic packing step. Bounded, explicitly requested readback compares each kernel
with the CPU oracle before any GPU nonlinear solver exists.

WP7--WP8 use a planned surface-free host module inside
`liquid-light-h-research`. That headless research harness owns its research-only
instance, adapter, device, queue, encoder creation, submission, polling, mapping, and
bounded readback; consumes versioned run cards; and emits the common evidence schema.
It has no window, presentation surface, renderer, desktop, or shipped-product role.
The separately authored H numerical modules own solver buffers/pipelines and record
into harness-provided encoders. The entire harness is removable with the H crate, and
its research submissions do not settle normal desktop submission architecture.

Portable GPU arithmetic is WGSL `f32`; optional native Vulkan/SPIR-V `f64` is neither
required nor planned. The nonlinear architecture is deliberately left behind a solver
spike gate. The bounded initial hypothesis is a headless CPU-controlled damped-Newton
outer loop with GPU residual/Jacobian experiments on tiny grids, because it exposes
iteration ordering and failures. It is a diagnostic spike, not the selected backend
schedule and not normal-frame architecture. WP8 must compare this against fixed-count
GPU-resident, matrix-free Newton--Krylov, Picard/defect-correction, preconditioned, and
bordered-block strategies before WP9 may select one research solver.

### 4.4 Desktop diagnostic integration

The eventual normal-frame sequence is:

1. the desktop samples controls;
2. a host adapter produces a proposed gap/potential/source event and constructs an
   admissible run-card step, including certified stored `Delta V`;
3. the desktop asks the H backend to encode or perform one attempt;
4. the attempt produces a device- or CPU-resident accepted/failure record; acceptance
   selects a new accepted-state slot and failure retains the previous slot;
5. the backend derives requested scientific/render views from the selected accepted
   slot into host-brokered presentation targets;
6. the renderer records rendering without simulation mutation;
7. the desktop finishes, submits, and presents; it then collects the explicit outcome
   asynchronously and records any separately requested diagnostic readback.

The planned GPU ownership table is normative:

| Component | Ownership |
| --- | --- |
| Desktop host | Adapter, device, queue, surface, frame scheduling, normal-frame command encoder, submission, and presentation |
| H GPU backend | Mutable solver buffers, compute pipelines, bind groups, iteration state, accepted-state swap/commit |
| Renderer | Render pipelines plus derived presentation textures/views; the render pass receives only their read side and GPU-object-free accepted-state metadata |
| Diagnostics | Explicitly requested reductions and bounded staging/readback resources with reason and evidence identity |
| CPU oracle | CPU memory only; no GPU object, queue, surface, or renderer role |

That table describes the future integrated desktop path. Reaching it is a WP10
migration with the following complete ownership assignment:

| Operation | Stage 0 owner | Future WP10 owner and rule |
| --- | --- | --- |
| Adapter/device/queue acquisition | `GpuContext::new(window)` in the GPU crate, constructed by desktop | Desktop host owns and retains the sole integrated instance/adapter/device/queue context. |
| Surface creation/configuration and frame acquisition | `GpuContext`, with desktop calling acquisition | Desktop host owns surface creation/configuration, frame acquisition, and surface-error policy. |
| Resource/pipeline creation | Renderer uses `Device`; no H resources exist | Renderer and H create only their own pipelines/resources during host-invoked initialization with a borrowed `Device`; neither retains or submits through a `Queue`. |
| Initialization data | Renderer uses `create_buffer_init` while constructing its uniform | Device-only initialized creation may remain inside host-invoked resource construction. Any operation requiring a queue or encoded copy is returned as an initialization-upload request and executed/encoded by the desktop before first use. |
| Per-frame uploads | Renderer calls `Queue::write_buffer` | Renderer prepares immutable uniform/upload payloads and destination identity; desktop validates and performs every queue write in a host upload phase before encoding/submission. H uses the same host-scheduled rule for any prescribed-data upload. |
| Resize/reconfiguration | `GpuContext::resize/reconfigure` configures the surface | Desktop reconfigures the surface and sends GPU-object-free size/format metadata to resource owners; renderer/H may recreate their own resources from a borrowed `Device` but cannot configure the surface or submit. |
| Encoder creation | Renderer | Desktop creates the one normal-frame encoder. |
| Simulation and diagnostic-view encoding | No H path | H records simulation and accepted-state derive/copy work into the host-provided encoder; explicit integrated diagnostics are host-scheduled. |
| Rendering | Renderer records its pass | Renderer records only into the host-provided encoder using derived accepted-state views and GPU-object-free metadata. |
| Finish and queue submission | Renderer | Desktop finishes and makes the sole normal-frame submission. |
| Presentation | Desktop through `GpuContext` | Desktop presents after submission. |
| Diagnostic copies, map, and poll | No Stage 0 path | Desktop owns explicit integrated diagnostic scheduling/polling; it is never routine rendering. The separate WP7--WP8 harness owns only its isolated research diagnostics. |

No renderer method in the future path receives input events, a mutable backend, mutable
H buffers, a retained queue, or submission authority. A renderer cannot advance or
commit simulation. The desktop brokers only read-only views derived from an accepted
state plus GPU-object-free state/field metadata. Initialization and per-frame upload
requests are explicit in command ordering, so no undocumented renderer-owned queue path
survives.

Normal operation uses one host-created command encoder and one submission per frame.
The disposable headless solver spike may perform multiple submissions, poll/wait, and
read back bounded tiny-grid diagnostics when an evidence request says why. That
exception is isolated from `SimulationBackend` frame execution, is prohibited from
becoming a production frame loop, and requires a later ADR to survive the research
phase.

If WP8 finds that only a CPU-controlled multi-submit solver is viable, WP10 may expose
it solely as an explicitly entered, paused diagnostic session: finish the research
attempt outside the normal frame, publish one accepted state or failure, then resume
ordinary presentation. It may not masquerade as the one-submission frame target. A
normal per-frame H path remains blocked until a device-resident termination/commit path
meets the same residual and failure contract.

## 5. Storage representation decision

The plan accepts solver-native storage buffers plus explicitly derived render/export
textures.

| Criterion | Storage buffers | Storage textures | Disposition |
| --- | --- | --- | --- |
| Cell and x/y-face indexing | Direct one-dimensional indexing and distinct face arrays | Natural 2D sampling, but separate face grids and padding still require conventions | Buffers keep the finite-volume topology explicit. |
| Shared-face identity | One indexed value can be consumed by both adjacent cells | Possible, but sampling coordinates and format semantics add an avoidable translation | Buffers are authoritative. |
| Sparse/matrix-free operations | Natural vectors, block packing, gathers, and reductions | Awkward for Krylov/block work and scalar gauge state | Buffers are preferred. |
| Reductions | Direct workgroup reduction inputs | Usually requires texture loads followed by buffers anyway | Buffers are preferred. |
| Renderer sampling | Requires a derive/copy pass | Natural | Derive read-only textures only after acceptance. |
| Portability | Core `wgpu` storage-buffer path, subject to validated adapter limits | Format/storage-access support varies | The Iris Xe admission probe validates sizes and limits before allocation. |
| Future export | Explicit pack/readback path | Convenient image export | Export remains an explicit derived product, never a reason to expose mutable state. |

No final buffer layout, alignment scheme, texture format, or precision beyond the CPU
`f64` and portable GPU `f32` baselines is selected here. A renderer must never bind the
mutable solver state. A derive pass runs only from an accepted state and produces a
presentation texture/view with an accepted-state identifier. The
`RenderRepresentation` remains GPU-object-free metadata; the desktop validates and
brokers the corresponding borrowed view.

## 6. Diagnostic visualization boundary

Later scientific views may show gap, phase fraction, conservative phase amount,
chemical potential, pressure after the declared gauge removal, face flux or flux
magnitude, continuity residual, inventory drift, free energy/dissipation, moving-gap
work, quadrature chain defect, gauge multiplier, and nonlinear convergence/failure.
Every view is labeled with field units, state/step identity, backend, precision, and
whether it is a raw field or a reduction.

These views are debugging evidence. They are not intended artistic visuals and must not
be scored against the visual-reference manifest. Caustics, pigment color, production
optics, and final liquid appearance remain blocked until Candidate H passes its
numerical gates. No visual output can waive a failed invariant.

## 7. Smallest first implementation slice

The smallest independently reviewable slice combines WP1 with only the operator and
residual-verification part of WP2:

- one private, removable H research crate;
- versioned grid, run-card, diagnostic, accepted/failed result, and reduction-tree
  meanings;
- serial `f64` cell/face operators and exact stored-volume certification;
- fixed-gap Schedule R residual evaluation, including the `3N + 1` packing and gauge;
- tiny deterministic fixtures and exact identity tests;
- finite-difference Jacobian construction and directional/Jacobian checks; and
- evidence serialization under an untracked build-output directory.

It contains no complete Newton step, renderer or desktop change, GPU kernel, pigment,
performer input, optics, or visual claim. Stopping before Newton separates “is the
approved residual implemented?” from “can one particular nonlinear driver solve it?”
and lets the entire slice be removed by deleting one research crate plus its one
workspace-member entry. It also adds neither `faer` nor `nalgebra`, changes no manifest
for factorization, and performs no linear solve. A complete damped Newton attempt
starts only after independent review accepts the residual/Jacobian evidence.

## 8. Gates, risks, and non-authorizations

The bounded package sequence is defined in
[work packages and gates](h-work-packages-and-gates.md). Key unresolved risks are:

- a dense small-grid oracle may expose residual correctness but not scale to the
  manufactured/refinement suite; the scale transition is an explicit gate, not a
  reason to weaken the suite;
- finite-difference Jacobians can be noisy near coefficient-domain boundaries; stencil
  choice and domain rejection must be recorded;
- `f32` GPU reductions and moving-gap quadrature need empirical thresholds calibrated
  from refinement and oracle evidence, not universal constants;
- the GPU nonlinear solver, preconditioner, and bordered-block strategy remain a WP8
  research choice;
- CPU-controlled GPU iterations conflict with normal one-submission frames and are
  allowed only in the isolated headless spike;
- optional pigment requires the fixed-support carrier contract and remains deferred;
  and
- the repository grants no license, so any future dependency addition requires its own
  license and distribution review even when the dependency's upstream license is
  permissive.

Candidate M, the apparatus, continuum/discrete equations, production solver, GPU
format, optics, and product target cannot be changed to work around these risks.

Review F's HPA-013 remains an open empirical `RISK`: WP3--WP5 must gather dense-Newton,
moving-gap conditioning, and admission evidence; WP7--WP9 must gather portable `f32`
conformance and GPU-solver/preconditioner evidence; and WP12 must retain the resulting
pass/fail disposition. Documenting those gates does not resolve the risk, and no visual
result may substitute for their evidence.

## 9. Planning disposition

The Review F bounded corrections are incorporated and ready only for targeted
independent closure verification. This document does not perform that review or claim
that Review F is closed.

This status authorizes review of the corrected plan only. It does not authorize
Candidate H implementation, dependency additions, Newton solving, GPU work, renderer
migration, numerical or performance claims, visual scoring, H/M comparison, or
production-solver selection.

**Review F bounded corrections incorporated; targeted closure verification pending.**
