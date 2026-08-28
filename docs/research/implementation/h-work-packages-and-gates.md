# Candidate H Work Packages and Gates

Status: Review F bounded corrections incorporated; targeted closure verification
pending; implementation not authorized

Date: 2026-08-28

## 1. Sequence rule

These packages turn the accepted Candidate H discrete contract into a disposable
research instrument without selecting a production solver. A package begins only when
its entry evidence exists and an implementation task has explicitly authorized it.
Later work cannot reinterpret a failed earlier gate as success.

```text
WP1 shared contract
 -> WP2 CPU operators/residual/Jacobian verification
 -> WP3 CPU fixed-gap oracle
 -> WP4 CPU moving-gap/work support
 -> WP5 manufactured and admission suite
 -> WP6 independent oracle-readiness review
 -> WP7 GPU operator conformance
 -> WP8 GPU solver architecture spike and review
 -> WP9 GPU Schedule R research backend
 -> WP10 desktop diagnostic integration
 -> WP11 optional fixed-support pigment
 -> WP12 numerical-gate evaluation
```

WP11 may be skipped, but it cannot be reported as passed when skipped. WP12's
non-pigment gate subset may proceed under the documented optional-pigment boundary.
No visual or optical work may compensate for a numerical failure at any package.

## 2. Gate summary

| Package | Depends on | Stop/go result |
| --- | --- | --- |
| WP1 Shared contract | Independent approval of this plan and separate implementation authorization | One strict semantic schema represents every prescribed input, state/result, reduction, and diagnostic without solver/GPU assumptions. |
| WP2 CPU operators and exact residual | WP1 | Independent tests reconstruct all discrete identities and the `3N+1` residual; Jacobian checks are reviewable. |
| WP3 Fixed-gap oracle | WP2 review | Damped Newton produces or explicitly rejects tiny fixed-gap states; fixed-gap mass/energy gates pass. |
| WP4 Moving-gap/work | WP3 | Certified integrated continuity, potential-event work, moving-gap quadrature/chain defect, and rejection semantics pass. |
| WP5 Manufactured/admission suite | WP4 | Required tests distinguish truncation, time, nonlinear, quadrature, interface, and model-regime behavior; scale needs are explicit. |
| WP6 Oracle-readiness review | WP5 | Independent review either authorizes GPU conformance planning, requires bounded fixes, or blocks. |
| WP7 GPU operator conformance | WP6 acceptance | Every GPU operator/residual/reduction has tiny-fixture evidence against the oracle on Iris Xe/Vulkan. |
| WP8 GPU solver spike | WP7 | Independent spike review selects one bounded research solver architecture or blocks WP9. |
| WP9 GPU Schedule R backend | WP8 selection | Device-resident accepted/trial semantics and required numerical subset pass without changing Schedule R. |
| WP10 Desktop diagnostics | WP9 | Existing host performs accepted/failed H steps and renders read-only diagnostics under the ownership ADR. |
| WP11 Optional pigment | WP9 and carrier-domain evidence | Fixed-support pigment contract passes or remains explicitly deferred. |
| WP12 Numerical evaluation | WP9/WP10; WP11 only for pigment claims | Signed, provenance-complete numerical disposition precedes any visual scoring. |

## 3. WP1 — Shared run-card, grid, and diagnostic contract

**Scope.** Add one private `liquid-light-h-research` workspace member. Define strict,
versioned semantic types for grid/cell/face identities, units, run cards, old/trial/
accepted states, prepared steps, reason-coded failures, reduction-tree IDs, diagnostic
records, and evidence manifests. Implement the dependent-cell stored-volume certificate
and the HDA-003 structural face certificate without pressure or phase physics.

**Expected files/crates.** Future `crates/liquid-light-h-research/Cargo.toml`,
`src/contract/{grid,run_card,state,result,reduction,diagnostics,evidence}.rs`, and
`tests/fixtures/run-cards/v1/`. Only a workspace-member line and focused dependencies
approved in that task may change outside the new crate. Do not modify product assets.

