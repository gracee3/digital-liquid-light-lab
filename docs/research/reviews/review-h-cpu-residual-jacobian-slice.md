# Review H — Candidate H CPU residual/Jacobian slice

Status: **independent code-and-numerics audit; bounded corrections required**

Date: 2026-08-28

## 1. Review identity and scope

This review audits WP1/WP2 implementation only. It makes no correction, adds no
dependency, performs no solve, and authorizes neither WP3 nor GPU/product work.

The implementation baseline is
`acaf9bd1587d6dd80da95d91161a61903a08775d` on
`implementation/h-cpu-residual-jacobian-slice`. Before review-worktree creation, that
full object was both branch HEAD and clean implementation-worktree HEAD. Its exact
baseline-relative sequence was:

1. `feeef0b7b5d583d4d9a79930a7a4155147caecdb` —
   `feat: add Candidate H research state and operators`;
2. `7185a1d96a8222cbcec536b02b980f87c4774a5d` —
   `feat: implement Candidate H residual and finite-difference Jacobian`; and
3. `acaf9bd1587d6dd80da95d91161a61903a08775d` —
   `test: verify Candidate H residual and Jacobian contracts`.

Review branch `review/h-cpu-residual-jacobian-slice` was created from that full SHA in
`/home/emmy/digital-liquid-light-lab-review-h-cpu-residual-jacobian-slice`. Pre-build
capacity was 35 GiB and 7,167,118 inodes free.

I read the complete new crate, fixture and tests; root manifest and lock changes;
implementation record; README/roadmap edits; full baseline diff; the common and H
continuum specifications; all required discrete specifications, correction records,
Reviews C--G, ADR 0008, and the complete implementation-boundary packet. The accepted
written specification, rather than internal code consistency, controls this disposition.

## 2. Findings

### HIA-001 — REQUIRED-CORRECTION — cancellation and sensitivity are not implemented

**Location.** `crates/liquid-light-h-research/src/jacobian_cpu.rs:185-264`, especially
the literal `0.0` values at lines 191, 208, 224, and 244; test controls at
`tests/residual_jacobian.rs:11-24`.

