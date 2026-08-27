# Digital Liquid Light Lab — Pre-Planning and Research Dossier

**Status:** Design research only
**Date:** 2026-08-26
**Planning target:** One native Linux desktop application, one GPU, one display or projector

**Companion planning documents:**

- [Visual direction](docs/visual-direction.md) — morphology, visual grammar, P0 semantics, and optical ordering
- [Visual reference manifest](docs/research/visual-reference-manifest.md) — immutable still-image IDs, provenance, rights status, and observation boundaries
- [Solver bake-off brief](docs/research/solver-bakeoff-brief.md) — canonical candidates, target cards, traces, evidence protocol, and neutral rubric

## 1. Executive recommendation

Build the first product as a **Digital Thin-Layer Cell**: a purpose-built desktop instrument in which the performer manipulates a compressed multiphase emulsion inside a shallow, spatially variable gap and sees light transmitted through its material state. Its goal is not laboratory CFD accuracy or exact reproduction of a particular analog rig. Its goal is **perceptual physical fidelity**—coherent material identity, mass, interfaces, thickness, pressure response, and light behavior that make stylized or impossible materials feel materially believable.

Do not begin production solver work yet. First:

1. Review the proposed virtual apparatus, semantic optical state, and bake-off protocol with a thin-film/multiphase specialist.
2. Establish a short, licensed, timestamped temporal corpus; the current still-image set supplies morphology and provenance, not motion evidence.
3. Revise and freeze the apparatus, input traces, state semantics, measures, and thresholds from that review.
4. Run the disposable, low-resolution three-candidate bake-off under the common protocol.
5. Review the resulting evidence rather than assuming that the provisional front-runner wins.
6. Only then select a solver family, approve the production architecture, and resume implementation.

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
| World | One bounded 2.5D thin-layer cell | Unbounded scenes and full 3D volumes |
| Performance | Smooth interactive presentation; 60 Hz is a target to measure | Unverified resolution or latency promises |
| Accuracy | Perceptually convincing, stable, controllable behavior | Scientific prediction or Earth-exact material constants |

Portability remains a useful property of the chosen tools, but it is not an acceptance criterion for the first architecture.

## 3. Product thesis

> Perform a compressed multiphase emulsion by changing a shallow cell's gap, forces, materials, and explicit laws, then form the image from light transmitted through that state.

This implies four principles:

- The application is an **instrument**, not a menu of visual effects.
- Controls cause physical actions—tilt, impulse, pressure, injection, heat—not arbitrary shader changes.
- Materials have separate physical, transport, and optical properties.
- Multiphase identity and spatial plate gap are P0 product semantics, independent of the eventual solver storage.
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

- Bottom plate or substrate
- Top plate and spatially variable plate-gap field (**P0**)
- Boundary and obstacle mask
- Fill amount and optional void/air fraction
- Stable multiphase material identities and amounts (**P0**)
- Pigments or optical species carried by compatible materials
- Gravity/orientation vector
- Local pressure or plate-actuator field
- Material injection, removal, and disturbance tools
- Lamp, optical axis, lens/focus abstraction, and receiver plane

