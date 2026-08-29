# Review L — Candidate H WP3 final correction closure

Status: **independent final correction-closure review; accepted for bounded research progression**

Date: 2026-08-28

## 1. Identity, independence, and scope

This fresh review audits exact baseline
`0d7b44a8bebd0ae24ccf1353fe291d558b67853d` on
`review/h-wp3-final-correction-closure`. The final correction implementation is
`201fec4780f03151406976469d74ea234fc8b436`, its evidence-binding commit is
`52cff4d285576dd6bff63d8586d685ebaf765084`, and the baseline adds only the frozen
v3 capsule and correction record.

I implemented none of WP3 and conducted neither Review J nor Review K. I read both
reviews, both correction records, ADR 0008, the WP3 work-package gate, reference-oracle
plan, run-card/evidence contract, fixed-gap solve and invariant specifications,
reference-test specification, corrected source/tests/cards, the v3 capsule, and its
retained raw evidence. This review fixes no implementation and authorizes no GPU,
desktop, shader, server, moving-gap, benchmark, production-solver, or Candidate H
selection claim.

## 2. Final-loop findings

### WP3-K-001 / WP3-J-003 — CLOSED

The calibration ladder and both `dt` probes are actual accepted oracle solves of the
same two-cell physical case. The grid probe independently solves the same physical
domain and exact cell averages of `phi(x)=0.3+0.4x`: `[0.4,0.6]` on `2x1` and
`[0.35,0.45,0.55,0.65]` on `4x1`. Both sides compare the same accepted-free-energy
diagnostic, not amount against energy.

Independent calculation from the retained study reproduced the two-tightest tolerance
energy difference `0`, the `dt=0.05/0.1` accepted-energy separation
`4.724869064593115e-4`, and the solved `2x1/4x1` separation
`1.4420010207865097e-3`. The four tolerance controls, two time steps, grid-probe ID,
accepted states, energies, and exact derived card bytes are retained. The calibration
card SHA-256 is `ff4e8a45afcf49113521ffbdbcb12cf7a67c5c39b320398b006ee578a015f30c`;
the study SHA-256 is
`ddb5861f0b8b96cd7988578cb6a53e698df680ee8d96f27c871d512ac584718d`.
Both hashes match the frozen canonical-suite binding.

A temporary mutation replacing the fine-grid accepted energy with the coarse value
made the calibration test fail as `calibration-grid-probe-unseparated-v1`. It was
exactly reverted.

### WP3-K-002 / WP3-J-004 — CLOSED

`solve_fixed_gap_card` snapshots the old-state identity before its envelope and
preparation gates. Envelope, moving-gap preparation, unavailable old-state diagnostic,
Newton iteration cap, post-solve admission, and evidence-write failure each retain the
exact run ID, old `q1`, and old gap, mark the state unchanged, and return no checkpoint.
Available old energy and both inventories are retained; an unavailable diagnostic is
reason-coded rather than invented. The separate nonfinite-card case rejects during
strict card resolution, records unchanged old-state bits, and records that the solver
was not invoked.

The Test 15 artifact contains resolved card bytes and complete result evidence for all
six oracle-level failures. Re-parsing each card reproduces the retained old-state
identity. A temporary mutation removing the envelope failure's old-state object made
the suite fail as `failure-suite-atomicity-v1`; it was exactly reverted.

### WP3-K-003 / WP3-J-005 — CLOSED

The seven generated labels match the executed bounded scope: Test 1 two-cell constant
hold; Test 2 pure-Phase-0 rest; Test 3 otherwise-identical density-matched zero/tilt
pair; Tests 6 and 9 closed-wall relaxation/conservation/dissipation; Test 7 conservative
source exchange; and Test 16 shifted-pressure gauge/flux evaluation. All seven are
accepted oracle solves with invariant and evidence gates.

The Test 3 resolved cards differ in prescribed potential and identity/provenance only;
both retain `delta_rho=0`. Independent comparison reproduced zero differences in
accepted `q1`, total flux, phase flux, and mean-zero pressure, signed energy difference
`-1.3877787807814457e-17`, and zero common-potential integral. A temporary mutation
breaking density matching in the tilt card made the paired canonical test fail; it was
exactly reverted.

Test 15 is separately and completely identified as failure evidence. Test 11 is
explicitly `not-evaluated-wp3-v1`; no circular-inclusion stationarity, shape, or
refinement claim is made. The between-state potential-jump subcase is explicitly
`not-evaluated-wp3-deferred-to-wp4-v1`. These deferrals are not counted among the seven
accepted fixed-gap scenarios.

## 3. Regression audit

- The project-owned dense wrapper retains exactly seven stable dispositions. Only
  `linear-solve-admissible` exposes an update. Independent fixtures cover input,
  factorization/reconstruction, rank/pivot, nonfinite solution, residual/backward
  error, required-diagnostic, and success outcomes; permutation, `P A-L U`, pivots,
  factor growth, residual, and normative backward error remain recorded.
- Newton retains terminal raw/scaled block residuals and scaled updates, distinct FD,
  linear, inadmissible-trial, globalization, stagnation, cap, and nonfinite classes,
  declared scaling, deterministic `1,1/2,...` damping, Armijo admission, and the hard
  iteration cap. Exact-root, nonunit-scale, actual damping, failure, and replay fixtures
  pass.
- Accepted checkpoints gate both phase inventories, pointwise volume closure,
  positive-exact-zero boundary flux, exact shared-face cancellation, multiplier and
  gauge rows, Darcy/phase dissipation, force/source work, fixed-gap zero chain defect,
  signed energy budget, and the three face-law residuals. Evidence persistence precedes
  checkpoint release.
- The solved envelope remains `nx<=16`, `ny<=16`, `N<=256`; the `16x16` boundary is
  `769` unknowns and `591361` dense entries.
- The dependency remains exactly `faer=0.24.4`, defaults disabled, features
  `std,linalg`, and verified `faer-Par-Seq`. The locked H feature graph has no Rayon,
  sparse-linalg, random, or NPY feature. Resolved dependency license metadata remains
  permissive; this is not legal or distribution approval.

## 4. Evidence and validation

All tracked v3 artifact hashes passed. All 26 raw hashes passed at the retained root in
`/home/emmy/digital-liquid-light-lab-h-wp3-review/target/h-research/evidence/`, and the
tracked calibration study, Test 3 pair, Test 15 failures, and resolved cards are exact
copies of their raw counterparts. The capsule records source, toolchain, target, CPU,
OS, serial policy, and clean-state provenance; these measured results are bounded to
that environment.

Formatting; focused H tests normally and serially; workspace all-target checks/tests
normally and serially; warning-denied all-target Clippy; workspace documentation tests;
locked feature/dependency inspection; resolved license-metadata inspection;
`git diff --check`; relative Markdown target/fragment validation; and `just validate`
passed. All temporary mutations were exactly reverted before this document was added.
No protected reference was enumerated or inspected, and no forbidden GPU/WP4 action
occurred.

## 5. Disposition and limitations

WP3-K-001 through WP3-K-003 are closed, and the previously closed linear, Newton,
atomicity, invariant, energy/work, envelope, dependency, and evidence findings remain
closed. This accepts only the named `f64`, serial, dense, fixed-gap research oracle and
its frozen cards. It is not a moving-gap result, benchmark, GPU result, production
solver selection, or universal convergence guarantee.

WP3 fixed-gap CPU oracle is accepted for research progression to WP4.
