# Solver Bake-Off Brief

**Status:** Research protocol; implementation remains frozen
**Decision:** No solver family selected
**Visual contract:** [Compressed multiphase visual direction](../visual-direction.md)
**Reference provenance:** [Visual reference manifest](visual-reference-manifest.md)

## Purpose and decision boundary

This bake-off compares three disposable, low-resolution 2.5D prototypes under one apparatus, one semantic physics-to-optics contract, one set of deterministic input traces, and one scoring protocol. It is designed to discover failure modes and stable artistic ranges before a production architecture is approved.

The variable-gap Hele–Shaw/Brinkman candidate is the **provisional front-runner hypothesis** because it directly represents confined gap/pressure response. “Front-runner” is not a selection, implementation commitment, measured result, or prediction that it will win. The baseline and expressive challenger have equal standing in the evaluation.

SPH, PIC, FLIP, APIC, other particle-grid families, and full 3D solvers are explicitly excluded from this bake-off. Their exclusion is a scope decision, not a finding that they are unsuitable in general. Multiphase lattice Boltzmann is also outside this three-candidate round. No production solver work starts from this brief.

## Common apparatus

Every candidate receives the same bounded planar cell and scenario assets:

- one bottom plate and one controllable top plate;
- spatial gap, occupied thickness, and void/air semantics;
- boundary and obstacle masks;
- stable material identities and material amount;
- pigments/species bound to compatible carrier materials;
- gravity/orientation, local plate actuation, injection/removal, probe drag, and impulse inputs;
- one lamp/background/receiver setup and the same optical diagnostic patterns;
- fixed-step replay with candidate-specific stable step sizes disclosed as evidence.

The common apparatus defines meaning, not storage. A candidate may use the internal fields its formulation requires, but it must initialize, actuate, observe, and export comparable semantic quantities.

## Common simulation-to-optics semantics

Each prototype must produce a planning-level `ThinLayerOpticalState` with:

- stable material identities;
- resolved per-material thicknesses or fractions;
- resolved material-pair interfaces and curvature or an explicitly named equivalent;
- carrier-bound pigment/species concentrations;
- spatial plate gap, total occupied thickness, and void remainder;
- effective plate, surface, or interface normals with identified meaning;
- resolved dispersed inclusions or volume-consistent population statistics for sub-grid inclusions;
- per-material optical parameters for absorption/transmission and refractive response.

The storage format, packing, precision, number of phases, and resolved-versus-statistical threshold remain undecided. The emitted representation is owned by `SimulationBackend`; rendering consumes it without receiving input events or mutating simulation. Evolving fields stay GPU-resident. Any readback must be listed in the run record with a diagnostic or export rationale.

## Common input traces

Commands are conceptual trace labels, not Rust APIs:

- `SetGravityVector(vector, ramp)`
- `PressPlateRegion(center, radius, gap_delta, ramp, hold)`
- `ReleasePlateRegion(center, radius, ramp)`
- `InjectMaterial(material, region, amount, profile)`
- `InjectPigmentIntoCarrier(pigment, carrier, region, amount)`
- `RemoveMaterial(material, region, amount)`
- `DragProbe(path, radius, speed)`
- `ApplyImpulse(region, vector, duration)`
- `SetOpticalLaw(law, parameters)`

Every trace fixes initial state, seed, command values, command timestamps in simulation time, observation windows, and rest periods. World-space commands are recorded once and replayed unchanged. Candidate adapters may translate a command into native forcing, but the translation and any clamping must be logged. A candidate may choose its stable substep; it may not change the command history or scene composition.

## Common optical evaluator

All candidates render through one evaluator in this order:

1. absorption/transmission from per-material path length and carrier-bound pigment;
2. meniscus response from identified interface/thickness state;
3. refraction/background displacement;
4. bounded curvature focusing;
5. clear-liquid diagnostic views;
6. HDR, tone mapping, and bloom.

The evaluator provides raw field views, pre-display linear output, and final presentation output. Its material parameters and display mapping are frozen before candidate scoring. Candidate-specific color grading, bloom, masks, warps, or hidden state are prohibited. A candidate can report that it cannot provide a semantic field; the evaluator must not synthesize that missing behavior cosmetically.

