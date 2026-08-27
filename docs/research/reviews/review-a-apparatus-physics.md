# Apparatus/Physics AI Literature Pre-Review

| Metadata field | Disclosure |
|---|---|
| Reviewer | Codex, AI literature pre-review agent |
| Professional role and institution | No professional affiliation; not a member of a laboratory, university, company, or this project team |
| Review date | 2026-08-27 |
| Relevant capability | Literature synthesis, consistency analysis, dimensional analysis, and specification review |
| Expertise outside scope | No licensure or credential as a fluid mechanician, rheologist, numerical analyst, optical scientist, apparatus designer, or liquid-light artist |
| Personal experimental experience | None; no apparatus was built, operated, observed, or measured for this review |
| Materials actually reviewed | [Expert-review packet](../expert-review-packet.md), [response template](../expert-review-response-template.md), [pre-planning dossier](../../../digital-liquid-light-preplanning-dossier.md), [visual direction](../../visual-direction.md), [visual-reference manifest](../visual-reference-manifest.md), [solver bake-off brief](../solver-bakeoff-brief.md), [roadmap](../../roadmap.md), [architecture boundary](../../architecture.md), and [materials/optics boundary](../../materials-and-optics.md) at baseline `411c4b891eba1344a2e15956e0033335f2782055` |
| Review method | Adversarial consistency review of occupancy, apparatus operations, conservation, candidate eligibility, optical semantics, and bake-off discrimination; bounded primary-literature lookup; no image viewing, numerical experiment, code execution, or hardware test |
| Source use | The packet's sources were retained and narrowly relevant primary literature was added. Claims are limited to each source's geometry, asymptotic regime, experiment, or named discretization. DOI availability is not treated as validation or reuse permission. |
| Methodological commitments | Conservation-first apparatus definition; candidate-native state; explicit topology, wetting, and source closures; no solver advocacy |
| Relationship to candidates or participants | No personal or professional relationship can be claimed by an AI system; no reviewer or project participant was contacted |
| Conflicts | No personal financial or institutional interests; the review was produced in response to project instructions and is not an independently commissioned professional opinion |
| Independence disclosure | Professional independence cannot be claimed. This agent has no professional accountability, laboratory judgment, or ability to verify apparatus facts. |

### Claim legend used in this review

| Label | Meaning |
|---|---|
| `PUBLISHED RESULT — THEORY` | A source-bounded analytical or model result |
| `PUBLISHED RESULT — NUMERICAL PRACTICE` | A source-bounded numerical or experimental result, including a named discretization or apparatus |
| `PROJECT HYPOTHESIS — ARTISTIC APPROXIMATION` | A project inference that could be useful perceptually but is not established by the cited source |
| `OPEN DECISION` | A choice that must remain unresolved until declared evidence exists |
| `VISUAL OBSERVATION` | A fact recorded from the still-image manifest, without a temporal or causal inference |
| `PRODUCT REQUIREMENT` | Desired behavior or evidence, not proof that a candidate supplies it |

## 1. Executive finding

**Readiness conclusion: blocking ambiguity prevents a fair bake-off.** Findings
`APA-001` through `APA-005` block a common apparatus and common command traces. The
central problem is not a missing coefficient: O1, O2, and O3 assign different meanings to
occupied thickness, gas, plate contact, continuity, and optical normals. Until one occupancy
or an explicit set of mode-transition laws is fixed, a shared score would compare unlike
physical problems.

