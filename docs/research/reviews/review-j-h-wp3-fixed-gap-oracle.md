# Review J — Candidate H WP3 fixed-gap CPU oracle

Status: **independent WP3 review; required corrections remain open**

Date: 2026-08-28

## 1. Identity, independence, and scope

This fresh review audits exact baseline
`cdf2c032cf4129b8e604916dcc36a9dd26f71763` on
`implementation/h-wp3-fixed-gap-oracle`. The reviewed WP3 ancestry is the linear
four-commit sequence:

1. `1e05b2d` — admit the exact dense dependency;
2. `c153f86` — implement the linear wrapper, Newton driver, fixed-gap oracle, controls,
   and tests;
3. `b314614` — add the canonical rest card and test; and
4. `cdf2c03` — add the pending-review capsule.

I implemented none of WP1--WP3 and performed none of the earlier Review H/Review I
closure reviews. I read the accepted
[WP1/WP2 closure](review-i-h-wp1-wp2-correction-closure-2.md),
[ADR 0008](../../adr/0008-candidate-h-research-implementation-boundaries.md), the
[WP3 gate](../implementation/h-work-packages-and-gates.md), the
[reference-oracle plan](../implementation/h-reference-oracle-plan.md), the
[run-card/evidence contract](../implementation/h-run-card-and-evidence-contract.md),
the fixed-gap portions of the
[time-coupling specification](../numerics/h-time-coupling-and-solves.md), the
[threshold procedure](../numerics/h-discrete-invariants-and-gates.md), and the
[reference-test specification](../numerics/h-reference-test-specification.md). I also
inspected the complete WP3 diff, dependency audit, source, tests, both WP3 cards, the
tracked capsule, and its untracked raw artifact.

This review changes exactly this new document. It fixes no implementation, card,
fixture, dependency, capsule, ledger, README, or roadmap. It authorizes no WP4, GPU,
desktop, renderer, shader, server, performance, benchmark, production-solver, or
Candidate H selection claim.

## 2. Confirmed behavior

### 2.1 Dependency boundary

The manifest pins `faer = 0.24.4`, disables default features, and enables only
`std,linalg`. `cargo tree -p liquid-light-h-research -e features --locked` confirms
that resolved selection. `cargo tree -i rayon --locked` finds no Rayon package; the
resolved H graph contains no `faer` sparse-linalg, `rand`, or `npy` feature. No
`nalgebra` dependency was added.

The registry metadata declares Rust 1.84.0 and MIT for `faer 0.24.4`; the reviewed
toolchain is Rust 1.97.1. A transitive metadata traversal found permissive MIT,
Apache-2.0, Zlib, Unlicense, BSD-2-Clause, and Unicode-3.0 expressions and no package
with an undeclared license in the external dependency closure. This is a dependency
compatibility observation, not legal approval; ADR 0008's later distribution review
remains required because the repository itself grants no license.

The inspected API exposes `PartialPivLu::new`, `L`, `U`, `P`, and `Solve`. Its
constructor returns a factor object rather than a fallible result. Project code sets
and verifies `faer::Par::Seq` before factorization, and independent execution reported
`faer-Par-Seq`.

### 2.2 Independent numerical probes

An external scratch harness consumed only the public reviewed API and created no
repository file. It reproduced the following behavior:

- the pivoted system
  `[[0,2],[1,3]] x = [4,7]` returned `x=[1,2]`, permutation `[1,0]`, finite exposed
  factors, and normalized backward error at or below `1e-15`;
- a rank-deficient `2x2` system and a pivot-ratio-rejected diagonal system returned no
  solution; a nonfinite matrix was rejected before factorization;
- the analytic root `z_0^2-1=0`, with three identity residuals, converged and exercised
  an accepted line-search factor strictly below one;
- a non-unit diagonal unknown-scale probe converged to the expected physical state,
  supporting the `J_hat delta_y = -R_hat` and `delta_x = D_x delta_y` mapping;
- constant residual with an identity Jacobian exhausted globalization and returned no
  accepted state;
