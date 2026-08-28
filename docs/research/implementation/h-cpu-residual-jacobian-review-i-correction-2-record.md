# Review I correction loop 2 record

Status: **CORRECTED-PENDING-FINAL-TARGETED-VERIFICATION**

Date: 2026-08-28

This final permitted correction loop addresses only the HIA-003 authority
blocker recorded by closure review 1 at
`79b881cf8932378736348737468925bdd585ebf9`.

The authoritative Jacobian entry point no longer accepts a caller-supplied
evaluation closure. `finite_difference_schedule_r_from_card` accepts only the
resolved card and packed unknown vector, prepares the fixed-gap step from that
same card, unpacks each sample using the card grid, and evaluates Schedule R
internally. Only that sealed path emits `resolved-run-card-authoritative`. The
generic closure-based finite-difference function remains explicitly
`diagnostic-non-authoritative`.

HIA-009 and HIA-014 remain risks. WP3, GPU work, desktop execution, shaders,
and benchmark claims remain excluded.
