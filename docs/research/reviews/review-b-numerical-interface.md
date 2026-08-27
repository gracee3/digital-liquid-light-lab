# Digital Thin-Layer Cell Expert-Review Response — Review B

Use with the [expert-review packet](../expert-review-packet.md). This is an AI
literature pre-review of a proposed research bake-off. It is not solver advocacy,
solver selection, implementation approval, benchmark certification, or professional
engineering advice.

## Reviewer metadata and disclosures

| Field | Response |
|---|---|
| Reviewer name | Codex, AI numerical-interface literature pre-review agent |
| Professional role and institution | AI agent; no professional affiliation, institution, laboratory membership, or project membership |
| Review date | 2026-08-27 |
| Expertise relevant to this review | Literature synthesis and consistency checking of numerical-interface formulations; no claim of human subject-matter expertise |
| Expertise outside my scope | Apparatus operation, experimental fluid mechanics, liquid-light artistic practice, hardware benchmarking, production GPU engineering, and professional safety or design judgment |
| Materials actually reviewed | The baseline [expert-review packet](../expert-review-packet.md), [response template](../expert-review-response-template.md), and only the canonical project documents linked directly from the packet: [dossier](../../../digital-liquid-light-preplanning-dossier.md), [visual direction](../../visual-direction.md), [visual-reference manifest](../visual-reference-manifest.md), [solver bake-off brief](../solver-bakeoff-brief.md), [roadmap](../../roadmap.md), [architecture](../../architecture.md), and [materials/optics boundary](../../materials-and-optics.md); primary literature listed in the source ledger below; no reference-image files |
| Time spent and review method | One AI pre-review pass on 2026-08-27: trace project claims to canonical documents, derive conservation requirements, compare them with primary sources, and adversarially audit the template. AI elapsed time is not comparable to a human specialist’s effort. |
| Methodological commitments or preferred model families | No solver-family preference. I require candidate-native equations, explicit conservation closures, falsifiable diagnostics, and source-bounded claims. |
| Prior work on or relationship to Candidate A, B, or C literature | None; I have no authorship, employment, funding, collaboration, or personal relationship. |
| Relationship to project participants or other listed reviewers | None known; as an AI system I cannot independently investigate undisclosed relationships. |
| Financial, professional, institutional, or personal conflicts | None known; I have no personal finances, career, or institution. Model-provider and source-selection biases remain possible. |
| Independence disclosure | Uncertain — the review was procedurally isolated as Review B, but an AI cannot claim professional independence, informed professional judgment, or conflict-free human independence. |
| External tools, calculations, code, or sources used | Read-only local document inspection and web access to primary papers, author/project pages, DOI records, and preprints. No simulation, numerical experiment, image inspection, source-code inspection, or hardware test was performed. Browser and publisher access was incomplete for several URLs; equivalent primary author, publisher, or arXiv pages were used where available. |

### Method and source limits

