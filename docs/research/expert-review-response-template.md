# Digital Thin-Layer Cell Expert-Review Response

Use with the [expert-review packet](expert-review-packet.md). This form requests
technical criticism of a proposed research bake-off. It does not request solver advocacy,
selection, implementation approval, or benchmark certification.

## Reviewer metadata and disclosures

| Field | Response |
|---|---|
| Reviewer name | |
| Professional role and institution | |
| Review date | |
| Expertise relevant to this review | |
| Expertise outside my scope | |
| Materials actually reviewed | |
| Time spent and review method | |
| Methodological commitments or preferred model families | |
| Prior work on or relationship to Candidate A, B, or C literature | |
| Relationship to project participants or other listed reviewers | |
| Financial, professional, institutional, or personal conflicts | |
| Independence disclosure | Independent / Not independent / Uncertain — explain |
| External tools, calculations, code, or sources used | |

## Readiness conclusion

Select exactly one and explain it with finding IDs:

- [ ] **coherent enough to design the bake-off**
- [ ] **revise before bake-off**
- [ ] **blocking ambiguity prevents a fair bake-off**

**Finding IDs supporting conclusion:**

**Explanation and conditions:**

## Repeatable finding record

Copy this record for every finding. Preserve the finding ID in all later revisions.

### Finding `[REVIEWER]-[NNN]`

| Field | Response |
|---|---|
| Finding text | |
| Disposition | Supported / Concern / Blocking issue |
| Relevant scope | Candidate A / Candidate B / Candidate C / Shared architecture / Occupancy / Optics / Bake-off |
| Evidence or citation | |
| Severity | Low / Moderate / High / Critical |
| Recommended experiment or analysis | |
| Decision consequence | What changes if this finding is accepted? |
| Confidence | Low / Medium / High, with reason |
| Remaining uncertainty | |

## Occupancy assessment

### Model-level assessment

| Question | O1 — free surface `0 ≤ h ≤ b` | O2 — gap filling `Σh_i = b` | O3 — hybrid `Σh_i ≤ b` |
|---|---|---|---|
| Physically coherent for the proposed apparatus? | | | |
| Evidence needed | | | |
| Air/void semantics | | | |
| Plate press/release/pull semantics | | | |
| Conserved quantities | | | |
| Valid optical paths and normals | | | |
| Candidate compatibility | | | |
| Blocking ambiguity | | | |

**Recommended occupancy disposition:**

**Decisions required before solver selection:**

**Decisions that can remain abstract through the bake-off:**

**Relevant finding IDs:**

## `ThinLayerOpticalState` coherence

| Semantic field | Coherent across occupancy models? | Candidate-specific meaning or absence | Required revision/test | Finding IDs |
|---|---|---|---|---|
| Stable material identities | | | | |
| Resolved thicknesses/fractions | | | | |
| Curvature/interfaces | | | | |
| Carrier-bound pigment | | | | |
| Gap and occupied thickness | | | | |
| Plate/surface/interface normals | | | | |
| Resolved/dispersed populations | | | | |
| Per-material optics | | | | |

**Is a candidate-neutral semantic export possible without forcing incompatible physics?**

**Which fields may be `not representable` rather than synthesized?**

**Which storage, Rust type, precision, and resolved/dispersed conversion choices should
remain undecided?**

## Three-candidate comparison

Assess each row without ranking candidates by familiarity or publication count.

| Technical field | Candidate A — thin-film height | Candidate B — variable-gap Hele–Shaw | Candidate C — 2D incompressible challenger |
|---|---|---|---|
| Native physical regime | | | |
| Required state | | | |
| Occupancy compatibility | | | |
| Conserved quantities | | | |
| Density/viscosity/property contrasts | | | |
| Surface tension | | | |
| Wetting/contact angles | | | |
| N-phase behavior/reduction | | | |
| Air/void | | | |
| Variable gap | | | |
| Filaments/droplets | | | |
| Numerical risks | | | |
| Parasitic-current risks/tests | | | |
| Interface-resolution/convergence needs | | | |
| GPU iteration character | | | |
| GPU memory/traffic character | | | |
| Expected phenomena | | | |
| Phenomena not supported without extensions | | | |
| Structurally unable to meet a P0 requirement? | | | |
| Relevant finding IDs | | | |

### Candidate B closure assessment

Should Darcy, Brinkman, and an inertial extension be treated as variants within one
candidate or as separate candidates? Explain the physics, implementation-scope, and
tuning consequences.

## Bake-off fairness

