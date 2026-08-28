# Candidate H Reference Oracle Plan

Status: Proposed research instrument; implementation not authorized

Date: 2026-08-28

## 1. Purpose and non-purpose

The CPU oracle is a small-grid, serial, deterministic `f64` instrument for checking the
approved Candidate H discrete system. It will evaluate operators and the exact Schedule
R residual, reproduce algebraic gates, produce reference accepted states, run the
independent manufactured solution, diagnose nonlinear failures, and supply comparison
data for individual GPU kernels.

It is not a performance backend, desktop fallback, second application, production
simulator, or source of new mathematics. It may not silently replace the GPU backend
when the GPU fails. Its authority comes only from independently reviewable agreement
with the [state/operator](../numerics/h-discrete-state-and-operators.md),
[time-coupling](../numerics/h-time-coupling-and-solves.md), and
[invariant](../numerics/h-discrete-invariants-and-gates.md) specifications.

## 2. Location and semantic boundary

Plan the oracle in a single later private workspace member,
`crates/liquid-light-h-research`, with conceptual modules:

```text
contract/       versioned grid, run card, step result, diagnostics, reductions
operators_cpu/  serial f64 finite-volume operators
residual_cpu/   exact Schedule R residual and derived fields
jacobian_cpu/   finite-difference Jacobian and verification
newton_cpu/     project-owned damped-Newton driver, added only after its gate
evidence/       deterministic writers and comparison readers
tests/          fixtures, identities, manufactured solution, failure cases
```

This is a planning map, not a source-tree change. `liquid-light-core` keeps generic
product assets, and `liquid-light-sim` keeps the product backend boundary. The oracle
does not implement `SimulationBackend`; the GPU-backed H adapter eventually does.

## 3. Unknowns, prescribed data, and residual

For `N` cells, pack the independent vector in the exact order

```text
x = [q1_next[0..N], mu_bar_Q[0..N], p[0..N], lambda_p]
```

so its length is `3N + 1`. A fixture records row-major cell identity, then the x-face
and y-face identity/catalog separately. The residual uses the same block order:

```text
R = [R_mu[0..N], R_phase[0..N], R_cont[0..N], R_gauge]
```

There are `N` chemical-potential rows, `N` phase rows, `N` integrated-continuity rows,
and one gauge row. `R_cont` is assembled only in volume units from certified stored
cell increments and one time-integrated value per face:

\[
R_C^{\mathrm{cont}}
= \Delta V_C + \sum_{f\subset\partial C}s_{Cf}\,\Delta\mathcal V_f,
\qquad \Delta\mathcal V_f=\Delta t\,A_fF_f.
\]

No authoritative cell-rate array exists. Diagnostic `Delta V / Delta t` values, if
requested, are derived after assembly and cannot feed pressure or continuity.

Prescribed data are the old accepted state, certified positive old/new gap and stored
`Delta V`, the common step duration, material parameters, a potential held fixed for
the solve, admitted source/exchange data, boundary closure, quadrature policy, solver
controls, and reduction identity. Derived data include `q0 = b - q1`, phase fraction,
face coefficients, the single total face flux, phase flux, dissipation, energy/work
terms, and normalized diagnostics. Derived arrays are recomputed from the trial unknown
and never promoted to independent unknowns.

## 4. Linearization and root-solver decision

### 4.1 Selected first-oracle method

Select a dense finite-difference Jacobian plus a dense, partial-pivoting direct solve,
wrapped by a small project-owned damped-Newton driver. This choice favors traceability:
every residual column, pivot failure, trial step, domain rejection, and line-search
decision can be captured for a tiny fixture.

An explicit sparse Jacobian plus sparse direct solve is deferred until a named gate
shows that mandatory manufactured/refinement work cannot be run responsibly within the
dense envelope. Matrix-free Jacobian-vector products plus Krylov are rejected for the
first oracle because residual/Jacobian faults can be confounded with Krylov and
preconditioner faults. They remain candidates for the GPU solver spike.

The initial reviewable slice implements the residual and finite-difference Jacobian but
stops before a complete Newton step. This creates an independent residual/Jacobian gate
before globalization and linear-solver behavior enter the evidence.

### 4.2 Dense research envelope

Routine dense accepted-state generation is capped at `16 x 16` cells (`N = 256`,
`3N + 1 = 769`). An `f64` dense Jacobian of that size is about 4.5 MiB before solver
workspace. This is a storage bound, not a runtime or performance prediction. A run card
outside the reviewed envelope must fail as unsupported; it may not silently allocate a
larger dense solve.

