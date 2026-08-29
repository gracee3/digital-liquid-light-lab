# Candidate H CPU-oracle campaign ledger

Status: **WP1–WP4 remotely promoted; WP5 bounded scale gate next**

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

## WP4 moving-gap CPU-oracle gate

- accepted gate SHA: `5960b5e2643d2f2886de274ea32b98c32039128b`;
- verified remote ref: `origin/research/candidate-h-cpu-oracle` at the same SHA;
- remote verification occurred before this administrative status update;
- final correction evidence source SHA:
  `a91968057082732e9a4e57e127629b2f63cb1a79`;
- superseding capsule:
  [`moving-gap-v2-review-m-corrections`](../evidence/h/wp4/moving-gap-v2-review-m-corrections/README.md);
- final independent conclusion: **WP4 moving-gap CPU oracle is accepted for research
  progression to WP5.**

The linear ancestry retains the moving-gap implementation and first capsule, the
full-`u64` evidence-serialization correction, independent Review M, all five Review M
corrections, the superseding capsule, and independent Review N. Accepted evidence binds
the smooth rest-to-rest Test 4 path, immutable certified increment, normalized
chain/work gates, between-state potential ordering, GL8 continuation, production
HDA-003 rows, three-cell independent `mu`/`chi_b` anchor, atomic failure, and the dense
envelope. The accepted scope remains serial `f64` and `nx<=16`, `ny<=16`, `N<=256`.
Pigment, manufactured convergence, above-envelope dense solves, a sparse/reference
path, GPU, benchmark, performance, production-solver, and universal regime claims are
not authorized by this gate.

## Worktree and preservation record

Each accepted gate was validated, pushed, and verified before its completed worktrees
were removed normally. WP4's generated/ignored worktree outputs were removed with its
completed worktrees after the tracked capsule and remote ancestry were verified. The
campaign now uses the protected checkout and
`/home/emmy/digital-liquid-light-lab-h-cpu-oracle`. `main`, Candidate M, product code,
renderer/WGSL code, GPU/server state, and protected visual-reference files were not
modified by the campaign.
