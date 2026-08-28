# Candidate H Discrete-Numerics Audit Correction Record

Status: **HDA-003 corrected in integrated volume units; targeted closure verification
pending; no implementation planning or implementation is authorized**

Correction baseline: `0aedef35f4e302d0fe9999c4418bb5ed5d356415`

Correction branch: `planning/h-discrete-spec-corrections`

Integrated-continuity correction baseline:
`1e28842b6553dd73f5fb3771af334353dd1b534b`

Integrated-continuity correction branch:
`planning/h-integrated-continuity-correction`

Controlling evidence: independent
[Review C](../reviews/review-c-h-discrete-numerics.md) and targeted closure
[Review D](../reviews/review-d-h-discrete-correction-closure.md), both of which remain
unmodified. Review D closed five corrections and left only HDA-003 partially closed
because cellwise time scaling could destroy the stored-volume certificate before
pressure assembly. `CORRECTED-PENDING-TARGETED-VERIFICATION` means the integrated-volume
text and regression are now present; it is not an independent closure or numerical
result.

The corrections preserve the continuum equations, apparatus, Candidate M, historical
reviews, and production boundary. They introduce no solver library, arithmetic, GPU
layout, implementation API, performance claim, visual score, or H/M comparison.

## 1. Evidence classifications

- **PUBLISHED FIXED-DOMAIN RESULT:** retained literature claims remain limited to each
  cited source's own fixed-domain method. No new external result is needed for these
  corrections.
- **EXACT PROJECT ALGEBRA:** an identity follows from the displayed finite-dimensional
  definitions over exact real arithmetic, such as the bordered equation count, quartic
  divided difference, or defect-inclusive ledger.
- **PROJECT-ORIGINAL MOVING-GAP CORRECTION:** a rule supplied here for prescribed local
  gap motion; no cited paper is claimed to prove it.
- **FLOATING-POINT IMPLEMENTATION OBLIGATION:** a deterministic construction,
  evaluation, reduction, or diagnostic whose arithmetic behavior must later be
  evidenced without a precision being selected here.
- **EMPIRICAL ADMISSION GATE:** a threshold or conditioning boundary calibrated only
  after arithmetic, solver, and refinement studies.

## 2. HDA-002 — square nonlinear residual and pressure gauge

**Original finding.** Schedule R implied chemical, phase, continuity, and gauge
relations but did not state one square residual, independent pressure representation,
or equation count. That omission left the Jacobian, convergence residual, and handling
of the redundant continuity mean undefined.

**Corrected documents and sections.**

