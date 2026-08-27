# Cross-Review Synthesis: Closed Saturated Thin-Gap Cell

**Status:** Apparatus decision recorded; solver implementation remains frozen

**Decision date:** 2026-08-27

**Baseline reviewed:** `411c4b891eba1344a2e15956e0033335f2782055`

**Historical evidence:** [Review A — apparatus/physics](reviews/review-a-apparatus-physics.md) at `4409597b39f48f5a4792a2fc1cdf3bc6eadb2389`; [Review B — numerical interface](reviews/review-b-numerical-interface.md) at `09e37ec15b852501398c6691d7a6d30ed5272931`

**Decision record:** [ADR 0006](../adr/0006-closed-saturated-thin-gap-cell.md)

The two reviews are preserved as independent historical evidence. This synthesis
dispositions their findings; it does not rewrite either report or imply that either
reviewer endorsed the resulting decision.

## Decision summary

The first simulation backend will represent one deliberately bounded perceptual-physics
apparatus: a **Closed Saturated Thin-Gap Cell**. Every column between the plates is
occupied by exactly two immiscible physical liquids. The planar perimeter is closed and
has no through-flow. The prescribed gap may vary locally only when its integrated volume
is unchanged. There is no free liquid-air surface, gas, vacuum, cavitation, reservoir,
or nonmaterial remainder in this first apparatus.

This decision makes the apparatus coherent enough for the next bounded task: a
mathematical specification of two candidate closure families. It does not select a
solver, phase-interface discretization, storage representation, GPU layout, or
production implementation.

## 1. Review A findings

[Review A](reviews/review-a-apparatus-physics.md) concluded that blocking ambiguity
prevented a fair bake-off. Its findings are retained here by ID and disposition:

| Finding | Review A conclusion | Disposition in this decision |
|---|---|---|
| `APA-001` | O1 free surface, O2 gap fill, and O3 hybrid are different apparatuses. | Closed by choosing only saturated O2 for the first backend. |
| `APA-002` | Pulling a sealed, rigid, filled cell needs a volume-supply mechanism. | Closed by prohibiting unpaired pull and all net-volume gap changes. |
| `APA-003` | Commands need explicit topology, plate law, sources, and reservoirs. | Closed for the first apparatus by a closed perimeter, prescribed volume-neutral gap, and conservative phase exchange. |
| `APA-004` | Variable-gap Candidate C cannot retain ordinary constant-depth incompressibility. | Becomes a mandatory eligibility condition for Candidate M. |
| `APA-005` | Coalescence, rupture, gas creation, and resolved/dispersed conversion need closures. | Narrowed to resolved structures and an explicit non-predictive immediate-coalescence prototype policy; all other listed closures are deferred. |
| `APA-006` | Darcy, Brinkman, inertia, compliance, and film closures must remain distinct. | Candidate H is viscous-dominated; Candidate M naming remains open for the mathematical specification. Compliance and wall-film extensions are not silently included. |
| `APA-007` | Optical normals and paths need interface-specific meaning and explicit absence. | Closed for the selected apparatus by naming only plate and in-plane liquid-liquid interface geometry; no free-surface normal exists. |
| `APA-008` | Stills do not determine dynamics. | Remains open; temporal targets require licensed or controlled evidence. |
| `APA-009` | Scenes lack sufficient normalization and initial-condition detail. | Remains a required input to the mathematical and discrete specifications. |
| `APA-010` | The roadmap prejudged a constant-depth momentum solver. | Closed by replacing that stage with the H/M research sequence. |
| `APA-011` | Static refraction and overlap are weak momentum discriminators. | Adopted: they become non-ranking optical controls. |
| `APA-012` | Wetting, hysteresis, regularization, and wall films cannot be hidden. | Remains a bounded mathematical-specification question and mandatory disclosure. |

## 2. Review B findings

[Review B](reviews/review-b-numerical-interface.md) independently reached the same
readiness conclusion and emphasized the numerical contract:

