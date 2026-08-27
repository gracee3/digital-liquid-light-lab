# Visual Direction: Compressed Multiphase Light

**Status:** Closed Saturated Thin-Gap Cell selected; no solver selected
**Evidence base:** Still-image references VR-001 through VR-014 in the [visual reference manifest](research/visual-reference-manifest.md)
**Implementation effect:** None. Names and fields in this document are planning semantics, not Rust APIs, shader interfaces, or committed storage layouts.

## Direction

The first serious visual target is a **compressed two-liquid emulsion seen through
light**: exactly two immiscible physical liquid phases fill a shallow, spatially variable
gap and form rounded domains, crowded interfaces, stretched filaments, clear-liquid
inclusions, and optically legible path variation. Phase 0 may be transparent and may
carry pigment, but it is occupied liquid rather than empty space. Multiple visible
colors may be pigments within the two carriers and do not imply additional physical
phases. The image must read as light passing through material rather than colored
emission painted over a generic flow field.

This direction follows the apparatus decision in [ADR 0006](adr/0006-closed-saturated-thin-gap-cell.md)
without selecting a solver family. “Multiphase” in historical cluster names describes
the reference vocabulary; the first backend is exactly two-phase. The stills establish
morphology, composition, and optical cues only. They do not establish ingredients,
forces, time evolution, numerical equations, or performance.

Reference images are named only by stable ID and filename. They are not embedded or linked from the repository because redistribution permission has not been established.

## Six visual clusters

### Cellular Emulsion

- **Primary references:** VR-001 (`02a60a9ae61f2376eaab91b7639ecba8.jpg`), VR-005 (`2d259077b745c09819cba9ff44e5b808.jpg`), VR-009 (`9c5569a247dfd8cb23bf4573c89f340c.jpg`), VR-010 (`a6b3d403095366b7062f3dbf521d5886.jpg`)
- **Secondary references:** VR-002, VR-003, VR-004, VR-006, VR-011, VR-012, VR-013, VR-014
- **Observable traits:** rounded and deformed domains across several size decades; small domains packed along larger boundaries; crisp material identity despite crowding; local sheets and clear-liquid regions; perimeter detail that remains materially coherent.
- **Anti-goals:** a single dye field; uniformly sized procedural circles; unconstrained noise; smoke-like diffusion; empty-looking highlights without represented clear-liquid displacement; loss of phase identity at contact.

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
- **Observable traits:** annular boundaries; radial organization; populations accumulated along circular rims; central clear-liquid or optically dark regions; large-scale displacement coexisting with fine interfacial structure.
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

Composition should contain a small number of dominant forms, a middle population that
structures their boundaries, and fine inclusions or filaments that supply local detail.
The first bake-off credits only grid-resolved material state. Reference detail below a
meaningful interface/grid scale is a reserved future target, not a population statistic
or decorative noise octave in the first backend.

### Immiscible interfaces

Every resolved boundary identifies which materials meet. Boundaries may round, stretch, join with the same phase, or resist incompatible phases, but they must not dissolve merely to create color variation. Interface thickness is a numerical/representation decision still to be made; the visual requirement is persistent, controllable identity.

### Compressed depth

The world is a shallow, saturated cell, not a flat canvas. Every column is completely
occupied by the two liquids, so `q_0 + q_1 = b`. There is no unfilled height, gas, or
free surface. Prescribed top-plate deformation changes local path amounts and drives
redistribution only when the integrated gap volume stays constant. Optical depth,
displacement, and pressure response must share this meaning even when the chosen model
is deliberately approximate.

### Menisci

Liquid-liquid interface curvature, material contrast, and per-phase path amounts may
support localized rim shape, lensing, and edge-darkening or brightening. The first
backend's meniscus-like treatment is an explicitly artistic real-time optical closure;
it is neither a free-surface simulation nor a constant outline or bloom mask.

### Transmissive and subtractive color

Color accumulates along optical paths. Increasing compatible pigment concentration or path length should reduce transmitted light predictably, and overlapping absorbers should be able to darken rather than add brightness. Display mapping may shape the final look but must not invert the underlying optical-depth relationship.

### Material-looking filaments

Thin strands remain attributable to a material and carrier. Their width, breakup, relaxation, optical depth, and boundary behavior should remain mutually consistent. A strand must not exist only as a warped color texture after its represented material has vanished.

