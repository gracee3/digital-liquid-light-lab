# Review N — Candidate H WP4 Review M correction closure

Status: **independent correction-closure review; Review M findings closed and the WP4
CPU research gate accepted**

Date: 2026-08-28

## 1. Identity, independence, and scope

This fresh review audits exact baseline
`3443faf96d2251ebd86603947fdd647f51ec6d73` on
`review/h-wp4-review-m-correction-closure`. The corrected implementation is exact source
`a91968057082732e9a4e57e127629b2f63cb1a79`; the baseline adds only the frozen
superseding capsule.

I implemented none of WP1--WP4. I read the repository guardrails, the governing
[state/operator](../numerics/h-discrete-state-and-operators.md),
[time-coupling](../numerics/h-time-coupling-and-solves.md),
[invariant/gate](../numerics/h-discrete-invariants-and-gates.md),
[reference-test](../numerics/h-reference-test-specification.md), and
[run-card/evidence](../implementation/h-run-card-and-evidence-contract.md) contracts;
[Review M](review-m-h-wp4-moving-gap-oracle.md); the
[WP4 implementation record](../implementation/h-wp4-moving-gap-oracle.md); the
[Review M correction record](../implementation/h-wp4-review-m-correction-record.md);
the exact WP4 source, tests, fixture, and evidence generator; and the complete
[superseding capsule](../evidence/h/wp4/moving-gap-v2-review-m-corrections/README.md).
I inspected and changed no other worktree.

This review fixes no implementation, test, card, dependency, capsule, ledger, README,
or roadmap. It changes exactly this new review document and authorizes no GPU, desktop,
renderer, shader runtime, server, pigment, performance, benchmark, production-solver,
Candidate H selection, or universal-regime claim.

## 2. Review M finding closure

### WP4-M-001 — CLOSED

The `h-moving-gap-controls-v2` card binds a cycle and duration, interval fractions,
analytic temporal contract, deterministic probe count, rest requirements, Test 4
Gaussian construction, exact spatial-shape bits, lobe membership, command/compensation
pair, raw requested increment, dependent-last certificate, admitted endpoint, and
separate trace identities. The compiler accepts only the reviewed analytic contract;
a forged Test 4 label cannot substitute another shape or endpoint because the generated
shape, raw increment, dependent-last volumes, once-formed endpoint, and hashes are all
rechecked at native-bit identity.

For cycle fraction $u=t/T_a$, the bound path is

$$
s(u)=\sin^2(\pi u),\qquad
\frac{ds}{dt}=\frac{\pi}{T_a}\sin(2\pi u).
$$

The canonical forward interval has $T_a=0.2$, $u:0\to1/2$, and
$\Delta t=0.1$. Thus $s$ advances exactly from zero to one, both endpoints are at
rest, and the largest certified cell-rate magnitude occurs at $u=1/4$:

$$
0.01\frac{\pi}{0.2}=0.15707963267949<0.16.
$$

The reverse interval binds the same cycle at $u:1/2\to1$ and returns both gaps and the
uniform carrier state without repair. The code additionally evaluates the analytic rate
at the two interior critical fractions so the maximum is not inferred from the nine
ordinary probes alone.

The Test 4 spatial field is constructed from deterministic 16-by-16 midpoint cell
averages of the two specified Gaussians, followed by the specified inventory ratio and
infinity normalization. Independent symmetry evaluation gives `[1,-1]` on the
canonical `2x1` grid and `[1,0,-1]` on the three-cell grid in exact arithmetic; the
stored three-cell negative lobe differs only by the retained binary64 reduction
roundoff. Nonzero cells must lie in one declared lobe, lobe signs must oppose, the
declared pair must connect command to compensation, and the dependent cell must remain
inside the compensation lobe. The admitted temporal samples are formed from the
certified dependent-last `delta_b`, so the visible dependent correction is included in
the path rather than hidden in an endpoint.

The positive forward/reverse cycle, volume/pair/rest checks, rapid and sharp controls,
global-volume and positive-floor controls, explicit one-step-jump rejection, and
three-cell distant-support rejection all pass with distinct stable outcomes. A jump or
distant shape cannot be relabeled as the Gaussian path without failing the independent
contract/shape/raw-increment checks.

### WP4-M-002 — CLOSED