- the committed canonical card accepted from the tested supplied initial vector, and
  its Phase 1 inventory and pressure-gauge scalars met their serialized tolerances; and
- repeated ordinary calls returned identical accepted values.

The source also enforces `nx<=16`, `ny<=16`, and `N<=256` before building a solved
system. The capsule's five tracked artifact hashes and the untracked raw-log hash match
their recorded SHA-256 values exactly. These are useful bounded results, but the
findings below prevent gate acceptance.

## 3. Required corrections

### WP3-J-001 — the dense linear result does not implement the declared stable result contract

**Location.** `linear_cpu.rs`, `tests/linear_cpu.rs`, the solver portion of both WP3
cards, and the dependency audit.

**Required contract.** `h-dense-linear-result-v1` has exactly the seven stable outcomes
listed in the reference-oracle plan. It must validate the factor/permutation/result,
emit required-diagnostic-unavailable when a serialized requirement cannot be met, and
record a reason for an explicitly uncomputed condition estimate. The WP3 gate requires
tests for factorization rejection, invalid permutation, nonfinite solution, excessive
residual/backward error, required diagnostic unavailability, and success.

**Observed behavior.** `LinearDisposition` instead exposes `Admissible`,
`SingularPivot`, `PivotRatioRejected`, `BackwardErrorRejected`, `NonfiniteFactor`, and
`NonfiniteSolution`. Nonfinite input and invalid permutation escape as `ResearchError`
rather than a `DenseLinearResult`. There is no factorization-failed or
required-diagnostic-unavailable result. The run card cannot declare required versus
optional diagnostics. `condition_provenance` is only the string `not-computed`, with no
reason or method/provenance variant. The wrapper checks that `P` is a permutation and
that factors are finite but does not validate the exposed `P*A=L*U` relationship or
otherwise classify an unusable factor object. A nonfinite recomputed residual and an
ordinary excessive backward error collapse into `BackwardErrorRejected`.

The dependency API's infallible factor constructor makes ordinary API rejection
unobservable, but that does not permit the project contract and its required test case
to disappear. The test suite exercises only pivoted success, singularity, pivot-ratio
policy, nonfinite input, and invalid dimensions. It does not exercise the remaining
declared outcomes or inject an invalid factor/permutation/result into the project-owned
validator.

**Minimum correction.** Make all admitted and rejected attempts produce the declared
stable project-owned result codes; separate input, factorization, rank, solution,
residual, and required-diagnostic outcomes; serialize required diagnostics and tagged
condition provenance; validate factor/permutation consistency through a testable
project-owned boundary; and add every missing negative test. Only the exact admissible
outcome may contain a solution.

### WP3-J-002 — nonlinear stopping and failure evidence can misclassify a solved or inadmissible state

**Location.** `newton_cpu.rs` and `tests/newton_cpu.rs`.

**Required contract.** Residual and scaled-update criteria are both required; accepted
and failed attempts retain complete histories; FD, linear, line-search exhaustion,
stagnation, iteration cap, nonfinite state, and inadmissible trial remain distinct.
Controls are bounded and serialized, including the schema hard cap of 50 Newton
iterations.

**Observed behavior.** Three independent probes discriminate defects:

1. Starting exactly at a root returns `Accepted` with an empty iteration vector, so no
   final residual/update evidence exists.
2. For `R(z)=z`, identity Jacobian, `stagnation_window=1`, and a valid positive minimum
   reduction, the driver reaches exact zero but returns `Stagnation`. It checks
   stagnation immediately after the zero update and before re-evaluating convergence at
   that state.
3. When every nonzero trial returns a domain-specific error, all trial outcomes retain
   that local string but the final disposition is `LineSearchExhausted`; there is no
   distinct inadmissible-trial disposition. Base evaluation errors other than a usable
   finite vector are likewise collapsed into `NonfiniteState`.

Iteration evidence retains only base scaled block norms and trial scalar merit, not raw
and scaled trial/final block histories. Accepted results omit the final convergence
record. Public Newton calls can also bubble linear validation errors through `Result`
instead of returning a reason-coded failed `NewtonResult`. Run-card validation permits
more than the planned hard cap of 50 iterations.

