# Review D — Candidate H Discrete-Correction Closure

Status: **targeted independent closure audit; one correction remains partially closed;
no implementation, production selection, performance, visual, or H/M authorization**

Review baseline: `093fd8eab34a7356a996826e59a6221cec649479`

Correction baseline: `0aedef35f4e302d0fe9999c4418bb5ed5d356415`

Source branch: `planning/h-discrete-spec-corrections`

Review branch: `review/h-discrete-correction-closure`

Audit date: 2026-08-28

## 1. Scope and authority

This review asks only whether the six `REQUIRED-CORRECTION` findings in independent
[Review C](review-c-h-discrete-numerics.md) are closed by the corrected Candidate H
numerical packet:

- HDA-002 — square Schedule R residual and pressure gauge;
- HDA-003 — exact stored gap-volume compatibility;
- HDA-005 — fixed-gap AVF exactness and moving-gap chain defect;
- HDA-006 — time-dependent gravitational-potential work;
- HDA-007 — zero and invalid pigment carrier; and
- HDA-010 — an independent manufactured-solution test.

It is not a second broad numerical audit. A concern is allowed to affect the disposition
only when it was introduced by a correction or is directly necessary to decide one of
these six closures. Review C's accepted findings, residual risks, clarifications,
continuum model, Candidate M, production questions, and physical validation remain
outside this review.

The governing evidence is:

1. Review C's original finding text and smallest sufficient corrections;
2. the [correction record](../numerics/h-discrete-audit-correction-record.md);
3. the corrected [state/operators](../numerics/h-discrete-state-and-operators.md),
   [time coupling](../numerics/h-time-coupling-and-solves.md),
   [invariants/gates](../numerics/h-discrete-invariants-and-gates.md),
   [reference tests](../numerics/h-reference-test-specification.md), and
   [readiness review](../numerics/h-discrete-readiness-review.md); and
4. the exact `0aedef35..093fd8e` correction diff.

No external publication is needed to decide these closures. The corrected fixed-gap
chain rule, gauge construction, trace certificate, control-work policy, pigment support
rule, and manufactured fixture are project definitions or project algebra. This review
does not extend the scope of any cited fixed-domain theorem to the moving-gap method.

## 2. Reproducible inputs and preservation evidence

The isolated worktree was created from the exact review baseline after confirming that
`planning/h-discrete-spec-corrections` resolved to the same commit and had a clean
tracked/index state. The repository and build output reside on `/dev/nvme0n1p4`. At
preflight it had 19 GiB available and 7,126,335 free inodes, exceeding the required
5 GiB validation reserve. No files were deleted to create capacity.

The correction range contains two commits:

- `6d6522d` — `docs: correct Candidate H discrete contract`;
- `093fd8e` — `docs: record Candidate H audit corrections`.

Relative to `0aedef35`, that range changes only `README.md`, `docs/roadmap.md`, the five
Candidate H numerical documents, and the new correction record. Review C is unchanged:

- Git blob at both `0aedef35` and `093fd8e`:
  `1c4d399e71ed5394577fabac3380edda232faad5`;
- SHA-256 at audit start:
  `31dbaffe2ec7b8560faf763450d68228322108fb0f04db40f6d5fcae1a6b1f19`.

The correction record's audit-start SHA-256 is
`343627df940cb51c731d4215e7de35859a6383613bbb2bcef003fa75c5c949e6`.
These identities are preservation references, not claims that the record's closure
assertions are independently true. No JPEG was opened, copied, staged, tracked, or
modified for this review.

## 3. Closure dispositions

The authoritative one-status-per-finding dispositions are:

| Finding | Status | Decisive reason |
| --- | --- | --- |
| HDA-002 | `CLOSED` | Schedule R is an explicit square $3N+1$ residual with a bordered mean-zero gauge and complete failure predicates. |
| HDA-003 | `PARTIALLY-CLOSED` | The stored volume certificate is exact before time scaling, but the specification does not preserve or recertify zero sum after elementwise division by $\Delta t$ in the actual pressure rows. |
| HDA-005 | `CLOSED` | The fixed-gap quartic derivative is algebraically exact and moving-gap quadrature has an explicit signed defect and bounded continuation policy. |
| HDA-006 | `CLOSED` | Potential is step-frozen; between-step jumps use a signed, dimensionally correct external-control work entry with deterministic ordering. |
| HDA-007 | `CLOSED` | A restrictive but executable fixed-support carrier domain eliminates zero rows, rejects invalid transitions before division, and permits pigment deferral. |
| HDA-010 | `CLOSED` | Test 18 supplies explicit nontrivial continuum fields, independently derived force/source data, an independent oracle boundary, and separated convergence studies. |