| Finding | Review B conclusion | Disposition in this decision |
|---|---|---|
| `BNI-001` | Material/void language is not a closed phase ontology. | Closed: Phase 0 is a physical clear liquid, never canonical void; no other empty state exists. |
| `BNI-002` | A peripheral reservoir label is not a boundary condition. | Closed by excluding reservoirs and using a closed no-through-flow perimeter. |
| `BNI-003` | Conservative state should use `q_i = b alpha_i` and reproduce moving-gap continuity. | Adopted as a shared physical requirement and mandatory diagnostic. |
| `BNI-004` | N-phase eligibility needs bounds, symmetry, reduction, wall, and tension checks. | Narrowed to exactly two phases for the first bake-off; bounds, sum closure, pair data, and absence semantics still apply. N-phase generalization is deferred. |
| `BNI-005` | Phase, mass/momentum or flux, and pigment transport need one consistent flux ledger. | Adopted as a mandatory candidate requirement. |
| `BNI-006` | Numerical reconnection is not physical drainage or predictive coalescence. | Adopted; resolved immediate coalescence is labeled a research approximation and is not drainage-film validation. |
| `BNI-007` | The old A/B/C candidates required unequal extensions. | Closed by retiring free-surface A and comparing only H/M inside one apparatus. |
| `BNI-008` | Optical export must be typed and partial rather than fabricate missing geometry. | Adopted; the first apparatus exports only semantics it represents. |
| `BNI-009` | Numerical verification must precede scene scoring. | Adopted as mandatory gates before any visual score. |
| `BNI-010` | Fairness means common physical traces and native discretizations, with non-arithmetic failure states. | Adopted; gate failure cannot be compensated by visual points. |
| `BNI-011` | Dynamic tests discriminate; static optics cannot repair numerical failure. | Adopted in the revised scene and scoring order. |
| `BNI-012` | Roadmap Stage 1 prejudged Candidate C. | Closed by the revised roadmap. |
| `BNI-013` | The packet was suitable for criticism, not frozen implementation. | Historical review cycle completed; implementation remains frozen. |
| `BNI-014` | Equal calendar time did not normalize unequal formulation maturity. | Adopted: eligibility/verification precedes bounded tuning, and incomplete evidence is not solver inferiority. |

## 3. Areas of agreement

The reviews agree that:

- occupancy and boundary topology must precede solver comparison;
- a clear liquid is occupied material, not empty space;
- changing gap requires a depth-integrated conservation law;
- an ordinary constant-depth `div u = 0` projection is insufficient for variable gap;
- candidate-native state and diagnostics should remain native;
- pigment must travel consistently with its carrier phase;
- topology changes need declared semantics and cannot inherit physical timing from grid
  reconnection;
- still images supply morphology and optical cues, not temporal evidence;
- optical state must not invent a free surface, normal, vertical order, or population;
- conservation, bounds, equilibrium, rest, and convergence are gates rather than
  weighted aesthetic preferences; and
- the old roadmap and three-candidate bake-off were internally inconsistent.

## 4. Complementary concerns

Review A contributes the apparatus-level control-volume critique: occupancy, plate
contact, boundary topology, wetting, wall films, and the physical meaning of press and
pull. Review B contributes the discrete consequences: conservative areal phase amounts,
summed flux closure, phase/momentum/pigment consistency, candidate eligibility,
reason-coded missingness, and pre-visual numerical gates.

Together they show why a visual target cannot define an experiment by itself. Review A
asks what physical column and boundary exist; Review B asks what state and residuals
would prove that a discretization represents that choice.

## 5. Genuine disagreements, if any

No substantive incompatibility was found. The reports differ in emphasis and sometimes
severity. Review A classifies undeclared topology change as a bake-off blocker;
Review B classifies it as a high concern while still requiring an explicit gate before
coalescence scoring. Review A centers wall/contact and apparatus regimes; Review B
centers phase reduction, flux consistency, and scoring fairness. These are complementary
threshold judgments, not competing apparatus recommendations.

Neither review selected the Closed Saturated Thin-Gap Cell. That selection is a project
decision made after considering both reports.

## 6. Rejected apparatus alternatives

The following alternatives are rejected **for the first backend and first production-
solver bake-off**, not erased from research history:

- O1 free-surface films with a liquid-air height field;
- O3 hybrid columns with unfilled geometric remainder;
- gas-filled, vacuum, or cavitating regions;
- open boundaries or peripheral reservoirs;
- rigid sealed cells with independent local or global pulling;
- uniform global expansion or contraction of the plate gap;
- compliant-wall or fluid-structure coupling;
- more than two physical liquid phases;
- vertically ordered layers;
- resolved/dispersed conversion, particle populations, or statistical microdroplets;
- sub-grid breakup, drainage-film, or coalescence prediction; and
- full 3D, particle-fluid, phone/browser, or multi-GPU scope.