The non-unit scaling and actual damping probes passed; those paths should remain.

**Minimum correction.** Recheck convergence before stagnation can reject an admitted
state; always retain final accepted or failed raw/scaled residual and update evidence;
preserve domain/inadmissible, nonfinite, FD, linear, globalization, stagnation, and cap
classes end to end; enforce the schema cap; and add discriminating tests for the three
reproduced defects plus non-unit scales and an actual `alpha<1` admission.

### WP3-J-003 — the resolved card and calibration do not freeze the required solver experiment

**Location.** `contract.rs`, `tiny-fixed.toml`, `wp3-canonical-rest.toml`, and the WP3
implementation record.

**Required contract.** Before a canonical result, a separately identified calibration
run must execute a nested tolerance study, establish a diagnostic plateau below
independent time/grid changes, and freeze its evidence identity and every solver gate.
If no defensible plateau exists, WP3 stops as unresolved calibration. The resolved card
must freeze the linear contract/library/features/serial policy, required diagnostics,
initial-guess construction, absolute and relative block criteria, retry policy, and
evidence configuration.

**Observed behavior.** The two committed cards are byte-identical except for run ID,
test ID, and source-commit label. There is no calibration ladder, physical-diagnostic
plateau, time/grid separation, calibration result, or calibration raw/capsule evidence.
The purported calibration card's identity is `wp3-calibration-rest-v1`, while both
cards' solver reference is `tiny-fixed-calibration-v1`; no path, hash, or evidence
record binds those names. Its provenance `source_commit="fixture"` is not a source
identity.

The card adds scalar solver controls but still cannot express the selected linear
contract, exact library and feature graph, serial policy, required/optional diagnostics,
condition-estimate policy, deterministic initial-guess ID, absolute plus relative block
criteria, bounded retry, or complete requested evidence. `solve_fixed_gap_card`
instead accepts an arbitrary caller-provided initial vector. Thus deterministic replay
depends on an input outside the supposedly resolved run card.

Merely committing numerical tolerances before copying the canonical card is not the
threshold-setting procedure and cannot establish that the controls are independently
defensible.

**Minimum correction.** Extend and validate the resolved-card schema for every WP3
control and identity, construct the initial state only by its card-declared algorithm,
bind calibration by exact card/evidence hashes, execute and preserve the preregistered
tolerance/plateau study before generating a superseding canonical result, and stop as
unresolved if the required separation cannot be shown. Do not tune controls after the
canonical outcome.

### WP3-J-004 — oracle acceptance omits mandatory atomic, invariant, and energy/work gates

**Location.** `oracle_cpu.rs`, `tests/oracle_cpu.rs`, and the WP3 implementation record.

**Required contract.** An accepted checkpoint follows algebraic, coefficient-domain,
inventory/closure, gauge/multiplier, fixed-gap energy/dissipation, and evidence-write
gates. A failure retains an identified unchanged-old checkpoint. The fixed-gap energy
gate reports the signed decomposition
`Delta E + dt*(D_H+D_phi) - dt*(W_f+W_S)`, with zero fixed-gap chain defect, rather
than only endpoint monotonicity.

**Observed behavior.** The accepted checkpoint stores Phase 1 inventory, endpoint
energy, and gauge residual only. It does not retain Phase 0 inventory, `q0+q1-b`
closure, boundary/shared-face certificate at acceptance, bordered multiplier gate,
Darcy and phase dissipation, force/source work, fixed-gap chain residual, signed energy
budget, or derived face residuals. Admission is only finite raw residual, a Phase 1
inventory tolerance, gauge tolerance, and
`accepted_energy <= old_energy + maximum_energy_increase`. That inequality neither
proves the fixed-gap Schedule R identity nor handles nonzero force/source work.

