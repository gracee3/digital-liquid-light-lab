# Digital Thin-Layer Cell Expert-Review Packet

**Status:** Completed historical review request; superseded for current apparatus and
bake-off semantics by the cross-review decision; no solver selected
**Review objective:** Find contradictions, missing physics, unfair comparisons, and
architectural commitments that should be corrected before a disposable bake-off is
designed
**Out of scope:** Implementation approval, production architecture approval,
benchmark certification, reviewer contact, and redistribution of reference images
**Companion form:** [Expert-review response template](expert-review-response-template.md)

## Post-review disposition

This packet records the pre-decision question that produced two independent historical
responses:

- [Review A — apparatus/physics](reviews/review-a-apparatus-physics.md), commit
  `4409597b39f48f5a4792a2fc1cdf3bc6eadb2389`
- [Review B — numerical interface](reviews/review-b-numerical-interface.md), commit
  `09e37ec15b852501398c6691d7a6d30ed5272931`

Both concluded that blocking ambiguity prevented a fair bake-off. The
[cross-review synthesis](cross-review-synthesis.md) and
[ADR 0006](../adr/0006-closed-saturated-thin-gap-cell.md) select a Closed Saturated
Thin-Gap Cell for the first backend. The current fair bake-off compares Candidates H
and M in that one apparatus; see the revised [bake-off brief](solver-bakeoff-brief.md).

The remaining body of this packet intentionally preserves the O1/O2/O3 alternatives,
old A/B/C candidates, commands, and questions that the reviewers received. Those are
historical review inputs, not current first-backend semantics. In particular, current
Phase 0 is a physical clear liquid rather than an empty state; the first apparatus has
no gas, reservoir, free surface, or non-volume-neutral gap change. The packet must not
be used as implementation authorization or as the current bake-off specification.

## Project synopsis

`PRODUCT REQUIREMENT` Digital Liquid Light Lab targets one native Linux desktop
instrument on one GPU and one display or projector. A performer will manipulate a
bounded shallow cell through plate motion, gravity, injection, removal, probes, and
impulses. The intended image is formed from material identity, thickness, interfaces,
pigment carriers, and light transport rather than from an RGB dye texture.

`OPEN DECISION` The physical occupancy of a cell column, solver family, phase
formulation, number of resolved materials, storage layout, Rust types, numerical
resolution, and production GPU architecture are not selected. Three disposable
candidate prototypes are proposed only to produce comparative evidence.

`PROJECT HYPOTHESIS` A semantic `ThinLayerOpticalState` can let materially different
simulation backends feed one diagnostic optical evaluator without requiring the
backends to share internal storage or equations. This claim needs criticism, especially
where the occupancy models below imply different surfaces and optical paths.

`VISUAL OBSERVATION` Fourteen still references exhibit morphology and optical cues
organized into six visual clusters. Stills do not establish ingredients, layer order,
apparatus, forces, motion, timing, conservation, or governing equations. They provide
morphology and optical evidence only. This packet names an image only by its immutable
VR-ID and filename; it embeds and links no JPEG. The files are not cleared for
redistribution and must not be sent to reviewers.

`PUBLISHED RESULT` The cited literature establishes results within specific thin-film,
Hele–Shaw, Brinkman, and phase-field regimes. No cited result validates the complete
project apparatus or predicts the bake-off winner. The project requests technical
criticism, not solver advocacy.

## Canonical project documents

- [Pre-planning and research dossier](../../digital-liquid-light-preplanning-dossier.md)
- [Cross-review synthesis and finding disposition](cross-review-synthesis.md)
- [ADR 0006: Closed Saturated Thin-Gap Cell](../adr/0006-closed-saturated-thin-gap-cell.md)
- [Compressed multiphase visual direction](../visual-direction.md)
- [Visual reference manifest](visual-reference-manifest.md)
- [Revised H/M solver bake-off brief](solver-bakeoff-brief.md)
- [Staged roadmap](../roadmap.md)
- [Architecture boundary](../architecture.md)
- [Materials and optics boundary](../materials-and-optics.md)
- [Review response template](expert-review-response-template.md)
- [Historical Review A](reviews/review-a-apparatus-physics.md)
- [Historical Review B](reviews/review-b-numerical-interface.md)

The synthesis, ADR, revised bake-off, architecture, and roadmap are the canonical current
record. This packet remains the canonical historical record of what was reviewed.

## Claim legend

| Label | Meaning in this packet |
|---|---|
| `PUBLISHED RESULT` | A result attributed to a named source and bounded to that source's model, discretization, experiment, or hardware |
| `PROJECT HYPOTHESIS` | A project inference to challenge; neither a literature result nor measured project evidence |
| `OPEN DECISION` | A choice intentionally left unresolved pending review or bake-off evidence |
| `VISUAL OBSERVATION` | A visible still-image or file-level fact; never a deduction of motion or physical cause |
| `PRODUCT REQUIREMENT` | Desired instrument behavior or evaluation behavior; not evidence that the references or a candidate already provide it |

## Glossary and notation

| Term | Meaning for review |
|---|---|
| Digital Thin-Layer Cell | `PRODUCT REQUIREMENT` A bounded planar apparatus between a bottom plate and a controllable top plate |
| `b(x,y,t)` | Spatial plate gap: the separation between the plates |
| `h(x,y,t)` | Total height of a free-surface liquid column in the free-surface interpretation |
| `h_i(x,y,t)` | Resolved optical or physical thickness attributed to material `i` |
| `v(x,y,t)` | Explicit void thickness in the hybrid interpretation, `v = b - Σh_i` |
| Material/phase | A conserved identity with physical, transport, and optical properties; not merely an RGB color |
| Carrier pigment | An optical species whose amount and transport remain assigned to a compatible material |
| Resolved interface | An interface explicitly represented at the selected simulation or optical scale |
| Dispersed population | Volume-consistent statistics for inclusions below the selected resolved scale |
| Darcy closure | Depth-averaged pressure-driven flux with plate-induced drag; it omits in-plane viscous stress |
| Brinkman closure | A depth-averaged refinement adding in-plane viscous stress to Darcy drag; it does not automatically add expressive inertia |
| Inertial closure | An additional, explicitly derived or declared momentum approximation; not a synonym for Brinkman |
| Reduction consistency | Removal of absent phases reduces the N-phase formulation and boundary conditions without fictitious residual phases |
| Parasitic current | Nonphysical interface-driven velocity or flux, especially in an equilibrium surface-tension test |

## Review posture and requested output

Please try to falsify the apparatus and comparison before improving either one. In
particular, identify any occupancy interpretation that makes a candidate incoherent,
any shared field that covertly favors one formulation, any scene that cannot distinguish
the candidates, and any missing convergence or equilibrium test. A useful review may
conclude that a candidate or the entire bake-off is not yet well posed.

Please use the companion response template and one of these readiness conclusions:

- **coherent enough to design the bake-off**;
- **revise before bake-off**; or
- **blocking ambiguity prevents a fair bake-off**.

There is deliberately no implementation-approval question.

## Visual evidence boundary

