# Candidate H GPU Conformance and Solver Plan

Status: Review F bounded corrections incorporated; targeted closure verification
pending; no GPU implementation authorized

Date: 2026-08-28

## 1. Target and guarantee boundary

The portable baseline is WGSL `f32` through the workspace's pinned `wgpu 30.0.1`.
Development and basic conformance must remain possible on the existing Intel Iris
Xe/Vulkan path using core/downlevel-admitted device features. Native Vulkan extensions,
SPIR-V ingestion, shader `f64`, subgroup assumptions, and adapter-specific behavior are
not requirements. Later single-RTX evidence is a separate measurement possibility, not
an assumption or performance claim.

GPU work has two gates:

1. independent operator conformance against reviewed CPU fixtures; then
2. a nonlinear-solver architecture spike followed by a separate selection review.

No attractive image, compiled shader, dispatched pass, or matching aggregate norm can
substitute for cell/face/residual conformance and the mandatory numerical gates.

## 2. Resource and command ownership

There are two deliberately separate future hosts: a removable surface-free research
harness for WP7--WP8 and the existing desktop application for WP9--WP10 integration.
The H **numerical** modules own solver resources but never acquire or retain a host
queue. The normative ownership boundary is:

| Owner | May own | Must not own or do |
| --- | --- | --- |
| Headless H research harness, WP7--WP8 only | Its research-only instance, surface-free adapter, device, queue, encoder creation, submission, polling, staging-map/readback lifecycle, run-card loop, and evidence writer | Window, surface, presentation, renderer, desktop frame lifecycle, or shipped application role |
| Desktop host, future WP10 topology | Adapter, device, queue, surface, frame acquisition/scheduler, normal-frame encoder, upload ordering, finish/submission, and presentation | H iteration state or equation-specific buffers |
| H GPU numerical modules | Mutable solver buffers, compute pipelines, bind groups, work buffers, accepted/trial state, iteration metadata; encode into an encoder supplied by the active host | Surface, adapter/device/queue lifetime, submission, presentation, input sampling, renderer mutation |
| Renderer | Render pipelines and derived presentation textures/views; GPU-object-free accepted-state metadata | Mutable solver state, H stepping, input events |
| Diagnostics | Named reduction outputs and bounded staging buffers for an explicit request | Routine field readback or hidden solver control |
| CPU oracle | CPU-only state, residuals, checkpoints, comparisons | Any GPU or surface ownership |

The existing `liquid-light-gpu::GpuContext::new(window)` is surface-bound and is not a
headless factory. WP7 therefore plans a distinct host module inside the removable
`liquid-light-h-research` crate. That harness consumes versioned run cards, performs
surface-free adapter/device admission, owns all research submission/poll/map operations,
and emits the common evidence schema. It supplies borrowed device/queue access and a
host-created encoder to the separately authored H kernel modules; acquisition and
equations remain separate modules even though both are deleted with the crate. This is
a development harness, not another shipped application, and no harness is created by
this planning task. A harness run uses one selected adapter/device and is not run as a
second concurrent graphics stack beside the desktop.

The normal desktop path later evolves toward one desktop-created encoder containing,
in order, an admitted H step, accepted-state diagnostic/render derivation, and render
pass; the desktop then finishes and submits once before presentation. `wgpu` command
encoders can record compute, render, and transfer operations before producing one
command buffer, which fits this ownership boundary. The current renderer-owned queue
upload, encoder, finish, and submission are known integration seams and change only in
WP10 after the H backend passes earlier gates.

A headless WP7 conformance run or WP8 research spike may use harness-owned multiple
submissions, waits, polling, and bounded readbacks. Every such use records its
diagnostic rationale. The path is isolated from normal frames and must be deleted or
superseded before any production work unless a later ADR explicitly retains it. Its
ability to submit establishes no desktop or production frame-submission design.

## 3. Solver-native storage decision

Use storage buffers for authoritative cell, x-face, y-face, scalar-border, residual,
reduction, and work arrays. A grid contract maps `(i,j)` and face orientation to one
linear identity; each interior face occupies exactly one slot. Both adjacent cells load
that slot. Boundary face slots are constructed as exact zero or omitted through a
closed-face catalog that cannot dispatch a writable exterior value.