**Tests.** Strict schema version/unknown-field rejection; row-major cell and x/y-face
catalogs; incidence signs and exact-closed perimeter; acceptance of equal-area
rectangular cells with `hx != hy`; deterministic pre-assembly rejection of per-cell
areas, nonuniform edges, and every unequal-area geometry as
`unsupported-grid-unequal-area-v1`; unit and dimension validation; deterministic
dependent-cell reduction; positivity readmission; hash-stable resolved fixture;
accepted/failed atomic-state semantics; reduction-tree association; the
non-authoritative Test 19 right-associated materialized-row control.

**Evidence.** Resolved example run cards, schema/version report, exact stored bit
patterns for HDA-003, catalog/reduction IDs, and success/failure serialization snapshots
under the untracked evidence directory.

**Entry conditions.** This plan and ADR 0008 pass independent architecture/numerics
review; a separate user task explicitly authorizes implementation; baseline and disk
preflights pass.

**Exit conditions.** Reviewers can prepare an admissible step and classify every
failure without a solver; the exact stored-volume certificate survives round-trip; no
cell-rate representation is authoritative; all fixture meanings match the numerical
specification. The contract contains declarative meanings and plain data only: it
contains no executable numerical operator, code generator, dual Rust/WGSL macro, or
expected-value routine shared by CPU and GPU.

**Explicit deferrals.** Finite-volume physics, Jacobian/Newton, GPU, desktop, input,
pigment, renderer, optics, and performance.

**Lifetime and coupling.** The run-card/evidence vocabulary may survive as a research
contract; H-specific state is disposable. Maximum coupling is `serde`/TOML plus generic
workspace conventions—no `wgpu`, `winit`, renderer, or desktop dependency.

**Rollback/removal.** Delete the new member and its single workspace entry. No product
crate or asset migration is permitted in WP1, so rollback restores the prior graph.

## 4. WP2 — CPU discrete operators and exact residual/Jacobian verification

**Scope.** Implement serial `f64` grid operators, interpolation/coefficient rules,
closed-wall behavior, free-energy terms, fixed-gap quartic divided difference, shared
face flux, integrated continuity, gauge row, exact Schedule R residual packing, scaling,
and dense finite-difference Jacobian construction. Stop before a complete Newton step.

**Expected files/crates.** Within the H research crate only:
`src/operators_cpu/`, `src/residual_cpu/`, `src/jacobian_cpu/`, and focused fixture
tests. A simple project-owned row-major `Vec<f64>`-equivalent matrix representation is
sufficient. WP1 and WP2 add and use neither `faer` nor `nalgebra`, perform no
factorization or Newton step, and make no linear-algebra manifest or lockfile change.

**Tests.** Gradient/divergence summation by parts; constant/linear fields; interpolation
symmetry/positivity/fixed-gap reduction; exact exterior zero and corner behavior;
shared-face cancellation; `q0 + q1 = b`; phase/source inventory algebra; pressure
nullspace/gauge; `3N+1` row/unknown count; Test 19 `0.1` and `1/60`; fixed-gap exact AVF
chain identity; residual units/scales; coefficient/nonfinite rejection; every
`h-fd-jacobian-v1` central/one-sided/no-stencil path; requested-versus-realized `f64`
increments; phase-bound policy; cancellation, step-sensitivity, and nonfinite-column
failures; selected analytic Jacobian entries; and independently evaluated directional
studies. Third anchors include hand-computable microgrids, analytic rest/constant
states, conservation/cancellation identities, and HDA-003—not values generated by the
CPU routine under test.

**Evidence.** Per-operator raw arrays, identity residuals, residual-block snapshots,
unknown/row catalog, every column's requested/realized step and bit pattern, attempted
points, stencil/formal order, admission/cancellation/sensitivity results, directional
convergence table, selected independent analytic entries, fixture provenance, and
intentional-failure records.

**Entry conditions.** WP1 accepted; discrete documents and Reviews C--E unchanged;
the implementation task confirms that no factorization dependency or solver work is in
scope.

**Exit conditions.** An independent review can reproduce the exact residual and its
finite-difference Jacobian on tiny fixtures; HDA-003 has no divide/remultiply path;
every invalid domain/nonfinite state fails before undefined evaluation. It also reviews
the CPU dependency/call graph and confirms that the shared contract contains no future
CPU/GPU numerical implementation source or generator.