`VISUAL OBSERVATION` The manifest assigns the fourteen stills to these primary visual
clusters. The assignment describes visible morphology and optical cues only. It does not
identify materials, apparatus, motion, or cause. VR-012 is a derived version of VR-002
and is not independent evidence; VR-011 has unresolved provenance.

| Visual cluster | Primary still references | Evidence the stills can supply |
|---|---|---|
| Cellular Emulsion | VR-001 (`02a60a9ae61f2376eaab91b7639ecba8.jpg`), VR-005 (`2d259077b745c09819cba9ff44e5b808.jpg`), VR-009 (`9c5569a247dfd8cb23bf4573c89f340c.jpg`), VR-010 (`a6b3d403095366b7062f3dbf521d5886.jpg`) | Rounded and deformed domains across multiple visible scales; crowded but legible boundaries |
| Saturated Multiphase Projection | VR-002 (`055828aee73300280c4f3961910131f3.jpg`), VR-012 (`fgdsetjrt.jpg`) | Saturated transmissive color, dark overlaps, persistent boundaries, and apparent path-length variation |
| Refractive Orbs | VR-003 (`1bb94bcb06b874fa47d3268022d45218.jpg`), VR-006 (`2fe14e08a0f6242ef3ec9bf1c4c59cf8.jpg`) | Clear/translucent inclusions, nonuniform rims, background displacement, and nested scales |
| Radial Pressure Forms | VR-004 (`2806baf50001caf760ba3ea55fc055ca.jpg`), VR-011 (`fdsdfwe222werwe.jpg`), VR-013 (`uKCgU5Z0tqFtBTDE.jpg`) | Annular organization, central dark/void-like regions, displaced inclusions, and radial fine structure |
| Stretched Marbling | VR-008 (`6383e6fc9cac1bd77c5660a4c57cffdb.jpg`), VR-014 (`wrliqo7SpNnt5wF8.jpg`) | Long nested interfaces, ribbons, fine filaments, folds, and isolated domains |
| Optical Fantasy | VR-007 (`548fdd950e63234b643f7ab76015d3eb.jpg`) | Large-scale rays, circles, and interference-like bands over a still-visible material scene |

`PRODUCT REQUIREMENT` Temporal behavior such as coalescence, press/release response,
momentum, relaxation, breakup, and stable rest must be tested with licensed temporal
evidence or controlled experiments. It must not be inferred from this table.

## Occupancy interpretations that replace “2.5D”

`OPEN DECISION` The prior shorthand “2.5D” hides three materially different column
models. Solver selection must not precede an explicit occupancy decision unless a
reviewer explains which semantics can safely remain abstract.

### Occupancy matrix

| Review dimension | O1 — free surface, `0 ≤ h ≤ b` | O2 — gap filling, `Σh_i = b` | O3 — hybrid, `Σh_i ≤ b`, `v = b - Σh_i` |
|---|---|---|---|
| Plate gap | `b` is a ceiling that may be above the liquid until contact. A moving plate has no squeeze effect without a contact or pressure coupling. | `b` is the filled column thickness and directly changes phase volume per unit area. | `b` bounds material plus explicit void; plate motion may first change `v`, then displace material according to a declared coupling. |
| Material thickness | `h` is primary free-surface geometry. Internal `h_i` may be stacked, mixed, or fraction-derived; that choice is unresolved. | Each `h_i` is a column share and the shares exhaust the gap. Fractions can be `h_i / b` where `b > 0`. | Each `h_i` is material occupancy; their sum need not reach the plate. Vertical order and whether several `h_i` may coexist in one column remain unresolved. |
| Air or void | The region `b - h` is gas/headspace above a free surface. Its pressure and optical treatment must be declared. | No bulk void exists unless air is promoted to a material phase. A visually clear liquid is not void. | `v` is explicit empty or gas-filled thickness. Whether it carries pressure, mass, compressibility, refractive index, or only geometric availability is unresolved. |
| Interface type | Bottom wetting/contact line, top liquid-gas free surface, and any represented material-material interfaces. | Material-material interfaces within a plate-confined column, plus wall contacts; no unexplained top free surface. | Material-material and material-void interfaces, plus both plates where contacted. Connectivity and vertical topology are compressed. |
| Free-surface normals | `∇h` can define a named top free-surface normal within a height-field approximation. | A normal derived from `∇b` is a plate normal, not a liquid free-surface normal. Phase-gradient normals identify material interfaces only. | `∇Σh_i` may approximate a material-void surface normal only if the void is an actual overlying region; otherwise normals must be interface- or plate-specific. |
| Press/pull transport | Pressing below `h` must expel material or invoke a contact model; pulling may create headspace without creating liquid. | Local `∂b/∂t` requires coherent lateral flux, boundary inflow/outflow, or compressibility. Pulling a sealed filled cell needs cavitation, air entry, or plate adhesion semantics. | Pressing can consume `v` before expelling material; after `v = 0`, squeeze transport is required. Pulling creates `v` unless boundary inflow, adhesion, or cavitation says otherwise. |
| Conserved quantities | At minimum `∫h_i dA` and carrier pigment by material, subject to declared injection/removal and boundaries. Gas conservation is optional only if gas is not simulated. | At minimum `∫h_i dA` or `∫b φ_i dA`, carrier pigment, and a gap-continuity residual. A changing sealed gap exposes boundary or compressibility assumptions. | At minimum each `∫h_i dA` and carrier pigment. Treating `v` as geometry rather than a conservative phase must be explicit; otherwise air mass is also required. |
| Optical paths | Paths may use `h_i`, then gas/headspace `b-h`; the top free surface can refract. Internal ordering remains an approximation. | Paths use the gap-filling material shares. Refraction must come from material interfaces, plates, or another named approximation—not from an unexplained `h`. | Paths use material `h_i` plus void `v`; refraction depends on the declared material-void topology and interface normals. |
| Morphological affinity to all six clusters | `PROJECT HYPOTHESIS` Cellular Emulsion: medium; Saturated Multiphase Projection: medium; Refractive Orbs: medium-to-high if free surfaces/inclusions are resolved; Radial Pressure Forms: low until upper-plate contact is credible; Stretched Marbling: medium; Optical Fantasy: neutral because it is an optional optics layer. | `PROJECT HYPOTHESIS` Cellular Emulsion: medium-to-high; Saturated Multiphase Projection: high; Refractive Orbs: medium if material interfaces supply lensing; Radial Pressure Forms: high; Stretched Marbling: medium; Optical Fantasy: neutral. | `PROJECT HYPOTHESIS` Cellular Emulsion: high; Saturated Multiphase Projection: high; Refractive Orbs: high if void topology is coherent; Radial Pressure Forms: high; Stretched Marbling: medium-to-high; Optical Fantasy: neutral. The breadth is a complexity risk, not evidence of physical correctness. |
| Required approximations | Lubrication/low-slope regime; compressed internal material order; contact with the upper plate; wetting/contact lines; sub-grid inclusions. | Depth averaging; phase fractions standing for vertical structure; gap-dependent mobility; interface and wall curvature; any air entry or cavitation. | All depth-averaging and vertical-topology compression, plus a constitutive rule for material/void pressure, contact, and conversion between filled and unfilled regions. |
| Decide now | Whether the project actually has a top free surface, when the top plate contacts material, and how N material amounts occupy `h`. | Whether the apparatus is sealed and filled, whether air is a material, and how moving-gap continuity is closed. | Whether `v` is geometric availability or a simulated phase, and whether press/pull transitions between void consumption and squeeze flow are required. |
| May defer | Texture/buffer layout, Rust types, precision, grid size, and resolved/dispersed threshold. | Texture/buffer layout, Rust types, exact linear solver, precision, and grid size. | Texture/buffer layout, Rust types, precision, and exact compressed vertical ordering, but only after its information loss is bounded. |