Optical Fantasy effects are disabled during base scoring. An optional, separately reported `SetOpticalLaw` trace may be run after scoring to test an instrument layer; it cannot add points or repair a base-solver failure.

## Equal tuning allowance

After the common harness and optical evaluator are frozen, each candidate receives at most **five focused engineer-days** of implementation and tuning by the same-sized team:

- one day for formulation-specific integration and basic stability;
- one half-day for each of the five target cards;
- one and one half days for diagnostics, regression fixes, and a final declared parameter set.

The allowance is a planning constraint, not a productivity claim. Actual hours, people, interventions, failed runs, and parameter changes must be logged. Unused time is not transferable. Work after the allowance may diagnose a result but cannot change the scored run. If a candidate cannot complete the protocol, its missing evidence remains missing rather than being imputed as a zero-quality visual result; the review records incompleteness and decides whether a second research round is justified.

Each candidate may declare one global parameter set and at most one named preset per target card. Per-frame, per-shot, or unseen-region tuning is prohibited. Initial conditions and trace amplitudes remain common. Parameter count and sensitivity are reported because a narrow hand-tuned success is weaker evidence than a broad stable range.

## Evidence protocol

### Before each scored run

Record:

- candidate and formulation revision;
- repository commit and whether the worktree is dirty;
- OS, kernel, Rust toolchain, `wgpu`, shader compiler path, GPU adapter, backend, driver, and display mode;
- grid and output resolution, field formats/precision, fixed step, substeps, iteration counts, boundary conditions, and deterministic seed;
- material and optical parameter files plus all card-specific overrides;
- expected diagnostic readbacks and their rationale.

The first bake-off targets one named GPU. Multi-GPU execution and comparisons are out of scope.

### During each run

Capture:

- replay trace and simulation timestamps;
- raw material, pigment, gap, occupancy, interface, curvature, velocity/flux, pressure-equivalent, and optical diagnostic views where available;
- material-volume, phase-bound, pigment-carrier, gap-volume, rest-energy, and solver residual time series appropriate to the formulation;
- GPU timestamps per pass/step and peak resident field allocation where supported;
- warnings, clamps, NaNs/infinities, restarts, dropped frames, and manual intervention;
- lossless or high-quality video of raw diagnostic and presentation outputs from the same run.

Performance results are measurements only when accompanied by that provenance. A successful trace is not a production benchmark, and the existing analytic preview is neither a candidate nor a solver.

### After each run

- Compute objective measures from frozen windows and archive scripts/configuration with the evidence.
- Run the performer prompts without exposing the candidate label where practical; retain participant count and protocol.
- Score from the objective evidence and prompt responses, then attach reviewer notes to the score rather than altering the evidence.
- Label every statement as a target, hypothesis, literature result, or measured result.
- Preserve failures and rejected parameter sets; do not present only the best-looking frame.

Thresholds for pass/fail, acceptable drift, and perceptual equivalence must be reviewed before scored implementation. Until then, measures are comparative diagnostics, not certification criteria.

## Candidate protocols

### Candidate A — baseline viscous thin-film height solver

**Role:** Baseline.

**Core hypothesis:** A conservative viscous thin-film height formulation can provide the clearest thickness, spreading, and relaxation baseline with a relatively small GPU state. Multiphase identity and confined variable-gap response may require extensions that expose its limits.

**Expected native state:** one or more film-height/material occupancy fields, local flux, gravity and capillary terms, carrier pigment, plus the least invasive conservative multiphase extension that can attempt the shared scenes.

**Required tests:** all common traces and cards, including true material identity, a spatial gap input, void displacement, and optical export. A constant-gap-only or single-RGB-film result may be retained as diagnostic evidence but cannot satisfy the P0 contract.

**Key risks to expose:** treating multiple materials as color only; inability to conserve several immiscible amounts; one-free-surface assumptions; gap actuation that changes shading without coherent displacement; overdamped motion; unstable or artificial interfaces introduced by the extension.

