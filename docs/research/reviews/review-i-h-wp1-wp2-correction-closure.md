# Review I — Review H WP1/WP2 correction closure

Status: **independent targeted closure review; required corrections remain open**

Date: 2026-08-28

## 1. Identity, authority, and scope

This review was performed in a fresh context by a reviewer who implemented none of
WP1/WP2 or its Review H corrections. The exact reviewed baseline is
`fac5b18acafae38d7e8c13685905c4ae11af2aed`; its corrected implementation object is
`7d8dbbe149fc56a38e36b17755876721f02ef3dd`, followed only by the correction capsule.
The review branch is `review/h-wp1-wp2-correction-closure`.

I read Review H, the WP1/WP2 work-package gates, run-card/evidence contract, reference
oracle plan, ADR 0008, the Review H correction record and capsule, the corrected crate,
fixture, and tests. This review is limited to HIA-001 through HIA-008 closure. HIA-009
and HIA-014 remain risks. It performs no implementation correction, solver work, WP3,
GPU discovery, desktop execution, shader work, benchmark, or product change.

## 2. Targeted closure disposition

### HIA-001 — CLOSED for the implemented diagnostic arithmetic

The code implements `fd-cancellation-weighted-ratio-v1` from the actual weighted
stencil numerator and participating scaled-residual terms. It also computes the
relative infinity-norm difference between the selected and alternate columns, including
the exact two-zero-column case, and returns distinct cancellation, missing-alternate,
and sensitivity failures. Controls are validated before the base residual.

This finding's evidence-identity aspects remain implicated by RII-002 below.

### HIA-002 — NOT CLOSED — sampled values and selected-study identity are absent

`AttemptEvidence` records coordinate bits, realized steps, substitution flags,
evaluation order, and outcome strings for all four points. It does not retain the
sampled scaled-residual vectors (or hashes) for the first or doubled samples. Nor does
`ColumnEvidence` identify which multiplier produced the selected column or which
multiplier produced the sensitivity comparison. `candidates.first()` and
`candidates.get(1)` select those studies, but that association is discarded.

Consequently a reviewer cannot reconstruct the weighted numerator, cancellation ratio,
column, or sensitivity metric from the serialized evidence. Multiple attempts may
produce the same stencil, while the final evidence records only the stencil and final
column values. This does not satisfy Review H's requirement for every sample and every
multiplier attempt, or the governing contract's requirement that all sampled points and
the adjacent step study be reconstructable.

Required correction: retain each sampled scaled-residual value or stable hash and
explicitly record the selected and sensitivity-study multiplier/attempt identities.

### HIA-003 — NOT CLOSED — the resolved card lacks endpoint authority and is bypassable

The corrected card is strict TOML, rejects unknown fields, retains canonical bytes, and
contains provenance, geometry, old state, stored increment, materials/inputs, timestep,
scales, FD controls, reductions, failure policy, and evidence configuration. It
constructs an opaque dependent-last certificate and compares its stored increments.

However, the schema contains only `b_old` and `delta_v`; it has no separately retained
endpoint gap (`b_new`) or endpoint identity/hash. No once-formed endpoint is validated
against `b_old + delta_v / cell_area`, and the correction record's claim that the
endpoint is retained is therefore unsupported by the serialized card or
`ResolvedRunCard`.

The connected-card requirement is also not enforced at the numerical API boundary.
`prepare_fixed_gap_step` remains public and accepts independently supplied grid, gap,
state, material, forcing, source, and timestep values. `finite_difference_jacobian`
remains public and accepts independently supplied `FdControls` plus an arbitrary
evaluation closure. The card-backed helpers therefore do not make residual/Jacobian
preparation accept only compiled validated-card data, as Review H required.

Required correction: serialize and validate the endpoint gap and its exact relationship
to the old gap and certified increment; retain it in `ResolvedRunCard`; and make the
gate-bearing residual/Jacobian preparation path require one compiled validated-card
object, with any lower-level test primitives clearly non-authoritative and unable to
emit gate evidence.

### HIA-004 — CLOSED for the fixed-gap data path

Grid, face, and gap fields are private. The prepared step clones and retains the
original opaque certificate. Schedule R forms each interior `dt*A_f*F_f` once in face
order, retains positive exact zero at exterior faces, and scatters the stored interior
value with opposite signs. It does not synthesize a replacement certificate.

The missing declared endpoint remains the HIA-003 blocker rather than being relabeled
as closed here.

### HIA-005 — CLOSED