`PROJECT HYPOTHESIS` These cluster affinities are project inferences for experimental
coverage. They are not physical deductions from stills and must not be scored as evidence.

## `ThinLayerOpticalState` coherence audit

`OPEN DECISION` This is a semantic boundary only. Storage, texture or buffer packing,
precision, Rust types, material count, interface encoding, and the resolved/dispersed
conversion policy remain undecided. Candidate-native internal state is permissible.

| Semantic field | O1 — free surface | O2 — gap filling | O3 — hybrid | Review test |
|---|---|---|---|---|
| Stable material identities | Identity must survive composition inside `h`, including same-color materials. | Identity is attached to gap shares or phase amounts. | Identity is attached to each `h_i`; void identity is separately declared. | Can absent materials be removed without changing the meaning of those present? |
| Resolved thicknesses/fractions | `h_i` must reconcile with total `h`; ordering or mixture semantics are required for optical paths. | Fractions or `h_i` must sum to `b` within tolerance. | `Σh_i + v = b` must hold within tolerance. | Is every exported thickness both nonnegative and derived from conserved candidate state? |
| Curvature/interfaces | Top free-surface curvature is meaningful; internal pairwise curvature needs a separate representation. | Pairwise phase curvature is meaningful; a top-surface curvature is not. | Pairwise material and material-void curvature require declared topology. | Does every normal/curvature name the two media it separates? |
| Carrier-bound pigment | Pigment amount must scale with its carrier contribution inside `h`. | Pigment remains bound to the corresponding gap share. | Pigment remains bound to `h_i`, never to `v`. | Do carrier removal and phase absence remove or transfer pigment by an explicit rule? |
| Gap and occupied thickness | Export `b`, `h`, and headspace `b-h`. | Export `b` and occupied thickness equal to `b`; a nonzero void remainder is an error unless air is a phase. | Export `b`, `Σh_i`, and `v`. | Does a press/release trace close both local and integrated gap accounting? |
| Effective normals | Distinguish plate, liquid-gas free-surface, and material-interface normals. | Distinguish plate and material-interface normals; do not synthesize a free-surface normal from occupancy. | Distinguish plate, material-material, and material-void normals; reject ambiguous “effective normal” data. | Can the optical evaluator label and isolate the source of every normal? |
| Dispersed populations | Statistics contribute volume inside `h` and cannot duplicate resolved droplets. | Statistics contribute to named phase shares and pairwise optics. | Statistics contribute to named `h_i` and displace either other material or `v`. | Is conversion volume-conservative, hysteresis-controlled, and tested in both directions? |
| Per-material optics | Paths combine material optics with the free surface and headspace. | Paths combine gap-filling material optics plus plates/interfaces. | Paths combine material and declared void optics. | Do clear materials remain occupied matter, and does increasing absorber path length reduce linear transmittance monotonically? |

`OPEN DECISION` A backend may report that it cannot emit a semantic field. The common
renderer must not cosmetically invent the missing physics. It may render an explicit
diagnostic absence.

## Candidate A — thin-film height solver

`PUBLISHED RESULT` Vantzos, Raz, and Ben-Chen report a real-time GPU scheme for a
viscous free-surface thin film with mass preservation, controlled discrete energy, and
nonnegative height in their formulation. The Dripping Thin Films work reports a
height-field thin-film model for watercolor-like flow and pigment transport. These are
free-surface, viscous/lubrication-style regimes; neither result establishes an N-phase,
upper-plate, variable-gap squeeze-flow extension for this project.

| Technical field | Candidate A review summary |
|---|---|
| Native state | One total film height or conservative material heights, local fluxes, external potential/gravity, capillary terms, carrier pigment, and any explicitly proposed multiphase extension. |
| Geometry | Naturally O1. O2 or O3 would be an unproven extension and must not retain a free-surface `h` as primary optical geometry without explanation. |
| Conservation | Published single-film guarantees are source- and discretization-specific. `PROJECT HYPOTHESIS` Multiple `h_i`, pairwise phases, and gap contact can remain conservative; this must be demonstrated rather than inherited from the single-film result. |
| Density/viscosity/property contrasts | Low-Reynolds viscous mobility and external forcing are credible in the native regime. Large density/viscosity contrasts among N phases are unresolved. |
| Surface tension | Free-surface capillarity is native. Pairwise N-phase tensions, triple junctions, and balanced coupling are not established by the thin-film sources. |
| Wetting/contact | Bottom-substrate wetting/contact-line treatment is required; upper-plate contact and adhesion are additional open models. |
| N-phase behavior | Unproven. RGB pigment in one carrier is not N-phase material identity. Reduction consistency and pairwise interfaces require separate evidence. |
| Air/void | O1 headspace is natural but may be passive. Explicit air pressure, bubbles, and in-plane void displacement are unresolved. |
| Variable gap | A top ceiling is easy to store but not enough. Plate contact, displacement on press, and release/pull behavior need a conservative closure. |
| Filaments/droplets | Expected: free-surface spreading, dewetting, rounding, and some breakup in the published regime. Not established: confined N-material filaments, displaced bubbles, and same-phase coalescence under an upper plate. |
| Numerical risks | Fourth-order stiffness, positivity clamps or corrections, slow information propagation in local iterations, artificial multiphase extensions, and gap-contact discontinuities. |
| Parasitic-current risk | Pairwise capillary extensions may generate rest motion; equilibrium drops and static contact lines need measured velocity/flux convergence. |
| Interface resolution | Source-specific. Require grid, time-step, and any diffuse-interface/thickness convergence; assert no universal cell count. |
| GPU iteration/memory character | `PROJECT HYPOTHESIS` Compact scalar heights and local passes may be favorable. Iteration count, traffic, precision, and multiphase field count are unresolved and must be inventoried on the named GPU. |
| Expected phenomena | Thickness variation, viscous spreading/relaxation, tilt response, and a free-surface optical path within the validated approximation. |
| Not expected without new evidence | Filled-cell squeeze flow, expressive lateral inertia, general N-phase reduction consistency, upper-plate wetting, or production performance. |

## Candidate B — variable-gap Hele–Shaw family