Storage textures are rejected as authoritative solver state because they obscure the
single shared-face object, complicate block/Krylov operations and reductions, and tie
the solver to sampling/format semantics. They remain appropriate **derived** outputs:
after a step is accepted, a compute pass transforms a selected field into a read-only
render/export texture. That texture carries the accepted-state ID and cannot alias a
trial buffer. Its renderer-facing metadata remains GPU-object-free; the desktop brokers
the matching borrowed texture view after the derive pass. The renderer never accesses
mutable solver buffers.

This plan does not choose alignment, struct packing, buffer stride, binding layout,
texture format, or a second precision. WP7 must validate requested buffer sizes,
bindings, workgroup limits, and storage access on the named Iris Xe adapter before
admitting a fixture.

## 4. GPU operator-conformance gate

Each operator is first implemented as an independently dispatchable research kernel or
small pass group. Tiny fixtures supply exact inputs from the run card. Output is copied
to a bounded staging buffer only when the conformance request names the kernel and
fields. Comparisons retain CPU `f64`, CPU-rounded-to-`f32` where meaningful, raw GPU
`f32`, units, indexing, and operation/reduction identity.

“Independently” is normative: WGSL kernels are separately authored from the written
specification and may not be emitted by, include, translate, or call CPU executable
operator/residual logic. The shared layer is limited to declarative schemas, units,
canonical indices/orientations, plain fixture inputs, reduction-tree descriptions, and
diagnostic/result names. Expected outputs name an analytic/hand calculation,
conservation identity, manufactured oracle, HDA-003 fixture, or another independently
reviewed source. CPU/GPU agreement without such a third anchor is not by itself a
correctness claim. WP7 records a source dependency/call-graph review before its first
conformance disposition.

| Kernel/pass | Authoritative input and output | Required conformance evidence |
| --- | --- | --- |
| Cell/face interpolation | Cell arrays and one x/y-face catalog -> arithmetic/harmonic or specified face coefficients | Boundary, corner, constant-state, symmetry, positivity, and fixed-gap fixtures; every face reported once |
| Gradient | Cell scalar -> oriented face gradient | Linear/constant analytic fields, closed-boundary handling, units, and indexing |
| Divergence | one shared oriented face array -> cell divergence or integrated face sum | Interior cancellation, exact exterior zero, summation-by-parts pair with gradient |
| Shared-face integrated flux | prescribed state/coefficient fields -> one `Delta mathcal V_f` per face | HDA-003 awkward-step fixture, identical adjacent-cell bit pattern, opposite signs, no cell-rate input |
| Variable-coefficient operator | cell scalar plus positive face coefficient -> cell result | Symmetry/sign diagnostics, constant coefficient reduction, gauge/nullspace tests |
| Chemical potential | Schedule R trial `q1`, prescribed gap, quadrature data -> `R_mu` constituents | fixed-gap quartic divided difference, equal-state limit, gradient energy, moving-gap comparisons |
| Free-energy terms | accepted/trial state -> cell energies and declared reductions | exact fixed-gap chain identity within arithmetic evidence; term-by-term values, not aggregate only |
| Fixed-gap quartic divided difference | old/new phase -> denominator-free value | equal/unequal state fixtures, CPU-rounding comparison, no approximate quadrature |
| Moving-gap quadrature | old/new `(q1,b)` path and eight-node/panel controls -> discrete-gradient contributions and chain defect | every panel/refinement decision, raw quadrature result, nonconvergence and maximum-work failures |
| Schedule R residual | prescribed step plus `3N+1` trial -> four residual blocks | block-by-block CPU comparison, raw units, border/gauge rows, shared total flux identity |
| Norm/inventory reductions | named array and reduction-tree ID -> scalar diagnostics | leaf order and association, empty/one/multi-workgroup cases, inventory/energy terms kept separate |
| Diagnostic packing | accepted state plus requested fields -> bounded staging/derived-view payload | field ID, units, state ID, strides, no trial-state alias, round-trip fixture |

The conformance report does not assume bitwise CPU/GPU equality. Thresholds are
preregistered per operation only after `f32` roundoff floors, grid/time refinement,
nonlinear tolerance, and moving-gap quadrature defect have been measured separately.
A mismatch must be classified as indexing, arithmetic/order, boundary, interpolation,
reduction, quadrature, or specification error before any threshold is relaxed.

### 4.1 Bounded readback policy

Permitted readbacks are:

- complete fields only for tiny named conformance fixtures;
- small diagnostic/reduction records for admitted research runs;
- failure snapshots explicitly requested by a run card; and
- export payloads in a later explicitly authorized task.

