# ADR 0002: Fixed-step simulation boundary

Status: Accepted

Context: Instrument and render cadence vary while simulation needs reproducible timing.

Decision: Advance one narrow backend in fixed increments, cap catch-up, interpolate the remainder, and discard/log excess backlog.

Consequences: Deterministic scheduling and explicit overload behavior; interpolation state is required.

Alternatives: Variable delta or render-locked simulation.

Reconsider when: a validated integrator requires adaptive stepping with equivalent replay guarantees.

