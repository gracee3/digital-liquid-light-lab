# Candidate H Run-Card and Evidence Contract

Status: Review F bounded corrections incorporated; targeted closure verification
pending; implementation not authorized

Date: 2026-08-28

## 1. Authority and compatibility

A Candidate H run card is an immutable, versioned TOML research input. It supplies all
prescribed data needed to prepare one run or trace and names every choice that may alter
the accepted numerical result. CPU and GPU implementations consume the same meanings
and fixture identities even when their arithmetic, storage, and solver internals differ.

The run card does not replace the existing product material, profile, or scene assets.
It references or snapshots research parameters explicitly and cannot inherit an
unstated desktop default. Unknown keys, unknown schema versions, invalid units,
unresolved references, and omitted result-affecting fields fail before solver assembly.

Conceptual checked-in fixtures belong at:

```text
crates/liquid-light-h-research/tests/fixtures/run-cards/v1/*.toml
```

That location is planned, not created by this documentation task. Generated evidence
normally belongs under `target/h-research/evidence/` and remains untracked.

## 2. Versioned schema

The following is semantic pseudodata, not a final Rust API or complete compilable TOML:

```text
schema = "dlll.h-run-card.v1"
id = stable human-readable test/trace identity
description = bounded purpose, never a performance or visual claim

[provenance]
fixture_revision, referenced_input_hashes, deterministic_seed

[backend]
kind = cpu-oracle | gpu-conformance | gpu-research
precision = f64 | f32
algorithm_id, implementation_mode

[grid]
geometry_id = uniform-cartesian-equal-area-v1
nx, ny, lx, ly, origin, cell_order
x_face_order, y_face_order, orientation_convention
closed_perimeter = true

[initial_state]
b, q1, optional_mu, optional_mean_zero_p
construction_id or independently hashed field payloads

[materials]
rho0, delta_rho, eta law and domain, mobility law and domain
epsilon/interfacial parameters, permeability law and domain
other parameters named by the approved discrete contract

[forcing]
body-force field/trace construction, fixed-within-step values, units

[[gap_history.steps]]
step_id, proposed_command, dependent_cell_id
certified_delta_v_bit_patterns or deterministic construction
admission envelope and provenance-visible correction record

[[potential_events]]
accepted_state_id, phi_before, phi_after, ordering

[[sources]]
step_id, phase exchange, pigment source if the optional gate is enabled

[time]
delta_t, number_of_steps, event ordering

[solver]
residual scales, variable scales, iteration caps, globalization controls
linearization/Jacobian ID, initial-guess ID, rejection/retry policy
finite-difference absolute/relative/ULP steps by block
finite-difference multiplier sequence, admissibility/bound policy, sensitivity gates
linear-result contract ID and calibrated required diagnostics, when WP3 is enabled

[quadrature]
rule = composite-eight-node-gauss-legendre
initial_panels, panel_doubling, maximum_panels/work, acceptance diagnostics

[reductions]
catalog_version
volume_certificate_tree_id, cell_sum_tree_id, face_sum_tree_id
norm_tree_id, energy_tree_id, inventory_tree_id

[expected_gates]
required test/gate IDs, expected success/failure class
calibration-record references; no implicit universal tolerance

[diagnostics]
requested scalars, bounded fields, checkpoints, readback rationale
```

Arrays may be inline only for tiny fixtures. Larger analytic or manufactured fields are
generated from a named independent formula and parameter list; externally materialized
payloads use a relative path plus cryptographic hash and schema. An implementation may
not resolve an asset from the process working directory implicitly.

## 3. Shared geometry and state meanings

The schema freezes:

- exactly the approved equal-area uniform Cartesian grid under
  `uniform-cartesian-equal-area-v1`, with `hx = lx/nx`, `hy = ly/ny`, one common cell
  area `|C| = hx*hy`, row-major cell IDs, and separate x/y-face IDs;
- global positive face orientation and each `s_Cf` incidence sign;
- one exact-closed representation for exterior faces;
- SI units or explicit dimensionless scales for every stored field;
- old accepted `b`, certified new `b`, `q1`, derived `q0 = b - q1`, and
  `phi = q1 / b`;
- `mu_bar_Q`, mean-zero pressure, and `lambda_p` meanings;
- conservative pigment amount and fixed carrier support only when pigment is enabled;
  and
