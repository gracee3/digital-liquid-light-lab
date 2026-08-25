# Engineering guardrails

- Keep simulation behind `SimulationBackend`; rendering consumes representations and never input events or simulation mutation.
- Keep evolving field state GPU-resident once solvers arrive. Readbacks require an explicit diagnostic or export rationale.
- Label claims as targets, hypotheses, or measured results and retain hardware/software provenance for measurements.
- Prefer focused dependencies and commits. Run `just validate` before handoff.
- Record durable architectural changes in an ADR.
- Design and validate one GPU first. Multi-GPU work is out of scope until an ADR changes this policy.
- Do not describe the analytic preview as a fluid solver or its output as a benchmark.