**Governing specification.** [Oracle plan section 5.1](../implementation/h-reference-oracle-plan.md#51-versioned-finite-difference-contract),
[run-card controls](../implementation/h-run-card-and-evidence-contract.md#5-solver-controls-and-acceptedfailed-result),
[WP2](../implementation/h-work-packages-and-gates.md#4-wp2-cpu-discrete-operators-and-exact-residualjacobian-verification),
and HPA-004 in the [correction record](../implementation/h-plan-audit-correction-record.md).

**Observed behavior.** Every selected stencil stores cancellation `0.0`; the recorded
sensitivity is also unconditionally `0.0`. The so-called cancellation gate compares
the column infinity magnitude with `cancellation_limit`, not a numerator-to-participant
magnitude cancellation metric. No adjacent-step column is evaluated or compared.
An independent backward probe printed `cancellation=0 sensitivity=0` while returning a
nonzero derivative. Thus `fd-cancellation-v1` and `fd-step-sensitivity-v1` do not
implement their named predicates.

**Why it matters.** These controls are normative parts of `h-fd-jacobian-v1`, not
optional WP3 heuristics. A noisy or step-dependent column can be accepted with false
zero evidence. The implementation record's claim that the versioned Jacobian boundary
is implemented is consequently too broad.

**Minimum correction.** Implement the run-card-declared cancellation metric and
step-sensitivity comparisons, record all evaluated scales, and reject through the
specified stable outcomes. Add independently expected pass/fail fixtures.

**Targeted closure review required:** yes.

### HIA-002 — REQUIRED-CORRECTION — Jacobian evidence is materially incomplete

**Location.** `jacobian_cpu.rs:25-48, 159-227, 254-264`.

**Governing specification.** Oracle plan 5.1 requires, per column, block/catalog
identity, requested-step components, every sampled point including second one-sided
points, requested and realized steps and bit patterns, perturbed values, formal order,
domain/residual outcomes, cancellation and sensitivity results, and column values or
hash.

**Observed behavior.** `AttemptEvidence` records only first plus/minus points. The
second forward/backward point at lines 194-216 has no evidence entry, bits, realized
step, substitution flag, value, or outcome. Evidence also omits semantic block/catalog
identity, perturbed scaled/unscaled values, explicit formal order, base/sample residual
values, column values/hash, and the distinction between requested and adjacent-value
substitution. Bit fields are always `Some`, even when the associated sample is invalid.

**Why it matters.** A reviewer cannot reconstruct a one-sided column or distinguish a
domain rejection from a representability substitution. The evidence contract was the
specific closure for HPA-004.

**Minimum correction.** Extend the evidence schema to the complete normative sample
and semantic inventory and test actual bit patterns for unequal, substituted, retried,
and failed points.

**Targeted closure review required:** yes.

### HIA-003 — REQUIRED-CORRECTION — the WP1 run card is not the declared run card

**Location.** `contract.rs:122-208` and
`tests/fixtures/run-cards/v1/tiny-fixed.toml:1-14`.

**Governing specification.** [ADR 0008 decision 9](../../adr/0008-candidate-h-research-implementation-boundaries.md),
the complete [run-card/evidence contract](../implementation/h-run-card-and-evidence-contract.md),
and [WP1](../implementation/h-work-packages-and-gates.md#3-wp1-shared-run-card-grid-and-diagnostic-contract).

**Observed behavior.** `RunCard` contains only schema, a run ID/digest-shaped string,
grid, and evidence root. It contains no accepted old state, certified gap increment and
endpoint, time step, material/potential/force/source data, unknown/residual scales,
per-block FD controls, reduction identities, failure/admission policies, test identity,
or provenance metadata. Residual and Jacobian APIs are disconnected from parsed cards.
The parser does not retain canonical bytes, and the tracked fixture contains an all-zero
digest while its independently measured SHA-256 is
`bbce2eee145194f4a2403280f78d2527b6828c009ddb557998cb42201b049b52`.

**Why it matters.** WP1 promised one strict, replayable, versioned semantic authority.
Ad hoc Rust arguments can vary without a resolved-card identity, and explicit numerical
controls are not preserved as required evidence.

**Minimum correction.** Implement the bounded WP1 run-card/state/reduction/failure/
evidence fields and compile the residual/Jacobian inputs only from a validated resolved
card while retaining exact canonical bytes and honestly associated digest metadata.
No hashing dependency or capsule writer is required.

**Targeted closure review required:** yes.

### HIA-004 — REQUIRED-CORRECTION — fixed-gap certification and shared integrated flux are bypassed

**Location.** `residual_cpu.rs:85-170, 278-287, 308-314` and
`contract.rs:211-270`.

**Governing specification.** State sections 2 and 8, Schedule R sections 3.1--3.2,
Invariant 1, Review E sections 2.2--2.4, and HDA-003 require the admitted stored
`Delta V`, once-formed endpoint, and one stored `Delta t*A_f*F_f` object.

**Observed behavior.** `prepare_fixed_gap_step` checks only that every supplied
increment compares equal to zero; it neither validates the structural certificate nor
stores/checks the once-formed endpoint. `evaluate_schedule_r` discards the supplied
certificate, synthesizes a new zero certificate with dependent cell `N-1`, and calls
continuity with that object. It materializes `integrated_face_volume` at lines 281-286,
but continuity ignores it and recomputes `dt*area*total_flux` at lines 193-194. Public
certificate fields also permit a caller to forge the Boolean certificate independently
of its values.

**Why it matters.** Recomputing an equivalent expression is explicitly prohibited by
the shared-object contract; fixed-gap admission must still prove the declared record and
endpoint identity. Current exact cancellation is a property of this loop, not evidence
that the Schedule R residual consumed the certified objects it reports.

**Minimum correction.** Make certified construction opaque or revalidate every field;
store/check the once-formed endpoint; retain the admitted fixed-gap certificate; form
each integrated face volume once and scatter that exact array.

**Targeted closure review required:** yes, including HDA-003.

### HIA-005 — REQUIRED-CORRECTION — geometry admission can underflow, overflow, panic, or be forged

**Location.** `contract.rs:25-47, 50-119`.

**Governing specification.** ADR 0008 decision 9, the run-card geometry contract, WP1,
and HPA-011 require supported equal-area geometry to reject before allocation/assembly
with stable reasons.

**Observed behavior.** Positive finite `hx` and `hy` are admitted when `hx*hy`
underflows to positive exact zero because only finiteness is checked. Independent probe:
`MIN_POSITIVE × MIN_POSITIVE` returned `cell_area` bits `0x0000000000000000`.
Face-capacity and `nx*ny` arithmetic are unchecked; `nx=usize::MAX, ny=2` panicked at
line 76 instead of returning a reason code. Dense `rows*columns` at
`jacobian_cpu.rs:143` is likewise unchecked. Finally, all `Grid`/`Face` fields are public,
so callers can mutate area, distance, incidence, orientation, or face count after
validation and pass the forged grid directly to operators.

**Why it matters.** Zero area leads to division by zero and public generic measures
accidentally imply unsupported geometry. Panic/allocation behavior is not deterministic
invalid-input handling.

**Minimum correction.** Use checked dimension/face/matrix arithmetic and allocation
bounds, reject zero/nonfinite products, and prevent or exhaustively revalidate forged
geometry before every assembly entry point.

**Targeted closure review required:** yes.

### HIA-006 — REQUIRED-CORRECTION — standalone operators do not enforce deterministic finite-domain failures

**Location.** `operators_cpu.rs:24-180`, `residual_cpu.rs:172-221`, and
`jacobian_cpu.rs:135-142, 312-365`.

**Governing specification.** Schedule R section 3.3, Oracle plan 5/5.1, WP2, and the
run-card failure vocabulary require invalid and nonfinite inputs/outputs to reject with
stable outcomes before undefined evaluation.

**Observed behavior.** Standalone continuity does not validate positive finite `dt` or
finite `lambda_p`; independent probes returned `Ok([NaN])` for both NaN cases. Inner
products, interpolation, gradients, free energy, and directional verification can also
return `Ok` nonfinite results. `free_energy` does not validate finite `q1`, potential,
`c_gamma`, `rho0`, or `delta_rho`. Harmonic construction can overflow after finite
positive inputs. The Jacobian validates controls only after evaluating the base and
does not explicitly reject a nonfinite base; directional verification does not reject
nonfinite samples/products.

**Why it matters.** Public WP2 APIs can label invalid numerical states as successful
values, and failure reasons depend on where nonfiniteness happens to propagate.

**Minimum correction.** Validate every public entry's dimensions and scalar domains
before arithmetic, validate materialized outputs, and map base/sample/column/
directional failures to the declared stable reason set.

**Targeted closure review required:** yes.

### HIA-007 — REQUIRED-CORRECTION — test coverage does not establish the claimed Jacobian contract

**Location.** `tests/residual_jacobian.rs:11-24, 127-203`.

**Governing specification.** Oracle plan 5.1 and WP2 require independent central and
both one-sided functions, doubled-point rejection, realized-bit evidence, direct
residual directional studies, step sensitivity, nonfinite samples, and deterministic
failure.

**Observed behavior.** There is no backward-stencil test, no unequal-realized-spacing
fixture, no adjacent-representable substitution assertion, no actual evidence-bit
assertion, no sensitivity study, no cancellation predicate test, and no direct Schedule
R Jacobian/directional test. The named doubled-rejection case rejects every displaced
point, rather than admitting the first point and rejecting only the doubled point.
Nonfinite samples are expected to collapse to `fd-no-admissible-stencil`, so the named
nonfinite outcome is untested. The directional reference compares the assembled finite-
difference matrix with another finite difference of the same polynomial; it does not
assert the independently analytic directional derivative.

A temporary mutation changed the backward base coefficient sign at
`jacobian_cpu.rs:220`; all 12 shipped crate tests and doc tests still passed. The
mutation was then exactly reverted. This proves a plausible one-sided sign defect is
not detected.

**Why it matters.** Passing tests do not close HPA-004 or establish reconstructability
of all three stencils.

**Minimum correction.** Add independent analytic backward and unequal-spacing cases,
first-valid/second-invalid admission, actual bit evidence, cancellation/sensitivity
failures, and direct Schedule R columns/directions. Include mutation-sensitive expected
values not produced by the implementation under test.

**Targeted closure review required:** yes.

### HIA-008 — REQUIRED-CORRECTION — HDA-003 tests do not prove the production residual's shared-object path

**Location.** `tests/residual_jacobian.rs:97-125` and
`residual_cpu.rs:278-314`.

**Governing specification.** Reference Test 19, Review E, and WP2 require bit-pattern
fixtures, the named reduction tree, one shared integrated face object, structural
certificate separate from materialized rows, and a regression that fails if cell-rate
assembly is restored.

**Observed behavior.** The test independently reproduces the two prohibited rate sums
and right-associated row diagnostic, but derives its increment bits through the same
`dependent_last` constructor being tested. It does not assert the normative hexadecimal
bit constants, endpoint construction, named reduction-tree metadata, or that Schedule R
consumes the materialized integrated array. The residual's unused
`integrated_face_volume` and recomputation therefore pass. No mutation replaces
continuity by divide/remultiply rate assembly to demonstrate test failure.

**Why it matters.** The arithmetic witnesses are real, but the test does not close the
data-path requirement it claims to verify.

**Minimum correction.** Freeze independent native-bit fixtures and endpoint/certificate
metadata; assert object identity/path through Schedule R; add a rate-assembly mutation
check or equivalent discriminating fixture.

**Targeted closure review required:** yes, with HIA-004.

### HIA-009 — RISK — accepted mathematical operators have thin independent coverage

**Location.** `operators_cpu.rs` and `tests/operators_contract.rs`.

**Governing specification.** State/operators sections 3--6 and WP2 require all operator,
energy, coefficient, and fixed-gap chain identities with independent expectations.

**Observed behavior.** The implemented interpolation, gradient, divergence, weights,
harmonic coefficients, quartic polynomial, and fixed-gap chemical formula agree with
the specification on inspected cases. However tests cover one `3x2` SBP case and a
constant nullspace only; they do not independently pin x/y face measures and distances
on `1xN`, `Nx1`, and rectangular fields, free-energy values, variable-coefficient
entries, phase/source inventory, pressure gauge shifts, or the fixed-gap AVF chain.

**Why it matters.** These are empirical test-strength gaps rather than a demonstrated
operator-sign defect.

**Minimum correction.** Add hand-calculated rectangular/edge-grid arrays and independent
energy/chain/inventory/gauge expectations before acceptance.

**Targeted closure review required:** yes as part of the bounded correction review.

### HIA-010 — CLARIFICATION — implementation-record filename differs from the handoff name

**Location.** Delivered
`docs/research/implementation/h-cpu-residual-jacobian-slice.md`; README link at
`README.md:83`.

**Governing specification.** The implementation handoff named
`h-cpu-residual-jacobian-slice-record.md`; the broader canonical plans require an
implementation record but do not otherwise reference that exact basename.

**Observed behavior.** All existing repository links consistently point to the
delivered file and no broken link was found. No automation references either name.

**Why it matters.** This is harmless today but can create ambiguity for an external
handoff expecting the explicit path.

**Minimum correction.** In the correction task, either use the requested canonical
name and update links or explicitly document that the shorter name is canonical.

**Targeted closure review required:** no, unless external automation proves path-sensitive.

### HIA-011 — ACCEPTED — repository isolation and dependency boundary

Exactly one research crate was added. No product crate depends on it. The resolved
graph contains only `serde 1.0.229`, `thiserror 2.0.20`, `toml 1.1.4`, and their
ordinary parser/derive transitive dependencies; it contains no `wgpu`, product crate,
`faer`, `nalgebra`, `argmin`, or `rayon`. No solver, Newton iteration, shader, GPU,
surface, renderer, pigment, visual, benchmark, or unsafe implementation exists.
Workspace/lock changes are one membership line and one lock package stanza. Removing
those and the crate restores the prior product graph.

### HIA-012 — ACCEPTED — core fixed-gap algebra and layout where admitted

For ordinary validated small grids, cells are `i+nx*j`; x faces precede y faces;
orientations, `A_f`, `d_f`, and `hx != hy` use are correct. Unknown and residual blocks
are `[q1_next, mu_bar_Q, p, lambda_p]` and
`[R_mu, R_phase, R_cont, R_gauge]`; the gauge is last and area weighted. Arithmetic and
harmonic interpolation, gradient/divergence signs, SBP weights, affine viscosity,
constant mobility, midpoint phase coupling, quartic divided difference, Darcy and phase
fluxes, source sign, bordered continuity units, and row-major dense placement match the
accepted fixed-gap equations. No pressure or nonlinear solve is implied.

### HIA-013 — ACCEPTED — independent HDA-003 arithmetic witnesses

Using `V_a=2^-20 V_r`, dependent-last increments `0.1 V_a`, `0.2 V_a`, and the
sign-reversed stored reduction reproduced exact structural stored-volume compatibility.
Independent cellwise division reproduced `-2^-51 V_a/T_r` for `dt=0.1` and
`-2^-48 V_a/T_r` for `dt=1/60`. With the two nonzero shared dyadic face rates, the
declared right-associated materialized-row tree reproduced zero at `0.1` and magnitude
`2^-56 V_a` at `1/60` (the residual sign is the sign-reflection of Review E's pressure
right-side display). These are arithmetic witnesses, not acceptance of the incomplete
Schedule R data path identified in HIA-004/HIA-008.

### HIA-014 — RISK — HPA-013 remains open

The implementation supplies no dense-Newton convergence, moving-gap conditioning,
portable WGSL `f32`, preconditioner, or accepted-state evidence. That is correct for
WP1/WP2 and leaves HPA-013 exactly `OPEN-EMPIRICAL-RISK`; this review neither closes nor
escalates it. Visual output cannot substitute for later evidence.

## 3. Required questions

1. **Exactly three intended commits?** Yes; full identities and order are recorded in
   section 1.
2. **Removable and isolated?** Yes at the dependency/product boundary; WP1 semantic
   completeness still fails HIA-003.
3. **Dependency report accurate?** Yes.
4. **Forbidden WP3+/GPU scope absent?** Yes.
5. **Supported geometry exact?** No. Normal small grids are correct, but underflow,
   overflow, and public forgery violate admission (HIA-005).
6. **`hx` and `hy` correct?** Yes for admitted nondegenerate grids: x faces use
   `A=hy,d=hx`, y faces use `A=hx,d=hy`.
7. **Exact `3N+1` layout?** Yes for nonoverflowing dimensions.
8. **Units and block meanings preserved?** Yes in the fixed-gap residual; run-card
   units/scales are not implemented (HIA-003).
9. **Operators faithful?** The inspected fixed-gap formulas are faithful, subject to
   finite-domain and evidence gaps HIA-006/HIA-009.
10. **Interior integrated flux computed once/shared?** No in Schedule R: it is
    materialized, ignored, and recomputed (HIA-004).
11. **Closed faces exact zero?** Yes for constructed grids; `-0.0` and nonzero exterior
    values reject. Public grid mutation remains a bypass.
12. **Global continuity structurally cancels?** The standalone loop pairs each computed
    face value exactly, but certificate authenticity and Schedule R object identity are
    incomplete; therefore not fully established.
13. **HDA-003 independently reproducible?** Yes for the numeric witnesses listed in
    HIA-013; no for the complete production data path.
14. **Pressure/gauge layout correct?** Yes: N continuity rows, N pressures, one uniformly
    scaled multiplier, and final area-weighted gauge row. No solve is performed.
15. **Every accepted path complete?** No; invalid standalone inputs can return `Ok`
    nonfinite values, and forged semantic objects are accepted (HIA-005/HIA-006).
16. **Deferred paths reject explicitly?** Moving-gap full residual rejects explicitly;
    WP3/GPU/pigment paths do not exist. Unsupported run-card semantics are absent rather
    than reason-coded (HIA-003).
17. **Serial and deterministic?** Yes for valid ordinary inputs and this host/toolchain;
    no unordered iteration or parallelism exists.
18. **Inputs preserved?** Yes; residual inputs are borrowed and Jacobian samples start
    from a fresh clone. Public object mutability is caller-side, not evaluator mutation.
19. **`h-fd-jacobian-v1` reconstructable?** No; stencil arithmetic is readable, but
    required controls/evidence/sensitivity/cancellation are missing.
20. **Realized perturbations exact?** Central and one-sided coefficients use realized
    `h` values correctly; substitution identity and second points are not fully evidenced.
21. **One-sided doubled displacement admitted correctly?** Numerically it is required
    and distinct; independent probing confirmed rejection when only the first point is
    valid. Its substitution/evidence contract is incomplete (HIA-002).
22. **Dense layout/counts correct?** Row-major storage and 591,361 entries/
    4,730,888 bytes at 769 are correct. `1+2*769=1,539` is correct only for nominal
    all-central construction without the missing sensitivity evaluations.
23. **Jacobian tests independent?** Polynomial entry expectations are analytic, but the
    suite lacks independent backward, sensitivity, evidence-bit, and direct Schedule R
    checks; directional expectation is not explicitly analytic.
24. **Would tests catch listed defects?** SBP catches a global face-sign reversal;
    boundary-zero and selected x/y errors have some coverage; gauge-last has minimal
    coverage. Separate flux recomputation, rate-path restoration, backward sign,
    missing doubled-point admission specifically, state restoration failures beyond
    pure closures, sensitivity defects, and self-generated evidence are not adequately
    discriminated. The backward mutation passed.
25. **Failure codes stable and complete?** No; several declared FD and nonfinite codes
    are unreachable, misclassified, or bypassed by `Ok(NaN)` (HIA-001/HIA-006).
26. **Run-card/evidence semantics honest?** Documentation is candid about no capsule,
    but the implemented run card/evidence surface is far short of WP1 and the record
    overstates completion (HIA-002/HIA-003).
27. **Filename difference material?** Currently a clarification only; links are
    consistent and no automation was found.
28. **Any defect blocking WP1/WP2 acceptance?** Yes. HIA-001 through HIA-008 require
    bounded correction and targeted closure before acceptance.
29. **HPA-013 still open?** Yes, correctly.
30. **Ready for separately bounded WP3 handoff?** No. The residual/Jacobian gate must
    first close the required corrections; this does not authorize WP3.

## 4. Mutation, numerical, dependency, and preservation evidence

Temporary review-only probes were added and then deleted before authoring. They covered
`1x1`, `1x4`, `4x1`, and `2x3` catalog counts; zero-area underflow; caught dimension-
overflow panic; NaN continuity inputs; backward derivative; zero diagnostic evidence;
and first-valid/second-invalid one-sided admission. A temporary backward-coefficient
sign mutation left all shipped tests green and was exactly reverted. No implementation
mutation remains and none was staged.

The independent HDA-003 results are those in HIA-013. Independent small-grid index
derivations matched x-face/y-face catalogs and `3N+1` offsets. Central, forward, and
backward formulas use the actual realized distances algebraically; binary spacing need
not be symmetric, and the unequal central denominator is correct. Base/sample cloning
prevents column contamination.

The actual dependency graph and inverse workspace graph confirm HIA-011. No tracked
path under `target/` or `target/h-research/evidence/` exists. No JPEG was opened,
enumerated, hashed, copied, staged, or modified.

## 5. Validation and final disposition

After reverting every temporary probe/mutation, validation comprised focused crate
tests, single-threaded focused tests, workspace/all-target checks and tests,
warning-denied workspace/all-target Clippy, documentation tests, dependency tree and
prohibited-name audit, `git diff --check`, relative Markdown link/fragment validation,
and `just validate`.

The final preservation audit confirms baseline-to-review HEAD contains only this review
file. Review G, all governing specifications and prior reviews are byte-identical to the
implementation baseline. Product crates, applications, renderer, shaders, assets,
unrelated manifests, and JPEG paths are unchanged. The implementation worktree remains
clean at `acaf9bd1587d6dd80da95d91161a61903a08775d`; the review worktree is clean after
its single review commit. Nothing was pushed or merged.

Finding count: 14 total — 8 `REQUIRED-CORRECTION`, 2 `RISK`, 1 `CLARIFICATION`,
3 `ACCEPTED`, and 0 `BLOCKER`. The defects are substantial but bounded; they require
contract completion and targeted closure, not a new architecture or physical redesign.

**WP1/WP2 implementation is ready only after bounded corrections and targeted closure verification.**