- trial, accepted, failed, and derived-view state identities.

The only authoritative gap path is:

```text
performer/fixture command
 -> proposed cell gaps
 -> stored certified Delta V with declared dependent cell/tree
 -> positivity and smooth/slow/shallow admission
 -> integrated face volumes and Schedule R residual
```

No cellwise `Delta V / Delta t` array may enter pressure or continuity. A diagnostic
rate is labeled non-authoritative and derived after the stored-volume certificate. A
rejected trace preserves both proposed and certified-command provenance and does not
choose a different dependent cell silently.

For every admitted cell, the compiler stores `Delta V_C` first, then forms
`Delta b_C = Delta V_C / |C|` once and `b_next_C = b_old_C + Delta b_C` once. Pressure
and continuity consume the original stored `Delta V_C`; neither endpoint subtraction
nor a rate-to-volume reconstruction is allowed. Curved, cut-cell, nonuniform, adaptive,
or non-Cartesian grids are not schema-v1 variants because they require new operator and
boundary proofs. Rectangular cells with `hx != hy` are supported because every cell
still has the same area and the approved x/y operators retain their declared spacing.
Per-cell area arrays, nonuniform coordinate edges, or any unequal cell areas are
rejected during schema validation **before** state construction, gap certification, or
residual assembly with stable reason `unsupported-grid-unequal-area-v1`; evidence
records the geometry ID and offending field or first mismatched cell. An implementation
may internally materialize a constant area array, but that convenience does not imply
unequal-area support. No compatibility, conservation, convergence, or accuracy claim
extends to a rejected geometry.

Potential changes occur only between accepted states. The state is frozen while
recording

\[
\Delta\mathcal W_\Phi
= \left\langle \rho_0 b + \Delta\rho q_1,
  \Phi^+ - \Phi^- \right\rangle_C,
\]

then the new potential is held fixed throughout the next Schedule R solve. Run-card
event order is: optional potential jump at the frozen accepted state; compilation and
admission of the next gap and source trace; Schedule R with the new potential fixed at
every residual/quadrature evaluation and material exchange only through the prescribed
in-step source; then the separately gated pigment update, if enabled. The exact chosen
events are recorded; simultaneous unstated events or alternate ordering are invalid.

## 4. Reduction-tree identity

A reduction identity specifies all of:

```text
leaf catalog and order
association/tree shape
chunk/workgroup partition where relevant
per-node arithmetic operation
empty and singleton behavior
host/device finalization order
```

Names are versioned semantic IDs, not labels chosen after a result is known. CPU
reference runs are serial but still obey the named association. GPU evidence records
its workgroup/tree identity separately; it is compared under calibrated arithmetic
expectations rather than mislabeled as the same reduction.

Test 19's `1/60` materialized-row diagnostic freezes a right-associated tree:

```text
id: hda003-materialized-rows-right-associated-v1
leaves: [r_C1, r_C2, r_C_dagger]
tree: r_C1 + (r_C2 + r_C_dagger)
```

Under the declared binary64 fixture this produces `-0x1.0p-56 V_a`; the left fold
`(r_C1 + r_C2) + r_C_dagger` produces zero and is a different ID. Neither floating
diagnostic is the structural compatibility certificate. Changing the tree never changes
`b`, stored `Delta V`, the shared face object, pressure input, or accepted state.

## 5. Solver controls and accepted/failed result

Solver controls state the independent unknown pack, initial-guess construction,
Jacobian/iteration method ID, dimensional variable and residual scales, absolute and
relative reporting quantities, iteration/work caps, line-search sequence, quadrature
cap, nonfinite/domain checks, and retry policy. Backend defaults may fill only fields
whose value is serialized into the resolved run card before execution.

