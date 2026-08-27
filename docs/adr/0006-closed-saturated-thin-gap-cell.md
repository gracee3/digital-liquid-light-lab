# ADR 0006: Closed Saturated Thin-Gap Cell

Status: Accepted

Context: Independent [apparatus/physics](../research/reviews/review-a-apparatus-physics.md)
and [numerical-interface](../research/reviews/review-b-numerical-interface.md) reviews
found that the earlier bake-off compared free-surface, gap-filled, and hybrid occupancy
models before defining one physical experiment. Pull, local gap change, empty-region
semantics, variable-gap continuity, topology changes, and optical normals therefore had
incompatible meanings. The [cross-review synthesis](../research/cross-review-synthesis.md)
dispositions the findings without changing either review.

Decision: The first simulation backend will model one **Closed Saturated Thin-Gap
Cell** as a deliberate perceptual-physics apparatus, not as a universal analog liquid-
light model.

- A fixed planar domain `Omega` has a prescribed gap `b(x,y,t) > 0` and a closed,
  no-through-flow perimeter.
- Exactly two immiscible physical liquids fill every column. Phase 0 may be a clear
  carrier/background liquid; Phase 1 may be the contrasting/dispersed liquid. Phase 0
  is not void. Both liquids are depth-averaged across the local gap.
- With volume fractions `alpha_i` and conservative areal amounts `q_i = b alpha_i`,
  the identities are `alpha_0 + alpha_1 = 1` and `q_0 + q_1 = b`.
- The first apparatus contains no free liquid-air surface, gas, vacuum, cavitation,
  nonmaterial remainder, reservoir, open boundary, or vertical layer ordering.
- Plate deformation is prescribed rather than structurally coupled. Every permitted
  gap history is volume-neutral and satisfies `integral_Omega b dA = constant`; local
  press is paired with lift elsewhere. Uniform global expansion/contraction and
  unpaired pull are invalid.
- Both future candidate families must provide a discrete moving-gap balance consistent
  with `partial_t b + div F = 0` and `partial_t q_i + div F_i = S_i`, with
  `sum_i F_i = F` and `sum_i S_i = 0`. Flux, pressure/momentum, interface, and
  discretization choices remain candidate-native.
- Material editing is conservative two-liquid exchange. Adding Phase 1 removes the
  same local amount of Phase 0; removing Phase 1 restores Phase 0. Pigment changes a
  bounded carrier concentration rather than liquid volume and must move consistently
  with its carrier phase.
- The first bake-off represents only grid-resolved material structures. It contains no
  particle population, resolved/dispersed conversion, or sub-grid breakup/coalescence
  model. A research prototype may use a documented immediate-coalescence policy for
  resolved same-phase contact, but must not claim predictive drainage-film physics.
- Planning-level optical semantics expose `b`, `q_0`, `q_1`, phase identities,
  carrier-bound pigment, plate geometry/normals, and represented liquid-liquid
  interface normal/curvature. There is no free-surface normal or vertical order.
  Meniscus-like response is an explicitly artistic real-time optical closure; refraction,
  focusing, and caustic-like response remain renderer responsibilities.
- The production-solver bake-off compares Candidate H, a viscous-dominated
  Darcy/Hele–Shaw-style family, and Candidate M, a conservative variable-gap
  depth-averaged momentum family with additional inertial freedom. Candidate M's more
  specific mathematical name remains undecided.
- Numerical eligibility gates precede visual scoring. A failed gate cannot be offset by
  appearance.

Consequences: The apparatus, occupancy, phase count, boundary topology, permitted gap
actuation, source semantics, and maximum optical claims are now fixed for the first
backend. The mathematical form of H and M, interface method, wetting/contact model,
dimensionless regime, numerical method, state storage, precision, GPU layout, and
performance remain undecided. The current implementation freeze remains in force until
the revised [roadmap](../roadmap.md) reaches a solver-family ADR.

Alternatives: A free-surface thin film; a partially filled hybrid; a gas/cavitation
model; an open or reservoir-fed cell; a compliant plate; global plate separation;
N-phase, vertically layered, particle, or full-3D models. These remain documented future
research directions. Vantzos/Herson thin-film work remains a morphology, conservation,
pigment, and optical-height reference and a possible future backend, but is retired from
the fair first production-solver bake-off.

Reconsider when: Evidence requires free-surface behavior, air/cavitation, external
volume exchange, structural compliance, more than two physical phases, vertical order,
resolved/dispersed conversion, or another apparatus. Such a change requires a separate
apparatus mode and ADR; it must not silently widen this decision.
