# Visual Direction: Compressed Multiphase Light

**Status:** Product-direction proposal; no solver selected
**Evidence base:** Still-image references VR-001 through VR-014 in the [visual reference manifest](research/visual-reference-manifest.md)
**Implementation effect:** None. Names and fields in this document are planning semantics, not Rust APIs, shader interfaces, or committed storage layouts.

## Direction

The first serious visual target is a **compressed multiphase emulsion seen through light**: multiple material identities confined within a shallow, spatially variable gap, forming rounded domains, crowded interfaces, stretched filaments, displaced voids, and optically legible thickness. The image must read as light passing through material rather than colored emission painted over a generic flow field.

This direction narrows the product without selecting a solver family. The stills establish morphology, composition, and optical cues only. They do not establish ingredients, forces, time evolution, numerical equations, or performance.

Reference images are named only by stable ID and filename. They are not embedded or linked from the repository because redistribution permission has not been established.

## Six visual clusters

### Cellular Emulsion

- **Primary references:** VR-001 (`02a60a9ae61f2376eaab91b7639ecba8.jpg`), VR-005 (`2d259077b745c09819cba9ff44e5b808.jpg`), VR-009 (`9c5569a247dfd8cb23bf4573c89f340c.jpg`), VR-010 (`a6b3d403095366b7062f3dbf521d5886.jpg`)
- **Secondary references:** VR-002, VR-003, VR-004, VR-006, VR-011, VR-012, VR-013, VR-014
- **Observable traits:** rounded and deformed domains across several size decades; small domains packed along larger boundaries; crisp material identity despite crowding; local sheets and void-like regions; perimeter detail that remains materially coherent.
- **Anti-goals:** a single dye field; uniformly sized procedural circles; unconstrained noise; smoke-like diffusion; bubbles drawn as highlights without displaced volume; loss of phase identity at contact.

### Saturated Multiphase Projection

- **Primary references:** VR-002 (`055828aee73300280c4f3961910131f3.jpg`), VR-012 (`fgdsetjrt.jpg`)
- **Secondary references:** VR-004, VR-009, VR-010
- **Observable traits:** high-chroma transmissive color; bright thin regions and dark overlaps; persistent domain and ribbon boundaries under heavy saturation; broad spatial shifts in optical depth; highlights that depend on composition and thickness.
- **Anti-goals:** additive neon emission; hue chosen independently of material state; arbitrary vignette or bloom supplying the structure; clipped overlaps that erase interfaces; duplicate references counted as independent evidence. VR-012 is a derivative of VR-002 and carries no extra evidentiary weight.

### Refractive Orbs

- **Primary references:** VR-003 (`1bb94bcb06b874fa47d3268022d45218.jpg`), VR-006 (`2fe14e08a0f6242ef3ec9bf1c4c59cf8.jpg`)
- **Secondary references:** VR-002, VR-007, VR-008, VR-012, VR-013
- **Observable traits:** clear or translucent inclusions; dark and bright meniscus-like rims; background displacement or magnification through larger forms; nested scales; intact circular forms adjacent to deformed ones.
- **Anti-goals:** alpha-blended circles; constant-width outline sprites; screen-space lens effects disconnected from occupied material; refraction that creates or removes inclusion volume; identical rim response at every thickness.

### Radial Pressure Forms

- **Primary references:** VR-004 (`2806baf50001caf760ba3ea55fc055ca.jpg`), VR-011 (`fdsdfwe222werwe.jpg`), VR-013 (`uKCgU5Z0tqFtBTDE.jpg`)
- **Secondary references:** VR-001, VR-005
- **Observable traits:** annular boundaries; radial organization; populations accumulated along circular rims; central voids or optically dark regions; large-scale displacement coexisting with fine interfacial structure.
- **Anti-goals:** a cosmetic radial warp; a post-process ripple with no gap or volume accounting; motion implied from a still as fact; perfect symmetry imposed on every response; decorative rings detached from material interfaces.

### Stretched Marbling

- **Primary references:** VR-008 (`6383e6fc9cac1bd77c5660a4c57cffdb.jpg`), VR-014 (`wrliqo7SpNnt5wF8.jpg`)
- **Secondary references:** VR-002, VR-003, VR-009, VR-010, VR-012
- **Observable traits:** long nested interfaces; filament widths from broad ribbons to fine material-looking threads; folds and curls; isolated domains surviving beside stretched regions; color carried coherently along the apparent material.
- **Anti-goals:** texture-coordinate distortion masquerading as flow; filaments that do not contain conserved material; unrestricted sharpening; immediate numerical breakup; pigment crossing into an incompatible carrier.

### Optical Fantasy

- **Primary references:** VR-007 (`548fdd950e63234b643f7ab76015d3eb.jpg`)
- **Secondary references:** VR-011
- **Observable traits:** a material scene remains visible beneath large circles, repeated rays, and interference-like bands; optical geometry operates at a different spatial scale from the emulsion.
- **Anti-goals:** requiring the base solver to manufacture rays or interference; using an optical overlay to conceal weak material state; attributing a captured or composited effect to fluid dynamics without evidence; making the layer mandatory for core visual identity.

Optical Fantasy is an optional **optical law or instrument layer**. It may transform light using explicit, inspectable parameters, but it is never a requirement on the base solver and never evidence that a particular physical mechanism exists in the reference material.

## Visual grammar

### Hierarchical scale

Composition should contain a small number of dominant forms, a middle population that structures their boundaries, and fine inclusions or filaments that supply local detail. Size diversity must emerge from represented material state or declared population statistics, not from a decorative noise octave.

### Immiscible interfaces

