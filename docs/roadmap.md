# Staged roadmap

The Closed Saturated Thin-Gap Cell in [ADR 0006](adr/0006-closed-saturated-thin-gap-cell.md)
is the selected first research apparatus. [ADR 0007](adr/0007-sequence-candidate-h-research-backend.md)
sequences Candidate H as the first research backend; it does not select a production
solver. Production implementation remains frozen through Stages 1–7. The analytic
preview remains a pipeline proof, not a fluid solver or benchmark. The detailed entry,
exit, and failure-classification rules are in the
[H-first gate](research/h-first-research-backend-gate.md).

<a id="1--gpu-resident-2d-incompressible-slice"></a>
The former Stage 1 wording, “GPU-resident 2D incompressible slice,” is retired. This
compatibility anchor remains only so the immutable historical reviews continue to link
to the contradiction they identified; it is not a current stage or commitment.

## 0 — Architecture bootstrap

Entry: clean initial repository. Exit: compiling six-member workspace; validated assets;
input → fixed-step analytic backend → representation → renderer → presented native
frames; documented boundaries. No solver claim.

## 1 — Candidate H continuum-readiness audit

Entry: the apparatus decision, common continuum contract, Candidate H, Candidate M, and
historical reviews are fixed at an exact baseline. Independently re-derive H's
gap-weighted variation, pressure compatibility, conservation, fixed-gap limit, gravity,
and formal energy/work identity; audit regime, wetting, material exchange, pigment, and
visual scope against primary sources. Do not edit the source contract during the audit.

Exit: an H0, H1, or H2 result with source-geometry mismatches, access failures,
dimensional checks, blocking criteria, and human-specialist questions. The
[independent audit](research/mathematics/review-h-continuum-readiness.md) records
**H1** after narrowing formal gap work, physical source energy, and variable-gap claims.
Candidate M remains unchanged and blocked. H1 permits Stage 2 only.

## 2 — Candidate H discrete-invariant specification

Entry: H1 remains intact. Define implementation-neutral evidence for `q_0 + q_1 = b`,
inventories, moving-gap continuity, pressure compatibility and gauge independence,
phase and pigment bounds, carrier consistency, density-matched tilt, fixed-gap
dissipation, formal reduced-model gap work, equilibrium/rest, nonfinite states,
correction ledgers, convergence, and minimum meaningful structures. Define smooth-gap
admission and trace rejection outside H's positive, volume-neutral, shallow/slow
envelope.

Exit: the [discrete packet](research/numerics/h-discrete-state-and-operators.md) fixes a
reference finite-volume state, operators, schedule, conservation/work demonstrations,
failure semantics, and reproducible tests. The
[independent numerical audit](research/reviews/review-c-h-discrete-numerics.md) required
six bounded corrections, traced by the
[correction record](research/numerics/h-discrete-audit-correction-record.md). The
[targeted closure review](research/reviews/review-d-h-discrete-correction-closure.md)
closed five findings and identified the remaining integrated-assembly correction. The
final targeted [HDA-003 review](research/reviews/review-e-hda003-integrated-continuity-closure.md)
closed that correction, so all six required corrections are closed. The edited
[readiness review](research/numerics/h-discrete-readiness-review.md) remains the
corrected specification authority. The
monolithic AVF/discrete-gradient schedule remains only the corrected moving-gap
reference; no implementation precision, GPU storage, solver library, performance, or
production method is selected. Stage 2 closure permits the bounded Stage 3
[implementation plan](research/implementation/h-disposable-implementation-plan.md) and
[ADR 0008](adr/0008-candidate-h-research-implementation-boundaries.md); neither
authorizes implementation.

## 3 — Disposable low-resolution Candidate H backend

Candidate H WP1–WP4's residual/Jacobian boundary and serial dense fixed- and moving-gap
CPU oracle are independently accepted for bounded research progression at remotely
verified gate `5960b5e2643d2f2886de274ea32b98c32039128b`. This is a bounded `f64`
research result within `nx<=16`, `ny<=16`, and `N<=256`, not manufactured-convergence
evidence, a benchmark, GPU backend, production solver selection, or universal regime
claim. WP5 may now implement only the separately authored continuum generator,
independence tests, and explicit scale gate; full convergence and every later package
remain conditional on their governing gates.

Entry: the H discrete-invariant specification is independently accepted and a bounded
implementation plan identifies every required diagnostic. The plan is complete and
received independent [Review F](research/reviews/review-f-h-disposable-implementation-plan.md).
Its eight bounded required corrections are incorporated and traced by the
[plan-audit correction record](research/implementation/h-plan-audit-correction-record.md),
but they still require targeted independent closure verification.

