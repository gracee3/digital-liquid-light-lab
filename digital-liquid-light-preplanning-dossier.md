# Digital Liquid Light Lab — Pre-Planning and Research Dossier

**Status:** Closed apparatus selected; solver research specified but implementation frozen
**Date:** 2026-08-27
**Planning target:** One native Linux desktop application, one GPU, one display or projector

**Companion planning documents:**

- [Visual direction](docs/visual-direction.md) — morphology, visual grammar, P0 semantics, and optical ordering
- [Visual reference manifest](docs/research/visual-reference-manifest.md) — immutable still-image IDs, provenance, rights status, and observation boundaries
- [Cross-review synthesis](docs/research/cross-review-synthesis.md) — independent-review findings, apparatus decision, blocker disposition, and remaining risks
- [ADR 0006](docs/adr/0006-closed-saturated-thin-gap-cell.md) — accepted Closed Saturated Thin-Gap Cell decision
- [Solver bake-off brief](docs/research/solver-bakeoff-brief.md) — Candidates H/M, target cards, traces, numerical gates, and evidence protocol
- Historical independent reviews: [Review A](docs/research/reviews/review-a-apparatus-physics.md) and [Review B](docs/research/reviews/review-b-numerical-interface.md)

## 1. Executive recommendation

Build the first simulation backend around one deliberately bounded apparatus: a
**Closed Saturated Thin-Gap Cell**. Exactly two immiscible physical liquids fill every
column of a shallow, spatially variable gap with a closed no-through-flow perimeter.
The performer may prescribe only volume-neutral gap deformation, exchange one liquid
for the other, apply bounded forcing, and add pigment to a named carrier. Its goal is
not laboratory CFD accuracy or exact reproduction of every analog rig. Its goal is
**perceptual physical fidelity**—coherent liquid identity, amount, interfaces,
variable-gap response, carrier pigment, and light behavior.

Independent [apparatus/physics](docs/research/reviews/review-a-apparatus-physics.md) and
[numerical-interface](docs/research/reviews/review-b-numerical-interface.md) reviews
found that the earlier three-candidate bake-off compared different physical worlds.
The [cross-review synthesis](docs/research/cross-review-synthesis.md) closes those
apparatus ambiguities and retires the free-surface candidate from the fair first
production-solver bake-off.

Do not begin production solver work yet. Follow this sequence:

1. Produce a bounded mathematical specification of Candidate H and Candidate M inside
   the selected apparatus.
2. Specify discrete invariants, diagnostics, gates, and acceptance logic without
   selecting storage or implementation.
3. Establish licensed temporal evidence; the still corpus supplies morphology and
   provenance, not dynamics.
4. Run only a disposable, low-resolution two-candidate bake-off after specialist
   criticism of the specifications.
5. Apply numerical gates before any visual or performer evaluation.
6. Record a solver-family ADR only after reviewed comparative evidence exists.
7. Resume production implementation only if that ADR explicitly authorizes it.

The existing Stage 0 Rust/`wgpu` application should remain frozen as a platform proof during this work.

## 2. Fixed product envelope

The narrowing decision is valuable. It removes portability concerns from the scientific and artistic decisions that matter first.

| Dimension | First supported target | Explicitly deferred |
|---|---|---|
| Product | One interactive liquid-light instrument | General-purpose effects engine |
| Application | One native executable with instrument, editor, and diagnostic views | Multiple companion applications |
| OS/API | Linux desktop using Vulkan through `wgpu` | Browser, Android, iOS, macOS, Windows |
| Hardware | One NVIDIA RTX 3090-class GPU | Dual GPU and distributed simulation |
| Output | One window, monitor, or projector surface | Multi-projector synchronization |
| World | One closed, saturated, two-liquid, depth-averaged thin-gap cell | Free surfaces, gas/cavitation, reservoirs, N-phase mixtures, vertical layers, unbounded scenes, and full 3D volumes |
| Performance | Smooth interactive presentation; 60 Hz is a target to measure | Unverified resolution or latency promises |
| Accuracy | Perceptually convincing, stable, controllable behavior | Scientific prediction or Earth-exact material constants |