Cell, face, and matrix dimension arithmetic is checked. Face allocation uses fallible
reservation. Nonpositive/nonfinite spacing and cell-area underflow/overflow reject.
Grid and face internals are private with read-only accessors. Construction succeeds for
`1x1`, `1xN`, `Nx1`, and rectangular grids and rejects the reviewed overflow and
underflow probes with stable reasons.

### HIA-006 — CLOSED for inspected public numerical operators

The public operator, residual, and directional-verification paths validate dimensions,
finite inputs, required positive domains, and materialized finite outputs. Standalone
continuity rejects nonfinite `dt`, multiplier, and flux. No inspected path clamps or
repairs data or returns a successful nonfinite result.

### HIA-007 — NOT CLOSED — required independent verification breadth is absent

The corrected suite adds an analytic backward-stencil test, a first-valid/
second-invalid evidence probe, and bounded overflow/underflow/nonfinite probes. The
backward test detects the required sign mutation. But the committed suite contains no
connected-card residual/Jacobian test, no explicit unequal-realized-spacing bit fixture,
no asserted adjacent-representable substitution fixture, no cancellation or sensitivity
failure fixture, no direct Schedule R analytic Jacobian column/direction anchor, and no
independent free-energy, phase/source inventory, pressure-gauge-shift, or fixed-gap AVF
chain anchor. The central directional test compares the assembled finite-difference
matrix with another finite difference of the same closure; it is not a direct Schedule R
derivative.

These omissions are explicitly required by Review H HIA-007 and HIA-009's bounded
closure remit. Passing the current 15 integration tests does not establish them.

Required correction: add the missing independent fixtures and direct Schedule R
derivatives, including cancellation/sensitivity rejection and actual realized-bit/
substitution assertions, without generating expected results from the implementation
under test.

### HIA-008 — CLOSED

The HDA-003 fixture retains the opaque certificate, pins the first two stored increment
bits against independently expressed dyadic inputs, exercises the shared integrated-face
path, and distinguishes the prohibited cell-rate representation. Replacing integrated-
volume assembly with per-cell divide/assemble/remultiply rate assembly made the native
fixture fail and was exactly reverted.

## 3. Independent mutation and probe evidence

- Changing the backward base coefficient from
  `(h1+h2)*(h2-h1)*R0` to its negative made
  `backward_stencil_and_complete_evidence_are_independent` fail at its analytic `0.8`
  derivative assertion. The mutation was exactly reverted.
- Replacing integrated-volume row assembly with `delta_v/dt`, face-volume/dt scatter,
  followed by row remultiplication by `dt` made
  `hda003_stored_bits_rates_and_shared_faces` fail: its `dt=0.1` right-associated
  conservation witness became nonzero. The mutation was exactly reverted.
- Direct inspection confirmed the three second-order stencil formulas use realized
  spacing with the correct backward sign, always rebuild samples from an untouched base,
  and validate controls before base evaluation.
- Thin-grid probes cover `1x1`, `1x3`, `3x1`, and `2x3`; overflow and cell-area
  underflow reject deterministically. Standalone nonfinite continuity and inner-product
  probes reject with stable reasons.
- The run-card fixture preserves exact input bytes, but its type/schema inventory proves
  the endpoint omission and its public API inventory proves the connected-card bypass.
- Direct operator inspection supports the accepted face orientation, incidence,
  interpolation, gradient/divergence, bordered continuity, gauge, and Schedule R signs.
  This does not substitute for the missing independent energy/inventory/gauge and direct
  Schedule R derivative tests.

No temporary mutation or probe remains.

## 4. Retained risks and scope exclusion

HIA-009 remains a risk and is not narrowed: independent mathematical coverage is still
thin, as detailed under HIA-007. HIA-014 remains `OPEN-EMPIRICAL-RISK`; WP1/WP2 provide
no Newton convergence, moving-gap conditioning, portable WGSL arithmetic,
preconditioner, or accepted-state evidence. Those omissions are correct WP3+ exclusions
and cannot be treated as WP1/WP2 success evidence.

No linear solve, Newton iteration, factorization dependency, GPU, shader, renderer,
desktop, pigment, visual, or benchmark scope was observed.

## 5. Final disposition

HIA-002, HIA-003, and HIA-007 remain required corrections. Review I therefore does not
authorize WP1/WP2 promotion or progression to WP3. The correction/closure loop must
address the concrete evidence reconstruction, endpoint/connected-card, and independent
test deficiencies above, then undergo a fresh targeted closure review.

**Review H required corrections are not closed; WP1/WP2 implementation is not accepted
for research progression.**
