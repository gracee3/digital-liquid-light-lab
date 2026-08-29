# WP3 Review K final-loop correction record

This record addresses only the three remaining findings in
[Review K](../reviews/review-k-h-wp3-correction-closure.md). It is the second and final
permitted WP3 correction/closure loop. The implementation remains pending a different
fresh independent closure review; this record grants no WP3 acceptance or WP4 authority.

## Exact ancestry and evidence identity

- Review K: `6863fc656859e3981df8df66a6ad6805a4e6fbf2`.
- Final-loop implementation correction: `201fec4780f03151406976469d74ea234fc8b436`.
- Card/hash binding and authoritative evidence source:
  `52cff4d285576dd6bff63d8586d685ebaf765084`.
- Raw evidence root:
  `target/h-research/evidence/wp3-fixed-gap/52cff4d285576dd6bff63d8586d685ebaf765084/`.
- Superseding capsule:
  [`fixed-gap-v3-review-k-corrections`](../evidence/h/wp3/fixed-gap-v3-review-k-corrections/README.md).

## Finding closure map

### WP3-K-001 / WP3-J-003 — `CORRECTED-PENDING-FINAL-CLOSURE`

The calibration predicate no longer compares a conservative-amount norm with an energy
difference. It now solves the same analytic linear phase profile on the same physical
domain at `2x1` and `4x1`, using exact cell averages, and compares accepted free energy
like-for-like. The tolerance ladder, time-step probes, and grid probe all retain
accepted states, accepted energy, and exact derived card bytes.

The normative predicate compares the accepted-energy change between the two tightest
tolerance levels against accepted-energy changes from both independent time-step and
solved grid probes. At the recorded source and arithmetic environment, the tolerance
plateau is `0`, the time-step separation is `4.724869064593115e-4`, and the solved-grid
separation is `1.4420010207865097e-3`. The card names
`solved-linear-profile-energy-2x1-4x1-v1`; no mixed-dimension minimum remains.

### WP3-K-002 / WP3-J-004 — `CORRECTED-PENDING-FINAL-CLOSURE`

`solve_fixed_gap_card` snapshots the immutable old state before envelope or preparation
checks. Its identity contains the run ID, exact old `q1` and old-gap arrays, optional
derived inventories/energy, and a reason code if a derived diagnostic itself is
unavailable. Every resolved-card result now carries that identity, reports it unchanged,
and returns no checkpoint on failure.

The executed Test 15 oracle suite covers envelope, moving-gap preparation, old-state
diagnostic, Newton iteration-cap, post-solve admission, and evidence-write failures.
Every case retains the exact before-state identity and no checkpoint. A separate
nonfinite-card preflight records that no solver was invoked and that the input state bits
were unchanged. This supplements the pre-existing lower-level domain, nonfinite,
linear, finite-difference, and globalization tests.

### WP3-K-003 / WP3-J-005 — `CORRECTED-PENDING-FINAL-CLOSURE`

The canonical labels now match executed scope. Seven exact generated cards cover the
nontrivial constant hold (Test 1), pure-Phase-0 rest (Test 2), an otherwise-identical
density-matched zero/tilt pair (Test 3), closed-wall conservation and dissipation
(Tests 6 and 9), conservative source exchange (Test 7), and shifted-pressure gauge
evaluation (Test 16). The paired Test 3 artifact reports zero `q1`, total-flux,
phase-flux, and mean-zero-pressure differences; the signed energy difference is
`-1.3877787807814457e-17` with zero common-potential integral.

Test 15 is executed separately as the failure suite described above. Test 11 is
explicitly `not-evaluated-wp3-v1`: WP3 does not claim a circular-inclusion constrained
stationarity solve, geometric observables, or a refinement family. Those belong to the
later complete reference-test harness after its scale gate. The between-state potential
jump subcase remains accurately deferred to WP4 rather than being mislabeled as a WP3
result.

## Required final closure probes

The final reviewer must independently verify the like-for-like solved calibration,
exact card and study hashes, all identified-old failure paths, the executed Test 3 pair,
the oracle-level Test 15 suite, and the explicit Test 11/potential-jump deferrals. It
must also recheck the previously closed linear/Newton contracts and canonical
mass/energy/gauge gates for regression. It changes exactly one new review document,
fixes no implementation, and may accept WP3 only with the prescribed exact conclusion.