**PUBLISHED RESULT — THEORY**. Depth averaging of incompressible flow with a moving
gap changes the planar constraint from ordinary divergence-free velocity to a
gap-volume balance; for a spatially uniform time-varying gap, one published derivation
gives ∇·u = −ḃ/b, which is the uniform-gap form of ∂t b + ∇·(b u) = 0
([Savina, 2021](https://doi.org/10.1016/j.jde.2020.09.005)).
That paper treats a two-fluid elliptical-interface Hele–Shaw problem with a global gap;
it does not establish a local actuator, N-phase diffuse interface, reservoir, or this
project’s discretization.

**PUBLISHED RESULT — NUMERICAL PRACTICE**. Conservative phase-field guarantees are
scheme-specific: Feng and Wise prove mass and discrete-energy properties for their
implicit finite-element Darcy–Cahn–Hilliard scheme
([Feng and Wise, 2012](https://arxiv.org/abs/1105.1148)); Mirjalili and Mani report
symmetry, bounds under stated discretization/stability conditions, volume conservation,
reduction consistency, and consistent N-phase mass/momentum transport for their
second-order formulation
([Mirjalili and Mani, 2024](https://doi.org/10.1016/j.jcp.2023.112657)). Neither source
establishes those properties for a moving local gap, a reservoir, Candidate A, or an
unspecified GPU discretization.

**PUBLISHED RESULT — NUMERICAL PRACTICE**. Open multiphase boundaries require a
coupled treatment of phase and flow variables; Yang and Dong construct one
energy-stable, reduction-consistent N-phase open-boundary family that explicitly
addresses backflow
([Yang and Dong, 2018](https://arxiv.org/abs/1711.04364)). It is an incompressible
Navier–Stokes/phase-field outflow construction, not a finite reservoir, a Darcy boundary,
or proof that a single pressure condition closes this project.

**PROJECT HYPOTHESIS — ARTISTIC APPROXIMATION**. The hypothesis tested here is:
“a nominally gap-filled, depth-averaged cell with explicit material/void phases and a
peripheral reservoir boundary.” “Void” is not adopted as a physical substance. Gas,
vacuum/cavitation, clear liquid, and an artistic geometric remainder imply different
mass, pressure, interfacial, wetting, and optical equations.

This pre-review relies on published equations and reported tests, not on reproduction.
It cannot assess apparatus truth, artist intent, implementation difficulty, or numerical
behavior on project hardware. Every source use below states a geometry, regime, or
numerical mismatch and what the source does not establish for the project.

## Readiness conclusion

- [ ] **coherent enough to design the bake-off**
- [ ] **revise before bake-off**
- [x] **blocking ambiguity prevents a fair bake-off**

**Finding IDs supporting conclusion:** BNI-001, BNI-002, BNI-007, BNI-010, BNI-012.

**Explanation and conditions:** The packet is coherent and unusually useful as a
request for specialist criticism, but it is not a frozen bake-off specification. The
current hypothesis lacks a unique material/void ontology, a depth-integrated
phase/source/boundary balance, and a reservoir closure. Those omissions change the
continuum problem, candidate eligibility, legitimate optical fields, and expected
press/pull response. Candidate B also contains Darcy, Brinkman, and possible inertial
variants with unequal scope, while the roadmap separately commits Stage 1 to Candidate
C-like 2D incompressibility. A fair bake-off can be designed only after the project
freezes one occupancy/reservoir problem, closure-qualified candidate definitions,
P0 gates, and common physical traces while leaving native discretizations free.

**Separate use boundary:** Suitable now for adversarial criticism by numerical-interface
and apparatus specialists; not suitable now for frozen bake-off implementation or
scoring.

## Repeatable finding records

### Finding BNI-001

| Field | Response |
|---|---|
| Finding text | “Gap-filled with explicit material/void phases” is not a closed occupancy model until void is declared to be a material phase with constitutive laws or a nonmaterial geometric remainder. Gas, vacuum/cavitation, clear liquid, and artistic void cannot share one conservation or optical interpretation. |
| Disposition | Blocking issue |
| Relevant scope | Occupancy / Shared architecture / Optics / Bake-off |
| Evidence or citation | **PUBLISHED RESULT — THEORY**. The moving-gap constraint follows from depth-integrated incompressibility, but the cited derivation assumes actual fluid occupying the gap ([Savina, 2021](https://doi.org/10.1016/j.jde.2020.09.005)); it does not define project “void.” **OPEN DECISION**. The packet’s [occupancy matrix](../expert-review-packet.md#occupancy-matrix) itself assigns different equations and normals to O1, O2, and O3. |
| Severity | Critical |
| Recommended experiment or analysis | Write a one-page ontology and equation set for each proposed occupant: conserved areal amount, density/pressure law, interfacial tension, wall law, optical index, source/sink rules, and absence state. Reject aliases that do not yield the same equations. |
| Decision consequence | Fixes phase count, pressure problem, pull behavior, contact angles, state export, and whether O2 or O3 is being tested. |
| Confidence | High — the alternatives have different conserved variables and boundary conditions by definition. |
| Remaining uncertainty | Actual apparatus fill, air entry, cavitation, and whether “void” is intentionally nonphysical are not evidenced. |

### Finding BNI-002

| Field | Response |
|---|---|
| Finding text | “Peripheral reservoir boundary” is a label, not a boundary condition. Fair press/pull traces require reservoir geometry/topology, pressure or flux law, inflow composition, backflow rule, capacity/compliance, gas/material accounting, and boundary-work convention. |
| Disposition | Blocking issue |
| Relevant scope | Occupancy / Candidate A / Candidate B / Candidate C / Bake-off |
| Evidence or citation | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Yang and Dong show that even an idealized N-phase open boundary must coordinate phase and momentum conditions and address backflow and reduction ([Yang and Dong, 2018](https://arxiv.org/abs/1711.04364)); their semi-infinite-domain outflow does not establish a project reservoir. |
| Severity | Critical |
| Recommended experiment or analysis | Draw the connected reservoir, define finite or imposed capacity, prescribe pressure–flux and composition under both flow directions, then derive domain-plus-reservoir balances and a boundary-work identity before any trace is frozen. |
| Decision consequence | Determines solvability, press/pull symmetry, material availability, boundary transients, energy accounting, and comparable initial conditions. |
| Confidence | High — the missing data enter the governing and integral balance equations directly. |
| Remaining uncertainty | A real apparatus may use an open rim, annular bath, sealed edge, vent, or compliant chamber; the reviewed materials do not say which. |

### Finding BNI-003

| Field | Response |
|---|---|
| Finding text | The common state should be based on conservative depth-integrated phase amounts qᵢ = b αᵢ, not fractions alone. Each discrete update must close source, boundary/reservoir, and interphase terms, and the summed update must reproduce the moving-gap geometric conservation law. |
| Disposition | Concern |
| Relevant scope | Shared architecture / Occupancy / Candidate B / Candidate C |
| Evidence or citation | **PUBLISHED RESULT — THEORY**. Moving-gap depth averaging yields a nonzero planar divergence for average velocity ([Savina, 2021](https://doi.org/10.1016/j.jde.2020.09.005)); the global-gap, sharp-interface analysis does not supply a discrete N-phase law. **PUBLISHED RESULT — NUMERICAL PRACTICE**. Scheme-level mass conservation in Darcy–Cahn–Hilliard is possible ([Feng and Wise, 2012](https://arxiv.org/abs/1105.1148)); it does not transfer automatically to local b or reservoir flux. |
| Severity | High |
| Recommended experiment or analysis | Derive cellwise finite-volume identities for every qᵢ and their sum; test constant fractions under prescribed b(x,y,t), a closed cycle, source/sink balance, and domain-plus-reservoir conservation to roundoff or declared solver tolerance. |
| Decision consequence | Replaces ambiguous “gap-volume consistency” with auditable equations and makes Candidates B/C eligible only if their native fluxes satisfy them. |
| Confidence | High — qᵢ is the conserved volume per planar area in the stated depth-integrated occupancy. |
| Remaining uncertainty | Compressible phases, phase change, and wall films require additional storage/source terms not yet selected. |

### Finding BNI-004

| Field | Response |
|---|---|
| Finding text | An N-phase method is not eligible merely because it conserves totals. It must demonstrate phase-sum closure, bounds, permutation symmetry, absence preservation, reduction consistency in bulk and boundaries, admissible pairwise tensions, wall reduction, and a declared mobility/interface-width scaling. |
| Disposition | Concern |
| Relevant scope | Candidate A / Candidate B / Candidate C / Occupancy |
| Evidence or citation | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Mirjalili and Mani demonstrate these properties for one second-order N-phase formulation under named schemes and stability restrictions ([Mirjalili and Mani, 2024](https://doi.org/10.1016/j.jcp.2023.112657)); Dong constructs reduction-consistent N-phase wall conditions for a different diffuse-interface family ([Dong, 2017](https://arxiv.org/abs/1610.10090)). Neither establishes compatibility with each other, a moving gap, two depth-averaged plates, or every candidate. |
| Severity | High |
| Recommended experiment or analysis | Use N=2, 3, and 4 permutation/absence suites; include binary interfaces embedded in N phases, ternary junctions, both plates, complete-wetting cases, and all phase removals. Record simplex error, negative/overshoot volume, fictitious-phase magnitude, and force residual. |
| Decision consequence | Defines the minimum phase adapter and can disqualify a formulation-specific extension without ranking its momentum model. |
| Confidence | High — each property is independently testable and source formulations are not interchangeable. |
| Remaining uncertainty | The required maximum N and intended pairwise material table are not fixed. |

### Finding BNI-005

| Field | Response |
|---|---|
| Finding text | Density, momentum or depth-flux, and carrier pigment must use fluxes consistent with the phase-amount update, including any phase-field regularization flux; separately conservative-looking equations can otherwise exchange different mass at an interface. |
| Disposition | Concern |
| Relevant scope | Candidate A / Candidate B / Candidate C / Shared architecture |
| Evidence or citation | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Mirjalili and Mani include the phase-field mass flux in conservative momentum transport and prove kinetic-energy conservation only under their stated force-free discretization ([Mirjalili and Mani, 2021](https://arxiv.org/abs/1912.10096)). Mirjalili, Khanwale, and Mani formulate consistent passive-scalar transport for conservative phase fields ([2022 research brief](https://web.stanford.edu/group/ctr/ResBriefs/2022/15_Mirjalili.pdf)). Neither source establishes pigment chemistry, Darcy flux transport, moving-gap work, or this project’s implementation. |
| Severity | High |
| Recommended experiment or analysis | Publish one flux ledger per candidate: phase-volume flux, physical mass flux, regularization/diffusive flux, momentum or flux advection, and pigment-by-carrier flux. Verify uniform translation, density jump, carrier absence, and source/boundary cases. |
| Decision consequence | Changes discretization eligibility, property interpolation, conservation traces, and which contrast tests are meaningful. |
| Confidence | High — the cited consistency result identifies the required correction for its formulation, and the same accounting question must be answered for each native candidate. |
| Remaining uncertainty | Whether Candidate A/B evolve momentum or only constitutive flux, and whether pigment diffuses within a carrier, remains open. |

### Finding BNI-006

| Field | Response |
|---|---|
| Finding text | Interface reconnection in a field representation is not evidence of resolved physical film drainage, rupture, or coalescence. Likewise, resolved-to-dispersed conversion is a model event, not a numerical cleanup operation. |
| Disposition | Concern |
| Relevant scope | Candidate A / Candidate B / Candidate C / Shared architecture / Bake-off |
| Evidence or citation | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Yue, Zhou, and Feng report that a relatively thick diffuse interface can cause premature coalescence when the physical drainage film is a disparate smaller scale ([2006](https://doi.org/10.1063/1.2364144)); their 3D partial-coalescence study does not establish behavior in a depth-averaged cell or an artistic coalescence law. |
| Severity | High |
| Recommended experiment or analysis | Label each topology event as resolved physical closure, prescribed subgrid law, or numerical merger. Measure separating-film thickness in interface-width units; disable automatic conversion for convergence tests; require conservative, hysteretic two-way transfer by material and size moment. |
| Decision consequence | Prevents a candidate from receiving morphology credit for grid-triggered rupture or silent loss into statistics. |
| Confidence | High — the source explicitly identifies premature diffuse-interface coalescence as a scale-resolution limitation. |
| Remaining uncertainty | The project may intentionally choose an artistic coalescence law, but it has not specified one or a licensed temporal target. |

### Finding BNI-007

| Field | Response |
|---|---|
| Finding text | Candidate eligibility is presently asymmetric. A is natively a free-surface film, B is a family spanning Darcy/Brinkman/possibly inertia and reservoir choices, and C is natively constant-depth planar momentum unless its projection is replaced by a depth-integrated constraint. |
| Disposition | Blocking issue |
| Relevant scope | Candidate A / Candidate B / Candidate C / Bake-off |
| Evidence or citation | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Vantzos et al. establish a single viscous free-surface film scheme ([2018](https://doi.org/10.1145/3272127.3275086)); Nagel and Gallaire use Brinkman to add in-plane viscous stress to radial Hele–Shaw flow ([2013](https://arxiv.org/abs/1303.5621)); neither establishes a gap-filled N-phase local-actuator solver or convective inertia. **PUBLISHED RESULT — THEORY**. Ordinary ∇·u=0 is not the variable-gap constraint ([Savina, 2021](https://doi.org/10.1016/j.jde.2020.09.005)); that source does not make Candidate C ineligible if C adopts the correct native generalized projection. |
| Severity | Critical |
| Recommended experiment or analysis | Define a minimum continuum problem and candidate-native state for A/B/C. Name B variants separately by closure. Count any A confinement model or C generalized projection as formulation scope, and require an eligibility derivation before equal tuning begins. |
| Decision consequence | May split B into variants, recast A as an O1 control rather than an O2 peer, or require C to use flux q=b u and a variable-gap pressure constraint. |
| Confidence | High — the packet’s candidate descriptions and cited regimes differ structurally. |
| Remaining uncertainty | The target nondimensional regime and acceptable artistic departures are not fixed, so no closure can yet be required on physical grounds. |

### Finding BNI-008

| Field | Response |
|---|---|
| Finding text | ThinLayerOpticalState can be candidate-neutral only as a typed, partial semantic export. A generic required normal, curvature, height, or void field would reward fabrication; absent, not applicable, not resolved, and not emitted must be distinguishable. |
| Disposition | Concern |
| Relevant scope | Shared architecture / Optics / Bake-off |
| Evidence or citation | **OPEN DECISION**. The packet permits explicit inability to emit a field, while the [bake-off brief](../solver-bakeoff-brief.md#common-simulation-to-optics-semantics) still lists every field as common. **PUBLISHED RESULT — NUMERICAL PRACTICE**. Mirjalili and Mani’s pairwise normals/curvatures belong to their N-phase formulation ([2024](https://doi.org/10.1016/j.jcp.2023.112657)); that paper does not establish a free-surface normal, vertical order, or optical path for another candidate. |
| Severity | High |
| Recommended experiment or analysis | Define conceptual variants Present(value, basis, media pair, resolution), NotRepresentable(reason), NotApplicable(reason), and NotResolved(reason). Prohibit evaluator synthesis; test equal column totals with different vertical topology as an offline ambiguity case. |
| Decision consequence | Makes adapters honest, changes comparable optical stages, and prevents missing physics from being cosmetically repaired. |
| Confidence | High — the occupancy matrix names physically different surfaces and normals. |
| Remaining uncertainty | The minimum optical subset useful across all eligible candidates is not yet demonstrated. |

### Finding BNI-009

| Field | Response |
|---|---|
| Finding text | The validation suite needs a pre-scene numerical gate: manufactured solutions, geometric conservation, phase absence/reduction, equilibrium and parasitic-current tests, boundary/backflow tests, and separate grid/time/interface-width/mobility/tolerance convergence. |
| Disposition | Concern |
| Relevant scope | Candidate A / Candidate B / Candidate C / Bake-off |
| Evidence or citation | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Manufactured solutions are a code-verification method that can expose observed order under systematic refinement ([Roache, 2002](https://doi.org/10.1115/1.1436090)); this method does not validate the project physics. Energy-based surface tension showed lower spurious currents for the tested two-phase second-order schemes ([Mirjalili, Khanwale, and Mani, 2023](https://arxiv.org/abs/2205.05835)); that comparison does not establish a universal force or N-phase/moving-gap result. |
| Severity | High |
| Recommended experiment or analysis | Freeze a formulation-specific test matrix before artistic cards. Require expected-order norms where analytically available and empirical convergence of conserved amounts, Laplace pressure, parasitic speed/flux, contact angle, triple-junction angles, boundary balance, and cycle closure. |
| Decision consequence | Increases the run matrix and makes five engineer-days unsuitable as a universal completeness threshold. |
| Confidence | High — current cards mix code verification, model validation, and visual evaluation without a mandatory ordering gate. |
| Remaining uncertainty | Acceptable tolerances require scale, nondimensional groups, and application sensitivity not yet provided. |

### Finding BNI-010

| Field | Response |
|---|---|
| Finding text | Fairness should freeze common physical meaning and observation windows, not identical discrete fields or parameters. Missing evidence (NE), not applicable (N/A), not representable, and failed P0 requirement need distinct non-arithmetic outcomes. |
| Disposition | Blocking issue |
| Relevant scope | Bake-off / Shared architecture / Candidate A / Candidate B / Candidate C |
| Evidence or citation | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Interface thickness and mobility are coupled modeling/numerical parameters in binary Cahn–Hilliard sharp-interface asymptotics ([Magaletti et al., 2013](https://doi.org/10.1017/jfm.2012.461)); its M proportional to ε² result is specific to that binary Cahn–Hilliard/Navier–Stokes limit and does not justify equal ε, mobility, or cells per interface across candidates. |
| Severity | Critical |
| Recommended experiment or analysis | Freeze dimensioned or nondimensional apparatus traces, material tables, boundary/reservoir law, initial conserved amounts, and output times. Let each candidate choose and converge native discretization. Report a score vector with P0 gates and reason-coded missingness; do not renormalize totals after NE/N/A. |
| Decision consequence | Revises adapters, scoring, tuning, and the 100-point total; prevents one formulation’s numerical knobs from becoming the common definition of fidelity. |
| Confidence | High — equal numerical parameter values do not have equal meanings across the three PDE families. |
| Remaining uncertainty | A later sensitivity analysis may support weights, but none is currently supplied. |

### Finding BNI-011

| Field | Response |
|---|---|
| Finding text | The five cards contain useful targets, but static refraction/projection are weak momentum discriminators and coalescence is confounded unless rupture policy is declared. Press/pull/cycle closure, cessation/reversal, reduction, and equilibrium must be mandatory evidence outside weighted aesthetics. |
| Disposition | Concern |
| Relevant scope | Bake-off / Optics / Candidate A / Candidate B / Candidate C |
| Evidence or citation | **VISUAL OBSERVATION**. The stills establish morphology and optical cues, not temporal mechanism, as bounded in the [manifest](../visual-reference-manifest.md#use-and-evidence-policy). **PUBLISHED RESULT — NUMERICAL PRACTICE**. Diffuse-interface merger can precede physical drainage-film rupture ([Yue et al., 2006](https://doi.org/10.1063/1.2364144)); that source does not determine an artistic target. |
| Severity | Moderate |
| Recommended experiment or analysis | Keep all cards but separate numerical gates, raw-state dynamics, linear optics, and presentation. Add pull and full cycle to Card 3; cessation/reversal to Cards 2/4; absence and conversion to Card 1; carrier flux to Card 5. |
| Decision consequence | Revises evidence windows and prevents optics or numerical merger from masking a transport failure. |
| Confidence | High on discrimination structure; medium on desired artistic timing because no licensed temporal evidence was reviewed. |
| Remaining uncertainty | Artist-ranked cues and acceptable nonphysical laws need separate human evidence. |

### Finding BNI-012

| Field | Response |
|---|---|
| Finding text | The roadmap’s Stage 1 commitment to a GPU-resident 2D incompressible slice prejudges Candidate C and contradicts the packet’s equal-standing solver gate. |
| Disposition | Blocking issue |
| Relevant scope | Shared architecture / Bake-off / Candidate C |
| Evidence or citation | **OPEN DECISION**. [Roadmap Stage 1](../../roadmap.md#1--gpu-resident-2d-incompressible-slice) commits velocity advection and pressure projection, while the [dossier](../../../digital-liquid-light-preplanning-dossier.md#1-executive-recommendation) freezes production solver work pending review and bake-off. This is a project-document contradiction, not a literature result. |
| Severity | High |
| Recommended experiment or analysis | Preserve the roadmap record but explicitly supersede, suspend, or relabel Stage 1 as a nonselective historical target before candidate work. Alternatively declare C selected and cancel the three-way bake-off. |
| Decision consequence | Restores or ends equal standing; changes implementation authorization and interpretation of shared infrastructure. |
| Confidence | High — the two canonical texts make incompatible sequencing commitments. |
| Remaining uncertainty | The project may intend Stage 1 only as a disposable challenger, but the roadmap does not say so. |

### Finding BNI-013

| Field | Response |
|---|---|
| Finding text | The packet is ready to solicit specialist criticism because it exposes the right fault lines and preserves source limits; that readiness must not be conflated with a frozen numerical protocol. |
| Disposition | Supported |
| Relevant scope | Shared architecture / Occupancy / Bake-off |
| Evidence or citation | **PRODUCT REQUIREMENT**. The [packet posture](../expert-review-packet.md#review-posture-and-requested-output) asks reviewers to falsify the apparatus and comparison and explicitly permits rejection. This finding assesses document use, not scientific validity. |
| Severity | Moderate |
| Recommended experiment or analysis | Obtain disclosed apparatus and numerical-interface specialist criticism, then publish a disposition table mapping every blocking finding to a frozen equation, boundary, test, or explicit scope reduction. |
| Decision consequence | Review can proceed now; implementation and scoring remain frozen. |
| Confidence | High — the packet contains enough explicit alternatives and questions for targeted criticism. |
| Remaining uncertainty | AI pre-review cannot substitute for professional apparatus evidence or an independent human numerical review. |

### Finding BNI-014

| Field | Response |
|---|---|
| Finding text | Five engineer-days and one preset per card are schedule hypotheses, not a fair normalization of formulation maturity, nonlinear-solver effort, or closure count. |
| Disposition | Concern |
| Relevant scope | Bake-off / Candidate A / Candidate B / Candidate C |
| Evidence or citation | **OPEN DECISION**. The [equal-tuning allowance](../solver-bakeoff-brief.md#equal-tuning-allowance) assigns the same time despite different eligibility derivations and variant scope. No cited primary source establishes cross-formulation equivalence of that allowance. |
| Severity | High |
| Recommended experiment or analysis | Separate eligibility/verification work from aesthetic tuning; log person-hours and reused infrastructure; use stopping rules based on mandatory evidence, and permit an explicitly non-scored feasibility round before any timed comparison. |
| Decision consequence | Changes schedule, NE interpretation, and whether incompleteness is evidence about a method or merely prototype maturity. |
| Confidence | High — the current allowance does not control prior implementation maturity or number of native solves. |
| Remaining uncertainty | Actual team experience and reusable code were outside the reviewed evidence. |

## Occupancy assessment

### Model-level assessment

| Question | O1 — free surface 0 ≤ h ≤ b | O2 — gap filling Σhᵢ = b | O3 — hybrid Σhᵢ ≤ b |
|---|---|---|---|
| Physically coherent for the proposed apparatus? | Conditionally coherent if there is one represented top liquid–gas surface, a declared headspace pressure, and a contact rule when h reaches b. It is not the stated nominally gap-filled hypothesis. **PUBLISHED RESULT — NUMERICAL PRACTICE**. The thin-film sources support a free-surface height field in their thin-film regimes ([Vantzos et al., 2018](https://doi.org/10.1145/3272127.3275086); [Herson et al., 2026](https://doi.org/10.1111/cgf.70416)); neither establishes upper-plate contact or N-phase fill. | Best match only if every column occupant is a declared phase and Σqᵢ=b. An explicit gas or clear-liquid phase can fill volume; vacuum/cavitation or an artistic remainder cannot be smuggled into the same incompressible phase equation. **PUBLISHED RESULT — THEORY**. A moving filled gap requires depth-integrated continuity ([Savina, 2021](https://doi.org/10.1016/j.jde.2020.09.005)); that global-gap result does not close N phases or a reservoir. | Conditionally coherent if v=b−Σhᵢ is explicitly nonmaterial geometric capacity or a separately modeled gas volume, and the transition between unfilled and filled columns has a pressure/contact law. It is not O2 under another name. |
| Evidence needed | Fill height, free-surface location, gas pressure, top-plate contact/adhesion, bottom wetting, and whether several materials stack or mix vertically | Proof the real or intended cell remains filled; phase list; whether gas is incompressible/compressible; reservoir connectivity and composition; b(x,y,t); both plate conditions | Meaning of v, connectivity/topology of partial fill, material–void pressure jump, gas law if any, plate contact, cavitation/air-entry rule, and reservoir coupling |
| Air/void semantics | Headspace is a physical gas or imposed-pressure environment above h; it is not automatically a planar conserved phase | Air may be one of the αᵢ phases with density/pressure/transport. Clear liquid is material. A pressure-free artistic void is incompatible with an otherwise incompressible filled mixture unless explicitly declared as a nonphysical approximation. | v may be geometric availability, a gas volume, or a cavitated region, but those alternatives require different equations and must not share a label |
| Plate press/release/pull semantics | Press first changes headspace until contact; after contact it needs squeeze flow or removal. Pull creates headspace and cannot create liquid. | The sum law requires lateral flux, source/sink, compressibility, or boundary exchange for every change in b. Press and pull are opposite signs of the same discrete volume balance. | Press may consume v before material displacement; at v=0 it becomes a filled squeeze problem. Pull may create v or draw reservoir material/gas according to a frozen rule. |
| Conserved quantities | Per-material areal volume and mass in h; pigment by carrier; gas only if modeled | Per-phase qᵢ=bαᵢ, material mass, pigment by carrier, domain-plus-reservoir inventories, and Σqᵢ−b residual | Per-material hᵢ and pigment; if void is gas, its mass as well; if void is geometric, only the exact volume partition Σhᵢ+v=b |
| Valid optical paths and normals | A top free-surface normal from h plus named internal pair interfaces if represented; gas path b−h | Plate normals and represented pairwise material interfaces only. No top free-surface normal follows from b or Σhᵢ=b. | Plate and represented material–material normals; material–void normal only if topology is represented. ∇Σhᵢ alone is insufficient when void is laterally interspersed rather than vertically overlying. |
| Candidate compatibility | A native; B/C require a free-surface reduction and are not the packet’s native versions | B native in low-aspect-ratio filled regimes; C possible with a generalized depth-integrated projection; A requires a new confined multiphase model | No candidate is native without an extra free-boundary/contact closure; A has partial-height affinity, B has confined-flow affinity, C needs both occupancy and momentum coupling |
| Blocking ambiguity | Whether/when the top plate contacts material and how N material heights compose | Which “void” is a phase, whether the gap is sealed, and exactly how the peripheral reservoir closes the sum law | Whether v has pressure/mass and how filled/unfilled transitions occur |

**Recommended occupancy disposition:** **OPEN DECISION**. Do not select O1, O2, or O3
from stills. For the explicit hypothesis under review, proceed analytically as O2 only
if “void” is replaced by a named, equation-bearing phase (for example a specified gas)
and all phases satisfy Σqᵢ=b. If void remains a nonmaterial remainder, call the model O3
and derive its contact/free-boundary closure. A clear liquid remains material in either
case. Vacuum/cavitation requires a phase-change or compressibility model and must not be
represented as zero-density incompressible pigment-free liquid.

**Decisions required before solver selection:** phase ontology and maximum N; prescribed
versus pressure-coupled/compliant b; boundary topology; finite versus imposed reservoir;
pressure/flux law; inflow composition; backflow; capacity; gas/material accounting;
boundary and plate work; wall wetting on both plates; phase-change/cavitation permission;
resolved/dispersed policy class; and P0 failure gates.

**Decisions that can remain abstract through the bake-off:** texture/buffer packing,
Rust types, precision, grid layout, linear-solver implementation, exact phase count above
the minimum test N, presentation mapping, and conversion threshold value—provided every
candidate exposes native diagnostics and the threshold is disabled or swept during
conservation/convergence tests.

**Relevant finding IDs:** BNI-001, BNI-002, BNI-003, BNI-004, BNI-006, BNI-007.

### Required depth-integrated closure

**PRODUCT REQUIREMENT**. For a gap-filled incompressible phase set, let αᵢ be the
depth-averaged volume fraction and qᵢ=bαᵢ the phase volume per planar area. The
candidate must state a discrete conservative update equivalent to

qᵢ(new) − qᵢ(old)
────────────────── + D·Fᵢ = Sᵢ + Γᵢ,
        Δt

with qᵢ ≥ 0, Σᵢqᵢ=b, and ΣᵢΓᵢ=0 for interphase transfers that preserve total
volume. Summing the exact same face fluxes must give

b(new) − b(old)
──────────────── + D·(ΣᵢFᵢ) = ΣᵢSᵢ.
       Δt

This is the discrete local form that must reduce to the moving-gap depth-integrated
constraint; the published uniform-gap relation ∇·u=−ḃ/b is a special continuum case
([Savina, 2021](https://doi.org/10.1016/j.jde.2020.09.005)). The cited
sharp-interface analysis does not establish this finite-volume form, arbitrary local b,
phase regularization, or source/reservoir discretization; those are requirements to
derive and verify.

**PRODUCT REQUIREMENT**. The discrete global audit for each phase must close domain,
reservoir, prescribed injection/removal, and any declared phase change:

Δ[Σcells A qᵢ + Qᵢ,reservoir] =
Δt[external injectionᵢ − external removalᵢ + declared conversionᵢ].

Boundary flux must be counted once with opposite signs in the domain and reservoir.
For constant intrinsic density, material mass is ρᵢqᵢ; for compressible gas the
conserved variable is its depth-integrated mass, not qᵢ alone. A phase-sum correction
or clipping event is a recorded source and cannot disappear into tolerance.

**PRODUCT REQUIREMENT**. Press/pull traces must obey the sign of the summed law. Where
∂t b<0, filled incompressible material needs net lateral divergence/outflow or an
explicit compressive storage term; where ∂t b>0, it needs net inflow, gas expansion,
phase change, or creation of a declared geometric remainder. A visually symmetric
radial displacement is not closure evidence.

**PRODUCT REQUIREMENT**. Each candidate must publish a transport ledger:

- phase-volume face flux Fᵢ, including numerical regularization/diffusion;
- physical mass flux ΣᵢρᵢFᵢ, or its compressible analogue;
- the flux used to move momentum or the constitutive depth-flux unknown;
- pigment amount qᵢcᵢk and the carrier flux used to move it, plus declared
  within-carrier diffusion; and
- source, boundary, correction, resolved/dispersed conversion, and phase-change terms.

**PUBLISHED RESULT — NUMERICAL PRACTICE**. Mirjalili and Mani show for their two-phase
second-order method that phase-field mass flux must appear in conservative momentum
transport to obtain their reported momentum/kinetic-energy properties
([2021](https://arxiv.org/abs/1912.10096)); the result does not prescribe a Darcy or
thin-film momentum equation, moving-gap work, or pigment flux. The candidate-specific
ledger is therefore mandatory rather than copied from that paper.

### Reservoir specification and work accounting

**OPEN DECISION**. A peripheral reservoir must specify all of the following before any
common press/pull trace is meaningful:

| Reservoir item | Minimum frozen statement | Diagnostic that must close |
|---|---|---|
| Geometry/topology | Which boundary segments connect to which reservoir compartments; whether all phases can reach them; dead zones and obstacles | Connectivity diagram and per-segment signed flux |
| Pressure/flux law | Imposed pressure, imposed total flux, impedance, or coupled finite-reservoir relation; gauge and capillary jump | Native pressure/flux residual and integral response |
| Inflow composition | αᵢ or mass fractions, pigment concentrations, temperature if used, and how unavailable phases behave | Per-phase/pigment inflow inventory and phase-sum error |
| Backflow | Whether outflow can reverse; which state is applied on reversal; interface and traction treatment | Reversal trace with no unrecorded phase creation or energy growth |
| Capacity/compliance | Infinite bath, finite Qᵢ,reservoir, gas cushion, or compliant chamber; pressure–volume relation | Reservoir state and domain-plus-reservoir conservation |
| Gas/material accounting | Whether gas is stored, vented, dissolved, compressed, or absent; whether clear liquid is a phase | Per-substance mass/volume balance |
| Boundary work | Sign convention and discrete pressure/traction/chemical-energy flux; work of imposed sources | Energy/work ledger consistent with native closure |

**PUBLISHED RESULT — NUMERICAL PRACTICE**. Energy-stable, reduction-consistent
N-phase open conditions exist for a particular incompressible phase-field/Navier–Stokes
formulation and include explicit treatment of backflow
([Yang and Dong, 2018](https://arxiv.org/abs/1711.04364)). That source does not establish
a finite reservoir, imposed composition for arbitrary inflow, Darcy/Brinkman work, or
phase-change behavior here. It demonstrates why “open boundary” is not a universal
zero-gradient condition.

**PRODUCT REQUIREMENT**. For a prescribed moving top plate, use and document a sign
convention in which the pressure part of work done on the fluid is tested against
−∫Ω p ∂t b dA; pressing (∂t b<0) is then positive pressure work for positive p.
Any compliance changes b from prescribed data to an unknown coupled to structural
energy and is a separate closure. Boundary pressure/traction work and source chemical
or kinetic energy must be derived for the candidate’s native equations; no common
energy scalar should be synthesized where the model has no such budget.

## ThinLayerOpticalState coherence

| Semantic field | Coherent across occupancy models? | Candidate-specific meaning or absence | Required revision/test | Finding IDs |
|---|---|---|---|---|
| Stable material identities | Yes as semantic IDs, if void/gas/clear-liquid ontology is frozen | A may have one carrier unless extended; B/C may expose N phase IDs. A passive geometric remainder is not a material ID. | Phase permutation, same-optics/different-material test, absence/reintroduction test | BNI-001, BNI-004 |
| Resolved thicknesses/fractions | Only with units and occupancy basis: hᵢ or qᵢ are length; αᵢ are fractions | O1 requires relation to h; O2 requires Σqᵢ=b; O3 requires Σhᵢ+v=b. A/B/C may store different variables. | Export value, basis, reconstruction, correction history, and closure residual | BNI-003, BNI-008 |
| Curvature/interfaces | No universal scalar curvature | A native top free surface may lack material-pair curvature; B/C phase methods may expose pairwise curvature; O2 has no top free surface | Every interface names both media and dimensional curvature basis; static pair tests and ambiguity rejection | BNI-004, BNI-008 |
| Carrier-bound pigment | Yes as amount attached to a material, not as free RGB | A’s pigment source supports a single-film carrier in published work; multiphase cross-carrier behavior is an extension. B/C must use candidate-native phase flux. | Export pigment amount and concentration separately; carrier absence/removal and flux-ledger tests | BNI-005 |
| Gap and occupied thickness | Gap b is common apparatus data; occupied thickness is occupancy-specific | In O2 occupied=b by constraint; in O1 it is h; in O3 it is Σhᵢ. C may not represent it unless coupled. | Press/pull cycle, cellwise and integrated residual, and explicit NotRepresentable if uncoupled | BNI-001, BNI-003, BNI-007 |
| Plate/surface/interface normals | Plate normals are derivable from named plate geometry; other normals are not common | A may export top free-surface normal; B O2 only pairwise interfaces and plate normals; C only represented phase interfaces; no candidate gets a generic “effective normal” | Tagged InterfaceKind and media pair; evaluator rejects wrong-kind substitution | BNI-008 |
| Resolved/dispersed populations | Only as a partial representation with conserved material moments | Population statistics do not identify exact interface topology or individual normals; conversion may be absent in a prototype | Separate resolved and dispersed volume/mass, size moments, conversion ledger, hysteresis, and disabled-conversion convergence run | BNI-006, BNI-008 |
| Per-material optics | Coherent as parameter provenance, not proof of geometric path | Same optical constants may apply, but vertical order, meniscus, and path topology can be unavailable to a depth average | Offline equal-totals/different-order counterexample; linear-path monotonicity; no renderer invention | BNI-001, BNI-008 |

**Is a candidate-neutral semantic export possible without forcing incompatible physics?**
Yes, as a tagged partial record, not as one mandatory dense struct. Conceptually every
field should be one of Present(value, units, physical basis, media pair where relevant,
resolution/provenance), NotRepresentable(reason), NotApplicable(reason), or
NotResolved(reason). This is a planning schema, not a Rust/API approval.

**Which fields may be not representable rather than synthesized?**

- Candidate A native single-film state: N-way material-pair topology, internal
  pairwise curvature, confined material–void fronts, and reservoir pressure may be
  NotRepresentable.
- Candidate B filled depth average: top free-surface height/normal, exact vertical
  order, and 3D meniscus geometry may be NotApplicable or NotRepresentable.
- Candidate C without a proven occupancy coupling: material path thickness, void
  remainder, plate-work state, and gap-driven flux must be NotRepresentable; this is a
  P0 eligibility failure, not a favorable NE.
- Every candidate: subgrid individual-interface normals, untracked wall films, exact
  vertical ordering, cavitation state, or gas pressure may be NotResolved or
  NotRepresentable when the native model lacks them.

**Which storage, Rust type, precision, and resolved/dispersed conversion choices should
remain undecided?** All remain undecided through literature review: texture versus
buffer storage, N versus N−1 independent fields, packing, precision, grid, GPU pass
layout, interface encoding, population representation, and conversion threshold. The
semantic units, conservation basis, missingness variants, media-pair identity, and
diagnostic provenance must be frozen first.

## Three-candidate comparison

Assessments below concern eligibility for the same frozen physical problem, not a
ranking. “Native” means present in the cited model family without the project’s
unpublished occupancy extensions.

| Technical field | Candidate A — thin-film height | Candidate B — variable-gap Hele–Shaw | Candidate C — 2D incompressible challenger |
|---|---|---|---|
| Native physical regime | **PUBLISHED RESULT — NUMERICAL PRACTICE**. A viscous free-surface thin film driven by potentials/capillarity in Vantzos et al.; a height-field watercolor film with pigment in Herson et al. ([2018](https://doi.org/10.1145/3272127.3275086); [2026](https://doi.org/10.1111/cgf.70416)). Neither source establishes a filled upper plate. | **PUBLISHED RESULT — THEORY**. Low-aspect-ratio confined flow with Darcy drag; Brinkman is a separate refinement adding in-plane stress ([Nagel and Gallaire, 2013](https://arxiv.org/abs/1303.5621)). This does not establish inertia or arbitrary local gap motion. | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Planar incompressible momentum coupled to conservative phases is credible in the cited constant-volume formulation ([Mirjalili and Mani, 2021](https://arxiv.org/abs/1912.10096)). It does not establish depth integration or plate work. |
| Required state | h or conservative film/material heights, native local flux/update, potential/gravity, free-surface capillarity, pigment; plus any declared contact/phase extension | b, q=b u or native depth flux, pressure, qᵢ=bαᵢ, phase chemical/regularization state, material properties, pigment, boundary/reservoir state; Brinkman adds in-plane stress operators | Areal mass, q or u with a generalized variable-gap constraint, pressure, qᵢ, consistent momentum flux, interface force, pigment, b, reservoir state; ordinary color/height auxiliaries are insufficient |
| Occupancy compatibility | Native O1. O2/O3 confinement changes its geometry and equations. | Native affinity to O2; O3 needs a material–void front/free-boundary closure; O1 is a different reduction. | Constant-b O2 can be compatible; variable-b O2 requires ∂t b + ∇·q = sources. O1/O3 require additional free-boundary state. |
| Conserved quantities | Published mass/height guarantee is scheme-specific ([Vantzos et al., 2018](https://doi.org/10.1145/3272127.3275086)); N material amounts, reservoir exchange, and gap sum are extensions. | Per-phase qᵢ, material mass, pigment, total gap volume, and domain-plus-reservoir inventories; two-phase Darcy–Cahn–Hilliard mass/energy results are source-specific ([Feng and Wise, 2012](https://arxiv.org/abs/1105.1148)). | Phase mass and momentum can be jointly conservative with a consistent flux in the named method ([Mirjalili and Mani, 2021](https://arxiv.org/abs/1912.10096)); moving-gap volume and reservoir inventories are additional. |
| Density/viscosity/property contrasts | No packet source establishes N immiscible density/viscosity contrasts in the thin-film scheme. Treat as NE until formulated and tested. | Unequal-density two-phase Hele–Shaw–Cahn–Hilliard theory exists ([Dedè, Garcke, and Lam, 2017](https://arxiv.org/abs/1701.05070)); it does not establish N-way interpolation, local b, bounds, or this discretization. | Requires property interpolation from phase state and the same physical mass flux in momentum. Report contrast sweep; the cited robust cases do not transfer to another discretization ([Mirjalili and Mani, 2021](https://arxiv.org/abs/1912.10096)). |
| Surface tension | Native top free-surface capillarity; pairwise N-phase tensions and triple junctions are an unpublished extension here. | Pairwise diffuse or sharp force must balance pressure and native drag/stress. Darcy–Cahn–Hilliard energy results do not prescribe the project force ([Feng and Wise, 2012](https://arxiv.org/abs/1105.1148)). | Candidate-native pairwise force is possible. The energy-based model’s reported advantage is limited to tested two-phase second-order methods ([Mirjalili et al., 2023](https://arxiv.org/abs/2205.05835)); N-phase equilibrium needs separate evidence. |
| Wetting/contact angles | Bottom contact line may be part of film physics; top-plate contact and adhesion are extra closures. | Both plates can affect confined menisci; a depth average needs a stated reduction. Dong’s reduction-consistent wall condition is for a named N-phase diffuse-interface model and static contact angles ([2017](https://arxiv.org/abs/1610.10090)), not automatically this gap average. | Planar side-wall contact conditions do not represent both confining plates. If plate wetting enters depth-averaged force/pressure, derive it and test absence reduction. |
| N-phase behavior/reduction | Not native in cited A sources. Multiple pigment colors in one h do not qualify. | Possible only with a selected N-phase method whose bulk, mobility, force, open boundary, and wall conditions reduce together. No packet source proves the assembled combination. | Credible in one published second-order N-phase method ([Mirjalili and Mani, 2024](https://doi.org/10.1016/j.jcp.2023.112657)); that does not prove compatibility with C’s variable-gap projection or reservoir. |
| Air/void | Native h has external headspace, usually passive. In-plane bubbles/gas pressure are not native. | Air can be a modeled phase; gas compressibility, wall films, and venting remain separate. Artistic void cannot enter Darcy pressure without a declared approximation. | Air can be a phase in the N-phase momentum model; a passive void remainder changes mass, pressure, divergence, and optics and is not equivalent. |
| Variable gap | A ceiling texture is not coupling. Eligibility under O2 requires the summed qᵢ law, upper-plate contact, and reservoir exchange, which substantially changes A. | Native strength only after b enters volume balance, mobility/drag, capillary pressure or transverse curvature as applicable, boundary flux, and work. Fixed variable-depth results ([Thompson, Juel, and Hazel, 2014](https://doi.org/10.1017/jfm.2014.100)) do not establish local time-varying actuation. | Replace ordinary constant-depth projection with a generalized constraint using q=b u or equivalent and couple momentum/energy to b. An auxiliary render height alone is a P0 failure. |
| Filaments/droplets | Supports film spreading/dripping in cited regimes; confined immiscible filaments and gas displacement are unestablished. | Can represent pressure-driven interfaces/fingering in appropriate regimes; published radial/finger configurations do not establish crowded N-phase marbling ([Zheng, Kim, and Stone, 2015](https://doi.org/10.1103/PhysRevLett.115.174501)). | Can advect/stretch interfaces with planar momentum; thickness-bearing filaments, wall films, and resolved/dispersed transfer remain additional models. |
| Numerical risks | Fourth-order stiffness, dry-region/contact treatment, positivity intervention, and an extension becoming a different solver. Published nonnegativity belongs to the cited local scheme ([Vantzos et al., 2018](https://doi.org/10.1145/3272127.3275086)). | Pressure/phase coupling, phase leakage, changing-gap stiffness, boundary backflow, mobility degeneracy, and pressure–surface-force imbalance. | Projection/phase flux inconsistency, artificial kinetic energy, property-jump instability, detached occupancy, and pressure residual under variable b. |
| Parasitic-current risks/tests | Pairwise extension: static pair interface/drop, top/bottom contact line, and dry-film equilibrium. Native single-film capillary rest still needs height/flux drift. | Static planar interface, drop, triple junction, contact angle on both plates, and reservoir-adjacent interface; measure native flux and pressure residual. | Static drop/multidrop/triple junction/wall tests; measure velocity, kinetic energy, pressure, and phase drift. Lower spurious current reported for one force comparison is not universal ([Mirjalili et al., 2023](https://arxiv.org/abs/2205.05835)). |
| Interface-resolution/convergence needs | Vary grid and time step; for any diffuse material extension also vary width and mobility independently. Dry-film/contact regularization needs its own sweep. | Vary grid, time, interface width, mobility, nonlinear/pressure tolerances, gap slope/rate, reservoir distance/capacity, and boundary model. Binary M∝ε² asymptotics are not an N-phase prescription ([Magaletti et al., 2013](https://doi.org/10.1017/jfm.2012.461)). | Vary grid, time, phase width/mobility, projection tolerance, density ratio, b amplitude/rate, and reservoir boundary. Demonstrate expected order with manufactured forcing where possible ([Roache, 2002](https://doi.org/10.1115/1.1436090)); MMS does not validate model physics. |
| GPU iteration character | Record actual local passes/substeps and convergence/correction events. The cited real-time result on its reported hardware is not a project performance prediction ([Vantzos et al., 2018](https://doi.org/10.1145/3272127.3275086)). | Record closure-qualified pressure, phase, and nonlinear iterations/residuals. Darcy, Brinkman, and inertia cannot share an unlabeled count. No prediction is made. | Record projection, phase, momentum, and occupancy iterations/substeps/residuals. No prediction is made. |
| GPU memory/traffic character | Inventory h/qᵢ, flux, potential, interface and pigment fields by format and lifetime; do not infer compactness before N extension. | Inventory b, q/pressure, qᵢ, chemical/regularization, pairwise or reconstructed interface, pigment, and reservoir fields; measure traffic separately for each closure. | Inventory areal mass/momentum, pressure, qᵢ, interface, pigment, b/occupancy, and solver workspaces. Measurements only; no hardware forecast. |
| Expected phenomena | Within cited native regime: viscous free-surface spreading, thickness response, gravity/potential response, and film pigment transport ([Vantzos et al., 2018](https://doi.org/10.1145/3272127.3275086); [Herson et al., 2026](https://doi.org/10.1111/cgf.70416)). | Within declared low-Re closure: confined pressure-driven displacement and gap-dependent mobility; Brinkman adds in-plane stress effects ([Nagel and Gallaire, 2013](https://arxiv.org/abs/1303.5621)). | Within declared momentum formulation: lateral momentum and conservative phase transport; the cited consistent scheme’s guarantees remain formulation-specific ([Mirjalili and Mani, 2021](https://arxiv.org/abs/1912.10096)). |
| Phenomena not supported without extensions | Filled-cell squeeze flow, N immiscible materials, upper-plate wetting, reservoir press/pull, explicit gas, or lateral inertial vocabulary | Convective inertia from Brinkman alone, arbitrary local lifting equivalence, N-phase validity, gas/compliance/reservoir behavior, or wall-film physics | Vertical topology, top free surface, coherent variable-gap volume/work, confined plate wetting, reservoir behavior, or thickness-bearing optics |
| Structurally unable to meet a P0 requirement? | Native cited A: yes for gap-filled N-phase P0. A reformulated conservative confined extension may be tested, but must be labeled a new formulation and loses inherited guarantees. | Not shown structurally unable, but ineligible until occupancy, reservoir, N-phase, and one momentum closure are frozen. | Native constant-depth C: yes for variable-gap P0. A generalized depth-integrated C may be eligible after conservation/work derivation. |
| Relevant finding IDs | BNI-003, BNI-005, BNI-006, BNI-007, BNI-009, BNI-014 | BNI-001–BNI-007, BNI-009, BNI-010, BNI-014 | BNI-003–BNI-010, BNI-012, BNI-014 |

### Candidate-native state and eligibility gate

| Candidate | Minimum native state that must remain native | Eligibility equation or evidence | Explicitly not a common required state |
|---|---|---|---|
| A | Conservative film/material heights, its own local flux/update, free-surface energy/force, dry/contact treatment, pigment | If entered under O1: close h and materials. If entered under O2/O3: derive qᵢ, gap/contact, pressure/flux and reservoir laws and label the extension; pass P0 before cards. | Darcy pressure, planar momentum, or fabricated internal pairwise normals |
| B | b, depth flux q, pressure/potential, qᵢ, chosen interface variables, native residuals, reservoir boundary state | Exact summed moving-gap law and one named Darcy/Brinkman/inertial closure; phase and boundary reduction; plate/boundary work | Free-surface h, convective inertia when absent, or a universal velocity residual |
| C | Areal momentum or native momentum variable, pressure, qᵢ, phase mass flux, pairwise force, b and reservoir state | Generalized variable-gap projection and same mass flux in phase/density/momentum; work/cycle closure | Film mobility, Darcy potential, or optical height unconnected to volume |

### Candidate B closure assessment

**PUBLISHED RESULT — THEORY**. Darcy depth averaging supplies pressure-gradient flux
with plate drag in its low-aspect-ratio, low-inertia regime. Brinkman adds in-plane
viscous stress and changed radial-fingering predictions in Nagel and Gallaire’s model
([2013](https://arxiv.org/abs/1303.5621)); it does not add convective inertia, gas
compressibility, reservoir dynamics, wall films, or arbitrary local gap validity.
Global lifting can change radial instability in a two-fluid experiment/theory
([Zheng et al., 2015](https://doi.org/10.1103/PhysRevLett.115.174501)); that source does
not establish local press/pull equivalence or a material-filled N-phase cell.

| Closure axis | What changes | Fair protocol treatment |
|---|---|---|
| Darcy versus Brinkman | Momentum/flux operator and boundary conditions; Brinkman adds in-plane stress | May share a pre-scored feasibility harness, but must be separately named and reported. Only one frozen variant may represent B in a three-way scored round unless the candidate count and budgets are revised. |
| Inertial extension | Adds unsteady and/or convective momentum with new nondimensional validity, initial/boundary data, stability, and work terms | Treat as a materially separate candidate or a separately budgeted later round, not as an on-demand B tuning switch. |
| Film closure | Residual wall film after invasion or free-surface film changes saturation, mass, mobility, and optics | Separate physical submodel; not implied by Darcy or Brinkman. Freeze off or derive and test it for all relevant traces. |
| Gas closure | Incompressible gas phase, compressible gas, imposed-pressure void, and cavitation have different storage and pressure laws | Choose one ontology before phase count and pull traces; do not let B alone gain a flexible gas interpretation. |
| Compliance | Prescribed b versus b coupled to pressure/structure changes unknowns and energy | Separate apparatus model and research round unless the common apparatus requires it. |
| Reservoir closure | Boundary pressure, impedance, capacity, composition, and backflow determine global solvability and inventory | Common apparatus decision, not a B-specific tuning choice. Candidate-native numerical boundary conditions may differ but must realize the same frozen reservoir law. |

**Assessment:** Darcy and Brinkman are closure-qualified variants that cannot have their
best results pooled. An inertial extension is a materially different momentum candidate.
Film, gas, compliance, and reservoir choices are orthogonal closure axes, not free
features. The scored protocol must either freeze one B combination before implementation
or expand the candidate set, tuning budget, and sensitivity analysis explicitly. This
assessment does not choose which closure is physically correct; the necessary regime
and apparatus evidence is missing.

## N-phase admissibility and phase absence

**PRODUCT REQUIREMENT**. An eligible N-phase formulation must pass all of these checks
as one coupled system, not by assembling unrelated favorable citations:

1. Pointwise simplex closure: Σᵢαᵢ=1 for O2 (or the declared O3 partition), with
   nonnegative bounded qᵢ and every correction recorded.
2. Conservation of each material amount through advection, phase regularization,
   sources, boundaries, and resolved/dispersed conversion.
3. Permutation symmetry: relabeling material data and initial fields relabels the
   solution and diagnostics without changing unlabeled observables.
4. Reduction consistency: an absent phase remains absent, the present-phase equations,
   surface force, mobility, wall law, open boundary, and reservoir composition reduce
   to the lower-phase system, and no fictitious wetting film appears.
5. Pairwise surface-tension admissibility: σᵢⱼ=σⱼᵢ≥0, σᵢᵢ=0; the chosen free-energy
   or force coefficients must be well posed on the phase simplex; and every allowed
   triple must have a declared Neumann-balance or complete-wetting interpretation.
6. Mobility admissibility: the candidate states whether mobility is scalar, pairwise,
   or a matrix; demonstrates nonnegative dissipation or the native stability property;
   makes phase-sum flux zero; and preserves absence.
7. Wall reduction: both confining plates and planar boundaries use material-pair wall
   data that reduce with phase absence; static, dynamic, hysteretic, and adhesive
   contact are not interchangeable.
8. Interface controls: every εᵢⱼ, mobility/Peclet definition, Cahn number, and
   time-step restriction is declared and swept; morphology cannot be scored from one
   numerically convenient interface thickness.

**PUBLISHED RESULT — NUMERICAL PRACTICE**. Dong shows that reduction constraints
restrict the N-phase free energy and boundary conditions, and notes the difficulty of
constructing fully consistent free energies for arbitrary pairwise surface tensions
([2017](https://arxiv.org/abs/1610.10090)); that formulation does not establish
compatibility with Mirjalili and Mani’s second-order force or the project’s gap average.
Mirjalili and Mani demonstrate a symmetric, conservative, reduction-consistent
second-order N-phase scheme and show a pairwise interface-width/surface-tension
condition for their triple-junction equilibrium
([2024](https://doi.org/10.1016/j.jcp.2023.112657)); it does not make arbitrary
pairwise data, wall conditions, reservoirs, or moving gaps valid.

**PUBLISHED RESULT — THEORY**. Magaletti et al. derive mobility proportional to the
square of diffuse thickness for the sharp-interface limit of their binary
Cahn–Hilliard/Navier–Stokes scaling
([2013](https://doi.org/10.1017/jfm.2012.461)). That result does not transfer unchanged
to second-order conservative phase fields, N-phase mobility matrices, Darcy flow,
contact lines, or artistic interface widths. Each candidate must define its own Cahn
and Peclet numbers and demonstrate a convergence path rather than borrow a universal
cells-per-interface rule.

## Required numerical verification and validation matrix

| Gate | Minimum test | Quantities and acceptance form | Source boundary |
|---|---|---|---|
| Manufactured equations | Smooth nontrivial b(x,y,t), qᵢ, pressure/flux, sources, and boundary data manufactured separately for each native PDE; include variable density/property interpolation | Observed grid/time order for qᵢ, summed gap residual, native flux/velocity, pressure up to gauge, pigment, and any chemical variable | **PUBLISHED RESULT — NUMERICAL PRACTICE**. MMS with refinement can verify code/order ([Roache, 2002](https://doi.org/10.1115/1.1436090)); it does not validate physical closure. |
| Geometric conservation | Uniform αᵢ and pigment concentration under a prescribed changing b with exact matching source/boundary flux; zero-physics mesh/gap cycle | Constant-state preservation; cellwise and global summed residual; no spurious velocity/flux | Moving-gap continuum constraint is supported only in narrower geometry by [Savina, 2021](https://doi.org/10.1016/j.jde.2020.09.005); the discrete test is project-required. |
| Closed conservation | Periodic/no-flux advection, press/release cycle with b returning exactly, and material injection/removal | Per-phase volume/mass, phase sum, pigment by carrier, corrections, and domain total | Scheme-specific conservation exists in [Feng and Wise, 2012](https://arxiv.org/abs/1105.1148) and [Mirjalili and Mani, 2024](https://doi.org/10.1016/j.jcp.2023.112657); neither certifies another scheme. |
| Reservoir/boundary | One-way outflow, reversal/backflow, interface crossing, phase absent at inflow, finite-capacity fill/depletion, and a complete press–hold–release–pull cycle | Domain/reservoir/source inventory; composition; pressure/flux residual; boundary work; reduction; no unrecorded correction | Yang and Dong test a named energy-stable/reduction-consistent open-boundary family ([2018](https://arxiv.org/abs/1711.04364)); it is not the project reservoir. |
| Binary equilibrium | Planar interface and static drop at multiple radii/orientations | Laplace pressure appropriate to native model, interface profile/width, phase drift, max/RMS parasitic velocity or flux, energy/native residual | The surface-force comparison in [Mirjalili et al., 2023](https://arxiv.org/abs/2205.05835) is two-phase and method-specific. |
| N-phase equilibrium | Embedded binary interface with extra absent phases; three-phase tessellation/junction; unequal admissible tensions; complete-wetting case | Fictitious phase, angles/force balance, pressure, bounds, symmetry under all relabelings, N-to-M identity | Mirjalili and Mani report such N-phase properties for their scheme ([2024](https://doi.org/10.1016/j.jcp.2023.112657)); it does not validate a project adapter. |
| Wall/contact | Static drop/interface on each plate separately and together; every phase absent in turn; optional advancing/receding trace only if dynamics selected | Equilibrium angle, wall mass drift, fictitious films, force/flux, reduction, hysteresis loop if modeled | Dong’s wall condition is reduction-consistent for its named formulation and static angles ([2017](https://arxiv.org/abs/1610.10090)); it does not establish two-depth-averaged-plate dynamics. |
| Consistent transport | Uniform drop translation; dense/light phase translation; pigment confined to present carrier; source and boundary crossing | Momentum/flux and kinetic/native energy error, phase shape/amount, scalar leakage, mass-flux equality | Consistent momentum and scalar corrections are formulation-specific ([Mirjalili and Mani, 2021](https://arxiv.org/abs/1912.10096); [Mirjalili et al., 2022](https://web.stanford.edu/group/ctr/ResBriefs/2022/15_Mirjalili.pdf)). |
| Topology | Two interfaces approach over multiple initial film thicknesses, ε, grids, and mobilities; repeat with merger disabled/prescribed where possible | Film thickness at merger, mass, timing convergence, force spike, classification as resolved/prescribed/numerical | Diffuse thickness can cause premature merger in a disparate-scale drainage problem ([Yue et al., 2006](https://doi.org/10.1063/1.2364144)); that result does not set a project threshold. |
| Resolved/dispersed | One resolved drop shrinks across threshold and a population grows back; repeated near threshold | Exact phase volume/mass and pigment moments, count/size moments, hysteresis events, no double counting | No retained packet source establishes this conversion; it remains a project model requiring its own tests. |
| Variable-gap analytic/symmetry | Constant/global lifting solution, radial prescribed press in a regime with a reference solution, and asymmetric local b MMS | Volume law, radial/asymmetry error, pressure/flux, plate work, cycle residual | Global lifting experiments/theory show gap-controlled radial behavior only in their two-fluid setup ([Zheng et al., 2015](https://doi.org/10.1103/PhysRevLett.115.174501)); they do not validate local actuation. |
| Convergence envelope | At least three asymptotic levels where feasible for grid, Δt, ε, mobility/Peclet, pressure/phase tolerances, reservoir distance/capacity, and domain size; vary one axis and include coupled refinement paths | Observed order where expected; otherwise plateau/trend and uncertainty for conserved amount, shape, pressure, parasitic motion, topology time, and card diagnostics | Binary sharp-interface scaling is source-specific ([Magaletti et al., 2013](https://doi.org/10.1017/jfm.2012.461)); no universal ε/Δx is accepted. |

**PRODUCT REQUIREMENT**. P0 numerical gates precede optical scoring. Failure of
conservation, phase bounds, reduction, variable-gap closure, or stable rest is not an
optical NE and cannot be offset by morphology points.

## Bake-off fairness

| Protocol element | Supported / Concern / Blocking issue | Required change | Finding IDs |
|---|---|---|---|
| Common apparatus | Blocking issue | Freeze exactly one occupancy ontology, b prescription/compliance choice, phase list, wall law, and fully specified reservoir before implementation. | BNI-001, BNI-002, BNI-003 |
| Candidate-native internal state | Supported | Preserve native pressure/flux/momentum, interface variables, residuals, and energy where defined; require only common physical meaning and audits. | BNI-007, BNI-010 |
| Common semantic exports | Concern | Use typed partial exports and reason-coded absence; a P0 field that is not representable fails eligibility rather than being synthesized. | BNI-008 |
| Common command traces | Blocking issue | Replace command-name equality with frozen b(x,y,t), source/boundary histories, forces/work, initial inventories, and reservoir response. An adapter must log any clamp and show equal physical impulse/volume/work where meaningful. | BNI-002, BNI-003, BNI-010 |
| Candidate-specific stable time steps/iterations | Supported | Permit native choices, but require convergence, residual histories, stable-step limits, corrections, and physical observation times. | BNI-009, BNI-010 |
| Five engineer-day tuning allowance | Concern | Place eligibility/verification outside aesthetic tuning; run a non-scored feasibility phase; treat incompleteness as NE with cause, not solver inferiority. | BNI-014 |
| One global set plus one preset per card | Concern | Keep as an anti-overfit rule only after defining dimensionless material/control ranges; record sensitivity and do not let presets change ontology, ε policy, reservoir, or closure. | BNI-010, BNI-014 |
| Common optical evaluator | Concern | Freeze only after typed export audit. Score raw state and linear optics separately; disable stages requiring unavailable geometry. Never synthesize surfaces. | BNI-008, BNI-011 |
| Missing evidence reported as NE | Concern | Distinguish NE (not evaluated/missing), N/A (diagnostic mathematically inapplicable), NotRepresentable (state absent), and P0 Fail. Preserve denominators and score vectors; no favorable zero or renormalization. | BNI-008, BNI-010 |
| 100-point categories and weights | Blocking issue | Use mandatory P0 gates plus unaggregated evidence first. Review correlation/double counting, predeclare anchors, and publish weight sensitivity before any total is interpreted. | BNI-010, BNI-011 |
| One named GPU and provenance | Supported as a measurement protocol only | Record adapter/backend/driver/toolchain/commit/dirty state, native fields/formats, passes, iterations, stable substeps, allocations, and measured versus estimated traffic. Do not predict or extrapolate. | BNI-009, BNI-014 |

**Does any shared field, command adapter, evaluator stage, or rubric weight favor one
candidate?** Yes. Mandatory free-surface height/normal favors A; mandatory Darcy
pressure/flux favors B; mandatory ordinary divergence/kinetic energy favors C. A common
gap texture without a summed conservation law favors candidates that can use it
cosmetically. A single ε, cells-per-interface, time step, or iteration budget favors the
formulation whose parameter that number resembles. Meniscus/refraction stages favor
models that export a surface even if another model correctly declares it
unrepresentable. The current morphology/optics weights can double count the same
interface cue and compensate for P0 failure.

**What must be frozen before implementation?**

- occupancy and phase ontology, including gas/clear liquid/cavitation/artistic void;
- b(x,y,t), plate work convention, compliance choice, and wall/contact assumptions;
- reservoir topology, pressure/flux, composition, backflow, capacity, and inventories;
- closure-qualified A/B/C continuum equations and eligibility gates;
- material properties and admissible surface/wall data;
- physical initial states, source/boundary histories, observation windows, and
  dimensionless control ranges;
- conservation, bounds, reduction, equilibrium, convergence, and P0 thresholds;
- typed export semantics and evaluator behavior on missing fields; and
- NE/N/A/NotRepresentable/P0-Fail rules, score anchors, and weight sensitivity plan.

**What may remain candidate-native?** Discretization, pressure/flux/momentum variable,
phase-field family, N versus N−1 storage, surface-force representation, solvers and
tolerances subject to convergence, stable Δt/substeps, field packing/precision,
residual/energy diagnostics, and GPU pass graph.

## Scene discrimination

| Card or scene | Strong / Weak / Confounded discriminator | What it discriminates | Required revision or added trace | Finding IDs |
|---|---|---|---|---|
| Card 1 — Cellular emulsion | Confounded | N-phase bounds/reduction, scale retention, coalescence policy, resolved/dispersed accounting | Run optics off; phase permutation/absence; size-band conservation; classify every merger; conversion disabled and enabled | BNI-004, BNI-006, BNI-011 |
| Card 2 — Clear refractive orbs | Weak/confounded for momentum; useful for state/optics | Inclusion amount, legitimate path/normals, deformation/recovery | Force cessation and reversal; grid/ε recovery trace; linear calibration grid; explicit gas versus clear-liquid identity | BNI-001, BNI-008, BNI-011 |
| Card 3 — Radial plate pressure | Strong only after apparatus closure | Variable-gap continuity, pressure/flux, reservoir, symmetry, work, settling | Press–hold–release–pull full cycle; local and integrated residual; boundary composition/flux; plate and boundary work | BNI-002, BNI-003, BNI-007, BNI-011 |
| Card 4 — Stretched marbling | Strong but resolution-confounded | Advective/momentum vocabulary, viscosity response, interface transport, breakup | Cessation/reversal; material per width band; ε/grid/time convergence; no conversion during reference sweep | BNI-005, BNI-006, BNI-009 |
| Card 5 — Saturated subtractive projection | Weak for momentum; strong for pigment/optical contract | Carrier flux/leakage and path-length monotonicity | Transport and conservation scored before optics; linear output; bloom/tone map off; carrier absence/removal | BNI-005, BNI-008, BNI-011 |
| Multiscale droplets | Confounded | Grid/interface/population representation and phase conservation | Fixed physical size bands across grids; explicit under-resolved band; two-way conversion ledger | BNI-006, BNI-009 |
| Coalescence | Confounded | Native/prescribed/numerical topology policy and capillary response | Initial film/ε/grid/mobility sweep; report merger criterion and film thickness. Diffuse interfaces may merge prematurely in a different drainage geometry ([Yue et al., 2006](https://doi.org/10.1063/1.2364144)); that does not set desired timing here. | BNI-006, BNI-011 |
| Immiscible contact | Strong | Bounds, leakage, pairwise tension, reduction, consistent flux | Embed binary pair in N phases; shear/reversal; absent-phase magnitude; mass/momentum/pigment flux audit | BNI-004, BNI-005 |
| Void displacement | Blocking/confounded until ontology fixed | Gas/material pressure and volume displacement, or clear-liquid transport | Run separately for named gas, clear liquid, and geometric remainder only if each has equations; never compare them as one scene | BNI-001, BNI-002 |
| Plate press/release | Strong after reservoir freeze | Gap continuity, boundary flux, work, closure response, rest | Add pull and repeat cycle; vary ramp/hold but preserve physical b history; report domain-plus-reservoir balance | BNI-002, BNI-003, BNI-007 |
| Interface stretching | Strong | Momentum/flux, viscosity, consistent phase transport, numerical breakup | Cessation/reversal, interface and material width bands, convergence, energy/native flux residual | BNI-005, BNI-006, BNI-009 |
| Carrier-bound pigment | Strong for scalar consistency, weak for solver family alone | Carrier flux, diffusion, leakage, source/removal | Carrier phase absent/removal; boundary/reservoir crossing; same phase flux; amount and concentration separately | BNI-005 |
| Subtractive overlap | Weak momentum control | Optical path and absorption monotonicity | Prescribed analytic qᵢ fields independent of solver; score linear transmittance only, then use as evaluator calibration | BNI-008, BNI-011 |
| Clear refraction | Weak momentum control | Tagged normal/path semantics and evaluator calibration | Use analytic geometry offline; candidate run only after deformation/recovery; explicit NotRepresentable outcome | BNI-008, BNI-011 |
| Stable rest | Strong mandatory gate | Pressure/surface-force balance, phase drift, numerical energy/flux, boundary equilibrium | Planar/drop/triple/wall/rest cases; max/RMS motion and long-time convergence; reservoir-adjacent rest | BNI-004, BNI-009, BNI-011 |

**Should press/pull, forcing cessation/reversal, reduction consistency, interface
stretching, or equilibrium parasitic-velocity tests receive separate mandatory
evidence?** Yes. Press–hold–release–pull cycle closure, cessation/reversal, N-to-M
reduction, stretching material accounting, and equilibrium parasitic motion should be
P0/P1 evidence gates outside the weighted visual total. A candidate-native flux norm is
valid where velocity is not a state; N/A must name that distinction.

**Can static refraction or projection results be isolated so that optics do not mask
weak momentum or conservation?** Yes. First run analytic optical fixtures with no
solver; then score each candidate’s raw qᵢ/interface export and linear evaluator output;
then, separately, display mapping. Static subtractive overlap and clear refraction
should calibrate the evaluator and state contract, not contribute momentum evidence.

## Answers to specialist questions 1–18

### 1. Which occupancy decisions must precede solver selection?

**Answer:** The project must first choose whether material truly fills every column,
whether any unfilled amount is a physical gas or a nonmaterial remainder, when each
plate contacts each material, and how the perimeter connects to a reservoir. For the
tested hypothesis, O2 is coherent only when every contributor to Σqᵢ=b is a named
equation-bearing phase. A geometric void makes it O3. O1 remains a valid alternative
only with a top free surface and headspace law. Vertical-order fidelity may remain
bounded/partial, but the maximum optical claim and tagged missingness cannot.

**Finding IDs / evidence:** BNI-001, BNI-002, BNI-003, BNI-008. **PUBLISHED RESULT — THEORY**. Moving filled gaps change planar continuity
([Savina, 2021](https://doi.org/10.1016/j.jde.2020.09.005)); that paper does not
select project occupancy or void semantics.

**What this answer changes:** Phase count, candidate eligibility, pressure equation,
press/pull trace, reservoir law, contact conditions, conservation audits, and optical
surface types must be frozen before solver comparison.

### 2. What apparatus evidence is missing?

**Answer:** Needed evidence is a cross-section and plan view with plate shapes,
minimum/maximum and spatial b, actuation kinematics/rate, fill amount, side-boundary and
reservoir topology, pressure or force actuation, reservoir capacity, material order,
venting/air entry, wetting/contact on both plates, compliance, leakage, and whether pull
causes inflow, gas expansion, cavitation, adhesion, or a free surface. Calibration
should include b measurement versus command, total injected/removed amount, reservoir
pressure/level, and synchronized licensed video for known actions/materials.

**Finding IDs / evidence:** BNI-001, BNI-002, BNI-013. **VISUAL OBSERVATION**. The
[manifest](../visual-reference-manifest.md#use-and-evidence-policy) explicitly cannot
provide apparatus or temporal cause. **PUBLISHED RESULT — THEORY**. The global-lifting
study uses a specified two-fluid apparatus
([Zheng et al., 2015](https://doi.org/10.1103/PhysRevLett.115.174501)); it does not
establish the project apparatus.

**What this answer changes:** It may reject O1/O2/O3, narrow actuation, introduce a
gas/compliance/reservoir model, or show that the three candidates are answering the
wrong common problem.

### 3. Where does Candidate A stop being the published thin-film regime?

**Answer:** Candidate A stops inheriting the packet’s published guarantees when it adds
an upper-plate filled constraint, N immiscible conservative material shares, pairwise
surface tension/triple junctions, gas displacement, squeeze pressure, or a two-way
reservoir. A ceiling that only clamps or shades h is not a conservative extension. An
O1 upper-contact complementarity model might remain recognizably thin-film-derived, but
its contact/squeeze region and guarantees must be re-derived. An O2 formulation with
qᵢ summing to b is a new confined multiphase solver for review purposes.

**Finding IDs / evidence:** BNI-003, BNI-006, BNI-007. **PUBLISHED RESULT — NUMERICAL PRACTICE**. Vantzos et al. report mass, energy-control, and nonnegative height for their
specific viscous free-surface scheme
([2018](https://doi.org/10.1145/3272127.3275086)); Herson et al. use a height-field
painting film and pigment
([2026](https://doi.org/10.1111/cgf.70416)). Neither establishes the listed confinement
or N-phase extensions.

**What this answer changes:** A must either serve as an O1 native control with
occupancy-specific scoring or spend eligibility scope on a clearly renamed confined
extension; published A claims cannot be transferred.

### 4. What Candidate B closure is scientifically fair?

**Answer:** Darcy, Brinkman, and inertia must be named separately. Darcy and Brinkman
may share a non-scored feasibility harness, but their scored evidence cannot be pooled;
only one predeclared combination should occupy B in a three-candidate round unless the
candidate count/budgets expand. An inertial extension is a separate momentum candidate.
Gas, residual film, compliance, and reservoir are independent closure axes that must be
common-apparatus decisions or separately scoped models, not late B tuning switches.

**Finding IDs / evidence:** BNI-002, BNI-007, BNI-010, BNI-014. **PUBLISHED RESULT — THEORY**. Brinkman adds in-plane viscous stress in Nagel and Gallaire’s radial
two-fluid analysis ([2013](https://arxiv.org/abs/1303.5621)); it does not imply
convective inertia, local gap actuation, or N phases.

**What this answer changes:** Candidate definitions, implementation allowance, boundary
conditions, residuals, and interpretation of a motion failure must be
closure-qualified.

### 5. Can Candidate C couple auxiliary height/gap honestly?

**Answer:** Yes in principle, but not as an ordinary ∇·u=0 slice plus an advected render
height. It must evolve conservative qᵢ=bαᵢ; use q=b u or an equivalent depth flux; solve
the generalized constraint ∂t b+∇·q=ΣSᵢ; derive areal mass and momentum transport from
the same phase/mass flux; couple pressure and plate work; and close the reservoir.
Candidate C must report the generalized divergence residual, not only ∇·u.

**Finding IDs / evidence:** BNI-003, BNI-005, BNI-007, BNI-009. **PUBLISHED RESULT — THEORY**. A uniform lifting gap yields ∇·u=−ḃ/b
([Savina, 2021](https://doi.org/10.1016/j.jde.2020.09.005)); that result does not
derive C’s local finite-volume projection. **PUBLISHED RESULT — NUMERICAL PRACTICE**.
Consistent mass/momentum flux is demonstrated for a named constant-volume phase-field
method ([Mirjalili and Mani, 2021](https://arxiv.org/abs/1912.10096)); it does not
establish moving-gap energy.

**What this answer changes:** C is ineligible as presently described until a
depth-integrated derivation and MMS/cycle/work tests pass; success would make it a
generalized variable-gap momentum candidate, not proof of production fitness.

### 6. Which N-phase representation should be tested?

**Answer:** Do not select one by citation count. First test a formulation-neutral
eligibility contract on an imposed velocity/flux harness: conservative phase amounts,
simplex bounds/sum, permutation symmetry, phase absence/reduction, pairwise tension
admissibility, mobility, and wall/open-boundary reduction. A symmetric conservative
second-order N-phase method is one legitimate research instance; a
reduction-consistent Cahn–Hilliard family is another possible instance. Each coupled
candidate may retain native phase variables only if it passes the same physical gates.
At minimum use N=3 plus embedded N=2, and one N=4 permutation/absence case to expose
index dependence.

**Finding IDs / evidence:** BNI-004, BNI-005, BNI-009, BNI-010. **PUBLISHED RESULT — NUMERICAL PRACTICE**. Mirjalili and Mani report symmetry, conservation, boundedness
under stated conditions, and reduction for their second-order N-phase scheme
([2024](https://doi.org/10.1016/j.jcp.2023.112657)); Dong provides a different
reduction-consistent thermodynamic/wall construction
([2017](https://arxiv.org/abs/1610.10090)). Neither establishes solver neutrality or
compatibility when components are mixed.

**What this answer changes:** Phase formulation becomes an explicit experimental
factor/eligibility layer, phase count is no longer hidden in “material identity,” and
field/memory comparisons include actual N-dependent state without selecting a momentum
winner.

### 7. How must mass and momentum transport be made consistent?

**Answer:** Derive density and areal mass from qᵢ, form physical mass flux from the
exact phase face fluxes including regularization/diffusion, and use that same mass flux
in conservative momentum advection or explain the corresponding Darcy/thin-film flux
balance. Pigment amount qᵢcᵢk must travel with the carrier’s phase flux plus only
declared within-carrier diffusion. Sources, reservoir exchange, phase change, and
resolved/dispersed transfer enter all affected ledgers with the same sign and location.

**Finding IDs / evidence:** BNI-003, BNI-005, BNI-006. **PUBLISHED RESULT — NUMERICAL PRACTICE**. The extra phase-field mass flux is included in momentum by Mirjalili and
Mani ([2021](https://arxiv.org/abs/1912.10096)); consistent scalar corrections are
analyzed by Mirjalili et al.
([2022](https://web.stanford.edu/group/ctr/ResBriefs/2022/15_Mirjalili.pdf)). These
sources do not prescribe Darcy/thin-film equations, pigment chemistry, or moving-gap
sources.

**What this answer changes:** Requires a candidate-specific face-flux ledger,
uniform-translation/property-jump tests, and possibly changes property interpolation,
momentum equation, scalar equation, and admissibility of contrast scenes.

### 8. How should surface tension be discretized and tested?

**Answer:** No universal force should be imposed. A may use its native variational/free
surface capillarity until an N-phase extension is proposed; B must balance pairwise
force/chemical potential against native pressure and Darcy/Brinkman terms; C may use a
candidate-native energy-based or balanced pairwise force. Every option must pass planar
interface, static drops over several radii/orientations, unequal-tension triple
junction, multi-drop, both-wall contact, absent-phase, and dynamic capillary tests while
grid, Δt, ε, mobility, and solver tolerance vary. Report pressure jump, phase drift,
max/RMS velocity or flux, native residual, and work/energy terms where defined.

**Finding IDs / evidence:** BNI-004, BNI-007, BNI-009. **PUBLISHED RESULT — NUMERICAL PRACTICE**. An energy-based force produced lower spurious currents and better
convergence than compared CSF variants in the tested two-phase second-order schemes
([Mirjalili et al., 2023](https://arxiv.org/abs/2205.05835)); it does not establish
universal or N-phase superiority. Mirjalili and Mani propose a different localized
pairwise N-phase force and triple-junction condition
([2024](https://doi.org/10.1016/j.jcp.2023.112657)); it does not establish wall,
Hele–Shaw, or reservoir balance.

**What this answer changes:** Surface-force choice remains native, while equilibrium
gates and admissible pairwise data become common; morphology points cannot hide
parasitic motion.

### 9. What wetting and contact-angle semantics are essential?

**Answer:** The project must state, per material pair and plate, equilibrium wall
energy/contact angle and whether dynamic angle, hysteresis, slip/contact-line mobility,
adhesion, or residual film exists. In a depth average, it must say how two plate
contacts reduce into pressure, mobility, or force. Only N−1 wall-angle data are
independent in Dong’s named N-phase construction; arbitrary pairwise angles can be
inconsistent. Every absent phase must remove its wall influence, and top/bottom tests
must be separate before a combined cell.

**Finding IDs / evidence:** BNI-001, BNI-004, BNI-007, BNI-009. **PUBLISHED RESULT — NUMERICAL PRACTICE**. Dong derives a reduction-consistent static N-phase contact-angle
condition and its relation among pairwise angles
([2017](https://arxiv.org/abs/1610.10090)); it does not establish dynamic hysteresis,
adhesion, two moving plates, another phase-field family, or a depth-averaged reduction.

**What this answer changes:** Adds wall material data and tests, constrains pairwise
contact inputs, and can alter radial rims, equilibrium, pull/adhesion, and candidate
eligibility.

### 10. How should variable-gap continuity be closed?

**Answer:** Freeze qᵢ=bαᵢ balances and their exact sum, with all volume sources,
reservoir boundary fluxes, interphase transfers, compressibility/phase change, and
corrections explicit. A press must expel or store the lost gap volume; a pull must draw
material/gas, expand a compressible phase, cavitate under a declared model, or create an
O3 geometric remainder. The reservoir must define geometry/topology, pressure/flux,
inflow composition, backflow, capacity, gas/material inventory, and work. Run
press–hold–release–pull and repeat-cycle tests.

**Finding IDs / evidence:** BNI-001, BNI-002, BNI-003, BNI-009. **PUBLISHED RESULT — THEORY**. The depth-integrated moving-gap divergence relation is derived for a global
gap in [Savina, 2021](https://doi.org/10.1016/j.jde.2020.09.005); it does not
establish local actuation or a reservoir. **PUBLISHED RESULT — NUMERICAL PRACTICE**.
Yang and Dong address backflow/open-boundary stability in one N-phase method
([2018](https://arxiv.org/abs/1711.04364)); it is not a finite reservoir closure.

**What this answer changes:** Replaces cosmetic gap response with a solvable common
continuum problem, defines source/boundary diagnostics and plate work, and may rule out
pull or require a gas/compliance model.

### 11. Which normals and curvatures may optics consume?

**Answer:** Only tagged geometry the candidate represents: plate normals from b/plate
geometry; O1 top free-surface normal from h within its slope approximation; pairwise
material-interface normals/curvature from a declared interface representation; and a
material–void normal only when that front/topology exists. O2 has no top free surface.
∇b is a plate normal, not a liquid surface. ∇Σhᵢ is not a universal void normal.
Population statistics cannot supply an individual resolved normal.

**Finding IDs / evidence:** BNI-001, BNI-008, BNI-011. **PUBLISHED RESULT — NUMERICAL PRACTICE**. Pairwise normals/curvature in Mirjalili and Mani belong to their phase
representation ([2024](https://doi.org/10.1016/j.jcp.2023.112657)); they do not
establish a free-surface or optical normal for another model.

**What this answer changes:** Requires InterfaceKind/media-pair tags, permits
NotRepresentable, disables unsupported meniscus/refraction stages, and prevents a common
“effective normal” from favoring a candidate.

### 12. Is void a geometric remainder or a simulated phase?

**Answer:** This must be chosen, not averaged. A geometric remainder v carries volume
capacity and perhaps a project-defined optical index, but no physical mass, pressure,
surface tension, or wetting unless separately added; it yields O3. A simulated gas is a
phase with areal mass, equation of state or incompressibility declaration, interface
tension, wall/open-boundary behavior, and reservoir/vent inventory; including it in
Σqᵢ=b yields O2. Vacuum/cavitation entails pressure/phase-change physics; clear liquid
is occupied material; artistic void may be deliberately nonphysical but must be labeled
and cannot satisfy a scientific gas balance.

**Finding IDs / evidence:** BNI-001, BNI-002, BNI-004, BNI-008. **PROJECT HYPOTHESIS — ARTISTIC APPROXIMATION**. A pressure-free artistic void could be useful, but no primary
source reviewed establishes it as a physical phase or validates its press/pull response.

**What this answer changes:** Phase count, conserved variables, pressure solve,
pull/backflow, pairwise tensions/contact, optics, N-to-M tests, and candidate cost.

### 13. Where is the resolved/dispersed boundary?

**Answer:** No numerical threshold is supported yet. Define a physical observable
(equivalent volume/area and perhaps shape), a representability criterion relative to
grid and diffuse width, and two thresholds with hysteresis. Conversion must preserve,
per material, volume/mass, pigment amount, and selected population moments; remove the
resolved contribution exactly when adding statistics and reverse without double
counting. A convergence reference run disables conversion; a resolution study then
shows whether aggregate observables remain stable as the boundary moves.

**Finding IDs / evidence:** BNI-006, BNI-008, BNI-009, BNI-011. **PUBLISHED RESULT — NUMERICAL PRACTICE**. Diffuse-interface proximity can trigger merger before a physical
drainage film is resolved ([Yue et al., 2006](https://doi.org/10.1063/1.2364144)); that
source does not prescribe a population conversion. No retained source establishes the
project’s two-way representation.

**What this answer changes:** Adds state variants, volume/moment ledgers, hysteresis
tests, resolution sensitivity, and prevents fine-droplet morphology from being a hidden
grid-dependent advantage.

### 14. What convergence evidence is minimally responsible?

**Answer:** Before card scoring: MMS for each implemented PDE and boundary; constant
state/geometric conservation under variable b; closed and reservoir conservation;
N-to-M/permutation/bounds tests; planar/drop/triple/wall equilibrium; and pressure/phase
residual studies. For every discriminating scene, vary grid and Δt independently, then
ε and mobility/Peclet (or native interface controls), solver tolerances, domain and
reservoir distance/capacity, and paired refinement paths. Converged quantities include
material/pigment inventories, gap residual, pressure/flux or velocity, parasitic motion,
shape/perimeter, topology time classification, wall angles, and work/cycle closure.
Three asymptotic levels are a target where feasible; if no asymptotic range appears,
report nonconvergence rather than a pass.

**Finding IDs / evidence:** BNI-003, BNI-004, BNI-009, BNI-010. **PUBLISHED RESULT — NUMERICAL PRACTICE**. MMS plus refinement tests observed code order
([Roache, 2002](https://doi.org/10.1115/1.1436090)); it does not validate the model.
**PUBLISHED RESULT — THEORY**. Binary Cahn–Hilliard mobility/ε scaling is regime
specific ([Magaletti et al., 2013](https://doi.org/10.1017/jfm.2012.461)); it does not
set universal project parameters.

**What this answer changes:** Expands run count beyond the current five-day plan,
separates code verification from physical/visual validation, and makes NE mandatory
when convergence is absent.

### 15. Does candidate-neutral fairness permit native state?

**Answer:** It requires native state. Commonality should be physical: apparatus/phase
ontology, material amounts and properties, b/source/boundary histories, reservoir law,
dimensionless command meaning, observation time, P0 audits, and typed semantic exports.
Pressure, mobility, q versus u, momentum, chemical potential, free energy, interface
representation, residual, stable step, solver iterations, and storage remain native.
Adapters translate commands but cannot clamp silently, invent a field, or change work,
volume, or impulse without logging.

**Finding IDs / evidence:** BNI-007, BNI-008, BNI-010. **PUBLISHED RESULT — NUMERICAL PRACTICE**. The packet’s cited guarantees occur in different native schemes
([Feng and Wise, 2012](https://arxiv.org/abs/1105.1148);
[Mirjalili and Mani, 2021](https://arxiv.org/abs/1912.10096)); neither supports forcing
the other candidates into its internal variables.

**What this answer changes:** Redesigns the adapter/export contract, preserves
formulation-specific diagnostics, and introduces explicit N/A, NE, NotRepresentable,
and P0-Fail handling.

### 16. Which cards and scenes actually discriminate momentum models?

**Answer:** Strongest after closure: radial press–pull/cycle, interface stretching with
cessation/reversal, immiscible shear/contact, and stable rest. Carrier pigment strongly
tests flux consistency but weakly separates momentum by itself. Multiscale droplets and
coalescence are confounded by resolution/conversion/rupture. Clear refraction and
subtractive overlap are optical/state controls and weak momentum discriminators.
Cellular emulsion is useful only with absence, scale-band conservation, and classified
topology.

**Finding IDs / evidence:** BNI-006, BNI-009, BNI-011. **VISUAL OBSERVATION**. The
still corpus supplies morphology, not dynamics
([manifest boundary](../visual-reference-manifest.md#use-and-evidence-policy)).
**PUBLISHED RESULT — NUMERICAL PRACTICE**. Diffuse-interface topology can be
resolution/model-confounded ([Yue et al., 2006](https://doi.org/10.1063/1.2364144));
that source does not determine artistic desirability.

**What this answer changes:** Makes dynamic numerical gates mandatory, lowers the role
of static optical cards in momentum interpretation, and separates raw fields, linear
optics, and presentation.

### 17. Are the tuning allowance, thresholds, and GPU evidence fair?

**Answer:** Not yet. Five days cannot normalize different eligibility derivations,
variant counts, nonlinear solves, or prior maturity. Use a non-scored eligibility and
verification phase, then equal logged aesthetic-tuning scope on already passing
formulations. Freeze conservation/bounds/reduction/gap/rest thresholds from scale and
sensitivity evidence, not convenience. On one named GPU record fields/formats,
resident/workspace allocation, pass graph, stable Δt/substeps, native iterations and
residuals, timestamps, corrections/readbacks, adapter/backend/driver/OS/toolchain,
commit/dirty state, and actual labor. Keep estimated and measured traffic separate.
Do not forecast performance or extrapolate other hardware.

**Finding IDs / evidence:** BNI-009, BNI-010, BNI-014. **PUBLISHED RESULT — NUMERICAL PRACTICE**. Vantzos et al. report real-time behavior on their named implementation and
hardware ([2018](https://doi.org/10.1145/3272127.3275086)); it does not predict this
project, N-phase extensions, or another GPU. Other cited papers likewise do not
establish cross-candidate implementation parity.

**What this answer changes:** Separates feasibility from scoring, revises stopping and
NE rules, requires provenance-rich measurements, and prevents prototype maturity from
masquerading as solver quality.

### 18. What is the smallest responsible post-bake-off milestone?

**Answer:** If one or more candidates pass, the smallest milestone is a reproducible,
disposable numerical evidence package for one frozen occupancy/reservoir closure and
one representative press–pull plus equilibrium/absence suite. It should reproduce
conservation, bounds, reduction, gap/work, boundary, convergence, raw export, and
linear-optics evidence on the named implementation revision. It is not a production
solver, architecture approval, GPU-performance promise, or final solver selection.
Only after specialist criticism of that package should an ADR record a bounded
research decision or the project narrow/reopen the comparison. If none pass, test one
smaller apparatus question—such as constant-gap O2 with a fixed pressure/composition
boundary—rather than adding closures.

**Finding IDs / evidence:** BNI-009, BNI-010, BNI-012, BNI-013, BNI-014.
**PRODUCT REQUIREMENT**. The [dossier’s gate sequence](../../../digital-liquid-light-preplanning-dossier.md#12-pre-planning-work-program)
keeps architecture approval after reviewed evidence; this is project process, not a
published numerical result.

**What this answer changes:** Keeps the next step disposable and falsifiable, requires
roadmap/ADR disposition, and triggers another external review for any new occupancy,
gas, compliance, reservoir, contact, phase-change, or production-performance claim.

## Contradictions

| Contradiction ID | Documents/claims in tension | Technical consequence | Required resolution before bake-off? | Finding IDs |
|---|---|---|---|---|
| C-BNI-01 | The hypothesis says nominally gap-filled but also says explicit material/void; the packet distinguishes O2 fill from O3 remainder. | Phase sum, pressure, mass, pull behavior, optics, and phase count differ. | Yes | BNI-001 |
| C-BNI-02 | The bake-off requires a common full optical state while the packet permits a candidate to say a field is unavailable. | Adapters may invent surfaces/normals or missing candidates may be scored inconsistently. | Yes — typed partial export | BNI-008, BNI-010 |
| C-BNI-03 | Common press/release commands presume volume can cross a peripheral boundary, but no reservoir geometry, law, composition, backflow, capacity, or work is frozen. | The pressure problem and domain inventory are underdetermined and candidates can implement different apparatuses. | Yes | BNI-002, BNI-003 |
| C-BNI-04 | Candidate B is one scored candidate but may switch among Darcy, Brinkman, inertia, gas, film, compliance, and reservoir variants. | B can receive unequal formulation scope and pool best outcomes. | Yes | BNI-007, BNI-010, BNI-014 |
| C-BNI-05 | Candidate A is natively O1 and C natively assumes constant-depth planar incompressibility, while the common hypothesis is variable-gap O2/O3. | Equal card requirements conceal unequal eligibility work and transfer unsupported claims. | Yes | BNI-003, BNI-007 |
| C-BNI-06 | [Roadmap Stage 1](../../roadmap.md#1--gpu-resident-2d-incompressible-slice) commits a 2D incompressible projection before the [dossier’s solver gate](../../../digital-liquid-light-preplanning-dossier.md#1-executive-recommendation). | Candidate C is institutionally/pre-architecturally favored even if scoring is nominally neutral. | Yes | BNI-012 |
| C-BNI-07 | Five engineer-days are called equal despite candidate-specific derivation, verification, solver, and variant scope. | Missing prototype maturity can be misread as physical inferiority. | Yes — separate eligibility from tuning | BNI-014 |
| C-BNI-08 | A 100-point total permits optics/morphology to compensate while P0 conservation/gap/multiphase semantics are requirements. | A visually attractive but numerically incoherent candidate can rank above a passing one. | Yes — P0 gates before weighted evidence | BNI-009, BNI-010, BNI-011 |
| C-BNI-09 | Coalescence/topology is a required temporal behavior, but no physical film-drainage or artistic rupture law is selected. | Grid/diffuse-width merger may receive physical credit. | Yes — classify and converge topology | BNI-006, BNI-011 |

**Roadmap answer:** Yes, the Stage 1 2D-incompressible commitment prejudges the
three-candidate bake-off. Preserving the historical roadmap is appropriate, but a
separate explicit disposition must suspend/supersede that commitment, relabel it as a
nonselective disposable challenger, or acknowledge that C is already selected and end
the three-way protocol. This review does not edit the roadmap.

## Missing evidence

| Missing evidence | Why needed | Can review proceed without it? | How to obtain responsibly | Finding IDs |
|---|---|---|---|---|
| Apparatus geometry/measurements | Select occupancy; bound aspect ratio/gap slopes/rates; locate contacts/reservoir; define b | Specialist criticism: yes. Frozen bake-off: no. | Dimensioned plan/cross-section, measured b field/command response, fill and reservoir inventories, pressure/force and boundary observations | BNI-001, BNI-002 |
| Licensed temporal material | Establish desired onset, lag, rupture/coalescence, rebound, relaxation, and stable-rest windows | Numerical pre-review: yes. Perceptual thresholds/scoring: no. | Internally record or license timestamped clips with known materials, apparatus, actions, and rights; preserve source labels | BNI-006, BNI-011 |
| Occupancy-specific derivation | Make qᵢ, pressure, void/gas, plate work, walls, and reservoir one problem | Criticism: yes. Candidate implementation: no. | Derive continuum and discrete balance for one O model; independent equation review; dimensional/nondimensional table | BNI-001, BNI-003, BNI-007 |
| Conservation and bounds traces | Verify each phase, pigment, gap, source/boundary, correction, and reservoir inventory | Protocol design: yes. Scoring: no. | Cellwise/global manufactured and closed-cycle tests with signed face/source ledgers | BNI-003, BNI-005, BNI-009 |
| Reduction-consistency tests | Prevent absent phases, forces, wall films, or boundary composition from persisting | No for N-phase eligibility | N=3/4 permutations and every N-to-M removal in bulk, surface force, both walls, and reservoir/open boundary | BNI-004, BNI-009 |
| Gap-continuity tests | Distinguish real press/pull displacement from cosmetic response | No | Prescribed global/local b MMS; press–hold–release–pull; cellwise residual, boundary flux, domain/reservoir volume, cycle closure | BNI-002, BNI-003, BNI-009 |
| Equilibrium/parasitic-current tests | Bound pressure/interface imbalance that can masquerade as desired motion | No for stable-rest/morphology scoring | Planar/drop/multidrop/triple/wall/reservoir-adjacent rest over grid/time/ε/tolerance sweep | BNI-004, BNI-009, BNI-011 |
| Grid/time/interface-thickness convergence | Separate physical observables from numerical width, mobility, and resolution | No for claimed comparative behavior | Independent and coupled refinement paths; report observed order/plateau/nonconvergence and uncertainty | BNI-006, BNI-009, BNI-010 |
| GPU iteration/memory inventory | Compare actual tractability/observability without forecasts | Review can proceed; computational scoring cannot. | Per-formulation state/format/lifetime inventory, native residual/iteration/pass/substep logs, measured allocation/timestamps with full provenance | BNI-007, BNI-014 |
| Optical calibration/offline reference | Verify typed paths/normals and isolate evaluator from solver | Review can proceed; optical scoring cannot. | Analytic path-length/normal fixtures, equal-totals/different-order counterexample, known grid refraction, linear absorption before display mapping | BNI-008, BNI-011 |
| Other — reservoir closure | Close global mass, composition, pressure/flux, reversal, capacity, and work | No | Reservoir diagram and state equations; one-way/reversal/depletion tests; domain-plus-reservoir conservation and work audit | BNI-002, BNI-003 |
| Other — pairwise material/wall table | Check tension admissibility, complete wetting, mobility, and wall reduction | No for N-phase cards | Versioned phase-pair and plate-pair data with provenance, admissibility analysis, and permutation/absence fixtures | BNI-004 |
| Other — topology/conversion law | Distinguish physical, prescribed, and numerical mergers and preserve fine populations | No for coalescence/multiscale scoring | Declare rupture/coalescence and conversion policy; threshold/hysteresis and conservation/moment tests; licensed temporal targets if timing is scored | BNI-006 |

## Smallest responsible post-bake-off milestone

**Milestone:** A disposable, reproducible “single-closure numerical evidence capsule,”
not production integration. It uses exactly one reviewed occupancy/phase/reservoir
definition and preserves the native formulation of every candidate that passed the
frozen bake-off gates. It reruns one equilibrium/absence suite and one
press–hold–release–pull trace, archives raw numerical and typed optical exports, and
subjects the evidence to specialist criticism. This pre-review does not authorize that
implementation; it describes the smallest conditional next boundary if the review and
bake-off later support it.

**Required inputs and prior decisions:**

- one phase ontology and O1/O2/O3 choice;
- phase amounts/properties and admissible pairwise/wall data;
- b prescription or compliance law and sign/units convention;
- complete reservoir state/boundary/work model;
- closure-qualified candidate equation and native state;
- frozen P0 gates, physical trace, observation windows, missingness rules, and
  convergence plan; and
- source-controlled evidence scripts/configuration and licensed temporal inputs if
  perceptual timing is evaluated.

**Acceptance evidence:**

- MMS/geometric-conservation observed order or a justified native equivalent;
- cellwise and global qᵢ, gap, pigment, source/boundary, correction, and
  domain-plus-reservoir closure;
- N-to-M absence, permutation symmetry, phase bounds/simplex, pairwise equilibrium, and
  both-wall reduction;
- static pressure/flux or velocity residual and parasitic-motion convergence;
- press/pull boundary flux, plate/boundary work, and repeat-cycle residual;
- independent grid, Δt, interface/mobility, tolerance, and boundary/domain sensitivity;
- typed Present/NotRepresentable/NotApplicable/NotResolved optical exports with no
  synthesized geometry;
- raw state, linear optics, and display output kept separate; and
- named software revision and complete GPU/software provenance for measurements, with
  no extrapolation.

**Explicit non-claims:** The capsule is not a production solver, solver selection,
validated apparatus model, scientific prediction, benchmark certification, artist
validation, hardware-performance forecast, implementation approval, or permission to
reuse reference media.

**ADR or roadmap consequence:** Draft an ADR only after the evidence capsule receives
specialist criticism. The ADR must record occupancy/reservoir scope, candidate-native
equations, measured evidence, failed gates, approximation labels, and whether the
result supports only a research baseline or a later production decision. Separately
resolve Roadmap Stage 1; do not silently rewrite history or call comparative evidence a
production commitment.

**Conditions requiring another external review:** Any change to occupancy; void/gas,
cavitation, or phase-change ontology; compliance; reservoir topology/law; N-phase
formulation; surface/wall model; resolved/dispersed conversion; nondimensional regime;
production resolution/precision; or claims about apparatus truth, optics calibration,
artist timing, or hardware performance.

## Primary-source ledger and project-inference limits

All scientific sources retained by the packet appear first. Added sources are narrowly
limited to moving-gap continuity, diffuse-parameter scaling, open boundaries, code
verification, scalar consistency, and topology-resolution risk.

| Source | Claim class and supported result | Geometry/regime/numerical mismatch | What the source does not establish for this project |
|---|---|---|---|
| Packet source — O. Vantzos, S. Raz, M. Ben-Chen, [Real-time Viscous Thin Films](https://doi.org/10.1145/3272127.3275086), 2018 | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Reports a local-GPU viscous thin-film scheme with preserved total mass, controlled discrete energy, and nonnegative height in its formulation. | Single free-surface viscous film; source-specific local discretization and reported hardware. | N immiscible materials, upper-plate fill/contact, local moving gap, reservoir, gas, or project-hardware performance. |
| Packet source — Z. Herson, A. Paris, É. Michel, [Dripping Thin Films for Real-time Digital Painting](https://doi.org/10.1111/cgf.70416), 2026 | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Reports a reparameterized height-field thin-film painting model with controllable dripping and pigment advection/diffusion/mixing. | Watercolor-like free-surface film on a canvas; graphics validation and source implementation. | Confined N-phase emulsion, explicit gas/void displacement, upper plate, reservoir, or projection-optics truth. |
| Packet source — X. Feng, S. Wise, [Analysis of a Darcy–Cahn–Hilliard Diffuse Interface Model](https://arxiv.org/abs/1105.1148), 2012 | **PUBLISHED RESULT — THEORY**. Analyzes a two-phase Darcy–Cahn–Hilliard model and a fully discrete implicit finite-element scheme with mass and discrete-energy laws, solvability, and convergence results. | Two phases; implicit mixed finite elements; fixed-domain/fixed-gap Darcy model. | N phases, bounds for another phase method, local b, reservoir/open boundary, GPU suitability, or inherited guarantees for Candidate B. |
| Packet source — L. Dedè, H. Garcke, K. F. Lam, [Hele–Shaw–Cahn–Hilliard with Different Densities](https://arxiv.org/abs/1701.05070), 2017 | **PUBLISHED RESULT — THEORY**. Derives an unequal-density two-phase diffuse-interface Hele–Shaw model, obtains a sharp-interface limit, weak-solution results, and reported computations. | Two-phase continuum analysis and paper-specific numerics; no arbitrary moving local gap. | N-phase reduction/bounds, both-plate contact, reservoir, gas/cavitation, local actuation, or GPU implementation. |
| Packet source — M. Nagel, F. Gallaire, [Brinkman Radial Viscous Fingering](https://arxiv.org/abs/1303.5621), 2013 | **PUBLISHED RESULT — THEORY**. Brinkman depth averaging adds in-plane viscous stresses absent from Darcy and changes the radial fingering dispersion relation. | Linear stability of radial two-fluid fixed-gap Hele–Shaw displacement. | Convective inertia, nonlinear crowded N-phase morphology, local press/pull, reservoir, or that Brinkman is preferable for this project. |
| Packet source — A. B. Thompson, A. Juel, A. L. Hazel, [Multiple Finger Propagation Modes in Variable-Depth Hele–Shaw Channels](https://doi.org/10.1017/jfm.2014.100), 2014 | **PUBLISHED RESULT — THEORY**. A depth-averaged model with fixed spatial depth variation changes mobility and transverse-curvature pressure jump and reproduces reported finger modes. | Air finger in a fixed spatially nonuniform channel; steady/oscillatory propagation. | Time-varying local plate motion, N liquids, gap-work law, reservoir composition, or arbitrary project morphology. |
| Packet source — Z. Zheng, H. Kim, H. A. Stone, [Controlling Viscous Fingering Using Time-Dependent Strategies](https://doi.org/10.1103/PhysRevLett.115.174501), 2015 | **PUBLISHED RESULT — THEORY**. Reports theory/experiment for a globally lifting radial two-fluid cell and a gap history controlling fingering in that regime. | Global b(t), radial air/oil injection, linear-stability-targeted apparatus. | Local actuator equivalence, press/pull cycles, N-phase state, nonlinear crowded scenes, reservoir closure, or optical coupling. |
| Packet source — S. Mirjalili, A. Mani, [Consistent, Energy-Conserving Momentum Transport](https://arxiv.org/abs/1912.10096), 2021 | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Includes phase-field mass flux in conservative momentum and reports continuous/discrete momentum/kinetic-energy properties under stated force-free central discretization, with contrast tests. | Two-phase conservative second-order phase field plus incompressible Navier–Stokes; named grid/time schemes. | N-phase behavior by itself, Darcy/thin-film momentum, gap/reservoir coupling, capillary/viscous energy conservation, or transfer to another discretization. |
| Packet source — S. Mirjalili, M. A. Khanwale, A. Mani, [Assessment of an Energy-Based Surface-Tension Model](https://arxiv.org/abs/2205.05835), 2023 | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Reports lower spurious currents, improved accuracy, and convergence versus compared CSF variants for tested two-phase second-order phase-field methods. | Two phases; selected second-order phase fields and canonical tests. | Universal force superiority, N-phase/triple/wall equilibrium, Darcy/Hele–Shaw balance, moving gap, or a fixed ε/grid rule. |
| Packet source — S. Mirjalili, A. Mani, [Conservative Second-Order N-Phase Model](https://doi.org/10.1016/j.jcp.2023.112657), 2024 | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Reports conservative, symmetric, reduction-consistent N-phase transport; boundedness under stated discretization/stability conditions; consistent mass/momentum coupling; and a localized pairwise surface force/triple-junction analysis. | Second-order conservative phase field coupled to incompressible momentum; source-specific εᵢⱼ, force, grid, and tests. | Moving-gap continuity/work, both-plate wetting, reservoir/open boundary, dispersed conversion, another candidate’s discretization, or project GPU cost. |
| Packet source — S. Dong, [Wall-Bounded N-Phase Flows: Consistency and Contact Angle](https://arxiv.org/abs/1610.10090), 2017 | **PUBLISHED RESULT — THEORY**. Constructs a thermodynamically/reduction-consistent N-phase formulation and static wall contact-angle condition and reports wall-bounded tests. | A different N-phase diffuse-interface/free-energy family; static wall angles and named numerical algorithm. | Compatibility with second-order phase fields, moving/confined two-plate reduction, hysteresis/adhesion, reservoir, or arbitrary pairwise data without admissibility analysis. |
| Added — T. V. Savina, [Two-Fluid Hele–Shaw Problem with an Elliptical Interface](https://doi.org/10.1016/j.jde.2020.09.005), 2021 | **PUBLISHED RESULT — THEORY**. Gives the depth-averaged uniform moving-gap constraint ∇·u=−ḃ/b and volume conservation in its problem. | Sharp-interface, two-fluid, spatially uniform global gap, elliptical solutions, low-inertia/large-aspect assumptions. | Arbitrary local b, discrete GCL, N-phase phase fields, reservoir, gas/compliance, or Candidate C’s projection. |
| Added — F. Magaletti et al., [Sharp-Interface Limit of Cahn–Hilliard/Navier–Stokes](https://doi.org/10.1017/jfm.2012.461), 2013 | **PUBLISHED RESULT — THEORY**. Derives a binary sharp-interface scaling in which mobility is proportional to ε² and checks prototypal capillary/coalescence cases. | Binary Cahn–Hilliard/Navier–Stokes asymptotics and its nondimensionalization. | A universal Peclet/Cahn rule for second-order, N-phase, Darcy, contact-line, artistic, or GPU schemes. |
| Added — Z. Yang, S. Dong, [N-Phase Outflow/Open Boundary Condition](https://arxiv.org/abs/1711.04364), 2018 | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Constructs an energy-stable and reduction-consistent N-phase open-boundary family designed to tolerate backflow, with reported tests. | Incompressible N-phase phase-field/Navier–Stokes outflow on a truncated domain; source-specific algorithm. | A finite peripheral reservoir, imposed inflow composition for every reversal, Darcy/Brinkman boundary work, compressible gas, or project implementation. |
| Added — P. J. Roache, [Code Verification by the Method of Manufactured Solutions](https://doi.org/10.1115/1.1436090), 2002 | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Describes MMS and systematic refinement for code/order verification. | General code-verification methodology, not a multiphase apparatus model. | Physical validity, appropriate project equations, perceptual fidelity, or pass thresholds. |
| Added — S. Mirjalili, M. Khanwale, A. Mani, [Consistent Scalar Transport in Multiphase Flows](https://web.stanford.edu/group/ctr/ResBriefs/2022/15_Mirjalili.pdf), 2022 | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Develops consistent passive-scalar transport corrections for conservative two-phase fields in a research brief. | Two-phase passive scalars and named phase-field methods; research brief rather than the packet’s peer-reviewed source set. | Pigment chemistry, N-phase carrier transfer, Darcy/thin-film fluxes, moving-gap sources, or reservoir exchange. |
| Added — P. Yue, C. Zhou, J. J. Feng, [A Computational Study of the Coalescence Between a Drop and an Interface in Newtonian and Viscoelastic Fluids](https://doi.org/10.1063/1.2364144), 2006 | **PUBLISHED RESULT — NUMERICAL PRACTICE**. Reports that a relatively thick diffuse interface can cause premature coalescence when drainage-film and interface scales are disparate. | Three-dimensional partial coalescence with a particular diffuse-interface method and physical parameter range. | Depth-averaged project topology, artistic timing, a universal merger threshold, or resolved/dispersed conversion. |

### External-link access notes

A bounded redirect-following HEAD/GET check on 2026-08-27 reached 12 of the 17 unique
citation URLs from this environment. Publisher endpoints returned HTTP 403 for the
Vantzos, Herson, Zheng, Roache, and Yue links; those responses are access failures, not
evidence that the DOI metadata or publications are invalid. DOI metadata and primary
author, publisher-indexed, or arXiv versions were used to bound claims where available.
No reference-image URL or file was opened. Full-text access was not available for every
publisher page, so source-level claims were limited to accessible abstracts, preprints,
or author copies. URL access is neither permission to reuse material nor scientific
validation, and no reproduction claim is made.

## Final finding index

| Finding ID | Disposition | Severity | Scope | One-line consequence |
|---|---|---|---|---|
| BNI-001 | Blocking issue | Critical | Occupancy / Optics | Name void as a modeled phase or choose O3; the present hybrid wording cannot define one problem. |
| BNI-002 | Blocking issue | Critical | Occupancy / Bake-off | Specify the reservoir completely before any press/pull trace or pressure problem is common. |
| BNI-003 | Concern | High | Shared architecture / B / C | Use conservative qᵢ=bαᵢ updates whose exact sum closes b, sources, and boundaries. |
| BNI-004 | Concern | High | N-phase / All candidates | Bulk, force, mobility, wall, open boundary, bounds, symmetry, and absence must pass together. |
| BNI-005 | Concern | High | Transport / All candidates | Phase, density, momentum/flux, and pigment require one explicit consistent face-flux ledger. |
| BNI-006 | Concern | High | Topology / Representation | Do not award physical credit to grid-triggered merging or unbalanced population conversion. |
| BNI-007 | Blocking issue | Critical | Candidate eligibility | Define closure-qualified native A/B/C problems; current extension scope is unequal. |
| BNI-008 | Concern | High | Optical state | Replace mandatory full state with typed partial exports and reject synthesized geometry. |
| BNI-009 | Concern | High | Verification / Bake-off | Put MMS, GCL, equilibrium, boundary, absence, and convergence gates before cards. |
| BNI-010 | Blocking issue | Critical | Fairness | Freeze common physics, keep discretizations native, and separate NE/N/A/missing representation/P0 failure. |
| BNI-011 | Concern | Moderate | Scenes / Optics | Dynamic gates discriminate; static optics cannot compensate for conservation or momentum failure. |
| BNI-012 | Blocking issue | High | Roadmap / Candidate C | Resolve the Stage 1 2D-incompressible commitment before claiming equal standing. |
| BNI-013 | Supported | Moderate | Review process | The packet is suitable for specialist criticism, not frozen implementation or scoring. |
| BNI-014 | Concern | High | Tuning / Evidence | Separate eligibility from timed aesthetic tuning; five days is not cross-formulation normalization. |

## Final uncertainty statement

- **OPEN DECISION**. The actual or intended apparatus may be free-surface, fully
  filled, partially filled, vented, sealed, compliant, or reservoir-fed. No reviewed
  measurement selects among them.
- **OPEN DECISION**. The identity of “void,” phase count, pairwise material/wall data,
  cavitation/air-entry policy, and vertical-order claim remain unresolved; each can
  change the eligible PDE and optical export.
- **OPEN DECISION**. No target nondimensional regime, acceptable artistic departure,
  error tolerance, interface width, mobility, or resolved/dispersed scale is frozen.
- **OPEN DECISION**. No candidate discretization, convergence result, conservation
  trace, boundary test, or named-hardware measurement exists in the reviewed materials.
- **VISUAL OBSERVATION**. The still-image records support morphology and optical cues
  only. Coalescence, breakup, rebound, lag, relaxation, and rest timing remain
  unsupported without licensed temporal evidence.
- **PROJECT HYPOTHESIS — ARTISTIC APPROXIMATION**. A deliberately nonphysical
  material/void law may ultimately be useful, but it must be explicit, conservative to
  its declared quantities, and scored as an artistic approximation rather than gas,
  vacuum, cavitation, or clear liquid.
- This pre-review is sensitive to accessible abstracts/author copies, my equation
  interpretation, and the absence of human experimental and numerical judgment. It
  cannot claim professional independence, lab expertise, or personal experimental
  experience.

This is an AI literature pre-review by Codex, AI numerical-interface literature
pre-review agent; it is not an independent professional review, solver selection,
implementation approval, benchmark certification, hardware forecast, or substitute for
specialist criticism.