For WP2, `linearization/Jacobian ID` is exactly `h-fd-jacobian-v1` and binds the
complete rule in the
[oracle plan](h-reference-oracle-plan.md#51-versioned-finite-difference-contract).
The resolved card serializes, by unknown block, the positive variable and residual
scales, dimensionless absolute and relative requested-step components, integer ULP
count, ordered multiplier sequence, shrink/expansion caps, diagnostic-only versus
coefficient-required phase-bound policy, cancellation policy, sensitivity columns and
multipliers, and every calibration-record ID. No implicit backend default survives
resolution. Evidence for every column retains requested and realized steps, `f64` bit
patterns, stencil/formal order, all attempted points and domain outcomes, cancellation
and sensitivity diagnostics, and rejection reason. Pressure entries are perturbed as
independent bordered unknowns; they are not projected through the gauge row.

For WP3, the card additionally names `h-dense-linear-result-v1`, the chosen library and
resolved feature graph, serial-execution policy, required versus optional linear
diagnostics, and calibration record. Stable linear outcomes distinguish nonfinite
input, factorization failure, singular/rank-deficient factors, nonfinite solution,
excessive backward error, required diagnostic unavailable, and an admissible solve.
Library return alone is never acceptance.

An accepted result requires:

- preparation and coefficient-domain admission;
- exact stored-volume and shared-face structural certificates;
- solver success under the declared normalized residual and update criteria;
- finite state and all mandatory invariant/work diagnostics;
- exact provenance/evidence completion; and
- atomic promotion of the trial to a new accepted-state ID.

A failed result retains the prior accepted state and includes one primary reason plus
ordered contributing diagnostics. Reason families are:

```text
schema-or-input
gap-certificate-or-admission
coefficient-domain
quadrature-work-or-chain-defect
linearization-or-linear-solve
nonlinear-globalization-or-iteration-cap
nonfinite
invariant-or-energy-work-gate
gpu-validation-device-or-readback
evidence-write
unsupported-research-envelope
```

Retrying with a new time step or control is a new run-card step linked to the failure;
there is no hidden adaptive mutation. A failed evidence write prevents acceptance
because an unproven state cannot become a reference checkpoint.

## 6. Evidence record

Each attempt writes a directory conceptually shaped as:

```text
target/h-research/evidence/
  <run-card-sha256>/
    <attempt-id>/
      resolved-run-card.toml
      manifest.toml
      diagnostics.csv
      iteration-history.csv
      fields/                 # only requested bounded fields
      checkpoint/             # accepted result only
```

TOML is used for typed metadata because it matches current repository conventions.
CSV is used for inspectable scalar series and tiny rectangular fields. This plan does
not choose a binary field format. Ordinary failed, exploratory, or bulky raw evidence
remains untracked. This correction task creates no evidence artifact.

### 6.1 Mandatory durable decision capsule

Raw output under `target/h-research/evidence/` cannot by itself support a passed gate,
architecture choice, numerical claim, or WP6/WP8/WP12 disposition. Before such a
decision is accepted, an explicitly authorized promotion task must create and review a
tracked capsule at:

```text
docs/research/evidence/h/<gate-or-decision-id>/<capsule-id>/
  decision.toml
  resolved-run-card.toml
  diagnostics-summary.toml
  artifacts.sha256
  fixtures/                    # only small canonical inputs needed by the decision
```

The capsule is a durable decision record, not a dump of every run. It must retain:

- the exact resolved run-card bytes, or a canonical serialized equivalent plus the
  canonicalization ID, and its SHA-256;
- source commit and dirty-state status;
- Rust toolchain/target, dependency-lock identity, exact dependency versions, and
  resolved feature graph;
- relevant CPU and, for GPU evidence, adapter/backend/driver identity;
- a machine-readable diagnostic summary with raw and defect-corrected budgets stored
  as separate fields;
- every expected gate outcome, skip, rejection, and stable failure reason;
- the reduction-tree/catalog identities;
- an algorithm-tagged inventory and hash for every raw artifact on which the decision
  relies;
- any small canonical reference fixture required to reproduce the conclusion; and
- for each large artifact not stored in Git, its durable location, owner/retention
  class, availability status, and hash.

Promotion requires provenance, size, and licensing review and a commit that makes the
capsule reviewable. If a large raw artifact is later discarded and no durable location
remains, the capsule marks it unavailable. A later document may rely only on the exact
inputs, summarized values, fixtures, and other details that remain reproducible from
the capsule; it may not cite an unrecoverable raw detail. If the capsule is insufficient
to audit the proposed conclusion, the gate or decision remains unpassed. Exploratory
failures need no capsule unless a later claim relies on them.

`run-card-sha256` is the SHA-256 of the exact resolved UTF-8/LF run-card bytes. Every
referenced payload has its own algorithm-tagged hash. The hashing library is not
selected here. The manifest records:

- repository commit and dirty-state predicate;
- Rust toolchain, target, enabled Cargo features, and dependency-lock hash;
- backend/precision/algorithm IDs;
- CPU architecture and model; for GPU work, adapter, device/vendor IDs when available,
  `wgpu` backend/API, driver name/info, requested features, and resolved limits;
- OS/kernel and invocation identity;
- run-card and referenced-payload hashes;
- accepted old/new state IDs or unchanged-old failure identity;
- nonlinear/linear iteration and work counts, line search, quadrature panels/work, and
  exact failure reason;
- all invariant diagnostics, pressure/gauge data, nonfinite/domain predicates;
- raw free-energy, dissipation, source/control work, raw moving-gap work,
  `delta_chain^Q`, and defect-corrected accounting as separate fields;
- grid/time level and refinement-family identity; and
- a claim classification (`target`, `hypothesis`, or `measured`) plus an explicit
  statement that no performance claim is made unless a later authorized measurement
  protocol says otherwise.

Raw physical/reduced-model work and numerical chain defect must never be combined into
one unlabeled “energy error.” Defect-corrected accounting is a diagnostic identity, not
evidence that the numerical method performed exact physical work.

## 7. Diagnostic vocabulary

At minimum, every accepted or failed attempt can report:

| Family | Required values |
| --- | --- |
| Compatibility | Boolean stored-volume certificate, dependent cell/tree, shared-face/sign certificate, materialized row-sum residual |
| Jacobian | Contract ID, variable/residual scales, column order, requested/realized step and bit pattern, stencil/order, point admission, cancellation and sensitivity diagnostics, column hash/value, rejection reason |
| Nonlinear | raw/scaled residual by block, global norm, update norm, iterations, trial factors, success/failure |
| Linear | Stable project result code; matrix/RHS norms; pivot/permutation data; minimum/maximum pivot; labeled pivot-ratio/growth diagnostics when computed; absolute residual; normalized backward error; solution norm; condition estimate with method/provenance or explicit `not-computed` reason |
| Pressure | compatibility preflight, mean/gauge residual, `lambda_p`, pressure comparison modulo gauge |
| Conservation | phase 0/1 inventories, exchange balance, `q0 + q1 - b`, optional pigment inventory/support |
| Bounds/domain | minimum/maximum `b`, `q_i`, `phi`, carrier amounts, coefficient minima/maxima, nonfinite flags |
| Energy/work | free energy, Darcy and phase dissipation, source work, potential-control work, raw moving-gap work, chain defect, normalized work residual |
| Accuracy | grid/time level, phase/chemical/pressure/flux/continuity norms, solver and quadrature controls |
| GPU conformance | kernel ID, buffer/field ID, CPU raw/rounded reference, GPU result, operation/reduction identity, requested readback bytes/reason |

Numeric thresholds come from an explicitly reviewed calibration record for the chosen
arithmetic, fixture, grid/time level, and solver settings. The run card names that
record. No universal precision-dependent constant is embedded in schema v1.

## 8. Determinism and replay

Deterministic replay requires the same resolved run card, input hashes, implementation
commit, dependency lock, backend/precision, algorithm IDs, and reduction catalog. It
also records thread/parallelism mode, GPU adapter/backend/driver, and seed. A mismatch
does not invalidate either observation, but it creates a new evidence identity rather
than claiming deterministic replay.

CPU oracle reductions are single-threaded and named. GPU dispatch and reduction shapes
are frozen by catalog IDs. Randomness is prohibited unless a test explicitly requires
it; then a deterministic algorithm ID and seed are mandatory. Wall-clock timestamps,
paths, process IDs, and performance counters are provenance fields and cannot enter
numerical decisions.

## 9. Test identities and gate binding

Each run card names one or more of the 19 normative tests in the
[reference-test specification](../numerics/h-reference-test-specification.md), its
variant, and expected pass or intentional failure class. Exact discrete-identity tests
remain distinct from the manufactured-solution convergence test. Test 19 remains the
authoritative regression against cellwise rate assembly.

An evidence bundle is complete only when every expected gate has a result and every
unexpected skip has a reason. “Not implemented,” “unsupported envelope,” and “deferred
pigment” are explicit outcomes, never passes. No numerical gate consumes renderer or
visual-reference scores.
