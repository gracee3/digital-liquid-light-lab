# ADR 0005: Single GPU first

Status: Accepted

Context: Multi-GPU synchronization would add complexity before a solver is measured.

Decision: Design, validate, and benchmark a single compatible GPU first. Reject accidental software adapters.

Consequences: No multi-GPU claims or scheduling; explicit software selection remains useful for diagnostics.

Alternatives: Multi-GPU from bootstrap or CPU fallback by default.

Reconsider when: a measured single-GPU implementation establishes a bottleneck and a concrete decomposition wins after transfer costs.