Operator-only and residual-only convergence runs can exceed that envelope because they
do not materialize the dense Jacobian. The required three-level manufactured-solution
suite and any solved `32/64/128` refinement series need an explicit scale gate: either
the experiment demonstrates a safe reviewed dense extension, or a later package adds
an independently checked sparse/reference path. The test may not be weakened to fit
the first solver.

## 5. Residual and Jacobian evaluation

1. Validate schema/version, geometry, coefficient domains, certified stored gap-volume
   compatibility, fixed potential, and deterministic catalog identities before packing.
2. Derive all fields from `x` without clipping or repair.
3. Evaluate each face flux once in face-index order; adjacent cells consume the same
   stored value with opposite orientation signs.
4. Assemble the four residual blocks in their declared units and retain the bordered
   pressure/gauge row.
5. Form dimensionless reporting residuals with the scales declared in the run card;
   scaling never changes the governing residual or stored evidence.
6. Evaluate nonfinite/domain predicates before returning a usable residual.

For Jacobian column `j`, choose a recorded perturbation from variable scale and `f64`
spacing. Use a central difference only when both perturbed states pass pre-assembly
domain validation. If exactly one side is admissible, use the declared one-sided
formula and mark the column. If neither side is admissible, fail Jacobian construction;
do not clip, project, or alter the physical state. The evidence records perturbation,
stencil, and residual-evaluation result for every column.

Verify the dense Jacobian before Newton by:

- column comparisons on tiny fixtures where selected entries have independent analytic
  derivatives;
- directional checks against independently chosen deterministic directions and a
  decreasing perturbation sequence;
- exact zero/constant-state and integrated-continuity structural rows; and
- a gauge-direction check that distinguishes the expected pressure null direction from
  the bordered system.

These are diagnostics with convergence trends, not universal hard-coded tolerances.

## 6. Scaling, direct solve, and globalization

Variable scaling is a diagonal map declared by semantic block: conservative amount,
chemical potential, pressure, and gauge multiplier. Residual scaling separately uses
the normative block scales from the discrete specification, including volume for
continuity. Scaling is used to condition and compare the root system; raw values and
units remain in evidence.

After the residual/Jacobian gate, the project-owned Newton driver will:

1. solve the scaled square Newton system with partial-pivoting dense LU;
2. reject a singular/nonfinite/ill-conditioned-as-defined-by-the-run-card factorization
   with a reason code;
3. test the full trial step, then deterministically halve the step at most the run-card
   limit;
4. admit a trial only when all gap, phase/coefficient, quadrature, and finite-value
   domains hold and the declared residual merit decreases sufficiently;
5. use `0.5 * ||R_scaled||_2^2` only as a globalization measure, not as a replacement
   scalar optimization problem; and
6. commit state only after nonlinear residual, update, invariant, quadrature, and
   evidence checks all pass.

The proposed default research caps are 20 Newton iterations and 12 deterministic
halvings, with a schema hard cap of 50 Newton iterations. They are planning defaults,
not convergence guarantees or precision-independent admission tolerances. A run card
must state actual values.

Initial guess:

- `q1_next` starts at the old accepted conservative amount adjusted only by already
  admitted prescribed exchange data;
- `mu_bar_Q` starts from the old state's constitutive evaluation or the prior accepted
  value when semantically valid;
- `p` starts from the prior accepted mean-zero pressure, otherwise zero; and
- `lambda_p` starts at zero.

No failed attempt mutates the old accepted state. Failure evidence includes last valid
trial, raw/scaled residuals, update norm, line-search history, domain predicate,
factorization status, quadrature status, and iteration cap. Recovery means changing a
new run card or reducing a proposed time step through an explicitly recorded policy;
the same failed step is never silently repaired.

## 7. Dependency assessment

This is a 2026-08-28 planning snapshot. Versions are exact candidates, not manifest
changes. The repository currently contains none of them and grants no license; a later
dependency change therefore requires an explicit build and license review.

