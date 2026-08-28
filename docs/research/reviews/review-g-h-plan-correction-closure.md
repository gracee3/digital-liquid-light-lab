# Review G: Candidate H Plan-Correction Closure

**Review type:** targeted independent architecture and numerical-planning closure audit

**Review baseline:** `15c9bcbe177b0583ba4313247aedb598297d8992`

**Source branch:** `planning/h-disposable-implementation-plan-corrections`

**Review branch:** `review/h-plan-correction-closure`

**Date:** 2026-08-28

**Scope:** HPA-003, HPA-004, HPA-006, HPA-007, HPA-008, HPA-009,
HPA-010, and HPA-011 only

## 1. Disposition

All eight `REQUIRED-CORRECTION` findings from
[Review F](review-f-h-disposable-implementation-plan.md) are **`CLOSED`** at the
planning-document level. The corrected packet supplies normative and gate-enforceable
CPU/GPU numerical independence, a reproducible finite-difference Jacobian contract, a
valid delayed serial `faer` feature posture, a project-owned dense-linear-solve result
contract, mandatory durable evidence promotion, a removable surface-free GPU research
harness, a complete later desktop ownership migration, and pre-assembly rejection of
unsupported unequal-area geometry.

Review F's HPA-013 remains **`OPEN-EMPIRICAL-RISK`**. Nothing in these documentation
corrections establishes nonlinear convergence, moving-gap conditioning, useful WGSL
`f32` conformance bounds, GPU-solver viability, performance, visual quality, or
production suitability.

This review establishes readiness only for a separately bounded handoff concerning the
first CPU residual/Jacobian slice. It does not authorize implementation, dependency
addition, factorization or Newton work, GPU work, a harness, renderer migration,
pigment, performance measurement, visual scoring, H/M comparison, or production-solver
selection.

## 2. Audit boundary, inputs, and preflight

The audit began in a new isolated worktree after confirming that the source worktree
resolved to the exact baseline and that both source and review worktrees had clean
tracked/index states. The repository and build output are on `/dev/nvme0n1p4`.
Preflight reported 11 GiB available and 7,112,850 free inodes, above the required
5 GiB validation floor. No cleanup was performed.

The central evidence was read as a linked packet:

- Review F and the
  [plan-audit correction record](../implementation/h-plan-audit-correction-record.md);
- the corrected [main implementation plan](../implementation/h-disposable-implementation-plan.md),
  [CPU oracle plan](../implementation/h-reference-oracle-plan.md),
  [GPU plan](../implementation/h-gpu-conformance-and-solver-plan.md),
  [run-card/evidence contract](../implementation/h-run-card-and-evidence-contract.md),
  and [work-package gates](../implementation/h-work-packages-and-gates.md);
- [ADR 0008](../../adr/0008-candidate-h-research-implementation-boundaries.md),
  the [README](../../../README.md), and the [roadmap](../../roadmap.md);
- the [common continuum contract](../mathematics/common-continuum-contract.md),
  [Candidate H continuum specification](../mathematics/candidate-h-continuum-spec.md),
  five-document [discrete packet](../numerics/h-discrete-readiness-review.md),
  [Reviews C](review-c-h-discrete-numerics.md),
  [D](review-d-h-discrete-correction-closure.md), and
  [E](review-e-hda003-integrated-continuity-closure.md), and the
  [discrete correction record](../numerics/h-discrete-audit-correction-record.md); and
- the root [workspace manifest](../../../Cargo.toml), toolchain and validation files,
  all crate manifests, [`SimulationBackend`](../../../crates/liquid-light-sim/src/lib.rs),
  [`GpuContext`](../../../crates/liquid-light-gpu/src/lib.rs),
  [`Renderer`](../../../crates/liquid-light-render/src/lib.rs), and
  [desktop composition](../../../apps/liquid-light-desktop/src/main.rs).

The exact correction range from Review F's commit
`cc4da9df070f8ed33a4b5a74f8e8c977abec822b` to the review baseline changes only the
five implementation-planning documents, ADR 0008, the new correction record, README,
and roadmap. Review F itself is unchanged. No JPEG was opened, copied, staged, tracked,
enumerated, or modified.

## 3. Independent repository and exact-version checks

### 3.1 Stage 0 topology