`PUBLISHED RESULT — THEORY` Classical Hele–Shaw displacement establishes
pressure-driven two-phase fingering in a narrow fixed gap for specified viscosity ordering,
capillary conditions, and wetting assumptions; it does not establish a sealed, rigid,
locally pressed or pulled N-material cell ([Saffman and Taylor
1958](https://doi.org/10.1098/rspa.1958.0085); [Park and Homsy
1984](https://doi.org/10.1017/S0022112084000367)).
`PUBLISHED RESULT — THEORY` Moving contact, deposited wall films, drop coalescence,
and elastic-wall reopening each introduce additional regime-specific physics; none supplies
a universal topology law for this apparatus ([Huh and Scriven
1971](https://doi.org/10.1016/0021-9797(71)90188-3); [Bretherton
1961](https://doi.org/10.1017/S0022112061000160); [Eggers, Lister, and Stone
1999](https://doi.org/10.1017/S002211209900662X); [Peng and Lister
2020](https://doi.org/10.1017/jfm.2020.745); [Fontana et al.
2024](https://doi.org/10.1017/jfm.2024.210)).

`PROJECT HYPOTHESIS — ARTISTIC APPROXIMATION` A deliberately nonphysical void or
contact-transition law might still make a coherent instrument if it is explicit,
conservative where it claims conservation, and excluded from physical validation. The
cited displacement, film, contact-line, coalescence, and compliance sources do **not**
establish that such a law is physically predictive or candidate-neutral.

The packet **is suitable to send to an apparatus specialist for adversarial criticism**:
it exposes the alternatives, provenance, and missing evidence without selecting a solver.
It is **not suitable as a frozen bake-off specification**, an implementation approval, a
hardware forecast, a benchmark, or a solver-selection record.

## 2. Blocking issues

### Finding `APA-001`

| Field | Response |
|---|---|
| Finding text | O1, O2, and O3 are not interchangeable descriptions of one apparatus. O3 contains O1-like (`v > 0`, non-contacting free surface) and O2-like (`v = 0`, gap filled) algebraic limits, but those limits cannot coexist physically without explicit vertical order, upper-wall contact, gas-pressure, interface-topology, and contact-transition laws. |
| Disposition | Blocking issue |
| Relevant scope | Occupancy; shared architecture; optics; bake-off |
| Evidence or citation | `PUBLISHED RESULT — THEORY` Free-surface lubrication, fixed-gap two-phase displacement, and elastic-lidded spreading use materially different boundary conditions and balances ([Vantzos, Raz, and Ben-Chen 2018](https://doi.org/10.1145/3272127.3275086); [Park and Homsy 1984](https://doi.org/10.1017/S0022112084000367); [Peng and Lister 2020](https://doi.org/10.1017/jfm.2020.745)). None establishes the project's proposed O3 transition law. |
| Severity | Critical |
| Recommended experiment or analysis | Draw a vertical section and state variables for every admissible column topology; derive conservation and pressure/contact conditions on each side of every O1↔O2 transition; reject any transition with an unnamed interface or source. |
| Decision consequence | Select one primary occupancy, or split the research into declared modes/annexes before common state, commands, or scoring are frozen. |
| Confidence | High — the models have incompatible boundary semantics even before discretization. |
| Remaining uncertainty | A specialist may identify a narrow hybrid asymptotic model, but its admissible regimes and transition conditions are presently absent. |

### Finding `APA-002`

| Field | Response |
|---|---|
| Finding text | Local pulling in a sealed, rigid, gap-filled incompressible cell is undefined unless volume is supplied by a reservoir/open boundary, the wall is compliant, the plate adheres to and lifts liquid, gas enters, cavitation occurs, or an artistic void-creation law is declared. |
| Disposition | Blocking issue |
| Relevant scope | Occupancy; common apparatus; Candidates B and C; bake-off |
| Evidence or citation | `PUBLISHED RESULT — THEORY` A moving gap changes the depth-integrated volume constraint; ordinary fixed-depth incompressibility cannot supply missing volume. Elastic-sheet spreading instead couples pressure to wall deformation and injected volume ([Peng and Lister 2020](https://doi.org/10.1017/jfm.2020.745)). `PUBLISHED RESULT — NUMERICAL PRACTICE` Elastic-channel air-finger reopening includes an injected gas phase and a compliant wall ([Fontana et al. 2024](https://doi.org/10.1017/jfm.2024.210)). Neither source establishes pulling in a sealed rigid cell. |
| Severity | Critical |
| Recommended experiment or analysis | For one local pull trace, close an integral control volume and predeclare exactly one supply mechanism; measure plate-volume change, boundary/source flux, liquid volumes, gas volume/pressure, and any cavitation or artistic-source term. |
| Decision consequence | Remove `pull` from common traces until its mechanism is chosen; then make it occupancy-specific. |
| Confidence | High — the missing volume/source is a direct conservation contradiction. |
| Remaining uncertainty | The intended physical apparatus may actually be open, compliant, prewetted, or adhesive; the current documents do not say. |

### Finding `APA-003`

| Field | Response |
|---|---|
| Finding text | Tilt, press, pull, injection, and removal cannot share reproducible conservation traces until boundary topology, plate law, source terms, and reservoirs are specified. |
| Disposition | Blocking issue |
| Relevant scope | Common apparatus; occupancy; bake-off |
| Evidence or citation | `PUBLISHED RESULT — THEORY` In a free-surface long-wave model, gravity can drive a thickness field, while a filled Hele–Shaw cell responds through pressure-driven relative motion and density/viscosity contrast under its boundary conditions ([Vantzos, Raz, and Ben-Chen 2018](https://doi.org/10.1145/3272127.3275086); [Saffman and Taylor 1958](https://doi.org/10.1098/rspa.1958.0085)). These sources do not establish one adapter that makes all project operations equivalent. |
| Severity | High |
| Recommended experiment or analysis | Write one signed source/boundary ledger per command, including initial/final material, gas, and geometric volume; derive candidate-native forcing only after the physical trace is fixed. |
| Decision consequence | Freeze apparatus semantics before command adapters. A visually similar response is not a shared trace if its source accounting differs. |
| Confidence | High — the canonical commands currently omit necessary boundary/source data. |
| Remaining uncertainty | Some commands may be intentionally artistic, but that classification and its conservation exception are not yet declared. |

### Finding `APA-004`

| Field | Response |
|---|---|
| Finding text | Candidate C cannot claim coherent variable-gap volume or plate coupling while retaining ordinary constant-depth `∇·u = 0`. It needs an explicitly derived depth-integrated continuity law. |
| Disposition | Blocking issue |
| Relevant scope | Candidate C; occupancy O2/O3; bake-off |
| Evidence or citation | `PUBLISHED RESULT — THEORY` Thin-gap models use depth-averaged or depth-integrated flux and couple local thickness to conservation; elastic-sheet lubrication explicitly evolves a variable liquid height ([Peng and Lister 2020](https://doi.org/10.1017/jfm.2020.745)). `PUBLISHED RESULT — NUMERICAL PRACTICE` A conservative phase-field momentum scheme can conserve mass and momentum in its named incompressible two-phase formulation, but does not establish auxiliary gap coupling ([Mirjalili and Mani 2021](https://doi.org/10.1016/j.jcp.2020.109918)). |
| Severity | Critical |
| Recommended experiment or analysis | Derive and discretely close `∂b/∂t + ∇·q = s_V` for filled regions, with `q = b u_bar` if that is the chosen flux; prove that phase and momentum fluxes use the same volume transport; run an integrated press/pull cycle. |
| Decision consequence | Candidate C is eligible for variable-gap scoring only after the depth-integrated law passes; otherwise it remains a constant-depth, non-scored control/challenger. |
| Confidence | High — ordinary `∇·u = 0` is only the constant-depth special case of the proposed filled-cell accounting. |
| Remaining uncertainty | A different, explicitly derived compressible or quasi-3D closure could be proposed; none is present. |

### Finding `APA-005`

| Field | Response |
|---|---|
| Finding text | Coalescence, film rupture, gas creation, and resolved/dispersed conversion require declared topology-changing closures. Numerical interface merging alone cannot supply model-independent physical timing. |
| Disposition | Blocking issue |
| Relevant scope | All candidates; interfaces; occupancy; bake-off |
| Evidence or citation | `PUBLISHED RESULT — THEORY` Early drop coalescence begins from a singular contact geometry and depends on inner/outer viscosity and regime ([Eggers, Lister, and Stone 1999](https://doi.org/10.1017/S002211209900662X)). `PUBLISHED RESULT — THEORY` Confined displacement can deposit wall films in small-capillary-number wetting regimes ([Bretherton 1961](https://doi.org/10.1017/S0022112061000160); [Park and Homsy 1984](https://doi.org/10.1017/S0022112084000367)). These sources do not establish grid-triggered merging, rupture, bubble creation, or population conversion for this cell. |
| Severity | High |
| Recommended experiment or analysis | Separate transport-to-contact from topology change; name the drainage/rupture, merge, gas-entry, and resolved↔dispersed rules; sweep grid, time step, and interface width; report event time and volume correction independently. |
| Decision consequence | Do not score raw coalescence time or bubble creation until the closure is shared or explicitly candidate-specific and declared incomparable. |
| Confidence | High — topology change is currently an unspecified part of the model rather than a measured result. |
| Remaining uncertainty | A specialist may recommend an empirical rupture/film law or a deliberately artistic trigger; either remains a closure with a stated validity range. |

### Occupancy assessment

`OPEN DECISION` A free-surface height and a gap-filling composition may coexist only in
separate domains or modes, or through an explicit contact-transition model. Algebraic
coexistence in O3 is not by itself a physical transition law.

| Review dimension | O1 — free surface, `0 ≤ h ≤ b` | O2 — gap filling, `Σh_i = b` | O3 — hybrid, `Σh_i ≤ b`, `v = b - Σh_i` |
|---|---|---|---|
| Gap versus occupied thickness | `b` is a ceiling; `h` is liquid height. A plate above `h` has no hydrodynamic contact. | Occupied thickness is `b`; phase amounts exhaust the gap. | Material occupancy and gap differ while `v > 0`, then coincide at `v = 0`; the transition law is missing. |
| Upper-plate contact | Requires a named contact, wetting, adhesion, and squeeze onset condition; moving contact needs regularization ([Huh and Scriven 1971](https://doi.org/10.1016/0021-9797(71)90188-3)). | Both plates confine the liquid by definition; wall wetting and any films must be specified ([Park and Homsy 1984](https://doi.org/10.1017/S0022112084000367)). | Contact state is topology-dependent; an algebraic clamp cannot decide wetting, trapped gas, or release. |
| Gas/void identity | `b-h` is headspace only if a gas and its pressure/optics are declared; otherwise it is passive geometry. | No bulk void exists. Gas must be an explicit phase; a clear liquid remains occupied matter. | `v` could be gas, vacuum/cavitation, passive geometric availability, or artistic empty region; these are non-equivalent. |
| Vertical ordering | A top liquid–gas interface is named, but internal material order still needs a stacking/mixing rule. | Depth averaging compresses vertical composition; a top free surface is absent. | Several material/void arrangements share the same totals, so wall contact and optical paths are underdetermined. |
| Optical normals | Height gradient may approximate a top free-surface normal within a long-wave height model ([Vantzos, Raz, and Ben-Chen 2018](https://doi.org/10.1145/3272127.3275086)). | Plate normals and in-plane material-interface normals are distinct; `∇b` is not a free-surface normal. | A material–void normal is valid only if topology identifies that interface; otherwise absence must be exported. |
| Press continuity | No response before plate contact unless an explicit nonphysical remote-control law is declared; after contact, displaced volume needs flux/boundary accounting. | Requires `∂b/∂t + ∇·q = s_V`; sealed rigid compression is impossible for incompressible fill without redistribution/compliance. | Press can consume declared headspace before squeeze flow, but the switchover and trapped-gas pressure need laws. |
| Pull continuity | Can increase headspace without creating liquid if the surface is not adhered to the plate. | Requires the mechanism in `APA-002`. | Can enlarge declared void, detach adhered liquid, draw from a reservoir, or cavitate; one must be selected. |
| Changing-gap conservation | Liquid amount follows a free-surface balance for `h`; `b` matters only at contact. | Conserved areal phase amounts sum to `b`; local gap rate is balanced by flux/source. | Material and, if physical, gas/vacuum accounting must close through contact transitions. |
| Injection | Adds a named material source and may displace gas, liquid, or the free surface depending on boundaries. | Adds volume only with matching outflow, gap/wall change, or compression law. | Must say whether injection consumes `v`, displaces other material, vents gas, or changes pressure. |
| Removal | A named sink lowers `h` or changes material topology; it must not silently delete pigment. | Requires replacement volume, pressure/compliance response, or gap change. | Must say what replaces removed material and how any material–void interface is created. |

The minimum filled-cell statement is

`∂b/∂t + ∇·q = s_V`,

with phase equations whose summed flux and source recover the same equation. This is the
depth-integrated conservation structure used by thin-gap/lubrication reasoning, not a
universal discretization prescription ([Park and Homsy
1984](https://doi.org/10.1017/S0022112084000367); [Peng and Lister
2020](https://doi.org/10.1017/jfm.2020.745)). For O1 before upper-plate contact, the
corresponding liquid balance evolves `h`; plate motion above the surface must not displace
liquid unless a declared `PROJECT HYPOTHESIS — ARTISTIC APPROXIMATION` control law is
used. Those sources do not establish such remote plate forcing.

### Void identity is not a cosmetic choice

| Identity | Required state and consequence |
|---|---|
| Gas | Mass or prescribed pressure/boundary condition, compressibility decision, material interfaces, wetting, and refractive index |
| Vacuum/cavitation | A nucleation/pressure criterion and collapse law; it must not be treated as ordinary injected gas |
| Clear immiscible liquid | Conserved material volume, density/viscosity, pairwise tension, wetting, and optical path; visually clear is not empty |
| Artistic empty region | Explicit nonphysical topology/source law, excluded from physical conservation claims and reported separately |

`PROJECT HYPOTHESIS — ARTISTIC APPROXIMATION` An artistic empty region may be a
useful control abstraction. The gas-finger, cavitation-adjacent, and coalescence literature
cited here does **not** establish its pressure, topology, or conservation behavior.

### Apparatus-operation classification

| Operation | Physically coherent cases | Required trace additions |
|---|---|---|
| Global tilt | Natural forcing for O1 free-surface height. A sealed homogeneous O2 fill needs density contrast, a free boundary, or a reservoir to produce comparable relative motion; classical displacement evidence assumes distinct fluids and forcing ([Saffman and Taylor 1958](https://doi.org/10.1098/rspa.1958.0085)). | Gravity vector, density ratios, boundary pressure/flux, free-surface or reservoir identity, and a tilt-null control |
| Press | Gap kinematics plus redistribution, reservoir flux, or compression/compliance. Elastic-wall results are not rigid-wall evidence ([Peng and Lister 2020](https://doi.org/10.1017/jfm.2020.745)). | `b(x,y,t)`, actuator history, wall law, contact map, boundary/source flux, pressure, and integrated volume |
| Pull | One mechanism in `APA-002`; compliant reopening with injected air is only one mismatched example ([Fontana et al. 2024](https://doi.org/10.1017/jfm.2024.210)). | Mechanism label, gas/liquid supply, adhesion/cavitation law, pressure, and material/void volume |
| Injection/removal | Named source/sink or open boundary. | Per-material and pigment source histories; compensating boundary/gap/gas response |
| Bubble formation | Gas injection, cavitation, exsolution, or declared artistic topology source. | Formation trigger, gas identity/pressure, volume source, and collapse/re-entry rule |
| Coalescence | Transport to contact plus film drainage/rupture or explicit numerical closure; early dynamics are regime-dependent ([Eggers, Lister, and Stone 1999](https://doi.org/10.1017/S002211209900662X)). | Separate contact time, topology-change time, closure, bridge/neck trace, and volume error |
| Dispersed droplets | A declared resolved/population boundary with conservative conversion. | Size/shape observable, hysteresis bands, conversion ledger, and volume by representation |
| Long filaments | Controlled strain, capillary breakup semantics, and convergence evidence; viscous fingering alone does not establish persistent marbling filaments ([Saffman and Taylor 1958](https://doi.org/10.1098/rspa.1958.0085); [Park and Homsy 1984](https://doi.org/10.1017/S0022112084000367)). | Normalized strain/cessation/reversal, filament width and material, breakup events, and grid/time/interface-width sweeps |

## 3. Major concerns

### Finding `APA-006`

| Field | Response |
|---|---|
| Finding text | Candidate B can naturally produce pressure-driven displacement and fingering, but Darcy drag, Brinkman in-plane stress, inertial correction, compliance, and film-deposition closures must remain distinct. Long filaments are credible only in stated aspect-ratio, capillary, viscosity-ratio, gap-gradient, and actuation regimes; expressive vortical motion is not supplied automatically by Brinkman. |
| Disposition | Concern |
| Relevant scope | Candidate B; bake-off |
| Evidence or citation | `PUBLISHED RESULT — THEORY` Classical fingering and its wetting-film correction are regime-bounded ([Saffman and Taylor 1958](https://doi.org/10.1098/rspa.1958.0085); [Park and Homsy 1984](https://doi.org/10.1017/S0022112084000367)). `PUBLISHED RESULT — THEORY` Brinkman depth averaging adds in-plane viscous stress in the named radial stability model, not convective inertia ([Nagel and Gallaire 2013](https://doi.org/10.1063/1.4849495)). `PUBLISHED RESULT — NUMERICAL PRACTICE` Elastic reopening patterns require a compliant wall and gas finger ([Fontana et al. 2024](https://doi.org/10.1017/jfm.2024.210)). None establishes the rigid locally actuated project cell or persistent project filaments. |
| Severity | High |
| Recommended experiment or analysis | Predeclare Darcy, Brinkman, inertial, film, and compliance terms as separate variants; freeze equal stopping rules; sweep the named dimensionless groups; test cessation/reversal and filament convergence. |
| Decision consequence | Candidate B cannot absorb unlimited closures inside one tuning allowance or inherit elastic/fingering morphology as a product claim. |
| Confidence | High — the cited terms arise from different derivations and apparatus assumptions. |
| Remaining uncertainty | A narrowly derived combined closure may be defensible after occupancy and actuation are fixed. |

### Finding `APA-007`

| Field | Response |
|---|---|
| Finding text | Free-surface normals, confined in-plane interfaces, wall-contact normals, vertical ordering, and optical paths cannot be synthesized into one mandatory `ThinLayerOpticalState` representation without candidate-specific absence and validity semantics. |
| Disposition | Concern |
| Relevant scope | Optics; shared architecture; all candidates |
| Evidence or citation | `PUBLISHED RESULT — THEORY` The free surface in a height-field thin film and the meniscus in a gap-filling displacement problem are different interfaces ([Vantzos, Raz, and Ben-Chen 2018](https://doi.org/10.1145/3272127.3275086); [Park and Homsy 1984](https://doi.org/10.1017/S0022112084000367)). Neither source establishes a universal effective normal or compressed vertical ordering for the project. |
| Severity | High |
| Recommended experiment or analysis | Give every exported normal an ordered media pair and validity mask; allow `not representable`; construct optical counterexamples with equal column totals but different vertical order. |
| Decision consequence | Keep the interface semantic and candidate-specific; forbid the renderer from inventing missing free surfaces or topology. |
| Confidence | High — identical scalar totals do not determine interface identity. |
| Remaining uncertainty | A smaller neutral export may exist after occupancy is fixed. |

### Finding `APA-008`

| Field | Response |
|---|---|
| Finding text | Still images do not constrain coalescence rate, breakup, relaxation, press/release response, momentum, control lag, or stable rest. |
| Disposition | Concern |
| Relevant scope | Visual evidence; bake-off |
| Evidence or citation | `VISUAL OBSERVATION` The [manifest](../visual-reference-manifest.md) records morphology and optical cues only, identifies VR-012 as derivative evidence, and leaves temporal cause unknown. The dynamic literature shows that timing depends on regime and apparatus ([Eggers, Lister, and Stone 1999](https://doi.org/10.1017/S002211209900662X); [Fontana et al. 2024](https://doi.org/10.1017/jfm.2024.210)); neither source identifies the mechanisms in these stills. |
| Severity | High |
| Recommended experiment or analysis | Acquire licensed timestamped video or controlled apparatus traces with materials, gap, actions, and calibration recorded. |
| Decision consequence | Score stills only for morphology/optical controls; derive no temporal threshold from them. |
| Confidence | High — a still contains no time history. |
| Remaining uncertainty | Artist testimony may define desired pacing even where physical provenance remains unknown. |

### Finding `APA-009`

| Field | Response |
|---|---|
| Finding text | The scenes lack sufficient nondimensional normalization and initial-condition detail for reproducibility or fair comparison. |
| Disposition | Concern |
| Relevant scope | Bake-off; all candidates |
| Evidence or citation | `PUBLISHED RESULT — THEORY` Hele–Shaw displacement, film deposition, elastic spreading, and coalescence change with aspect ratio, capillary number, viscosity ratio, wall mechanics, or capillary/viscous times ([Park and Homsy 1984](https://doi.org/10.1017/S0022112084000367); [Bretherton 1961](https://doi.org/10.1017/S0022112061000160); [Peng and Lister 2020](https://doi.org/10.1017/jfm.2020.745); [Eggers, Lister, and Stone 1999](https://doi.org/10.1017/S002211209900662X)). These sources do not provide universal project thresholds. |
| Severity | High |
| Recommended experiment or analysis | Freeze domain, units/reference scales, properties, nondimensional groups, boundary/source histories, initial fields, equilibration, seed, grid, time step, and interface thickness; then sweep rather than assert a universal validity cutoff. |
| Decision consequence | No aggregate score until runs share physical meaning and report candidate-native numerical controls. |
| Confidence | High — the current cards omit quantities that define the regimes cited as evidence. |
| Remaining uncertainty | A specialist must choose which groups dominate after the apparatus is selected. |

### Finding `APA-010`

| Field | Response |
|---|---|
| Finding text | Roadmap Stage 1 prejudges Candidate C by committing to a “GPU-resident 2D incompressible slice” while the packet and bake-off claim equal standing and no solver selection. |
| Disposition | Concern |
| Relevant scope | Roadmap; bake-off; shared architecture |
| Evidence or citation | `OPEN DECISION` The [roadmap](../../roadmap.md) commits Stage 1 to velocity advection and pressure projection; the [packet](../expert-review-packet.md) and [bake-off brief](../solver-bakeoff-brief.md) keep A/B/C unselected. This is a project-document contradiction, not a literature result. |
| Severity | High |
| Recommended experiment or analysis | Defer and reframe Stage 1 after occupancy eligibility. Retain a 2D incompressible slice only as a disposable, non-scored control/challenger unless later evidence selects it. |
| Decision consequence | Preserve the roadmap as canonical evidence of the contradiction now; revise it only in a separately authorized decision after review. |
| Confidence | High — the texts are directly inconsistent. |
| Remaining uncertainty | The project may intend Stage 1 only as platform research, but it is currently worded as the next implementation stage. |

### Contradiction ledger

| Contradiction | Technical consequence | Resolution before bake-off | Findings |
|---|---|---|---|
| One “2.5D” apparatus versus O1/O2/O3 | Unlike pressure, volume, interface, and optical meanings can receive one score. | Choose occupancy or split into explicit modes/annexes. | APA-001–APA-004 |
| Common pull versus sealed rigid incompressible fill | The command creates missing volume without a mechanism. | Declare reservoir, compliance, adhesion, gas entry, cavitation, or artistic source. | APA-002, APA-003 |
| Common optical state versus absent surfaces/order | Renderer could manufacture a favorable surface. | Typed interfaces, validity masks, and `not representable`. | APA-007 |
| Still-derived target timing | Static morphology could be mistaken for dynamic evidence. | Licensed temporal or controlled apparatus evidence. | APA-008 |
| Equal-standing bake-off versus roadmap Stage 1 | Candidate C receives implementation precedence. | Defer/reframe Stage 1; use a disposable non-scored control only. | APA-010 |

## 4. Non-blocking concerns

### Finding `APA-011`

| Field | Response |
|---|---|
| Finding text | Static refraction, overlap, and prepared morphology scenes are useful optical controls but weak discriminators of momentum models and risk double-counting appearance. |
| Disposition | Concern |
| Relevant scope | Optics; scene suite; rubric |
| Evidence or citation | `VISUAL OBSERVATION` The [visual direction](../../visual-direction.md) separates static morphology/optics from unknown temporal behavior. `PROJECT HYPOTHESIS — ARTISTIC APPROXIMATION` Raw transport, cessation, reversal, and equilibrium traces should discriminate dynamics better; the cited optical and flow sources do **not** establish a project-specific rubric weight. |
| Severity | Moderate |
| Recommended experiment or analysis | Move refraction and subtractive overlap to non-ranking controls; score raw fields before the optical evaluator; run weight-sensitivity analysis without declaring a winner. |
| Decision consequence | Prevent optical polish from repairing missing conservation or momentum evidence. |
| Confidence | Medium — discrimination depends on future trace design, but the current static confound is clear. |
| Remaining uncertainty | Dynamic deformation of a clear inclusion could become discriminating if its physical geometry is fixed. |

### Finding `APA-012`

| Field | Response |
|---|---|
| Finding text | Wetting, contact-angle hysteresis, slip or diffuse-interface regularization, wall films, and contact-line motion must be explicit rather than hidden numerical behavior. |
| Disposition | Concern |
| Relevant scope | All candidates; walls; interfaces |
| Evidence or citation | `PUBLISHED RESULT — THEORY` No-slip moving-contact-line flow has unbounded stress and dissipation in the classical model, motivating a microscopic or numerical regularization ([Huh and Scriven 1971](https://doi.org/10.1016/0021-9797(71)90188-3)). `PUBLISHED RESULT — THEORY` Wetting films in confined displacement depend on capillary-number and geometry assumptions ([Bretherton 1961](https://doi.org/10.1017/S0022112061000160); [Park and Homsy 1984](https://doi.org/10.1017/S0022112084000367)). These sources do not select the project's regularization or hysteresis law. |
| Severity | Moderate |
| Recommended experiment or analysis | Declare wall material, static/dynamic angles, hysteresis band, slip length or diffuse boundary law, film treatment, and upper/lower-wall differences; sweep each with grid and interface width. |
| Decision consequence | Treat unreported wall behavior and numerical pinning as missing evidence, not emergent validation. |
| Confidence | High — wall/contact behavior is unavoidable in every proposed occupancy. |
| Remaining uncertainty | The minimum adequate wall model depends on the selected apparatus and perceptual tolerances. |

### `ThinLayerOpticalState` coherence audit

| Semantic field | Coherent across occupancy models? | Candidate-specific meaning or absence | Required revision/test | Findings |
|---|---|---|---|---|
| Stable material identities | Yes, semantically | Conserved height, gap share, or phase amount may differ. | Reduction/absence tests and source ledger. | APA-005, APA-009 |
| Resolved thicknesses/fractions | Only after occupancy is named | O1 height, O2 gap share, and O3 material-plus-void are not interchangeable. | Nonnegativity and summed-volume closure. | APA-001, APA-004 |
| Curvature/interfaces | No universal field | Top free surface, material pair, wall contact, and material–void interface require typed identities. | Every curvature names two media and a validity range. | APA-007, APA-012 |
| Carrier-bound pigment | Yes, if amount-bearing | Pigment attaches to represented material, never to passive void. | Injection/removal and cross-carrier leakage test. | APA-003, APA-005 |
| Gap and occupied thickness | No until occupancy is fixed | O1 exports `b,h`; O2 exports `b=Σh_i`; O3 exports `b,Σh_i,v`. | Press/pull local and integrated closure. | APA-001–APA-004 |
| Plate/surface/interface normals | No universal “effective normal” | A backend may lack a free surface or vertical interface. | Ordered media pair, source field, error/validity mask, `not representable`. | APA-007 |
| Resolved/dispersed populations | Semantic boundary only | Native thresholds and statistics may differ. | Conservative two-way conversion with hysteresis and scale sweeps. | APA-005, APA-009 |
| Per-material optics | Yes as declared material data | Optical path and ordering remain occupancy-specific. | Equal-total/different-order counterexamples; linear diagnostic before display mapping. | APA-007, APA-011 |

A candidate-neutral semantic export is possible only as a typed, partial contract. It must
permit `not representable` and preserve candidate-native pressure, flux, energy, phase,
and occupancy fields. Storage, Rust types, precision, GPU packing, production material
count, and conversion thresholds should remain undecided.

## 5. Answers to relevant numbered packet questions

### 1. Which occupancy decisions must precede solver selection?

**Answer:** Fix the primary occupancy (O1, O2, or a fully specified O3), admissible
mode transitions, gas/void identity, vertical order, both-wall contact, and moving-gap
continuity. These choices determine which candidates and normals are meaningful.

**Finding IDs / evidence:** APA-001–APA-004, APA-007. Fixed-gap two-phase displacement
and elastic-lidded spreading do not share boundary conditions ([Park and Homsy
1984](https://doi.org/10.1017/S0022112084000367); [Peng and Lister
2020](https://doi.org/10.1017/jfm.2020.745)). Neither establishes a universal O3.

**What this answer changes:** Freeze no common command adapter or optical state until
occupancy eligibility is established.

### 2. What apparatus evidence is missing?

**Answer:** A dimensioned vertical section; plate separation and actuator history;
rigid/compliant wall law; fill amount; boundary openness and reservoir connections; gas
entry/pressure; wetting, adhesion, and hysteresis; injection/removal plumbing; and direct
timestamped response to tilt, press, release, and pull.

**Finding IDs / evidence:** APA-001–APA-003, APA-008, APA-012. The compliant channel in
Fontana et al. has an elastic upper wall and injected air, a geometry mismatch that must
not be extrapolated to the project ([Fontana et al.
2024](https://doi.org/10.1017/jfm.2024.210)).

**What this answer changes:** The apparatus specialist should first reject or bound
occupancy models, not tune a solver.

### 3. Where does Candidate A stop being the published thin-film regime?

**Answer:** It leaves the cited regime when one free-surface viscous height is extended to
N immiscible materials, upper-plate contact, squeeze/lift coupling, pressure-bearing gas,
or inertial confined filaments. Each is a new closure or formulation, not inherited proof.

**Finding IDs / evidence:** APA-001, APA-003, APA-005, APA-012. The named GPU thin-film
scheme's guarantees are formulation-specific ([Vantzos, Raz, and Ben-Chen
2018](https://doi.org/10.1145/3272127.3275086)); the source does not establish N-phase
upper-wall dynamics.

**What this answer changes:** Candidate A's native O1 prototype and its extensions must
be reported separately; unsupported extensions cannot inherit published guarantees.

### 4. What Candidate B closure is scientifically fair?

**Answer:** Predeclare Darcy as the depth-averaged drag baseline; add Brinkman only as a
named in-plane-viscous-stress variant; add inertia, wall films, compliance, or gas as
separate named closures. If their implementation or tuning scope is material, treat them
as separate variants or a later round rather than an unlimited Candidate B.

**Finding IDs / evidence:** APA-006, APA-009. Brinkman changes radial-fingering stress
balance but does not automatically add convective inertia ([Nagel and Gallaire
2013](https://doi.org/10.1063/1.4849495)); wall-film and elastic-channel results have
additional regime assumptions ([Bretherton
1961](https://doi.org/10.1017/S0022112061000160); [Fontana et al.
2024](https://doi.org/10.1017/jfm.2024.210)).

**What this answer changes:** Freeze terms, variants, labor accounting, and stopping rules
before implementation.

### 5. Can Candidate C couple auxiliary height/gap honestly?

**Answer:** In principle only if material amount, momentum, occupied thickness, void, and
plate work share one derived volume flux. For a filled incompressible depth-average, the
discrete sum must recover `∂b/∂t + ∇·q = s_V`; ordinary `∇·u = 0` is insufficient when
`b` varies.

**Finding IDs / evidence:** APA-004, APA-009. Conservative phase/momentum transport is
credible in the cited two-phase formulation, but auxiliary gap coupling is not part of that
result ([Mirjalili and Mani
2021](https://doi.org/10.1016/j.jcp.2020.109918)).

**What this answer changes:** Without that derivation and test, C is a constant-depth,
non-scored control, not an eligible variable-gap apparatus.

### 6. Which N-phase representation should be tested?

**Answer:** Do not select one here. Test at least one conservative, symmetric,
reduction-consistent formulation with explicit pairwise tensions and compatible
wall-boundary reduction. Require N→M absence tests, bounds, volume, symmetry, and
property-contrast traces.

**Finding IDs / evidence:** APA-005, APA-009, APA-012. A conservative second-order
N-phase formulation reports volume conservation and reduction consistency in its named
model ([Mirjalili and Mani
2024](https://doi.org/10.1016/j.jcp.2023.112657)); Dong supplies a distinct
reduction-consistent contact-angle construction ([Dong
2017](https://doi.org/10.1016/j.jcp.2017.02.048)). Neither establishes that combining
their ideas preserves either result in this apparatus or discretization.

**What this answer changes:** The bake-off specification states properties and tests, not
a preselected phase-field implementation.

### 7. How must mass and momentum transport be made consistent?

**Answer:** The same conservative phase/volume flux that transports density must appear
in momentum transport, and pigment must follow its carrier's amount flux. Gap source and
boundary terms must sum consistently across phase, volume, and momentum equations.

**Finding IDs / evidence:** APA-003–APA-005. The cited two-phase scheme demonstrates
consistent mass/momentum flux benefits under its stated force conditions ([Mirjalili and
Mani 2021](https://doi.org/10.1016/j.jcp.2020.109918)); it does not establish an N-phase
variable-gap implementation.

**What this answer changes:** Require a flux ledger and discrete summed-equation check for
every candidate rather than comparing only end-state mass.

### 8. How should surface tension be discretized and tested?

**Answer:** Permit formulation-native force or energy forms, but require static single-
and multi-drop tests, contact-angle equilibrium, pressure jump where applicable, and
parasitic velocity/flux convergence under independent grid, time-step, and diffuse-width
sweeps.

**Finding IDs / evidence:** APA-005, APA-009, APA-012. An energy-based force reduced
spurious currents in the paper's tested second-order two-phase methods ([Mirjalili,
Khanwale, and Mani
2023](https://doi.org/10.1016/j.jcp.2022.111795)); that source does not establish
universal superiority, N-phase equilibrium, or a fixed interface-cell threshold.

**What this answer changes:** Compare convergence and equilibrium evidence, not identical
force formulas.

### 9. What wetting and contact-angle semantics are essential?

**Answer:** Name lower- and upper-plate material, static/dynamic angles, hysteresis,
adhesion, contact-line regularization (slip, precursor, or diffuse law), film deposition,
and N→M boundary reduction. Pinning caused only by the grid is not a wall model.

**Finding IDs / evidence:** APA-001, APA-002, APA-012. The classical no-slip moving
contact line is singular ([Huh and Scriven
1971](https://doi.org/10.1016/0021-9797(71)90188-3)); confined wetting films are
regime-dependent ([Park and Homsy
1984](https://doi.org/10.1017/S0022112084000367)). Neither selects project parameters.

**What this answer changes:** Wall laws become explicit scene inputs and convergence
variables, not hidden solver behavior.

### 10. How should variable-gap continuity be closed?

**Answer:** Derive candidate-native flux from the selected occupancy, then close plate
volume by boundary flow, reservoirs, material sources, compressibility/compliance, gas
entry, cavitation, or declared artistic creation. Record every term locally and in an
integrated control volume.

**Finding IDs / evidence:** APA-002–APA-004. Elastic-sheet lubrication couples wall
deformation and injected volume ([Peng and Lister
2020](https://doi.org/10.1017/jfm.2020.745)); it does not establish a rigid-wall local
pull law.

**What this answer changes:** Press, release, and pull split into occupancy-specific
traces until one physical closure is chosen.

### 11. Which normals and curvatures may optics consume?

**Answer:** Only typed plate, liquid–gas free-surface, material-pair, material–void, or
wall-contact geometry actually represented or derived within a declared approximation.
Every field needs media identities, source, orientation, validity mask, and error or
resolution metadata.

**Finding IDs / evidence:** APA-001, APA-007. Thin-film and Hele–Shaw sources represent
different interfaces ([Vantzos, Raz, and Ben-Chen
2018](https://doi.org/10.1145/3272127.3275086); [Park and Homsy
1984](https://doi.org/10.1017/S0022112084000367)); neither establishes a universal
effective normal.

**What this answer changes:** `not representable` is valid; cosmetic synthesis is not.

### 12. Is void a geometric remainder or a simulated phase?

**Answer:** This must be decided per occupancy and trace. Gas, vacuum/cavitation, clear
immiscible liquid, and artistic empty space require different pressure, conservation,
surface tension, wetting, and optics. They cannot share one untyped `void` score.

**Finding IDs / evidence:** APA-001, APA-002, APA-005, APA-007. Gas displacement with
wetting films is not evidence for passive empty geometry ([Bretherton
1961](https://doi.org/10.1017/S0022112061000160); [Park and Homsy
1984](https://doi.org/10.1017/S0022112084000367)).

**What this answer changes:** Split `Void displacement` into gas, clear-liquid, and
artistic-void cases; add cavitation only if physically specified.

### 13. Where is the resolved/dispersed boundary?

**Answer:** It is not yet known. Define it by a measurable size/shape and resolution
criterion, add hysteresis to prevent representation chatter, and conserve material,
pigment, and number/size moments through two-way conversion. Retain representation-
native diagnostics.

**Finding IDs / evidence:** APA-005, APA-009. No retained primary source establishes a
universal threshold for this project; the [bake-off brief](../solver-bakeoff-brief.md)
correctly leaves it open.

**What this answer changes:** Multiscale droplets become separate resolved and dispersed
tests; conversion is not inferred from a still.

### 14. What convergence evidence is minimally responsible?

**Answer:** For every scored trace, vary grid spacing, time step, solver tolerance, and,
where present, interface width and mobility. Track volume, bounds, pressure/flux residual,
interface length, event timing, filament width, parasitic motion, and candidate-native
energy/flux. Add domain/boundary and wall-regularization studies where relevant.

**Finding IDs / evidence:** APA-005, APA-009, APA-012. Source-specific asymptotics and
numerical guarantees do not set universal project thresholds ([Park and Homsy
1984](https://doi.org/10.1017/S0022112084000367); [Feng and Wise
2012](https://doi.org/10.1137/110827119); [Mirjalili, Khanwale, and Mani
2023](https://doi.org/10.1016/j.jcp.2022.111795)).

**What this answer changes:** A single resolution or cells-per-interface count cannot
certify a scene.

### 15. Does candidate-neutral fairness permit native state?

**Answer:** Yes. Fairness requires shared physical inputs, reference scales, observation
windows, and semantic diagnostics, while pressure, flux, mobility, energy, phase, and
occupancy state remain native. Missing fields are `NE`/`not representable`, never favorable
zeros.

**Finding IDs / evidence:** APA-004, APA-006, APA-007. Darcy–Cahn–Hilliard and
incompressible phase-field schemes have different native balances ([Feng and Wise
2012](https://doi.org/10.1137/110827119); [Mirjalili and Mani
2021](https://doi.org/10.1016/j.jcp.2020.109918)); neither source establishes forced
state equivalence.

**What this answer changes:** Use a typed partial export and candidate-native annexes.

### 16. Which cards and scenes actually discriminate momentum models?

**Answer:** Stronger candidates are occupancy-fixed press/pull, normalized stretching,
forcing cessation/reversal, and stable-rest/parasitic-motion traces. Coalescence
transport-to-contact can discriminate advection, but topology timing must be separated.
Static refraction, subtractive overlap, and prepared morphology are weak/confounded.

**Finding IDs / evidence:** APA-005, APA-008, APA-011. `PROJECT HYPOTHESIS — ARTISTIC
APPROXIMATION` This discrimination ordering is a protocol proposal; the cited flow and
coalescence sources do **not** establish its project-specific rubric weight.

**What this answer changes:** Move optics to controls and require dynamic raw-field traces
before appearance scoring.

### 17. Are the tuning allowance, thresholds, and GPU evidence fair?

**Answer:** The five-day allowance and rubric thresholds are unvalidated protocol
hypotheses. I decline hardware-performance, memory-budget, frame-rate, or completion-time
predictions. Require provenance for adapter, backend, driver, OS, toolchain, commit/dirty
state, grid, formats, passes, iterations, residuals, stable substeps, allocations, readbacks,
timestamps, and interventions. Separate measured from estimated traffic and mark missing
evidence `NE`.

**Finding IDs / evidence:** APA-006, APA-009, APA-010. The cited real-time thin-film
performance is source-hardware and implementation specific ([Vantzos, Raz, and Ben-Chen
2018](https://doi.org/10.1145/3272127.3275086)); it does not predict this project or make
the allowance fair.

**What this answer changes:** Hardware data may diagnose implementations but cannot
preselect a solver or certify production.

### 18. What is the smallest responsible post-bake-off milestone?

**Answer:** Conditionally, one instrumented, non-production prototype using the selected
occupancy, one actuator, one declared source or boundary, conservation/equilibrium
diagnostics, and a semantic optical export. If no occupancy becomes eligible, build only a
bench or numerical control that resolves the blocking apparatus question.

**Finding IDs / evidence:** APA-001–APA-010. No cited source establishes that a bake-off
winner is a production architecture.

**What this answer changes:** An ADR or production solver remains out of scope until the
prototype's apparatus and evidence pass specialist review.

## 6. Candidate-by-candidate assessment

No row selects or ranks a candidate. “Natural” means native to the cited regime, not likely
to win or run interactively. `PROJECT HYPOTHESIS — ARTISTIC APPROXIMATION` The natural
visual-target, extension, conflict, disqualifier, and coherent-deviation rows are project
inferences for testing; the cited sources do **not** establish candidate fitness, project
eligibility, or perceptual coherence.

| Assessment field | Candidate A — thin-film height | Candidate B — variable-gap Hele–Shaw family | Candidate C — 2D incompressible challenger |
|---|---|---|---|
| Native regime | Long-wave, viscous free-surface height with conservative film transport; named guarantees remain scheme-specific ([Vantzos, Raz, and Ben-Chen 2018](https://doi.org/10.1145/3272127.3275086)). | Pressure-driven, depth-averaged confined displacement; classical two-phase theory assumes narrow gap and stated wetting/capillary limits ([Saffman and Taylor 1958](https://doi.org/10.1098/rspa.1958.0085); [Park and Homsy 1984](https://doi.org/10.1017/S0022112084000367)). | Constant-depth planar incompressible momentum plus conservative phase transport; the cited two-phase scheme does not include an auxiliary gap ([Mirjalili and Mani 2021](https://doi.org/10.1016/j.jcp.2020.109918)). |
| Natural visual targets | O1 thickness, viscous spreading/relaxation, tilt, top free-surface optical path. | O2 pressure displacement, confined interfaces, gap-dependent mobility, and fingering in eligible viscosity/capillary regimes. | Lateral momentum, vorticity, phase advection, cessation/reversal, and interface stretching. |
| Required extensions | N-phase identity, pairwise interfaces, upper-plate contact, squeeze/lift coupling, gas topology, and inertial filament motion. | Declare Darcy/Brinkman/inertial form, moving-gap continuity, N-phase reduction, wetting/contact, wall films, gas/void, and rigid versus compliant plate. | Depth-integrated volume/plate-work coupling, O1/O3 topology if claimed, free-surface optical geometry, vertical order, and two-plate wall behavior. |
| Closures | Bottom wetting/contact line; upper contact/adhesion; N-phase tension; topology change; dispersed conversion. | Darcy drag; optional Brinkman stress; separately derived inertia; film deposition; contact angle; gas pressure; compliance; topology change. | Projection and consistent phase/momentum flux; surface-tension balance; gap source/divergence; wall/contact; topology and dispersed conversion. |
| Dimensionless groups | Aspect ratio, capillary, Bond, viscosity/density ratios; Reynolds/Weber only if inertia is introduced; contact and phase-field quantities if used. | Aspect ratio, Reynolds, capillary, Weber where applicable, Bond, viscosity/density ratios, gap amplitude/gradient, actuation rate, wetting/slip, Cahn/Péclet if diffuse interfaces are used. | Reynolds, capillary, Weber, Bond where gravity applies, property ratios, auxiliary gap amplitude/gradient/rate, contact/slip, Cahn/Péclet. |
| Parameter conflicts | A low-slope viscous regime may conflict with upper contact, rapid actuation, or inertial filament targets. The cited source does not establish those extensions. | Fingering, film deposition, inertia, and elastic reopening occupy different balances; adding all of them can turn one candidate into several. The cited sources do not establish a universal combined range. | A constant-depth divergence constraint conflicts with changing filled volume; wider lateral momentum vocabulary does not prove thickness or plate work. |
| Potential disqualifiers | Cannot preserve multiple material volumes; violates `0≤h≤b`; upper contact loses material; required P0 behavior exists only as color or rendering. | Cannot close press/pull volume; creates undeclared gas/void; relies on a compliant-wall or film law while claiming rigid ordinary Darcy/Brinkman; lacks a usable stable regime after fixed evidence rules. | Retains ordinary `∇·u=0` under variable filled gap; auxiliary height is cosmetic/nonconservative; cannot emit truthful occupancy/optical semantics. |
| Conditions for perceptually coherent deviation | Explicitly label nonphysical contact or topology rules, retain mass/bounds, and exclude them from physical timing claims. Cited thin-film work does not validate the deviation. | Explicitly declare closure and regime, preserve volume/source accounting, show cessation/reversal and convergence, and label artistic forcing. Cited fingering/compliance work does not validate a rigid local-actuation deviation. | Narrow the target to a constant-depth control, or derive volume coupling; label optical height and artistic forces as approximations. Cited phase-field work does not validate auxiliary depth. |

### Required definitions and sweeps

Use one declared horizontal scale `L`, reference gap `b0`, velocity/flux-derived speed
`U`, time `T`, density `ρ`, viscosity `μ`, and relevant pairwise tension `σ`. If a
candidate uses different native scales, report both the common and native definitions.

| Quantity | Minimum definition to freeze | Sweep/report requirement |
|---|---|---|
| Aspect ratio | `ε = b0/L` | Demonstrate the declared thin-gap/long-wave range; do not assert a universal cutoff. |
| Reynolds number | State whether `Re = ρUL/μ` or a gap-based `Re_b = ρUb0/μ` governs the chosen reduction. | Sweep only where inertia is claimed; distinguish Darcy/Brinkman from inertial variants. |
| Capillary number | `Ca = μU/σ` for the named material pair and velocity scale. | Sweep wetting-film, displacement, and actuation regimes; tube-film asymptotics do not set a universal cell threshold ([Bretherton 1961](https://doi.org/10.1017/S0022112061000160)). |
| Weber number | `We = ρU²L/σ`, or another explicitly justified length. | Report where inertial deformation/breakup is claimed; mark not applicable otherwise. |
| Bond number | `Bo = Δρ g L²/σ` with the chosen gravity-sensitive length. | Sweep tilt/free-surface or density-contrast cases; state the material pair. |
| Property ratios | `M_μ = μ_i/μ_j`, `M_ρ = ρ_i/ρ_j` for every active pair. | Sweep ordering and high-contrast cases; Saffman–Taylor instability evidence is viscosity-order dependent ([Saffman and Taylor 1958](https://doi.org/10.1098/rspa.1958.0085)). |
| Gap amplitude | `A_b = Δb/b0` | Include non-contact, contact, and filled cases only after transition laws exist. |
| Gap gradient | `G_b = L|∇b|/b0` (plus maximum and spatial profile) | Sweep separately from amplitude; fixed variable-depth results do not establish time-dependent local actuation ([Thompson, Juel, and Hazel 2014](https://doi.org/10.1017/jfm.2014.100)). |
| Actuation rate | `S_b = T|∂b/∂t|/b0`, with ramp/hold/reversal history | Sweep press, release, and pull; retain work, pressure, and volume closure. |
| Wetting/contact | Static angle, advancing/receding angles or hysteresis, plus nondimensional slip/precursor length such as `λ_s/L` | Sweep both plates and phase-absence cases; no-slip moving contact is singular in the classical model ([Huh and Scriven 1971](https://doi.org/10.1016/0021-9797(71)90188-3)). |
| Cahn quantity | `Cn = ξ/L`, where `ξ` is the declared diffuse-interface thickness | Vary independently with grid where possible; never substitute a universal cells-per-interface rule. |
| Phase Péclet quantity | Define `Pe_φ = UL/D_φ` if an effective phase diffusivity `D_φ` exists, otherwise give the formulation-native mobility normalization and units. | Sweep with `Cn`, time step, and solver tolerance; retain native residual and mass correction. |

`OPEN DECISION` No universal validity threshold is asserted. The selected apparatus and a
specialist review must determine which definitions and ranges are physically relevant.

## 7. Bake-off changes

### Fairness audit

| Protocol element | Disposition | Required change | Findings |
|---|---|---|---|
| Common apparatus | Blocking issue | Replace the single ambiguous apparatus with a candidate-neutral diagnostic core plus occupancy-specific annexes. Establish occupancy eligibility before aggregation. | APA-001–APA-004 |
| Candidate-native internal state | Supported | Preserve native pressure, flux, mobility, energy, interface, and occupancy fields. | APA-004, APA-006, APA-007 |
| Common semantic exports | Concern | Use typed, partial exports with validity masks and `not representable`; do not mandate a free-surface normal or vertical order a candidate lacks. | APA-007 |
| Common command traces | Blocking issue | Freeze boundary topology, source accounting, plate law, and reservoirs; split press/pull/injection/removal by occupancy. | APA-002, APA-003 |
| Candidate-specific stable time steps/iterations | Supported | Disclose native step, iterations, convergence criteria, and interventions; equal numerical settings are not physical fairness. | APA-009 |
| Five engineer-day allowance | Concern | Treat as a schedule hypothesis, record actual labor/shared harness/failed work, and predeclare variant stopping rules. Do not equate incompleteness with physical failure. | APA-006, APA-009 |
| One global set plus one preset per card | Concern | Freeze only after nondimensional ranges and sensitivity are defined; preserve every override and rejected set. | APA-009 |
| Common optical evaluator | Concern | Freeze after occupancy; accept only represented geometry; score raw and linear optical controls separately from display presentation. | APA-007, APA-011 |
| Missing evidence as `NE` | Supported | Extend `NE` to `not applicable` and `not representable`, each with rationale; never convert either to zero or a favorable default. | APA-007, APA-009 |
| 100-point categories and weights | Concern | Do not aggregate a winner before occupancy eligibility; test correlation/double-counting and report sensitivity without automatic selection. | APA-010, APA-011 |
| One named GPU and provenance | Supported as evidence protocol only | Record adapter/backend/driver/toolchain/commit, native passes/iterations/residuals, allocation and measured timing. Make no hardware forecast or production inference. | APA-006, APA-009 |

Shared free-surface height would favor A; mandatory gap-filled fractions and pressure would
favor B; mandatory planar velocity/vorticity would favor C; a synthesized effective normal
would favor whichever representation the evaluator can cosmetically complete. Fairness
therefore means common physical meaning and observations, not one internal state schema.

Before implementation, freeze occupancy eligibility, physical command/source semantics,
units/reference scales, initial state, boundary and actuator histories, material properties,
diagnostic definitions, observation windows, and disqualification rules. Candidate-native
discretization, stable steps, solvers, residuals, state layout, and absent fields may differ.

### Scene discrimination and disposition

| Card or scene | Discrimination | What it can discriminate | Required revision or added trace | Findings |
|---|---|---|---|---|
| Card 1 — Cellular emulsion | Confounded | Bounds, identity, multiscale retention, and rest; prepared morphology weakly constrains momentum. | Split resolved/dispersed retention; separate transport-to-contact from coalescence; add reduction and rest traces. | APA-005, APA-008, APA-009 |
| Card 2 — Clear refractive orbs | Weak/confounded | Volume and deformation recovery if raw geometry is scored; static refraction mainly tests optics. | Disable optics first; add forcing reversal and shape/volume recovery, then a non-ranking calibration-grid control. | APA-007, APA-011 |
| Card 3 — Radial plate pressure | Potentially strong, currently blocked | Gap-volume coupling, boundary/source closure, symmetry, press/release/pull response. | Make occupancy-specific; add integral closure, contact transition, hold/release/pull, and boundary flux. | APA-001–APA-004 |
| Card 4 — Stretched marbling | Potentially strong | Momentum/flux persistence, normalized strain, filament retention/breakup, cessation and reversal. | Fix strain history; report width-band material, interface length, relaxation, and convergence. | APA-005, APA-006, APA-009 |
| Card 5 — Saturated subtractive projection | Weak | Pigment/carrier conservation and optical-depth monotonicity, not momentum family. | Make a non-ranking optical control; isolate linear transmittance from display mapping. | APA-011 |
| Multiscale droplets | Confounded until split | Resolved-scale retention and population conversion. | Create explicit resolved and dispersed tests with conservative two-way conversion and hysteresis. | APA-005, APA-009 |
| Coalescence | Confounded | Transport to contact; topology model only after declared closure. | Separate approach/contact from drainage/rupture/topology change and report both event times. | APA-005 |
| Immiscible contact | Strong diagnostic core after definitions | Bounds, leakage, tangential motion, pairwise tension, reduction and wall interaction. | Fix pair, wetting/slip, strain, and equilibrium; run N→M absence cases. | APA-009, APA-012 |
| Void displacement | Blocked/confounded | Gas, clear-liquid, and artistic-void models differ. | Split into three cases; add cavitation only with a criterion and pressure model. | APA-001, APA-002, APA-005 |
| Plate press/release | Strong but blocked | Occupancy, continuity, contact, pressure, redistribution, relaxation. | Split non-contact press, contact/squeeze, release, and mechanism-specific pull; add disqualifying closure tests. | APA-001–APA-004 |
| Interface stretching | Strong after normalization | Lateral momentum/flux, capillary response, relaxation, breakup and numerical diffusion. | Prescribe strain, cessation, reversal, width bands, interface length, and convergence. | APA-005, APA-006, APA-009 |
| Carrier-bound pigment | Strong diagnostic core | Carrier/material flux consistency and source/removal accounting. | Add carrier removal, phase absence, cross-interface leakage, and pigment conservation. | APA-003, APA-005 |
| Subtractive overlap | Weak optical control | Absorber path-length monotonicity and evaluator correctness. | Non-ranking; use frozen linear illumination before tone mapping/bloom. | APA-011 |
| Clear refraction | Weak optical control | Typed normals, path length, geometry-to-optics attachment. | Non-ranking; compare known grid with optics off/on and reject invented normals. | APA-007, APA-011 |
| Stable rest | Strong diagnostic core | Parasitic motion, phase/thickness drift, residual behavior, and corrections. | Normalize velocity/flux and drift; report pressure/chemical-potential/native residual and convergence. | APA-009, APA-012 |

`PROJECT HYPOTHESIS — ARTISTIC APPROXIMATION` The strong/weak assignments above are
protocol hypotheses for specialist criticism, not literature-established rankings. The
cited sources do **not** establish these project-specific scene weights.

### Required scene revisions

- Retain equilibrium immiscible contact, carrier-bound pigment, stable rest/parasitic
  drift, interface stretching, and press/release only after their physical definitions are
  fixed.
- Revise multiscale droplets into explicit resolved and dispersed tests.
- Revise coalescence into transport-to-contact and declared topology-change tests.
- Revise void displacement into separate gas, clear-liquid, and artistic-void cases.
- Revise press/release into occupancy-specific non-contact, contact/displacement, release,
  and mechanism-specific pull cases.
- Revise interface stretching into normalized strain, cessation, reversal, filament-width,
  breakup, and relaxation traces.
- Move refraction and subtractive overlap to non-ranking optical controls.

### Disqualifying apparatus tests

| Test | Disqualifying condition |
|---|---|
| Integrated press/pull closure | The change in plate-enclosed volume cannot be reconciled with material/gas storage, boundary flux, declared compliance/compressibility, and explicit sources over a cycle. |
| Tilt-null | A homogeneous sealed filled cell produces unexplained relative redistribution under uniform tilt without density contrast, free boundary, or reservoir. |
| Declared gas/void creation | Gas or void appears or disappears outside the selected injection, cavitation, exsolution, boundary-entry, or artistic source law. |
| Upper-plate contact/release | Contact creates overfill, negative thickness/void, silent material loss, hidden clamps, or an undefined detach/pull state. |

`PUBLISHED RESULT — THEORY` Classical displacement, wall-film, and compliant-wall
results demonstrate why viscosity order, wetting films, and wall law can change behavior
([Park and Homsy 1984](https://doi.org/10.1017/S0022112084000367); [Bretherton
1961](https://doi.org/10.1017/S0022112061000160); [Peng and Lister
2020](https://doi.org/10.1017/jfm.2020.745)). They do not establish pass thresholds for
these project tests.

### Candidate-neutral core and occupancy annexes

The diagnostic core should contain material identity/amount, carrier pigment, bounds and
corrections, equilibrium/rest, typed interface inventory, convergence provenance, and
candidate-native residuals. O1, O2, and O3 annexes should contain their own continuity,
contact, gas/void, press/pull, normal, and optical-path tests. Do not aggregate a winner
until a candidate passes the annex for the selected occupancy.

### Frozen run specification

`PRODUCT REQUIREMENT` Each trace must specify domain and boundary geometry; units and
reference scales; gap and
actuator history; open boundaries and reservoirs; initial/final material volumes and
properties; every pairwise tension; wetting, hysteresis, and slip/regularization; gas
pressure and law; resolved/dispersed distribution; initial velocity, flux, and pressure;
pigment allocation; deterministic seed; equilibration protocol; interface thickness;
grid; time step; solver tolerance; and every correction or clamp.

Normalize and retain, without erasing native units:

- conservation error by initial or injected material volume;
- time by the declared viscous, advective, capillary, or actuation reference time;
- velocity/flux by `U` or the declared native flux scale;
- pressure by the declared viscous/capillary/elastic scale;
- gap by `b0`, interface length by `L`, and filament width by `L` and grid spacing;
- rest drift and parasitic velocity by `L` and `U` with observation duration;
- actuation amplitude/rate by `A_b` and `S_b`; and
- phase-field width/mobility by `Cn` and the declared phase Péclet quantity.

Candidate-native state, residuals, energy/flux definitions, and native diagnostic units must
remain in the evidence package alongside normalized comparisons.

## 8. Recommended apparatus decisions before prototyping

Decide, with apparatus-specialist criticism, all of the following before any scored
prototype:

1. Primary occupancy: O1, O2, or a fully defined O3, including allowed domain/mode
   transitions.
2. Sealed, open, or reservoir-connected boundary topology for liquid and gas.
3. Rigid versus compliant upper plate, including the plate constitutive/kinematic law.
4. Physical pull mechanism: reservoir inflow, wall compliance, adhesion/lift, gas entry,
   cavitation, or explicitly artistic void creation.
5. Void identity in every trace: gas, vacuum/cavitation, clear immiscible liquid, passive
   geometry, or artistic empty region.
6. Per-material source/sink and boundary accounting for injection and removal.
7. Vertical order and the maximum optical claim that compressed state can support.
8. Lower- and upper-wall contact, wetting, hysteresis, slip/precursor/diffuse
   regularization, adhesion, and wall-film behavior.
9. Coalescence, rupture, gas creation, breakup, and resolved↔dispersed topology/conversion
   closures.

### Smallest responsible post-bake-off milestone

If specialist review and a revised bake-off make one candidate eligible, the smallest
responsible milestone is **one instrumented, non-production prototype** with:

- one selected occupancy and no undeclared mode transition;
- one actuator and one declared source/boundary mechanism;
- local and integrated conservation, bounds, equilibrium/rest, and native residual traces;
- one typed semantic optical export with explicit absences; and
- complete numerical and hardware/software provenance, reported as measurements only.

Acceptance would establish only that this narrow apparatus trace is internally coherent
at the tested scales. It would not select a production solver, approve implementation,
validate untested controls, predict performance, or certify a benchmark. An ADR should be
considered only after an apparatus/physics specialist criticizes the evidence and any
remaining transition law.

If no occupancy/candidate pair becomes eligible, the milestone should instead be a
dimensioned benchtop observation or a minimal numerical control designed solely to decide
the blocking apparatus question.

## 9. Decisions safe to defer

The following should remain open through apparatus review and the revised bake-off:

- texture versus buffer storage and GPU field packing;
- Rust types and serialization/API shape;
- numeric precision and production resolution;
- detailed GPU layout, pass scheduling, and production iteration strategy;
- production number of resolved phases/materials;
- production solver and phase-field formulation;
- exact resolved/dispersed threshold after the test semantics are fixed; and
- detailed optical implementation beyond typed semantic inputs and diagnostic controls.

Deferral does not relax the [architecture boundary](../../architecture.md): simulation
remains behind `SimulationBackend`; rendering consumes representations and never input
events or simulation mutation; evolving fields remain GPU-resident except for an explicit
diagnostic/export rationale. The current analytic preview is neither a fluid solver nor a
benchmark.

## 10. Required external evidence

| Missing evidence | Why needed | Can specialist criticism proceed? | Responsible acquisition | Findings |
|---|---|---|---|---|
| Dimensioned apparatus geometry and fill state | Rejects or bounds O1/O2/O3 and identifies contact. | Yes; frozen bake-off cannot. | Dimensioned sections/photos/measurements with gap tolerance and fill volume. | APA-001 |
| Boundary/reservoir/gas topology | Closes press, pull, injection, and removal. | Yes; common traces cannot. | Plumbing/vent/reservoir diagram and pressure/flux instrumentation plan. | APA-002, APA-003 |
| Rigid/compliant plate law and actuator history | Distinguishes prescribed geometry from fluid–structure interaction. | Yes; compliant literature cannot substitute. | Measure force/displacement, spatial gap, rate, and relaxation. | APA-002, APA-006 |
| Licensed temporal material | Establishes pacing, coalescence/breakup, lag, relaxation, and rest targets. | Yes for critique; no for evidence-based temporal thresholds. | Licensed clips or internally recorded controlled trials with timestamps and actions. | APA-008 |
| Occupancy-specific derivation | Establishes continuity, pressure, and transition eligibility. | Critique can identify gaps; implementation cannot proceed. | Specialist-authored control-volume/state diagram and equations. | APA-001–APA-004 |
| Conservation and bounds traces | Detects silent loss, creation, clamps, and bad coupling. | Not available before prototypes. | Instrument every source, boundary, correction, phase amount, gap, and void. | APA-003–APA-005 |
| Topology and reduction tests | Separates model closures from numerical merging and absent-phase artifacts. | Not available before prototypes. | Transport/contact/rupture split; N→M bulk and wall tests; conversion ledger. | APA-005, APA-012 |
| Gap-continuity/contact tests | Establishes press/release/pull coherence. | Not available before prototypes. | Local and integral press/pull cycles including contact map and boundary flux. | APA-002–APA-004 |
| Equilibrium/parasitic-current tests | Prevents numerical motion from masquerading as desired dynamics. | Not available before prototypes. | Static interfaces/contact lines with resolution and time sweeps. | APA-005, APA-012 |
| Grid/time/interface-width convergence | Separates physical traces from numerical thickness/timing. | Not available before prototypes. | Predeclared sweep matrix, common observations, native residuals. | APA-005, APA-009 |
| GPU iteration/memory evidence | Measures tractability/observability without prediction. | Not needed to decide apparatus; needed after prototypes. | Named adapter/backend/driver/toolchain, timestamps, passes, iterations, allocation, traffic method. | APA-006, APA-009 |
| Optical calibration/offline counterexamples | Detects invented surfaces/order and evaluator confounds. | Critique can design them. | Known path lengths/background grid and equal-total/different-order cases. | APA-007, APA-011 |
| Artist/apparatus-specialist observations | Separates perceptual requirements from physical interpretation. | This packet is suitable to request them. | Disclosed, source-grounded sessions; preserve disagreement and uncertainty. | APA-008, APA-011 |

External review should proceed adversarially. Apparatus criticism can and should occur
before every item exists; absence is itself material evidence against freezing the bake-off.

## 11. Primary-source ledger

The packet's entire scientific source set is retained below and supplemented with the
requested apparatus/physics literature. The supported result is intentionally narrow.
Every “does not establish” statement is a limit on project inference, not criticism of the
source.

| Primary source | Source-bounded result and regime | Geometry/regime mismatch and what the source does not establish |
|---|---|---|
| O. Vantzos, S. Raz, and M. Ben-Chen, [Real-time Viscous Thin Films](https://doi.org/10.1145/3272127.3275086), 2018 | `PUBLISHED RESULT — NUMERICAL PRACTICE` A named GPU viscous free-surface thin-film scheme reports mass preservation, controlled discrete energy, and nonnegative height in its formulation. | Free-surface/single-film scope; does not establish N immiscible phases, upper-plate contact, variable-gap squeeze flow, or project-hardware performance. |
| Z. Herson, A. Paris, and É. Michel, [Dripping Thin Films for Real-time Digital Painting](https://eliemichel.github.io/dripping-thin-films/), 2026 | `PUBLISHED RESULT — NUMERICAL PRACTICE` The primary project/paper page presents a height-field thin-film painting model with pigment transport and interactive controls. | Graphics height-field/artistic-painting scope; does not establish confined N-phase identity, gas displacement, an upper plate, or projection optics. |
| X. Feng and S. Wise, [Analysis of a Darcy–Cahn–Hilliard Diffuse Interface Model for the Hele–Shaw Flow](https://doi.org/10.1137/110827119), 2012 | `PUBLISHED RESULT — THEORY` The named fully discrete two-phase finite-element scheme has mass and energy properties and analyzed solvability/convergence. | Fixed model/discretization; does not establish a uniform-grid GPU scheme, N phases, a locally moving gap, or interactive performance. |
| L. Dedè, H. Garcke, and K. F. Lam, [A Hele–Shaw–Cahn–Hilliard Model for Incompressible Two-Phase Flows with Different Densities](https://arxiv.org/abs/1701.05070), 2017 | `PUBLISHED RESULT — THEORY` Derives a two-phase unequal-density diffuse-interface Hele–Shaw model, with analytical results and named computations. | Two-phase model/preprint; does not establish N-phase reduction, two-plate wetting, local gap actuation, or GPU performance. |
| M. Nagel and F. Gallaire, [A New Prediction of Wavelength Selection in Radial Viscous Fingering Involving Normal and Tangential Stresses](https://doi.org/10.1063/1.4849495), 2013 | `PUBLISHED RESULT — THEORY` A Brinkman depth-averaged radial stability model adds in-plane normal/tangential viscous stresses and changes fingering prediction relative to Darcy. | Radial two-fluid linear-stability scope; does not make Brinkman an inertial model or establish N-phase, local-gap, or artistic-motion behavior. |
| A. B. Thompson, A. Juel, and A. L. Hazel, [Multiple Finger Propagation Modes in Hele–Shaw Channels of Variable Depth](https://doi.org/10.1017/jfm.2014.100), 2014 | `PUBLISHED RESULT — NUMERICAL PRACTICE` A fixed spatially varying-depth channel changes mobility/transverse curvature and supports reported air-finger modes in experiment/model comparison. | Fixed geometry and air finger; does not establish time-dependent local press/pull, N liquids, or crowded emulsion. |
| Z. Zheng, H. Kim, and H. A. Stone, [Controlling Viscous Fingering Using Time-Dependent Strategies](https://doi.org/10.1103/PhysRevLett.115.174501), 2015 | `PUBLISHED RESULT — NUMERICAL PRACTICE` A radial two-fluid lifting Hele–Shaw experiment/theory shows time-dependent global gap control of fingering in its regime. | Global lifting, specified two-fluid apparatus; does not establish arbitrary local actuation, N-phase topology, or project optical coupling. |
| S. Mirjalili and A. Mani, [Consistent, Energy-Conserving Momentum Transport for Simulations of Two-Phase Flows Using the Phase Field Equations](https://doi.org/10.1016/j.jcp.2020.109918), 2021 | `PUBLISHED RESULT — NUMERICAL PRACTICE` The named two-phase conservative phase-field discretization uses consistent mass/momentum transport and reports conservation/robustness results under stated conditions. | Constant-depth incompressible two-phase scope; does not establish N phases, moving-gap continuity, or auxiliary-height volume. |
| S. Mirjalili, M. A. Khanwale, and A. Mani, [Assessment of an Energy-Based Surface Tension Model](https://doi.org/10.1016/j.jcp.2022.111795), 2023 | `PUBLISHED RESULT — NUMERICAL PRACTICE` In the paper's canonical two-phase tests, the assessed energy-based force has lower spurious currents and improved convergence relative to compared CSF variants. | Named methods/tests; does not establish universal superiority, N-phase equilibrium, Hele–Shaw coupling, or a universal interface-cell count. |
| S. Mirjalili and A. Mani, [A Conservative Second Order Phase Field Model for Simulation of N-Phase Flows](https://doi.org/10.1016/j.jcp.2023.112657), 2024 | `PUBLISHED RESULT — NUMERICAL PRACTICE` The symmetric N-phase formulation reports volume conservation and reduction consistency in its stated model/tests. | Phase formulation only; does not establish moving-gap continuity, compatible two-plate wetting, dispersed conversion, or real-time cost. |
| S. Dong, [Wall-Bounded Multiphase Flows of N Immiscible Incompressible Fluids: Consistency and Contact-Angle Boundary Condition](https://doi.org/10.1016/j.jcp.2017.02.048), 2017 | `PUBLISHED RESULT — NUMERICAL PRACTICE` Proposes and evaluates a reduction-consistent N-to-M wall contact-angle boundary construction with pairwise tensions. | Different diffuse-interface framework and wall cases; does not establish compatibility with the selected bulk model, moving plates, depth averaging, or project implementation. |
| C.-W. Park and G. M. Homsy, [Two-Phase Displacement in Hele Shaw Cells: Theory](https://doi.org/10.1017/S0022112084000367), 1984 | `PUBLISHED RESULT — THEORY` Develops two-phase displacement theory between closely spaced planes under small aspect ratio and capillary-number assumptions, with a wall-wetting displaced fluid and matched interface conditions. | Fixed narrow-gap asymptotics and stated wetting/viscosity restrictions; does not establish arbitrary N-phase local press/pull, rigid sealed lift, or universal wall-film closure. |
| P. G. Saffman and G. I. Taylor, [The Penetration of a Fluid into a Porous Medium or Hele-Shaw Cell Containing a More Viscous Liquid](https://doi.org/10.1098/rspa.1958.0085), 1958 | `PUBLISHED RESULT — THEORY` Shows instability/finger behavior when a less viscous fluid pressure-drives displacement of a more viscous one in porous/Hele–Shaw analogues, with experiments in the named cell. | Classical two-fluid fixed-gap displacement and viscosity ordering; does not establish arbitrary long filaments, vorticity, N phases, local gap actuation, or stable artistic morphology. |
| C. Huh and L. E. Scriven, [Hydrodynamic Model of Steady Movement of a Solid/Liquid/Fluid Contact Line](https://doi.org/10.1016/0021-9797(71)90188-3), 1971 | `PUBLISHED RESULT — THEORY` The creeping-flow no-slip moving-contact-line model yields unbounded stress and viscous dissipation, exposing a necessary small-scale regularization. | Idealized steady local wedge/contact-line analysis; does not select slip, precursor, diffuse-interface, hysteresis, or adhesion parameters for this cell. |
| F. P. Bretherton, [The Motion of Long Bubbles in Tubes](https://doi.org/10.1017/S0022112061000160), 1961 | `PUBLISHED RESULT — THEORY` Derives small-capillary-number speed/pressure and deposited-film behavior for a long negligible-viscosity bubble in a wetting circular tube at small Reynolds number. | Tube geometry, long bubble, zero contact angle, asymptotic limit; does not supply a universal film law for a planar, N-phase, locally actuated cell. |
| J. Eggers, J. R. Lister, and H. A. Stone, [Coalescence of Liquid Drops](https://doi.org/10.1017/S002211209900662X), 1999 | `PUBLISHED RESULT — THEORY` Analyzes early-time capillary coalescence of initially touching drops, including effects of an external viscous fluid and singular multiscale bridge structure. | Unconfined drop geometry and early-time asymptotics; does not establish confined wall-drainage/rupture, numerical merge timing, or N-phase project coalescence. |
| G. G. Peng and J. R. Lister, [Viscous Flow under an Elastic Sheet](https://doi.org/10.1017/jfm.2020.745), 2020 | `PUBLISHED RESULT — THEORY` Develops lubrication/asymptotic spreading regimes for injected viscous fluid under an elastic sheet, with bending, tension, gravity, and front physics. | Elastic lid, injected blister, asymptotic regimes; does not establish a rigid plate, arbitrary local pull, sealed filled-cell void creation, or N-phase optics. |
| J. V. Fontana et al., [Peeling Fingers in an Elastic Hele–Shaw Channel](https://doi.org/10.1017/jfm.2024.210), 2024 | `PUBLISHED RESULT — NUMERICAL PRACTICE` Experiments and a depth-averaged model study air-finger propagation and complex modes in a collapsed channel with an elastic upper boundary; the model includes a film treatment and artificial disjoining pressure to avoid self-intersection. | Compliant collapsed channel, injected air, finite side walls, and model-specific regularization; does not establish a rigid locally actuated cell, O3 topology, or model-independent feathered/filament behavior. |

## 12. Confidence and limitations

### Confidence

Confidence is **high** that occupancy, source, and continuity ambiguity blocks a fair
bake-off: the contradiction follows from the project definitions and control-volume
accounting. Confidence is **high** that moving contact, wall films, coalescence, and
compliance cannot remain hidden: the cited primary sources show that each depends on a
specific physical or numerical closure. Confidence is **medium** in the proposed scene
discrimination ordering because no project apparatus, temporal corpus, or candidate data
exist.

### Limitations

- This is a literature pre-review, not peer review by a human specialist.
- No reference image was opened. `VISUAL OBSERVATION` statements are limited to the
  canonical manifest and use only VR-ID plus plain filename.
- No apparatus, equation set, discretization, or code was independently derived to
  publication standard; no simulation or measurement was performed.
- Source access and bibliographic metadata do not validate the science beyond the cited
  work, grant reuse permission, or demonstrate applicability to the project.
- The review does not choose a solver, approve implementation, forecast hardware
  performance, certify a benchmark, or claim professional independence.
- Apparatus facts, material properties, boundary conditions, nondimensional ranges,
  temporal targets, and perceptual thresholds remain missing.

### Final finding index

| Finding ID | Disposition | Severity | Scope | One-line consequence |
|---|---|---|---|---|
| APA-001 | Blocking issue | Critical | Occupancy/shared architecture | Choose occupancy or explicit transition modes before shared semantics. |
| APA-002 | Blocking issue | Critical | Pull/apparatus | Remove pull until a volume-supply mechanism is declared. |
| APA-003 | Blocking issue | High | Commands/conservation | Freeze topology, plate law, sources, and reservoirs before traces. |
| APA-004 | Blocking issue | Critical | Candidate C/variable gap | Require depth-integrated continuity or restrict C to a constant-depth control. |
| APA-005 | Blocking issue | High | Topology/interfaces | Declare coalescence, rupture, gas, and conversion closures. |
| APA-006 | Concern | High | Candidate B | Separate Darcy, Brinkman, inertia, compliance, and film variants. |
| APA-007 | Concern | High | Optical state | Use typed partial semantics with explicit absence/validity. |
| APA-008 | Concern | High | Visual evidence | Obtain temporal evidence; infer no dynamics from stills. |
| APA-009 | Concern | High | Reproducibility | Freeze scales/initial data and require convergence sweeps. |
| APA-010 | Concern | High | Roadmap/fairness | Defer/reframe Stage 1; do not preselect Candidate C. |
| APA-011 | Concern | Moderate | Optics/rubric | Make static refraction/overlap non-ranking controls. |
| APA-012 | Concern | Moderate | Wetting/walls | Expose regularization, hysteresis, films, and contact motion. |

The most consequential uncertainty is whether the intended cell is free-surface,
gap-filled, or genuinely hybrid. The second is whether pulling and void formation are
physical apparatus operations or artistic laws. Those decisions can change candidate
eligibility and therefore cannot be averaged away by tuning or rendering.

## 13. Explicit statement that this is an AI literature pre-review

This document is an **AI literature pre-review** produced by Codex. It has no professional
affiliation, laboratory membership, personal experimental experience, or claim to human
expertise or independence. It is suitable for adversarial criticism by an actual
apparatus/physics specialist. It is not a substitute for that specialist, not a frozen fair
bake-off or solver-selection specification, not implementation approval, not a hardware
forecast, and not benchmark certification.
