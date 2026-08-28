# ADR 0008: Candidate H Research Implementation Boundaries

Status: Accepted planning boundary; Review F bounded corrections incorporated;
targeted closure verification pending

Date: 2026-08-28

Context: [ADR 0007](0007-sequence-candidate-h-research-backend.md) sequences Candidate
H as the first research backend without selecting it for production. The
[discrete specification](../research/numerics/h-discrete-readiness-review.md) and
[Reviews C--E](../research/reviews/review-e-hda003-integrated-continuity-closure.md)
now close the required specification corrections and permit disposable implementation
**planning**. The [implementation plan](../research/implementation/h-disposable-implementation-plan.md)
must map the research backend into the existing Rust/`wgpu` desktop architecture while
keeping the numerical oracle, evolving GPU state, renderer, diagnostics, and product
host from acquiring contradictory ownership.

[Review F](../research/reviews/review-f-h-disposable-implementation-plan.md) required
eight bounded corrections to this planning packet. The
[correction record](../research/implementation/h-plan-audit-correction-record.md) maps
their incorporation; targeted independent closure verification remains pending.

The repository currently has one native desktop application. `liquid-light-gpu` owns
the adapter, device, queue, surface, and surface configuration; the renderer currently
performs its queue uniform upload and creates, finishes, and submits its own command
encoder; `SimulationBackend` separates simulation from renderer-facing
representations. The only backend is the analytic preview, which is a pipeline proof
rather than a fluid solver or benchmark.

Decision:

1. **One product host.** The existing native Linux desktop application remains the only
   shipped application. A CPU oracle and headless harness are workspace development
   instruments, not products or fallback simulators. Android, iOS, browsers, dual-GPU,
   distributed execution, and full 3D are outside this research plan.

2. **Shared meanings, independently authored numerical implementations.** One
   versioned Candidate H research contract defines units, grid/face identity, Schedule
   R state, run cards, prescribed data, reduction-tree descriptions, plain fixture
   inputs, diagnostics, evidence, and accepted/failed results. CPU and GPU paths may
   share only those declarative meanings and plain transfer structures. They must not
   call, include, generate, macro-expand, or translate one shared executable operator,
   stencil, flux, quadrature, energy, residual, or reduction implementation. Expected
   values cannot be produced by the path under test. Their agreement is paired where
   practical with hand-computable microgrids, analytic rest states, conservation/
   cancellation identities, manufactured solutions, or HDA-003 regressions, and WP7
   requires a dependency/call-graph independence review.

3. **CPU oracle role.** A serial deterministic `f64` oracle validates operators,
   residuals, algebraic gates, manufactured solutions, nonlinear failures, and tiny
   reference states. It does not implement the shipped `SimulationBackend`, own GPU
   resources, make performance claims, or run automatically after GPU failure. Its
   first root-solver hypothesis is a project-owned damped-Newton driver with dense
   finite-difference Jacobian and a separately reviewed dense direct solve. WP2's
   Jacobian follows the run-card-versioned perturbation, representability, central/
   one-sided, admissibility, sensitivity, and failure contract; WP1/WP2 use no linear-
   algebra dependency or factorization. `faer 0.24.4` is only a provisional WP3
   candidate with defaults disabled, only `std`/`linalg` enabled, a resolved graph that
   excludes Rayon/default extras, and explicit serial execution. Project-owned
   finiteness, pivot/permutation, residual, backward-error, condition-provenance, and
   stable failure semantics surround any future library solve.

4. **GPU backend role.** The portable research baseline is WGSL `f32` through `wgpu`.
   Operator-conformance kernels precede selection or implementation of a GPU nonlinear
   solver. The eventual Candidate H GPU adapter remains behind `SimulationBackend` and
   keeps evolving accepted/trial fields GPU-resident except for explicitly requested,
   bounded diagnostic or export readbacks. Optional native shader `f64` is not required.