**Explicit deferrals.** Linear solve, Newton/globalization, moving-gap quadrature beyond
isolated evaluation, accepted-state generation, GPU, desktop, pigment, and visuals.

**Lifetime and coupling.** CPU operators/oracle remain disposable but are expected to
serve throughout GPU conformance. Maximum coupling is the WP1 contract plus one
project-owned dense array; no numerical library, product, or GPU crate.

**Rollback/removal.** Remove the three CPU modules and tests; no factorization
dependency exists to unwind. Retain WP1 only if its independent review still finds
value.

### 4.1 Smallest first implementation slice

The first implementation task should be WP1 plus WP2 exactly as bounded above. It
should not include a complete Newton step. Residual/Jacobian verification is the first
architecturally meaningful review boundary: adding globalization earlier would make a
wrong residual and a failing solver difficult to distinguish. This slice has no
renderer, GPU, pigment, performer, or visual surface and is removable independently.

## 5. WP3 — CPU fixed-gap Schedule R oracle

**Scope.** Add serial dense partial-pivot LU and the project-owned damped-Newton driver,
domain-preserving trial admission, deterministic initial guesses, update/residual
criteria, iteration/work caps, atomic acceptance, and fixed-gap checkpoints. Enforce
the reviewed dense grid envelope.

**Expected files/crates.** H research `src/newton_cpu/`, `src/oracle_cpu/`, fixed-gap
run cards, and the single selected dense dependency (`faer` provisionally, `nalgebra`
only after the documented fallback trigger). No second solver framework. This is the
first package allowed to propose a numerical dependency or factor a Jacobian.

**Tests.** Constant/quiescent states, density-matched potential null, phase inventory,
conservative exchange in fixed gap, fixed-gap free-energy decay, gauge invariance,
singular/nonfinite/domain failures, line-search exhaustion, iteration cap, unchanged
old state after rejection, deterministic replay, and the applicable portions of Tests
1--3, 6--7, 9, 11, 15, and 16. Linear tests separately cover nonfinite matrix/RHS,
factorization rejection, singular/rank-deficient factors, invalid permutation,
nonfinite solution, excessive residual/backward error, required diagnostic unavailable,
and admissible success.

**Evidence.** Raw/scaled residual and update histories; stable project-owned linear
outcome; matrix/RHS/solution norms; permutation and pivot data; labeled pivot-ratio or
growth diagnostics actually computed; absolute linear residual and normalized backward
error; condition estimate with method/provenance or explicit `not-computed`; line-search
history; accepted checkpoint or unchanged-old failure; energy/dissipation terms;
inventory and gauge diagnostics. Library success alone is never project success.

**Entry conditions.** WP2 residual/Jacobian review accepted. A separate dependency
change reviews license, API, version, MSRV, and failure observability. The provisional
`faer` choice pins `0.24.4`, disables default features, enables only `std` and `linalg`,
excludes the default Rayon/global-parallel, sparse, random, and NPY path in the resolved
feature graph, and requires explicit sequential execution in project-owned code. Review
`nalgebra 0.35.0` instead only if that exact minimal probe cannot build on the pinned
toolchain, remain serial, expose the factors/permutation required by the result
contract, or pass the singular/nonfinite/backward-error probe suite. Never add both.
Run-card gates are preregistered from measured floors; no universal threshold is
invented.

**Exit conditions.** Tiny fixed-gap cases converge or fail deterministically and
reasonably; accepted states satisfy exact fixed-gap mass/energy/gauge gates; failure
classes remain separable; no case outside the grid envelope runs silently.

**Explicit deferrals.** Locally moving gap, chain defect, between-step potential changes,
manufactured convergence at scale, GPU, desktop, pigment, optics, and performance.

**Lifetime and coupling.** The oracle is a development instrument expected to survive
through numerical review, never a product fallback. Maximum coupling remains inside
the H crate and selected dense library.

**Rollback/removal.** Remove Newton/oracle modules, dependency, run cards, and untracked
evidence. WP1/WP2 remain independently testable.

## 6. WP4 — CPU moving-gap, potential-work, and chain-defect support