Vantzos and Herson free-surface work remains valuable as a morphology,
mass-conservation, pigment-transport, and optical-height reference and as evidence for a
possible future free-surface backend. It is not a peer in the revised saturated-cell
bake-off.

## 7. Selected apparatus and rationale

### Occupancy and materials

The fixed planar domain is `Omega`. The prescribed gap is `b(x,y,t) > 0`. Exactly two
immiscible physical liquids occupy the gap everywhere:

- Phase 0 may be the clear carrier or background liquid;
- Phase 1 may be the dispersed or contrasting liquid;
- both liquids are depth-averaged across the local gap;
- both phases have physical and optical properties; and
- pigments are independent transported species carried by one phase.

Multiple visible colors do not imply additional physical phases. Vertical layer order
is not represented. Phase 0 must not be named or interpreted as void in canonical
first-backend semantics.

The conceptual identities are

$$
\alpha_0 + \alpha_1 = 1,
$$

$$
q_i = b\alpha_i,
$$

and

$$
q_0 + q_1 = b.
$$

### Closed geometry and gap actuation

The perimeter has no through-flow. Plate deformation is prescribed, not structurally
simulated. Every permitted gap history satisfies

$$
\int_\Omega b(x,y,t)\,dA = \text{constant}.
$$

A local press is paired with lift elsewhere. A control may directly provide a volume-
neutral deformation or conceptually project a requested shape onto the admissible
volume-neutral set. That projection is an interaction semantic, not a selected
algorithm.

This choice is intentionally narrower than a reservoir-fed hypothesis. It closes the
integral compatibility condition without inventing external volume, gas, or compliance,
while retaining local pressure-driven displacement and variable-gap optical depth.

### Conservative transport

Both candidate families must realize a discrete relation consistent with

$$
\partial_t b + \nabla\!\cdot F = 0
$$

and

$$
\partial_t q_i + \nabla\!\cdot F_i = S_i,
$$

with

$$
\sum_i F_i = F, \qquad \sum_i S_i = 0.
$$

These are shared physical requirements, not a discretization choice. The flux,
pressure, momentum, interface, and time-integration closures remain candidate-native.

`ExchangeMaterial` replaces one liquid with the other locally without changing total
occupied gap. Removing Phase 1 therefore replaces it with Phase 0. Pigment injection
changes a bounded carrier concentration, not liquid volume, and pigment transport must
use a flux consistent with its carrier phase.

### Resolved topology and optics

Only grid-resolved material structures participate in the first bake-off. There is no
population state or resolved/dispersed conversion. Same-phase contact may use a
documented immediate-coalescence policy in a research prototype, but the result is an
artistic/numerical topology closure, not predictive drainage-film physics.

For optics, `q_i` is the per-phase path amount. Pigment concentration modifies phase
absorption. Plate normals may be derived from prescribed plate geometry; in-plane
interface normal and curvature may be derived from the represented phase interface.
There is no liquid-air surface normal or vertical-order claim. Meniscus-like edge
response is an explicitly labeled artistic real-time approximation based on the liquid-
liquid interface and material contrast. Refraction, edge focusing, and caustic-like
response remain renderer responsibilities.

## 8. How each blocker is closed

| Blocking ambiguity | Closure for the first apparatus |
|---|---|
| O1/O2/O3 comparison | Select saturated O2 only; no occupancy transition exists. |
| Missing volume under pull | Prohibit unpaired pull and all non-volume-neutral gap histories. |
| Undefined boundary/reservoir | Use a closed no-through-flow perimeter; no reservoir state exists. |
| Unclear press conservation | Require prescribed, positive, integral-volume-neutral `b`; local press is paired lift. |
| Ambiguous injection/removal | Use conservative two-liquid exchange; pigment changes no liquid volume. |
| Ordinary incompressibility under variable gap | Require candidate-native discrete moving-gap continuity and its residual. |
| Undefined void/gas optics | Remove void/gas from the apparatus; transparent regions are Phase 0 liquid. |
| Unequal A/B/C eligibility | Retire free-surface A and define H/M against the same saturated-cell problem. |
| Hidden topology/conversion | Resolve only grid structures; disclose immediate coalescence; defer all sub-grid models. |
| Fabricated optical geometry | Export only phase paths, plate geometry, and represented liquid-liquid interfaces. |
| Visual points masking numerical failure | Apply mandatory gates before visual scoring, with no compensating points. |
| Roadmap preselection | Replace constant-depth Stage 1 with the ordered H/M research sequence. |