The **plate-gap field** is P0 even if the first prototype uses a constant value, and available gap must remain distinguishable from occupied material thickness and void. Analog liquid-light plate manipulation changes gap and pressure, not merely gravity. The robotic [GenerativeLiquidLight project](https://github.com/aiaaaa/GenerativeLiquidLight/blob/main/README.md) makes this especially clear: servos move the upper plate and create motion by changing pressure and spacing.

## 5. The semantic physics-to-optics contract

The renderer must not receive only a final RGB “dye texture.” It should receive a meaningful, GPU-resident representation of what light passes through.

```text
ThinLayerOpticalState
├── stable material identities
├── spatial cell gap and plate normals
├── total occupied thickness and void remainder
├── resolved per-material thicknesses or fractions
├── resolved material-pair interfaces and curvature
├── pigment/species concentrations by carrier
├── resolved dispersed inclusions or population statistics
├── effective surface or interface normals
├── per-material optical parameters
└── temperature, when optically relevant
```

This is the most important long-lived boundary in the system. Simulation backends may change, but material identities and optical meanings should remain stable. “Resolved” means represented explicitly at the chosen simulation/optical scale. Smaller dispersed inclusions may instead use volume-consistent population statistics. The storage representation, packing, precision, material count, and resolved/statistical threshold remain undecided; these are semantics, not an implemented Rust type.

The first optical model can be intentionally approximate:

1. Combine per-material absorption over optical path length using Beer–Lambert-style transmittance.
2. Derive surface/interface normals from thickness and phase gradients.
3. Apply a controlled refraction or image displacement model.
4. Add edge focusing or height-field caustics as a separate approximation.
5. Render in HDR, then tone-map and bloom for the chosen projector/display.

For grounding, see [PBRT’s treatment of transmittance](https://pbr-book.org/4ed/Volume_Scattering/Transmittance), [PBRT’s dielectric model](https://pbr-book.org/4ed/Reflection_Models/Dielectric_BSDF), and Yuksel and Keyser’s [height-field caustics method](https://www.cemyuksel.com/research/heightfield_caustics/fastcaustics.pdf). Mitsuba 3 can later provide offline RGB or spectral reference images through its [spectral representations](https://mitsuba.readthedocs.io/en/stable/src/generated/plugins_spectra.html).

## 6. Perceptual phenomena matrix

The evaluation should begin with what the audience and performer must perceive, not with a feature list of equations.

| Priority | Perceptual cue | Required behavior | What would look wrong |
|---|---|---|---|
| P0 | Coherent liquid mass | Material amount remains visually stable | Smoke-like fading or spontaneous creation |
| P0 | Weight and viscosity | Tilt causes delayed, material-dependent movement | Image simply rotates or slides uniformly |
| P0 | Multiphase identity | Distinct materials retain conserved identity and form stable domains | A single RGB dye field stands in for materials |
| P0 | Surface tension | Same-phase drops round, join, neck, and separate plausibly | Noisy or permanently jagged interfaces |
| P0 | Thickness | Pools, ridges, and squeezed regions change optical density | Flat colored overlays |
| P0 | Spatial plate gap | Local gap/pressure changes push occupied material elsewhere | “Squish” acts like a cosmetic warp |
| P0 | Carrier-aware pigment | Pigment travels with and diffuses within its host | Pigment crosses incompatible interfaces freely |
| P0 | Light through matter | Absorption and refraction depend on composition and depth | Additive neon color painted on top |
| P0 | Stable rest | A settled scene stays settled | Numerical boiling, shrinking, or drift |
| P1 | Wetting/contact | Materials meet walls with characteristic edge shapes | Every substance has the same boundary behavior |
| P1 | Voids and bubbles | Empty pockets displace liquids and affect optics | Transparent holes behave like black pigment |
| P1 | Caustic-like edges | Curvature focuses/defocuses projected light | Uniform bloom around all edges |
| P1 | Surface-tension gradients | Selected laws create spreading/fingering patterns | Random procedural branching |
| P1 | Reactions and memory | Interactions have conserved, legible causes | Arbitrary timed shader changes |
| P2 | Thermal convection | Heat alters flow through an explicit law | Decorative turbulence unrelated to temperature |
| P2 | Fluorescence/scattering | Wavelength-changing or hazy materials | Generic glow used for every material |
| P2 | True vertical ordering | Layer swaps and internal interfaces | One effective mixed column |
| P2 | Full 3D topology | Liquids leave the thin cell or form volumes | Forcing a height field beyond its valid regime |

The current [visual reference manifest](docs/research/visual-reference-manifest.md) tags fourteen still images for morphology, composition, and optical cues. Those stills do not establish pacing, motion, controls, or physical cause. A separate licensed or internally recorded temporal corpus remains required for those claims. MoMA’s [Joshua Light Show: *Liquid Loops*](https://www.moma.org/collection/works/200467) and the contemporary [Liquid Light Lab](https://liquidlightlab.com/home.html) remain starting points for source discovery and artist consultation, subject to explicit reuse permission.

## 7. Candidate 2.5D physical models

No single existing demo proves the right model for this instrument. The closest approaches optimize for different visual truths.

| Candidate | State and core idea | Best at | Main risk for this project |
|---|---|---|---|
| **A. Baseline viscous thin-film height solver** | Height/occupancy plus local flux, surface tension, gravity, and carrier pigment | Thickness, spreading, tilt, conservation baseline | Usually one free surface; P0 multiphase identity and variable-gap response may require substantial extension |
| **B. Variable-gap Hele–Shaw/Brinkman flow with conservative phases** | Depth-averaged confined flow, spatial gap, and conserved material phases | Direct gap/pressure semantics and immiscible confined domains | Low-inertia motion, phase leakage, or changing-gap stiffness may narrow the useful range |
| **C. 2D incompressible momentum with conservative phases and auxiliary height/gap** | Velocity/pressure carries conserved phases plus explicit compressed-depth state | Inertial/vortical vocabulary and familiar GPU passes | Height/gap coupling may become visually useful but materially inconsistent |

### Preliminary hypothesis—not a decision

Candidate B is the **provisional front-runner hypothesis** because it most directly represents a confined, variable-gap apparatus. Candidate C is the expressive challenger, and Candidate A is the thickness/conservation baseline. These labels organize the experiment; they are not a solver selection, literature result, or measured ranking.

SPH/PIC/FLIP, lattice Boltzmann, and full 3D are outside this first bake-off. Because the product values perceived behavior over doctrinal accuracy, selection should follow the common [solver bake-off brief](docs/research/solver-bakeoff-brief.md), not the provisional label or the sophistication of a paper.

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

The bake-off is a research activity, not production implementation. The canonical [solver bake-off brief](docs/research/solver-bakeoff-brief.md) defines the three candidates, common semantic state, deterministic traces, shared optical evaluator, equal tuning allowance, evidence protocol, five target cards, ten canonical scenes, and neutral 100-point rubric. This dossier intentionally does not duplicate those change-controlled details.

Selection requires comparative evidence across P0 morphology, gap response, conservation, optical legibility, rest stability, performer control, and measured tractability on named hardware/software. The selected model, if any, should be the simplest one that passes reviewed thresholds with a broad stable range and enough measured GPU budget for optics. No candidate currently has such evidence.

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

### 1. Thin-film / multiphase computational graphics or CFD specialist — first priority

Ask for a bounded review of the three solver candidates, specifically:

- Is a variable-gap thin-film/Hele–Shaw model compatible with the desired inertia and surface cues?
- Which phase representation best preserves multiple material volumes on a uniform GPU grid?
- How should surface tension be discretized without parasitic currents overwhelming a visual instrument?
- Can a separate optical-thickness field be coupled honestly enough for perceptual use?
- Which nondimensional parameter ranges provide stable artistic control rather than Earth-specific constants?

If only one outside specialist is consulted during pre-planning, choose this one.

### 2. Real-time GPU compute specialist

Consult after the candidate state fields are known. Review texture formats, compute pass graph, pressure/phase solver strategy, ping-pong residency, timestamp instrumentation, and plausible RTX 3090 budgets. The question is not “can a 3090 run fluids?” but “which architecture remains measurable and debuggable as simulation and optics share one GPU?”

### 3. Optical rendering and projector/color specialist

Review optical path representation, RGB versus a small spectral basis, absorption calibration, refractive approximations, caustics, HDR/tone mapping, and projector-specific black level/gamut. Ask for a small reference scene set that can be rendered offline and compared to the real-time model.

### 4. Practicing liquid-light artist

Record high-quality top-down and projected reference clips with known materials and actions. Rank which cues make a scene read as liquid light, which “incorrect” behaviors are aesthetically desirable, and how quickly controls must respond. This expert decides perceptual priorities; the numerical expert decides how safely to produce them.

## 12. Pre-planning work program

### Gate A — identity and apparatus

Approve:

- Product thesis
- Single desktop target
- Digital Thin-Layer Cell definition
- P0 multiphase identity and P0 spatial plate-gap semantics
- Core physical commands
- P0/P1/P2 phenomena matrix

### Gate B — evidence corpus

Retain and create separately:

- The current still-image manifest for morphology, composition, provenance, and unknowns
- 10–20 short, licensed or internally recorded analog temporal clips for motion and control evidence
- Timestamped annotations tied to phenomena in this dossier
- A small collection of offline synthetic reference scenes
- A claim ledger separating measured facts, literature results, and hypotheses

### Gate C — semantic architecture

Approve ADRs for:

1. Product envelope
2. Virtual apparatus and coordinate/units model
3. Material, pigment, and explicit-law schema
4. Physical command and recording/replay model
5. `ThinLayerOpticalState`
6. GPU ownership and per-frame command flow
7. Fixed simulation clocks, interpolation, and quality policy
8. Diagnostic and validation requirements

### Gate D — solver research

Have the existing [bake-off specification](docs/research/solver-bakeoff-brief.md) reviewed, revise and freeze its thresholds, then build only the minimum experiments necessary to compare the three candidates. Archive findings and discard prototype structure that does not match the approved production architecture.

### Gate E — architecture approval

Choose a solver family only when:

- Every P0 phenomenon has an explicit representation and test.
- Physics-to-optics semantics are stable.
- The material model does not depend on final RGB output.
- A specialist has reviewed the conservation/stability assumptions.
- GPU measurements exist for the research prototype.
- Known approximations are named and artistically intentional.

## 13. Decisions to make now and decisions to defer

### Make now

- One native Linux desktop instrument
- One GPU and one output surface
- Purpose-built Rust/`wgpu` application
- 2.5D Digital Thin-Layer Cell
- Separate simulation, materials, and optics
- P0 multiphase material identity
- P0 spatial plate gap, occupied thickness, and void semantics
- Perceptual validation and explicit approximation policy
- Solver bake-off before production solver selection

### Defer until evidence exists

- Exact solver and phase-field formulation
- Exact grid and output resolutions
- Half- versus full-precision field formats
- RGB versus multispectral optics
- Number of simultaneous immiscible materials
- Phone/browser portability
- Dual-GPU scheduling
- Full 3D FLIP/APIC backend
- Network control and distributed rendering

## 14. Immediate next step

Commission a bounded external review by a thin-film/multiphase computational graphics or CFD specialist. Give the reviewer the virtual-apparatus description in this dossier, the [visual direction](docs/visual-direction.md), the [manifest text and source links](docs/research/visual-reference-manifest.md), and the [solver bake-off brief](docs/research/solver-bakeoff-brief.md). Do not provide the copyrighted JPEG files without permission.

Ask the reviewer to examine the apparatus, resolved/dispersed state contract, phase/gap/void conservation requirements, three-candidate fairness, likely numerical failure modes, and metric thresholds. Retain the implementation freeze: no production compute shaders, solver selection, or solver ADR should be added until that review is incorporated and the temporal evidence plan is credible.

## 15. Additional references

- [A Survey on Physics-based Fluid Simulation](https://www.sciopen.com/article/10.1007/s41095-023-0368-y)
- [Disney Animation: The Affine Particle-In-Cell Method](https://disneyanimation.com/publications/the-affine-particle-in-cell-method/)
- [Fast Multiple-fluid Simulation Using Helmholtz Free Energy](https://gamma.cs.unc.edu/PBF_MultiFluids/SIGA2015.pdf)
- [Marangoni spreading on liquid substrates in new media art](https://pmc.ncbi.nlm.nih.gov/articles/PMC11079615/)
- [Mitsuba 3 renderer](https://www.mitsuba-renderer.org/)
- [SPlisHSPlasH gallery](https://splishsplash.physics-simulation.org/gallery/)