**Scope.** Extend the oracle with admitted volume-neutral gap histories, dependent-cell
certificate/provenance, integrated-volume pressure assembly, moving-gap eight-node
Gauss--Legendre panel doubling, actual-quadrature discrete gradient, explicit
`delta_chain^Q`, between-accepted-state potential events, source/control work ordering,
and rejection at positivity/smooth/slow/shallow or quadrature-work boundaries.

**Expected files/crates.** H research `src/gap/`, `src/quadrature_cpu/`,
`src/work_budget/`, moving-gap run cards, and tests. No continuum/discrete document
change is implied.

**Tests.** Paired press/lift, admissible/impossible compatibility, Test 19 awkward time
steps, potential-jump work and density-matched common-potential null, exact fixed-gap
reduction, raw versus defect-corrected moving-gap budget, quadrature panel doubling and
work-cap failure, sharp/invalid history rejection, source/work ordering, and unchanged
accepted state after failure.

**Evidence.** Proposed/certified gap commands, bit-pattern certificate, positivity and
regime diagnostics, shared integrated face values, quadrature nodes/panels/work,
`delta_chain^Q`, raw work, defect-corrected diagnostic, potential-control work, and
reason-coded failures.

**Entry conditions.** WP3 fixed-gap oracle accepted; all fixed-gap gates still pass;
Review E/Test 19 fixture identity frozen in run cards.

**Exit conditions.** Every admitted step uses stored `Delta V` directly; exact
structural compatibility and measured row/solver residuals remain distinct; moving-gap
energy accounting includes the actual quadrature defect and makes no monotonic-decay
claim during actuation; potential changes occur only between accepted states.

**Explicit deferrals.** GPU, large-grid performance, continuous in-step potential,
performer input, pigment, renderer, optics, and visual evaluation.

**Lifetime and coupling.** Research-only extension inside the H crate. Maximum coupling
is to WP1--WP3 contracts and evidence; no product dependency.

**Rollback/removal.** Remove moving-gap/quadrature/work modules and fixtures; fixed-gap
oracle remains coherent and its evidence is not relabeled as moving-gap evidence.

## 7. WP5 — Manufactured solution and numerical-admission suite

**Scope.** Implement the complete reference-test harness, including the independent
continuum manufactured solution, three-grid and multi-time-step studies, pressure
comparison modulo gauge, spatial/temporal/error-source separation, minimum-resolved-
droplet and interface studies, and all non-pigment mandatory tests. Generate continuum
forcing through an independent formula path, never through production stencils.

**Expected files/crates.** H research `src/manufactured/` or a test-only independent
formula module, `tests/reference_suite/`, reviewed run-card families, and evidence
comparison tools. If solved refinement exceeds the dense envelope, stop at the scale
gate; a sparse/reference extension is a new bounded dependency/code decision.

**Tests.** All applicable Tests 1--19; at least three grids and multiple time steps for
Test 18; separate phase, chemical-potential, pressure-modulo-gauge, flux, and continuity
norms; solver-tolerance and quadrature-panel sweeps; minimum-droplet/interface-width
classification; intentional sign/index/interpolation/work defects in test-harness
controls where safe.

**Evidence.** Immutable run-card family, independently generated analytic/forcing
samples and hashes, raw per-level norms, observed-order calculations labeled as
measurements, solver/quadrature floors, unresolved-interface classification, and all
skips/failures. Any result proposed as a passed admission gate must first receive the
tracked durable decision capsule required by the run-card/evidence contract; raw bulk
outputs remain untracked.

**Entry conditions.** WP4 accepted; independent manufactured formulas reviewed against
the specification; grid-size strategy remains within reviewed memory/resource bounds.

**Exit conditions.** Tests distinguish spatial, temporal, nonlinear, quadrature,
interface-resolution, model-regime, and coding failures; no universal threshold is
invented; required levels run or a specific scale blocker stops WP6.

**Explicit deferrals.** GPU, desktop, pigment when still deferred, optics, performer
evaluation, performance, and production selection.

**Lifetime and coupling.** The suite is expected to survive as research evidence even
if the implementation is removed. Maximum coupling is the shared semantic contract;
the continuum oracle must not call production discrete operators, the CPU finite-volume
path, or any future GPU kernel. Its formula generator and expected values have explicit
independent provenance.

