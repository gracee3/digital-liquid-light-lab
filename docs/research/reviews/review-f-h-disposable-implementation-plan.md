# Review F: Candidate H Disposable Implementation Plan

**Review type:** independent architecture and numerical-research plan audit

**Review baseline:** `c5cedc07961c5b47c4e0568cd87a846f306262a8`

**Reviewed source branch:** `planning/h-disposable-implementation-plan`

**Review branch:** `review/h-disposable-implementation-plan`

**Date:** 2026-08-28

**Scope:** planning documents only; no implementation or solver selection

## 1. Disposition

The packet preserves the approved Candidate H mathematical contract and proposes a
coherent research sequence. Its repository inventory, one-crate research boundary,
CPU-first ordering, dense-oracle envelope, solver-native GPU storage hypothesis, and
WP1–WP12 stop/go structure are substantially sound.

Eight bounded correction findings, grouped into six plan edits, are nevertheless
required before a handoff for the first
CPU residual/Jacobian slice. The most important are to make CPU/GPU numerical
independence mandatory, finish the finite-difference Jacobian contract, defer and
configure `faer` precisely, define factorization-failure evidence, retain durable
decision evidence, specify the surface-free GPU harness and current renderer upload
migration, and remove an unequal-cell-area ambiguity from WP1. None requires changing
Schedule R, the continuum contract, Candidate M, or the single-desktop-product boundary.

This review does not authorize implementation.

## 2. Method, independence, and preflight

The review reconstructed the repository at the exact baseline, then read the complete
implementation packet, ADR 0008, the Candidate H continuum and discrete specifications,
Reviews C–E, the correction record, the roadmap and architecture documents, all ADRs,
all workspace manifests and toolchain files, all Rust crate boundaries, the preview
shader, tracked schemas, desktop composition, tests, and validation tooling. Existing
mathematical proofs were not treated as implementation proofs.

The source planning worktree was at the requested baseline with a clean tracked/index
state before the review worktree was created. The review worktree was also clean at
that baseline. The repository/build filesystem reported 29,171,484 KiB available and
7,152,564 free inodes at preflight, exceeding the 5 GiB validation floor. No cleanup
was performed.

The 14 untracked JPEG reference files were not opened, copied, staged, tracked, or
modified. They are not evidence for this review.

## 3. Evidence and source discipline

### 3.1 Normative project evidence

The principal reviewed documents are:

- [Disposable Candidate H Implementation Plan](../implementation/h-disposable-implementation-plan.md)
- [Candidate H Reference Oracle Plan](../implementation/h-reference-oracle-plan.md)
- [Candidate H GPU Conformance and Solver Plan](../implementation/h-gpu-conformance-and-solver-plan.md)
- [Candidate H Run-Card and Evidence Contract](../implementation/h-run-card-and-evidence-contract.md)
- [Candidate H Work Packages and Gates](../implementation/h-work-packages-and-gates.md)
- [ADR 0008](../../adr/0008-candidate-h-research-implementation-boundaries.md)
- [Common continuum contract](../mathematics/common-continuum-contract.md)
- [Candidate H continuum specification](../mathematics/candidate-h-continuum-spec.md)
- [Discrete state and operators](../numerics/h-discrete-state-and-operators.md)
- [Time coupling and solves](../numerics/h-time-coupling-and-solves.md)
- [Discrete invariants and gates](../numerics/h-discrete-invariants-and-gates.md)
- [Reference-test specification](../numerics/h-reference-test-specification.md)
- [Discrete-readiness review](../numerics/h-discrete-readiness-review.md)
- [Review C](review-c-h-discrete-numerics.md), [Review D](review-d-h-discrete-correction-closure.md), and [Review E](review-e-hda003-integrated-continuity-closure.md)
- [H discrete audit correction record](../numerics/h-discrete-audit-correction-record.md)
- [Current architecture](../../architecture.md), [roadmap](../../roadmap.md), and [README](../../../README.md)

The repository source, rather than the prose inventory, is authoritative for current
crate ownership and execution paths.

The reconstructed paths were checked directly in the root [workspace manifest](../../../Cargo.toml),
[toolchain pin](../../../rust-toolchain.toml), [validation recipe](../../../justfile),
[`SimulationBackend`](../../../crates/liquid-light-sim/src/lib.rs),
[`GpuContext`](../../../crates/liquid-light-gpu/src/lib.rs),
[`Renderer`](../../../crates/liquid-light-render/src/lib.rs), and
[desktop composition](../../../apps/liquid-light-desktop/src/main.rs).

### 3.2 Exact-version external checks

Official exact-version records support these conclusions:

| Subject | Independently checked fact | Audit consequence |
| --- | --- | --- |
| `faer 0.24.4` | MIT, pure Rust, minimum Rust 1.84; defaults include `rayon`, `sparse-linalg`, `rand`, and `npy`; `std` plus `linalg` is sufficient for the proposed dense solve. See the official [feature record](https://docs.rs/crate/faer/0.24.4/features) and [crate documentation](https://docs.rs/faer/0.24.4/faer/). | “Serial” must be encoded in dependency features and execution policy, not only stated as intent. |
| `faer::Par` | `Seq` and `Rayon` are distinct execution choices. See [`Par`](https://docs.rs/faer/0.24.4/faer/enum.Par.html). | The oracle must require sequential execution and verify the resolved graph excludes `rayon`. |
| `faer::PartialPivLu` | The constructor returns a factorization object rather than a fallible result; solve APIs do not supply the complete singularity/conditioning policy the plan needs. See [`PartialPivLu`](https://docs.rs/faer/0.24.4/faer/linalg/solvers/struct.PartialPivLu.html). | Project-owned pivot, finiteness, backward-error, and conditioning diagnostics are required. |
| `nalgebra 0.35.0` | Apache-2.0, pure Rust by default, minimum Rust 1.89; dynamic partial-pivot LU is available and `solve` is fallible. See [`LU`](https://docs.rs/nalgebra/0.35.0/nalgebra/linalg/struct.LU.html). | It remains a viable documented fallback, but only behind an explicit trigger. |
| `argmin 0.11.0` | Its Newton solver is formulated around a scalar cost with gradient and Hessian. See the official [`Newton`](https://docs.rs/argmin/0.11.0/argmin/solver/newton/struct.Newton.html) API. | Rejecting it as the default square-root-system driver is accurately scoped; this is not a claim that Argmin is generally unsuitable. |
| `wgpu 30.0.1` | A `Device` creates a [`CommandEncoder`](https://docs.rs/wgpu/30.0.1/wgpu/struct.CommandEncoder.html); finishing yields command buffers submitted through [`Queue`](https://docs.rs/wgpu/30.0.1/wgpu/struct.Queue.html). | The proposed backend can encode without submitting, but device/queue acquisition and submission ownership must be explicit. |
| WGSL | The standard numeric scalar types include integer, `f32`, and optional `f16`, but not shader `f64`. See the [WGSL specification](https://www.w3.org/TR/WGSL/). | Portable WGSL `f32` is the correct baseline; CPU `f64` is an oracle role, not a GPU requirement. |

The canonical Codeberg project page linked by `faer` was inaccessible during this
review. The official docs.rs exact-version source and feature records were accessible,
so this is an access limitation rather than a substantive citation failure. No external
source was treated as proof of Candidate H's moving-gap discretization.

## 4. Lens A — architecture and repository integration

### 4.1 Baseline repository inventory

The plan's six-crate inventory is accurate:

| Package | Current internal dependencies | Current role relevant to H |
| --- | --- | --- |
| `liquid-light-core` | none | Units, geometry primitives, quality and scene schemas |
| `liquid-light-instrument` | `core` | Instrument state and control sampling |
| `liquid-light-sim` | `core`, `instrument` | `SimulationBackend` and analytic preview |
| `liquid-light-gpu` | none | Window-bound `GpuContext` and frame/surface helpers |
| `liquid-light-render` | `gpu`, `sim` | Render-only consumption of `RenderState` |
| `liquid-light-desktop` | all five | Composition, event loop, frame scheduling, and presentation |

The workspace is Rust 2024 on pinned toolchain `1.97.1`. The exact resolved graphics
versions are `wgpu 30.0.1`, `winit 0.30.12`, and `naga 30.0.1`. The resolved default
`wgpu` feature set contains `dx12`, `gles`, `metal`, `parking_lot`, `std`, `vulkan`,
`web`, `webgpu`, and `wgsl`; runtime device creation requests no optional features and
uses downlevel limits. The TOML quality/scene schemas, tracked assets, twelve inline
tests, and `just validate` commands match the plan's inventory. There is no existing
external fixture framework or scientific evidence format.

### 4.2 Current Stage 0 GPU ownership

The actual submission path is:

```text
desktop Running
  owns GpuContext
    owns Instance, Surface, Adapter, Device, Queue, SurfaceConfiguration
  calls Renderer::render
    Queue::write_buffer
    Device::create_command_encoder
    records render pass
    Queue::submit
  then calls GpuContext::present
    SurfaceTexture::present
```

Thus the desktop owns the aggregate GPU context and presentation schedule, but the
renderer currently creates the encoder, performs a queue upload, finishes it, and
submits it. ADR 0008 accurately labels desktop-owned encoding/submission as a future
Stage 1 boundary rather than the current implementation. A Candidate H backend can be
designed to record into a borrowed encoder without submitting; the repository does not
yet expose the host API required to do so.

The eventual migration must split renderer preparation/upload from command recording,
let the desktop create and finish the normal-frame encoder, order any queue writes before
submission, and submit once before presentation. Diagnostic multi-submit/readback loops
remain an isolated research exception and cannot become the normal frame contract.

### 4.3 Proposed research boundary and removability

One `liquid-light-h-research` crate is the smallest coherent addition. Splitting types,
oracle, and GPU experiments into multiple crates at this stage would add package-level
interfaces without an independent owner or lifecycle. Placing Schedule R in
`liquid-light-sim`, by contrast, would turn a removable candidate experiment into a
production-facing dependency.

The acceptable direction is:

```text
liquid-light-h-research --> liquid-light-core
liquid-light-h-research --> liquid-light-sim       (semantic backend bridge only)
liquid-light-h-research --> wgpu                   (WP7 and later only)
liquid-light-desktop   --> liquid-light-h-research (explicit research integration only)
```

`core`, `instrument`, `sim`, `gpu`, and `render` must never depend on the H crate. The
CPU-only first slice needs no desktop, renderer, GPU, window, surface, or application
dependency. Removal is feasible if H-specific desktop construction and diagnostic-view
adapters are deleted together and the existing analytic-preview path still builds and
tests. A later generic desktop-owned encoder refactor may survive removal only if it is
independently useful and contains no H API or state.

## 5. Lens B — numerical research implementation

### 5.1 Permissible semantic sharing and required numerical independence

CPU and GPU implementations should share only declarative meanings:

- units and field identifiers;
- Cartesian dimensions, index ordering, face identity, and orientation conventions;
- run-card and evidence schemas;
- fixture *inputs*, diagnostic identifiers, and reduction-tree descriptions;
- accepted-state versus failed-step result meanings.

They must not call, generate, or mechanically translate the same executable
interpolation, gradient, divergence, coefficient, shared-flux, quadrature, residual, or
reduction implementation. Otherwise a single sign or indexing error can agree perfectly
across CPU and GPU. Expected fixture values require provenance as analytic identities,
hand-computable exact grids, an independent continuum manufactured oracle, or an
independently reviewed calculation—not the routine under test.

The packet says CPU and GPU “need not” share arithmetic or solver internals, but does not
make this separation normative. That is a closure item, not a demand for duplicate
semantic schemas.

### 5.2 First-slice sufficiency

Stopping before Newton is useful. WP2 can validate the mathematical residual and its
linearization without conflating operator defects with globalization, factorization, or
nonlinear convergence. Its pass gate should demonstrate:

1. packing of exactly `3N+1` independent unknowns
   `(q1_next, mu_bar_Q, p, lambda_p)`;
2. exactly `N` chemical-potential, `N` phase, `N` integrated-continuity, and one
   gauge residual row;
3. deterministic cell/face catalogs and pressure-gauge weights;
4. one shared internal-face flux, opposite incidence signs, and exactly zero closed-wall
   contribution;
5. certified stored-volume compatibility and both HDA-003 awkward-time-step regressions;
6. phase closure, inventory identities, and fixed-gap exact states;
7. raw and scaled residual behavior for trivial exact states;
8. Jacobian directional-derivative convergence and selected analytic entries;
9. deterministic admissibility-boundary, invalid-domain, and nonfinite rejection.

No linear system is solved in that slice, so `faer` is not needed. A project-owned dense
matrix container or a simple row-major `Vec<f64>` is enough for residual/Jacobian
verification. The linear-algebra dependency belongs at WP3's first factorization gate.

### 5.3 Dense-oracle envelope

For the routine `16 x 16` ceiling:

| Quantity | Calculation | Scope estimate |
| --- | --- | ---: |
| Cells | `N = 16 x 16` | 256 |
| Unknowns/residual rows | `m = 3N + 1` | 769 |
| Dense Jacobian entries | `m^2` | 591,361 |
| Dense Jacobian storage | `8m^2` bytes | 4,730,888 bytes = 4.51 MiB |
| Full central-difference residual calls | `2m`, plus one base evaluation | 1,538 + 1 |
| Dense LU leading arithmetic scale | about `(2/3)m^3` | about 303 million scalar operations |

These figures are workload bounds, not runtime, throughput, or memory-performance
claims. A full retained set of base and two-sided residual vectors would add about
9.03 MiB before metadata; normal evidence should instead record the matrix or its hash,
base residual, per-column perturbation/stencil status, directional sequences, and
selected analytic checks. WP3 additionally needs pivot, backward-error, conditioning,
and Newton-history artifacts.

The plan rejects solved run cards above the routine ceiling and separates larger
operator/refinement work behind a scale decision. That is a sufficient procedural bound;
a larger routine oracle grid cannot be introduced by changing a fixture alone.

### 5.4 Finite-difference contract

The chosen dense finite-difference Jacobian is appropriate for the bounded oracle, but
the current description is not executable enough. “Choose from variable scale and
`f64` spacing,” “use central differences,” and “use a one-sided perturbation near the
domain” leave independent implementations free to choose different columns and failure
behavior.

The plan needs a deterministic, schema-versioned rule specifying at least:

- the raw-to-scaled relation between unknowns, residuals, and Jacobian entries;
- `h_j = max(h_abs,j, h_rel |x_j|, h_ulp,j)` or an equally explicit rule, with each
  component recorded rather than a universal numeric constant;
- how the pressure-gauge multiplier's scale is obtained;
- representability checks for `x_j +/- h_j`;
- the exact central and forward/backward one-sided formulas and their formal order;
- admissibility checks at every stencil point, including positive gap, valid phase and
  coefficient domains, and fixed-support pigment when applicable;
- a bounded step-reduction/step-enlargement sequence;
- cancellation, nonfinite residual, nonfinite column, and no-admissible-stencil failure
  predicates;
- step-size sensitivity evidence per column or selected class;
- directional derivative sequences that evaluate the residual independently of the
  assembled columns, plus analytic checks for the gauge and selected incidence terms.

No analytic full Jacobian is required for WP2. The issue is reproducibility and honest
failure, not the finite-difference choice itself.

### 5.5 Direct solve and determinism

Partial-pivot dense LU is reasonable for the bounded nonsymmetric bordered system. The
plan must, however, distinguish library availability from numerical admission:

- adopt `faer` no earlier than WP3;
- propose the exact minimal feature shape
  `default-features = false, features = ["std", "linalg"]` for review;
- verify the resolved graph excludes `rayon` and unrelated sparse/random/NPY features;
- require sequential execution explicitly (including `Par::Seq` or the corresponding
  exact-version serial API), and record it in evidence;
- conduct license review before the manifest change;
- use one recorded fallback trigger: if the minimal `faer` probe cannot provide the
  pinned build, serial behavior, API stability, or required failure observability,
  review `nalgebra 0.35.0`; do not carry both libraries speculatively.

Because `PartialPivLu::new` does not itself return a singular-factorization error, the
project-owned driver must define and record finite pivot checks, pivot magnitudes after
scaling, permutation validity, finite solution, a scaled linear backward error, and a
condition/rank warning estimator or proxy. Gate thresholds are calibrated against the
oracle fixtures and retained in the run card; they are not universal precision claims.
Failure must reject the Newton attempt and preserve the last accepted state.

### 5.6 Run cards and evidence

The run-card schema is sufficient to reconstruct declared inputs: it covers schema and
test identity, geometry/indexing, materials and units, certified gap increments and
their provenance, potential/source event order, time step, solver and quadrature
controls, arithmetic/backend, reduction-tree identity, seed, expected gates, and input
hashes. Freezing the right-associated three-cell tree separately from the left-associated
diagnostic is implementable and appropriately limited to HDA-003 arithmetic provenance.

Evidence records also cover commit/dirty state, run-card hash, toolchain/dependencies,
backend/adapter where relevant, solver outcome, raw diagnostics, and raw versus
defect-corrected work budgets. The weak point is retention: generated records under
`target/h-research/evidence/` may disappear, while the plan only says a later explicit
review *may* promote selected artifacts.

Any WP6, WP8, or WP12 decision that relies on temporary evidence must first retain an
immutable decision record containing the exact run-card bytes or content hash, all input
hashes, source commit and dirty status, lockfile/toolchain identity, arithmetic/backend
and reduction identifiers, calibrated gate-policy version, summarized raw gate results,
raw and defect-corrected budgets as separate fields, and hashes plus retention/disposal
status for larger artifacts. Raw bulk output may remain untracked; the decision's
identity and result may not disappear with `target/`.

### 5.7 GPU conformance and solver research

The portable baseline is correctly WGSL `f32`, distinct from the CPU `f64` oracle.
Conformance begins with small, independently implemented operator kernels; uses bounded
diagnostic readback; freezes shared-face and reduction identities; calibrates
precision-aware comparisons rather than inventing a universal tolerance; keeps mutable
solver state in storage buffers; and derives render/export textures only after an
accepted state. Normal frames do not require readback.

WP8 remains a spike among CPU-controlled GPU work, fixed-count resident iteration,
matrix-free Newton–Krylov, Picard/defect correction, preconditioning, and bordered-block
treatment. WP9 cannot begin without a recorded WP8 disposition proving that the chosen
solver mechanism evaluates—rather than changes—the approved `3N+1` Schedule R system.
This is a sound hypothesis gate, not a production-solver decision or performance claim.

One repository seam is missing. The current `GpuContext::new(window)` creates a surface
and binds device acquisition to a window, but WP7 promises a headless harness with no
surface, window, desktop, or renderer dependency. The plan must name the future
surface-free host/device factory (most naturally a narrow addition in `liquid-light-gpu`
or a generic headless-host module), state that the harness owns instance/adapter/device/
queue/submission/polling, and let H borrow the device, queue, and encoder. H must not
silently acquire and own a second graphics stack.

### 5.8 Work-package graph

The dependency graph reconstructs as:

```text
WP1 shared contract
  -> WP2 CPU operators + residual/Jacobian
  -> WP3 fixed-gap Newton oracle
  -> WP4 moving gap/work/chain defect
  -> WP5 manufactured + admission suite
  -> WP6 independent oracle review
  -> WP7 GPU operator conformance
  -> WP8 GPU solver architecture spike
  -> WP9 GPU Schedule R research backend
  -> WP10 desktop diagnostic integration
  -> WP12 numerical-gate evaluation

WP4 accepted carrier support
  -> WP11 optional pigment
  -> WP12 only when pigment is included in the evaluated slice
```

Every package states scope, files, tests/evidence, entry/exit/stop conditions,
deferrals, disposability, coupling, and rollback. The gates prohibit Newton in WP2,
GPU work before oracle review, renderer integration before accepted-state export,
pigment from blocking core H, visual compensation for numerical failure, and any
production-solver selection.

One WP1 test is inconsistent with the schema it is meant to validate: the run-card
contract declares a uniform Cartesian grid with common `cell_area` and rejects
nonuniform spacing, while WP1 asks to cover “unequal-area geometry.” That phrase must be
changed to an explicit negative/rejection fixture (or removed); it must not silently
broaden the approved grid.

## 6. Findings

### HPA-001 — `ACCEPTED`: baseline repository inventory and current ownership

The six-crate graph, pinned toolchain/dependencies, schemas, tracked assets, tests,
validation commands, `SimulationBackend`, analytic-preview role, and current renderer-
owned encoder/submission path are accurately reported. ADR 0008 treats desktop-owned
encoding/submission as a future migration, not a present fact.

**Affected package/gate:** inventory prerequisite and ADR 0008; no correction.

### HPA-002 — `ACCEPTED`: one removable research crate and narrow direction

One `liquid-light-h-research` crate is the smallest coherent research boundary. The
planned dependency direction is acyclic if existing domain crates never depend on it,
and the first CPU slice needs no application or renderer dependency. The stated rollback
can restore Stage 0 by deleting the H crate, its run cards, and H-specific desktop/view
adapters while retaining the analytic preview.

**Affected package/gate:** WP1, WP2, WP9, WP10 removal gates; no correction.

### HPA-003 — `REQUIRED-CORRECTION`: oracle independence is optional in the packet

- **Precise claim or defect:** the packet says CPU and GPU implementations “need not”
  share arithmetic, storage, Jacobian strategy, or solver internals. It does not forbid
  shared/generated executable stencil, flux, quadrature, residual, or reduction code.
- **Evidence:** the shared-contract language permits shared fixtures and diagnostics,
  while WP7 proposes comparison against the CPU oracle without a dependency/call-graph
  independence gate.
- **Why it matters:** common-mode signs, orientations, interpolation, or reduction bugs
  could produce agreement without correctness.
- **Smallest sufficient correction:** make the permissible semantic list in section 5.1
  normative; prohibit CPU/GPU numerical implementations from calling or being generated
  from one executable operator implementation; require expected-value provenance and a
  dependency/call-graph review before WP7 conformance claims.
- **Affected package or gate:** WP1, WP2, WP5, WP6, and WP7.
- **Readiness effect:** blocks handoff for WP2 until the code boundary is explicit.

### HPA-004 — `REQUIRED-CORRECTION`: finite-difference columns are not reproducible

- **Precise claim or defect:** the plan does not specify deterministic absolute/relative/
  representability perturbations, exact one-sided formulas, retry behavior, scaled-
  Jacobian mapping, gauge-variable treatment, or column failure predicates.
- **Evidence:** the oracle plan selects central differences with one-sided admissible
  fallbacks but leaves the step “chosen from variable scale and `f64` spacing.”
- **Why it matters:** two conforming implementations can assemble materially different
  matrices or silently accept cancellation/nonfinite columns, so WP2 lacks a reproducible
  exit gate.
- **Smallest sufficient correction:** add the schema-versioned rules listed in section
  5.4, record every chosen stencil/step, and fail when no finite admissible column exists.
  Retain independent directional and selected analytic checks; do not require a full
  analytic Jacobian.
- **Affected package or gate:** WP2 first-slice residual/Jacobian gate.
- **Readiness effect:** blocks first-slice handoff until specified.

### HPA-005 — `ACCEPTED`: first slice and dense research envelope

Residual/Jacobian verification without Newton is an independently useful slice. It can
close packing, gauge, incidence, HDA-003, closure/inventory, exact-state, admissibility,
and derivative gates without a solver dependency. The `16 x 16` envelope is explicitly
bounded and its `769` unknowns, `4.51 MiB` Jacobian, and `1,539` base-plus-central residual
evaluations are coherent scope estimates. Larger solved grids require a separate scale
decision.

**Affected package/gate:** WP2 and WP3 scale gate; no correction beyond HPA-004.

### HPA-006 — `REQUIRED-CORRECTION`: `faer` timing and serial feature contract

- **Precise claim or defect:** WP2 permits adding a dense dependency merely as a matrix
  container, and the packet names disabled defaults conceptually without recording the
  exact minimal feature proposal or a concrete fallback trigger.
- **Evidence:** no factorization occurs before WP3; official `faer 0.24.4` defaults enable
  `rayon` and other features inconsistent with the serial minimal oracle.
- **Why it matters:** an unnecessary first-slice dependency weakens removability, and a
  default build would not enforce the declared serial research environment.
- **Smallest sufficient correction:** defer any linear-algebra dependency to WP3; at its
  review gate propose `default-features = false, features = ["std", "linalg"]`, verify
  the resolved graph, require sequential execution, complete license review, and define
  the minimal-probe failure that triggers review of `nalgebra 0.35.0` instead.
- **Affected package or gate:** WP2 dependency gate and WP3 direct-solve gate.
- **Readiness effect:** dependency adoption is not authorized by the present plan text.

### HPA-007 — `REQUIRED-CORRECTION`: factorization failure is not fully observable

- **Precise claim or defect:** the plan asks for pivot/conditioning information “as
  exposed by the library,” but `faer::PartialPivLu::new` does not provide a complete
  fallible singularity/conditioning result.
- **Evidence:** the exact-version API returns a factorization object and exposes factors,
  permutations, and solves; it does not define Candidate H's admission predicate.
- **Why it matters:** a singular, ill-conditioned, or nonfinite linear step could be
  reported as nonlinear failure without the evidence needed to distinguish its cause.
- **Smallest sufficient correction:** define project-owned finite-pivot and permutation
  checks, scaled pivot reporting, finite-solution check, scaled linear backward error,
  condition/rank warning proxy, calibrated run-card gate, and rejected-step evidence.
- **Affected package or gate:** WP3 factorization and Newton gates.
- **Readiness effect:** does not invalidate WP2, but must close before WP3.

### HPA-008 — `REQUIRED-CORRECTION`: temporary evidence can outlive its audit trail

- **Precise claim or defect:** generated evidence normally remains under untracked
  `target/h-research/evidence/`, and promotion is discretionary even when a later
  architecture/numerical decision depends on it.
- **Evidence:** the evidence contract defines rich records and hashes but no mandatory
  durable decision record before raw artifacts are deleted.
- **Why it matters:** a WP6, WP8, or WP12 decision could remain in history after the run
  card, calibrated gates, raw budget, or artifact identity has disappeared.
- **Smallest sufficient correction:** require the immutable decision summary described
  in section 5.6 before accepting any evidence-dependent disposition. Bulk artifacts may
  remain untracked, but their hashes and retention status must survive.
- **Affected package or gate:** WP5 evidence, WP6 review, WP8 solver-spike disposition,
  and WP12 numerical evaluation.
- **Readiness effect:** does not block local WP2 experiments, but blocks durable gate
  closure and must be corrected in the plan before handoff.

### HPA-009 — `REQUIRED-CORRECTION`: headless GPU acquisition has no repository owner

- **Precise claim or defect:** WP7 requires a surface-free, window-free harness, while
  the only current GPU constructor requires a window and creates a surface. The plan
  does not assign a future instance/adapter/device/queue acquisition seam.
- **Evidence:** current `GpuContext` is surface-bound; ADR 0008 says the H backend does
  not own device/queue lifetime; WP7 lists principally H-crate files.
- **Why it matters:** implementers could put device ownership inside H, add a desktop or
  renderer dependency, or duplicate acquisition logic, defeating the declared boundary.
- **Smallest sufficient correction:** name a generic surface-free host/device factory
  and its owning existing crate/module; make the harness own acquisition, submission,
  and polling while H only borrows resources/encoder; define rollback and dependency
  tests. Do not create another shipped application.
- **Affected package or gate:** WP7 headless conformance and WP8 research exception.
- **Readiness effect:** must close before GPU work, not before corrected WP2 planning.

### HPA-010 — `REQUIRED-CORRECTION`: renderer migration omits current queue uploads

- **Precise claim or defect:** the plan correctly migrates encoder creation and submit
  from renderer to desktop, but does not account for the renderer's current
  `Queue::write_buffer` before encoding.
- **Evidence:** the Stage 0 render path performs the upload, creates the encoder, and
  submits; ADR 0008's target table assigns queue and submission ownership to desktop.
- **Why it matters:** an incomplete migration could leave hidden renderer queue mutation
  or ambiguous upload/submission ordering, undermining one normal-frame submission and
  the read-only representation boundary.
- **Smallest sufficient correction:** specify renderer prepare/upload versus encode APIs,
  desktop scheduling of queue writes and the sole normal-frame submit, and a test that
  renderer cannot advance simulation, submit, or access mutable H buffers.
- **Affected package or gate:** WP10 desktop diagnostic integration.
- **Readiness effect:** must close before WP10; it does not reopen WP2.

### HPA-011 — `REQUIRED-CORRECTION`: WP1's unequal-area fixture broadens schema v1

- **Precise claim or defect:** WP1 asks for “unequal-area geometry,” while run-card schema
  v1 permits a uniform Cartesian grid with one common cell area and rejects nonuniform
  spacing.
- **Evidence:** the shared geometry contract and WP1 fixture list conflict.
- **Why it matters:** a positive unequal-area fixture would silently broaden indexing,
  inner-product, and HDA-003 semantics beyond the approved specification.
- **Smallest sufficient correction:** relabel it as a deterministic rejected-input test
  or remove it. Do not add nonuniform-cell support.
- **Affected package or gate:** WP1 schema/fixture gate and WP2 indexing assumptions.
- **Readiness effect:** blocks an unambiguous first-slice fixture contract.

### HPA-012 — `ACCEPTED`: GPU/storage hypothesis and package sequencing

Solver-native storage buffers with accepted-state-only derived render/export textures
fit face identity, reductions, and future matrix-free work while protecting simulation
state. Portable `f32`, bounded diagnostic readback, operator-first conformance, the WP8
solver spike, the explicit WP8-to-WP9 disposition, optional pigment, and numerical gates
before visual work all preserve the authorization boundary.

**Affected package/gate:** WP7–WP12; no correction beyond HPA-003, HPA-008, HPA-009, and
HPA-010.

### HPA-013 — `RISK`: later nonlinear and GPU viability remains empirical

- **Precise claim or defect:** no defect is asserted; dense-Newton convergence,
  moving-gap conditioning, useful WGSL `f32` conformance bounds, and an adequate WP8
  preconditioner remain unmeasured research risks.
- **Evidence:** the packet deliberately supplies gates and failure records rather than a
  solvability, convergence, portability, or performance guarantee.
- **Why it matters:** later work may stop even when WP2 is correct, and that outcome must
  not be reclassified as production readiness or repaired through rendering.
- **What must change or be decided:** no plan correction is required. Retain calibrated
  numerical gates, adapter/toolchain provenance, failed-step semantics, and the WP8
  recorded disposition; stop if they fail.
- **Affected package or gate:** WP3–WP5, WP7–WP9, and WP12.
- **Readiness effect:** empirical only; it does not block a corrected first-slice plan.

## 7. Findings matrix

| Finding | Severity | Architecture lens | Numerical lens | Work package/gate | Readiness effect |
| --- | --- | --- | --- | --- | --- |
| HPA-001 | `ACCEPTED` | Inventory and current submission | — | Prerequisite, ADR 0008 | None |
| HPA-002 | `ACCEPTED` | Crate boundary and rollback | Semantic ownership | WP1, WP2, WP9, WP10 | None |
| HPA-003 | `REQUIRED-CORRECTION` | Shared-layer boundary | Independent oracle/conformance | WP1, WP2, WP5–WP7 | Blocks first-slice handoff |
| HPA-004 | `REQUIRED-CORRECTION` | Evidence schema detail | FD Jacobian reproducibility | WP2 | Blocks first-slice handoff |
| HPA-005 | `ACCEPTED` | Removable first slice | Dense envelope | WP2, WP3 | None |
| HPA-006 | `REQUIRED-CORRECTION` | Dependency scope | Serial direct-solve setup | WP2, WP3 | Defers dependency authority |
| HPA-007 | `REQUIRED-CORRECTION` | Failure evidence | LU admission | WP3 | Blocks WP3 |
| HPA-008 | `REQUIRED-CORRECTION` | Durable provenance | Gate evidence | WP5, WP6, WP8, WP12 | Blocks durable dispositions |
| HPA-009 | `REQUIRED-CORRECTION` | Headless GPU host | Conformance execution | WP7, WP8 | Blocks GPU work |
| HPA-010 | `REQUIRED-CORRECTION` | Queue/encoder migration | Accepted-state boundary | WP10 | Blocks desktop integration |
| HPA-011 | `REQUIRED-CORRECTION` | Schema scope | Geometry/indexing | WP1, WP2 | Blocks fixture contract |
| HPA-012 | `ACCEPTED` | GPU/storage boundaries | Solver-spike and gate order | WP7–WP12 | None |
| HPA-013 | `RISK` | Provenance and stop boundary | Nonlinear/GPU empirical viability | WP3–WP5, WP7–WP9, WP12 | Does not block corrected WP2 |

## 8. Explicit answers to the 24 audit questions

1. **Is the repository inventory accurate at the baseline?** Yes. The six crates,
   dependency graph, pinned versions/features, schemas, assets, tests, and validation
   commands match repository source.

2. **Is one removable research crate the smallest coherent boundary?** Yes. It keeps
   Candidate H disposable without creating speculative packages or placing it in
   `liquid-light-sim`.

3. **Can that crate be removed without changing the production architecture?** Yes,
   provided H-specific desktop adapters and run cards are removed with it and the
   analytic-preview build/test is an exit check. A generic encoder refactor may remain
   only if it has no H dependency or orphaned H API.

4. **Is dependency direction acyclic and appropriately narrow?** Yes. H may depend on
   existing semantic/GPU foundations and desktop may optionally compose H; no existing
   domain or rendering crate may depend back on H.

5. **Is the current submission owner distinguished from the desired future owner?**
   Yes. The renderer currently encodes/submits; desktop-owned encoding/submission is a
   future WP10 target. The current renderer queue upload must also be named.

6. **Is the host-owned encoder migration explicitly and safely gated?** Partly. It is
   correctly deferred to WP10, but HPA-010 must specify queue-upload preparation and
   ordering as well as encoder/submit migration.

7. **Is the CPU oracle numerically independent of the GPU implementation?** Not yet as
   a normative requirement. HPA-003 must close.

8. **Are permissible shared semantics distinguished from prohibited shared operator
   code?** Not sufficiently. The packet lists permissible sharing but does not prohibit
   common executable/generated numerical code.

9. **Is the first CPU residual/Jacobian slice useful without a Newton solve?** Yes. It
   isolates residual, incidence, compatibility, gauge, domain, and derivative checks
   before adding factorization/globalization.

10. **Does that slice have reproducible entry and exit criteria?** Mostly. Its scope and
    gates are strong, but HPA-003, HPA-004, and HPA-011 must close for unambiguous
    reproduction.

11. **Is its square residual/gauge layout completely specified?** Yes. The approved
    discrete specification supplies `3N+1` unknowns and the matching `N + N + N + 1`
    residual rows with the bordered mean-zero gauge.

12. **Are finite-difference perturbation and admissibility rules implementable?** No.
    They identify the intended method but omit deterministic formulas, fallbacks, and
    failure predicates; see HPA-004.

13. **Do the proposed tests detect common-mode and stencil errors?** They can after
    HPA-003 closes. Analytic identities, hand-computable grids, HDA-003 cases,
    manufactured fields, selected derivatives, and independent directional sequences
    cover different failure modes. CPU/GPU agreement alone is insufficient.

14. **Is the `16 x 16` envelope technically and procedurally bounded?** Yes: 769
    unknowns, 591,361 dense entries (4.51 MiB), and 1,539 base-plus-central residual
    evaluations. Solved runs above it fail admission absent a separate scale gate.

15. **Is `faer` actually required in the first slice?** No. WP2 does not solve a linear
    system; adoption should move to WP3.

16. **Can `faer` be configured for explicitly serial deterministic use?** Yes. The
    exact-version feature record supports disabled defaults with `std` and `linalg`, and
    the API exposes sequential execution. HPA-006 requires this to become normative and
    resolved-graph-verified.

17. **Are factorization and conditioning failures represented honestly?** Not fully.
    The plan recognizes them, but cannot delegate the admission predicate to a library
    API that does not supply it; HPA-007 defines the missing evidence.

18. **Is the run card sufficient to reproduce every declared input?** Yes. It includes
    schema, geometry, states/materials, certified gap history, ordered controls/sources,
    solver/quadrature, arithmetic/backend, reduction identity, seed, gates, and hashes.

19. **Is temporary evidence paired with an adequate promotion/retention policy?** No.
    The data model is adequate, but evidence-dependent decisions need the mandatory
    durable summary in HPA-008.

20. **Is the frozen reduction-tree requirement implementable and correctly scoped?**
    Yes. Stable cell/face catalogs plus a versioned tree ID distinguish the right- and
    left-associated HDA-003 diagnostics without claiming arbitrary bitwise reductions.

21. **Is portable GPU `f32` kept distinct from the CPU `f64` oracle?** Yes. Neither is
    presented as sharing arithmetic or as establishing a universal tolerance.

22. **Are GPU comparison semantics independent and precision-aware?** Precision-aware,
    yes; independently implemented, not yet normatively guaranteed. HPA-003 is the
    required correction.

23. **Does the proposed GPU ownership preserve simulation/render separation?** The
    target does. HPA-009 must assign surface-free harness ownership, and HPA-010 must
    finish the current upload/encode/submit migration before GPU/desktop work.

24. **Do the work-package gates prevent unauthorized scope expansion?** Substantially
    yes: Newton, GPU, rendering, pigment, performance, visual work, H/M comparison, and
    production selection remain gated or excluded. HPA-011 must prevent the WP1 fixture
    from broadening grid geometry, and the other bounded corrections must close before
    their affected gates.

## 9. Minimum bounded corrections and closure method

The smallest sufficient follow-up is to revise only the implementation-plan packet and
ADR 0008 as affected:

1. make CPU/GPU numerical-implementation independence mandatory and add fixture-value
   provenance plus a WP7 dependency/call-graph gate;
2. define the complete deterministic finite-difference perturbation, scaling, fallback,
   sensitivity, and failure contract for WP2;
3. defer `faer` to WP3, record the exact minimal serial feature proposal and fallback
   trigger, and define project-owned LU failure/conditioning evidence;
4. require a durable decision record before temporary evidence supports WP6, WP8, or
   WP12 dispositions;
5. assign a surface-free GPU host/acquisition seam for WP7–WP8 and specify renderer
   queue-upload/encode/submit migration for WP10; and
6. make WP1's unequal-area case a rejection fixture or remove it.

A targeted independent closure review is required after those edits. It need only trace
HPA-003, HPA-004, HPA-006, HPA-007, HPA-008, HPA-009, HPA-010, and HPA-011 against the
revised plan; it need not reopen Schedule R or the approved continuum/discrete audits.

## 10. Validation and preservation

The completed review was checked with:

- relative-link and fragment validation for this file;
- `git diff --check`;
- `just validate` after a second disk-capacity check;
- baseline-to-HEAD path and object checks confirming that only this review file changed.

Reviews A–E, the correction record, all continuum/discrete specifications, Candidate M,
Rust, WGSL, manifests, lockfiles, dependencies, assets, build configuration, and JPEG
paths remain unchanged. The final review worktree is clean after the single focused
commit. Nothing was pushed or merged.

## 11. Formal conclusion

**Ready only after bounded plan corrections.**

The minimum corrections are enumerated in section 9 and require targeted closure
verification. This conclusion does not authorize implementation, Newton solving, GPU
work, rendering changes, pigment, performance claims, visual scoring, H/M comparison,
or production-solver selection.