Repository source confirms the corrected inventory:

```text
desktop App/Running
  -> creates window
  -> constructs surface-bound GpuContext
       Instance + Surface + Adapter + Device + Queue + configuration
  -> constructs Renderer with Device
       shader + initialized uniform buffer + bind group + pipeline
  -> on each frame acquires SurfaceTexture and view
  -> advances AnalyticPreviewBackend on fixed CPU steps
  -> calls Renderer::render
       Queue::write_buffer
       Device::create_command_encoder
       render-pass encoding
       encoder.finish
       Queue::submit
  -> calls Queue::present(surface texture)
  -> resize calls Surface::configure through GpuContext
```

There is no current H backend, compute encoding, diagnostic copy, buffer mapping, GPU
polling, or texture-upload path. The existing renderer does own the current uniform
buffer queue write and render encoder/submit path. The corrected plan accurately labels
desktop-owned normal-frame encoding/submission as a future WP10 migration, not current
repository state.

### 3.2 Exact `faer 0.24.4` metadata

The audit ran `cargo info faer@0.24.4` without adding a dependency or changing any
repository file, then inspected the downloaded exact-version crate manifest. Both
records report:

```text
default = ["std", "rayon", "sparse-linalg", "rand", "npy"]
linalg = []
std = [faer-traits/std, pulp/std, gemm/std, nano-gemm/std,
       libm/arch, private-gemm-x86]
rayon = [rayon, gemm/rayon, private-gemm-x86?/rayon, spindle]
sparse-linalg = ["sparse", "linalg"]
```