Each records requested fields, byte range, reason, submission/state ID, adapter/backend,
and run-card hash. Routine desktop rendering, convergence control in the eventual
GPU-resident solver, and renderer access do not justify evolving-field readback. A
mapped staging buffer is unavailable to GPU work while CPU-mapped, so the spike must
make staging lifetime and wait/poll behavior explicit rather than treating readback as
free synchronization.

## 5. Nonlinear-solver architecture comparison

The approved Schedule R equations remain the system being solved. An iteration may
serve as globalization, linearization, or preconditioning, but an accepted state must
satisfy the exact `3N + 1` residual and all gates. No option may replace integrated
continuity with a rate projection or create a second phase-transport flux.

| Option | Passes and synchronization | Readback / termination | Preconditioning and bordered block | Shared-flux and diagnostic behavior | Principal risk and disposition |
| --- | --- | --- | --- | --- | --- |
| CPU-controlled Newton; GPU residual/Jacobian work | Upload trial; dispatch derived fields, face flux, residual, reductions; finite-difference columns require many residual dispatch groups; submit/wait per trial or batch | Scalar/full tiny output per iteration; CPU can stop and line-search explicitly | CPU dense solve can retain all `3N+1` rows and gauge; only tiny grids | Most transparent ordering and failure evidence; shared face can be inspected | High synchronization/readback and not GPU-resident normal operation. **Bounded WP8 spike hypothesis only.** |
| Fixed-count GPU-resident nonlinear iterations | Predetermined residual, update, domain-check, and masked-iteration passes in one/few submissions | No routine readback; termination is active-mask/final reduction, so failure must survive to result | Needs a GPU-suitable update solve or stationary iteration; border must be explicit | Can retain shared flux and diagnostics if every pass reads one face array | Fixed count can hide divergence or turn a solver aid into a changed schedule. Compare, do not select yet. |
| Matrix-free Newton--Krylov | Residual plus analytic or finite-difference `Jv`; repeated dot/norm/reduction and vector passes per Krylov/Newton iteration | GPU scalar flags and device-side iteration state avoid full readback; bounded diagnostic readback | Requires effective block/preconditioner and a gauge-aware `3N+1` action | Exact residual can remain acceptance authority; face array reused for each residual | Nested convergence, reduction reproducibility, and preconditioner complexity may obscure faults. Candidate after operator conformance, not first kernel work. |
| Picard / defect-correction | Repeated coefficient-freeze, pressure/phase/update passes | Fixed or device-flagged iterations; final exact-residual evaluation required | Easier scalar/variable-coefficient subsolves; may seed Newton or precondition | Valid only if final accepted state satisfies Schedule R with one shared flux | Easy to mistake the aid for Schedule S/D or a new split method. May initialize/precondition; cannot define acceptance by its own defect alone. |
| Multigrid or block preconditioning | Level construction, smooth, restrict, coarse solve, prolong, and border handling; multiple passes per application | Normally GPU-resident with convergence scalars | Potentially essential at scale; variable coefficients, CH block, pressure nullspace, and `lambda_p` need separate treatment | Can preserve residual semantics if only a preconditioner | Large implementation surface before correctness. Spike only after matrix-free/block evidence shows need. |
| Direct bordered treatment | Retain pressure and `lambda_p`, apply/solve bordered block explicitly | Diagnostics expose gauge row and multiplier directly | Faithful but requires a saddle/bordered solver or preconditioner | Strongest traceability | Baseline for the spike's algebraic comparison. |
| Gauge elimination / nullspace projection | Work in mean-zero pressure coordinates or apply a projector, reconstruct pressure | Fewer explicit border operations; still report gauge and compatibility | Must prove a bijection/equivalence and preserve every continuity row | Can be valid only with exact integrated representation and diagnostic reconstruction | Projection can conceal incompatibility or silently drop a row. Admit only after an equation-level equivalence test against the bordered oracle. |

### 5.1 Bounded WP8 hypothesis

WP8 begins with the CPU-controlled/tiny-grid option because it makes the exact residual,
line search, border, domain failures, and per-kernel output observable. The purpose is
to measure architectural facts: dispatch dependency graph, state-buffer swaps,
submission/wait requirements, Jacobian feasibility, and diagnostic completeness.

WP8 does **not** select that option for WP9. Its exit review must choose one bounded
GPU research solver or conclude that the required preconditioner/border work is not yet
specified. Selection criteria are residual fidelity, shared-flux preservation, failure
awareness, diagnostic coverage, Iris Xe portability, GPU residency of evolving state,
and removability—not speed. If no option meets them, WP9 remains blocked.