Portability remains a useful property of the chosen tools, but it is not an acceptance criterion for the first architecture.

## 3. Product thesis

> Perform two immiscible liquids in a closed saturated shallow cell through volume-
> neutral gap deformation, forces, conservative phase exchange, carrier pigment, and
> explicit artistic laws, then form the image from light transmitted through that
> state.

This implies four principles:

- The application is an **instrument**, not a menu of visual effects.
- Controls cause bounded physical actions—gravity, impulse, shear, volume-neutral gap
  deformation, phase exchange, and pigment addition—not arbitrary shader changes.
- Materials have separate physical, transport, and optical properties.
- Two-liquid identity and spatial plate gap are P0 product semantics, independent of
  eventual solver storage; additional physical phases are deferred.
- Impossible behaviors are explicit laws layered onto a numerically valid base model.

A violet material should not need a mathematically dangerous negative density to rise. It can have a valid density plus an explicit `AntiGravityForce`, `ActiveMigration`, or `InterfaceAffinity` law. This preserves solver assumptions while keeping the artistic system open-ended.

## 4. Define the virtual apparatus before the equations

The first world should be a bounded planar cell with a configurable gap rather than an abstract fluid texture.

```mermaid
flowchart TB
    P["Performer controls"] --> C["Physical commands"]
    C --> W["Digital Thin-Layer Cell"]
    M["Material and pigment definitions"] --> W
    W --> S["2.5D simulation backend"]
    S --> R["Thin-layer optical state"]
    M --> O["Optical renderer"]
    R --> O
    L["Lamp and projector model"] --> O
    O --> D["HDR display or projection image"]
```

### Required apparatus concepts

- Fixed planar domain `Omega` with a closed, no-through-flow perimeter
- Bottom plate and prescribed positive spatial gap `b(x,y,t)` (**P0**)
- Exactly two immiscible physical liquids that fill the gap everywhere (**P0**)
- Phase fractions `alpha_0 + alpha_1 = 1`
- Conservative areal phase amounts `q_i = b alpha_i` and `q_0 + q_1 = b`
- Phase 0 as a possible clear carrier/background liquid, never canonical void
- Phase 1 as a possible contrasting/dispersed liquid
- Pigments or optical species carried by a named phase
- Gravity/orientation, impulse, angular impulse, and shear traces
- Prescribed volume-neutral gap deformation with `integral_Omega b dA` constant
- Conservative local phase exchange and volume-neutral pigment addition
- Lamp, optical axis, refraction/focus abstractions, and receiver plane