**Rollback/removal.** Remove generated evidence and code modules; retain reviewed run
cards/formula documentation only if separately promoted. Never delete prior accepted
evidence without an explicit provenance decision.

## 8. WP6 — Independent oracle-readiness review

**Scope.** A review-only package audits WP1--WP5 source, fixtures, dependency lock,
evidence, exact identities, failure behavior, manufactured independence, and remaining
scale boundary. It does not correct code while reviewing.

**Expected files/crates.** Exactly one review document under
`docs/research/reviews/` in its independent-review branch; no source or manifest change.

**Tests.** Re-run the canonical repository gate plus the reviewed oracle fixture suite
with adequate disk headroom. Independently reproduce selected HDA-003, fixed-gap chain,
gauge, failure, and manufactured-order results.

**Evidence.** Baseline/branch, clean-state and preservation hashes, commands, toolchain,
test bundles, dependency/source limitations, findings, and one formal readiness result.

**Entry conditions.** WP5 evidence complete; clean isolated baseline; reviewer scope and
independence fixed. Every result on which the disposition will rely has a tracked
durable decision capsule; a disappearing `target/` directory is not admissible review
authority.

**Exit conditions.** Exactly one of: GPU operator conformance may be planned/executed;
bounded corrections are required; or oracle ambiguity blocks GPU work.

**Explicit deferrals.** Code corrections, GPU implementation, performance, visuals,
H/M comparison, and production selection.

**Lifetime and coupling.** Review evidence survives. No architectural coupling.

**Rollback/removal.** Reviews are preserved, not silently deleted. A superseding review
may close findings while retaining authorship separation.

## 9. WP7 — GPU operator-conformance kernels

**Scope.** Add independently dispatchable WGSL `f32` kernels/passes for interpolation,
gradient/divergence, shared integrated face flux, variable-coefficient action, chemical
potential/free energy, exact fixed-gap quartic divided difference, moving-gap
quadrature, Schedule R residual blocks, named reductions, and diagnostic packing.
Compare bounded tiny outputs with the CPU oracle on Iris Xe/Vulkan before a GPU solver.

**Expected files/crates.** H research `src/gpu/contract.rs`, `src/gpu/conformance.rs`,
`src/gpu/headless_host/`, `shaders/h/*.wgsl`, GPU fixture tests, and only the focused
`wgpu` dependency already present at workspace level. The planned surface-free host
module owns its research-only instance/adapter/device/queue, encoder creation,
submission, polling, mapping, and bounded readback. It consumes run cards and emits the
common evidence schema; it has no `liquid-light-gpu`, `winit`, surface, renderer,
desktop, or presentation dependency. H numerical modules borrow resources/encoders
from that host and own the equation-specific buffers/pipelines. No harness is created
by this planning task.

**Tests.** Every kernel row in the
[GPU plan](h-gpu-conformance-and-solver-plan.md); shader parse/validation; adapter
limit/feature admission; boundary/corner/shared-face identity; `3N+1` residual and
gauge; reduction-tree controls; HDA-003; fixed/moving energy terms; domain/nonfinite
flags; staging/readback bounds and reason records; surface-free acquisition and
removal; and a source dependency/call-graph audit proving the WGSL numerical path is
not generated from or calling the CPU operator/residual implementation.

**Evidence.** CPU raw and rounded reference, raw GPU field/scalar output, adapter/API/
driver/limits, dispatch/workgroup/reduction IDs, comparison classification, readback
reason/bytes, shader/pipeline identity, and no-performance-claim marker.

**Entry conditions.** WP6 authorizes GPU conformance; current Iris Xe/Vulkan adapter
passes declared feature/limit preflight; no optional native feature is required.

**Exit conditions.** Every operator has accepted tiny-fixture evidence or a blocking
finding; no nonlinear GPU solver is needed to claim operator conformance; mutable state
never enters the renderer. Each comparison has expected-value provenance and, where
practical, a hand/analytic/conservation/manufactured/HDA-003 third anchor; CPU/GPU
agreement alone is not a pass.

