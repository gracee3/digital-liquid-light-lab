# Review I closure loop 2 — Candidate H WP1/WP2

Status: **independent final targeted closure review; accepted**

Date: 2026-08-28

## 1. Identity, authority, and scope

This fresh review audits exact baseline
`8046afefd4a12d55c9e77abe557011e1bd012ca6`. The final correction
implementation is `3f66c29199ca32e52adb394c3692a1fe85404d39`; the baseline adds only
its frozen correction capsule and record. I implemented none of WP1/WP2 and
performed none of the earlier Review H or Review I correction reviews.

I read [Review H](review-h-cpu-residual-jacobian-slice.md),
[Review I closure loop 1](review-i-h-wp1-wp2-correction-closure-1.md), the
[loop-2 correction record](../implementation/h-cpu-residual-jacobian-review-i-correction-2-record.md),
the [loop-2 capsule](../evidence/h/wp1-wp2/review-i-corrections-v2/README.md),
[ADR 0008](../../adr/0008-candidate-h-research-implementation-boundaries.md),
the [WP1/WP2 gates](../implementation/h-work-packages-and-gates.md), and the
[run-card/evidence contract](../implementation/h-run-card-and-evidence-contract.md).
I inspected the complete corrected crate, canonical card, tests, and
baseline-relative correction diff. This review changes no implementation,
dependency, card, fixture, test, or status document. It authorizes no WP3 work,
GPU discovery, desktop execution, shader work, solve, or benchmark claim.

## 2. Final HIA-003 authority-boundary finding

### HIA-003 — CLOSED

The only public Jacobian path that emits
`resolved-run-card-authoritative` is now
`finite_difference_schedule_r_from_card(card, x)`. It accepts no evaluator.
It prepares the fixed-gap step from the supplied `ResolvedRunCard`, derives the
unknown count and finite-difference controls from that same resolved card,
unpacks every base or perturbed vector against the card grid, and calls
Schedule R internally. An external caller can select the candidate unknown
vector, as required for a Jacobian evaluation, but cannot replace the residual
function, fixed-gap preparation, grid, controls, or Schedule R path.

The generic closure-based `finite_difference_jacobian` remains public only as a
diagnostic operator and always returns `diagnostic-non-authoritative`. A full
source search found exactly two Jacobian authority-label construction sites:
the diagnostic constructor and the sealed card-backed relabeling site. The
removed `finite_difference_jacobian_from_card` symbol is absent from source and
exports, so no closure-taking card wrapper remains.

The identity chain is sealed for this bounded WP1/WP2 contract. A
`ResolvedRunCard` has private card, grid, canonical-byte, certified-increment,
and endpoint fields with read-only accessors. Strict parsing retains the exact
canonical bytes, constructs and retains the opaque dependent-last certificate,
forms and bit-checks the endpoint once, and validates Schedule R dimensions,
inputs, scales, per-column FD controls, reductions, failure policy, evidence
configuration, and provenance. Card-backed residual preparation checks the
retained endpoint and certificate before marking Schedule R evidence
authoritative. Capsule metadata independently binds the reviewed source SHA;
the card does not contain a self-referential digest.

This closes the sole loop-1 blocker. The connected-card regression also pins
independent continuity-multiplier and pressure-gauge columns while requiring the
sealed entry point's authoritative label.

## 3. Required mutations and regression audit

- Negating the backward stencil's base coefficient caused
  `backward_stencil_and_complete_evidence_are_independent` to fail its
  independently expected derivative. The mutation was exactly reverted.
- Replacing stored integrated-volume assembly with `delta_v / dt`, face-rate
  scattering, and final multiplication by `dt` caused
  `hda003_stored_bits_rates_and_shared_faces` to fail its exact conservation
  witness. The mutation was exactly reverted.
- HIA-001 remains closed: cancellation and adjacent-step sensitivity use the
  declared versioned formulas, recorded candidate attempts, and distinct stable
  failures.
- HIA-002 and HIA-007 remain closed: evidence records every ordered sample and
  bit pattern needed to reconstruct central and both one-sided columns, and the
  independent analytic, substitution, doubled-point, nonfinite, Schedule R,
  energy, inventory, and gauge anchors remain present.
- HIA-004, HIA-005, HIA-006, and HIA-008 remain closed: endpoint/certificate
  identity, opaque validated geometry, checked arithmetic and allocation,
  standalone finite-domain rejection, one stored integrated-face-volume path,
  and the HDA-003 bit witness remain intact.

HIA-009 remains a bounded independent-coverage risk and HIA-014 remains an
empirical WP3-and-later risk. Neither is converted into a solver, performance,
production, GPU, or benchmark claim. No temporary mutation remains; before this
document was added, both reviewed source files matched baseline `8046afe`
exactly.

## 4. Validation

At the exact reviewed source, the H research package passed all-target tests in
parallel and with `--test-threads=1`. Workspace all-target checks and tests,
serial workspace all-target tests, warning-denied workspace all-target Clippy,
workspace documentation tests, formatting, `git diff --check`, and
`just validate` passed.

`cargo tree -p liquid-light-h-research -e features` confirms the bounded crate
still resolves only `serde`, `thiserror`, `toml`, and their parsing/procedural
support. No numerical, GPU, or parallel dependency entered this gate. Resolved
feature and license metadata were inspected. All relative links and fragments
introduced by this review resolve. Tracked/index state was quiet before this
one-file review change, and no unexpected path was observed.

## 5. Final disposition

HIA-001 through HIA-008 are closed at baseline `8046afe`. The second and final
correction loop has sealed the remaining HIA-003 Jacobian evidence-authority
boundary. The acceptance is limited to WP1/WP2 research progression and does
not itself accept WP3 or any GPU, product, production-solver, performance, or
benchmark claim.

All Review H required corrections are closed; WP1/WP2 implementation is accepted for research progression.