`PUBLISHED RESULT` Darcy–Cahn–Hilliard work supports two-phase depth-averaged
pressure/phase coupling and conservation or energy properties for the named schemes.
Separate literature shows that spatial depth changes mobility and transverse curvature,
and that time-dependent lifting can control radial fingering in a specific two-fluid
apparatus. Nagel and Gallaire show that a Brinkman depth-averaged model adds in-plane
viscous stresses to Darcy drag and changes radial fingering predictions. None of these
results makes Brinkman an inertial model by itself.

| Technical field | Candidate B review summary |
|---|---|
| Native state | Gap `b`, depth-averaged flux or velocity, pressure/potential, conservative phase amounts or fractions, interface chemical potential or equivalent, carrier pigment, and declared void/air state. |
| Geometry | Naturally O2 for a filled cell; O3 is possible only with a coherent moving material-void boundary. O1 would need a different free-surface reduction. |
| Conservation | Phase amount, pigment, and moving-gap continuity are central. A local press must reconcile `∂b/∂t`, boundary flux, and phase transport. |
| Density/viscosity/property contrasts | Two-phase density contrast has published model support; N-way high contrasts and the chosen depth-averaged mobility require discrete tests. |
| Surface tension | Diffuse or sharp interface forces may be used, but balance with pressure/drag and equilibrium parasitic currents must be demonstrated. |
| Wetting/contact | Pairwise wall contact angles and plate wetting may materially affect radial and filament behavior; N-phase reduction-consistent boundary treatment is an open choice. |
| N-phase behavior | `PROJECT HYPOTHESIS` A conservative reduction-consistent N-phase field can be coupled to the depth-averaged flow. This combination is not established by the cited two-phase Hele–Shaw papers. |
| Air/void | O2 may include air as an explicit phase. O3 requires a material-void front, air entry/cavitation semantics, or a justified passive void approximation. |
| Variable gap | Native strength only if gap enters mobility, pressure/curvature, phase amounts, and continuity. Static variable depth and global lifting results do not prove arbitrary local press/pull coupling. |
| Filaments/droplets | Expected: pressure-driven displacement, viscous fingering in appropriate regimes, confined drops, and gap-sensitive interfaces. Not guaranteed: the project’s crowded multiscale droplets, long stable marbling filaments, or coalescence policy. |
| Numerical risks | Changing-gap stiffness, pressure/phase nonlinear solves, diffuse leakage, loss of bounds, mobility degeneracy, ill-specified void, and over-damped controls. |
| Parasitic-current risk | Surface-tension/pressure imbalance can dominate low-speed motion. Require equilibrium interface and contact-angle tests with grid/time/interface-thickness convergence. |
| Interface resolution | Formulation-specific. Diffuse width, curvature accuracy, and contact-angle resolution must be varied independently where possible. No fixed cells-per-interface claim is accepted without a source and convergence data. |
| GPU iteration/memory character | Pressure/phase iterations and multiple phase fields may be traffic-heavy. Darcy, Brinkman, and any inertial closure need separate pass, residual, allocation, and bandwidth inventories. |
| Expected phenomena | Confined pressure-driven transport, gap-dependent mobility, plate-volume coupling, and low-Reynolds interface response in the declared closure. |
| Not expected without new evidence | Broad inertial/vortical vocabulary, arbitrary local lifting equivalence, universal N-phase stability, or interactive performance on project hardware. |

### Closure separation required for Candidate B

| Closure | Terms it contributes | What it does not imply |
|---|---|---|
| Darcy | Pressure-gradient flux with gap-dependent plate drag | In-plane viscous shear stress or expressive inertia |
| Brinkman | Darcy drag plus in-plane viscous stress | Convective inertia, high-Reynolds behavior, or a wider control range by default |
| Inertial extension | A separately declared unsteady or convective momentum closure | Validity outside its derivation, stability, or fairness unless tested as a named variant |

`OPEN DECISION` Reviewers should say whether these closures are one candidate with
predeclared variants or materially different candidates that cannot share one tuning
budget.

## Candidate C — 2D incompressible challenger

`PUBLISHED RESULT` Conservative phase-field literature supplies credible tools for
consistent lateral momentum and phase transport, surface-tension assessment, N-phase
reduction consistency, and wall contact-angle treatment in their named formulations.
Those results do not establish a coherent physical volume or plate-motion coupling from
an auxiliary height/gap field.

| Technical field | Candidate C review summary |
|---|---|
| Native state | Planar velocity, pressure, conservative phase amounts/fractions, material properties, interface force, carrier pigment, plus an explicitly coupled occupied-height/gap/void state. |
| Geometry | Lateral incompressibility is compatible with a constant-depth filled slice. O1 or O3 needs an additional conservation law; variable O2 needs depth-integrated continuity rather than ordinary constant-depth divergence alone. |
| Conservation | Credible phase and lateral momentum conservation are possible. `PROJECT HYPOTHESIS` Auxiliary height can supply coherent physical volume and plate coupling; conservation must be proved in every trace. |
| Density/viscosity/property contrasts | Consistent conservative momentum transport matters for large contrasts. The exact N-phase property interpolation and boundedness policy remain open. |
| Surface tension | Energy-based or other balanced interface forces may be tested. Their source-specific benefits do not transfer automatically to this discretization. |
| Wetting/contact | Requires wall/contact-angle semantics compatible with the selected N-phase method and auxiliary occupancy. A 2D wall boundary does not by itself model two plates. |
| N-phase behavior | Credible with a reduction-consistent conservative formulation and absence tests. Phase count, pairwise tension constraints, and GPU cost remain open. |
| Air/void | Air can be a phase, or O3 can export passive void, but each choice changes divergence, pressure, surface tension, and optics. |
| Variable gap | Principal risk. A height/gap texture that affects only rendering or force amplitude is not volume coupling. The continuity equation and press/pull work must be explicit. |
| Filaments/droplets | Expected: lateral advection, vortical stretching, momentum after forcing, and phase-interface deformation. Not guaranteed: thickness-bearing filaments, gap displacement, sub-grid droplet populations, or confined wetting. |
| Numerical risks | Projection/phase inconsistency, divergence, phase drift, property-contrast instability, numerical mixing, detached height transport, excessive passes, and artificial kinetic energy. |
| Parasitic-current risk | Surface-tension imbalance may generate velocity at rest; require static drop, multi-drop, contact-angle, and phase-absence tests. |
| Interface resolution | Formulation-specific. Require grid, time-step, and diffuse-interface-thickness convergence, plus reduction tests as phases are removed. |
| GPU iteration/memory character | Velocity, pressure, phase, interface, and auxiliary occupancy fields create a larger traffic inventory. Projection and phase iterations must be reported, not assumed from unrelated GPU demos. |
| Expected phenomena | Lateral momentum, forcing cessation/reversal, vortical advection, interface stretching, and conservative phase transport within the tested formulation. |
| Not expected without new evidence | Physically coherent vertical volume, plate work, free-surface normals, gap continuity, or a production performance advantage. |

## Decision–consequence and contradiction ledger

