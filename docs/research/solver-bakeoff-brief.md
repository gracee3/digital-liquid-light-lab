# Solver Bake-Off Brief: Closed Saturated Thin-Gap Cell

**Status:** Revised research protocol; implementation remains frozen

**Apparatus authority:** [ADR 0006](../adr/0006-closed-saturated-thin-gap-cell.md)

**Review disposition:** [Cross-review synthesis](cross-review-synthesis.md)
**Historical evidence:** [Review A](reviews/review-a-apparatus-physics.md) and
[Review B](reviews/review-b-numerical-interface.md)

## Purpose and decision boundary

This brief defines a future disposable comparison of two physical closure families
inside one common apparatus. It is not a solver implementation plan, production
approval, hardware forecast, benchmark, or solver-family decision.

The next task is a separate bounded mathematical specification of Candidates H and M.
Only after that specification and a discrete diagnostic specification are reviewed may
the low-resolution bake-off begin. Names in this document are planning semantics, not
Rust APIs, shader interfaces, storage layouts, or selected algorithms.

## Fixed common apparatus

The common experiment is a **Closed Saturated Thin-Gap Cell**:

- `Omega` is a fixed planar domain with a closed, no-through-flow perimeter;
- `b(x,y,t) > 0` is a prescribed plate-gap field;
- every column is completely occupied by liquid;
- exactly two immiscible physical liquids are represented;
- both liquids are depth-averaged across the local gap;
- Phase 0 may be a clear carrier/background liquid and is never canonical void;
- Phase 1 may be a contrasting or dispersed liquid;
- there is no free liquid-air surface, gas, vacuum, cavitation, nonmaterial remainder,
  open boundary, reservoir, or vertical layer order; and
- plate compliance is not simulated.

Let `alpha_i` be a volume fraction and `q_i = b alpha_i` the conservative areal phase
amount. The common identities are

$$
\alpha_0 + \alpha_1 = 1,
$$

$$
q_0 + q_1 = b,
$$

and

$$
q_i = b\alpha_i.
$$

Every permitted prescribed gap history satisfies

$$
\int_\Omega b(x,y,t)\,dA = \text{constant}.
$$

A local press is paired with lift elsewhere. A trace may directly provide a volume-
neutral deformation or conceptually project a requested shape onto the admissible set;
the mathematical specification must define the admissible histories, while the later
implementation may choose a reviewed method. Uniform global expansion/contraction,
unpaired pull, and external volume supply are invalid in this bake-off.

## Shared conservative requirements

Each candidate must provide a discrete moving-gap relation consistent with

$$
\partial_t b + \nabla\!\cdot F = 0
$$

and per-phase balances consistent with

$$
\partial_t q_i + \nabla\!\cdot F_i = S_i,
$$

where

$$
\sum_i F_i = F, \qquad \sum_i S_i = 0.
$$

The equations state common physical meaning, not a common discretization. Flux,
pressure or momentum, interface representation, surface force, wall model, time
integration, solver, and native residuals remain candidate-specific until the next two
specifications bound them.

### Conservative material and pigment editing

- `ExchangeMaterial` adds one phase only by removing an equal local amount of the
  other phase.
- Removing Phase 1 restores the same local amount of Phase 0.
- Exchange changes neither `b` nor total occupied volume.
- `InjectPigment` changes a bounded pigment concentration/amount in a named carrier
  phase and changes no liquid volume.
- Pigment advection and any declared diffusion/source must be consistent with the
  carrier phase flux and must not cross an absent carrier silently.

Every correction, clamp, projection, or source must be included in the candidate's
conservation ledger.

## Candidate definitions

### Candidate H — viscous-dominated confined flow

Candidate H is a Darcy/Hele–Shaw-style, viscous-dominated two-liquid phase-flow family
under prescribed variable gap.