**Candidate-specific diagnostics:** total and per-material height, local flux, capillary contribution, positivity/clamping events, height/gap violation, and mass correction.

### Candidate B — provisional front-runner variable-gap Hele–Shaw/Brinkman flow with conservative phases

**Role:** Provisional front-runner hypothesis; not selected.

**Core hypothesis:** A depth-averaged confined-flow model with spatial gap and conservative material phases most directly represents plate-driven displacement, annular accumulation, and immiscible domains in a thin cell.

**Expected native state:** gap, depth-averaged flux or velocity, pressure or pressure-like potential, conservative material phase amounts/fractions, interface terms, void/occupancy, and carrier pigment. A Brinkman-like term may be tested if needed to broaden the controllable motion range; its use and coefficient must be declared.

**Required tests:** all common traces and cards with particular attention to gap-volume consistency, press/release response, interface conservation, and whether the stable control range remains expressive.

**Key risks to expose:** overly restrained Darcy-like motion; parasitic interface currents; phase-field leakage or excessive diffuse width; stiffness from changing gap; unclear void treatment; pressure/gap terms that are mathematically plausible but performer-unresponsive.

**Candidate-specific diagnostics:** pressure/flux residual, discrete phase bounds, interface chemical-potential or equivalent residual, gap-rate contribution, phase-volume correction, and parasitic velocity at rest.

### Candidate C — expressive challenger 2D incompressible momentum with conservative phases and auxiliary height/gap

**Role:** Expressive challenger.

**Core hypothesis:** A 2D momentum/pressure solver can provide the widest inertial and vortical performance vocabulary while conservative phases preserve material identity; auxiliary height/gap state may supply the compressed-depth and optical contract.

**Expected native state:** planar velocity, pressure, conservative phase amounts/fractions, carrier pigment, auxiliary occupied height/gap coupling, interface forces, void treatment, and the fields required for optical export.

**Required tests:** all common traces and cards, with no credit for expressive advection if auxiliary height/gap fails volume consistency or if plate press is implemented as a cosmetic warp.

**Key risks to expose:** visually exciting but physically inconsistent coupling; divergence or phase drift; artificial energy under surface tension; gap/height acting as a detached optical layer; excessive pass count; parameter sensitivity and unstable fine filaments.

**Candidate-specific diagnostics:** velocity divergence, pressure residual, kinetic energy, phase bounds/volume, auxiliary gap-height consistency, interface-force work, and parasitic currents.

## Five target cards

The cards combine still-image morphology with prescribed temporal tests. Every temporal statement below is a **product requirement**, not evidence extracted from a still.

### Card 1 — Cellular emulsion

- **Representative files:** VR-010 (`a6b3d403095366b7062f3dbf521d5886.jpg`), VR-001 (`02a60a9ae61f2376eaab91b7639ecba8.jpg`), VR-005 (`2d259077b745c09819cba9ff44e5b808.jpg`)
- **Observed traits:** several size decades; rounded and deformed domains; dense small populations near larger boundaries; persistent material identity under crowding; crisp but not uniformly thick perimeter cues.
- **Prescribed temporal behavior:** conserve the prepared distribution at rest; bring two same-phase drops into contact and form a stable neck/coalescence; bring incompatible phases into contact without uncontrolled mixing; permit controlled deformation under probe drag and recovery after release.
- **Conceptual controls:** `InjectMaterial`, `DragProbe`, `ApplyImpulse`, `SetGravityVector`.
- **Required simulation state:** stable per-material amount, resolved interfaces for larger domains, resolved inclusions or volume-consistent population statistics for fine droplets, velocity/flux, and rest diagnostics.
- **Required optical state:** per-material thickness/fraction, interface/curvature, carrier-bound pigment, occupied thickness/void, and material optics.
- **Failure modes:** single dye mixing; spontaneous droplet loss/growth; same-phase drops that bounce forever or explode; incompatible leakage; checkerboard interfaces; uniform procedural circles; rest-state boiling.
- **Objective measures:** droplet-size distribution by material and size band; same-phase coalescence time and volume error; cross-interface immiscible leakage; interface perimeter versus time; per-material volume drift; rest velocity/flux and interface drift.
- **Performer prompts:** “Can you make two matching domains become one without losing their weight?” “Can you stretch a crowded boundary and then let it settle?” “Do different phases remain legible without feeling frozen?”
- **Needs video/expert confirmation:** natural coalescence pacing, acceptable transient neck shape, characteristic packing evolution, degree of interfacial slip, and how much small-domain breakup is artistically desirable.