HDA-003 is a bounded finite-arithmetic specification omission. It does not invalidate
the real-arithmetic continuum or discrete equations, but it prevents the corrected
packet from satisfying Review C's exact pressure-range prerequisite as written.

## 4. HDA-002 — square residual and gauge

Corrected locations:

- [Schedule R prescribed data and unknowns](../numerics/h-time-coupling-and-solves.md#31-prescribed-data-independent-unknowns-and-derived-fields);
- [the square residual](../numerics/h-time-coupling-and-solves.md#32-the-square-schedule-r-residual);
- [coefficient domain and success predicate](../numerics/h-time-coupling-and-solves.md#33-admissible-coefficient-domain-and-success-predicate);
- [exact local continuity](../numerics/h-discrete-invariants-and-gates.md#2-exact-local-moving-gap-continuity); and
- [pressure solvability and gauge invariance](../numerics/h-discrete-invariants-and-gates.md#8-pressure-solvability-and-gauge-invariance).

### 4.1 Unknowns, prescribed data, and derived fields

For $N=N_xN_y$ cells, the corrected specification declares exactly the required
independent unknown vector

$$
\boxed{x=(q_1^{n+1},\overline\mu^Q,p^m,\lambda_p)\in\mathbb R^{3N+1}.}
$$

The prescribed data are the grid/operators/measures, positive $\Delta t_n$, accepted
$b^n,q_1^n$, certified $\Delta V^n$, once-formed $b^{n+1}$, step-frozen
$\Phi^{[n]}$, interval data $f^m,S_1^m$, and material parameters. Given a candidate
$x$, the following are derived rather than independently solved:

$$
q_0^{n+1}=b^{n+1}-q_1^{n+1},\qquad
\phi^{n+1}=q_1^{n+1}/b^{n+1},
$$

$$
b^m=\tfrac12(b^n+b^{n+1}),\qquad
\phi^m=\tfrac12(\phi^n+\phi^{n+1}),
$$

followed by cell and harmonic-face $K^m,\beta^m$, the arithmetic
$\widehat\phi^m$, total flux $F^m$, phase-diffusive flux $j^m$, both phase fluxes,
and $\overline\chi_b^Q$. Boundary face fluxes are prescribed zero; they are not extra
unknowns.

### 4.2 Cell and scalar residuals

For a fixed analytic fixed-gap derivative or one fixed moving-gap panel count, the
residual is

$$
\boxed{\mathcal R_R=(R_\mu,R_q,R_b^V,R_g)=0,}
$$

where

$$
(R_\mu)_C=\overline\mu_C^Q-
[\mathcal Q_b\mu_h(b_\theta,q_\theta;\Phi^{[n]})]_C,
$$

$$
(R_q)_C=\frac{q_{1,C}^{n+1}-q_{1,C}^n}{\Delta t_n}
+[D_h(\widehat\phi^mF^m+j^m)]_C-S_{1,C}^m,
$$

$$
(R_b^V)_C=\frac{\Delta V_C^n}{\Delta t_n}
+(B_hF^m)_C+|C|\lambda_p,
$$

$$
R_g=\mathbf1^TM_Cp^m.
$$

There are $N$ chemical equations, $N$ phase equations, $N$ integrated-continuity
equations, and one gauge equation: $3N+1$ equations for $3N+1$ unknowns. No continuity
row is removed. Face constitutive and interpolation residuals are diagnostic identities
of derived fields, not hidden equations or degrees of freedom.

The units also close:

| Residual | Unit |
| --- | --- |
| $R_\mu$ | Pa |
| $R_q$ | $\mathrm{m\,s^{-1}}$ |
| $R_b^V$ | $\mathrm{m^3\,s^{-1}}$ |
| $R_g$ | $\mathrm{Pa\,m^2}$ |
| derived $R_F,R_j,R_{F_i}$ | $\mathrm{m^2\,s^{-1}}$ |

### 4.3 Bordered gauge reconstruction

With $M_C=\operatorname{diag}(|C|)$, $B_h=M_CD_h$, and

$$
\widetilde A_{K,h}=-B_h(K_f^mG_h),
$$

the pressure portion is

$$
\begin{bmatrix}
\widetilde A_{K,h}&M_C\mathbf1\\
\mathbf1^TM_C&0
\end{bmatrix}
\begin{bmatrix}p^m\\\lambda_p\end{bmatrix}
=
\begin{bmatrix}
-\Delta V^n/\Delta t_n
+B_h[K_f^m(\widehat\phi_f^mG_h\overline\mu^Q-f^m)]\\
0
\end{bmatrix}.
$$

The mass matrix appears consistently in both the multiplier column and the
area-weighted gauge row. The extra scalar $\lambda_p$ makes the retained $N$ upper
rows plus gauge square rather than overconstrained. In exact arithmetic, summing the
upper rows gives

$$
\lambda_p|\Omega|
=-\frac1{\Delta t_n}\sum_C\Delta V_C^n
+\mathbf1^TB_h[K_f^m(\widehat\phi_f^mG_h\overline\mu^Q-f^m)].
$$

Closed-face incidence makes the second term zero. Exact rate compatibility makes the
first term zero, so $\lambda_p=0$. HDA-003 below identifies the missing finite-arithmetic
bridge between the stored volume certificate and that rate compatibility; it does not
change the square-system finding here.

### 4.4 Domain, normalization, and failure

The residual is evaluable only for finite positive $\Delta t,\ell,b_{\min}$ and
reference scales; positive line gaps; finite $q$ and quadrature fields; positive
$\eta,M,K,\beta$ where required; a connected active face graph; fixed $\Phi$; and a
preaccepted compatibility certificate. A constitutive phase domain, if any, must be
declared; no clipping is implicit.

Separate term-scaled diagnostics are defined for all four residual blocks, the
multiplier, and derived face identities. Success is a logical conjunction of certified
input, coefficient-domain validity, all active residual thresholds, quadrature
convergence, finite iteration/stagnation behavior, and post-solve invariant/work/bound
gates. Failure restores the prior accepted state. Solver algorithm, initial guess, and
finite retry counts remain legitimate later planning choices rather than missing
mathematical equations.

**Disposition:** HDA-002 is `CLOSED`.

## 5. HDA-003 — exact stored gap compatibility

Corrected locations:

- [certified stored gap increment](../numerics/h-discrete-state-and-operators.md#81-certified-stored-gap-increment);
- [pressure equation and bordered gauge](../numerics/h-discrete-state-and-operators.md#82-pressure-equation-and-bordered-gauge);
- [global compatibility](../numerics/h-discrete-invariants-and-gates.md#1-global-gap-volume-compatibility);
- [gap-history admission](../numerics/h-discrete-invariants-and-gates.md#14-gap-history-admission-gate); and
- [Test 5](../numerics/h-reference-test-specification.md#8-test-5--pressure-compatibility-and-admissible-history).

### 5.1 Complete admitted-trace reconstruction

The correction defines the requested path as follows:

```text
performer command and explicit paired compensation manifest
-> cell-averaged proposed endpoint change and raw trace ID
-> predeclared dependent cell C-dagger in the compensation lobe
-> stored nondependent Delta V_C values
-> deterministic nondependent reduction S-dagger
-> stored dependent Delta V_C-dagger = -S-dagger
-> dependent-last zero-sum certificate and admitted trace ID
-> once-formed Delta b and endpoint b^(n+1)
-> positivity, slope, amplitude, rate, and shallow/slow rechecks
-> integrated pressure/continuity residual
```

The dependent cell is selected by the fixture or trace manifest before evaluating the
interval. Its stored value is the sign-reversed result of the declared nondependent
reduction, and it is added last to certify

$$
\sum_C\Delta V_C=S^\dagger-S^\dagger=0.
$$

The raw/admitted IDs, dependent location, signed correction, norms, reduction tree,
and endpoint hash make the alteration visible. The same stored $\Delta V_C$ values form
$\Delta b_C=\Delta V_C/|C|$, the endpoint, continuity, pressure, and work inputs.
After balancing, every positivity and smooth/slow-history predicate is rerun. Failure
rejects the interval; the compiler cannot move the dependent cell, clip the change, or
hide a new projection. These parts close Review C's provenance and trace-admission
concerns.

The layout remains a uniform Cartesian grid, so unequal cell areas are not an admitted
case requiring a separate construction. The cell-volume representation itself would
remain algebraically meaningful for unequal $|C|$ because balancing occurs in
$\Delta V$, followed by cellwise division by the declared area, but such a grid is not
silently authorized here.

### 5.2 DCC-001 — time scaling is not covered by the certificate

The actual upper pressure rows use the vector $\Delta V/\Delta t$, not the unscaled
stored vector. The documents algebraically replace

$$
\sum_C\left(\frac{\Delta V_C}{\Delta t}\right)
\quad\text{with}\quad
\frac1{\Delta t}\sum_C\Delta V_C.
$$

Those expressions agree over the reals, but need not agree when every quotient is
rounded before the pressure reduction. The correction fixes the reduction that forms
$S^\dagger$ and its sign reverse, but it neither prescribes a zero-preserving scaling
order nor recertifies the actual cell-volume-rate array consumed by the pressure rows.

A binary64 counterexample using sequential, dependent-last accumulation is:

```text
nondependent Delta V:
  0x1.0000000000000p+0
  0x1.cd2b297d889bcp-54        # binary64 representation of 1e-16
stored S-dagger:              0x1.0000000000000p+0
dependent Delta V:           -0x1.0000000000000p+0
certificate sum:              0x0.0p+0
Delta t:                      0x1.8000000000000p+1  # 3

cellwise Delta V / Delta t:
  0x1.5555555555555p-2
  0x1.33721ba905bd3p-55
 -0x1.5555555555555p-2
dependent-last rate sum:      0x1.0000000000000p-54
```

Multiplying every value by a common power of two yields the same structural example at
other physical scales. The issue is not the magnitude of this illustrative trace; it
is that the specification claims an exact pressure-range certificate for an array that
is transformed after certification.

The face-incidence part can still cancel exactly when each time-scaled face contribution
is formed once and inserted with opposite signs. The pressure right-side mean is then

$$
\mathbf1^T\widetilde r
=-\sum_C\operatorname{fl}(\Delta V_C/\Delta t),
$$

which is nonzero in the counterexample. The exact bordered solution consequently has a
nonzero compatibility multiplier rather than the required $\lambda_p=0$. Moreover,
the published diagnostic evaluates $|\sum_C\Delta V_C|/\Delta t$; it can report exact
zero while the actually assembled $\sum_C\operatorname{fl}(\Delta V_C/\Delta t)$ is
nonzero. The current failure path can therefore misclassify this input-assembly defect
as multiplier or solver failure.

This is directly within closure check 4: division by $\Delta t$ reintroduces a nonzero
global sum through a different per-cell transformation. The claim that integrated
continuity consumes “the same zero-sum arithmetic certificate” is not executable as
written for general $\Delta t$.

### 5.3 Smallest sufficient correction

A bounded correction can keep the physical trace and every other Schedule R equation.
The simplest option is to assemble continuity and the pressure block in per-step volume
units:

$$
(R_b^{\Delta V})_C
=\Delta V_C+\Delta t\,(B_hF)_C+|C|\nu_p=0,
$$

where $\nu_p$ is the bordered gap-increment multiplier. Each time-integrated interior
face contribution must be computed once and scattered to its two cells with opposite
signs. The corresponding pressure right side then contains the already certified
$-\Delta V$ plus paired face contributions; it does not elementwise divide the
certificate by $\Delta t$. An equally sufficient alternative is a separately stored
and dependent-last-balanced volume-rate certificate that is exactly the array consumed
by the pressure rows, provided its relation to the recorded endpoint actuation is also
normative and provenance-visible.

Whichever representation is chosen must additionally:

1. state the scaling, face-pair insertion, and reduction order normatively;
2. make the compatibility diagnostic reduce the actual assembled pressure right side;
3. retain the predeclared dependent cell and all post-balance positivity/smoothness
   checks; and
4. add a non-power-of-two-$\Delta t$ negative/arithmetic-control case to Test 5.

This is a specification correction, not a tolerance calibration. A tolerance on the
nonzero mean would recreate Review C's original defect.

**Disposition:** HDA-003 is `PARTIALLY-CLOSED`.

## 6. HDA-005 — AVF exactness and moving-gap defect

Corrected locations:

- [discrete free energy and variations](../numerics/h-discrete-state-and-operators.md#6-discrete-free-energy-and-fixed-state-variations);
- [AVF evaluation and chain defect](../numerics/h-time-coupling-and-solves.md#34-avf-evaluation-and-chain-defect);
- [fixed-gap energy decay](../numerics/h-discrete-invariants-and-gates.md#9-fixed-gap-energy-decay);
- [moving-gap work residual](../numerics/h-discrete-invariants-and-gates.md#10-moving-gap-energywork-residual); and
- [Test 9](../numerics/h-reference-test-specification.md#12-test-9--fixed-gap-free-energy-decay)
  and [Test 10](../numerics/h-reference-test-specification.md#13-test-10--moving-gap-work-budget).

### 6.1 Fixed-gap divided difference and chain rule

For

$$
W(s)=s^2(1-s)^2=s^2-2s^3+s^4,
$$

factorization gives

$$
W(d)-W(a)=(d-a)\left[
a+d-2(a^2+ad+d^2)+(a^3+a^2d+ad^2+d^3)
\right].
$$

The corrected denominator-free derivative is therefore

$$
\mathcal D_W(a,d)
=a+d-2(a^2+ad+d^2)+(a^3+a^2d+ad^2+d^3).
$$

At equal states,

$$
\mathcal D_W(a,a)=2a-6a^2+4a^3=W'(a),
$$

so no quotient or near-equal branch remains. At fixed $b$, the bulk contribution obeys

$$
\left\langle C_\Gamma\frac{\mathcal D_W}{\ell},\Delta q_1\right\rangle_C
=C_\Gamma\left\langle b,
\frac{W(\phi^{n+1})-W(\phi^n)}\ell\right\rangle_C.
$$

For the quadratic gradient part, $\Delta q_1=b\Delta\phi$ and summation by parts give

$$
\begin{aligned}
&\left\langle
-C_\Gamma\frac\ell bD_h[(I_hb)G_h\phi^m],\Delta q_1
\right\rangle_C\\
&\qquad=C_\Gamma\ell
\langle(I_hb)G_h\phi^m,G_h\Delta\phi\rangle_F\\
&\qquad=\frac{C_\Gamma\ell}{2}
\left(
\langle G_h\phi^{n+1},(I_hb)G_h\phi^{n+1}\rangle_F
-\langle G_h\phi^n,(I_hb)G_h\phi^n\rangle_F
\right).
\end{aligned}
$$

The gravitational term is linear in $q_1$ while $\Phi$ is fixed. Adding the three
parts proves

$$
E_h^{n+1}-E_h^n
=\langle\overline\mu^{\rm fg},q_1^{n+1}-q_1^n\rangle_C
$$

as an exact real-algebra identity. No approximate quadrature remains in the fixed-gap
branch. Floating roundoff and nonlinear equation defects remain measured rather than
being called algebraic exactness.

Using the already shared $F$, identical $\widehat\phi$, SBP pair, positive $K,\beta$,
and zero force/source then gives the fixed-gap step identity

$$
E_h^{n+1}-E_h^n
=-\Delta t\left(\|F\|_{K^{-1},F}^2
+\|G_h\overline\mu^{\rm fg}\|_{\beta,F}^2\right)\le0.
$$

Thus the corrected claim is fixed-gap decay for a converged Schedule R step, not a
quadrature-approximated or transferred literature theorem.

### 6.2 Moving-gap quadrature and signed defect

For moving gap, composite eight-node Gauss--Legendre quadrature evaluates both complete
line arrays

$$
\overline\mu^Q=\mathcal Q_P[\mu_h(b_\theta,q_\theta;\Phi^{[n]})],
\qquad
\overline\chi_b^Q=\mathcal Q_P[\chi_{b,h}(b_\theta,q_\theta;\Phi^{[n]})]
$$

using the same nodes, weights, panels, cell/face traversal, and reduction tree. Endpoint
energy is evaluated directly, not by that line quadrature.

The deterministic outer rule fixes $P$ during each square solve, doubles
$1,2,4,\ldots$, re-solves without committing an intermediate candidate, and at the
refined state compares both derivative arrays, both chain defects, and the converged
endpoint change. Separately preregistered solution, derivative, defect-change, and
absolute-defect gates must all pass. A predeclared maximum panel count or any failed
inner solve rejects the whole step. This is sufficiently finite for implementation
planning without selecting a nonlinear solver or arithmetic.

The accepted quadrature result defines

$$
\boxed{
\delta_{\rm chain}^Q
=E_h^{n+1}-E_h^n
-\langle\overline\mu^Q,\Delta q_1\rangle_C
-\langle\overline\chi_b^Q,\Delta b\rangle_C.
}
$$

It has units J. Positive means direct endpoint energy exceeds the increment predicted
by the accepted quadrature derivatives. The work ledger reports both

$$
r_E^{\rm raw}
=\Delta E_h/\Delta t+D_H+D_\phi-W_f-W_b-W_S
$$

and

$$
r_E^{\rm corrected}=r_E^{\rm raw}-\delta_{\rm chain}^Q/\Delta t.
$$

The raw physical work terms and the numerical chain defect stay separate. The corrected
budget is an exact diagnostic rearrangement by definition; it is not evidence that the
quadrature performed exact physical work or that the moving-gap AVF chain is exact.
No monotonicity is claimed during actuation. Thresholds remain an empirical admission
task, with no universal precision-dependent constant.

**Disposition:** HDA-005 is `CLOSED`.

## 7. HDA-006 — potential-work policy

Corrected locations:

- [fixed-state variation and control jump](../numerics/h-discrete-state-and-operators.md#6-discrete-free-energy-and-fixed-state-variations);
- [Schedule R mass/work statement](../numerics/h-time-coupling-and-solves.md#36-mass-and-energywork-statement);
- [moving-gap ledger](../numerics/h-discrete-invariants-and-gates.md#10-moving-gap-energywork-residual); and
- [Test 3](../numerics/h-reference-test-specification.md#6-test-3--density-matched-tilt-null).

Every Schedule R nonlinear solve uses one bitwise-fixed $\Phi^{[n]}$ at every iterate,
coefficient evaluation, and AVF node. A potential change occurs only between accepted
states. During that control event $b,q_i$, and all pigment amounts are frozen, so the
potential-energy difference is exactly

$$
\boxed{
\Delta\mathcal W_\Phi
=\left\langle\rho_0b+\Delta\rho q_1,\Phi^+-\Phi^-\right\rangle_C.
}
$$

Since $\rho b=\rho_0b+\Delta\rho q_1$ has units kg m$^{-2}$, multiplying by
potential change in m$^2$ s$^{-2}$ and cell area gives J. The sign is energy after the
control jump minus energy before it; positive work raises the reduced gravitational
energy.

The normative order is:

```text
accepted state
-> optional recorded potential jump at frozen state
-> next gap and material-source admission
-> Schedule R solve with Phi+ fixed
-> phase acceptance
-> optional pigment solve
-> all-or-nothing commit
```

The entry is external control work, not gap work, material-exchange work, a quadrature
defect, or actuator mechanics. Test 3 checks forward and reverse frozen-state jumps by
independent endpoint energies and then holds the new potential fixed through the next
solve. When $\Delta\rho=0$, a common potential changes only the common-density energy
offset and pressure representation; relative phase transport remains the declared null
test. No continuously varying in-step potential remains undocumented.

**Disposition:** HDA-006 is `CLOSED`.

## 8. HDA-007 — pigment carrier domain

Corrected locations:

- [pigment fluxes and support](../numerics/h-discrete-state-and-operators.md#9-phase-material-exchange-and-pigment-fluxes);
- [recovery, bounds, and prohibited corrections](../numerics/h-discrete-state-and-operators.md#10-recovery-bounds-and-prohibited-corrections);
- [pigment dependency and solve count](../numerics/h-time-coupling-and-solves.md#35-pigment-dependency-and-solve-count);
- [pigment inventory and carrier consistency](../numerics/h-discrete-invariants-and-gates.md#6-pigment-inventory-and-carrier-consistency); and
- [Test 8](../numerics/h-reference-test-specification.md#11-test-8--pigment-carrier-consistency).

### 8.1 Executable fixed-support contract

The conservative pigment amount satisfies

$$
q_i\ge0,\qquad a_{ik}\ge0,\qquad
0\le a_{ik}\le c_{ik}^{\max}q_i.
$$

The only valid persistent-zero state is exactly $(q_i,a_{ik})=(0,0)$. Concentration
$c_{ik}=a_{ik}/q_i$ exists only on the positive carrier set. A symbolic zero on a
persistent-zero cell is explicitly a non-reading face-product convention, not a
quotient value.

Before pigment assembly, each cell must be in exactly one of

$$
\mathcal A_i={C:q_{i,C}^n,q_{i,C}^{n+1}\ge q_{i,\rm pig}^{\min}>0\},
$$

or

$$
\mathcal Z_i={C:q_{i,C}^n=q_{i,C}^{n+1}=0\}.
$$

A negative carrier, $q_i>b$, a carrier between zero and the floor, or any support
transition rejects the pigment-enabled step before a quotient or matrix is evaluated.
On $\mathcal Z_i$, old and new pigment are hard zero, source is zero, and every
incident carrier flux is required to be zero. The new zero amount is eliminated rather
than represented by a singular equation.

On active--active faces, the complete carrier flux is the already accepted

$$
F_i=\widehat\phi_iF\pm j.
$$

Its sign selects the active upwind donor. The time document defines the donor
concentration from midpoint endpoint concentrations, whose denominators are bounded by
the active floor. Exactly zero flux reads no donor. Diffusion is evaluated only on
active--active faces and is zero at a persistent-zero frontier; every such frontier
also has $F_i=H_{ik}=0$. Injection into absent carrier, unsupported old pigment, and
nonzero incident carrier flux reject atomically.

There are $|\mathcal A_i|$ unknown new amounts and one conservative active-cell balance
per unknown. Summing those balances cancels every active face pair, while the eliminated
zero cells contribute neither amount, source, nor interface flux:

$$
\langle1,a_{ik}^{n+1}-a_{ik}^n\rangle_C
=\Delta t\langle1,R_{ik}\rangle_C.
$$

Thus every admitted pigment step conserves its amount ledger. Cells cannot enter or
leave zero support in an admitted step, so no pigment is silently created or discarded.

### 8.2 Restrictiveness and optional first slice

The fixed-support rule is restrictive but not internally contradictory with the phase
flux. A phase result with nonzero $F_i$ incident on $\mathcal Z_i$ is simply outside
the admitted pigment subset and rejects before assembly. The subset is nonempty: an
everywhere-active carrier, or an everywhere-zero carrier with zero carrier flux and
pigment, satisfies it. The documents make no claim to support-changing transport.

The state and time specifications expressly permit the earliest phase/pressure slice
to defer every pigment solve. The invariant and Test 8 then require `not evaluated`,
never `pass`. README and roadmap status language does not require pigment in the first
implementation slice, and the readiness document contains no contrary first-slice
mandate. Later enabling of any pigment activates the complete contract and its tests.

Conditioning above the positive floor and the frequency of support rejection remain
empirical risks, not undefined mathematics.

**Disposition:** HDA-007 is `CLOSED`.

## 9. HDA-010 — independent manufactured solution

Corrected locations:

- [Test 18](../numerics/h-reference-test-specification.md#21-test-18--independent-manufactured-solution);
- [manufactured-solution gate](../numerics/h-discrete-invariants-and-gates.md#17-independent-manufactured-solution-gate); and
- [demonstration coverage](../numerics/h-discrete-readiness-review.md#7-demonstration-coverage).

### 9.1 Analytic fields and continuum residuals

On $[0,1]^2$, Test 18 defines

$$
\Psi=\cos(2\pi x)\cos(2\pi y),\qquad
\Theta=\cos(2\pi x)\cos(4\pi y),\qquad\omega=2\pi,
$$

$$
b=1+\frac1{20}\sin(\omega t)\Psi,
\qquad
\phi=\frac12+\frac1{25}\cos(\omega t)\Theta,
\qquad q_1=b\phi.
$$

The gap is smooth, nonconstant, and bounded by $0.95\le b\le1.05$. Since the cosine
mode has zero integral,

$$
\int_\Omega b\,dA=1
$$

at every time. The specified flux

$$
F^{\rm ex}
=\frac{(1/20)\omega\cos(\omega t)}{8\pi^2}\nabla\Psi
$$

is nonconstant except at isolated times and obeys

$$
b_t+\nabla\cdot F^{\rm ex}=0
$$

because $\Delta\Psi=-8\pi^2\Psi$.

The test further defines positive variable

$$
\eta(\phi)=1+\tfrac12\phi,\qquad
M(\phi)=1+\tfrac14\phi,\qquad
K=b^3/[12\eta(\phi)],
$$

nonconstant mean-zero

$$
p^{\rm ex}=[1+\tfrac1{10}\sin(\omega t)]\Psi,
$$

and the continuum Candidate H chemical potential

$$
\mu^{\rm ex}=C_\Gamma\left[
\frac{W'(\phi)}\ell-\frac\ell b\nabla\cdot(b\nabla\phi)
\right].
$$

The force has the correct Darcy sign:

$$
f^{\rm ex}=\nabla p^{\rm ex}+\phi\nabla\mu^{\rm ex}
+K^{-1}F^{\rm ex}
$$

implies

$$
F^{\rm ex}=-K(\nabla p^{\rm ex}+\phi\nabla\mu^{\rm ex}-f^{\rm ex}).
$$

The conservative source

$$
S_1^{\rm ex}=\partial_t(b\phi)
+\nabla\cdot[\phi F^{\rm ex}-bM(\phi)\nabla\mu^{\rm ex}]
$$

is independently expanded using $\nabla\cdot F^{\rm ex}=-b_t$ as

$$
S_1^{\rm ex}
=b\phi_t+\nabla\phi\cdot F^{\rm ex}
-\nabla[bM(\phi)]\cdot\nabla\mu^{\rm ex}
-bM(\phi)\Delta\mu^{\rm ex}.
$$

These are explicit analytic definitions and a deterministic derivation procedure, not
a promise to invent a fixture later.

Cosine parity makes $\partial_n\Psi=\partial_n\Theta=0$ on every wall. Products,
derivatives, and positive rational combinations in $b,\phi,\mu,p$ preserve the even
wall extension, so $\partial_n\phi=\partial_n\mu=\partial_np=0$; also
$F^{\rm ex}\cdot n=0$. The manufactured force therefore satisfies the combined closed
Darcy boundary condition. No alternate unreviewed boundary is needed.

### 9.2 Independent oracle and refinement

The oracle must be a separately maintained symbolic or arbitrary-accuracy scalar
evaluator. It cannot call $G_h,D_h,I_h$, Schedule R, coefficient interpolation, or the
candidate force/source builder. It supplies independently integrated cell averages,
normal face averages, and interval source/force averages, with expression/evaluator/
quadrature provenance. Applying the production stencil to sampled exact fields is
explicitly invalid.

The spatial family uses $N=32,64,128$ with $\Delta t=h^2$. The temporal family uses
$N=256$ with $\Delta t=1/32,1/64,1/128,1/256$. Expected second-order spatial and
temporal behavior is labeled an expectation to test, not a measured or guaranteed
result.

Separate errors are defined for conservative phase amount, chemical potential,
pressure after removal of its area-weighted constant, total face flux, solved
continuity, and oracle continuity. The procedure first subordinates nonlinear/linear
residuals, then quadrature error and $\delta_{\rm chain}^Q$, then separates time and
space refinement, and finally refines the independent oracle. A masked or unresolved
order is reported `not resolved` rather than tuned away.

Tests 1–17 remain mandatory exact-identity and failure-path tests. Test 18 supplements
rather than replaces conservation, SBP, gauge, and energy checks. It is therefore
capable of exposing a paired stencil/sign/index/time-level defect that a self-generated
reference could miss.

**Disposition:** HDA-010 is `CLOSED`.

## 10. Correction-record verification and traceability

Every `CORRECTED-PENDING-VERIFICATION` entry in the correction record points to actual
normative text. That label was appropriately cautious: it asserts that an edit exists,
not that an independent reviewer has accepted it. The record's mappings for HDA-002,
HDA-005, HDA-006, HDA-007, and HDA-010 reproduce the corrected contracts. Its HDA-003
mapping reaches the intended certificate and tests, but its statement that the pressure
right side consumes the same exact arithmetic certificate omits the subsequent
elementwise time scaling identified in DCC-001.

| Finding | Corrected locations | Reproduced check | Status | Remaining risk | Readiness effect |
| --- | --- | --- | --- | --- | --- |
| HDA-002 | Time 3.1–3.3; Invariants 2, 8; Readiness 4–5.1 | $x\in\mathbb R^{3N+1}$; $N+N+N+1$ rows; mass-weighted border; exact-algebra $\lambda_p=0$; norms/domain/failure | `CLOSED` | Nonlinear existence, conditioning, and globalization remain empirical as Review C allowed. | No remaining HDA-002 prerequisite. |
| HDA-003 | State 8.1–8.2; Time 3.1–3.3; Invariants 1, 2, 8, 14; Tests 4, 5, 17, 18 | Full command-to-pressure trace; dependent-last volume certificate; binary64 post-scaling counterexample | `PARTIALLY-CLOSED` | Actual pressure volume-rate array is not exactly certified for general $\Delta t$. | Blocks disposable implementation planning until the bounded arithmetic-order correction is made and rechecked. |
| HDA-005 | State 6; Time 3.4, 3.6; Invariants 9–10, 12; Tests 9–10, 12, 18 | Quartic factorization/equal-state limit; midpoint gradient chain; deterministic moving quadrature; signed raw/corrected ledgers | `CLOSED` | Moving-gap panel requirements and conditioning remain empirical and sign-visible. | No remaining HDA-005 prerequisite. |
| HDA-006 | State 6; Time 1, 3.6; Invariant 10 and acceptance order; Tests 3, 10 | Frozen-state energy difference, units/sign, external-control ordering, density-matched null | `CLOSED` | Physical admissibility of abrupt tilt remains outside the accounting policy. | No remaining HDA-006 prerequisite. |
| HDA-007 | State 5, 9–10; Time 3.5; Invariants 6, 15–16; Tests 8, 15; Readiness 4–5.3 | Zero/active partition; no zero quotient; active donor; zero frontier; square active solve; conservation; optional deferral | `CLOSED` | Fixed support may reject useful morphology; conditioning/floor are empirical. | No remaining HDA-007 prerequisite. |
| HDA-010 | Time 3.7; Invariant 17; Test 18; Readiness 7–10 | Explicit $b,\phi,q,\mu,p,F,K,M,f,S$; closed walls; independent oracle; separate norms and refinements | `CLOSED` | Formal order and oracle subordination await implementation evidence. | No remaining HDA-010 prerequisite. |

The only correction-introduced closure issue is DCC-001. No unrelated future concern
is promoted into this audit. Review C's preexisting empirical risks remain unchanged.

## 11. Bounded follow-up required

Before the packet can satisfy Review C's prerequisite corrections, it must make exactly
the following bounded follow-up:

1. replace the elementwise time-scaled compatibility claim with a pressure/continuity
   representation whose **actual assembled right side** is zero-sum by construction;
2. freeze the face-pair scaling/insertion and global reduction order that establishes
   that property;
3. compute the compatibility diagnostic from that actual assembled array, while
   retaining the original stored-volume and provenance certificates separately; and
4. extend the pressure-compatibility test with a non-power-of-two time step that would
   expose post-certificate scaling drift.

The per-step-volume residual in section 5.3 is one sufficient resolution. This follow-up
does not require a continuum change, new solver library, precision selection, GPU
layout, production ADR, performance forecast, visual scoring, or Candidate M change.

## 12. Formal conclusion

**One or more corrections remain partial or open; Candidate H is not yet ready for disposable H implementation planning.**

This conclusion withholds only the planning-readiness transition under review. It does
not authorize implementation, production-solver selection, performance claims, visual
scoring, or an H/M comparison.