5. **Current and future device/command ownership.** At Stage 0 the surface-bound
   `GpuContext`, constructed by the desktop, owns instance/surface/adapter/device/queue;
   the renderer performs the per-frame `Queue::write_buffer`, creates and finishes the
   encoder, records rendering, and submits; the desktop acquires and presents the
   frame. That is inventory, not the desired state. Only in WP10 does the integrated
   desktop become the sole owner of adapter, device, queue, surface, frame acquisition,
   normal-frame upload ordering, encoder, finish/submission, and presentation. H owns
   mutable solver buffers/pipelines/iteration state and only records into a host
   encoder. The renderer owns render resources and only records into the host encoder
   from derived accepted-state views plus GPU-object-free metadata. It cannot retain
   the queue, submit, present, advance simulation, or access mutable H state. The CPU
   oracle owns no GPU object.

6. **Headless research host and normal-frame submission.** WP7--WP8 plan a separate
   surface-free host module inside the removable H research crate. The harness owns its
   research-only instance, adapter, device, queue, encoders, submissions, polling,
   mapping, bounded readback, run-card loop, and evidence writer; it has no window,
   surface, renderer, desktop, presentation, or shipped-product role. H numerical
   modules borrow its resources/encoder and do not submit. This harness may use multiple
   submissions, waits, and tiny diagnostic readbacks, but that exception establishes no
   desktop frame design. The future target desktop frame uses one desktop-created
   encoder and one submission ordered as host-owned uploads, admitted simulation work,
   accepted-state view derivation, and rendering, then presentation. The harness cannot
   enter the normal frame loop or survive into production without a later ADR. If a
   CPU-controlled method is the only viable research solver, desktop use is at most a
   paused diagnostic session publishing one accepted state/failure; normal per-frame H
   integration remains blocked.

7. **Solver-native and render-visible state.** Authoritative Candidate H cell, face,
   residual, scalar-border, and reduction state uses solver-native storage buffers.
   Each interior face has one identity/value shared by its adjacent cells. Render or
   export textures are explicitly derived from one accepted state. The render pass sees
   them only through its read side, and they cannot alias trial/mutable solver state.
   This ADR chooses no
   final buffer layout, texture format, alignment, or precision beyond CPU `f64` and
   portable GPU `f32` roles.

8. **Diagnostic readback policy.** Full-field readback is limited to tiny named
   conformance fixtures or an explicitly approved export. Routine research runs may
   read back small requested reductions/failure records. Every readback records its
   field/range, reason, run-card/state identity, and GPU provenance. Rendering never
   justifies CPU mutation or readback of evolving state.

9. **Run-card and evidence authority.** Strict versioned TOML run cards prescribe only
   the approved equal-area uniform Cartesian geometry, initial state, materials,
   certified gap history, potential/source event ordering, time step, solver/
   quadrature controls, backend/precision, reduction-tree identity, expected gates,
   and deterministic seed. Unequal-area/nonuniform geometry rejects before state or
   residual assembly; a stored constant area array does not imply support. An accepted
   or failed attempt emits provenance-bearing raw evidence under the untracked
   `target/h-research/evidence/` tree. Before any run supports a passed gate,
   architecture choice, or numerical claim, an explicitly reviewed tracked decision
   capsule must retain the exact/canonical run card and hash, source/dirty state,
   toolchain/dependencies, relevant hardware/backend, machine-readable diagnostics and
   outcomes, reduction identity, raw-artifact inventory/hashes, small required fixture,
   and durable location/retention status for large artifacts. Unrecoverable details
   cannot remain authority. The `1/60` HDA-003 diagnostic names its exact reduction
   association.

10. **Research quarantine.** Candidate H-specific shared contract, CPU oracle, GPU
    conformance, solver spike, and backend belong in one removable private research
    crate rather than multiple speculative crates or generic product layers. Generic
    accepted/failed lifecycle and immutable representation concepts enter
    `liquid-light-sim` only when required by desktop integration. H equations do not
    enter `liquid-light-gpu`, the renderer, or the desktop.

11. **Planning-only effect.** This ADR accepts implementation boundaries and work-
    package ordering. It does not authorize source/manifest changes, select a GPU
    nonlinear or production solver, select Candidate H for production, establish a
    performance result, begin visual scoring, or alter the approved mathematics.

Consequences:

- The first separately authorized slice can be reviewed and removed as one research
  crate: shared contract, CPU operators, exact integrated-volume compatibility,
  fixed-gap residual, tiny fixtures, and Jacobian verification, but no complete Newton
  step, factorization dependency, GPU, renderer, pigment, performer input, or visual
  claim.