| ID | Claim class | Ambiguity or contradiction | Consequence if unresolved | Required disposition |
|---|---|---|---|---|
| DC-01 | `OPEN DECISION` | Is the apparatus O1, O2, or O3? | Candidate state and even the meaning of thickness, void, pressure, and normals differ; a shared evaluator may compare unlike quantities. | Choose before freezing state semantics, or document a genuinely model-neutral subset and separate occupancy-specific scenes. |
| DC-02 | `OPEN DECISION` | Gap-filled O2 geometry versus an unexplained free-surface height. | In O2, `Σh_i = b`; an independent `h` cannot remain the primary optical surface without double geometry or hidden void. | Remove the free-surface meaning, model air as a phase, or choose another occupancy. |
| DC-03 | `OPEN DECISION` | Partial occupancy in O1/O3 without void semantics. | Press/release, pressure, conservation, refraction, and displacement can disagree; clear liquid may be mistaken for empty space. | Define whether void is passive geometry, gas, cavitation, or a material phase in both simulation and optics. |
| DC-04 | `PRODUCT REQUIREMENT` | Fine droplets appear below a practical resolved scale. | A representation containing only resolved interfaces will lose or invent material as resolution changes. | Make a resolved/dispersed architectural boundary necessary; leave threshold and conversion policy open but require conservative two-way tests. |
| DC-05 | `PROJECT HYPOTHESIS` | Candidate A or B may lack sufficient variable-gap expressiveness. | If local plate motion cannot create legible, conservative onset/release behavior, the 2D incompressible challenger becomes more relevant despite weaker native depth semantics. | Include local press, release, gap-continuity, and forcing-reversal evidence before weighting visual appeal. |
| DC-06 | `PROJECT HYPOTHESIS` | Candidate C auxiliary height/gap may be nonconservative. | An exciting 2D result would support only a narrower flat-cell visual target, not the Digital Thin-Layer Cell apparatus. | Either demonstrate coupled volume/plate work or explicitly narrow the product target and rescore affected cards. |
| DC-07 | `OPEN DECISION` | Air is absent, passive, or an Nth phase. | Phase count, reduction tests, pressure solve, contact angles, optical index, and pull behavior all change. | Declare per occupancy model before candidate adapters and traces are frozen. |
| DC-08 | `OPEN DECISION` | Vertical order is compressed into thickness/fractions. | Equal column totals can have different optical interfaces and wetting; the renderer may infer unavailable topology. | Define the maximum optical claim supported by the compressed state and add an offline counterexample test. |
| DC-09 | `OPEN DECISION` | Interface width and resolved/dispersed threshold are coupled to grid resolution. | A candidate may gain morphology by changing numerical thickness or silently moving material between representations. | Freeze a policy only after grid/time/interface-thickness and conversion-conservation studies. |
| DC-10 | `OPEN DECISION` | N-phase formulation and contact-angle boundary may not be reduction consistent together. | Absent phases can create fictitious forces, films, or contact behavior. | Require N-to-M reduction tests for bulk equations, surface tension, and both plate boundaries. |
| DC-11 | `PROJECT HYPOTHESIS` | Static refraction/projection scenes may dominate visual scoring. | Strong optics can mask materially weak momentum, gap, or interface dynamics. | Score raw fields and dynamic discriminators independently; do not let display polish repair missing state. |
| DC-12 | `PROJECT HYPOTHESIS` | The earlier “provisional front-runner” label may anchor review or implementation. | Candidate B could receive favorable extensions, tuning, or interpretation without evidence. | Challenge the label explicitly; use Candidate A/B/C only in the protocol and blind outputs where practical. |
| DC-13 | `OPEN DECISION` | The roadmap commits Stage 1 to a “GPU-resident 2D incompressible slice,” while the dossier freezes solver selection until review and bake-off. | Stage 1 prejudges Candidate C and conflicts with the equal-standing research gate. | Revise the roadmap if the bake-off remains authoritative, or state openly that the project has already selected a baseline and redesign the review. Do not leave both claims active. |
| DC-14 | `OPEN DECISION` | Darcy, Brinkman, and inertial extensions may consume unequal implementation scope. | Candidate B can become several candidates inside one tuning allowance. | Predeclare variants, shared work, and stopping rules; ask reviewers whether a separate round is required. |
| DC-15 | `OPEN DECISION` | Five engineer-days and one preset per card may not equalize formulation maturity. | Incompleteness or prior code availability may be confused with physical inferiority. | Record actual labor and missing evidence; treat allowance as a protocol hypothesis, not a score of solver quality. |
| DC-16 | `OPEN DECISION` | The 100-point weights and thresholds are not validated. | A weighted total can manufacture a ranking from correlated or weakly discriminating evidence. | Review category independence, anchors, thresholds, and sensitivity analysis before implementation. |

## Adversarial audit of the proposed bake-off

### Existing five target cards

| Card | Current contribution | Adversarial concern | More discriminating evidence |
|---|---|---|---|
| 1 — Cellular emulsion | Multiscale domains, coalescence, immiscible contact, rest | Prepared still morphology can be matched without correct dynamics; fine populations may be resolution artifacts. | Phase-absence/reduction tests, same-phase neck evolution, material accounting across resolved/dispersed conversion, cessation and equilibrium drift. |
| 2 — Clear refractive orbs | Deformation, conservation, normals, refraction | `PROJECT HYPOTHESIS` A static or slowly moved lens may weakly distinguish momentum models and may reward the optical evaluator. | Disable optics, reverse forcing, compare shape/volume recovery across resolution, then re-enable a calibration grid tied to named geometry. |
| 3 — Radial plate pressure | Gap-volume response and annular displacement | Most occupancy-sensitive card; adapters can hide nonphysical volume in clamps or boundaries. | Local and integral gap-continuity residual, press/hold/release/pull sequence, boundary flux, work/energy accounting, symmetry error, long rest. |
| 4 — Stretched marbling | Interface growth, filaments, viscosity-dependent relaxation | Thin features can be numerical sharpening or lost volume; equal image resolution is not equal interface resolution. | Forcing cessation and reversal, filament material per width band, breakup conservation, grid/time/interface-thickness convergence. |
| 5 — Saturated subtractive projection | Pigment/carrier and optical-depth monotonicity | `PROJECT HYPOTHESIS` Primarily static projection evidence may weakly distinguish momentum families. | Run pigment-carrier transport and cross-interface leakage before optics; score linear transmittance separately from tone mapping/bloom. |

### Existing ten canonical scenes

| Scene | Keep, revise, or add | Reviewer challenge |
|---|---|---|
| Multiscale droplets | Keep; revise | Does the initialized distribution survive resolution change and resolved/dispersed conversion without retuning? |
| Coalescence | Keep; revise | Is coalescence native, prescribed, or numerically induced, and does neck timing converge? |
| Immiscible contact | Keep | Do phase bounds, pairwise leakage, slip, and reduction behavior remain stable? |
| Void displacement | Keep; revise | Is the inclusion gas, passive void, or clear liquid, and which volume/optical laws follow? |
| Plate press/release | Keep; expand | Add pull, non-contact-to-contact transition, boundary-flux accounting, forcing reversal, and gap-continuity residual. |
| Interface stretching | Keep; expand | Add forcing cessation/reversal and width-band material accounting. |
| Carrier-bound pigment | Keep | Add carrier removal, phase absence, and cross-interface scalar conservation. |
| Subtractive overlap | Keep as optical control | Treat as weak momentum discrimination; isolate the optical evaluator from simulation scoring. |
| Clear refraction | Keep as optical control | Treat as weak momentum discrimination until deformation/recovery traces show otherwise. |
| Stable rest | Keep; strengthen | Measure equilibrium parasitic velocity/flux, interface drift, phase drift, pressure residual, and resolution dependence. |