## 9. Remaining risks

- Candidate H and M governing equations, asymptotic regimes, and boundary conditions are
  not yet specified.
- The admissible smoothness, slope, amplitude, and actuation rate of `b` are unknown.
- Density/viscosity ratios, capillary and Bond numbers, gap aspect ratio, and any
  inertial measures need definitions and test ranges.
- The liquid-liquid interface representation, mobility or regularization, pairwise
  tension, and wall/contact model remain unselected.
- No discretization has yet shown exact or bounded phase-sum closure under changing gap.
- Candidate M needs a conservative areal momentum and pressure constraint derived from
  the same phase fluxes; its appropriate family name is unresolved.
- Minimum meaningful droplet and filament width relative to interface width and grid is
  unresolved.
- Immediate coalescence needs a reproducible trigger and convergence interpretation.
- Pigment concentration variables, diffusion, sources, and boundedness need a
  formulation-neutral physical specification.
- The artistic meniscus closure needs optical calibration and must not be mistaken for
  a simulated free surface.
- Licensed temporal evidence and performer-derived pacing targets remain absent.
- No project solver measurement or production-performance evidence exists.

## 10. Explicitly deferred capabilities

- free-surface films;
- gas, air entry, vacuum, and cavitation;
- open boundaries and reservoirs;
- global plate expansion or contraction and unpaired pull;
- structural plate compliance;
- N-phase physical mixtures beyond two liquids;
- vertical layering;
- resolved/dispersed conversion and particle populations;
- sub-grid breakup, wall-film drainage, and predictive coalescence;
- particle fluids and full 3D;
- phone and browser targets; and
- dual-GPU execution.

Storage, Rust types, precision, texture/buffer choice, grid size, production solver,
phase-interface discretization, and detailed optical implementation are also deferred.

## 11. Consequences for the bake-off

The fair production-solver bake-off now contains two closure families:

- **Candidate H:** viscous-dominated Darcy/Hele–Shaw-style two-liquid phase flow under
  prescribed variable gap.
- **Candidate M:** conservative variable-gap depth-averaged momentum flow with
  additional inertial freedom and a compatible two-liquid interface method.

Candidate M is not yet named Brinkman, unsteady Brinkman, depth-averaged Navier–Stokes,
or another formulation. That classification belongs to the mathematical specification.

Both candidates may retain native state, variables, solvers, and numerical controls,
but must receive the same `b`, material properties, initial areal amounts, conservative
exchange, forcing histories, observation windows, and optical semantics. Numerical
gates precede all visual evaluation. Static absorption, refraction, and caustic-like
tests calibrate the renderer and do not rank momentum closures.

## 12. Consequences for the roadmap

The old generic constant-depth 2D incompressible Stage 1 is retired. The implementation
freeze remains until these ordered research stages are complete:

1. mathematical specification of Candidates H and M;
2. discrete invariant and diagnostic specification;
3. low-resolution disposable bake-off;
4. numerical-gate evaluation;
5. visual and performer evaluation only for passing candidates;
6. solver-family ADR; and
7. production backend implementation.

The existing analytic preview remains a pipeline proof, not a fluid solver or benchmark.

## 13. Evidence still needed before production implementation

Before production implementation, the project still needs:

- a bounded continuum specification for H and M, with shared domain, units, reference
  scales, material data, gap history, boundary conditions, initial state, and forcing;
- a discrete invariant specification covering phase sum, inventories, gap continuity,
  pigment/carrier consistency, corrections, and nonfinite-state detection;
- equilibrium, parasitic-velocity, rest, manufactured/reference, time-step, grid, and
  interface-width tests with predeclared acceptance logic;
- a minimum-resolved-structure definition and explicit coalescence classification;
- offline optical fixtures for per-phase path length, absorption, interface normals,
  meniscus approximation, refraction, and focusing;
- licensed temporal material or controlled apparatus observations for pacing and
  performer evaluation;
- complete software and named-hardware provenance for measurements; and
- specialist criticism of the mathematical/discrete specifications and resulting
  evidence capsule.

The project is ready to commission the bounded mathematical-specification task. It is
not ready to implement either candidate, run the bake-off, select a solver family, or
claim production performance.
