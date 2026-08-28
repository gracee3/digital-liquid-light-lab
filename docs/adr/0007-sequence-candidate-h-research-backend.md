# ADR 0007: Sequence Candidate H Research Backend

Status: Accepted

Context: [ADR 0006](0006-closed-saturated-thin-gap-cell.md) selects the Closed
Saturated Thin-Gap Cell but not a solver. The continuum documents now separate two flow
closures. The independent
[Candidate H audit](../research/mathematics/review-h-continuum-readiness.md) assigns H1:
H's narrowed formal continuum equations are ready for a discrete-invariant
specification. [Candidate M](../research/mathematics/candidate-m-continuum-spec.md)
remains blocked because neither proposed profile closure supplies one consistent
mass--momentum--moving-wall--energy derivation.

Running an H/M prototype comparison now would compare a bounded continuum candidate
with an unresolved family. It would measure formulation maturity and implementation
choices rather than answer the production solver question. Conversely, moving H
directly into production would turn continuum readiness into an unevidenced selection.

Decision: Sequence Candidate H as the first **research backend**, subject to the
[H-first gate](../research/h-first-research-backend-gate.md):

1. preserve the completed H continuum-readiness audit;
2. specify H's discrete invariants and diagnostics without selecting a method;
3. implement a disposable low-resolution H prototype behind `SimulationBackend` only
   after that specification is accepted;
4. evaluate mandatory numerical gates before optics or aesthetic tuning;
5. evaluate H's optical and performer response only after numerical passage;
6. classify failures as physics, numerics, optics, controls, resolution, or artistic
   direction before changing the continuum model;
7. record a research disposition; and
8. defer production selection and implementation to a later production solver ADR.

This order is a research-sequencing decision, not a production solver selection and not
a finding that H is superior to M. The H/M comparison protocol is deferred while M's
continuum blocker remains open.

The H prototype remains bound by the existing architecture: simulation stays behind
`SimulationBackend`; rendering consumes representations and never input events or
simulation mutation; evolving fields remain GPU-resident except for justified
diagnostic/export readback; and one named GPU is designed and validated first. This ADR
does not choose an API change, discretization, solver, storage layout, precision,
resolution, performance target, or GPU model.

Candidate M work resumes only if:

- a numerically passing H prototype still misses an evidenced momentum-dependent
  performer target after failure classification;
- H begins accumulating undocumented inertial force or memory laws; or
- a specialist supplies a tractable energy-consistent M derivation closing one profile,
  mass/momentum transport, wall and moving-plate terms, boundary work, and energy.

Consequences:

- H1 permits the H discrete-invariant specification; it does not by itself authorize
  prototype implementation.
- Any later prototype is disposable research code, not production support, and must
  earn numerical evidence independently of appearance.
- Candidate M, Review A, Review B, and their source identities remain unchanged.
- Static visual references remain morphology/optical evidence, never motion evidence.
- Formal H gap work remains a reduced-model identity, not complete physical plate
  traction or actuator mechanics.
- Any added artistic law requires separate approval and explicit nonphysical labeling.
- Measurements retain commit, adapter, backend, driver, OS, toolchain, parameters, and
  method provenance. Targets and hypotheses are not measured results.
- A later production solver ADR may recommend H, resume or choose a closed M, refine the
  model, or reconsider the apparatus; this ADR predicts none of those outcomes.

Alternatives:

- Implement H and M simultaneously. Rejected now because M is not continuum-ready and
  the result would confound maturity with model quality.
- Implement M first. Rejected until one M closure has a consistent derivation.
- Select H for production immediately. Rejected because no discrete, numerical,
  optical, performer, or hardware evidence exists.
- Reconsider the apparatus immediately. Deferred because H1 supplies a bounded way to
  test the selected apparatus before reopening it.

Reconsider when: the H audit is invalidated; the H discrete or numerical gates expose a
continuum failure; a numerically passing H misses an evidenced momentum-dependent
requirement; H starts acquiring undocumented inertial laws; a tractable M derivation is
accepted; or evidence requires a different apparatus. Reconsideration changes research
order only through a new or superseding ADR and never silently widens production scope.
