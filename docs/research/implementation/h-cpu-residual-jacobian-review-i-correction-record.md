# Review I correction loop 1 record

Status: **CORRECTED-PENDING-TARGETED-VERIFICATION**

Date: 2026-08-28

This correction is limited to the three findings left open by Review I at
`5b61d74eb79471e10b60bcf2cd013ca1cbe23baa`.

- **HIA-002 — CORRECTED-PENDING-TARGETED-VERIFICATION.** Every admitted sample
  now retains its complete scaled-residual vector. Column evidence identifies
  both selected and sensitivity attempt indices and their declared
  multipliers, so the weighted numerator, cancellation ratio, column, and
  adjacent-study comparison can be reconstructed.
- **HIA-003 — CORRECTED-PENDING-TARGETED-VERIFICATION.** The strict card now
  serializes `b_next`; compilation forms `b_old + delta_v / cell_area` exactly
  once and requires bitwise identity with the stored positive finite endpoint.
  The resolved object retains that endpoint. Card-backed residual and Jacobian
  paths label their output `resolved-run-card-authoritative`; explicitly named
  lower-level diagnostics label output `diagnostic-non-authoritative` and
  cannot be mistaken for gate evidence.
- **HIA-007 — CORRECTED-PENDING-TARGETED-VERIFICATION.** New independent tests
  pin unequal realized steps and bits, adjacent representable substitution,
  cancellation and sensitivity rejection, reconstructed sample/multiplier
  evidence, endpoint forgery rejection, direct Schedule R continuity-multiplier
  and pressure-gauge columns, connected-card authority, and independent energy
  and inventory values.

HIA-009 and HIA-014 remain risks. This record does not authorize WP3 or claim a
solver, benchmark, GPU result, or production support.