## 6. Dependency graphs for a trial step

### 6.1 Normal-frame target

```text
accepted state + admitted prescribed step
  -> encode Schedule R attempt into host encoder
  -> device-resident success/failure record + accepted/trial swap decision
  -> derive requested diagnostic/render views from accepted state only
  -> encode renderer
  -> host finish/submit/present
  -> asynchronous explicit step outcome and optional bounded diagnostic result
```

This target requires device-resident iteration/termination and is **not** promised by
the WP8 CPU-controlled spike.

If the spike supports only CPU-controlled multi-submit solving, desktop use is limited
to a deliberately entered paused diagnostic session. It completes outside the normal
frame, publishes a single accepted state or explicit failure, and then returns to
ordinary presentation. It is not a per-frame `SimulationBackend` implementation and
does not satisfy the normal-frame target.

### 6.2 Research exception

```text
versioned run card
  -> surface-free headless harness acquires research adapter/device/queue
  -> harness creates encoder and asks H numerical module to record bounded work
  -> harness finishes/submits
  -> harness explicitly waits/polls, maps, and performs requested bounded readback
  -> CPU chooses line-search/next trial
  -> repeat or emit common-schema evidence and reason-coded failure
  -> never create a surface or enter renderer/desktop normal-frame paths
```

The research harness is the host for this path and owns its research-only instance,
adapter, device, queue, encoders, submissions, polling, mapping, and readback. H
numerical modules supply solver resources plus encodable work/state transitions and do
not submit. The harness has no `winit`, surface, presentation, renderer, desktop, or
`SimulationBackend` dependency; it consumes the common run card and emits the common
evidence schema. It remains removable with the H research crate. The exception cannot
be invoked by routine performer input, and its multi-submit behavior is not evidence
for the normal desktop frame architecture.

## 7. Required diagnostics and failure propagation

Every GPU attempt must be capable of exposing:

- raw/scaled residual by block and global norm;
- integrated-continuity certificate and measured assembled residual;
- phase inventories, `q0 + q1 - b`, bounds/domain predicates, and nonfinite flags;
- fixed-gap energy/dissipation or moving-gap raw work plus chain defect;
- pressure gauge mean and `lambda_p`;
- quadrature panels/work/nonconvergence;
- nonlinear/linear iteration counts, update norm, globalization state, and reason code;
  and
- accepted-state versus unchanged-old-state identity.

Device error scopes, lost-device/surface conditions, validation errors, pipeline
creation failures, map/readback failures, iteration caps, nonfinite results, and domain
failures remain distinct. A surface error must not be reported as a numerical solver
failure; a solver failure must not be repaired by rendering the trial state.

## 8. Diagnostic rendering boundary

Derived scientific views may cover gap, `q1`, phase fraction, chemical potential,
mean-zero pressure, face-flux magnitude/direction, continuity residual, inventories,
energy/dissipation/work/chain defect, gauge multiplier, and convergence/failure. A
view is produced from one accepted state or labeled failure record and never mutates
the simulation.

No production optics, caustics, pigment color, or visual-reference scoring is in this
plan. Diagnostic colors/scales are scientific metadata only. WP12 numerical gates
precede any later optical work.

## 9. Primary implementation references and limitation

The workspace-pinned [`wgpu 30.0.1` command encoder](https://docs.rs/wgpu/30.0.1/wgpu/struct.CommandEncoder.html)
documents combined compute, render, and transfer recording followed by finish, while
the exact-version [`Queue`](https://docs.rs/wgpu/30.0.1/wgpu/struct.Queue.html)
documents uploads and command-buffer submission;
[`Buffer`](https://docs.rs/wgpu/30.0.1/wgpu/struct.Buffer.html) documents mapped-buffer
exclusivity and mapping behavior. The normative portable shader language is the
[W3C WGSL specification](https://www.w3.org/TR/WGSL/). These sources establish API and
language capabilities only. They permit host-supplied encoding and a surface-free
research loop; they do not show that the repository already has either ownership
topology and do not establish Candidate H energy, convergence, performance, or moving-
gap correctness.

## 10. Gate outcome

GPU operator work may begin only after oracle readiness. GPU solver work may begin only
after every listed operator has conformance evidence and the numerical call-graph
independence check passes. WP9 remains blocked until the WP8 review selects a bounded
research solver without altering Schedule R. Desktop integration remains blocked until
WP9 passes its numerical acceptance subset; the WP10 ownership migration is not a
prerequisite for the surface-free WP7--WP8 harness.