- A complete CPU root solver is gated on residual/Jacobian review. GPU kernels are
  gated on independent oracle readiness. A GPU solver is gated on operator conformance
  and a separate architecture spike/review.
- The current renderer submission API will eventually need a focused refactor so the
  desktop owns normal-frame queue uploads, encoding, finish/submission, surface, and
  presentation. Host-invoked resource creation distinguishes device-only creation from
  queue/encoded uploads; renderer/H upload requests are scheduled by the desktop. No
  such refactor occurs during planning or before WP10.
- The current `SimulationBackend::advance -> ()` cannot convey preparation failure,
  pending GPU work, or an accepted/failed state. WP10 must review a backend-neutral
  prepare/perform-or-encode/collect-outcome lifecycle while keeping H-specific commands
  behind the backend boundary and `RenderRepresentation` GPU-object-free.
- Solver buffers optimize finite-volume/shared-face and linear-algebra semantics;
  renderer sampling receives a derived accepted-state texture rather than dictating
  solver layout.
- Cross-backend agreement is evidence under named arithmetic and reduction contracts,
  not a bitwise-equality assumption and not correctness proof without independent
  anchors.
- A failed attempt leaves the previous accepted state unchanged and remains visible as
  a reason-coded result. Rendering cannot conceal or repair it.
- The CPU oracle may remain a development validation instrument only. It must not grow
  into an unreviewed shipped fallback or production simulator.
- The repository's lack of a granted license requires a later dependency/distribution
  review even for permissively licensed numerical crates.

Research-only elements that must not survive into production without a later ADR:

- the Candidate H research crate and its public surface;
- dense finite-difference Jacobians and the small-grid CPU Newton driver;
- CPU-controlled GPU iterations, multi-submit waits, and per-iteration readbacks;
- any fixed-count, Picard, defect-correction, Krylov, multigrid, or bordered-block spike;
- fixture-oriented full-field readback and CSV field dumps;
- diagnostic scientific rendering and H-specific desktop selection UI;
- run-card defaults or thresholds not revalidated for production arithmetic/hardware;
  and
- any assumption that the research storage layout, WGSL `f32` arithmetic, or one
  passing adapter is the production design.

Alternatives:

- Put all H code in `liquid-light-sim`. Rejected because it would make a disposable
  model appear generic and durable while coupling the CPU oracle to the product trait.
- Create separate contract, oracle, and GPU crates immediately. Rejected because the
  experimental API surface and dependency graph would exceed the current evidence.
- Let the H backend own a device/queue and submit independently. Rejected because it
  conflicts with the existing host/surface composition and prevents one authoritative
  frame schedule. This does not prohibit the quarantined WP7--WP8 surface-free harness
  from acting as the research host; the H numerical backend remains a non-submitting
  resource/encoding module in both contexts.
- Let the renderer sample mutable solver buffers directly. Rejected because rendering
  would dictate solver layout and could observe trial/failed state.
- Use storage textures as authoritative solver state. Rejected for the research baseline
  because single-face identity, block vectors, reductions, and future sparse/matrix-
  free operations are clearer in buffers.
- Make the CPU oracle a `SimulationBackend` fallback. Rejected because it would turn a
  bounded validation instrument into product behavior and weaken GPU-residency/failure
  semantics.
- Select a GPU nonlinear solver in this ADR. Rejected because operator conformance and
  spike evidence do not yet exist.
- Generate Rust and WGSL numerical kernels from one source. Rejected because it would
  defeat the oracle's common-mode-error independence even if the shared semantics were
  correct.
- Accept unequal-area cells because an implementation can store per-cell areas.
  Rejected because the approved discrete operators and proofs cover only one common
  cell area; storage generality is not mathematical support.

Reconsider when: independent review finds that the shared contract cannot represent
the approved residual; the CPU oracle cannot produce reviewable evidence within its
bounded envelope; Iris Xe/Vulkan cannot support the portable operator path; the WP8
spike cannot preserve Schedule R, shared-flux semantics, gauge, or diagnostics; normal-
frame single submission conflicts with an accepted GPU-resident method; diagnostic
needs require broader readback; or a production solver ADR begins. Reconsideration
requires a new or superseding ADR and cannot silently broaden this planning decision.