| Candidate | Version considered | License / implementation | Capability relevant to H | Determinism and build implications | Decision |
| --- | --- | --- | --- | --- | --- |
| Existing workspace graph | Pinned baseline | Existing repository dependencies | No dense/sparse factorization or square nonlinear root solver is present | No added build cost, but writing numerical factorization on top of `wgpu`, `serde`, or configuration crates would be a category error | Insufficient by itself; reuse `serde`/TOML/tracing only for contract and evidence. |
| `faer` | `0.24.4` | MIT; pure Rust | Dense LU/QR and solve traits; sparse data/direct and matrix-free facilities leave a later scale path | MSRV 1.84. Default features include Rayon and sparse extras; proposed use disables defaults, enables only required `std`/dense linear algebra, and forces serial execution. Registry archive is about 1.90 MB; default graph is broader than the first slice needs. Active release 2026-06-24. | **Provisional accept for dense factorization only**, after a compile/API/license probe. Project code owns residual, Jacobian, Newton, scaling, and failure semantics. |
| `nalgebra` | `0.35.0` | Apache-2.0; pure Rust by default | Dynamic dense matrices and partial-pivoting LU are sufficient for the bounded oracle | MSRV 1.89. Registry archive is about 0.40 MB; broad generic geometry/algebra API exceeds this problem. Serial calls are straightforward. Active release 2026-05-24. | Viable fallback if `faer`'s minimal feature graph or API is unsuitable; do not add both. |
| `nalgebra-sparse` | `0.12.0` | Apache-2.0; pure Rust | Sparse storage and operations | Official documentation describes sparse system solvers as limited/not yet provided at the needed level. A separate direct solver would still be required. | Reject for the first oracle and do not count it as a scale solution. |
| `argmin` | `0.11.0` | MIT OR Apache-2.0; pure Rust | Optimization framework; its Newton method uses scalar objective gradient and Hessian to find a stationary point | MSRV compatible with the workspace; registry archive about 0.12 MB. Its abstraction is semantically the wrong root problem despite active maintenance. | Reject. Schedule R is `R(x)=0`, not unconstrained minimization of a scalar objective. |
| Project-owned Newton root driver | New, small local module | Repository code; delegates factorization | Packs/scales `R(x)=0`, builds finite-difference Jacobian, applies damping/domain admission, and emits failure evidence | Small focused build surface and fully deterministic serial control; numerical policy remains project-reviewable | **Accept**, after the residual/Jacobian gate. It must not implement its own LU or become a general optimization framework. |
| Project-owned dense algebra | N/A | Repository code | Could implement Jacobian storage and LU from scratch | Maximizes local code and numerical-review burden; pivoting and error analysis would become project obligations | Reject LU implementation. Own only the small root driver and semantic assembly. |

Primary project-relevant upstream records:

- [`faer` 0.24.4 documentation](https://docs.rs/faer/0.24.4/faer/) and
  [partial-pivot LU](https://docs.rs/faer/0.24.4/faer/linalg/solvers/struct.PartialPivLu.html);
- [`nalgebra` 0.35.0 documentation](https://docs.rs/nalgebra/0.35.0/nalgebra/) and
  [dynamic LU](https://docs.rs/nalgebra/0.35.0/nalgebra/linalg/struct.LU.html);
- [`nalgebra-sparse` 0.12.0 documentation](https://docs.rs/nalgebra-sparse/0.12.0/nalgebra_sparse/); and
- [`argmin` 0.11.0 documentation](https://docs.rs/argmin/0.11.0/argmin/) and its
  [scalar-objective Newton contract](https://docs.rs/argmin/0.11.0/argmin/solver/newton/struct.Newton.html).

The canonical `faer` project moved from GitHub to Codeberg. The Codeberg project page
was inaccessible to automated review, so maintenance is bounded here by the official
crate release record and the repository mirror; this access limitation must remain in
any dependency ADR or review.

## 8. Determinism and evidence

The oracle is single-threaded. Cell, face, residual, Jacobian-column, norm, inventory,
energy, and certificate reductions use named orders/trees from the run card. Library
parallelism is disabled. The factorization path, pivot order as exposed by the library,
line-search candidates, and every early exit are recorded.

A checkpoint is an immutable accepted-state record containing the run-card hash,
state-step ID, all four unknown blocks, prescribed/derived data required for replay,
raw residuals, diagnostics, and build/hardware provenance. Failed attempts produce
evidence but no checkpoint that can be loaded as an accepted state. The complete format
and untracked location are defined in
[the run-card/evidence contract](h-run-card-and-evidence-contract.md).

## 9. Oracle gates

The oracle may produce reference accepted states only after:

1. grid/orientation and shared-face tests pass;
2. HDA-003 stored-volume and awkward-`Delta t` regression passes without rate assembly;
3. fixed-gap free-energy/discrete-chain identities pass at algebraic/roundoff scale;
4. residual block units/scales and the `3N + 1` border are independently checked;
5. finite-difference Jacobian directional studies show the expected convergence region;
6. domain, nonfinite, line-search, iteration-cap, and factorization failures propagate;
7. fixed-gap Newton fixtures converge reproducibly under recorded controls; and
8. moving-gap work, potential events, quadrature chain defect, and manufactured
   convergence pass their later work-package gates.

Passing these gates establishes an oracle for the stated run cards. It does not establish
GPU conformance, performance, production suitability, or physical fidelity beyond the
approved Candidate H contract.