**WP1–WP4 accepted for bounded research progression; WP5 remains unproven.** Only the
bounded WP5 continuum-generator, independence, and scale-gate package is authorized
next. No above-envelope dense solve or unreviewed sparse path is authorized. GPU work,
renderer migration, numerical or performance claims, visual scoring, H/M comparison,
and production-solver selection remain unauthorized. Any later research backend remains behind
`SimulationBackend`. Rendering consumes representations and never input events
or simulation mutation. Keep evolving fields GPU-resident; readbacks require explicit
diagnostic/export rationale. Design and validate one named GPU first.
[The work-package gates](research/implementation/h-work-packages-and-gates.md) keep the
CPU oracle, GPU conformance, solver spike, desktop diagnostics, and numerical evaluation
separate. Planning completion does not satisfy the separate implementation-authorization
entry condition.

Exit: complete raw evidence packages for the accepted traces. Shader compilation,
mock execution, frame presentation, or attractive output alone is not solver evidence
and never confers production status.

## 4 — Candidate H numerical gates

Entry: raw H prototype evidence exists. Evaluate closure, inventories, bounds, carrier
support, pressure residual/compatibility, gauge invariance, density-matched tilt,
fixed-gap dissipation, formal moving-gap work residual, equilibrium/parasitic flux,
rest, nonfinite states, convergence, sensitivity, and minimum meaningful scale before
optics or aesthetic tuning.

Exit: signed H numerical disposition with provenance and uncertainty. A failed gate
remains failed; appearance cannot compensate. Targets and hypotheses are not measured
results, and every measurement names commit, adapter, backend, driver, OS, toolchain,
parameters, traces, and method.

## 5 — Candidate H optical and performer evaluation

Entry: H passes every mandatory numerical gate in a bounded regime. Evaluate raw
material state before linear optics and presentation. Use licensed temporal evidence or
controlled observation for onset, pacing, reversal, and release; stills remain
morphology and optical evidence only. Static absorption, refraction, and presentation
controls do not establish momentum behavior.

Exit: unaggregated evidence for resolved morphology, optical legibility, performer
control, and measured tractability. Cellular emulsion and smooth radial pressure are H
hypotheses; stretched marbling is unproved; clear orbs and saturated projection require
optics; persistent swirl/overshoot lies outside H; unresolved microdroplet detail stays
deferred.

## 6 — Adopt/refine H, add separately approved artistic laws, resume M, or reconsider the apparatus

Entry: numerical and optical/performer evidence exists. First classify each miss as
physics, numerics, optics, controls, resolution, or artistic direction. Do not repair an
optical, resolution, or control miss with an undocumented fluid force.

Exit: a research disposition may recommend H for the production ADR, refine H within
its documented closure, propose a separately approved and explicitly nonphysical
artistic law, resume M, or reconsider the apparatus. M resumes only after a numerically
passing H still misses an evidenced momentum-dependent target, H begins accumulating
undocumented inertial laws, or a specialist supplies a tractable energy-consistent M
derivation. No outcome is automatic.

## 7 — Production solver ADR

Entry: specialist criticism, H gate evidence, optical/performer evidence, sensitivity,
failure classification, and named hardware/software measurements are complete enough
for a bounded decision. Record selection, rejection, refinement, M resumption, or
reopening of the apparatus question in a new ADR.

Exit: an explicit production authorization boundary. ADR 0007's H-first order and the
mere existence of an H prototype do not select the production solver. The H/M comparison
protocol remains deferred unless M first becomes continuum-ready.

## 8 — Production backend implementation

Entry: a production solver ADR authorizes bounded work. Implement only the selected
Closed Saturated Thin-Gap Cell backend while preserving `SimulationBackend`, renderer
separation, GPU residency, diagnostic provenance, and single-GPU-first constraints.
Exit criteria must be defined by that later ADR and implementation plan.

Free-surface films, gas/cavitation, reservoirs, global plate separation, N-phase physical
mixtures, vertical layering, resolved/dispersed conversion, particle fluids, full 3D,
phone/browser targets, and dual-GPU execution remain deferred research. Wall energies,
transverse meniscus curvature, contact-angle hysteresis, physical plate traction, and
actuator mechanics are also outside the current H closure. Each requires a separate
model or apparatus decision rather than silent expansion of Stages 1–8.
