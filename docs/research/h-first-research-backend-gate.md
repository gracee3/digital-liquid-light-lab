# Candidate H First-Research-Backend Gate

Status: **active research sequence; H1 permits the discrete-invariant specification;
no backend implementation or production solver is authorized by this document**

Authority: [ADR 0007](../adr/0007-sequence-candidate-h-research-backend.md)

Continuum basis: [common contract](mathematics/common-continuum-contract.md),
[Candidate H](mathematics/candidate-h-continuum-spec.md), and the independent
[H continuum-readiness audit](mathematics/review-h-continuum-readiness.md)

## 1. Decision boundary

Candidate H has an H1 formal continuum disposition. Candidate M remains blocked on a
joint profile, momentum, moving-wall, and energy derivation. The project will therefore
sequence one bounded H research backend before deciding whether M work is necessary.
This is sequencing by current continuum readiness, not a finding that H is visually
better, numerically easier, faster, or suitable for production.

This gate does not choose or change:

- a spatial or temporal discretization;
- a pressure algorithm, nonlinear solver, preconditioner, or tolerance;
- textures, buffers, layouts, precision, resolution, or serialization;
- an application input API, `SimulationBackend`, or renderer interface;
- production hardware, performance targets, or a production solver; or
- the unchanged Candidate M specification or historical independent reviews.

The analytic preview remains a pipeline proof. It is not Candidate H, a fluid solver,
or a benchmark.

## 2. Readiness outcomes

The continuum audit defines three outcomes:

| Outcome | Meaning | Permitted next work |
| --- | --- | --- |
| H0 | A dimensional, variational, conservation, pressure, gravity, or energy failure prevents a coherent H continuum contract. | Stop H before discrete work and reconsider the model or apparatus. |
| H1 | The narrowed formal continuum contract is internally coherent. | Write and review the H discrete-invariant specification. No implementation follows automatically. |
| H2 | Fixed-gap H closes, but variable-gap variation, compatibility, or work remains blocked. | Specify fixed-gap invariants only; do not implement or test variable-gap actuation. |

The recorded result is **H1**. It depends on preserving the audit's narrow meaning of
$\mathcal W_b$: formal work in the chosen reduced energy identity, not complete physical
plate traction. If later review breaks that identity, the project must reclassify H as
H2 or H0 rather than preserve H1 by assertion.

## 3. Ordered research sequence

### Gate 1 — continuum-readiness audit

Exit evidence:

- the gap-weighted $q_1=b\phi$ variation, boundary term, units, and normalization are
  independently reproduced;
- phase summation, inventory, pressure compatibility, fixed-gap reduction, energy signs,
  and gauge invariance are reproduced;
- material exchange, carrier pigment, density-contrast gravity, wetting, and smooth-gap
  assumptions have explicit boundaries; and
- the result is H0, H1, or H2 with source-geometry mismatches and unresolved specialist
  questions retained.

Disposition: **complete, H1**. The audit is a project pre-review, not credentialed human
specialist sign-off or experimental validation.

### Gate 2 — H discrete-invariant specification

Entry: H1 remains intact.

The next document must define evidence and acceptance logic before selecting a method.
It must cover at least:

- discrete $q_0+q_1=b$ closure and moving-gap residuals;
- phase, mixture-mass, and carrier-pigment inventory ledgers;
- phase and pigment bounds, absent-carrier support, and every correction/clamp ledger;
- pressure compatibility, pressure-gauge independence, and the density-matched tilt
  null test;
- fixed-gap reduction and fixed-gap unforced dissipation;
- a discrete counterpart or residual for the *formal reduced-model* energy/work identity,
  without calling it physical plate traction;
- smooth-gap admission checks and trace rejection outside the positive, volume-neutral,
  shallow/small-slope/slow H envelope;
- equilibrium, parasitic flux, rest, reversal/cessation, nonfinite-state, and failure
  diagnostics;
- convergence and sensitivity over grid, interface width, time step, solver tolerance,
  mobility, and admissible gap histories; and
- a declared minimum meaningful $d_{\min}/\ell$ and no physical claim below it.

The specification must remain formulation-aware but implementation-neutral. It must not
choose GPU storage, precision, a particular pressure solver, or production tolerances.

### Gate 3 — disposable low-resolution H backend

Entry: the discrete-invariant specification is accepted and a bounded implementation
plan identifies its diagnostics.

The prototype is disposable research code behind `SimulationBackend`. Evolving field
state remains GPU-resident; any readback requires an explicit diagnostic or export
rationale. Rendering consumes representations and never input events or simulation
mutation. Work targets one named GPU first; multi-GPU work remains out of scope.

The prototype is not production support. Mock execution, shader compilation, or frame
presentation alone is not evidence that Candidate H solves its continuum equations.

### Gate 4 — H numerical gates

