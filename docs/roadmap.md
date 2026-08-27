# Staged roadmap

The Closed Saturated Thin-Gap Cell in [ADR 0006](adr/0006-closed-saturated-thin-gap-cell.md)
is the selected first research apparatus. Production solver implementation remains
frozen through Stages 1–6. The analytic preview remains a pipeline proof, not a fluid
solver or benchmark.

<a id="1--gpu-resident-2d-incompressible-slice"></a>
The former Stage 1 wording, “GPU-resident 2D incompressible slice,” is retired. This
compatibility anchor remains only so the immutable historical reviews continue to link
to the contradiction they identified; it is not a current stage or commitment.

## 0 — Architecture bootstrap

Entry: clean initial repository. Exit: compiling six-member workspace; validated assets; input → fixed-step analytic backend → representation → renderer → presented native frames; documented boundaries. No solver claim.

## 1 — Mathematical specification of Candidates H and M

Entry: apparatus decision and cross-review synthesis accepted. Specify bounded continuum
problems for viscous-dominated Candidate H and variable-gap depth-averaged momentum
Candidate M inside the same closed, saturated, two-liquid cell. Freeze domain, units,
gap admissibility, materials, wall assumptions, forcing, initial data, and candidate-
native unknowns. Do not implement a solver. Exit: specialist-criticizable mathematical
specification with no ordinary constant-depth continuity shortcut.

Current research record: the [common continuum contract](research/mathematics/common-continuum-contract.md),
[Candidate H specification](research/mathematics/candidate-h-continuum-spec.md),
[Candidate M specification](research/mathematics/candidate-m-continuum-spec.md), and
[specialist checklist](research/mathematics/mathematical-review-checklist.md) bound the
Stage 1 question. H is conditionally closed pending specialist review of its project
derivations. M is not closed: a single depth integration must reconcile the gapwise
profile, inertia, drag, moving-wall terms, and kinetic-plus-interface energy. Stage 1
therefore remains open, and Stage 2 must not begin for M by treating that blocker as a
discretization choice.

## 2 — Discrete invariant and diagnostic specification

Entry: continuum candidates are bounded. Define formulation-neutral evidence for
`q_0 + q_1 = b`, inventories, moving-gap continuity, phase and pigment bounds, carrier
consistency, equilibrium/parasitic motion, rest, convergence, minimum resolved
structures, nonfinite states, and correction ledgers. Keep discretizations, storage,
precision, and GPU layout undecided. Exit: reviewed gates and acceptance logic.

## 3 — Low-resolution disposable bake-off

Entry: mathematical and diagnostic specifications accepted. Implement only disposable,
low-resolution research prototypes for H and M behind `SimulationBackend`, with evolving
state GPU-resident and readback limited to justified diagnostics/export. Exit: complete
raw evidence packages for identical physical traces; no production status.

## 4 — Numerical-gate evaluation

Entry: both evidence packages exist. Evaluate mandatory gates before any visual score.
A failing candidate remains failed or not evidenced; appearance cannot compensate.
Exit: signed gate disposition and uncertainty record.

## 5 — Visual and performer evaluation for passing candidates

Entry: at least one candidate passes every mandatory numerical gate. Evaluate raw
material state before linear optics and presentation, using licensed temporal evidence
and disclosed performer criteria. Static refraction and absorption controls do not rank
momentum closures. Exit: comparative evidence with no automatic winner.

## 6 — Solver-family ADR

Entry: specialist criticism, gate evidence, visual/performer evidence, sensitivity
analysis, and named hardware/software measurements exist. Record selection, rejection,
or reopening of the research question in an ADR. Exit: explicit authorization boundary;
no selection is implied by reaching this stage.

## 7 — Production backend implementation

Entry: a solver-family ADR authorizes bounded production work. Implement only the
selected Closed Saturated Thin-Gap Cell backend while preserving the architecture,
GPU-residency, diagnostic provenance, and single-GPU-first constraints. Exit criteria
must be defined by that later ADR and implementation plan.

Free-surface films, gas/cavitation, reservoirs, global plate separation, N-phase physical
mixtures, vertical layering, resolved/dispersed conversion, particle fluids, full 3D,
phone/browser targets, and dual-GPU execution remain deferred research. Each requires a
separate apparatus or architecture decision rather than expansion of Stages 1–7.