- [Time coupling sections 3.1--3.3](h-time-coupling-and-solves.md#31-prescribed-data-independent-unknowns-and-derived-fields)
- [Invariant 2](h-discrete-invariants-and-gates.md#2-exact-local-moving-gap-continuity)
- [Invariant 8](h-discrete-invariants-and-gates.md#8-pressure-solvability-and-gauge-invariance)
- [Readiness sections 4 and 5.1](h-discrete-readiness-review.md#4-audit-of-the-twelve-required-discrete-decisions)

**Adopted resolution.** For $N$ cells, the independent unknown is

$$
x=(q_1^{n+1},\overline\mu^Q,p^m,\lambda_p)\in\mathbb R^{3N+1}.
$$

The residual is

$$
\mathcal R_R=(R_\mu,R_q,R_b^V,R_g)=0
$$

with $N,N,N,1$ components respectively. Every derived cell/face field, boundary value,
time level, unit, coefficient-domain predicate, normalized block residual, and
success/failure predicate is explicit. The pressure part stores all $N$ values and uses

$$
\begin{bmatrix}\widetilde A_{K,h}&M_C\mathbf1\\\mathbf1^TM_C&0\end{bmatrix}
\begin{bmatrix}p\\\lambda_p\end{bmatrix}
=\begin{bmatrix}\widetilde r\\0\end{bmatrix},
\qquad M_C=\operatorname{diag}(|C|).
$$

No continuity row is dropped. Exact compatibility gives
$\lambda_p|\Omega|=0$, hence $\lambda_p=0$. Derived face residuals are diagnostic
identities, not extra unknowns or equations. This is **EXACT PROJECT ALGEBRA**.

**Rejected alternative.** Mean-zero pressure coordinates with an explicitly selected
$N-1$ continuity basis could also be square, but are not the reference because they add
a second row/basis convention. Pinning pressure, silently dropping one physical cell
row, or adding a gauge without the multiplier is rejected.

**Remaining empirical risk.** Existence, uniqueness, conditioning, globalization, and
practical convergence of the square nonlinear system are not proved.

**Implementation evidence expected.** Native histories for all four residual blocks,
$\lambda_p$, derived face identities, coefficient-domain failures, finite iteration and
retry behavior, and atomic rollback in Tests 5, 15, and 16.

**Closure status:** `CORRECTED-PENDING-VERIFICATION`

## 3. HDA-003 — exact stored gap-volume compatibility

**Original finding.** A normalized compatibility threshold cannot put a nonzero-mean
right side in the range of a pure-Neumann pressure operator and cannot make pressure
work gauge invariant.

**Corrected documents and sections.**

- [State section 8.1](h-discrete-state-and-operators.md#81-certified-stored-gap-increment)
- [Time sections 3.1--3.3](h-time-coupling-and-solves.md#31-prescribed-data-independent-unknowns-and-derived-fields)
- [Invariants 1, 2, 8, and 14](h-discrete-invariants-and-gates.md#1-global-gap-volume-compatibility)
- [Tests 4, 5, 17, and 18](h-reference-test-specification.md#7-test-4--volume-neutral-paired-presslift)
- [HDA-003 arithmetic Test 19](h-reference-test-specification.md#22-test-19--hda-003-integrated-continuity-arithmetic-regression)
- [Readiness sections 4, 5.1, and 7](h-discrete-readiness-review.md#4-audit-of-the-twelve-required-discrete-decisions)

**Adopted resolution.** Each interval stores canonical cell-volume increments
$\Delta V_C=|C|\Delta b_C$. A fixture-predeclared dependent cell is excluded from a
deterministic reduction; its stored value is the exact sign reverse of the stored
nondependent sum and is added last in the certificate. Continuity and pressure consume
this stored increment directly in volume units:

$$
\sum_C\Delta V_C=S^\dagger-S^\dagger=0.
$$

For the single stored face volume rate $\mathcal F_f=A_fF_f$, form one
$\Delta\mathcal V_f=\Delta t\mathcal F_f$ and share it with opposite signs. Schedule R
uses

$$
R_C^{\rm cont}
=\Delta V_C+\sum_{f\subset\partial C}s_{Cf}\Delta\mathcal V_f=0,
$$

and retains its existing bordered multiplier by uniform row scaling,

$$
(R_b^V)_C=R_C^{\rm cont}+\Delta t|C|\lambda_p.
$$

The pressure operator, non-pressure flux term, and multiplier column all use this same
integrated formulation. The lower mean-zero gauge, unknown
$(q_1^{n+1},\overline\mu^Q,p,\lambda_p)$, and $3N+1$ equation count are unchanged.
Summing in the declared certificate order consumes the dependent-last stored-volume
pair, each stored interior face value with both signs, and exact-zero boundaries, so

$$
\sum_CR_C^{\rm cont}=\sum_C\Delta V_C=0.
$$

The raw request and admitted trace have distinct IDs; the dependent correction,
location, norms, reduction tree, and endpoint hash are recorded. Positivity,
$b_{\min}$, slope, rate, amplitude, and shallow/slow admission are rechecked after the
correction. If correction violates any gate, the interval is rejected. The actual
integrated pressure assembly must reference those stored increments and face objects;
failure rejects before solve. A cellwise $\Delta V_C/\Delta t$ array is
non-authoritative diagnostic output and can feed neither assembly nor compatibility.
This is a **PROJECT-ORIGINAL MOVING-GAP CORRECTION** with a **FLOATING-POINT
IMPLEMENTATION OBLIGATION**.

**Rejected alternative.** Tolerance-only compatibility, pressure-RHS projection,
unrecorded endpoint mean subtraction, moving the dependent cell after failure, or
silently smoothing a physical nonzero-volume command is rejected. Independently
dividing every $\Delta V_C$ by $\Delta t$ and later multiplying it back is also
rejected. A closed-face divergence trace representation remains a valid future
alternative but is not mixed with this reference certificate.

**Remaining empirical risk.** A local dependent correction can violate the smooth-gap
regime; the specification therefore rejects it rather than claiming every performer
command is admissible. The correction-size admission boundary remains empirical.

**Implementation evidence expected.** Bitwise/reduction-level stored-volume and
shared-face assembly certificates; raw versus admitted trace records; positivity and
smoothness rechecks; volume-unit residuals; zero bordered multiplier to the calibrated
solver floor; atomic rejection of the global-expansion negative control; and the
non-power-of-two-$\Delta t$ arithmetic regression in Test 19. That regression records
the exact certificate, materialized-row roundoff, nonlinear tolerance, and multiplier
separately.

**Closure status:** `CORRECTED-PENDING-TARGETED-VERIFICATION`

## 4. HDA-005 — fixed-gap AVF exactness and moving-gap chain defect

**Original finding.** Approximate line quadrature was allowed while the documents still
claimed an exact AVF chain rule and exact fixed-gap decay. Moving gap creates rational
line integrands not integrated exactly by a universal fixed polynomial rule.

**Corrected documents and sections.**

- [State section 6](h-discrete-state-and-operators.md#6-discrete-free-energy-and-fixed-state-variations)
- [Time sections 3.4 and 3.6](h-time-coupling-and-solves.md#34-avf-evaluation-and-chain-defect)
- [Invariants 9, 10, and 12](h-discrete-invariants-and-gates.md#9-fixed-gap-energy-decay)
- [Tests 9, 10, 12, and 18](h-reference-test-specification.md#12-test-9--fixed-gap-free-energy-decay)
- [Readiness sections 5.4, 5.5, and 7](h-discrete-readiness-review.md#54-fixed-gap-energy)

**Adopted resolution.** For fixed gap and
$W(\phi)=\phi^2(1-\phi)^2$, use the denominator-free exact polynomial

$$
\mathcal D_W(a,d)
=a+d-2(a^2+ad+d^2)+(a^3+a^2d+ad^2+d^3).
$$

It is exactly the quartic divided difference, including $a=d$, while the quadratic
gradient derivative is evaluated at the midpoint. Thus the fixed-gap chain identity is
algebraically exact; floating roundoff and equation defects remain reported.

For moving gap, each square solve fixes a composite eight-node Gauss--Legendre panel
count. A deterministic outer sequence doubles the panels and re-solves; solution,
derivative, and signed-chain-defect changes must all pass independent gates before
commit. Define

$$
\delta_{\rm chain}^Q
=\Delta E_h-\langle\overline\mu^Q,\Delta q_1\rangle_C
-\langle\overline\chi_b^Q,\Delta b^n\rangle_C.
$$

It is retained in J and J/s with its sign. The corrected work identity includes
$\delta_{\rm chain}^Q/\Delta t$ explicitly; the raw budget and defect-corrected budget
are both reported. The latter is exact by definition for solved quadrature equations,
but no exact moving-gap AVF-chain claim remains when the defect is nonzero. This combines
**EXACT PROJECT ALGEBRA** at fixed gap with a **PROJECT-ORIGINAL MOVING-GAP CORRECTION**.

**Rejected alternative.** Generic “accurate enough” quadrature without a fixed rule,
folding the defect into plate work, or using the moving-gap rule in the fixed-gap branch
is rejected. Complete analytic rational antiderivatives were considered but not adopted
because this packet does not supply a stable near-equal-gap evaluator for all coupled
cell/face terms.

**Remaining empirical risk.** Panel requirements and conditioning near the positive-gap
boundary are unknown. A small accepted defect may still be significant near physical
rest, so its gate must be calibrated independently and remain sign visible.

**Implementation evidence expected.** Direct endpoint-energy polynomial checks in Test
9; fixed-panel residuals; panel-doubling solution/derivative histories; raw and
defect-corrected Test 10 budgets; and independent quadrature-error separation in Test
18.

**Closure status:** `CORRECTED-PENDING-VERIFICATION`

## 5. HDA-006 — time-dependent gravitational potential

**Original finding.** The state document acknowledged missing work for changing
$\Phi$, but Schedule R and its tests neither froze the potential nor included that work.

**Corrected documents and sections.**

- [State section 6](h-discrete-state-and-operators.md#6-discrete-free-energy-and-fixed-state-variations)
- [Time sections 1 and 3.6](h-time-coupling-and-solves.md#1-decision-boundary-and-notation)
- [Invariant 10 and the step-acceptance order](h-discrete-invariants-and-gates.md#10-moving-gap-energywork-residual)
- [Test 3 control-boundary subcase](h-reference-test-specification.md#6-test-3--density-matched-tilt-null)
- [Readiness sections 5.5 and 7](h-discrete-readiness-review.md#55-moving-gap-work)

**Adopted resolution.** Each Schedule R nonlinear step holds one $\Phi^{[n]}$ fixed at
all iterations and quadrature nodes. A potential change occurs only between accepted
steps with $b,q_i,a_{ik}$ frozen and records

$$
\Delta\mathcal W_\Phi
=\langle\rho_0b+\Delta\rho q_1,\Phi^+-\Phi^-\rangle_C.
$$

The deterministic order is: potential control jump; next gap/source admission; fixed-
potential Schedule R solve; phase acceptance; optional pigment solve. The jump is not
gap work or material-source work. This is **EXACT PROJECT ALGEBRA** for the declared
piecewise-constant control policy.

**Rejected alternative.** Continuously changing $\Phi$ inside the step is not retained,
because it would require an additional time-discrete potential-work term and time
centering. Folding a potential jump into $W_b$, $W_S$, or a chain defect is rejected.

**Remaining empirical risk.** Abrupt physical tilt may violate the continuum's
slow-actuation regime; the control boundary is an accounting policy, not evidence that
any physical jump is admissible.

**Implementation evidence expected.** Independent endpoint-energy differences for
forward/reverse frozen-state potential jumps, fixed-$\Phi$ residual traces in the next
step, and unchanged relative transport in the density-matched null pair.

**Closure status:** `CORRECTED-PENDING-VERIFICATION`

## 6. HDA-007 — zero and invalid pigment carrier

**Original finding.** The advertised full-cell linear pigment solve divided by
$q_i^{n+1}$ before zero support or negative carrier state had been resolved, so its rows
and degrees of freedom were undefined.

**Corrected documents and sections.**

- [State sections 5, 9, and 10](h-discrete-state-and-operators.md#9-phase-material-exchange-and-pigment-fluxes)
- [Time section 3.5](h-time-coupling-and-solves.md#35-pigment-dependency-and-solve-count)
- [Invariant 6 and step acceptance](h-discrete-invariants-and-gates.md#6-pigment-inventory-and-carrier-consistency)
- [Tests 8 and 15](h-reference-test-specification.md#11-test-8--pigment-carrier-consistency)
- [Readiness sections 4, 5.3, and 7](h-discrete-readiness-review.md#53-pigment-carrier-consistency)

**Adopted resolution.** The valid zero state is $(q_i,a_{ik})=(0,0)$. Before pigment
assembly, active cells have both endpoint carriers at or above a calibrated positive
$q_{i,\rm pig}^{\min}$; persistent-zero cells have both carriers and old pigment amount
exactly zero. Every other state rejects the whole pigment-enabled step. Persistent-zero
cells eliminate $a^{n+1}=0$, require zero source and zero incident carrier/pigment flux,
and never evaluate concentration. Active--active faces use the accepted complete
carrier flux and its active upwind donor; diffusion is zero at the inactive frontier.
There are exactly $|\mathcal A_i|$ unknown amounts and balances. This is a
**PROJECT-ORIGINAL** conservative fixed-support restriction with an **EMPIRICAL
ADMISSION GATE** for the positive floor.

**Rejected alternative.** Epsilon denominators, clipping negative carrier or pigment,
discarding pigment when support vanishes, moving it to another phase, injecting pigment
into an absent carrier, or adding a zero-row quotient are rejected. A support-changing
active-set method is deferred rather than invented. The earliest phase/pressure slice
may defer pigment, but then pigment gates are not evaluated.

**Remaining empirical risk.** Conditioning above the carrier floor and the practical
frequency of rejected support changes are unknown. The restriction may be too narrow
for later morphology, but that is not permission to weaken conservation silently.

**Implementation evidence expected.** Active/persistent-zero set records; persistent-
zero execution without a quotient; active-set equation counts; conservative inventory;
and atomic rejection of unsupported amount, support transition, near-zero/negative
carrier, incident carrier flux, and absent-carrier source subcases.

**Closure status:** `CORRECTED-PENDING-VERIFICATION`

## 7. HDA-010 — independent manufactured-solution test

**Original finding.** The original 17 fixtures could self-consistently pass paired
stencil/sign defects and had no nontrivial known continuum truth for $q,\mu,p,F$.

**Corrected documents and sections.**

- [Time section 3.7](h-time-coupling-and-solves.md#37-established-and-unestablished-claims)
- [Invariant 17](h-discrete-invariants-and-gates.md#17-independent-manufactured-solution-gate)
- [Test 18](h-reference-test-specification.md#21-test-18--independent-manufactured-solution)
- [Readiness sections 7--10](h-discrete-readiness-review.md#7-demonstration-coverage)

**Adopted resolution.** Test 18 defines smooth positive nonconstant
$b=1+\epsilon_b\sin(\omega t)\Psi$, nonconstant phase, analytic closed-wall total
flux satisfying $b_t+\nabla\cdot F=0$, nonconstant chemical potential and mean-zero
pressure, variable positive $K$ and $M$, and analytic force/source terms derived from
the continuum equations. Its oracle is a separately generated symbolic/scalar
evaluator that may not call the candidate stencils or residual. It requires three
spatial levels, four time steps, expected formal second-order trends, and separate
errors for phase, chemical potential, pressure modulo gauge, flux, solved continuity,
and oracle continuity. Solver tolerance, quadrature defect, time error, space error,
and oracle integration are refined independently. This is a **PROJECT-ORIGINAL
VERIFICATION FIXTURE**, not physical validation.

**Rejected alternative.** A source generated by applying the candidate stencil to
sampled fields, three-level self-convergence alone, constant-state evidence, or an
energy residual built from the same potentially wrong operator is not an independent
oracle.

**Remaining empirical risk.** Formal order may not be observed on the prescribed
levels, and the independent oracle itself requires provenance and refinement. Such a
result is reported not resolved or failed, not repaired by changing the fixture after
viewing output.

**Implementation evidence expected.** Hashed analytic expressions and oracle artifact;
independently integrated cell/face/interval data; direct residual fields; per-variable
norms and observed orders; tolerance/panel/grid/time separation; and reasoned failure
classification.

**Closure status:** `CORRECTED-PENDING-VERIFICATION`

## 8. Traceability matrix

Abbreviations: **SO** = state/operators, **TC** = time coupling/solves, **IG** =
invariants/gates, **RT** = reference tests, and **RR** = readiness review. The document
columns reproduce Review C's affected-document matrix.

| Finding | SO | TC | IG | RT | RR | Corrected equations or rules | Verification fixtures | Readiness claim |
| --- | :---: | :---: | :---: | :---: | :---: | --- | --- | --- |
| HDA-002 |  | X | X |  | X | $x\in\mathbb R^{3N+1}$; $(R_\mu,R_q,R_b^V,R_g)$; integrated bordered $(p,\lambda_p)$ | Existing Tests 5, 15, 16 supply later residual/failure/gauge evidence | Square residual specified; closure pending |
| HDA-003 | X | X | X | X | X | stored $\Delta V$; shared $\Delta\mathcal V_f$; $R^{\rm cont}$ in $\mathrm{m^3}$; uniformly scaled border; no cell-rate assembly | Tests 4, 5, 17, 18, and dedicated arithmetic Test 19 | `CORRECTED-PENDING-TARGETED-VERIFICATION` |
| HDA-005 | X | X | X | X | X | $\mathcal D_W$; fixed-$P$ quadrature continuation; $\delta_{\rm chain}^Q$; raw/corrected budgets | Tests 9, 10, 12, 18 | Fixed-gap exact; moving-gap defect explicit; closure pending |
| HDA-006 | X | X | X | X | X | step-frozen $\Phi$; $\Delta\mathcal W_\Phi$ control boundary and ordering | Test 3 jump/null subcase; Test 10 separate work ledger | Dynamic-potential ambiguity removed for reference policy |
| HDA-007 | X | X | X | X | X | $\mathcal A_i,\mathcal Z_i$; eliminated zero rows; fixed-support rejection; active donor/flux | Tests 8 and 15 | Pigment is defined only on admitted support or not evaluated |
| HDA-010 |  | X | X | X | X | independent analytic $b,q,\mu,p,F,K,M,f,S$ oracle contract | New Test 18 plus existing identity Tests 1--17 | Formal-order claim requires independent evidence |

## 9. Readiness disposition

Review D independently closed HDA-002, HDA-005, HDA-006, HDA-007, and HDA-010. This
record does not alter those findings. HDA-003 now carries
`CORRECTED-PENDING-TARGETED-VERIFICATION`: the per-cell divide path is removed from
pressure/continuity assembly, the actual stored-volume/shared-face certificate is
normative, and Test 19 supplies the requested awkward-time-step regression. This is a
documentation correction, not executed evidence or independent closure.

Nonlinear solvability, bound proofs, moving-gap quadrature behavior, support-changing
pigment transport, calibrated thresholds, observed convergence, and useful resolution
remain empirical or unresolved exactly as before.

Exact status: **HDA-003 corrected in integrated volume units; targeted closure
verification pending.**
