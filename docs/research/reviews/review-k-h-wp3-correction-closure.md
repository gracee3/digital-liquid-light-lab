# Review K — Candidate H WP3 correction closure

Status: **independent correction-closure review; acceptance withheld**

Date: 2026-08-28

## 1. Identity, independence, and scope

This fresh review audits exact baseline and source head
`030a4d95c9ac232440c0dd0897a378ef84aeb0c4` on
`review/h-wp3-review-j-correction-closure`. The corrected implementation is
`adeaf2191ded1087248701fd935fb730bed79a96`, canonical serialization is
`690bf610bc57a1a758bb8147f1f9e988fabe7fd8`, calibration/hash binding is
`27417534e0a9b180109de99f94a5747aaabc9d3c`, and the baseline adds only the
frozen correction record and capsule.

I implemented none of WP3 and did not conduct primary
[Review J](review-j-h-wp3-fixed-gap-oracle.md). I read that review, the
[correction record](../implementation/h-wp3-review-j-correction-record.md), the
[superseding capsule](../evidence/h/wp3/fixed-gap-v2-review-j-corrections/README.md),
[ADR 0008](../../adr/0008-candidate-h-research-implementation-boundaries.md),
the [WP3 gate](../implementation/h-work-packages-and-gates.md), the
[reference-oracle plan](../implementation/h-reference-oracle-plan.md), the
[run-card/evidence contract](../implementation/h-run-card-and-evidence-contract.md),
the fixed-gap [time/solve contract](../numerics/h-time-coupling-and-solves.md),
the [invariant and threshold gates](../numerics/h-discrete-invariants-and-gates.md),
and the [reference-test specification](../numerics/h-reference-test-specification.md).
I inspected the complete corrected source, tests, cards, generated card bytes,
tracked capsule, and retained raw evidence.

This review changes exactly this document. It fixes no implementation, test,
card, capsule, fixture, or status file; adds no dependency; and authorizes no
WP4, GPU, desktop, renderer, shader, server, performance, benchmark,
production-solver, or Candidate H selection claim.

## 2. Findings closed by the correction

### WP3-J-001 — CLOSED

`LinearDisposition` now has exactly the seven stable outcomes required by
`h-dense-linear-result-v1`. Only `linear-solve-admissible` contains a solution.
Input nonfiniteness, unusable factorization, rank/pivot rejection, nonfinite
solution, residual/backward-error rejection, required-diagnostic absence, and
success remain distinct project results.

The wrapper sets and verifies `faer::Par::Seq`, materializes row-major unit-lower
and upper factors, validates the exposed permutation, and independently computes
the row-infinity norm of `P A - L U`. It also recomputes `A x-b`, the normative
backward error, solution norm, pivot extrema/ratio, and the explicitly labeled
max-absolute-element growth heuristic. Condition evidence is tagged and gives a
reason when not computed. A required condition estimate produces
`linear-required-diagnostic-unavailable` rather than a zero or an admitted
update.

I independently checked the pivoted `[[0,2],[1,3]]` system: the result is
`x=[1,2]`, permutation `[1,0]`, a valid factor reconstruction, and an admitted
backward error at the recorded floor. Invalid permutation, nonfinite factor,
inconsistent factors, singular/rank-deficient input, nonfinite input, required
diagnostic absence, excessive backward error, and nonfinite-solution behavior
all reject without an update. Temporarily removing the row permutation from the
factor reconstruction made the independent pivoted-system test fail; the source
was exactly reverted.

### WP3-J-002 — CLOSED

Newton now always emits terminal evidence and a terminal iteration record.
Raw/scaled block residuals, scaled update blocks, merit, line-search trials,
linear disposition, and linear diagnostics are retained where applicable.
Convergence precedes stagnation, and the schema and driver both enforce the
50-iteration hard cap. Base-domain, base/trial nonfinite, all-trial domain
rejection, finite Armijo exhaustion, FD failure, linear failure, stagnation, and
iteration cap have distinct dispositions/codes.