`AdmittedGapHistory` owns a private immutable `delta_b` formed once as certified
`DeltaV/area`. `MovingGapStep::certified_line_gap` uses it for every AVF line value,
and the chain contraction uses the same slice. Continuity and direct gap work continue
to consume the authoritative certified `DeltaV`.

The awkward endpoint fixture proves the distinction for both signs: the capsule stores
certified bits `[13800290266158863483,4576918229304087675]`, while endpoint
re-subtraction yields `[13800290266158863488,4576918229304087680]`. The committed test
checks an AVF line bit and the gap-conjugate contraction against the certified values.
The required combined AVF/chain re-subtraction mutation failed that test by one native
bit and passed again after both source files returned to their original SHA-256 values.

### WP4-M-003 — CLOSED

The card freezes positive `energy_reference` and `time_reference`, the
`h-moving-work-normalization-v1` identity, and separate normalized tolerances for chain
absolute value, chain change, corrected budget, and potential-event identity. The
reported physical signed values remain separate.

The implemented normalized chain gate is

$$
\frac{|\delta_{\rm chain}|}
{|\Delta E|+|\langle\mu,\Delta q\rangle_C|
+|\langle\chi_b,\Delta b\rangle_C|+E_r}.
$$

The corrected budget gate is

$$
\frac{|r_E^{\rm corrected}|}
{|\Delta E/\Delta t|+D_H+D_\phi+|W_f|+|W_b|+|W_S|
+|\delta_{\rm chain}/\Delta t|+E_r/T_r}.
$$

The raw diagnostic uses the same denominator without a chain-rate term, and the
potential-event gate is

$$
\frac{|\Delta E_\Phi-\Delta\mathcal W_\Phi|}
{|\Delta E_\Phi|+|\Delta\mathcal W_\Phi|+E_r}.
$$

All are homogeneous under a common energy-unit scaling; the power formula also remains
homogeneous when the declared time unit and every rate transform consistently. The
committed scale test changes every chain/work physical term and reference scale by a
factor of 100 while retaining the normalized values. Quadrature comparison gates the
refined normalized chain value and the absolute change between the two normalized
values. Final admission gates only the normalized corrected budget and normalized chain
defect. Potential admission likewise consumes the normalized identity defect, not its
signed joule value.

### WP4-M-004 — CLOSED

The public test/evidence boundary is the same project-owned `IntegratedFaceVolume`
object constructed inside production moving Schedule R. It forms every interior
`dt*A_f*F_f` once, stores positive exact zero for exterior faces, and scatters the same
stored object with opposite signs.

The HDA-003 production-object rows are bound at both required time steps:

| Time step | Native row bits |
| --- | --- |
| `0.1` | `[4499996747668599604,4508328406979235021,13733051523722221978]` |
| `1/60` | `[4501497947544389769,4506677087115865840,13732488573768800666]` |

Both runs retain exact dependent-last structural sum, nonzero interior objects,
positive exterior zero, and exact shared-face cancellation. The prohibited independent
rate sums remain nonzero diagnostics only. Replacing production scatter with
`DeltaV/dt`, `face_volume/dt`, cell-rate accumulation, and final multiplication by
`dt` made the committed HDA-003 test fail on a native-bit row mismatch. The test passed
again after the production source returned to its original SHA-256.

### WP4-M-005 — CLOSED

The committed three-cell fixture has nonuniform phase and two independent interior
gradients. Its expected values come from a separately written explicit discrete-energy
function and centered finite differences; it does not call the production residual,
operator builders, or variation implementation for its expected values.

At $\theta=0.37$, the capsule reports maximum errors
`2.2929130816251586e-11` for `mu` and `7.826039816194452e-11` for `chi_b`, both below
the frozen `2e-8` comparison. My separate explicit three-cell energy calculation agreed
with all cellwise derivatives within `1.7e-10`; its separately evaluated interpolation-
adjoint contribution predicts a sign-reversal separation of approximately
`0.0933283045`, consistent with the capsule's `0.09332830449983459`. Reversing only the
production $I^*$ sign failed the committed test at `chi cell 0`, then passed after the
source hash was exactly restored.

## 3. Previously confirmed WP4 scope

No regression was found in the previously confirmed WP4 scope. The restored 17-test
suite covers GL8 symmetry, positive weights, sum, and degree-15 exactness; fixed-gap
analytic reduction without GL8; constant-phase moving algebra; direct gap-work sign;
separate source, force, pressure, and gap ledger terms; potential-event ordering and the
density-matched null; deterministic panel doubling and replay; strict-cap failure;
signed chain convention; dense-envelope enforcement; nonfinite and evidence-write
failure; unchanged old state; and checkpoint absence after every failure.