The exact [docs.rs feature record](https://docs.rs/crate/faer/0.24.4/features) also
lists `linalg`. It is therefore both a Rust module name and a valid empty Cargo feature.
The proposed declaration

```text
default-features = false
features = ["std", "linalg"]
```

is syntactically valid and does not enable `rayon`. Exact source for
[`faer::Par`](https://docs.rs/faer/0.24.4/faer/enum.Par.html) makes `Par::Rayon`
conditional on that feature; with it absent, sequential `Par::Seq` is the only compiled
variant. The high-level partial-pivot factorization consults global parallelism, so the
future WP3 probe must still demonstrate the plan's explicit serial policy and resolved
feature graph rather than infer it from prose. That obligation is already normative.

The canonical Codeberg project page, which Review F recorded as inaccessible during
its run, was accessible during this audit. This changes no exact-version feature or API
finding and supplies no maintenance or performance claim. Official exact-version
crate metadata and docs.rs were sufficient for the closure decision.

## 4. Closure matrix

| Finding | Corrected locations | Reproduced check | Status | Remaining risk | Another correction? |
| --- | --- | --- | --- | --- | --- |
| HPA-003 | [Main plan 4.1](../implementation/h-disposable-implementation-plan.md#41-shared-research-contract); [GPU plan 4](../implementation/h-gpu-conformance-and-solver-plan.md#4-gpu-operator-conformance-gate); [WP1, WP2, WP5, WP7](../implementation/h-work-packages-and-gates.md#3-wp1-shared-run-card-grid-and-diagnostic-contract); ADR 0008 decisions 2–3 | Shared declarative data are enumerated; shared/generated executable numerics and self-generated expectations are prohibited; third anchors and source/call-graph reviews are gate conditions. | `CLOSED` | Future source and fixture provenance still require review at WP2/WP7. | No plan correction. |
| HPA-004 | [Oracle 3 and 5.1](../implementation/h-reference-oracle-plan.md#51-versioned-finite-difference-contract); [run-card 5](../implementation/h-run-card-and-evidence-contract.md#5-solver-controls-and-acceptedfailed-result); [WP2](../implementation/h-work-packages-and-gates.md#4-wp2-cpu-discrete-operators-and-exact-residualjacobian-verification) | Reconstructed packing, scaling, representable steps, unequal-step central and one-sided formulas, doubled-point admission, bounded retries, evidence, and failure paths. | `CLOSED` | Engineering perturbations and diagnostic thresholds require later calibration. | No plan correction. |
| HPA-006 | [Oracle 7–8](../implementation/h-reference-oracle-plan.md#7-dependency-assessment); [WP2–WP3](../implementation/h-work-packages-and-gates.md#4-wp2-cpu-discrete-operators-and-exact-residualjacobian-verification); ADR 0008 decision 3 | Exact crate metadata proves `linalg` is valid; WP1/WP2 exclude factorization dependencies; WP3 disables defaults, excludes Rayon, requires serial execution and resolved-feature evidence. | `CLOSED` | The future dependency/API/license probe may reject `faer`; that is the planned gate, not an ambiguity. | No plan correction. |
| HPA-007 | [Oracle 6.1](../implementation/h-reference-oracle-plan.md#61-project-owned-linear-solve-admission-contract); [run-card 7](../implementation/h-run-card-and-evidence-contract.md#7-diagnostic-vocabulary); [WP3](../implementation/h-work-packages-and-gates.md#5-wp3-cpu-fixed-gap-schedule-r-oracle) | Stable outcomes, norm formulas, pivot/permutation evidence, backward error, condition provenance, and unavailable-diagnostic behavior are explicit. | `CLOSED` | Admission thresholds and useful rank/conditioning indicators remain empirical calibration tasks. | No plan correction. |
| HPA-008 | [Evidence 6.1](../implementation/h-run-card-and-evidence-contract.md#61-mandatory-durable-decision-capsule); [WP5, WP6, WP8, WP12](../implementation/h-work-packages-and-gates.md#7-wp5-manufactured-solution-and-numerical-admission-suite); ADR 0008 decision 9 | Promotion is mandatory before evidence supports a pass or decision; capsule contents and unrecoverable-artifact failure semantics are normative. | `CLOSED` | Each future promotion still needs provenance, licensing, size, and adequacy review. | No plan correction. |
| HPA-009 | [GPU 2 and 6.2](../implementation/h-gpu-conformance-and-solver-plan.md#2-resource-and-command-ownership); [WP7–WP8](../implementation/h-work-packages-and-gates.md#9-wp7-gpu-operator-conformance-kernels); ADR 0008 decision 6 | A removable H-crate host owns surface-free acquisition, encoding, submit, poll, map, readback, run cards, and evidence; no desktop/renderer migration is prerequisite. | `CLOSED` | Actual Iris Xe surface-free acquisition and mapping behavior remain WP7 evidence. | No plan correction. |
| HPA-010 | [Main plan 3.2 and 4.4](../implementation/h-disposable-implementation-plan.md#44-desktop-diagnostic-integration); [WP10](../implementation/h-work-packages-and-gates.md#12-wp10-desktop-diagnostic-integration); ADR 0008 decisions 5–6 | Current queue upload/encoder/submit ownership matches source; every future acquire/configure/create/upload/resize/encode/copy/submit/poll/present operation has a host disposition. | `CLOSED` | Exact Rust API and whether a generic refactor survives H removal remain WP10 review choices. | No plan correction. |
| HPA-011 | [Run-card 3](../implementation/h-run-card-and-evidence-contract.md#3-shared-geometry-and-state-meanings); [WP1](../implementation/h-work-packages-and-gates.md#3-wp1-shared-run-card-grid-and-diagnostic-contract); ADR 0008 decision 9 | Schema v1 accepts only uniform equal-area Cartesian cells; `hx != hy` is allowed; unequal/nonuniform geometry rejects before state or residual assembly with a stable code and evidence. | `CLOSED` | A future parser and negative fixture must demonstrate the rule. | No plan correction. |

The correction record's eight `CORRECTED-PENDING-TARGETED-VERIFICATION` rows all point
to the normative sections represented above. This review supplies the requested
document-level verification; it does not edit that independent record.

## 5. Finding-by-finding closure reasoning

### 5.1 HPA-003 — CPU/GPU numerical independence: `CLOSED`

**Review F requirement.** Separate permissible declarative sharing from separately
authored executable CPU and GPU numerics; prohibit common generated kernels and
self-generated expectations; make independent anchors and a dependency review enforceable.

**Corrected evidence.** Main-plan section 4.1 and ADR 0008 decision 2 enumerate the
shared semantic layer: units, names, schema, dimensions, canonical indexing and
orientation, plain transfer data, trace/fixture inputs, reduction descriptions, and
diagnostic/result vocabulary. They prohibit either numerical path from calling,
including, generating, macro-expanding, translating, or deriving from one shared
executable interpolation, gradient, divergence, coefficient, flux, quadrature, energy,
residual, or reduction implementation. Expected values from the routine under test are
also prohibited.

The rule is enforceable through package gates:

- WP1 may contain no executable numerical operator or dual-output generator;
- WP2 reviews the CPU dependency/call graph and independent analytic entries;
- WP5's continuum manufactured generator may call neither the CPU finite-volume path
  nor a future GPU kernel;
- WP7 requires separately authored WGSL, expected-value provenance, a source
  dependency/call-graph audit, and a third anchor where practical.

Hand-computable microgrids, analytic constant/rest states, conservation and paired-face
cancellation, the independent manufactured solution, and HDA-003 regressions are
mandatory anchor families. CPU/GPU agreement alone is explicitly insufficient.

**Remaining defect / correction.** None in the plan. A future implementation can still
violate the rule, but WP2/WP7 cannot pass without source and fixture-provenance evidence.

### 5.2 HPA-004 — finite-difference Jacobian: `CLOSED`

**Review F requirement.** Replace discretionary finite-difference choices with a
versioned, deterministic, domain-aware contract whose packing, scaling, stencils,
evidence, and failures two implementers can reproduce.

**Independent reconstruction of `h-fd-jacobian-v1`.** For `N` cells, columns are
packed exactly as

```text
[q1_next[0..N], mu_bar_Q[0..N], p[0..N], lambda_p]
```

and residual rows exactly as

```text
[R_mu[0..N], R_phase[0..N], R_cont[0..N], R_gauge].
```

With serialized positive diagonal scales,

\[
y=D_x^{-1}x,\qquad
\widehat R(y)=D_R^{-1}R(D_xy),\qquad
\widehat J=D_R^{-1}JD_x.
\]

The variable scales are `B` for `q1_next`, `P_r` for chemical potential and pressure,
and `B/T_r` for `lambda_p`. The residual scales are `P_r`, `B/T_r`, `B|C|`, and
`P_r|Omega|` for the four row blocks. Any substituted characteristic scale must be
positive, unit-tagged, serialized, and independently sourced.

For scaled component `y_j`, the requested step is

\[
h_{{\rm req},j}=\max\{a_j,r_j\max(1,|y_j|),u_j\operatorname{ulp}(y_j)\},
\]

with run-card values by block and a serialized bounded multiplier order. Each addition
or subtraction is performed once; the realized point, realized displacement, and bit
pattern—not the requested value—enter the formula. A rounded-back point moves to the
adjacent representable value in the requested direction and records that substitution.

At the first multiplier that permits a stencil, selection is deterministic:

1. use the displayed unequal-realized-step second-order central formula when both
   one-step directions are usable;
2. otherwise use the displayed second-order nonuniform forward formula only when two
   distinct admissible positive points exist;
3. otherwise use its displayed sign-reflected backward formula only when two distinct
   admissible negative points exist;
4. otherwise advance through the bounded multiplier list, then reject as
   `fd-no-admissible-stencil`.

The second one-sided point is independently materialized from requested displacement
`2m h_req`; it must be finite, distinct from base and first point, and pass the same full
pre-assembly and residual-domain admission. There is no first-order fallback, clipping,
projection, or state repair. Trial `q1` must preserve every active phase, positive-gap,
AVF line-state, and constitutive-domain requirement; diagnostic-only bounds remain
diagnostic. Chemical potential, pressure, and gauge entries are finite but otherwise
unbounded, and pressure is perturbed directly rather than projected through the gauge.

Nonfinite point/column, exhausted representability, domain rejection, cancellation,
and step-sensitivity failures are stable outcomes. Evidence records every requested
component, attempt, realized step and bit pattern, point outcome, selected stencil,
formal order, metric, column, and rejection reason. Independent direct-residual
Jacobian-vector sequences, selected analytic derivatives, step-size studies, and
near-domain/intentional failure cases do not use the assembled column as their reference.

**The 1,539-call check.** At the routine `16 x 16` ceiling,

\[
N=256,\qquad m=3N+1=769,\qquad 1+2m=1539.
\]

That count is consistent with Review F's explicitly scoped “base plus full central”
estimate: one base residual and two successful samples for every column. A successful
second-order one-sided column also needs two usable same-side samples. It is not a
universal call ceiling: rejected sampled points, multiplier retries, and the separately
required adjacent-step sensitivity studies can require more residual evaluations. The
documents do not misstate 1,539 as such a ceiling.

**Remaining defect / correction.** None. Perturbation values and calibrated
cancellation/sensitivity admission remain project-owned hypotheses exposed through the
resolved run card and calibration identity, as Review F required; they are not universal
numerical guarantees.

### 5.3 HPA-006 — dependency timing and serial `faer`: `CLOSED`

**Review F requirement.** Keep WP1/WP2 free of an unused numerical dependency, defer
`faer` until WP3, make exact feature and serial policy reviewable, retain one concrete
fallback trigger, and avoid a cross-platform bitwise claim.

**Corrected evidence and exact-feature result.** WP1/WP2 expressly use only a
project-owned row-major dense array, perform no factorization or Newton step, and add
neither `faer` nor `nalgebra`. WP3 is the first package permitted to propose a numerical
dependency or factor a Jacobian. The repository baseline contains no `faer` manifest,
lockfile, or source entry.

As reproduced in section 3.2, `linalg` is a valid Cargo feature in exact `faer 0.24.4`.
The planned disabled-default `std`/`linalg` declaration excludes `rayon`, sparse,
sparse-linear-algebra, random, and NPY features. WP3 must pin the reviewed version,
review license/API/MSRV/failure observability, require serial project execution, and
record the actual resolved graph and thread policy. `nalgebra 0.35.0` is reviewed only
if that exact minimal `faer` probe cannot build, remain serial, expose required
factor/permutation evidence, or pass the singular/nonfinite/backward-error probes; the
two libraries cannot be carried speculatively.

The replay claim is deliberately narrow: same source, resolved run card, clean-state
predicate, toolchain/target, dependency and feature graph, serial policy, CPU arithmetic
environment, and reduction identities. A different platform or floating environment
is a new evidence identity, not promised bitwise equality.

**Remaining defect / correction.** None. Whether the future probe accepts `faer` is a
WP3 decision, and no dependency adoption is authorized here.

### 5.4 HPA-007 — dense LU and conditioning evidence: `CLOSED`

**Review F requirement.** Define a stable project result independent of library return,
including finite inputs/factors/solution, singular/rank behavior, residual and backward
error, pivot and conditioning provenance, unavailable diagnostics, and calibrated gates.

**Corrected evidence.** `h-dense-linear-result-v1` returns exactly one stable outcome:

```text
linear-input-nonfinite
linear-factorization-failed
linear-singular-or-rank-deficient
linear-solution-nonfinite
linear-residual-excessive
linear-required-diagnostic-unavailable
linear-solve-admissible
```

The wrapper checks the scaled matrix and right-hand side before factorization and the
exposed permutation, factors/pivots, solution, and reconstructed residual afterward.
It distinguishes API/runtime factor-object failure from the project's calibrated rank
predicate. Missing required evidence is an explicit failure rather than zero or absent
success metadata. Only `linear-solve-admissible` can provide a Newton update, which
still faces nonlinear/domain admission.

The evidence quantities are mathematically fixed for the actual scaled system:

- matrix, right-hand-side, and solution infinity norms;
- exposed permutation/pivot sequence and permutation validity;
- minimum and maximum absolute pivots;
- calculated pivot ratio and element growth, each labeled a heuristic rather than a
  condition number;
- absolute residual `||A delta - r||_inf`;
- normalized backward error
  `||A delta-r||_inf/(||A||_inf ||delta||_inf+||r||_inf)`, with its exact-zero
  denominator convention; and
- a tagged condition estimate containing method/value/provenance or explicit
  `not-computed` reason.

The run card identifies required diagnostics and their calibration record. Library
success alone cannot produce project success, and no uncalibrated universal tolerance
is asserted.

**Remaining defect / correction.** None. Threshold calibration and the practical
quality of a condition/rank warning remain later empirical work, not missing result
semantics.

### 5.5 HPA-008 — durable evidence promotion: `CLOSED`

**Review F requirement.** Keep ordinary raw runs untracked but prohibit a passed gate,
architecture choice, or numerical claim from relying on evidence that can disappear.

**Corrected evidence.** Raw attempts remain under untracked
`target/h-research/evidence/`. Before any run supports a passed gate, architecture
choice, numerical claim, or WP6/WP8/WP12 disposition, an explicitly authorized
promotion task must commit a tracked capsule under `docs/research/evidence/h/`.
The required contents include:

- exact or canonically serialized resolved run card, canonicalization ID, and hash;
- source commit and dirty-state status;
- toolchain/target, lock identity, versions, and resolved features;
- relevant CPU and GPU adapter/backend/driver identity;
- machine-readable diagnostics with raw and defect-corrected budgets separate;
- all gate outcomes, skips, rejections, and stable failures;
- catalog and reduction-tree identity;
- algorithm-tagged raw-artifact inventory and hashes;
- any small canonical fixture needed for reproduction; and
- durable location, owner/retention class, availability, and hash for each relied-on
  large external artifact.

If raw evidence disappears, the capsule must mark it unavailable. Later work may rely
only on inputs, summaries, fixtures, and details that remain reproducible. If that
surviving record cannot support the conclusion, the gate or decision remains unpassed.
Ordinary exploratory, failed, or bulky runs need not be promoted unless a claim later
depends on them.

**Remaining defect / correction.** None. Capsule adequacy remains a review obligation
for each future decision, which is the intended safety rule rather than optional prose.

### 5.6 HPA-009 — surface-free GPU research harness: `CLOSED`

**Review F requirement.** Assign the headless GPU acquisition/submission seam without a
window, surface, renderer, or desktop migration, and keep it removable with the H
research layer.

**Corrected evidence.** WP7–WP8 use a dedicated headless host module inside the future
`liquid-light-h-research` crate. The host owns its isolated research instance, adapter,
device, queue, encoder creation, finish/submission, polling, staging mapping and bounded
readback, versioned run-card loop, and common-schema evidence writer. It creates no
window or presentation surface and depends on no renderer, desktop, presentation path,
or product `SimulationBackend` lifecycle.

Separately authored H numerical modules own equation-specific buffers, pipelines,
bind groups, and accepted/trial state. They receive borrowed host resources and encode
into a host-created encoder; they do not acquire the GPU or submit. The harness uses one
selected adapter/device for a bounded run, is removed with the H crate, and is not a
second shipped application. Harness multi-submit/wait/readback behavior is explicitly a
diagnostic research exception and supplies no normal-frame architecture evidence.

**Remaining defect / correction.** None. Surface-free acquisition, mapping, and Iris Xe
admission must be demonstrated before WP7 passes, but desktop migration is not an entry
condition for GPU operator conformance.

### 5.7 HPA-010 — renderer/desktop migration: `CLOSED`

**Review F requirement.** Inventory the actual Stage 0 upload/encoding/submission path
and give every current and future GPU operation an explicit later owner while preserving
simulation/render separation and one normal-frame submission.

**Corrected evidence.** The main plan's Stage 0 account matches the code in section 3.1.
The future WP10 table disposes every relevant operation:

| Operation | Future integrated owner/rule |
| --- | --- |
| Instance, adapter, device, queue | Desktop retains the sole integrated context. |
| Surface, configuration, acquisition, surface failure | Desktop. |
| Pipeline/resource creation | Renderer/H own their resources but create them only in host-invoked initialization with borrowed `Device`. |
| Initialization upload | Device-only initialized creation may remain local; every queue or encoded-copy request returns to desktop scheduling. |
| Per-frame buffer or texture upload | Renderer/H prepare immutable payload and destination identity; desktop validates and performs every queue write before encoding/submission. |
| Resize/reconfiguration | Desktop configures the surface and passes GPU-object-free size/format metadata; owners may recreate only their resources. |
| Encoder and compute/derive/diagnostic recording | Desktop creates the encoder; H records simulation/accepted-state derive work into it. |
| Render recording | Renderer records only into the host encoder from derived accepted-state views and metadata. |
| Diagnostic copy/map/poll | Desktop owns explicitly requested integrated diagnostics; the isolated harness owns only research diagnostics. |
| Finish, submit, present | Desktop, with one target normal-frame submission before presentation. |

The renderer cannot receive events, a mutable backend, mutable H buffers, retained
queue, submission, or presentation authority. It sees only derived accepted-state views
plus GPU-object-free metadata and cannot advance or commit simulation. H owns mutable
solver resources but cannot submit or present. Initialization and later uploads cannot
fall through an undocumented renderer queue path.

The migration is WP10-only, after WP9 numerical admission and a separate host-API
review. CPU work and the WP7–WP8 headless harness neither require nor establish it. If
the research solver remains CPU-controlled and multi-submit, desktop use is restricted
to a paused diagnostic session rather than falsely satisfying the normal-frame target.

**Remaining defect / correction.** None. Exact Rust types and the independent value of
a generic host-encoder refactor are intentionally later API/removal decisions.

### 5.8 HPA-011 — supported geometry: `CLOSED`

**Review F requirement.** Remove the positive unequal-area ambiguity and align schema,
fixtures, operators, and rejection evidence with the actual uniform-grid discrete
specification.

**Corrected evidence.** Schema v1 names
`uniform-cartesian-equal-area-v1`: `hx=lx/nx`, `hy=ly/ny`, one common
`|C|=hx*hy`, row-major cells, and separate oriented x/y faces. Rectangular spacing with
`hx != hy` is supported because all cells retain the same area and the discrete packet
defines distinct x/y spacing. Curved, cut-cell, adaptive, non-Cartesian, nonuniform-edge,
per-cell-area, or unequal-area inputs reject during schema validation before state
construction, gap certification, coefficient evaluation, or residual assembly.

The stable reason is `unsupported-grid-unequal-area-v1`; evidence records the geometry
ID and offending field or first mismatched cell. An implementation may materialize a
constant area array internally, but that does not broaden support or attach any
conservation, convergence, compatibility, or accuracy claim to rejected geometry. WP1
turns the former ambiguity into explicit negative fixtures.

**Remaining defect / correction.** None. The parser and rejection evidence remain
future WP1 implementation gates.

## 6. HPA-013 preservation

The correction record retains HPA-013 exactly as **`OPEN-EMPIRICAL-RISK`**. The main
plan and work-package gates still assign evidence as follows:

- WP3–WP5: dense-Newton convergence, fixed/moving-gap conditioning, quadrature,
  manufactured convergence, and admission behavior;
- WP7–WP9: portable WGSL `f32` operator agreement, GPU reductions, nonlinear solver,
  bordered treatment, and preconditioning viability; and
- WP12: the signed numerical disposition and preserved failures.

The risk is neither closed nor downgraded by documentation. A later gate may stop even
when the first residual/Jacobian slice is correct, and no rendering result may offset
that failure.

## 7. Answers to the 22 closure questions

1. **Is CPU/GPU independence normative and enforceable? — Yes.** The prohibition is in
   the main plan and ADR, and WP1/WP2/WP5/WP7 contain concrete source, call-graph, and
   fixture-provenance gates.
2. **Are independent correctness anchors mandatory? — Yes.** Hand microgrids, analytic
   states, conservation/cancellation identities, the manufactured oracle, and HDA-003
   are required anchor families; CPU/GPU agreement alone cannot pass.
3. **Is the finite-difference Jacobian fully reconstructable? — Yes.** Packing, scales,
   requested and realized steps, formulas, selection order, retries, domains, evidence,
   and failures are versioned by `h-fd-jacobian-v1` and resolved run-card controls.
4. **Are second-order one-sided admissibility rules complete? — Yes.** Both first and
   doubled requested displacements must yield distinct, finite, fully admitted residual
   points; otherwise the deterministic multiplier sequence continues and eventually
   fails.
5. **Are realized increments and stencil choices recorded? — Yes.** Evidence includes
   requested components, multiplier attempts, realized values/steps and bit patterns,
   selected stencil/order, every point outcome, metrics, and rejection reason.
6. **Is the 1,539-evaluation count consistent? — Yes, as the stated all-central scope
   estimate.** `m=769` gives `1+2m=1,539`; retries, rejected residual points, and
   sensitivity studies can require more and are not covered by that nominal count.
7. **Are WP1 and WP2 free of `faer`? — Yes.** They add/use no numerical
   factorization dependency and perform no solve.
8. **Is the proposed exact `faer` feature set valid? — Yes.** Exact `0.24.4` crate
   metadata defines `linalg=[]`; disabled defaults with `std,linalg` is syntactically
   valid.
9. **Are default parallel features actually excluded? — Yes in the planned feature
   declaration, subject to the mandatory WP3 graph check.** Neither `std` nor `linalg`
   enables `rayon`; default features are disabled.
10. **Is the serial reproducibility scope honest? — Yes.** It requires a recorded
    serial policy and matching execution provenance but expressly rejects a
    cross-platform bitwise promise.
11. **Is the LU result contract implementable without guessing? — Yes.** Stable result
    codes and mandatory checks distinguish input, factorization, rank, solution,
    residual, unavailable-diagnostic, and accepted outcomes.
12. **Are residual and backward-error diagnostics mathematically defined? — Yes.** The
    absolute infinity-norm residual, normalized backward-error formula and zero
    convention, matrix/RHS/solution norms, and condition provenance are explicit.
13. **Is durable evidence promotion mandatory before reliance? — Yes.** No gate pass,
    architecture decision, numerical claim, or WP6/WP8/WP12 disposition may rely on
    raw `target/` output before a tracked capsule is reviewed.
14. **Is loss of ephemeral evidence handled safely? — Yes.** Loss is recorded; only
    surviving reproducible capsule content may be cited, and an inadequate capsule
    leaves the gate unpassed.
15. **Is the GPU harness genuinely surface- and renderer-free? — Yes.** It has no
    window, surface, presentation, renderer, desktop, or product lifecycle dependency.
16. **Is research harness submission distinguished from frame architecture? — Yes.**
    Its bounded multi-submit/poll/readback loop is a removable exception and supplies
    no normal-frame design claim.
17. **Does the Stage 0 inventory match the code? — Yes.** `GpuContext` is
    surface-bound; the renderer writes its uniform, creates/finishes the encoder, and
    submits; desktop acquires and presents and delegates resize to `GpuContext`.
18. **Is every upload/encode/submit responsibility covered by migration? — Yes.** The
    WP10 assignment covers device/surface acquisition, resource creation, initialization
    and later queue/encoded uploads, resize, compute/derive/render encoding, diagnostic
    copies/polling, finish, submit, and presentation.
19. **Are unequal-area inputs rejected before assembly? — Yes.** They fail schema
    validation as `unsupported-grid-unequal-area-v1` before state, certificate, or
    residual construction, with evidence.
20. **Does HPA-013 remain correctly open? — Yes.** It is explicitly
    `OPEN-EMPIRICAL-RISK` with evidence deferred to WP3–WP5, WP7–WP9, and WP12.
21. **Did any correction introduce an unauthorized scope expansion? — No.** The packet
    remains planning-only, preserves Schedule R and Candidate M, narrows geometry, and
    gates every dependency, GPU, renderer, numerical, and product action separately.
22. **Does any remaining defect block the first CPU residual/Jacobian handoff? — No.**
    All eight document defects are closed. HPA-013 is a later empirical risk and does
    not block a separately authorized WP1/WP2 handoff.

## 8. Source limitations

Exact repository source is authoritative for current architecture. Exact `faer 0.24.4`
crates.io metadata, its downloaded manifest, docs.rs features, and source/API records
were accessible. The Codeberg page was also accessible during this audit, although it
was not needed for feature or API conclusions. No external source was used to claim
Candidate H correctness, convergence, performance, or moving-gap proof. This audit did
not run a numerical experiment or infer future GPU behavior from API capability.

## 9. Validation and preservation

Immediately before repository validation, the filesystem still reported 11 GiB
available and 7,112,756 free inodes. The completed review passed:

- relative-link and fragment validation for every new link;
- `git diff --check` and staged whitespace checking;
- `just validate`, including formatting, all-target workspace checking, all twelve
  workspace unit tests plus documentation tests, and Clippy with warnings denied; and
- a baseline-relative object/path audit proving that only this Review G file changed.

Review F, the Review F correction record, all corrected implementation plans, ADR 0008,
Reviews A–E, the continuum/discrete specifications and correction records, Candidate M,
Rust, WGSL, manifests, lockfile, dependencies, assets, build configuration, and JPEG
paths remain unchanged from the baseline. No file was pushed or merged.

## 10. Formal conclusion

**All Review F required corrections are closed; the plan is ready for a handoff limited to the first CPU residual/Jacobian implementation slice.**