`PROJECT HYPOTHESIS` Press/release/pull, forcing cessation/reversal, interface
stretching, N-to-M reduction consistency, and equilibrium parasitic-velocity tests are
likely more discriminating among momentum/interface models than static refraction or
projection scenes. Reviewers should reject or revise this hypothesis.

### Common state, tuning, optics, and rubric

| Protocol element | Current proposal | Required criticism |
|---|---|---|
| Common semantic state | Every candidate exports material, thickness/fraction, interfaces, pigment, gap/occupancy/void, normals, dispersed state, and optics. | Does occupancy make any field non-neutral? Permit candidate-native internal state and explicit “not representable” outputs rather than forcing incompatible physics into one representation. |
| Equal tuning | Five focused engineer-days, one global set, at most one preset per card. | Is this meaningful across local thin-film passes, coupled nonlinear phase/pressure work, and a projection solver? Define how setup, shared harness work, failed runs, and variant work are counted. |
| Common optical evaluator | Frozen absorption, menisci, refraction, focusing, clear diagnostics, HDR/tone map/bloom. | Can it consume each model without inventing surfaces? Freeze it only after occupancy review; score raw and linear outputs separately from presentation. |
| 100-point rubric | Eight weighted categories totaling 100; missing evidence marked `NE`. | Are weights independent, are anchors predeclared, and can optical/morphology scores double-count the same cue? Weighted total must remain evidence, not automatic selection. |
| One named GPU | Hardware provenance and resident-state intent are common. | Equal frame rate is not equal numerical fidelity. Require per-candidate stable-step, iteration, pass, allocation, and traffic evidence without extrapolating unrelated hardware. |

## Candidate-neutral evidence contract

`PRODUCT REQUIREMENT` Every candidate may keep the native internal state demanded by
its formulation. Fairness means common initial physical meaning, commands, observation
windows, and exported diagnostics—not forcing Darcy flux, thin-film mobility, and 2D
momentum into one internal representation.

Every scored run should emit candidate-neutral traces, with “not applicable” justified
rather than replaced by a favorable zero:

- phase/material amount globally, by material, and by boundary/source contribution;
- pigment amount by carrier and cross-carrier leakage;
- phase bounds, thickness bounds, and all clamp/correction events;
- N-to-M reduction consistency and fictitious-phase magnitude;
- gap, occupied thickness, void, `Σh_i + v - b`, local gap-continuity residual, and
  integrated boundary flux;
- divergence where the formulation has a divergence constraint, with the exact constraint
  named for variable gap;
- interface area/perimeter, curvature statistics, diffuse width, component counts, and
  resolved/dispersed volume by size band;
- rest drift, kinetic energy or flux norm, equilibrium parasitic velocity/flux, and
  pressure/chemical-potential or native residual;
- grid, time-step, and interface-thickness dependence, each varied and reported rather
  than collapsed into a universal cells-per-interface assertion;
- native solver iterations, residual histories, pass count, stable substeps, and all
  manual interventions; and
- GPU-resident memory inventory by field/format, measured peak allocation where
  available, estimated and measured memory traffic kept separate, timestamps, adapter,
  backend, driver, OS, toolchain, commit, and dirty status.

`OPEN DECISION` Interface cells, iteration counts, bandwidth, memory use, and performance
remain source- and implementation-specific. No result from mobile, CPU, or unrelated GPU
hardware may be extrapolated into a project benchmark. The existing analytic preview is
neither a solver nor a benchmark.

## Specialist questions — preserve numbering in the response

### 1. Which occupancy decisions must precede solver selection?

Which of O1, O2, or O3 is coherent with the intended apparatus? Which choices about air,
plate contact, vertical ordering, and moving-gap continuity must be fixed before selecting
a solver, and which can responsibly remain abstract?

**Why this matters:** The same words—height, void, interface, and normal—name different
physical quantities in the three models.

**Different answers would change:** The common apparatus, `ThinLayerOpticalState`,
candidate eligibility, press/pull traces, and optical evaluator.

### 2. What apparatus evidence is missing?

What measurements or diagrams of plate separation, fill amount, boundary openness,
wetting, pressure actuation, and air entry are necessary to reject one or more occupancy
models?

**Why this matters:** Stills cannot establish apparatus or cause.

**Different answers would change:** The temporal evidence plan and whether a fair bake-off
can be designed now.

### 3. Where does Candidate A stop being the published thin-film regime?

Which N-phase, upper-plate, contact, or squeeze-flow extensions preserve a defensible
lubrication/free-surface model, and which would constitute a new solver?

**Why this matters:** Published mass, energy, positivity, and performance results cannot be
silently inherited by new equations.

**Different answers would change:** Candidate A's minimum prototype, tuning allowance,
and admissible claims.

### 4. What Candidate B closure is scientifically fair?

Should Darcy, Brinkman, and any inertial closure be predeclared variants of Candidate B or
separate candidates? Which terms are required by the target regime?

**Why this matters:** Brinkman adds in-plane viscous stress, not automatic expressive
inertia; unlimited variants would give Candidate B extra scope.

**Different answers would change:** Candidate count, implementation budget, diagnostics,
and the interpretation of motion failures.

### 5. Can Candidate C couple auxiliary height/gap honestly?

What discrete continuity and work/energy relationship would make planar momentum,
material amount, occupied thickness, void, and local plate motion one coherent model?

**Why this matters:** A detached height texture could make plate motion a cosmetic warp
while lateral phases remain conservative.

**Different answers would change:** Candidate C's eligibility or would narrow the product
to a flat 2D visual target.

### 6. Which N-phase representation should be tested?

Which conservative formulation can preserve N material volumes, bounds, symmetry, and
reduction consistency on a uniform GPU grid without prejudging the momentum solver?

**Why this matters:** Multiphase identity is a P0 requirement and RGB pigment is not a
substitute.

**Different answers would change:** Phase state, pairwise interfaces, absence tests, field
count, and GPU memory.

### 7. How must mass and momentum transport be made consistent?

For each candidate, which flux must transport density, phase amount, momentum or flux,
and pigment when properties differ strongly?

**Why this matters:** Individually conservative equations can still exchange inconsistent
mass and momentum at interfaces.

**Different answers would change:** Discretization requirements, conservation traces, and
whether property-contrast scenes are admissible.

### 8. How should surface tension be discretized and tested?

Which force or energy formulation is compatible with each candidate, and which static
drop, multi-drop, and dynamic capillary tests should bound parasitic currents?

