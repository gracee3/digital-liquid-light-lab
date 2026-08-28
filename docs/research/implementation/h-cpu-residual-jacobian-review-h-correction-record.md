# Review H WP1/WP2 correction record

Status: **CORRECTED-PENDING-TARGETED-VERIFICATION**

Date: 2026-08-28

This record is bounded to Review H findings HIA-001 through HIA-008. It does not
authorize WP3, a CPU oracle, GPU work, a production solver, or a benchmark. The
canonical implementation-record filename remains
`h-cpu-residual-jacobian-slice.md`; Review H found no normative broken reference
that would justify renaming it.

## Finding dispositions

- **HIA-001 — CORRECTED-PENDING-TARGETED-VERIFICATION.** The versioned
  `fd-cancellation-weighted-ratio-v1` diagnostic records the infinity norm of
  the weighted stencil numerator divided by the participating weighted
  residual magnitude. `fd-step-sensitivity-relative-inf-v1` compares the
  selected column with the next admitted declared-multiplier column, including
  the exact two-zero-column case. Missing alternates fail explicitly.
- **HIA-002 — CORRECTED-PENDING-TARGETED-VERIFICATION.** Column evidence now
  retains semantic identity, base bits, all multiplier attempts, first and
  doubled samples, requested and realized steps and bits, adjacent-value
  substitutions, evaluation order/outcomes, formal order, metrics, evaluation
  count, and complete column values.
- **HIA-003 — CORRECTED-PENDING-TARGETED-VERIFICATION.** The strict resolved
  run card retains its exact canonical bytes and validates provenance,
  geometry, old state, certified increment, endpoint gap, material/forcing/
  source inputs, timestep, scales, per-column FD controls, reductions, failure
  policy, and evidence format. The SHA-256 identity is deliberately external
  to avoid a self-referential card.
- **HIA-004 — CORRECTED-PENDING-TARGETED-VERIFICATION.** The certified gap is
  opaque and retained by the prepared step. Schedule R consumes that original
  certificate and scatters each once-materialized integrated face volume with
  opposite signs; exterior entries remain positive exact zero.
- **HIA-005 — CORRECTED-PENDING-TARGETED-VERIFICATION.** Grid, face, and gap
  fields are private with read-only accessors. Cell/face/matrix arithmetic is
  checked, reservations are fallible, and nonpositive or nonfinite geometric
  measures are rejected before assembly.
- **HIA-006 — CORRECTED-PENDING-TARGETED-VERIFICATION.** Public assembly and
  operator paths validate lengths, finite scalar/field domains, positive
  measures where required, and finite materialized results with stable errors.
  FD controls are validated before the base residual.
- **HIA-007 — CORRECTED-PENDING-TARGETED-VERIFICATION.** Independent tests pin
  central, forward, and backward derivatives, doubled-point evidence,
  alternate studies, nonfinite failures, and complete evidence fields. A
  temporary backward base-coefficient sign mutation made the independent
  backward test fail and was exactly reverted.
- **HIA-008 — CORRECTED-PENDING-TARGETED-VERIFICATION.** HDA-003 retains the
  certified increment and shared integrated-face path. A temporary
  divide/assemble/remultiply cell-rate mutation made the native conservation
  fixture fail and was exactly reverted.

## Retained risks

HIA-009 and HIA-014 remain risks unless Review I independently narrows them.
No statement here converts thin independent coverage or research-envelope
limits into universal numerical guarantees.
