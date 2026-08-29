# WP3 Review J correction record

This record addresses only the five required-correction groups in
[Review J](../reviews/review-j-h-wp3-fixed-gap-oracle.md). The corrected
implementation is still pending independent closure review; this document does not grant
acceptance or progression authority.

## Exact ancestry and evidence identity

- Review baseline: `42db8528b71ffbf5800deaa85e39693d4f47517c`.
- Corrected implementation and frozen controls: `adeaf2191ded1087248701fd935fb730bed79a96`.
- Canonical line-ending fix: `690bf610bc57a1a758bb8147f1f9e988fabe7fd8`.
- Calibration binding and authoritative evidence source: `27417534e0a9b180109de99f94a5747aaabc9d3c`.
- Raw evidence root:
  `target/h-research/evidence/wp3-fixed-gap/27417534e0a9b180109de99f94a5747aaabc9d3c/`.
- Superseding capsule:
  [`fixed-gap-v2-review-j-corrections`](../evidence/h/wp3/fixed-gap-v2-review-j-corrections/README.md).

## Finding closure map

### WP3-J-001 — `CORRECTED-PENDING-CLOSURE`

`h-dense-linear-result-v1` now emits exactly the seven stable project outcomes named
by the reference-oracle plan. Input, factorization, rank, solution, residual, required
diagnostic, and admitted outcomes no longer collapse into unstructured errors in the
gate-bearing solve. Diagnostics use optional fields when unavailable and a tagged
condition-estimate value; absence is never serialized as zero.

The wrapper materializes structural triangular factors, verifies the exposed
permutation, independently reconstructs `P A - L U`, retains pivot and element-growth
heuristics with non-condition labels, recomputes the residual and normative backward
error, and admits an update only on `linear-solve-admissible`. Negative tests inject an
invalid permutation, nonfinite factor, inconsistent factor reconstruction, nonfinite
solution path, excessive backward error, singular system, nonfinite input, and required
condition diagnostic that the pinned wrapper cannot compute.

### WP3-J-002 — `CORRECTED-PENDING-CLOSURE`

Newton evidence now includes raw and scaled residual blocks, scaled update blocks,
merit, line-search history, linear result, and an unconditional terminal record for
accepted and failed outcomes. An exact initial root therefore has a nonempty iteration
and terminal record. Convergence is tested before stagnation, including a window-one
regression, and the card plus driver enforce the hard 50-iteration ceiling.

Base-domain, base-nonfinite, all-trials-inadmissible, all-trials-nonfinite, finite
Armijo exhaustion, FD, linear, stagnation, and iteration-cap exits remain distinct.
Independent tests exercise non-unit unknown scales and a case whose accepted Armijo
factor is strictly below one.

### WP3-J-003 — `CORRECTED-PENDING-CLOSURE`

The solver card now freezes the exact linear contract, `faer 0.24.4`, enabled
`std,linalg` features, `faer-Par-Seq`, required diagnostics, tagged condition policy,
absolute and relative block criteria, retry policy, evidence contract, deterministic
initial-guess policy, calibration identity, and external calibration hashes. The oracle
constructs the initial state from old conservative amount plus admitted source exchange,
old constitutive chemical potential, mean-zero pressure, and zero multiplier; callers
cannot inject an arbitrary initial vector.

The committed two-cell calibration declares the `1e-6, 1e-8, 1e-10, 1e-12` nested
tolerance family and independent `dt=0.05,0.1` probes. The two tightest states are
identical in the recorded arithmetic environment, while the time-step separation is
`1.741360232266803e-2` and the independently sampled two-cell/four-cell energy
separation is `9.728395061728429e-4`. Thresholds were frozen in `adeaf219` before the
authoritative canonical run and were not retuned afterward.

### WP3-J-004 — `CORRECTED-PENDING-CLOSURE`

Each candidate checkpoint records both phase inventories, source-adjusted expectations,
per-cell `q0 + q1 - b` closure, exterior positive-zero flux, exact shared-face
cancellation, multiplier magnitude, Darcy and phase dissipation, force and source work,
fixed-gap chain defect, the signed energy budget, and three independently recomputed
face-law residuals. The signed budget is
`Delta E + dt (D_H + D_phi) - dt (W_f + W_S)`; fixed-gap chain work is zero.

Every failure result retains the immutable old-state identity and marks it unchanged.
Envelope and preparation failures are project oracle dispositions. A checkpoint is not
accepted until a caller-supplied evidence sink returns a nonempty durable receipt;
write failure has a dedicated disposition and leaves the checkpoint absent.

### WP3-J-005 — `CORRECTED-PENDING-CLOSURE`

The frozen suite covers the requested WP3 subset of Tests 1–3, 6–7, 9, 11, 15, and 16
with exact generated resolved cards for multi-cell constant hold, a repeated pure-Phase-0
hold, density-matched potential pair, nontrivial closed-wall relaxation, conservative
source exchange, spatial energy/dissipation, and shifted-gauge flux. The authoritative
run accepted all five cards and the tests repeat the pure-Phase-0 card 32 times.

The superseding capsule contains the calibration study, all byte-canonical resolved cards, canonical
diagnostic summary, raw artifact hashes, dependency features/licenses, environment
provenance, exact source SHA, and raw-retention location. Its decision remains
`pending-independent-closure-review`.

## Required independent closure probes

The closure reviewer must independently reconstruct the seven linear outcomes and
factor relation; repeat the root/stagnation/domain/damping/non-unit-scale probes; verify
the calibration hashes and separation criterion; derive the signed energy budget;
verify both phase inventories, shared/boundary fluxes, gauge invariance, evidence-write
atomicity, old-state preservation, canonical coverage, and the dense envelope. The
reviewer changes exactly one new review document and must not fix the implementation.
