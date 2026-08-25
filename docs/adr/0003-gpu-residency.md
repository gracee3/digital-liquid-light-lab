# ADR 0003: GPU-resident evolving state

Status: Accepted

Context: Regular CPU round trips would serialize later high-rate solvers.

Decision: Keep evolving field state on one GPU; allow readback only for explicit diagnostics/export.

Consequences: GPU tests need careful observability and device-loss recovery design.

Alternatives: CPU solver, per-frame readback, or multi-GPU decomposition.

Reconsider when: measurements show residency harms the selected workload or accessibility requires a CPU path.