There is no evidence writer or evidence-write admission path in WP3. The card's
evidence root is only string-validated. This directly contradicts the implementation
record's statement that a checkpoint follows an evidence gate. Failed results return
no checkpoint or old-state ID/hash; immutability is inferred from an immutable card
borrow, not demonstrated by before/after complete-state identity. `EnvelopeRejected`
exists but is unused because envelope failure escapes as `ResearchError`.

**Minimum correction.** Add project-owned accepted and failed checkpoint identities;
gate and retain both phase inventories, closure, pressure/multiplier, shared-face,
boundary, dissipation, source/force, chain, and signed energy diagnostics; implement a
failure-capable evidence write before promotion; return stable envelope/admission
outcomes; and prove complete old-state identity across every failure path.

### WP3-J-005 — canonical tests and the decision capsule cannot support the proposed gate

**Location.** WP3 tests and `docs/research/evidence/h/wp3/fixed-gap-v1/`.

**Required contract.** WP3 covers the applicable portions of Tests 1--3, 6--7, 9, 11,
15, and 16 and freezes a capsule containing the resolved card, machine-readable
diagnostic summary, artifact manifest/hashes, small fixtures, raw-artifact retention,
and exact provenance. Missing evidence is not a pass.

**Observed behavior.** Every accepted oracle test uses the same `1x1`, one-step,
uniform-mixture card. The canonical “rest” is `q1=0.5`, not Test 2's pure-Phase-0 long
hold. A “nontrivial initial guess” only solves back to that one-cell root. There is no
multi-cell constant-state hold, density-matched potential pair, nontrivial closed-wall
inventory relaxation, conservative source exchange, spatial fixed-gap
energy/dissipation closure, shifted-gauge flux comparison, or complete failure-state
hash test. Deterministic replay compares only accepted Phase 1 values.

The tracked capsule contains `README.md` and `decision.toml` only. It has no frozen
`resolved-run-card.toml`, `diagnostics-summary.toml`, `artifacts.sha256`, or fixture
directory. `decision.toml` asserts acceptance, atomicity, deterministic replay, and
validation but provides no serialized Newton/linear histories, invariant or energy
budgets, state IDs, dependency feature inventory, CPU/OS/toolchain detail, dirty-state
predicate, or reduction diagnostics. Its sole raw artifact is a 186-byte Cargo test
log saying that the canonical test passed; it is not run evidence. The implementation
record itself still says “canonical evidence pending.”

The recorded hashes are accurate, but accurate hashes of an incomplete evidence set
do not supply the missing result.

**Minimum correction.** Add independent, spatial, nontrivial fixed-gap and negative
fixtures for the required WP3 subset; ensure they discriminate the corrected linear,
Newton, atomic-state, energy, inventory, and gauge contracts; generate raw evidence at
the exact frozen source SHA; and create a superseding complete capsule with the exact
resolved cards, calibration evidence, machine diagnostics, artifact inventory, hashes,
and retention/provenance fields.

## 4. Validation and preservation

At exact baseline `cdf2c03`, all of the following passed:

- `cargo fmt --all --check`;
- H-research all-target tests in parallel and with `--test-threads=1`;
- workspace all-target check and tests, including serial workspace tests;
- warning-denied workspace all-target Clippy;
- workspace documentation tests; and
- `just validate`.

The H package has 29 passing integration tests at this baseline. The independent
scratch probes described above also pass their positive assertions while reproducing
WP3-J-002's three negative observations. Artifact hashes, the raw-log hash, linear
ancestry, dependency pin, feature graph, MSRV, and absence of Rayon were independently
checked.

Tracked and index state were quiet before this one-file review change. No protected
visual reference was enumerated or inspected. No GPU discovery, `just doctor`, desktop
execution, GPU/server access, shader work, or WP4+ implementation occurred.

## 5. Disposition

The dense dependency and several algebraic paths are promising and the repository
validation gate is clean. Nevertheless, WP3-J-001 through WP3-J-005 are required
corrections. In particular, the campaign's mandatory calibration stop condition is
active: no independently defensible calibration plateau or calibration evidence has
been produced. The present canonical result and capsule therefore cannot authorize
progression.

WP3 fixed-gap CPU oracle is not accepted for research progression to WP4.
