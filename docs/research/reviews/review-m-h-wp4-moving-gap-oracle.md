# Review M — Candidate H WP4 moving-gap CPU oracle

Status: **independent WP4 review; required corrections remain open**

Date: 2026-08-28

## 1. Identity, independence, and scope

This fresh review audits exact baseline
`ccb127c039c34ae14b92c9a5b93a8865dbcfda68` on
`review/h-wp4-moving-gap-oracle`. The reviewed WP4 ancestry is the linear sequence:

1. `71bf704` — implement the moving-gap CPU oracle;
2. `5034387` — add the WP4 evidence generator;
3. `eb26252` — correct full-`u64` evidence serialization; and
4. `ccb127c` — freeze the pending-review WP4 capsule.

I implemented none of WP1--WP4. I used the canonical
[state/operator specification](../numerics/h-discrete-state-and-operators.md),
[time-coupling specification](../numerics/h-time-coupling-and-solves.md),
[invariant/gate specification](../numerics/h-discrete-invariants-and-gates.md),
[reference-test specification](../numerics/h-reference-test-specification.md),
[WP4 implementation record](../implementation/h-wp4-moving-gap-oracle.md), source,
tests, resolved cards, dependency records, and the
[WP4 capsule](../evidence/h/wp4/moving-gap-v1/README.md). I did not inspect another
worktree or a later reviewer result.

This review changes exactly this document. It fixes no implementation, test, card,
dependency, capsule, ledger, README, or roadmap. It authorizes no WP5, manufactured
convergence, pigment, GPU, desktop, renderer, shader, server, performance, production,
or Candidate H selection claim.

## 2. Confirmed implementation behavior

### 2.1 Moving residual, quadrature, work, and atomicity

The implemented fixed-state variations have the governing signs and factors. In
particular, `mu` contains `-ell/b D((I b) G phi)` and `chi_b` contains
`+ell phi/b D((I b) G phi) + ell/2 I*((G phi)^2)`. An independent three-cell,
nonuniform finite-difference derivative of the discrete endpoint energy agreed with
the implemented `chi_b` to the probe tolerance. Reversing only the essential `I*`
term changed the first-cell value from the independent `0.38399524118770684` to
`0.21076352838184426`, and the independent probe failed. The mutation was exactly
reverted.

The fixed-gap branch delegates to the accepted analytic quartic/midpoint residual and
uses no GL8 nodes. The moving branch uses the same GL8 node traversal for `mu` and
`chi_b`; the standard node/weight bits are retained, weights are positive and
symmetric, their floating sum is `2.0`, and independent re-evaluation through degree
15 reproduced a maximum error of `5.551115123125783e-17`. The outer solve order is
deterministic `1,2,4,...`; every inner panel count is fixed, and exhaustion returns no
checkpoint.

Potential work is evaluated at a fixed old state before the solve, the run card
requires event `after` bits to equal the in-step potential, and the Schedule R step
uses that one potential at every residual, finite-difference, and quadrature
evaluation. The work object separately retains source, force, `chi_b`, pressure,
direct gap work, signed chain defect, raw budget, and defect-corrected budget. Reversing
the chain-defect sign made the strict-quadrature test fail at its negative-sign anchor;
that mutation was exactly reverted.

The oracle enforces `nx<=16`, `ny<=16`, and `N<=256` before solving, carries the
accepted WP3 dense/Newton controls, and exposes a checkpoint only after a nonempty
evidence receipt. Failure results contain no checkpoint and operate on immutable card
and step data. Pigment remains explicitly `not-evaluated-wp4-v1`.

### 2.2 Dependency and evidence boundary

The manifest still pins `faer=0.24.4` with defaults disabled and only `std,linalg`.
The wrapper sets and verifies `Par::Seq`. The resolved H feature tree contains no
Rayon, sparse, random, or NPY feature. Cargo metadata reports `faer` MSRV 1.84.0 and
MIT, against Rust 1.97.1 here; `serde_json=1.0.145` is used only by evidence
serialization. The external H dependency closure reports permissive MIT, Apache-2.0,
Zlib, Unlicense, BSL-1.0, and Unicode-3.0 expressions. This is compatibility evidence,
not legal or distribution approval.

All 20 tracked capsule hashes pass. The canonical resolved-card SHA-256 is
`86342e4928a2a511681351b4be4f89af2eaa742b7b7c27df6b30cb01aec6ebab`, matching the
decision. A fresh generator run reproduced the compact summaries, GL8/HDA-003 files,
failure suite, candidate payloads, and resolved cards byte for byte against their raw
manifest hashes. Result-file hashes change with the evidence-receipt
path; their path-independent candidate payloads matched. The tracked JSON contains
unsigned values above `i64::MAX` (maximum inspected value
`13830196778479832167`), and the full-`u64` regression passes.