Every resolved boundary identifies which materials meet. Boundaries may round, stretch, join with the same phase, or resist incompatible phases, but they must not dissolve merely to create color variation. Interface thickness is a numerical/representation decision still to be made; the visual requirement is persistent, controllable identity.

### Compressed depth

The world is a shallow cell, not a flat canvas. A column can be partially occupied, can contain a void or dispersed inclusions, and can change as the top plate moves. Optical depth, displacement, and pressure response must share this gap/occupancy meaning even when the chosen model is deliberately approximate.

### Menisci

Interface curvature and occupied thickness should support localized rim shape, lensing, and edge-darkening or brightening. A meniscus cue is evidence produced by optical state; it is not a constant outline or bloom mask.

### Transmissive and subtractive color

Color accumulates along optical paths. Increasing compatible pigment concentration or path length should reduce transmitted light predictably, and overlapping absorbers should be able to darken rather than add brightness. Display mapping may shape the final look but must not invert the underlying optical-depth relationship.

### Material-looking filaments

Thin strands remain attributable to a material and carrier. Their width, breakup, relaxation, optical depth, and boundary behavior should remain mutually consistent. A strand must not exist only as a warped color texture after its represented material has vanished.

## Required future temporal behavior

The following are **product requirements to test**, not facts observed in the still references:

- Same-phase domains approach, form a neck, and coalesce without explosive currents or unexplained material loss.
- Immiscible domains maintain distinct identities while deforming and sliding at shared interfaces.
- A local plate press reduces gap, displaces occupied volume radially, produces annular accumulation where appropriate, and settles after release.
- Stretching grows interface length and creates carrier-consistent filaments; relaxation and breakup vary with declared material behavior.
- Clear inclusions conserve represented content while deforming and continue to displace the background coherently.
- Once forcing is removed, a prepared stable scene remains at rest within declared tolerances rather than boiling, drifting, or shrinking.
- Performer actions have legible onset, momentum/viscous lag, and release behavior across the useful control range.

These requirements need a licensed temporal corpus or direct artist/expert observation before their pacing, timing, and characteristic sequences can be considered evidence-based.

## P0 identity and apparatus requirements

### P0: Multiphase identity

The simulation-to-optics boundary must identify material amount, material interfaces, and pigment carrier. A final RGB field is insufficient. Same-color materials may behave differently; different pigments may share a carrier; clear material may still occupy volume and alter light.

### P0: Spatial plate gap

The apparatus must represent a spatially varying separation between bottom and top plates and distinguish available gap from occupied thickness. A constant-gap prototype is acceptable only if it exercises the same semantics. A plate action must alter the apparatus state that drives displacement; it cannot be only a rendered warp.

Conceptual command names for planning and trace design are:

- `SetGravityVector`
- `PressPlateRegion`
- `ReleasePlateRegion`
- `InjectMaterial`
- `InjectPigmentIntoCarrier`
- `RemoveMaterial`
- `DragProbe`
- `ApplyImpulse`
- `SetOpticalLaw`

These are semantic labels for candidate input traces. They do not add commands to the application or prescribe a Rust enum, serialization schema, or event path.

## Proposed `ThinLayerOpticalState` semantics

The renderer should consume a narrow representation produced by `SimulationBackend`; it must not consume input events or mutate simulation. Evolving fields remain GPU-resident except for an explicitly justified diagnostic or export. The proposed semantic content is:

- **Stable material identities:** an addressable identity for each represented material contribution.
- **Resolved material thicknesses or fractions:** per-material column occupancy sufficient to derive optical path length without collapsing to RGB.
- **Resolved interfaces and curvature:** the pairs of materials that meet, plus a curvature or equivalent local shape cue where representable.
- **Carrier-bound pigment/species:** concentrations attached to compatible carrier material rather than a free global color texture.
- **Gap and occupied thickness:** spatial plate separation, total material occupancy, and a derivable void/air remainder with declared consistency rules.
- **Effective normals:** plate, free-surface, or material-interface normals needed by the selected optical approximation, with their meaning identified.
- **Dispersed inclusions:** either resolved inclusion fields or population statistics for sub-grid inclusions, including material identities, size/shape descriptors, and volume contribution.
- **Per-material optics:** absorption/transmission parameters, refractive response, and any declared scattering or emission approximation with provenance.

The storage representation is deliberately undecided. Textures versus buffers, field packing, precision, interface encoding, number of simultaneously resolved phases, and resolved-versus-statistical thresholds belong to the bake-off and later ADR review. The semantics above are comparison requirements, not an implemented type.

## Optical evaluation order

Candidate scenes should use the same optical evaluator and add complexity in this order:

1. **Absorption/transmission:** establish monotonic optical depth per material and carrier-bound pigment.
2. **Menisci:** derive localized rim response from declared interface/thickness semantics.
3. **Refraction/displacement:** displace a known background through clear and translucent material.
4. **Curvature focusing:** add a bounded caustic-like or focusing approximation and expose it independently.
5. **Clear-liquid diagnostics:** isolate path length, normals, interface identity, and displacement without pigment hiding errors.
6. **HDR, tone mapping, and bloom:** map the optical result to the display only after material-space behavior is inspectable.

Each stage must be switchable for diagnosis. Tone mapping and bloom may improve presentation but do not count as evidence that absorption, refraction, or focusing passed.

## Decision boundary

This document selects the visual thesis and comparison semantics only. It does not select a solver, phase formulation, GPU layout, numerical resolution, material count, or production architecture. Selection requires the common protocol in the [solver bake-off brief](research/solver-bakeoff-brief.md), external specialist review, and measured prototype evidence with named hardware/software provenance.