**Explicit deferrals.** GPU nonlinear solver, desktop integration, performance,
pigment, optical rendering, and visual scoring.

**Lifetime and coupling.** Kernels and the surface-free host are disposable research
code. Maximum coupling is the H declarative contract plus workspace-pinned `wgpu`—no
surface, `winit`, renderer, desktop, or `liquid-light-gpu` dependency. The host owns
research GPU lifetime/submission; the numerical modules own H state and only encode.

**Rollback/removal.** Delete the H headless host, GPU modules/shaders, run cards, and
their dependency edge. No generic crate API remains; CPU oracle and existing analytic
preview stay unchanged.

## 10. WP8 — GPU solver architecture spike

**Scope.** Prototype the smallest headless CPU-controlled nonlinear loop with GPU
residual/Jacobian work on tiny grids, then compare it with fixed-count GPU-resident,
matrix-free Newton--Krylov, Picard/defect-correction, multigrid/block preconditioning,
and explicit versus equivalent projected gauge treatments. The spike measures
dependency/dispatch/state/diagnostic feasibility, not performance.

**Expected files/crates.** Quarantined H research `src/gpu/spike/` modules and spike run
cards, executed only by the WP7 surface-free research host. No desktop, renderer,
surface, or `liquid-light-gpu` change. Any additional solver dependency requires a
separate documented decision; none is preselected here.

**Tests.** Exact residual after candidate iterations; accepted/trial state isolation;
shared total flux; bordered equivalence if projection is attempted; domain/nonfinite/
iteration/readback/device failures; multi-submission reason tracking; deterministic
tiny replay; removal build proving the spike is optional.

**Evidence.** Compute-pass dependency graph, submissions/waits/readbacks, residual and
update histories, preconditioner/block requirements, gauge/`lambda_p`, failure paths,
adapter provenance, and a risk matrix without speed forecasts. Before its architecture
disposition is accepted, the relied-on runs receive a tracked durable decision capsule;
bulk spike artifacts may remain untracked but their inventory, hashes, and retention
status do not disappear.

**Entry conditions.** WP7 fully passes; spike exception approved; no normal-frame path
depends on the spike.

**Exit conditions.** An independent review selects one bounded GPU research solver
architecture that retains Schedule R and diagnostics, or explicitly blocks WP9. A
compiled or converged one-off spike alone is not selection evidence.

**Explicit deferrals.** Production solver, frame-time integration, performance targets,
optics, pigment, and other hardware.

**Lifetime and coupling.** Entire spike is disposable and expected to be deleted after
selection. Maximum coupling is H GPU conformance modules plus the research-owned
surface-free host. Harness submissions/polling do not define the desktop frame path.

**Rollback/removal.** Delete `spike/` and its run cards/dependencies. Preserve its
review/evidence and the operator-conformance path.

## 11. WP9 — GPU Schedule R research backend

**Scope.** Implement only the WP8-selected bounded solver behind an H research engine,
with device-resident accepted/trial fields, exact Schedule R residual acceptance,
shared integrated flux, bordered/equivalent gauge, moving-gap work/chain defect,
failure propagation, checkpoint diagnostics, and atomic state commit. Provide a later
adapter to `SimulationBackend` without input or rendering logic.

**Expected files/crates.** H research `src/gpu/backend/`; narrowly necessary generic
accepted/failed representation concepts in `liquid-light-sim` only if independently
reviewed. No renderer/desktop change yet.

**Tests.** CPU/GPU tiny accepted-state comparisons; fixed and moving mandatory gate
subset; coefficient/nonfinite/iteration/device failure; old-state preservation;
shared-flux and HDA-003; gauge; energy/work/chain defect; deterministic trace identity;
bounded diagnostic readback; device-residency audit.

**Evidence.** Run-card bundles, adapter/backend/driver/limits, exact solver algorithm
ID, iteration histories, all invariant/work diagnostics, readback inventory/reasons,
and CPU comparison classifications. No timing claim.

**Entry conditions.** WP8 independent selection; selected architecture specified enough
to implement and remove; operator conformance unchanged.

