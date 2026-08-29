# Candidate H CPU-oracle campaign ledger

Status: **WP1–WP3 remotely promoted; WP4 pending**

Date: 2026-08-28

This ledger records administrative promotion separately from implementation and review
authority. It does not turn the analytic preview into a solver or any research output
into a benchmark.

## WP1/WP2 gate

- accepted gate SHA: `ee82ebe068bc8e800215b013f1526c7705a48f09`;
- verified remote ref: `origin/research/candidate-h-cpu-oracle` at the same SHA;
- remote verification occurred before this ledger commit;
- final independent conclusion: **All Review H required corrections are closed;
  WP1/WP2 implementation is accepted for research progression.**

The linear ancestry retains Review H, the initial corrections and capsule, Review I,
two bounded correction/closure loops, their superseding capsules, and the final closure.
HIA-009 and HIA-014 remain research risks. No WP3 solve, moving-gap solve, convergence
claim, GPU discovery, desktop execution, shader change, or benchmark occurred during
this gate.

## WP3 fixed-gap CPU-oracle gate

- accepted gate SHA: `dcc23e6f9ca7d659c566101b90a551804f671592`;
- verified remote ref: `origin/research/candidate-h-cpu-oracle` at the same SHA;
- remote verification occurred before this administrative status update;
- frozen evidence source SHA: `52cff4d285576dd6bff63d8586d685ebaf765084`;
- superseding capsule:
  [`fixed-gap-v3-review-k-corrections`](../evidence/h/wp3/fixed-gap-v3-review-k-corrections/README.md);
- final independent conclusion: **WP3 fixed-gap CPU oracle is accepted for research
  progression to WP4.**

The linear ancestry retains the implementation, calibrated canonical cards, primary
Review J, two correction/evidence loops, Review K, and final Review L. The accepted
scope is the serial `f64` dense fixed-gap oracle within `nx<=16`, `ny<=16`, and
`N<=256`. The seven accepted canonical labels cover Tests 1, 2, the paired Test 3,
Tests 6 and 9, Test 7, and Test 16. Test 15 remains separately identified failure
evidence. Test 11 and the between-state potential-jump subcase are explicitly not
evaluated in WP3 and remain deferred; no moving-gap, manufactured-convergence, GPU,
benchmark, production-solver, or universal convergence claim follows.

## Worktree and preservation record

Each accepted gate was validated, pushed, and verified before its completed worktrees
were removed normally. The campaign now uses the protected checkout and
`/home/emmy/digital-liquid-light-lab-h-cpu-oracle`. `main`, Candidate M, product code,
renderer/WGSL code, GPU/server state, and protected visual-reference files were not
modified by the campaign.
