# Candidate H CPU residual/Jacobian slice implementation record

Status: **implemented research target; independent implementation review pending**

Date: 2026-08-28

## Scope and claims

This record covers WP1 and WP2 only. `liquid-light-h-research` is a removable, serial,
CPU-only `f64` workspace crate. It has no product-crate, GPU, solver, or new third-party
dependency. Its numerical code is independently authored and uses explicit loops and
`Vec` storage.

The implemented target includes strict versioned run-card parsing, the equal-area
uniform Cartesian grid and finite-volume operators, fixed-gap Schedule R residual
evaluation, standalone integrated-continuity assembly for HDA-003, and the
`h-fd-jacobian-v1` dense finite-difference boundary. Raw evidence defaults to
`target/h-research/evidence/`; no evidence, hash writer, accepted state, or authoritative
gate capsule is generated or tracked.

This is not a fluid-solver completion, benchmark, production backend, Candidate H/M
selection, or validation of moving-gap AVF quadrature. The full Schedule R evaluator
rejects nonzero certified gap increments with
`unsupported-moving-gap-residual-v1`; the standalone HDA-003 operator admits them in
integrated volume units.

## Implemented contract

- Cells use `i + nx*j`. All positive-x faces precede all positive-y faces; each interior
  face is stored once and exterior flux is positive exact zero.
- Only `hx`, `hy`, and the common cell area survive validation. Per-cell areas and
  nonuniform edges reject as `unsupported-grid-unequal-area-v1`.
- Unknown and residual order is `[q1_next, mu_bar_Q, p, lambda_p]` and
  `[R_mu, R_phase, R_cont, R_gauge]`, each of length `3N+1`.
- The chemical row uses the denominator-free quartic divided difference and midpoint
  gradient. Darcy, diffusion, phase, and time-integrated total face fluxes are each
  materialized once in deterministic face order.
- Integrated continuity starts from certified dependent-last `Delta V`, scatters each
  shared `Delta t*A_f*F_f` with opposite signs, and adds the uniformly scaled border.
  No authoritative cell gap-rate array exists.
- The Jacobian stores `data[row*columns+column]`, uses explicit scaled maps and controls,
  records requested/realized points and bit patterns, and deterministically selects an
  unequal-step central, forward, or backward second-order stencil. No first-order
  fallback, clipping, pressure projection, or repair exists.

## Tracked fixture provenance

The canonical tiny run card is
`crates/liquid-light-h-research/tests/fixtures/run-cards/v1/tiny-fixed.toml`. Its exact
tracked bytes are retained. At implementation validation, independent system
`sha256sum` reported:

```text
bbce2eee145194f4a2403280f78d2527b6828c009ddb557998cb42201b049b52
```

The fixture's digest-shaped field is deliberately only schema-validation data; the
crate does not claim it hashes itself and no hashing dependency was added.

## Structural dense envelope

For `16x16`, `N=256`, the target has 769 unknowns, 591,361 dense entries, and 4,730,888
bytes of `f64` matrix storage (about 4.51 MiB). An all-central construction requires
1,539 residual evaluations including the base. These are arithmetic inventory facts,
not runtime, throughput, memory-peak, or benchmark measurements.

## Explicit deferrals

WP3 and later remain out of scope: factorization, linear solving, Newton/globalization,
time stepping, accepted-state generation, moving-gap AVF quadrature/work, manufactured
convergence, pigment, GPU work, renderer/desktop integration, visuals, benchmarks,
multi-GPU work, and production selection.