**Exit conditions.** The GPU backend accepts or fails named low-resolution traces
without changing Schedule R; evolving state stays GPU-resident except approved
diagnostics; all required outputs are exposed; no renderer or surface ownership leaks.

**Explicit deferrals.** Desktop frames, performer controls, pigment unless separately
enabled, production optics, visual evaluation, performance, and production selection.

**Lifetime and coupling.** Disposable H backend; only the narrow
`SimulationBackend`-side adapter might inform later architecture. Maximum coupling is
to H contract, `liquid-light-sim` interface, and borrowed `wgpu` objects.

**Rollback/removal.** Remove H GPU backend/adapter and any H-specific generic hooks that
have no other user. Existing analytic preview remains the only backend and product
behavior returns unchanged.

## 12. WP10 — Desktop diagnostic integration

**Scope.** Integrate the admitted H backend into the sole native Linux desktop host.
Migrate the complete Stage 0 GPU path—not only encoder creation—from the current split
ownership to desktop-host ownership: adapter/device/queue/surface, frame acquisition,
queue-upload ordering, encoder creation, finish/submission, and presentation. Encode
simulation, then accepted-state diagnostic views, then rendering; expose explicit
accepted/failure status; and preserve analytic preview as a separately labeled pipeline
proof. Performer controls remain disabled for H until prescribed-control admission is
independently planned. This migration begins only in WP10 and is unnecessary for every
CPU package, the WP7 surface-free harness, and the WP8 spike.

**Expected files/crates.** Focused changes in desktop, renderer preparation/upload and
encode boundaries, `liquid-light-sim` representation, and H backend adapter; no new
application. Add only scientific diagnostic shaders/views required by the plan. Exact
Rust types remain an API-review decision rather than being frozen here.

**Tests.** Inventory and assert ownership of adapter/device/queue acquisition; surface
creation/configuration; resource creation; initialization uploads; per-frame
`Queue::write_buffer`-equivalent uploads; resize/reconfiguration; encoder creation;
simulation/derive/render recording; finish; queue submission; presentation; and any
diagnostic copy/map/poll. Verify one host submission ordered as host uploads,
simulation, accepted-state derive, and render; renderer retains no queue and cannot
mutate/advance simulation, submit, present, or access mutable H buffers; H cannot submit
or present; failure renders the previous accepted state with status; no routine
readback; device/surface errors stay separate from solver failure; reset/replay and
representation state IDs pass; the headless harness remains independent; and the
analytic preview stays labeled non-solver.

**Evidence.** Ownership/command trace, accepted/failure screenshots only as diagnostic
UI evidence (not visual score), submission/state IDs, readback log, adapter provenance,
and canonical validation results.

**Entry conditions.** WP9 passes its required numerical subset; architecture review
accepts the host encode API change; desktop integration is separately authorized.

**Exit conditions.** The existing application can request a prescribed H research step,
receive accepted/failure, render read-only scientific state, and present under the
ownership table; no numerical claim derives from presentation alone. Desktop is the
only integrated owner of the queue, upload ordering, encoder, finish/submit, surface,
and presentation. H encodes into the host encoder and owns mutable solver resources;
the renderer encodes into that encoder from derived accepted-state views plus
GPU-object-free metadata. Host-invoked resource creation and every initialization or
later upload have an explicit device/queue/encoded-copy route, leaving no renderer-owned
queue or submission path.

If WP8/WP9 provide only a CPU-controlled multi-submit solver, this exit is narrowed to
an explicitly invoked paused diagnostic session that publishes one accepted state or
failure. It does not count as normal per-frame H integration; that portion of WP10
remains blocked pending a device-resident termination/commit method.

**Explicit deferrals.** Artistic rendering, caustics, pigment color, performer input,
visual scoring, performance targets, mobile/browser, multi-GPU, and production solver.

**Lifetime and coupling.** Host-owned encoder/submission and immutable views are
expected architectural improvements; H-specific UI/backend is disposable. Maximum
coupling is `SimulationBackend` plus a read-only representation, never input-to-renderer
or renderer-to-simulation.

**Rollback/removal.** Remove H selection/diagnostic views/dependency; keep or revert the
host encode refactor according to its independent tests. Analytic preview must still
run after H removal.