The first apparatus has no free liquid-air surface, gas, vacuum, cavitation,
nonmaterial remainder, reservoir, global plate separation, structural compliance, or
vertical layer order. A local press must be paired with lift elsewhere. The robotic
[GenerativeLiquidLight project](https://github.com/aiaaaa/GenerativeLiquidLight/blob/main/README.md)
remains apparatus research evidence, but its open/closed topology and actuator behavior
are not silently transferred to this virtual cell.

## 5. The semantic physics-to-optics contract

The renderer must not receive only a final RGB “dye texture.” It should receive a meaningful, GPU-resident representation of what light passes through.

```text
ThinLayerOpticalState
├── Phase 0 and Phase 1 liquid identities
├── prescribed gap b and plate geometry/normals
├── conservative optical paths q_0 and q_1
├── resolved liquid-liquid interface normal/curvature
├── pigment/species amount and concentration by carrier
├── per-phase optical parameters and provenance
├── validity/resolution status for optional diagnostics
└── explicit absence of free-surface, gas, vertical-order, and population state
```

This is the most important long-lived boundary in the system. Simulation backends may
change, but the two phase identities and optical meanings should remain stable. For the
first backend, `q_i` is the per-phase optical path thickness and only grid-resolved
liquid structures are represented. There is no resolved/dispersed conversion or
statistical microdroplet field. The storage representation, packing, precision,
interface encoding, and grid remain undecided; these are semantics, not an implemented
Rust type or GPU layout.

The first optical model can be intentionally approximate:

1. Combine per-phase and carrier-pigment absorption over `q_i` using Beer–Lambert-style transmittance without claiming vertical order.
2. Derive plate normals from prescribed geometry and in-plane liquid-liquid interface normals from the phase representation.
3. Apply an explicitly artistic meniscus-like edge closure from interface geometry and material contrast.
4. Apply a controlled refraction or image displacement model.
5. Add edge focusing or caustic-like response as a separate renderer approximation.
6. Render in HDR, then tone-map and bloom for the chosen projector/display.

For grounding, see [PBRT’s treatment of transmittance](https://pbr-book.org/4ed/Volume_Scattering/Transmittance), [PBRT’s dielectric model](https://pbr-book.org/4ed/Reflection_Models/Dielectric_BSDF), and Yuksel and Keyser’s [height-field caustics method](https://www.cemyuksel.com/research/heightfield_caustics/fastcaustics.pdf). Mitsuba 3 can later provide offline RGB or spectral reference images through its [spectral representations](https://mitsuba.readthedocs.io/en/stable/src/generated/plugins_spectra.html).

## 6. Perceptual phenomena matrix

The evaluation should begin with what the audience and performer must perceive, not with a feature list of equations.

| Priority | Perceptual cue | Required behavior | What would look wrong |
|---|---|---|---|
| P0 | Coherent liquid mass | Material amount remains visually stable | Smoke-like fading or spontaneous creation |
| P0 | Weight and viscosity | Tilt causes delayed, material-dependent movement | Image simply rotates or slides uniformly |
| P0 | Multiphase identity | Distinct materials retain conserved identity and form stable domains | A single RGB dye field stands in for materials |
| P0 | Surface tension | Same-phase drops round, join, neck, and separate plausibly | Noisy or permanently jagged interfaces |
| P0 | Per-phase path amount | Clear and pigmented liquid paths change optical density while summing to the gap | Flat colored overlays or unexplained empty thickness |
| P0 | Spatial plate gap | Volume-neutral local press/lift redistributes both liquids coherently | “Squish” acts like a cosmetic warp or changes total cell volume |
| P0 | Carrier-aware pigment | Pigment travels with and diffuses within its host | Pigment crosses incompatible interfaces freely |
| P0 | Light through matter | Absorption and refraction depend on composition and depth | Additive neon color painted on top |
| P0 | Stable rest | A settled scene stays settled | Numerical boiling, shrinking, or drift |
| P1 | Wetting/contact | Materials meet walls with characteristic edge shapes | Every substance has the same boundary behavior |
| Future | Gas, voids, and bubbles | Separate future apparatus mode with its own conservation and optical laws | Empty regions smuggled into the saturated backend |
| P1 | Caustic-like edges | Curvature focuses/defocuses projected light | Uniform bloom around all edges |
| P1 | Surface-tension gradients | Selected laws create spreading/fingering patterns | Random procedural branching |
| P1 | Reactions and memory | Interactions have conserved, legible causes | Arbitrary timed shader changes |
| P2 | Thermal convection | Heat alters flow through an explicit law | Decorative turbulence unrelated to temperature |
| P2 | Fluorescence/scattering | Wavelength-changing or hazy materials | Generic glow used for every material |
| Future | True vertical ordering | Separate representation for layer swaps and internal vertical interfaces | Claiming order from depth-averaged phase amounts |
| P2 | Full 3D topology | Liquids leave the thin cell or form volumes | Forcing a height field beyond its valid regime |

The current [visual reference manifest](docs/research/visual-reference-manifest.md) tags fourteen still images for morphology, composition, and optical cues. Those stills do not establish pacing, motion, controls, or physical cause. A separate licensed or internally recorded temporal corpus remains required for those claims. MoMA’s [Joshua Light Show: *Liquid Loops*](https://www.moma.org/collection/works/200467) and the contemporary [Liquid Light Lab](https://liquidlightlab.com/home.html) remain starting points for source discovery and artist consultation, subject to explicit reuse permission.

## 7. Candidate physical closure families

The apparatus is selected; the solver family is not. The revised bake-off compares two
families against the same closed, saturated, two-liquid, variable-gap problem.

| Candidate | State and core idea | Intended evidence | Main unresolved risk |
|---|---|---|---|
| **H. Viscous-dominated Darcy/Hele–Shaw-style phase flow** | Candidate-native pressure/potential and depth flux with prescribed `b`, conservative `q_i`, and a compatible two-liquid interface | Confined pressure-driven redistribution, variable-gap closure, viscous response | Regime may be too restrictive; exact Darcy/Brinkman/stress, wall, and interface closures remain unspecified |
| **M. Conservative variable-gap depth-averaged momentum flow** | Candidate-native areal momentum/flux and generalized pressure constraint with conservative `q_i` and compatible interface transport | Additional inertial freedom, cessation/reversal, and expressive lateral motion without losing moving-gap conservation | Correct areal momentum, work, pressure, and phase-flux coupling remain to be derived |

Candidate M is not yet classified as Brinkman, unsteady Brinkman, depth-averaged
Navier–Stokes, or another named model. That decision belongs to the next bounded
mathematical specification. Both candidates retain native internal state and solvers but
must expose identical physical traces and mandatory gates.

The former free-surface Candidate A is retired from this fair production-solver bake-
off. Vantzos/Herson work remains a morphology, mass-conservation, pigment-transport,
future free-surface-backend, and optical-height reference.

SPH/PIC/FLIP, lattice Boltzmann, N-phase physical mixtures, and full 3D are outside the
first bake-off. Selection follows the revised
[solver bake-off brief](docs/research/solver-bakeoff-brief.md), not a provisional label,
paper sophistication, or visual polish.

## 8. The closest existing work and what to borrow

### Tier 1 — directly shapes the first architecture

#### Dripping Thin Films for Real-time Digital Painting — Herson, Paris, Michel (2026)

[Project, paper, and interactive demo](https://eliemichel.github.io/dripping-thin-films/)

This is the closest published reference found. It models a viscous thin film as a height field, supports tilt/gravity, surface tension, fluid boundaries, pigment transport, and interactive artistic controls. Its local GPU scheme is designed to preserve mass and runs at interactive rates over very large grids on its reported hardware.

**Borrow:** height/thickness semantics, local GPU fluxes, conservation strategy, validation scenes, and artist-facing parameters.
**Do not assume:** that RGB pigment in one film solves immiscible oil/water phases, confined squeeze flow, or projection optics.

#### Real-time Viscous Thin Films — Vantzos et al. (2018)

[Project page](https://thin-films-gpu.gitlab.io/thin-films-app/)

The numerical foundation behind the newer work: a GPU-friendly, mass-preserving thin-film scheme based on local stencils.

**Borrow:** mathematical baseline and compute layout.
**Research question:** how far can it be extended before multiphase coupling becomes a new solver rather than an added feature?

#### GenerativeLiquidLight

[Repository and apparatus description](https://github.com/aiaaaa/GenerativeLiquidLight/blob/main/README.md)

A robotic analog apparatus using two concave plates, immiscible aqueous/oil liquids, and servo-controlled plate separation.

**Borrow:** the physical control vocabulary and recordings of gap/pressure-driven motion.
**Do not borrow blindly:** its computer-vision/control implementation; its value here is apparatus evidence.

### Tier 2 — individual engine subsystems

#### `jeantimex/fluid`

[WebGPU fluid repository](https://github.com/jeantimex/fluid)

Includes 2D and 3D SPH/PIC/FLIP experiments, tilt-driven gravity, pressure projection, GPU particle workflows, and screen-space surface rendering.

**Borrow:** input-to-gravity mapping, GPU pass organization, diagnostic render modes, and screen-space thickness/normal ideas.
**Do not infer:** that its particle solver is the right first model for the product.

#### `Wumpf/blub`

[Rust/`wgpu` APIC/PIC/FLIP repository](https://github.com/Wumpf/blub)

Useful evidence that a Rust/`wgpu` GPU fluid architecture is practical and a source of resource-management and profiling lessons.

**Borrow:** architecture and GPU-workflow lessons.
**Do not adopt:** as the production base; it is an older experimental 3D solver with different goals.

#### WebGPU Water

[Modern WebGPU implementation](https://github.com/jeantimex/webgpu-water) and [Evan Wallace’s original](https://madebyevan.com/webgl-water/)

A height-field water surface with refraction, Fresnel response, and dynamic caustics.

**Borrow:** separable optical passes and a cheap caustic approximation.
**Do not borrow:** its wave equation as a model of viscous, immiscible material in a plate.

### Tier 3 — research and offline truth sources

#### Hele–Shaw and phase-field models

- [Darcy–Cahn–Hilliard analysis](https://epubs.siam.org/doi/10.1137/110827119)
- [Hele–Shaw–Cahn–Hilliard flow with different densities](https://arxiv.org/abs/1701.05070)
- [Two-phase squeeze-film example](https://www.comsol.com/model/squeeze-film-flow-with-free-boundary-139071)

These establish that confined thin-gap flow, diffuse immiscible interfaces, and changing plate separation are a coherent research direction.

**Use for:** expert consultation, conserved quantities, variable-gap terms, and validation cases.
**Do not use as:** an expectation that a scientific formulation will transfer directly to a stable real-time GPU instrument.

#### Conservative N-phase fields

Mirjalili and Mani’s [conservative second-order N-phase-field model](https://dl.acm.org/doi/10.1016/j.jcp.2023.112657) is relevant because it targets boundedness, conservation, reduction consistency, and localized surface tension across multiple fluids.

**Use for:** evaluating whether one material representation can support several immiscible phases.
**Expert question:** which guarantees survive the discrete GPU scheme and the coupling to an artistic velocity solver?

#### Offline multiphase references

- [SPlisHSPlasH](https://github.com/InteractiveComputerGraphics/SPlisHSPlasH) — mature SPH solvers, multiphase methods, viscosity, and surface-tension examples.
- [Basilisk](https://basilisk.fr/) and its [two-phase module](https://basilisk.fr/src/two-phase.h) — adaptive VOF-based scientific reference simulations.
- [Mantaflow](https://github.com/thunil/mantaflow) — offline fluid research framework and future 3D reference.

Use these to generate qualitative or numerical ground truth for small canonical scenes, not as runtime dependencies.

#### Deliberately nonphysical material behavior

The graphics paper [*Fast Multiple-fluid Simulation Using Helmholtz Free Energy*](https://gamma.cs.unc.edu/PBF_MultiFluids/SIGA2015.pdf) is useful for thinking about controllable phase behavior and material interaction. The study [*Marangoni spreading on liquid substrates in new media art*](https://pmc.ncbi.nlm.nih.gov/articles/PMC11079615/) connects surface-tension-gradient phenomena to artistic liquid patterning.

These belong after the base instrument is stable. They support explicit material laws, not a reason to complicate the first solver.

## 9. Proposed solver bake-off

The bake-off is a research activity, not production implementation. The canonical
[solver bake-off brief](docs/research/solver-bakeoff-brief.md) defines Candidates H and
M inside the same Closed Saturated Thin-Gap Cell, common physical traces, planning-level
optical semantics, mandatory numerical gates, five revised target cards, ten canonical
scenes, and evidence protocol. This dossier intentionally does not duplicate those
change-controlled details.

The former aggregate 100-point score and fixed five-day allowance are retired. A
candidate must first pass phase/gap closure, inventory, moving-gap, bounds, pigment,
parasitic-motion, rest, time-step, grid, minimum-resolved-structure, and nonfinite-state
gates. Only passing candidates proceed to visual and performer evaluation. Selection
requires reviewed comparative evidence and a later solver-family ADR. No candidate
currently has such evidence.

## 10. Purpose-built application stack

For this fixed target, use a small custom engine rather than a game engine:

| Layer | Recommended choice | Reason |
|---|---|---|
| Language/domain model | Rust | Strong types for world/material semantics and explicit resource ownership |
| Window and event loop | `winit` | Minimal native shell without a scene-engine worldview |
| GPU compute/render | `wgpu` + WGSL | One API for Vulkan compute, rendering, resource barriers, and future portability |
| Editor/diagnostics | `egui` through `egui-winit`/`egui-wgpu` | Hideable immediate-mode controls and diagnostic panels |
| Data | `serde`-based versioned patches/scenes | Human-readable, replayable instrument definitions |
| Profiling | GPU timestamps plus `wgpu-profiler`-style scopes | Per-pass evidence rather than aggregate frame guesses |
| Offline reference | Mitsuba, Basilisk, or SPlisHSPlasH as appropriate | Ground truth without forcing their architecture into the product |

The [official `wgpu` project](https://wgpu.rs/) provides the necessary compute and render abstraction, and a [`CommandEncoder`](https://docs.rs/wgpu/latest/wgpu/struct.CommandEncoder.html) can record compute, transfer, and rendering work for coordinated submission.

### Why not Bevy, Unity, or Unreal for the first target?

The core product is a fixed GPU simulation/optics graph, not a hierarchy of game entities. Raw `wgpu` keeps ownership of solver fields, optical representations, and timing explicit. This is a project-specific architectural judgment, not a claim that those engines are incapable of compute fluids.

The one executable can still have three modes:

- **Instrument:** clean fullscreen/projector output and performance controls
- **Editor:** materials, laws, lights, mappings, and scene composition
- **Diagnostics:** field inspection, conservation plots, GPU timings, and deterministic replay

These are views of one runtime, not separate applications.

## 11. Expert research to commission

### 1. Thin-gap multiphase numerical specialist — first priority

Ask for a bounded review of the H/M mathematical and discrete specifications:

- Which viscous-dominated depth-averaged closure is a defensible Candidate H for the
  prescribed closed, volume-neutral variable gap?
- Which conservative areal momentum and generalized pressure relation gives Candidate M
  additional inertial freedom without violating moving-gap continuity?
- Which two-phase interface, wall/contact, and surface-force formulations are compatible
  with each native closure?
- Which flux identities are necessary for phase, density/momentum or flux, and carrier
  pigment consistency?
- Which nondimensional definitions and test ranges bound the two candidates without
  asserting universal validity thresholds?
- Which numerical gates and minimum-resolved-structure criteria must precede visual
  scoring?

If only one outside specialist is consulted during pre-planning, choose this one.

### 2. Real-time GPU compute specialist

Consult only after the candidate equations, diagnostics, and prototype authorization are
known. Review GPU residency, pass observability, timestamp instrumentation, and measured
resource behavior without selecting formats or forecasting performance during the
mathematical-specification stage.

### 3. Optical rendering and projector/color specialist

Review optical path representation, RGB versus a small spectral basis, absorption calibration, refractive approximations, caustics, HDR/tone mapping, and projector-specific black level/gamut. Ask for a small reference scene set that can be rendered offline and compared to the real-time model.

### 4. Practicing liquid-light artist

Record high-quality top-down and projected reference clips with known materials and actions. Rank which cues make a scene read as liquid light, which “incorrect” behaviors are aesthetically desirable, and how quickly controls must respond. This expert decides perceptual priorities; the numerical expert decides how safely to produce them.

## 12. Pre-planning work program

### Gate A — identity and apparatus

Accepted in [ADR 0006](docs/adr/0006-closed-saturated-thin-gap-cell.md):

- Product thesis
- Single desktop target
- Closed Saturated Thin-Gap Cell definition
- Exactly two physical liquid phases with Phase 0 as clear liquid, not empty space
- Closed perimeter and prescribed volume-neutral spatial gap
- Conservative phase exchange and carrier pigment semantics
- Planning-level interaction vocabulary and optical-state boundary

### Gate B — evidence corpus

Retain and create separately:

- The current still-image manifest for morphology, composition, provenance, and unknowns
- 10–20 short, licensed or internally recorded analog temporal clips for motion and control evidence
- Timestamped annotations tied to phenomena in this dossier
- A small collection of offline synthetic reference scenes
- A claim ledger separating measured facts, literature results, and hypotheses

### Gate C — mathematical and diagnostic specification

Before prototype code, produce and obtain specialist criticism of:

1. Candidate H continuum equations and validity assumptions
2. Candidate M continuum equations and validity assumptions
3. Common domain, units, material table, positive volume-neutral gap histories, wall
   assumptions, forcing, and initial data
4. Candidate-native state and physical-trace translation
5. Discrete phase/gap/pigment invariants and correction ledgers
6. Mandatory gate norms, acceptance logic, and convergence plan
7. Minimum meaningful resolved structure and immediate-coalescence semantics
8. Planning-level `ThinLayerOpticalState` diagnostic requirements

### Gate D — solver research

After Gate C, build only disposable low-resolution H/M prototypes behind
`SimulationBackend`. Apply mandatory numerical gates before visual scoring. Archive raw
evidence and discard prototype structure that does not match a later approved production
architecture.

### Gate E — architecture approval

Create a solver-family ADR only when:

- Every P0 phenomenon has an explicit representation and test.
- Physics-to-optics semantics are stable.
- The material model does not depend on final RGB output.
- A specialist has reviewed the conservation/stability assumptions.
- GPU measurements exist for the research prototype.
- Known approximations are named and artistically intentional.

Production backend implementation begins only if that later ADR explicitly authorizes
it. Reaching Gate E does not imply that either candidate wins.

## 13. Decisions to make now and decisions to defer

### Make now

- One native Linux desktop instrument
- One GPU and one output surface
- Purpose-built Rust/`wgpu` application
- Closed Saturated Thin-Gap Cell
- Separate simulation, materials, and optics
- Exactly two immiscible physical liquids; Phase 0 may be clear and is not empty space
- Closed no-through-flow perimeter
- Positive, prescribed, integral-volume-neutral spatial plate gap
- Conservative areal phase amounts and phase-exchange semantics
- Grid-resolved structures only for the first bake-off
- Candidates H and M within one apparatus
- Perceptual validation and explicit approximation policy
- Solver bake-off before production solver selection

### Defer until evidence exists

- Exact solver and phase-field formulation
- Whether Candidate M is Brinkman, unsteady Brinkman, depth-averaged Navier–Stokes, or another formulation
- Exact grid and output resolutions
- Half- versus full-precision field formats
- RGB versus multispectral optics
- Free-surface films
- Gas, vacuum, cavitation, open boundaries, and reservoirs
- Global plate separation and structural compliance
- N-phase physical mixtures beyond two liquids
- Vertical layering
- Resolved/dispersed conversion and particle populations
- Phone/browser portability
- Dual-GPU scheduling
- Full 3D FLIP/APIC backend
- Network control and distributed rendering

## 14. Immediate next step

Commission a bounded mathematical specification of Candidates H and M inside the
selected apparatus, followed by a discrete invariant and diagnostic specification.
Give the specialist this dossier, the [cross-review synthesis](docs/research/cross-review-synthesis.md),
[ADR 0006](docs/adr/0006-closed-saturated-thin-gap-cell.md), the
[visual direction](docs/visual-direction.md), manifest text/source links, and the revised
[solver bake-off brief](docs/research/solver-bakeoff-brief.md). Do not provide the local
JPEG files without permission.

Ask the specialist to bound the two continuum families, moving-gap and phase-flux
identities, wall/interface assumptions, nondimensional regimes, discrete gates,
minimum resolved structure, and immediate-coalescence classification. Retain the
implementation freeze: do not add production compute shaders, solver code, a solver-
family ADR, or performance claims during that task.

## 15. Additional references

- [A Survey on Physics-based Fluid Simulation](https://www.sciopen.com/article/10.1007/s41095-023-0368-y)
- [Disney Animation: The Affine Particle-In-Cell Method](https://disneyanimation.com/publications/the-affine-particle-in-cell-method/)
- [Fast Multiple-fluid Simulation Using Helmholtz Free Energy](https://gamma.cs.unc.edu/PBF_MultiFluids/SIGA2015.pdf)
- [Marangoni spreading on liquid substrates in new media art](https://pmc.ncbi.nlm.nih.gov/articles/PMC11079615/)
- [Mitsuba 3 renderer](https://www.mitsuba-renderer.org/)
- [SPlisHSPlasH gallery](https://splishsplash.physics-simulation.org/gallery/)