**Why this matters:** Interface force imbalance can look like desired motion or destroy a
rest scene.

**Different answers would change:** Candidate-specific fields, equilibrium thresholds,
time steps, and scene scoring.

### 9. What wetting and contact-angle semantics are essential?

Do both plates need material-specific contact angles, contact-line dynamics, hysteresis,
or adhesion? How should N-phase boundary conditions reduce when phases are absent?

**Why this matters:** Wall behavior may control rims, displacement, and equilibrium as much
as bulk equations.

**Different answers would change:** Boundary state, target cards, material presets, and
reduction tests.

### 10. How should variable-gap continuity be closed?

For press, release, and pull, what boundary flux, compressibility, cavitation, air entry,
or adhesion assumptions are permissible in a local actuator trace?

**Why this matters:** A changing sealed gap cannot be reconciled by visual displacement
alone.

**Different answers would change:** Apparatus boundaries, conserved quantities, commands,
and Candidate B/C divergence constraints.

### 11. Which normals and curvatures may optics consume?

For each occupancy model, identify legitimate plate, free-surface, material-interface,
and material-void normals and the approximation used to derive them.

**Why this matters:** An “effective normal” can conceal geometry a candidate does not
represent.

**Different answers would change:** `ThinLayerOpticalState`, meniscus/refraction stages,
and which optical scenes are comparable.

### 12. Is void a geometric remainder or a simulated phase?

What pressure, conservation, surface tension, wetting, refractive index, and boundary
behavior follows from each choice?

**Why this matters:** Partial occupancy otherwise has inconsistent meanings in simulation
and optics.

**Different answers would change:** Phase count, N-to-M tests, pull behavior, optical paths,
and candidate cost.

### 13. Where is the resolved/dispersed boundary?

What observable, conservative criterion should move droplets or inclusions between
resolved fields and population statistics, and what hysteresis prevents representation
chatter?

**Why this matters:** The visual corpus spans several size decades that may not all be
grid-resolved.

**Different answers would change:** State semantics, conversion tests, grid requirements,
and multiscale scoring.

### 14. What convergence evidence is minimally responsible?

Which grid, time-step, interface-thickness, solver-tolerance, and domain/boundary studies
are required per scene, and what quantities should converge?

**Why this matters:** A fixed cells-per-interface rule or iteration count is not universal.

**Different answers would change:** Run count, thresholds, evidence completeness, and the
five-day allowance.

### 15. Does candidate-neutral fairness permit native state?

Which inputs and outputs must share semantics, and which pressure, flux, energy,
interface, or occupancy fields should remain formulation-native?

**Why this matters:** Forcing incompatible physics into one representation can advantage
the model the representation resembles.

**Different answers would change:** Adapter boundaries, diagnostics, common file formats,
and treatment of `not applicable` evidence.

### 16. Which cards and scenes actually discriminate momentum models?

Are static refraction and subtractive projection weak discriminators? Should press/pull,
cessation/reversal, stretching, reduction consistency, and equilibrium parasitic velocity
carry separate mandatory evidence?

**Why this matters:** Shared optics and prepared morphology can mask differences in
transport and stability.

**Different answers would change:** Scene suite, rubric weights, blinding, and scoring
windows.

### 17. Are the tuning allowance, thresholds, and GPU evidence fair?

Is five engineer-days meaningful for all three candidates? Which conservation, bound,
residual, stability, and perceptual thresholds must be frozen, and which iteration/memory
measurements are required without implying a performance prediction?

**Why this matters:** Unequal maturity and source-specific solver work can masquerade as a
physical ranking.

**Different answers would change:** Schedule, stopping rules, `NE` handling, provenance,
and whether a second research round is needed.

### 18. What is the smallest responsible post-bake-off milestone?

If the review and bake-off reveal a coherent candidate, what evidence is still required
before an ADR or production work? If they do not, what narrower apparatus or visual target
should be tested next?

**Why this matters:** A bake-off result is comparative research evidence, not production
approval.

**Different answers would change:** Roadmap revision, ADR timing, implementation freeze,
and the next external review boundary.

## Primary-source ledger

`PUBLISHED RESULT` The supported-claim column is intentionally narrow. “Unsupported
extrapolation” records what this project must not infer from the source.