### Card 2 — Clear refractive orbs

- **Representative files:** VR-006 (`2fe14e08a0f6242ef3ec9bf1c4c59cf8.jpg`), VR-003 (`1bb94bcb06b874fa47d3268022d45218.jpg`)
- **Observed traits:** clear/translucent inclusions from tiny to frame-scale; asymmetric dark/bright rims; background displacement or magnification; nested inclusions; circular and deformed forms in one field.
- **Prescribed temporal behavior:** conserve inclusion content during translation and deformation; deform under probe or gap forcing; recover or relax according to the declared material preset; keep background displacement and rim shape attached to represented geometry.
- **Conceptual controls:** `InjectMaterial`, `DragProbe`, `PressPlateRegion`, `ReleasePlateRegion`, `SetGravityVector`.
- **Required simulation state:** inclusion identity/amount, surrounding material identity, deformation/interface state, occupied thickness, gap, and velocity/flux.
- **Required optical state:** clear-material path length, material-pair interface and curvature, effective normals, refractive response, and a known diagnostic background.
- **Failure modes:** alpha circles; volume change during deformation; screen-space lenses detached from inclusions; constant rim width; background displacement in empty cells; pigment used to hide missing refraction.
- **Objective measures:** inclusion volume drift; centroid and shape response; area/perimeter recovery; correlation of displacement with clear-material path length; rim profile across fixed cross-sections; refraction disabled/enabled difference on a calibration grid.
- **Performer prompts:** “Can you move and squeeze a clear inclusion while it still feels like one object?” “Does it visibly bend the test pattern rather than merely tint it?” “Does the rim remain believable as the shape changes?”
- **Needs video/expert confirmation:** deformation and recovery timing, whether forms are droplets or bubbles, plausible rim evolution, true depth, refractive magnitude, and acceptable optical approximation.

### Card 3 — Radial plate pressure

- **Representative files:** VR-013 (`uKCgU5Z0tqFtBTDE.jpg`), VR-004 (`2806baf50001caf760ba3ea55fc055ca.jpg`), VR-011 (`fdsdfwe222werwe.jpg`)
- **Observed traits:** large circular boundaries; central dark/void-like regions; annular accumulation of small domains; radial gradients and petal-like fine structure; displaced inclusions near rims.
- **Prescribed temporal behavior:** a local press reduces gap and displaces occupied volume outward; material accumulates or deforms near the moving pressure front; release permits declared rebound or viscous settling; the final state preserves material and gap-volume consistency.
- **Conceptual controls:** `PressPlateRegion`, `ReleasePlateRegion`, `InjectMaterial`, `SetGravityVector`.
- **Required simulation state:** spatial gap and gap rate, occupied thickness/void, pressure or force equivalent, material amounts, flux/velocity, and interface state.
- **Required optical state:** gap, occupied thickness, per-material optical path, normals/curvature, clear-void distinction, and diagnostic views before display mapping.
- **Failure modes:** cosmetic radial warp; material remaining in a closed gap; negative void or occupancy beyond gap; instant nonlocal displacement; unexplained annular color; explosive release; permanent numerical currents.
- **Objective measures:** integrated gap-volume consistency; material/void conservation; radial displacement profile; annular accumulation position and width; pressure/flux symmetry error in the symmetric scene; release/settling time series; rest residual after release.
- **Performer prompts:** “Does pressing the plate feel like moving material rather than moving pixels?” “Can you place an annular accumulation and release it predictably?” “Is there a usable range between no response and instability?”
- **Needs video/expert confirmation:** actual plate geometry, pressure and release timing, rebound versus viscous settling, origin of fine radial forms, void behavior, and which asymmetries artists intentionally introduce.