These confirmations do not close the required findings below.

## 3. Required corrections

### WP4-M-001 — CRITICAL: the admitted object cannot certify a smooth history or reject an undersampled jump

**Location.** `contract.rs`, `gap_cpu.rs`, the canonical/negative cards,
`tests/moving_gap_cpu.rs`, and the capsule.

**Required contract.** Gap admission must retain the raw path, paired compensating
lobe, dependent-last correction, admitted path, immutable endpoints, interval timing,
and the evidence needed to verify positivity, smoothness, volume neutrality, required
rest endpoints, and absence of a hidden temporal jump or cell-supported distant
press/lift. Test 17 expressly requires a smooth positive history and separate
one-step-jump and cell-supported negative controls.

**Observed behavior.** `MovingGapCard` contains only one endpoint increment, three
trace IDs, cell pairs, scalar envelope declarations, and a potential event. The
compiler unconditionally treats the interval as a straight endpoint line and records
only `theta=0,0.5,1` samples. It has no path time, analytic/raw history evaluator,
endpoint derivative/rest declaration, smoothness certificate, temporal support, or
sampling rule that can distinguish a smooth interval from a jump with the same final
array. Pair validation requires only nonoverlap and opposite signs; it does not require
the dependent cell to be the declared compensation cell or prove a smooth
compensating lobe. The negative suite covers rate, endpoint slope, global volume, and
positivity, but not the mandatory jump or distant cell-supported history. The
canonical forward/reverse pair is two endpoint steps on a `2x1` grid, not the full
smooth rest-to-rest path from the reference fixture.

**Minimum correction.** Version the moving-card/history contract to bind an actual
raw and admitted temporal/spatial path, interval identity, compensation lobe, and rest
requirements; derive rather than merely label every smoothness/admission predicate;
add the Test 17 jump and cell-supported negative controls plus a positive smooth
rest-to-rest cycle; and freeze superseding evidence. Do not smooth or reinterpret a
rejected command.

### WP4-M-002 — HIGH: AVF and chain accounting re-subtract endpoints instead of consuming the certified increment

**Location.** `moving_residual_cpu.rs::evaluate_variations` and
`work_budget_cpu.rs::evaluate_moving_work_budget`.

**Required contract.** The certified path is
`b_theta=b_old+theta*(DeltaV/area)`, where `DeltaV` is the original dependent-last
object. The once-formed endpoint must not become a second source of increments.
Continuity, AVF path construction, chain accounting, and direct work must refer to the
same certified values.

**Observed behavior.** Continuity and direct gap work correctly consume
`history.gap().delta_v()`, but AVF line gaps use
`b_next-b_old`, and the chain defect forms its gap increment the same way. Those
values need not equal `DeltaV/area` in binary64. In the canonical card, the stored
negative increment is `-0x1.47ae147ae147bp-7`, while endpoint re-subtraction produces
`-0x1.47ae147ae1480p-7`; the positive cell has the analogous mismatch. Thus the
quadrature path and chain term are not the certified path even though direct work is.

**Minimum correction.** Retain an immutable stored `delta_b` derived once from the
certificate, use it for every AVF line value and chain increment, retain endpoint
reconstruction only as a diagnostic, and add native-bit tests that fail on endpoint
re-subtraction for both signs and awkward rectangular/equal-area fixtures. Regenerate
all affected cards and evidence.

### WP4-M-003 — HIGH: quadrature and work acceptance omit the governing normalized gates

**Location.** `contract.rs`, `moving_oracle_cpu.rs::compare_quadrature`,
`moving_oracle_cpu.rs::admission_passes`, all moving cards, diagnostics, and capsule.

**Required contract.** Panel acceptance compares the change and absolute value of the
normalized signed chain defect. Final work admission uses the normalized
defect-corrected budget. The normalizers include the declared reference energy/time
scales and the magnitudes of the independently retained physical terms; signed values
in joules and joules per second remain separately reported.

**Observed behavior.** The card serializes only absolute
`chain_defect_tolerance`, `chain_change_tolerance`, and the inherited scalar
`maximum_energy_budget_defect`. `compare_quadrature` gates the raw joule-valued defect
and its raw absolute change. `admission_passes` gates the raw corrected power residual
and raw chain defect. No reference energy/time scale, norm identity, normalized chain
value, normalized change, or normalized work-budget value is serialized or emitted.
The thresholds therefore change meaning under a change of energy/unit scale and do
not implement the governing gate.