Independent execution confirmed nonunit scaling, an actually accepted
`alpha<1`, exact-root terminal evidence, deterministic replay, domain-only trial
rejection, finite globalization exhaustion, linear failure, and iteration cap.
I strengthened the window-one probe temporarily from an initial root to
`R(z)=z` starting at `z=1`; it required the zero-residual state and subsequent
zero update, then accepted with three records. A temporary ordering regression
that prevented post-update convergence made this probe return `Stagnation`.
Both the temporary probe edit and source mutation were exactly reverted.

## 3. Findings not closed

### WP3-K-001 / WP3-J-003 — REQUIRED CORRECTION — the grid-separation calibration predicate compares unlike diagnostics

The nested tolerance ladder and two time-step solves are real and deterministic.
The two tightest accepted states are bit-identical, and the `dt=0.05` versus
`dt=0.1` state difference is the recorded
`1.741360232266803e-2`. The card freezes absolute/relative block criteria,
initial-guess policy, linear identity/features/serial mode, required diagnostics,
retry policy, evidence identity, and external calibration hashes.

The claimed grid separation does not implement the governing threshold
procedure. `independent_grid_energy_separation` does not solve the calibration
fixture on a refined grid or compare the same physical diagnostic across grids.
It directly evaluates free energy for a two-cell `[0.4,0.6]` field and a
separately interpolated four-cell field, then returns an energy difference.
`run_calibration_study` compares the tolerance plateau's `q1` infinity norm
against that energy scalar by taking their numerical minimum. Conservative
amount and energy have different dimensions, so the inequality
`plateau_state_inf <= 0.1 * grid_energy_separation_abs` is not a meaningful
separation predicate. The exact zero plateau does not cure that dimensional
error.

The threshold gate requires a plateau in physical diagnostics to lie below
changes caused by independent time-step and grid refinement. A like-for-like
solved grid refinement (or a separately calibrated same-diagnostic comparison)
is still required. Therefore the mandatory calibration stop condition remains
active and WP3-J-003 is not closed.

### WP3-K-002 / WP3-J-004 — REQUIRED CORRECTION — not every failure retains an identified unchanged old state

The accepted-path diagnostics are materially improved. They retain both phase
inventories and source-adjusted expectations, pointwise volume closure,
positive-exact-zero boundary flux, exact shared-face cancellation, multiplier,
Darcy/phase dissipation, force/source work, fixed-gap chain defect, signed
budget, and three face-law residuals. Admission gates those diagnostics, and a
checkpoint is not returned until the evidence sink supplies a nonempty durable
receipt. The evidence-write failure test confirms no checkpoint and unchanged
card state.

However, the correction claim that every failure retains the immutable old-state
identity is false. `solve_fixed_gap_card` returns envelope failures with
`old_state=None`; step-preparation and old-state-identity failures also return
`old_state=None`. `failed_result` nevertheless sets `old_state_unchanged=true`
unconditionally. An assertion without the identified before/after state is not
the required atomicity evidence. Tests exercise only the evidence-sink failure's
identity path; they do not establish complete old-state identity across envelope,
preparation, Newton, admission, and evidence failures. WP3-J-004 therefore
remains open at its explicit all-failure requirement.

### WP3-K-003 / WP3-J-005 — REQUIRED CORRECTION — canonical labels exceed the executed reference-test coverage

The capsule contains five byte-canonical generated cards, complete candidate and
accepted result records, a calibration artifact, compact diagnostics, tracked and
raw manifests, dependency/toolchain/CPU/OS provenance, and a clean tracked-state
predicate. Every tracked artifact hash and all 25 raw hashes verified. The raw
and tracked calibration study and all six resolved cards are byte-identical.

The suite nevertheless does not execute all coverage that its `test_ids` claim:

- Test 3 requires two otherwise-identical density-matched traces, one with zero
  potential and one with the declared tilt, followed by paired state, flux,
  energy, and pressure comparisons. The suite contains only one pure-Phase-0
  card with potential `[1,-1]`; there is no otherwise-identical zero-potential
  trace or paired comparison. Calling that single scenario a “potential pair”
  does not supply the missing experiment.
- The card labeled Test 11 is a two-cell relaxation. It does not instantiate the
  circular inclusion, constrained stationarity solve, shape diagnostics, or
  refinement/sensitivity observations specified by Test 11. If those portions
  are deferred, they must be reported not evaluated rather than counted as
  canonical coverage.
- Test 15's iteration-cap and nonfinite behavior is tested at lower-level APIs,
  but the oracle suite does not run the applicable failed steps with complete
  before/after state identity and retained failure evidence. This compounds
  WP3-K-002 rather than closing Test 15's atomic propagation requirement.

The repeated pure-Phase-0 calls, constant hold, closed-wall relaxation,
source-exchange diagnostics, signed fixed-gap energy budget, and diagnostic
pressure shift are useful bounded tests. They do not replace the missing paired
Test 3 experiment or the unexecuted Test 11/Test 15 requirements. WP3-J-005 is
not closed.

## 4. Additional verified boundaries and limitations

- The deterministic initial guess is owned by the resolved card path: old `q1`
  plus admitted source exchange, old constitutive chemical potential, mean-zero
  pressure, and zero multiplier. No caller supplies an initial vector to the
  oracle.
- The dense envelope enforces `nx<=16`, `ny<=16`, and `N<=256`; `16x16` gives
  `769` unknowns and `591,361` dense entries. Above-envelope dimensions reject
  before a dense solve.
- The manifest pins `faer=0.24.4`, disables defaults, and enables only
  `std,linalg`. The resolved feature graph contains no Rayon package and no
  sparse, random, or NPY feature. The external dependency closure has declared
  license metadata; `faer` and `faer-traits` report MIT. This is a bounded
  compatibility observation, not legal or distribution approval.
- The raw evidence is retained at the exact path declared by the capsule in the
  correction implementation worktree. The review worktree does not duplicate
  that ignored evidence directory. This review verified it in place.
- The older WP3 implementation record still says canonical evidence is pending
  and names `wp3-calibration-rest-v1`; the correction record and v2 capsule carry
  the current identity. That stale record should not be treated as current gate
  evidence.

## 5. Validation and preservation

At exact baseline `030a4d95`, all of the following passed:

- formatting;
- H-research all-target tests, normally and with `--test-threads=1`;
- workspace all-target checks and tests, including serial tests;
- warning-denied workspace all-target Clippy;
- workspace documentation tests;
- `just validate`;
- `cargo tree -p liquid-light-h-research -e features --locked` and the negative
  Rayon inverse-dependency probe;
- resolved external-license metadata inspection;
- tracked and raw SHA-256 manifests plus exact resolved-card/study byte
  comparisons;
- `git diff --check`; and
- relative Markdown target/fragment checks for this review.

The two temporary source mutations and the strengthened temporary window-one
probe were exactly reverted before this document was added. Tracked/index state
was quiet at that point. No protected visual reference was enumerated or
inspected. No GPU discovery, `just doctor`, desktop execution, server access,
shader work, sparse dependency, WP4 implementation, or benchmark occurred.

## 6. Disposition

WP3-J-001 and WP3-J-002 are closed, and substantial parts of WP3-J-004 and
WP3-J-005 are now evidenced. WP3-J-003 remains blocked by a dimensionally invalid
grid-separation comparison; WP3-J-004 remains open because early failures lack
an identified old state; and WP3-J-005 remains open because canonical labels do
not match the executed Test 3, Test 11, and Test 15 coverage.

WP3 fixed-gap CPU oracle is not accepted for research progression to WP4.