### Card 4 — Stretched marbling

- **Representative files:** VR-014 (`wrliqo7SpNnt5wF8.jpg`), VR-008 (`6383e6fc9cac1bd77c5660a4c57cffdb.jpg`)
- **Observed traits:** long nested interfaces; broad ribbons and hair-thin filaments; folds/curls; isolated round domains beside stretched material; color that remains aligned with apparent material.
- **Prescribed temporal behavior:** probe drag or impulse increases interface length and forms filaments; high- and low-viscosity presets show distinguishable lag and relaxation; breakup, when it occurs, conserves material; carrier pigment remains with its host phase.
- **Conceptual controls:** `DragProbe`, `ApplyImpulse`, `SetGravityVector`, `InjectPigmentIntoCarrier`.
- **Required simulation state:** material identities/amount, interface geometry, velocity/flux, declared viscosity behavior, filament-resolving state or diagnosed resolution limit, and carrier pigment.
- **Required optical state:** thickness/fraction along filaments, interface/curvature, pigment by carrier, material optics, and normals sufficient to avoid constant screen-space outlines.
- **Failure modes:** UV warp; interface length growth without material thickness; unbounded numerical sharpening; premature breakup; vanishing thin material; identical relaxation across presets; pigment-carrier leakage.
- **Objective measures:** interface-length growth; filament width distribution; resolved material volume in thin bands; breakup count and conservation; relaxation time/curve by viscosity preset; pigment mass by carrier and cross-carrier leakage.
- **Performer prompts:** “Can you pull a long material thread without it becoming a texture smear?” “Do the two viscosity presets relax differently and predictably?” “Can you repeat a gesture and get a legible family of results?”
- **Needs video/expert confirmation:** gesture speed, realistic/desired filament lifetime, breakup sequence, reconnection behavior, viscosity contrast, and the role of surface-tension gradients.

### Card 5 — Saturated subtractive projection

- **Representative files:** VR-002 (`055828aee73300280c4f3961910131f3.jpg`), VR-010 (`a6b3d403095366b7062f3dbf521d5886.jpg`), VR-009 (`9c5569a247dfd8cb23bf4573c89f340c.jpg`)
- **Observed traits:** saturated transmissive color; dark and hue-shifted overlaps; strong path-length variation; persistent domain boundaries; fine bright inclusions against dense colored regions.
- **Prescribed temporal behavior:** increasing pigment concentration or occupied path length monotonically reduces transmitted light in the linear diagnostic; pigment follows its carrier through advection and deformation; overlapping absorbers darken according to the shared model; clipping/bloom changes presentation but not the material-space ordering.
- **Conceptual controls:** `InjectPigmentIntoCarrier`, `InjectMaterial`, `PressPlateRegion`, `ReleasePlateRegion`, `SetOpticalLaw` only for separately reported optional optics.
- **Required simulation state:** per-material occupancy, carrier identity, pigment concentration, gap/occupied thickness, material transport, and conservation diagnostics.
- **Required optical state:** per-material optical path lengths/fractions, carrier pigment, absorption/transmission parameters, interfaces/normals for later stages, linear HDR result, and post-map result.
- **Failure modes:** additive neon; free-floating RGB dye; hue changing independently of carrier; brighter output with greater absorption under fixed illumination; dark overlap created only by grading; bloom/clipping hiding interface or conservation errors.
- **Objective measures:** transmitted luminance versus path length/concentration; monotonicity violations; pigment mass and carrier leakage; overlap prediction error against the common evaluator; hue/carrier consistency; clipped-pixel fraction and bloom-disabled difference.
- **Performer prompts:** “Can you deepen a color by adding material without it turning into emitted neon?” “Do overlaps become rich and dark while interfaces remain readable?” “Does the scene still work when bloom is disabled?”
- **Needs video/expert confirmation:** real pigment spectra, projector/display black level, exposure and camera effects, preferred saturation envelope, actual layer order, and acceptable RGB-versus-spectral approximation.

