# Review I closure loop 1 — Candidate H WP1/WP2

Status: **independent targeted closure review; one required correction remains open**

Date: 2026-08-28

## 1. Identity, authority, and scope

This fresh closure review audits exact baseline
`be66c981962a0ed278bf648c100eb62caae73427`. The correction implementation is
`5ce84fced438a84721a60cba3404a82c3601bff7`; the baseline adds only its frozen
capsule. I implemented none of WP1/WP2 or either correction loop and am not the
primary Review I author.

I read Reviews H and I, both correction records and capsules, ADR 0008, the
WP1/WP2 gates, the run-card/evidence and oracle specifications, and the corrected
source, card, and tests. This review is limited to HIA-002, HIA-003, and HIA-007
loop-1 closure plus regression checks on the other Review H findings. It performs
no implementation correction, WP3 work, GPU discovery, desktop execution, shader
work, solve, or benchmark.

## 2. Loop-1 findings

### HIA-002 — CLOSED

Every multiplier attempt records all four evaluation outcomes, realized point bits
and spacings, substitution flags, evaluation order, and each admitted scaled-residual
vector. `selected_attempt`/`selected_multiplier` and
`sensitivity_attempt`/`sensitivity_multiplier` identify the two studies actually
used. From those records I independently reconstructed the unequal-central weighted
numerator, its participant-magnitude denominator, the selected column, and the
relative-infinity selected/alternate comparison. The identities agree with the
stored column, cancellation metric, and sensitivity metric. Rejected samples retain
their stable outcome rather than a fictitious value.

### HIA-003 — NOT CLOSED — arbitrary closures can emit authoritative Jacobian evidence

The card correction itself is sound: `b_next` is strict-schema input, compilation
forms `b_old + delta_v / cell_area` once, requires positive finite bitwise identity,
and retains the endpoint. Endpoint forgery rejects as `invalid-gap-endpoint-v1`.
The original opaque dependent-last certificate is retained, and the card-backed
Schedule R preparation verifies the fixed endpoint and emits authoritative residual
evidence.

The Jacobian authority boundary remains bypassable. Public
`finite_difference_jacobian_from_card(card, x, evaluate)` derives controls from the
card, but accepts an arbitrary caller-supplied state and evaluation closure. It then
unconditionally changes the result label from `diagnostic-non-authoritative` to
`resolved-run-card-authoritative`. The closure need not evaluate Schedule R, use the
card-prepared step, or even depend on the supplied state. Therefore unrelated
residuals can still be presented as gate-authoritative evidence under a valid card.
The current connected-card test demonstrates the intended calling convention, not
enforcement of it.

This conflicts with Review H's requirement that gate-bearing residual/Jacobian
preparation accept only compiled validated-card data and with ADR 0008's single
run-card/evidence authority. Required correction: make the authoritative Jacobian
entry point own Schedule R evaluation from the resolved card and validated unknowns,
or otherwise use a type boundary that cannot accept an arbitrary evaluator. Keep the
generic closure API explicitly diagnostic and unable to emit the authoritative label.

### HIA-007 — CLOSED for the requested bounded fixtures

The correction adds independent unequal-realized-step bit assertions, adjacent-value
substitution, cancellation and sensitivity rejection, sample/attempt reconstruction,
endpoint forgery, direct Schedule R continuity-multiplier and pressure-gauge columns,
connected-card labeling, and hand-computable energy and inventory anchors. The direct
columns pin `dt * cell_area = 0.0125` and `cell_area = 0.125` independently of the FD
implementation. Existing tests retain all three stencils, doubled-point admission,
stable nonfinite/domain failures, HDA-003, gauge/rest packing, operator identities,
and repeatability.

The connected-card test cannot close the HIA-003 authority defect because it supplies
the correct closure voluntarily; that API defect is not relabeled as a test-coverage
failure here.

## 3. Mutation, reconstruction, and regression evidence

- Negating the backward stencil's base coefficient made
  `backward_stencil_and_complete_evidence_are_independent` fail its independent
  analytic derivative assertion. The source was exactly reverted.
- Replacing stored-volume continuity with `delta_v/dt`, face-volume division by
  `dt`, and final row remultiplication made
  `hda003_stored_bits_rates_and_shared_faces` fail its exact conservation witness.
  The source was exactly reverted.
- Inspection and fixtures confirm perturbations are rebuilt from untouched `x`, all
  four samples are evaluated in declared order, selected and alternate candidate
  indices point back to their recorded attempts, and the cancellation/sensitivity
  formulas use those exact candidates.
- Endpoint formation, bitwise forgery rejection, opaque certificate retention,
  thin-grid geometry, checked dimensions/allocation, standalone nonfinite failures,
  shared-face integrated-volume scattering, fixed-gap AVF/operator anchors, phase
  inventory, and pressure gauge behavior remain intact.
- HIA-001, HIA-004, HIA-005, HIA-006, and HIA-008 remain closed. HIA-009 remains a
  bounded independent-coverage risk and HIA-014 remains an empirical WP3+ risk; no
  solver, moving-gap acceptance, GPU, or benchmark claim is inferred.

No temporary mutation remains. The worktree returned to the exact reviewed source
before this document was added.

## 4. Validation

At the reviewed source, focused crate tests passed in parallel and with
`--test-threads=1`. Workspace all-target checks/tests, warning-denied all-target
Clippy, workspace documentation tests, formatting, dependency-tree inspection,
repository validation, `git diff --check`, and relative Markdown link/fragment
validation passed. The H research crate retains only its focused `serde`,
`thiserror`, and `toml` dependency set and no numerical, GPU, or parallel dependency;
their resolved license metadata is unchanged and permissive. A supplementary
`cargo deny check licenses` was not a usable gate because this repository has no
deny configuration, so the tool's empty default allowlist mechanically rejected every
workspace license, including MIT and Apache-2.0; this is recorded rather than called a
license-audit pass.

## 5. Final disposition

HIA-002 and HIA-007 are closed, and all previously closed Review H findings remain
closed. HIA-003 remains a required correction because the generic evaluator accepted
by the card wrapper can emit `resolved-run-card-authoritative` Jacobian evidence.
WP1/WP2 promotion and WP3 progression are not authorized.

**Review H required corrections are not closed; WP1/WP2 implementation is not accepted
for research progression.**