## 13. WP11 — Optional fixed-support pigment

**Scope.** Only after phase-carrier admissibility, implement conservative pigment
amount, fixed-support zero-carrier semantics, donor concentration, admitted diffusion,
source prohibition into absent carrier, and rejected-step behavior from the discrete
contract. The earliest research backend may omit this entire package.

**Expected files/crates.** H research `src/pigment/`, fixture run cards, CPU/GPU kernels
and tests as appropriate. No production color/optics code.

**Tests.** Test 8, persistent-zero support, zero-carrier/zero-pigment relation, incoming
carrier donor concentration, diffusion beside absent support, invalid/near-zero carrier
rejection, injection prohibition, conservation when cells retain support, CPU/GPU
conformance, and explicit deferred status when disabled.

**Evidence.** Carrier-support mask/identity, conservative amounts/inventory, every
rejection/source/flux, backend/precision, and “pigment enabled” gate identity.

**Entry conditions.** WP9 phase-carrier domain evidence passes; fixed support is viable
for the selected traces; package separately authorized.

**Exit conditions.** Every admitted pigment step is executable without division by
zero, clipping, creation, or destruction; otherwise pigment remains deferred and no
pigment gate is claimed.

**Explicit deferrals.** Support change, production pigments/color, optical scattering,
visual scoring, and phase clipping.

**Lifetime and coupling.** Optional disposable module. Maximum coupling is carrier phase
flux and evidence contract; it cannot change phase/Schedule R acceptance to make
pigment work.

**Rollback/removal.** Remove module/kernels/fixtures and mark pigment explicitly
unimplemented. Core H numerical claims that did not depend on pigment remain scoped as
such.

## 14. WP12 — Numerical-gate evaluation before visual scoring

**Scope.** Run the full admitted CPU/GPU numerical suite and issue an independent,
signed research disposition. Classify every miss as physics, numerics, controls,
resolution, optics (not evaluated here), or artistic direction (not evaluated here)
without changing the model or hiding failure.

**Expected files/crates.** One or more independently scoped review/evidence documents;
generated raw evidence remains untracked unless explicitly promoted. No solver or
renderer correction in the evaluation branch.

**Tests.** All mandatory applicable Tests 1--19 on declared grid/time families,
including fixed/moving energy, compatibility, gauge, rest/parasitic flux, sensitivity,
refinement, manufactured solution, minimum resolved droplet, nonfinite/failure, and
pigment only if WP11 claims it.

**Evidence.** Commit/toolchain/backend/precision/adapter/driver/API, run-card hashes,
raw and defect-corrected budgets, solver histories, refinement identity, thresholds and
calibration basis, all raw pass/fail results, and no-performance-claim statement. A
tracked durable decision capsule is mandatory before the signed disposition can cite
these runs or pass a gate.

**Entry conditions.** WP9 and required diagnostic integration pass; WP10 provides no
mutation pathway; evidence storage and independent-review scope are fixed.

**Exit conditions.** One bounded numerical disposition states the validated regime,
failures, uncertainty, and whether Stage 5 optical/performer evaluation may be planned.
An incomplete, failed, or visually pleasing run cannot produce a pass.

**Explicit deferrals.** Visual scoring, optical tuning, performer evaluation, H/M
comparison, production solver/ADR, performance certification, mobile/browser/multi-GPU.

**Lifetime and coupling.** Evidence/review survives; implementation remains disposable.
Evaluation consumes diagnostics only and must not add corrective simulation code.

**Rollback/removal.** Preserve provenance-bearing review/evidence. Remove the disposable
backend only under an explicit follow-up task; never rewrite failed results after
removal.

## 15. Maximum coupling budget across packages

The H research crate may depend on generic core/simulation meanings and later on
borrowed `wgpu` resources. Product crates must never depend on oracle internals,
Jacobian matrices, Newton controls, GPU spike types, or generated evidence formats.
Desktop integration depends on an accepted/failed backend contract and immutable
representation only. The renderer remains unaware of run cards, solver iterations,
sources, gap commands, and mutable state.

If a work package requires broader coupling, it stops and proposes a bounded ADR or
plan correction. It does not widen the dependency graph opportunistically.