## Canonical scene suite

| Scene | Required trace | Primary evidence |
|---|---|---|
| Multiscale droplets | Initialize or `InjectMaterial` at fixed size bands, then hold | Distribution retention, phase amount, resolved/statistical boundary |
| Coalescence | Translate two same-phase domains into contact | Neck formation, coalescence, conservation, parasitic currents |
| Immiscible contact | Translate incompatible domains into contact and shear lightly | Leakage, interface stability, perimeter, slip/deformation |
| Void displacement | Move a clear void/inclusion through occupied material | Displaced volume, inclusion conservation, optical distinction |
| Plate press/release | `PressPlateRegion`, hold, then `ReleasePlateRegion` | Gap-volume response, radial displacement, annular accumulation, settling |
| Interface stretching | `DragProbe` through two viscosity presets | Interface growth, filament width/breakup, relaxation |
| Carrier-bound pigment | `InjectPigmentIntoCarrier`, then advect across a phase boundary | Pigment conservation and carrier leakage |
| Subtractive overlap | Vary two absorber path lengths under fixed illumination | Optical-depth monotonicity, dark overlap, hue consistency |
| Clear refraction | Deform a clear inclusion over a calibration grid | Displacement, rim profile, normal/path-length semantics |
| Stable rest | Remove forcing and hold for a frozen interval | Energy/flux growth, drift, volume change, interface noise |

Scenes share world size, material packs, initial quantities, command timing, output resolution, optical parameters, and capture windows. Candidate-specific stable time steps and iterations are disclosed, not forced equal, because equal numerical settings would not imply equal physical work or fairness.

## Neutral 100-point rubric

Each category receives a 0–100 evidence score using predeclared anchors, then is multiplied by its weight. Missing or incomparable evidence is marked `NE` and reviewed explicitly rather than silently converted into a favorable score. The weighted total is one input to expert judgment, not automatic solver selection.

| Category | Weight | Evidence basis |
|---|---:|---|
| Interface morphology | 20 | Cards 1 and 4; interface identity, curvature, perimeter, coalescence, stretching, and breakup evidence |
| Multiscale structure | 15 | Droplet/inclusion distributions, resolved/statistical accounting, and retention across scale bands |
| Pressure/gap response | 15 | Card 3; gap-volume consistency, displacement, accumulation, release, and settling |
| Material and pigment conservation | 15 | Per-material volume, phase bounds, carrier pigment, void, and leakage measures across all scenes |
| Optical legibility | 15 | Cards 2 and 5; path-length monotonicity, refraction, rims, raw diagnostic visibility, and post-process independence |
| Rest and temporal stability | 8 | Stable-rest energy/flux, drift, interface noise, and repeated-trace behavior |
| Performer controllability | 7 | Prompt responses, repeatability, useful parameter range, legible action/onset/release |
| Computational tractability and observability | 5 | GPU provenance, resident state, pass timing, stable step, diagnostic access, and implementation/tuning burden |
| **Total** | **100** | |

No category may be reweighted after seeing results. Any alternative weighting is a separately labeled sensitivity analysis. A provisional lead in the rubric does not authorize production implementation; the evidence package still requires bounded thin-film/multiphase expert review and a later architecture decision.

## Required handoff to external review

Provide the reviewer with this brief, the visual-direction document, manifest text and source links, candidate formulation notes, frozen traces, state diagrams, measurement tables, and representative diagnostic captures. Do not send the copyrighted local JPEG files without permission.

Ask the reviewer to assess:

- whether the common apparatus and state contract permit a fair comparison;
- whether gap/phase/void conservation tests match each formulation without advantaging one;
- whether the proposed interface and pressure diagnostics expose the likely numerical failures;
- which metric thresholds should be frozen before implementation;
- whether the five-day equal tuning allowance is sufficient for a meaningful first research round;
- whether any candidate is structurally unable to meet the P0 multiphase identity or spatial-gap requirements.

The project is ready for that bounded review. It is not ready for solver selection, benchmark certification, or implementation.