**Minimum correction.** Serialize and validate the governing reference scales,
normalization/reduction identities, and independently frozen normalized thresholds;
compute and retain normalized absolute/change chain diagnostics and normalized
corrected-budget diagnostics alongside the signed physical values; gate only the
declared normalized quantities; and add scale-transforming tests and superseding
evidence.

### WP4-M-004 — HIGH: HDA-003 evidence is not connected to production moving continuity

**Location.** `tests/moving_gap_cpu.rs`, `examples/wp4_evidence.rs`, and the private
`moving_residual_cpu::IntegratedFaceVolume` path.

**Required contract.** The native-bit HDA-003 fixture must exercise the exact
integrated-face object and scatter used by the moving oracle, at both awkward time
steps, and must fail if production continuity is replaced with a cell-rate
divide/remultiply assembly.

**Observed behavior.** The tracked HDA-003 test checks dependent-last bits and the
prohibited rate sums but never calls the moving residual's opaque face object. The
evidence generator assembles HDA-003 through the older public fixed-residual helper,
not the private production moving object. I temporarily replaced production moving
scatter by `DeltaV/dt`, face-volume division by `dt`, cell-rate addition, and final
remultiplication. All 13 tracked WP4 tests still passed. An independent native-bit
probe on the production object failed in every cell at `dt=1/60`; direct row hex values
`[0x1.8888888888889p-24, 0x1.aeeeeeeeeeef0p-23,
-0x1.399999999999ap-22]` became
`[0x1.8888888888888p-24, 0x1.aeeeeeeeeeeefp-23,
-0x1.399999999999bp-22]`. The mutation was exactly reverted.

**Minimum correction.** Provide a testable project-owned production boundary for the
opaque integrated-face object; run the exact HDA-003 values, face ordering, exterior
positive zeros, and both time steps through that boundary; retain production-object
row bits and structural certificates in evidence; and require the divide/remultiply
mutation to fail the committed tests.

### WP4-M-005 — HIGH: no committed fixture discriminates the essential `I*` term

**Location.** `tests/moving_gap_cpu.rs`, canonical moving cards, and the capsule.

**Required contract.** Independent operator/energy anchors must discriminate every
term of the moving `mu/chi_b` derivation, especially the essential interpolation
adjoint `I*((G phi)^2)` term, without using the executable residual as its own oracle.

**Observed behavior.** Every committed moving card is derived from the same `2x1`
template. On that geometry the adjoint squared-gradient contribution is symmetric,
so its contraction with the volume-neutral two-cell increment cancels. Reversing the
`I*` sign left all 13 tracked WP4 tests green, including the nonuniform source/force
and strict-quadrature cases. The independent three-cell finite-difference energy
derivative described in section 2.1 failed immediately. The mutation was exactly
reverted.

**Minimum correction.** Add a separately derived, at least three-cell nonuniform
fixture that checks cellwise `mu` and `chi_b` against independent discrete-energy
directional derivatives or hand-derived values; require `I*` sign/omission mutations
to fail; include its exact input and result evidence in a superseding capsule.

## 4. Validation and preservation

At the restored baseline, the following passed:

- formatting;
- focused WP4 tests normally and with `--test-threads=1`;
- workspace all-target checks and tests normally and serially;
- warning-denied workspace all-target Clippy;
- workspace documentation tests;
- dependency and resolved-feature inspection;
- external dependency license-metadata inspection;
- all tracked capsule hashes and path-independent raw reproduction hashes;
- `git diff --check`;
- relative Markdown target and fragment validation; and
- `just validate`.

The χ/`I*`, integrated-face/rate, and signed-chain mutations were exactly reverted;
source and test hashes returned to their pre-mutation values. The final branch changes
only this review document. No `just doctor`, GPU discovery/runtime, desktop execution,
shader, server, dependency addition, pigment solve, WP5 work, or protected asset
inspection occurred.

## 5. Disposition

The implemented moving residual, direct work signs, potential ordering, deterministic
quadrature traversal, dense envelope, dependency boundary, full-`u64` serializer, and
atomic functional interface are promising. Nevertheless, WP4-M-001 through
WP4-M-005 are required corrections. The current code and capsule cannot certify the
governing smooth history, do not use one certified increment through the AVF/chain
path, omit normalized work/chain gates, and lack production-connected mutation
defenses for HDA-003 and the essential `I*` term. WP5 progression is therefore not
authorized.

WP4 moving-gap CPU oracle is not accepted for research progression to WP5.