The mathematical specification must determine its native depth flux, pressure or
potential, gap-dependent mobility/drag, phase-interface coupling, wall/contact
assumptions, forcing, and validity regime. Brinkman stress, inertia, compliance,
deposited wall films, gas, and reservoir behavior are not implied by the name and may
not be added during tuning without redefining the candidate.

Candidate H may retain native pressure/flux variables, energy or dissipation statements
where actually derived, and formulation-specific residuals. It must expose the common
phase amounts, gap, physical traces, and gates.

### Candidate M — variable-gap depth-averaged momentum

Candidate M is a conservative variable-gap, depth-averaged momentum-flow family with
additional inertial freedom and a compatible two-liquid interface method.

It must not retain ordinary constant-depth `div u = 0` while claiming variable-gap
volume. Its mathematical specification must derive the native areal mass/momentum or
equivalent flux variables, generalized pressure constraint, force/work terms, boundary
conditions, and consistent use of phase mass flux.

This brief does not decide whether M is Brinkman, unsteady Brinkman, depth-averaged
Navier–Stokes, or another named formulation. That naming requires the bounded
mathematical specification. Candidate M may retain native momentum, pressure, energy,
and residual state, but must expose the same common physical traces and gates as H.

## Retired free-surface candidate

The Vantzos/Herson free-surface thin-film family is retired from the fair first
production-solver bake-off because its native occupancy is not the selected saturated
cell. The research remains relevant as:

- a morphology reference;
- a mass-conservation reference;
- a pigment-transport reference;
- a possible future free-surface backend; and
- an optical-height reference.

