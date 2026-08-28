# Candidate H Implementation-Plan Audit Correction Record

Status: **Review F bounded corrections incorporated; targeted closure verification pending**

Date: 2026-08-28

Correction baseline: `cc4da9df070f8ed33a4b5a74f8e8c977abec822b`

Authoritative review: [Review F](../reviews/review-f-h-disposable-implementation-plan.md),
baseline blob `e19368543f897d1a341d82d857d194c2cd853f7c`

Correction commits:

- `f5d321057ec6bc7c247a2f7446acf2f0f387d863` —
  `docs: correct Candidate H oracle implementation plan`
- `2fd43641d5e327f96e30e1e7b6cfb69cab645db1` —
  `docs: correct Candidate H GPU integration plan`

This record maps every Review F finding to the corrected planning text. It does not
edit or close Review F, authorize implementation, add a dependency, or establish a
numerical result. Every required correction remains pending a targeted independent
closure review. Review F's empirical risk remains open.

## 1. Finding ledger

| Finding | Review F severity | Disposition | Changed documents and sections | Concise resolution | Remaining uncertainty | Verification status |
| --- | --- | --- | --- | --- | --- | --- |
| HPA-001 | `ACCEPTED` | Preserved | No correction required; repository inventory remains in [main plan 3](h-disposable-implementation-plan.md#3-repository-inventory-at-the-planning-baseline) | The six-crate inventory and actual Stage 0 path remain repository-grounded; the command path is now more explicit without changing the accepted finding. | Repository topology may change only in later authorized work. | `ACCEPTED` |
| HPA-002 | `ACCEPTED` | Preserved | [Main plan 3.1](h-disposable-implementation-plan.md#31-workspace-and-dependency-graph); [work-package coupling budget](h-work-packages-and-gates.md#15-maximum-coupling-budget-across-packages) | One removable H research crate and the acyclic dependency direction remain the plan. | Removal must be demonstrated if implementation is later authorized. | `ACCEPTED` |
| HPA-003 | `REQUIRED-CORRECTION` | Incorporated | [Main plan 4.1](h-disposable-implementation-plan.md#41-shared-research-contract); [ADR 0008 decisions 2–3](../../adr/0008-candidate-h-research-implementation-boundaries.md); [WP1–WP2](h-work-packages-and-gates.md#3-wp1-shared-run-card-grid-and-diagnostic-contract); [WP5–WP7](h-work-packages-and-gates.md#7-wp5-manufactured-solution-and-numerical-admission-suite); [GPU plan 4](h-gpu-conformance-and-solver-plan.md#4-gpu-operator-conformance-gate) | Sharing is limited to declarative semantics and plain data. CPU and GPU numerical code must be separately authored; shared/generated executable operators and self-generated expected values are prohibited. Third anchors and a WP7 call-graph review are mandatory. | A future review must inspect the actual source/dependency graph and fixture provenance. | `CORRECTED-PENDING-TARGETED-VERIFICATION` |
| HPA-004 | `REQUIRED-CORRECTION` | Incorporated | [Oracle plan 5.1](h-reference-oracle-plan.md#51-versioned-finite-difference-contract); [run-card controls](h-run-card-and-evidence-contract.md#5-solver-controls-and-acceptedfailed-result); [WP2](h-work-packages-and-gates.md#4-wp2-cpu-discrete-operators-and-exact-residualjacobian-verification) | `h-fd-jacobian-v1` fixes packing/scaling, requested and realized increments, unequal-step central and one-sided formulas, deterministic retry order, domain and gauge handling, rejection, per-column evidence, directional checks, and sensitivity studies. | Perturbation values and calibrated diagnostic thresholds remain run-card-visible engineering hypotheses to be tested, not universal guarantees. | `CORRECTED-PENDING-TARGETED-VERIFICATION` |
| HPA-005 | `ACCEPTED` | Preserved | [Oracle plan 4.2](h-reference-oracle-plan.md#42-dense-research-envelope); [first slice](h-work-packages-and-gates.md#41-smallest-first-implementation-slice) | The no-Newton WP2 boundary and routine `16 x 16` dense envelope remain unchanged. | Workload feasibility beyond that envelope remains behind the existing scale gate. | `ACCEPTED` |
| HPA-006 | `REQUIRED-CORRECTION` | Incorporated | [Oracle plan 7–8](h-reference-oracle-plan.md#7-dependency-assessment); [WP2–WP3](h-work-packages-and-gates.md#4-wp2-cpu-discrete-operators-and-exact-residualjacobian-verification); [ADR 0008 decision 3](../../adr/0008-candidate-h-research-implementation-boundaries.md) | WP1/WP2 add no factorization dependency. WP3 alone may review pinned `faer 0.24.4` with defaults disabled, only `std`/`linalg`, no Rayon/default extras, explicit serial execution, and recorded resolved features. `nalgebra 0.35.0` has a concrete probe-failure trigger and is never carried alongside `faer` speculatively. | The exact feature graph, API behavior, license posture, and serial execution must be verified during a separately authorized WP3 dependency change. Cross-platform bitwise identity is not promised. | `CORRECTED-PENDING-TARGETED-VERIFICATION` |
| HPA-007 | `REQUIRED-CORRECTION` | Incorporated | [Oracle plan 6.1](h-reference-oracle-plan.md#61-project-owned-linear-solve-admission-contract); [run-card diagnostics](h-run-card-and-evidence-contract.md#7-diagnostic-vocabulary); [WP3](h-work-packages-and-gates.md#5-wp3-cpu-fixed-gap-schedule-r-oracle) | `h-dense-linear-result-v1` supplies stable project outcomes plus input/factor/solution checks; pivot/permutation, norms, absolute residual, backward error, solution norm, labeled heuristics, and condition-estimate provenance or `not-computed`. Library return is insufficient. | Rank/conditioning and residual admission thresholds require fixture-based calibration; an unavailable required diagnostic must reject rather than disappear. | `CORRECTED-PENDING-TARGETED-VERIFICATION` |
| HPA-008 | `REQUIRED-CORRECTION` | Incorporated | [Evidence contract 6.1](h-run-card-and-evidence-contract.md#61-mandatory-durable-decision-capsule); [WP5, WP6, WP8, WP12](h-work-packages-and-gates.md#7-wp5-manufactured-solution-and-numerical-admission-suite); [ADR 0008 decision 9](../../adr/0008-candidate-h-research-implementation-boundaries.md) | Raw output stays untracked, but no passed gate, architecture decision, or numerical claim may rely on it until a tracked capsule preserves canonical input, hashes, provenance, diagnostics/outcomes, reduction identity, artifact inventory, required small fixtures, and large-artifact retention status. | Capsule adequacy and external large-artifact retention must be reviewed for each promoted decision. No generated evidence is tracked by this task. | `CORRECTED-PENDING-TARGETED-VERIFICATION` |
| HPA-009 | `REQUIRED-CORRECTION` | Incorporated | [GPU plan 2 and 6.2](h-gpu-conformance-and-solver-plan.md#2-resource-and-command-ownership); [main plan 4.3](h-disposable-implementation-plan.md#43-gpu-conformance-and-research-backend); [WP7–WP8](h-work-packages-and-gates.md#9-wp7-gpu-operator-conformance-kernels); [ADR 0008 decisions 5–6](../../adr/0008-candidate-h-research-implementation-boundaries.md) | A surface-free module inside the removable H crate is the WP7–WP8 host. It owns its research instance/adapter/device/queue/encoder/submission/poll/map/readback loop, consumes run cards, emits common evidence, and has no window/surface/renderer/desktop role. H numerical modules own solver state and only encode. | Actual Iris Xe surface-free acquisition, polling, mapping, and removal remain future GPU-gate evidence; the harness does not establish desktop architecture. | `CORRECTED-PENDING-TARGETED-VERIFICATION` |
| HPA-010 | `REQUIRED-CORRECTION` | Incorporated | [Main plan 3.2 and 4.4](h-disposable-implementation-plan.md#32-existing-contracts-and-ownership); [WP10](h-work-packages-and-gates.md#12-wp10-desktop-diagnostic-integration); [ADR 0008 decisions 5–6](../../adr/0008-candidate-h-research-implementation-boundaries.md) | Stage 0 ownership now inventories acquisition, surface setup, resource initialization, renderer `Queue::write_buffer`, encoder/finish/submit, resize, presentation, and absent diagnostics. WP10 assigns future uploads/encoding/submission/presentation to desktop, H and renderer to host-provided encoding, and accepted-state-only rendering. | Exact Rust APIs and the migration's independent usefulness/removability remain WP10 review decisions. The migration is unnecessary for CPU work and the headless WP7–WP8 path. | `CORRECTED-PENDING-TARGETED-VERIFICATION` |
| HPA-011 | `REQUIRED-CORRECTION` | Incorporated | [Run-card geometry](h-run-card-and-evidence-contract.md#3-shared-geometry-and-state-meanings); [WP1](h-work-packages-and-gates.md#3-wp1-shared-run-card-grid-and-diagnostic-contract); [ADR 0008 decision 9](../../adr/0008-candidate-h-research-implementation-boundaries.md) | Schema v1 accepts only equal-area uniform Cartesian cells; `hx != hy` remains allowed. Per-cell areas, nonuniform edges, and unequal-area grids reject before assembly as `unsupported-grid-unequal-area-v1`. A constant area array does not broaden support. | A future parser and negative fixtures must prove pre-assembly rejection and stable evidence. | `CORRECTED-PENDING-TARGETED-VERIFICATION` |
| HPA-012 | `ACCEPTED` | Preserved | [GPU storage and sequencing](h-gpu-conformance-and-solver-plan.md#3-solver-native-storage-decision); [WP7–WP12](h-work-packages-and-gates.md#9-wp7-gpu-operator-conformance-kernels) | Solver-native buffers, accepted-state-only derived views, portable WGSL `f32`, operator-first conformance, and the WP8-to-WP9 disposition remain intact. | Later evidence may still block a solver path. | `ACCEPTED` |
| HPA-013 | `RISK` | Remains open | [Main plan risks](h-disposable-implementation-plan.md#8-gates-risks-and-non-authorizations); [WP3–WP5, WP7–WP9, WP12](h-work-packages-and-gates.md#5-wp3-cpu-fixed-gap-schedule-r-oracle) | No wording correction can resolve dense-Newton convergence, moving-gap conditioning, useful WGSL `f32` conformance bounds, or preconditioner viability. Their existing stop/go gates and failure evidence remain authoritative. | WP3–WP5 gather CPU/nonlinear/conditioning evidence; WP7–WP9 gather GPU/conformance/solver evidence; WP12 issues the numerical disposition. Visual output cannot compensate. | `OPEN-EMPIRICAL-RISK` |

## 2. Adopted correction details

### HPA-003 — numerical independence

The final rule is asymmetrical only in arithmetic, not meaning: CPU and GPU share the
same written specification, units, canonical identities, run-card inputs, plain data,
and diagnostic/result schema, while their executable numerical paths are separately
authored. Rejected alternatives are a single operator source translated to both
languages, dual-output macros, shared executable residual/stencil code, or fixture
expectations produced by the implementation under test. Implementation evidence must
show source/call-graph separation and independent expected-value provenance.

### HPA-004 — finite-difference Jacobian

The corrected oracle defines the exact `3N + 1` column order and residual row order,
scaled Jacobian relation, per-block scales, requested-step formula, representable
increment recovery, bounded multiplier order, unequal-realized-step central formula,
second-order forward/backward formulas, phase/coefficient-domain policy, direct
pressure/gauge perturbation, finite/no-stencil failure, and per-column record. A full
analytic Jacobian remains rejected as unnecessary for WP2; independent directional and
selected analytic checks supply the additional anchors.

### HPA-006 and HPA-007 — dependency and linear solve

The initial slice uses a project-owned row-major dense array and never factors it.
Only WP3 may propose a manifest change. The reviewed `faer 0.24.4` posture is an exact
pin with default features disabled and only `std`/`linalg`; evidence must show the
resolved graph and sequential execution. The project wrapper, not the library's normal
return, decides whether a solve is usable and preserves unavailable diagnostics
explicitly. A pivot ratio or growth factor is a labeled heuristic, never a condition
number. No pass/fail tolerance is invented here.

### HPA-008 — evidence retention

The untracked raw location remains appropriate for ordinary research runs. The adopted
promotion rule is nevertheless mandatory: evidence-dependent dispositions cannot pass
until their small tracked capsule survives independently of `target/`. Large artifacts
may remain outside Git, but the capsule names their hash, durable location, and
retention status. If they disappear, no future document may rely on details that were
not preserved in the capsule.

### HPA-009 and HPA-010 — two GPU hosts, two scopes

WP7--WP8 use the removable, surface-free research harness as their host. WP10 alone
migrates the integrated desktop path. The former may submit/poll/read back for bounded
diagnostic research and has no renderer; the latter targets one desktop-owned normal-
frame submission and makes renderer uploads/encoding non-submitting. Neither path lets
the H numerical module or renderer own presentation. The harness is not a production
frame prototype.

### HPA-011 — geometry scope

The schema now distinguishes rectangular equal-area cells (`hx != hy`, supported) from
genuinely unequal per-cell areas (rejected). Rejection occurs before any state,
certificate, coefficient, or residual construction and carries a stable reason/evidence
record. Operator generalization is explicitly not part of this plan.

## 3. Source and access record

The dependency corrections use the exact-version official
[`faer 0.24.4` feature record](https://docs.rs/crate/faer/0.24.4/features),
[`Par` execution contract](https://docs.rs/faer/0.24.4/faer/enum.Par.html), and
[`PartialPivLu`](https://docs.rs/faer/0.24.4/faer/linalg/solvers/struct.PartialPivLu.html).
Those records show the broad defaults, sequential/parallel modes, and that the high-
level partial-pivot constructor returns a factorization object, so project-owned
failure evidence is necessary. The canonical Codeberg project page remained
inaccessible to automated review; that is recorded as an access limitation, not a
substantive contradiction or maintenance claim.

The GPU corrections use repository source as authority for Stage 0. Official
[`wgpu 30.0.1` `CommandEncoder`](https://docs.rs/wgpu/30.0.1/wgpu/struct.CommandEncoder.html)
and [`Queue`](https://docs.rs/wgpu/30.0.1/wgpu/struct.Queue.html) documentation establish
only that work can be encoded, finished, uploaded, and submitted under the proposed
hosts. API capability does not imply that the repository already implements the future
ownership model.

## 4. Verification boundary

The required targeted closure review must independently trace HPA-003, HPA-004,
HPA-006, HPA-007, HPA-008, HPA-009, HPA-010, and HPA-011 from Review F into the
normative sections above. It must leave HPA-013 open unless later empirical packages
produce the required evidence. This correction record itself is not closure evidence.

Current project status:

**Review F bounded corrections incorporated; targeted closure verification pending.**