| Protocol element | Supported / Concern / Blocking issue | Required change | Finding IDs |
|---|---|---|---|
| Common apparatus | | | |
| Candidate-native internal state | | | |
| Common semantic exports | | | |
| Common command traces | | | |
| Candidate-specific stable time steps/iterations | | | |
| Five engineer-day tuning allowance | | | |
| One global set plus one preset per card | | | |
| Common optical evaluator | | | |
| Missing evidence reported as `NE` | | | |
| 100-point categories and weights | | | |
| One named GPU and provenance | | | |

**Does any shared field, command adapter, evaluator stage, or rubric weight favor one
candidate?**

**What must be frozen before implementation, and what may remain candidate-native?**

## Scene discrimination

| Card or scene | Strong / Weak / Confounded discriminator | What it discriminates | Required revision or added trace | Finding IDs |
|---|---|---|---|---|
| Card 1 — Cellular emulsion | | | | |
| Card 2 — Clear refractive orbs | | | | |
| Card 3 — Radial plate pressure | | | | |
| Card 4 — Stretched marbling | | | | |
| Card 5 — Saturated subtractive projection | | | | |
| Multiscale droplets | | | | |
| Coalescence | | | | |
| Immiscible contact | | | | |
| Void displacement | | | | |
| Plate press/release | | | | |
| Interface stretching | | | | |
| Carrier-bound pigment | | | | |
| Subtractive overlap | | | | |
| Clear refraction | | | | |
| Stable rest | | | | |

**Should press/pull, forcing cessation/reversal, reduction consistency, interface
stretching, or equilibrium parasitic-velocity tests receive separate mandatory evidence?**

**Can static refraction or projection results be isolated so that optics do not mask weak
momentum or conservation?**

## Answers to specialist questions 1–18

Preserve the numbering. Cite finding IDs and evidence. State uncertainty rather than
guessing.

### 1. Which occupancy decisions must precede solver selection?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 2. What apparatus evidence is missing?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 3. Where does Candidate A stop being the published thin-film regime?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 4. What Candidate B closure is scientifically fair?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 5. Can Candidate C couple auxiliary height/gap honestly?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 6. Which N-phase representation should be tested?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 7. How must mass and momentum transport be made consistent?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 8. How should surface tension be discretized and tested?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 9. What wetting and contact-angle semantics are essential?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 10. How should variable-gap continuity be closed?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 11. Which normals and curvatures may optics consume?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 12. Is void a geometric remainder or a simulated phase?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 13. Where is the resolved/dispersed boundary?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 14. What convergence evidence is minimally responsible?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 15. Does candidate-neutral fairness permit native state?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 16. Which cards and scenes actually discriminate momentum models?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 17. Are the tuning allowance, thresholds, and GPU evidence fair?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

### 18. What is the smallest responsible post-bake-off milestone?

**Answer:**

**Finding IDs / evidence:**

**What this answer changes:**

## Contradictions

| Contradiction ID | Documents/claims in tension | Technical consequence | Required resolution before bake-off? | Finding IDs |
|---|---|---|---|---|
| | | | Yes / No / Uncertain | |

Address explicitly whether the roadmap's Stage 1 2D-incompressible commitment prejudges
the three-candidate bake-off.

## Missing evidence

| Missing evidence | Why needed | Can review proceed without it? | How to obtain responsibly | Finding IDs |
|---|---|---|---|---|
| Apparatus geometry/measurements | | | | |
| Licensed temporal material | | | | |
| Occupancy-specific derivation | | | | |
| Conservation and bounds traces | | | | |
| Reduction-consistency tests | | | | |
| Gap-continuity tests | | | | |
| Equilibrium/parasitic-current tests | | | | |
| Grid/time/interface-thickness convergence | | | | |
| GPU iteration/memory inventory | | | | |
| Optical calibration/offline reference | | | | |
| Other | | | | |

## Smallest responsible post-bake-off milestone

Describe the smallest milestone justified if the evidence is favorable. Keep comparative
research evidence separate from a production claim.

**Milestone:**

**Required inputs and prior decisions:**

**Acceptance evidence:**

**Explicit non-claims:**

**ADR or roadmap consequence:**

**Conditions requiring another external review:**

## Final finding index

| Finding ID | Disposition | Severity | Scope | One-line consequence |
|---|---|---|---|---|
| | Supported / Concern / Blocking issue | | | |

## Final uncertainty statement

List the most important conclusions that remain sensitive to missing apparatus evidence,
chosen occupancy, numerical formulation, resolution, or reviewer methodology.