See [Real-time Viscous Thin Films](https://doi.org/10.1145/3272127.3275086) and
[Dripping Thin Films for Real-time Digital Painting](https://doi.org/10.1111/cgf.70416).
Their reported results remain bounded to their published formulations and hardware;
they do not validate H, M, or this apparatus.

## Canonical interaction vocabulary

Future candidate adapters must accept the same planning-level physical traces:

- `SetGravityVector`
- `ApplyImpulse`
- `ApplyAngularImpulse`
- `SetVolumeNeutralGapDeformation`
- `ExchangeMaterial`
- `InjectPigment`
- `ShearRegion`

The mathematical specification must define units, spatial support, duration, sign,
reference scales, and conservation consequences for each trace. Adapters may translate
to candidate-native forcing but may not silently clamp, create volume, change the gap
history, invent a boundary flux, or alter the physical impulse.

Unconstrained `PullPlateRegion`, reservoir injection, material volume injection,
gas creation, and arbitrary global gap changes are deferred. These names are not code
APIs and do not prescribe an event or serialization design.

## Common simulation-to-optics semantics

Both candidates must provide a semantic export sufficient for the same diagnostic
renderer:

- Phase 0 and Phase 1 identities;
- `b`, `q_0`, and `q_1`, with units and conservation provenance;
- pigment amount/concentration and carrier identity;
- plate geometry and plate normals;
- represented in-plane liquid-liquid interface normal and curvature, with basis and
  validity/resolution status; and
- per-phase optical properties and provenance.

`q_i` supplies per-phase optical path thickness. Beer–Lambert-style absorption may use
these path amounts without claiming vertical layer order. There is no free liquid-air
surface normal. Meniscus-like dark/bright edge response is an explicitly artistic
real-time approximation derived from the represented liquid-liquid interface and
material contrast. Refraction, edge focusing, and caustic-like response are renderer
responsibilities and cannot repair missing phase or conservation evidence.

The export may use conceptual states such as present, not representable, not applicable,
or not resolved where a diagnostic genuinely lacks native support. Storage, Rust types,
precision, packing, and GPU layout remain undecided.

## Topology and resolved scale

The first bake-off evaluates only grid-resolved structures:

- no resolved-to-dispersed conversion;
- no particle population or statistical microdroplet field;
- no sub-grid breakup or coalescence model;
- no claim to resolve drainage films; and
- no scoring credit for unsupported sub-grid reference detail.

Resolved same-phase contact may use a predeclared immediate-coalescence policy. Every
event must be logged and the policy labeled as a research approximation, not a physical
prediction of film drainage or rupture. A later numerical specification must define the
minimum meaningful droplet/filament width relative to interface width and grid, plus
the evidence that distinguishes transport, immediate policy, and accidental numerical
merger.

## Mandatory numerical gates

All gates are evaluated before visual scoring. Failure is a gate failure, not missing
optical evidence, and cannot receive compensating morphology or presentation points.
Thresholds and norms belong to the later diagnostic specification; this brief freezes
the required categories:

| Gate | Minimum evidence |
|---|---|
| `q_0 + q_1 = b` closure | Cellwise and global residual, including every correction/source |
| Per-phase areal inventory drift | Time history of each integrated `q_i` under closed, exchange, and forced traces |
| Moving-gap continuity residual | Candidate-native local residual plus integrated no-through-flow compatibility |
| Phase-fraction bounds | Min/max and out-of-bounds amount before and after any correction |
| Pigment bounds and carrier consistency | Carrier amount, concentration bounds, leakage into absent/incompatible carrier, source ledger |
| Static-interface parasitic velocity | Candidate-native velocity or flux norm over grid/time/interface/tolerance sweeps |
| Rest-state stability | Phase, interface, pigment, and motion drift over a frozen interval |
| Time-step sensitivity | Independent refinement of physical observables and residuals |
| Grid-convergence evidence | At least a bounded refinement trend; nonconvergence is reported, not hidden |
| Minimum resolved-droplet behavior | Conservation, shape, interface width, contact/coalescence classification, and resolution limit |
| No NaN or nonfinite values | Immediate P0 failure with first location/time and prior residual history |

The discrete specification should additionally cover manufactured/reference solutions
where appropriate, pressure/flux or momentum residuals, wall equilibrium, material-
exchange closure, phase/pigment flux consistency, actuation work where defined, and
independent interface-width/mobility/tolerance sensitivity.

## Evidence protocol

### Before each run

Freeze and archive:

- apparatus version and Candidate H or M formulation identifier;
- domain, units/reference scales, initial `b`, `q_0`, `q_1`, and pigment amounts;
- material density, viscosity, pair tension, optical parameters, and wall assumptions;
- dimensionless-group definitions and target values;
- full volume-neutral gap and forcing histories;
- candidate-native discretization, grid, time step, interface controls, tolerances, and
  deterministic seed where applicable;
- gate definitions, observation windows, and expected unavailable diagnostics; and
- source revision and dirty state.

### During each run

Keep evolving fields GPU-resident once prototypes exist. Readbacks require an explicit
diagnostic/export rationale. Record native residuals, corrections, substeps/iterations,
gate time series, and nonfinite detection. Separate simulation state, linear optical
output, and display mapping.

### After each run

Archive raw diagnostics and semantic exports before presentation captures. Report
failed, not evaluated, not applicable, not representable, and not resolved distinctly.
Do not renormalize a score after missing evidence. Hardware/software measurements, if
later authorized, require named adapter, backend, driver, OS, toolchain, commit, and
measurement method; no forecast or extrapolation is part of this brief.

## Target cards

The five historical cards remain visual/perceptual targets, revised for the selected
apparatus. Still references are named only through the
[manifest](visual-reference-manifest.md); they do not supply motion evidence.

| Card | Saturated-cell interpretation | Required evidence before optics | Visual role |
|---|---|---|---|
| Cellular emulsion | Resolved Phase 0/Phase 1 domains only; no population statistics | Phase bounds/inventories, size-band resolution, classified same-phase contact, rest | Morphology after gates |
| Clear refractive orbs | Clear-liquid Phase 0 inclusions, never bubbles or empty regions | Inclusion amount, interface geometry, deformation/cessation/reversal | Optical/state target |
| Radial plate pressure | Volume-neutral local press paired with lift elsewhere | `b` compatibility, gap residual, phase redistribution, work/native response, settling | Strong dynamic discriminator |
| Stretched marbling | Resolved material ribbons/filaments | Flux consistency, width/interface convergence, cessation/reversal, conservation | Strong dynamic discriminator |
| Saturated subtractive projection | Pigments carried by either liquid through `q_i` path amounts | Pigment bounds/carrier consistency and linear absorption monotonicity | Optical control and perceptual target |

Card timing and desirable pacing remain product requirements until licensed temporal or
controlled performer evidence exists.

## Canonical scene suite

| Scene | Required trace | Primary evidence | Ranking role |
|---|---|---|---|
| Resolved multiscale droplets | Initialize fixed physical size bands and hold | Retention, inventory, minimum resolved scale | Conditional morphology |
| Resolved same-phase contact | Bring two same-phase domains into contact | Transport-to-contact, immediate-policy event, conservation, resolution sensitivity | Conditional topology |
| Immiscible contact | Bring Phase 0/Phase 1 domains into contact and shear/reverse | Leakage, interface stability, flux consistency | Numerical/dynamic |
| Clear-liquid displacement | Move/deform clear Phase 0 through Phase 1 | Displaced liquid amount, interface/path semantics | State/dynamic |
| Volume-neutral gap deformation | Press locally, lift elsewhere, hold, restore | Gap compatibility, continuity, redistribution, rest | Strong dynamic |
| Interface stretching | Apply shear/impulse, cease, and reverse | Interface growth, resolved widths, relaxation, conservation | Strong dynamic |
| Carrier-bound pigment | Add pigment to a named carrier and advect across an interface | Bounds, amount, carrier leakage, flux consistency | Numerical/optical |
| Subtractive overlap | Evaluate prescribed `q_i`/pigment paths under fixed illumination | Linear optical monotonicity | Non-ranking optical control |
| Clear refraction | Evaluate analytic geometry, then a deformed clear-liquid interface | Tagged geometry and evaluator calibration | Non-ranking optical control |
| Stable rest | Remove forcing and hold | Parasitic motion, drift, bounds, nonfinite state | Mandatory gate |

## Fairness and scoring

Fairness freezes common physical meaning, not identical numerical variables:

- H and M receive the same apparatus, materials, initial amounts, gap history, physical
  forcing, exchange/pigment histories, observation times, and optical semantics.
- Each candidate chooses and converges its native state, discretization, stable step,
  solvers, residuals, and interface controls within the later bounded specification.
- Eligibility derivation and numerical verification occur before any aesthetic tuning.
- A fixed calendar allowance is not assumed to normalize formulation maturity. Effort,
  reused infrastructure, incomplete evidence, and stopping cause are logged.
- The former aggregate 100-point score is retired. Passing candidates receive an
  unaggregated evidence vector for dynamics, resolved morphology, optical legibility,
  performer control, and measured tractability. Any later weights require predeclared
  anchors and a separately labeled sensitivity analysis.
- Static optics never compensate for a numerical failure, and no total automatically
  selects a production solver.

### Equal tuning allowance

The former five-engineer-day equal allowance is retired because equal calendar time does
not normalize formulation maturity, eligibility work, or nonlinear-solver effort.
Eligibility and verification are completed first. Any later bounded tuning period must
log reused infrastructure, actual effort, stopping cause, and incomplete evidence
without treating prototype maturity as solver quality.

## Handoff and implementation freeze

The next handoff is a mathematical specification of H and M, followed by a discrete
invariant and diagnostic specification. Both require external specialist criticism
before prototype implementation.

This brief does not authorize compute shaders, solver code, dependencies, asset schema
changes, texture/buffer selection, precision, grid resolution, performance targets, or
production architecture. The existing analytic preview remains a pipeline proof and
must not be described as a solver or benchmark.