| Citation | Model regime | Supported claim | Unsupported extrapolation | Publication status | Project contradiction or tension exposed |
|---|---|---|---|---|---|
| O. Vantzos, S. Raz, and M. Ben-Chen, [Real-time Viscous Thin Films](https://doi.org/10.1145/3272127.3275086), ACM TOG 37(6), 2018 | Viscous free-surface thin film; gradient-flow/local GPU discretization | The named scheme reports mass preservation, controlled discrete energy, nonnegative height, and real-time interaction on reported hardware. | N immiscible phases, upper-plate squeeze flow, locally variable gap, or performance on project hardware | Peer-reviewed journal article | Candidate A's native result is narrower than the filled/variable-gap apparatus. |
| Z. Herson, A. Paris, and É. Michel, [Dripping Thin Films for Real-time Digital Painting](https://eliemichel.github.io/dripping-thin-films/), 2026 | Height-field thin-film watercolor and pigment transport | Project/paper page reports a reparameterized thin-film model, dripping controls, and pigment advection/diffusion/mixing. | Confined N-phase emulsion, air displacement, upper plate, or projection optics | Computer Graphics Forum / Eurographics 2026 project and paper page | Artistic thin-film control is relevant but does not resolve occupancy or multiphase identity. |
| X. Feng and S. Wise, [Analysis of a Darcy–Cahn–Hilliard Diffuse Interface Model for the Hele–Shaw Flow](https://doi.org/10.1137/110827119), 2012 | Two-phase Darcy–Cahn–Hilliard; implicit finite elements | The named fully discrete scheme has a mass-conservation law and discrete energy law, and the paper analyzes solvability/convergence. | GPU suitability, N phases, moving/local gap, or interactive performance | Peer-reviewed SIAM Journal on Numerical Analysis article | Strong scheme-specific guarantees do not select Candidate B's project discretization. |
| L. Dedè, H. Garcke, and K. F. Lam, [A Hele–Shaw–Cahn–Hilliard Model for Incompressible Two-Phase Flows with Different Densities](https://arxiv.org/abs/1701.05070), 2017 | Diffuse-interface two-phase Hele–Shaw with unequal density | Derives the named model, recovers classical Hele–Shaw in a sharp-interface limit, establishes weak-solution results, and presents bubble/fingering computations. | N-phase reduction consistency, moving gap, wetting on two plates, or GPU performance | Preprint with related peer-reviewed Interfaces and Free Boundaries DOI listed on arXiv | Density contrast support remains two-phase and does not close the project apparatus. |
| M. Nagel and F. Gallaire, [A New Prediction of Wavelength Selection in Radial Viscous Fingering Involving Normal and Tangential Stresses](https://doi.org/10.1063/1.4849495), 2013 | Radial two-fluid Hele–Shaw linear stability with Brinkman depth averaging | Brinkman adds in-plane viscous stresses absent from Darcy and changes the predicted fingering dispersion relation. | Convective inertia, arbitrary N-phase flow, local gap actuation, or automatically wider artistic motion | Peer-reviewed Physics of Fluids article | The project must not use “Brinkman” as shorthand for expressive inertia. |
| A. B. Thompson, A. Juel, and A. L. Hazel, [Multiple Finger Propagation Modes in Hele–Shaw Channels of Variable Depth](https://doi.org/10.1017/jfm.2014.100), 2014 | Air finger in a fixed spatially varying-depth channel; depth-averaged model | Variable depth changes mobility and transverse-curvature pressure jump; the model reproduces reported steady and oscillatory modes. | Time-varying local plate press, N liquids, crowded emulsion, or GPU performance | Peer-reviewed open-access Journal of Fluid Mechanics article | Fixed variable geometry supports gap relevance but not the proposed actuator semantics. |
| Z. Zheng, H. Kim, and H. A. Stone, [Controlling Viscous Fingering Using Time-Dependent Strategies](https://doi.org/10.1103/PhysRevLett.115.174501), 2015 | Radial two-immiscible-fluid lifting Hele–Shaw experiment and linear theory | Time-dependent global gap thickness can suppress or control fingering in the reported regime, with experiment/theory comparison. | Arbitrary local press/pull, N-phase state, nonlinear crowded morphology, or optical coupling | Peer-reviewed Physical Review Letters article | Global lifting evidence does not by itself validate localized actuator traces. |
| S. Mirjalili and A. Mani, [Consistent, Energy-Conserving Momentum Transport for Simulations of Two-Phase Flows Using the Phase Field Equations](https://doi.org/10.1016/j.jcp.2020.109918), 2021 | Incompressible two-phase conservative phase field with consistent momentum flux | The named discretization conserves mass, momentum, and kinetic energy under stated force conditions and improves robustness for tested property contrasts. | N-phase behavior, gap coupling, or transfer of guarantees to another grid/discretization | Peer-reviewed Journal of Computational Physics article | Candidate C's lateral credibility does not prove auxiliary-volume coherence. |
| S. Mirjalili, M. A. Khanwale, and A. Mani, [Assessment of an Energy-Based Surface Tension Model](https://doi.org/10.1016/j.jcp.2022.111795), 2023 | Two-phase second-order phase-field methods and canonical capillary tests | The tested energy-based force shows lower spurious currents and better convergence than the compared CSF variants in the paper. | Universal superiority, N-phase equilibrium, Hele–Shaw coupling, or a fixed interface-cell requirement | Peer-reviewed Journal of Computational Physics article | Surface-tension choice and parasitic-current evidence must remain formulation-specific. |
| S. Mirjalili and A. Mani, [A Conservative Second Order Phase Field Model for Simulation of N-Phase Flows](https://doi.org/10.1016/j.jcp.2023.112657), 2024 | Conservative symmetric N-phase second-order phase field | The formulation reports volume conservation and reduction consistency, avoiding fictitious absent phases in the stated model. | Moving-gap continuity, two-plate wetting, dispersed conversion, or real-time GPU cost | Peer-reviewed Journal of Computational Physics article | N-phase feasibility does not make one momentum/occupancy model neutral or cheap. |
| S. Dong, [Wall-Bounded Multiphase Flows of N Immiscible Incompressible Fluids: Consistency and Contact-Angle Boundary Condition](https://doi.org/10.1016/j.jcp.2017.02.048), 2017 | Wall-bounded N-phase diffuse-interface flow with pairwise surface tensions | Proposes a reduction-consistent N-to-M contact-angle boundary condition and evaluates wall-bounded multiphase examples. | Automatic compatibility with second-order phase fields, two moving plates, gap averaging, or project GPU implementation | Peer-reviewed Journal of Computational Physics article | Bulk and boundary reduction consistency must be reviewed together, not assembled by citation alone. |

## Public reviewer expertise map

`OPEN DECISION` This is a non-ranked shortlist based only on public professional pages.
Listing does not imply availability, endorsement, willingness, lack of conflicts, or
independence. Do not contact anyone from this document without separate authorization,
and do not reproduce private contact details.

| Review family | Public professional page | Publicly relevant expertise | Proposed review focus |
|---|---|---|---|
| Apparatus / experimental thin-gap | [Anne Juel — University of Manchester](https://research.manchester.ac.uk/en/persons/anne.juel) | Fluid dynamics and soft matter; controlled laboratory experiments with theoretical modelling; free surfaces, interfaces, bubbles, and Hele–Shaw work | Occupancy, apparatus, variable depth, wetting, air/void, press/pull, and discriminating experiments |
| Apparatus / experimental thin-gap | [Howard Stone — Princeton](https://mae.princeton.edu/people/howard-stone) | Experiments, theory, and simulation in fluid dynamics, microfluidics, and multiphase flows | Lifting/pressure apparatus, multiphase transport, wetting, and experimental controls |
| Numerical interface | [Shahab Mirjalili — KTH](https://www.kth.se/profile/msey/) | Predictive methods for interfacial multiphase flows, physically consistent modelling, robust numerics, and high-performance computing | Conservative momentum/phase transport, surface tension, N-phase reduction, convergence, and GPU evidence |
| Numerical interface | [Suchuan Dong — Purdue](https://www.math.purdue.edu/people/profile/sdong.html) | High-order methods, multiphase flows, contact-line dynamics, interfacial phenomena, and high-performance computing | N-phase reduction consistency, contact angles, property contrasts, and wall-bounded validation |
| Real-time graphics context | [Mirela Ben-Chen — Technion](https://mirela.net.technion.ac.il/) | Geometry processing, numerical methods, animation, and fluid simulation on surfaces; coauthor of the cited real-time thin-film work | Published thin-film boundary, real-time graphics approximations, and overextension of Candidate A claims |

`PROJECT HYPOTHESIS` A responsible first review uses two reviewers from different
institutions and method families: one apparatus/physics reviewer and one
numerical-interface reviewer. A graphics-context review may supplement but should not
replace either. Each reviewer must disclose methodological conflicts and any relationship
to cited candidates or project participants before the project describes the reviews as
independent.

## Material-handling and readiness boundary

- Send the canonical Markdown documents and this packet; do not send, attach, embed, or
  link the local JPEG files.
- Refer to stills only by VR-ID and filename. Availability of a source URL is not reuse
  permission.
- Ask reviewers to cite evidence and identify uncertainty; do not ask for endorsement.
- Retain the implementation freeze while blocking ambiguities remain.
- “Ready for two independent reviews” means ready for criticism by two disclosed,
  methodologically distinct specialists. It does not mean ready for solver selection,
  an ADR, production solver work, or a benchmark claim.

`OPEN DECISION` The packet may be called **coherent enough to design the bake-off** only
after both reviews resolve or explicitly bound occupancy, state-contract, candidate, and
fairness concerns. A review may instead conclude **revise before bake-off** or **blocking
ambiguity prevents a fair bake-off**.
