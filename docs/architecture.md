# Architecture

The CPU owns configuration, window lifecycle, monotonic input snapshots, the fixed-step accumulator, command encoding, and diagnostics. The GPU owns render resources now and will own all evolving solver fields later. Routine simulation readback is prohibited: explicit diagnostics and exports must justify synchronization.

Simulation time advances in profile-selected fixed increments independent of redraw cadence. Catch-up is bounded; interpolation retains the fractional remainder; excessive backlog is discarded and logged. `SimulationBackend` returns a GPU-object-free representation. The renderer consumes that representation and a target view, and cannot observe input or advance state.

The bootstrap analytic representation proves those seams only. It is not a fluid solver,
apparatus model, or benchmark. No solver implementation is authorized by this document.

## Selected first research apparatus

[ADR 0006](adr/0006-closed-saturated-thin-gap-cell.md) selects a **Closed Saturated
Thin-Gap Cell** for the first backend:

- a fixed planar domain with prescribed positive gap `b(x,y,t)`;
- a closed, no-through-flow perimeter;
- exactly two immiscible physical liquid phases filling every column;
- both liquids depth-averaged across the local gap;
- Phase 0 as a possible clear carrier/background liquid, never canonical void;
- Phase 1 as the contrasting or dispersed liquid;
- no free liquid-air surface, gas, cavitation, reservoir, or vertical layer order; and
- prescribed gap deformation whose integrated volume is constant.

Conceptually, `q_i = b alpha_i`, `alpha_0 + alpha_1 = 1`, and `q_0 + q_1 = b`.
Every permitted local press is paired with lift elsewhere. The mathematical and discrete
specifications must require moving-gap continuity and per-phase conservative transport,
but the exact flux, pressure/momentum, interface, and solver closures remain undecided.

Material editing exchanges the two liquids without changing occupied gap. Pigment is a
bounded transported species carried by one phase and changes no liquid volume.

## Simulation-to-optics semantics

The planning-level `ThinLayerOpticalState` meaning for this apparatus includes the gap,
the two per-phase path amounts, stable phase identities, carrier-bound pigment, plate
geometry/normals, and represented in-plane liquid-liquid interface normal/curvature.
It has no free-surface normal, gas path, dispersed population, or vertical ordering.
Meniscus-like response is an explicitly artistic real-time optical closure. Refraction,
edge focusing, and caustic-like response remain renderer responsibilities.

These are semantic requirements, not a Rust type, GPU storage layout, precision choice,
or shader interface. Rendering continues to consume representations and never input
events or simulation mutation.

## Research boundary

The revised bake-off compares two candidate closure families inside this single
apparatus: viscous-dominated Candidate H and variable-gap depth-averaged momentum
Candidate M. Both retain native internal state and solvers while exposing the same
physical traces and mandatory diagnostics. The implementation freeze remains until the
[roadmap](roadmap.md) reaches a reviewed solver-family ADR.

Free-surface, N-phase, vertically layered, resolved/dispersed, particle, full-volume,
mobile/browser, and multi-GPU work remain research paths rather than commitments.
Portable limits and explicit capability logs continue to guard `wgpu` backends.