Entry: raw evidence exists from the disposable backend.

Mandatory gates precede optics or aesthetic tuning:

| Gate family | Required evidence |
| --- | --- |
| Gap and phase closure | Moving-gap residual, $q_0+q_1-b$, phase inventories, and boundary fluxes |
| Pressure | compatibility, native residual, gauge-invariance test, and rejected inadmissible histories |
| Bounds and support | phase and pigment extrema, carrier support, correction counts and amounts |
| Energy and rest | fixed-gap dissipation; formal moving-gap work residual; equilibrium/parasitic flux; nonfinite states |
| Tilt | common-density pressure adjustment and density-matched null; density-contrast response kept separate |
| Pigment | complete carrier-flux consistency, inventory, diffusion, and no prohibited cross-carrier transfer |
| Resolution | grid/time/interface/mobility/tolerance sensitivity and $d_{\min}/\ell$ classification |
| Provenance | commit, adapter, backend, driver, OS, toolchain, parameters, traces, diagnostics, and measurement method |

A failed or missing mandatory gate remains failed or not evidenced. Appearance cannot
offset it. Measurements must be labeled with their actual hardware/software provenance;
targets and hypotheses must not be reported as results.

### Gate 5 — H optical and performer evaluation

Entry: H passes every mandatory numerical gate in a bounded regime.

Evaluate raw material state before linear optics and presentation. Cellular emulsions
and smooth radial pressure response are direct H research hypotheses. Stretched
marbling is plausible but unproved. Clear-liquid orbs and saturated projection require
separate optical evidence. Microdroplet detail below the declared meaningful scale is
deferred. Persistent swirl, inertial overshoot, and ballistic release are outside H's
physical closure.

Static references provide morphology and optical cues only. Timing, pacing, onset,
reversal, and release require licensed temporal evidence or controlled performer
observation. Optical success cannot convert a numerical failure into a pass.

### Gate 6 — research disposition

Classify every miss before changing a model:

| Class | Examples | First response |
| --- | --- | --- |
| Physics | H lacks a required momentum-dependent response inside an evidenced apparatus regime | Record the missing behavior; consider the M-resumption criteria below. |
| Numerics | conservation, bounds, residual, convergence, or stability failure | Correct or reject the disposable method without changing continuum claims. |
| Optics | material state is credible but absorption/refraction/presentation is not | Correct the renderer or optical law; do not add a fluid force. |
| Controls | the physical trace is valid but performer mapping is not legible | Revise the control mapping while preserving the continuum input meaning. |
| Resolution | the target lies below $d_{\min}$ or is not converged | Increase evidenced resolution or defer the target; do not synthesize hidden droplets. |
| Artistic direction | a passing physical response is not the desired composition | Record the preference; use a separately approved, explicitly artistic law if appropriate. |

The disposition may recommend H for the later production ADR, refine H within its
documented closure, propose a separately approved artistic law, resume Candidate M,
or reconsider the apparatus. None is automatic.

### Gate 7 — production solver ADR

Entry: the research disposition, numerical evidence, optical/performer evidence,
sensitivity, and named hardware/software measurements are complete enough for a decision.

A new ADR must select, reject, or reopen the production solver question. This gate and
ADR 0007 do not pre-answer it.

### Gate 8 — production implementation

Entry: a production solver ADR explicitly authorizes bounded implementation. Production
work must preserve the architecture, GPU-residency, diagnostic provenance, and
single-GPU-first guardrails.

## 4. Candidate M resumption criteria

Candidate M resumes only when at least one of these is recorded with evidence:

1. A numerically passing H prototype still misses a required, momentum-dependent
   performer target after physics, numerics, optics, controls, resolution, and artistic
   direction have been separated.
2. H begins accumulating undocumented inertial memory, overshoot, vortical persistence,
   or other force laws that contradict its no-independent-momentum closure.
3. A specialist supplies a tractable, energy-consistent M derivation that closes one
   gapwise profile, mass/momentum transport, wall drag, moving-wall terms, boundary work,
   and kinetic-plus-interface energy.

M does not resume merely because H is first, because an H prototype is immature, or
because an optical or resolution failure resembles a physics failure. If M resumes, its
continuum blocker closes before a discrete specification or implementation begins.

## 5. Change control and handoff

Any durable change to the apparatus, H continuum equations, physical wetting/traction
claims, research sequence, or production authorization requires an ADR. A separately
approved artistic law must be named, parameterized, provenance-visible, and excluded
from physical H validation. It must not be hidden in the renderer or described as a
continuum result.

At each handoff, report:

- which gate entered and exited;
- exact commit and dirty-state status;
- target, hypothesis, or measured-result labels;
- hardware/software provenance for measurements;
- passed, failed, missing, and out-of-scope evidence;
- diagnostic/export readback rationale; and
- the next authorization boundary.