## Required future temporal behavior

The following are **product requirements to test**, not facts observed in the still references:

- Same-phase domains approach, form a neck, and coalesce without explosive currents or unexplained material loss.
- Immiscible domains maintain distinct identities while deforming and sliding at shared interfaces.
- A volume-neutral plate deformation presses locally, lifts elsewhere, redistributes
  the two liquids, and settles after the prescribed deformation is removed.
- Stretching grows interface length and creates carrier-consistent filaments; relaxation and breakup vary with declared material behavior.
- Clear Phase 0 inclusions conserve represented liquid while deforming and continue to
  displace Phase 1 and the optical background coherently.
- Once forcing is removed, a prepared stable scene remains at rest within declared tolerances rather than boiling, drifting, or shrinking.
- Performer actions have legible onset, momentum/viscous lag, and release behavior across the useful control range.

These requirements need a licensed temporal corpus or direct artist/expert observation before their pacing, timing, and characteristic sequences can be considered evidence-based.

## P0 identity and apparatus requirements

### P0: Multiphase identity

The first simulation-to-optics boundary identifies exactly two physical liquid phases,
their conservative areal amounts, their interface, and every pigment carrier. A final
RGB field is insufficient. Different pigments may share a carrier, and transparent
Phase 0 still occupies volume and alters light. N-phase generalization remains an
architectural goal outside the first bake-off.

### P0: Spatial plate gap

The apparatus represents a positive spatial separation `b(x,y,t)` between bottom and
top plates. The entire gap is occupied, the perimeter has no through-flow, and every
permitted history satisfies `integral_Omega b dA = constant`. A local press is paired
with lift elsewhere. Uniform global expansion/contraction, unpaired pull, reservoir
exchange, and gas creation are not first-backend actions. A plate action must change
the prescribed apparatus state that drives conservative redistribution; it cannot be
only a rendered warp.

Conceptual command names for planning and trace design are:

- `SetGravityVector`
- `ApplyImpulse`
- `ApplyAngularImpulse`
- `SetVolumeNeutralGapDeformation`
- `ExchangeMaterial`
- `InjectPigment`
- `ShearRegion`

These are semantic labels for candidate input traces. `ExchangeMaterial` replaces one
phase amount with the other without changing `b`; `InjectPigment` changes bounded
carrier concentration without changing liquid volume. The labels do not add commands
to the application or prescribe a Rust enum, serialization schema, event path, or
projection algorithm. Unconstrained `PullPlateRegion`, reservoir injection, gas
creation, and arbitrary global gap commands are deferred.

## Proposed `ThinLayerOpticalState` semantics

The renderer should consume a narrow representation produced by `SimulationBackend`;
it must not consume input events or mutate simulation. Evolving fields remain GPU-
resident except for an explicitly justified diagnostic or export. For the first
backend, the planning semantics are:

- **Stable Phase 0 and Phase 1 identities:** two physical liquids, independent of
  displayed color.
- **Per-phase path amounts:** `q_0` and `q_1`, derived from conservative state and
  satisfying `q_0 + q_1 = b`.
- **Prescribed gap and plate geometry:** `b` and plate normals with their geometric
  basis identified.
- **Resolved liquid-liquid interface:** in-plane normal and curvature, or an explicit
  not-resolved/not-representable status where the native phase method cannot support a
  requested diagnostic.
- **Carrier-bound pigment/species:** bounded concentrations and amounts assigned to
  Phase 0 or Phase 1 and transported consistently with that phase.
- **Per-phase optics:** absorption/transmission and refractive parameters with
  provenance, applied to physical liquid path amounts.
- **Explicit absences:** no free liquid-air surface normal, gas path, vertical order,
  dispersed population, or sub-grid inclusion geometry.

The storage representation is deliberately undecided. Textures versus buffers, field
packing, precision, interface encoding, and resolution belong to later work. The
semantics above are comparison requirements, not an implemented type or GPU layout.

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

This document applies the selected apparatus to the visual thesis and comparison
semantics. It does not select Candidate H or M, a phase formulation, GPU layout,
numerical resolution, or production backend. Selection requires the revised common
protocol in the [solver bake-off brief](research/solver-bakeoff-brief.md), mandatory
numerical gates, specialist criticism, performer evidence, and measured prototype
evidence with named hardware/software provenance.