The H manifest still pins `faer=0.24.4` with default features disabled and exactly
`std,linalg`; execution remains explicitly `faer-Par-Seq`. The locked resolved graph
contains no Rayon package and no `faer` sparse, random, or NPY feature. `faer` reports
MSRV 1.84.0 and MIT; every external package in the H closure has declared permissive
license metadata. This is dependency compatibility evidence, not legal or distribution
approval. Pigment remains `not-evaluated-wp4-v1`; no deferred scope was relabeled.

## 4. Required evidence closure

All 25 tracked capsule hashes pass. The complete 41-entry raw manifest also passes at
the exact declared ignored path,
`target/h-research/evidence/wp4-moving-gap/a91968057082732e9a4e57e127629b2f63cb1a79/`.
Before the immutable raw evidence was delivered into this isolated worktree, a fresh
run of the committed generator using the frozen source identity independently recreated
all 30 generator-owned numerical, candidate, result, failure, and resolved-card
artifacts; every one matched its raw-manifest SHA-256 byte for byte.

I then verified the full delivered manifest independently and inspected the 11
historical provenance/storage snapshots. They bind source commit
`a91968057082732e9a4e57e127629b2f63cb1a79`, an empty tracked-status record, Rust and
Cargo 1.97.1, Ubuntu 26.04, the recorded Intel i5-1145G7 CPU, available-byte and
free-inode values, the complete locked dependency tree, the resolved feature tree, and
third-party license metadata. The source identity, feature closure, and licenses agree
with the capsule and current independent audits. The raw directory contains exactly
those 41 hash-bound artifacts plus its own `artifacts.sha256` manifest. No substantive
evidence mismatch remains.

## 5. Mutation and validation record

Before mutation, the focused suite passed normally and with `--test-threads=1`
(`17/17` each). The three mutations were applied one at a time:

1. Production divide/remultiply continuity failed
   `hda003_native_bits_and_awkward_rates_remain_diagnostic_only` with exit 101 and a
   native-bit row mismatch.
2. AVF plus chain endpoint re-subtraction failed
   `certified_delta_b_drives_avf_line_and_chain_without_endpoint_resubtraction` with
   exit 101 and a one-bit line-gap mismatch.
3. Essential $I^*$ sign reversal failed
   `three_cell_independent_energy_derivatives_discriminate_mu_and_i_star_chi` with exit
   101 at `chi cell 0`.

Each mutation was exactly reverted before the next. The restored hashes were
`602d2d012e05c3e0512dc90507084c5ff4526c7d0ea47ad04971d293c0cf1378`
for `moving_residual_cpu.rs`,
`b4658663818e49981ee5f2a76f80b503052036aa4ed171129a39f130af9c4e9d`
for `work_budget_cpu.rs`, and
`fcfd9a47ba43127542a24fc738f2465797a3254f4fa17df7ce0203fdf3147b73`
for `moving_gap_cpu.rs`. Every targeted test then passed, and the source/test diff was
empty.

At the restored baseline, all of the following passed:

- `cargo fmt --all --check`;
- focused WP4 tests normally and serially;
- locked workspace all-target checking;
- locked workspace all-target tests normally and serially;
- warning-denied locked workspace all-target Clippy;
- locked workspace documentation tests;
- locked dependency and resolved-feature inspection, including negative Rayon, random,
  and NPY inverse-dependency probes;
- resolved external-license metadata inspection;
- all 25 tracked capsule hashes;
- fresh byte reproduction of all 30 generator-owned raw artifacts;
- all 41 frozen raw-artifact hashes and their provenance snapshots;
- `git diff --check`;
- relative Markdown target and fragment validation;
- exact one-file review allowlist; and
- `just validate`.

No `just doctor`, GPU discovery/runtime, desktop launch, renderer runtime, server, WP5,
pigment, protected-asset inspection, or implementation fix occurred.

## 6. Disposition

WP4-M-001 through WP4-M-005 are independently closed, the previously confirmed WP4
source/test behavior has not regressed, and both tracked and raw evidence gates pass.
This accepts the bounded CPU research oracle only; it does not select Candidate H as a
production solver, certify performance, or broaden the deferred WP5 scope.

WP4 moving-gap CPU oracle is accepted for research progression to WP5.
