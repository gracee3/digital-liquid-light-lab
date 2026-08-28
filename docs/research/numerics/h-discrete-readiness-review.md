# Candidate H Discrete Readiness Review

Status: **AI-assisted numerical-design review for specialist criticism; no code,
implementation, production-solver selection, visual scoring, performance claim, or
H/M comparison is authorized**

Review baseline: `37512cece6447f014d005237d4d262571209353e`

Review branch: `planning/h-discrete-invariant-specification`

Correction baseline: `0aedef35f4e302d0fe9999c4418bb5ed5d356415`

Correction branch: `planning/h-discrete-spec-corrections`

Integrated-continuity correction baseline:
`1e28842b6553dd73f5fb3771af334353dd1b534b`

Integrated-continuity correction branch:
`planning/h-integrated-continuity-correction`

Controlling independent evidence:
[Review C](../reviews/review-c-h-discrete-numerics.md) and targeted closure
[Review D](../reviews/review-d-h-discrete-correction-closure.md). Review D closed five
corrections and left HDA-003 partially closed because the pressure rows independently
formed $\Delta V_C/\Delta t$. The final specification edit is traced in the
[audit correction record](h-discrete-audit-correction-record.md). Its status is
corrected-pending-targeted-verification; this edited readiness review does not perform
that verification.

This review asks one bounded question:

> Can Candidate H be discretized sufficiently precisely to authorize planning a
> disposable, low-resolution research implementation while preserving its declared
> conservation, compatibility, and energy/work semantics?

The answer concerns the reference algebra and its testability. It is not evidence that
an implementation converges, that any precision is adequate, that a grid resolves the
desired phenomena, that the apparatus is physically complete, or that H should be a
production solver.

The evidence labels used below are:

- **DIRECTLY ADOPTED** — a cited primary result is used only in its published fixed-
  geometry setting;
- **ADAPTED** — a published construction informs a changed geometry, variable, or
  coefficient, without transferring the source proof;
- **PROJECT-ORIGINAL** — the displayed discrete choice or derivation was made for this
  project and has not been independently published or peer reviewed; and
- **UNRESOLVED** — analysis or numerical evidence is still missing.

## 1. Authority and frozen inputs

The review read the required documents at the exact baseline. Their blob identities
make the input set reproducible:

| Normative input | Baseline blob |
| --- | --- |
| [ADR 0006](../../adr/0006-closed-saturated-thin-gap-cell.md) | `41e064d31fc145202772ceff23940b377ad119df` |
| [ADR 0007](../../adr/0007-sequence-candidate-h-research-backend.md) | `b0a597b87bfc729dbcae4088a00bfa83ef392d4f` |
| [Cross-review synthesis](../cross-review-synthesis.md) | `3a28b2fd2bcf99d9be8f314ce8a032fc8cf0bc85` |
| [Common continuum contract](../mathematics/common-continuum-contract.md) | `558c27881f0b5154554d987cb158b3e985d34063` |
| [Candidate H continuum specification](../mathematics/candidate-h-continuum-spec.md) | `fbf7839924646a264a8a889a2f16d3ac2f6fdf9e` |
| [H continuum-readiness review](../mathematics/review-h-continuum-readiness.md) | `ae1e715373f82fefbae2bc6263cd6b35a90e0e84` |
| [H-first research-backend gate](../h-first-research-backend-gate.md) | `58e7f8bf0f1d544289e476b71da0d2d71f8ccbde` |
| [Solver bake-off brief](../solver-bakeoff-brief.md) | `4b407ff034aaa497c43f6898aaa7499ad17f87f8` |
| [Roadmap](../../roadmap.md) | `8be03308d102dbca357c14964cc8fd62cd714cf8` |

No continuum equation or apparatus decision is changed by this packet. In particular,
the independent conserved phase variable remains $q_1=b\phi$, the complementary phase
is $q_0=b-q_1$, the total areal flux obeys moving-gap continuity, and
$\int(\chi_b-p)b_t\,dA$ remains formal reduced-model work rather than physical plate
traction. Wall energy, transverse meniscus curvature, contact-angle hysteresis,
vertical kinetic energy, sharp plate motion, and actuator mechanics remain outside the
closure.

## 2. Packet under review

The discrete specification is divided by responsibility:

1. [State and operators](h-discrete-state-and-operators.md) fixes the uniform Cartesian
   finite-volume topology, locations, units, inner products, paired operators,
   interpolation, boundary behavior, energy, pressure nullspace, material and pigment
   semantics, recovery, and diagnostic-only bounds.
2. [Time coupling and solves](h-time-coupling-and-solves.md) fixes exact time levels,
   compares four schedules, retains the corrected reference schedule, defines its square
   bordered residual and all-or-nothing failure, and states determinism obligations.
3. [Invariants and gates](h-discrete-invariants-and-gates.md) gives the equation-level
   conservation, compatibility, gauge, fixed-gap energy, and moving-gap work
   demonstrations and defines normalized diagnostics.
4. [Reference tests](h-reference-test-specification.md) fixes deterministic fixture
   families, forcing traces, output evidence, sensitivity studies, and pass/fail
   interpretation without preselecting arithmetic-dependent tolerances.

Together these files define a correctness target. They do not define an API, GPU
resource layout, numeric format, nonlinear solver library, or production architecture.

## 3. Primary-source ledger and access limits

Primary results were used only for the settings their records and manuscripts support.
The locally moving-gap formulation, its two-variable discrete gradient, and its work
identity are project derivations.

| Primary source | Result used here | Disposition and geometry mismatch | Access used |
| --- | --- | --- | --- |
| Feng and Wise, *Analysis of a Darcy--Cahn--Hilliard diffuse interface model for the Hele-Shaw flow and its fully discrete finite element approximation* ([DOI](https://doi.org/10.1137/110827119), [author manuscript](https://arxiv.org/abs/1105.1148)) | Coupled fixed-domain convex splitting; mass conservation, an energy law, and solvability for that scheme | **DIRECTLY ADOPTED** only as a fixed-gap comparator. Their variables, finite elements, boundary setting, and fixed geometry do not prove this packet's moving-$b$ method. | DOI record and author manuscript were accessible; the SIAM publisher full text was not required for equation review. |
| Wise, *Unconditionally stable finite difference, nonlinear multigrid simulation of the Cahn--Hilliard--Hele--Shaw system of equations* ([DOI](https://doi.org/10.1007/s10915-010-9363-4)) | A fixed-domain cell-centered finite-difference CHHS construction and nonlinear solve precedent | **DIRECTLY ADOPTED** only for the narrower fixed-gap literature comparison; **ADAPTED** as motivation for a cell-centered mixed representation. It does not include prescribed local gap motion. | Official DOI/publisher record and publication abstract were accessible; detailed formulas are not asserted from the abstract. |
| Guo, Xia, and Xu, *An efficient fully-discrete local discontinuous Galerkin method for the Cahn--Hilliard--Hele--Shaw system* ([DOI](https://doi.org/10.1016/j.jcp.2014.01.037)) | Another fixed-domain mass/energy-stable CHHS discretization family | **DIRECTLY ADOPTED** only as evidence that the fixed-gap reduction has established narrower discretizations. Its LDG spaces are not the finite-volume layout proposed here. | Official DOI/publication record and abstract metadata were accessible. |
| Chen et al., *A second order energy stable scheme for the Cahn--Hilliard--Hele--Shaw equations* ([DOI](https://doi.org/10.3934/dcdsb.2018090)) | Fixed-domain second-order convex-splitting analysis | **DIRECTLY ADOPTED** only for the fixed-gap comparison. No second-order guarantee is assigned to schedule R. | Official journal record, abstract, and HTML text were accessible. |
| Han, *A decoupled unconditionally stable numerical scheme for the Cahn--Hilliard--Hele--Shaw system* ([DOI](https://doi.org/10.1007/s10915-015-0055-y), [author manuscript](https://arxiv.org/abs/1410.8846)) | Pressure-stabilized decoupling and its modified fixed-domain energy law | **DIRECTLY ADOPTED** as a fixed-gap comparator. **UNRESOLVED** for this project after local gap motion because its pressure perturbation and split flux do not establish the required shared-flux identity. | DOI record and author manuscript were accessible. |
| Han and Wang, *Decoupled energy-law preserving numerical schemes for the Cahn--Hilliard--Darcy system* ([DOI](https://doi.org/10.1002/num.22036)) | Decoupled/intermediate-velocity fixed-domain CH--Darcy schedules | **DIRECTLY ADOPTED** as a fixed-domain comparator. Its retained Darcy-velocity time derivative and intermediate flux are not Candidate H's quasi-static locally moving-gap closure. | Official Wiley record and abstract plus a public draft copy were accessible. |
| Li, Qiao, and Tang, *Characterizing the stabilization size for semi-implicit Fourier-spectral method to phase field equations* ([DOI](https://doi.org/10.1137/140993193), [author manuscript](https://arxiv.org/abs/1410.7541)) | A method-specific stabilized semi-implicit Cahn--Hilliard precedent | **ADAPTED** only as cost-reduction motivation. Its periodic spectral proof does not cover the coupled Darcy law, closed finite-volume boundary, variable gap, or schedule S. | DOI record and author manuscript were accessible. |
| Celledoni et al., *Preserving energy resp. dissipation in numerical PDEs using the “Average Vector Field” method* ([DOI](https://doi.org/10.1016/j.jcp.2012.06.022), [author manuscript](https://arxiv.org/abs/1202.4555)) | Average-vector-field discrete gradients and exact finite-dimensional energy differences | **ADAPTED** to the two conservative variables $(b,q_1)$ and a dissipative constrained system. The source does not analyze Candidate H, a moving gap, or the chosen finite-volume operators. | Official Elsevier record and author manuscript were accessible. |
| Cai et al., *Efficient Variable-Coefficient Finite-Volume Stokes Solvers* ([DOI](https://doi.org/10.4208/cicp.070114.170614a), [author manuscript](https://arxiv.org/abs/1308.4605)) | A structured staggered finite-volume precedent with paired discrete gradient/divergence and variable coefficients | **ADAPTED** for operator-placement reasoning only. Its incompressible Stokes setting is not the Candidate H pressure/phase system. | Official journal record and author manuscript were accessible. |

No source above establishes the project-original identity for prescribed, cellwise
locally moving $b$. Publisher pages that exposed only records or abstracts were not used
to infer unprinted equations or guarantees. The literature review is therefore adequate
to bound analogies, not to replace specialist review of the new derivation.

### 3.1 Access limitations

- The SIAM Feng--Wise record was accessible, but publisher PDF access was restricted;
  the public author manuscript supplied the equation-level review.
- The Springer Wise record exposed the abstract but not publisher full text. Only the
  guarantees printed in that abstract are attributed to it here.
- Wiley supplied the Han--Wang publication record and abstract; equation-level checking
  of the retained Darcy time derivative used a public draft copy.
- Elsevier supplied full HTML or abstract records depending on the paper. Where only an
  abstract was available, this packet uses it only for the result summary shown above.
- No primary source found during this review analyzes a prescribed, spatially local
  moving gap with $q_1=b\phi$, exact nonzero-divergence Darcy flux, and the formal
  $(\chi_b-p)b_t$ work term.

## 4. Audit of the twelve required discrete decisions

| Required decision | Specification and review finding | Evidence status |
| --- | --- | --- |
| 1. Grid, indexing, locations, units, inner products | A uniform rectangular Cartesian finite-volume grid, oriented faces, cell/face measures, SI units, and cell/face inner products are explicit in [state sections 1--3](h-discrete-state-and-operators.md#1-discrete-domain-indices-and-locations). There is no corner unknown. | **PROJECT-ORIGINAL**; sufficiently precise. |
| 2. State and flux representation | $b,q_1,q_0,\phi,\mu,p$, phase sources, and pigment amounts are cell centered; total, diffusive, phase, and complete carrier pigment fluxes are face centered with units and state rules. | **PROJECT-ORIGINAL**; sufficiently precise. |
| 3. Operators | $G_h$, $D_h$, $L_h=D_hG_h$, and $L_{a,h}=D_h(aG_h)$ have component and coordinate forms. Boundary faces are removed from the active inner product and prescribed zero in flux balances. | **ADAPTED** finite-volume construction; sufficiently precise. |
| 4. Adjoint/SBP relation | The exact identity $\langle u,D_hX\rangle_C=-\langle G_hu,X\rangle_F$ is derived face by face and is used, not merely cited, in the energy proof. | **PROJECT-ORIGINAL** specialization; sufficiently precise. |
| 5. Face interpolation | Arithmetic $b$ and $\phi$, positive harmonic $K=b^3/(12\eta)$ and $\beta=bM$, and declared carrier-flux/upwind pigment rules are fixed. Alternatives are separate sensitivity methods, not silent substitutions. | **PROJECT-ORIGINAL**; sufficiently precise for a reference method. |
| 6. Closed wall, ghosts, corners | Normal $F,j,F_i,H_{ik}$ are exactly zero. Neutral scalar ghosts copy the adjacent cell only where a stencil needs them; pressure ghosts enforce the combined Darcy Neumann condition. Corners apply two independent normal conditions and have no diagonal flux. | **PROJECT-ORIGINAL**; sufficiently precise. |
| 7. Pressure nullspace and compatibility | A canonical stored $\Delta V$ record has a deterministic exact zero-sum certificate. Pressure and continuity use it directly in volume units; one time-integrated face value is shared with opposite signs. The $3N+1$ residual retains all continuity rows and the bordered mean-zero multiplier. | **EXACT PROJECT ALGEBRA** plus an explicit shared-object floating-point assembly obligation; HDA-003 corrected pending targeted verification. |
| 8. Exchange and pigment sources | $S_0=-S_1$ cellwise; accepted source amounts enter phase and reduced-work ledgers. Pigment sources use their own conservative cell ledger and cannot be inferred from a phase source without a declared transfer law. | **PROJECT-ORIGINAL**; sufficiently precise. |
| 9. Recovery under changing $b$ | Evolve $q_1$, then define $q_0=b-q_1$ and $\phi=q_1/b$ from the same accepted endpoint arrays. No separate phase-fraction remap occurs. | **PROJECT-ORIGINAL**; sufficiently precise. |
| 10. Bound violations | Phase bounds remain diagnostics for phase-only runs. Pigment-enabled runs impose a pre-assembly fixed-support domain: active carriers exceed a calibrated floor; persistent-zero cells eliminate zero amount rows and have zero incident carrier flux/source; transitions and invalid carriers reject atomically. Silent clipping remains prohibited. | **PROJECT-ORIGINAL** bounded correction; support-changing pigment transport remains **UNRESOLVED**. |
| 11. Residuals and failure | Schedule R is the explicit square residual $(R_\mu,R_q,R_b^V,R_g)$ for $(q_1^{n+1},\overline\mu^Q,p,\lambda_p)$, with $R_b^V$ in volume units, term-scaled norms, derived face residuals, coefficient domain, finite limits, quadrature failure, and atomic rollback. | **PROJECT-ORIGINAL**; mathematically specified, with numerical thresholds and solver choice intentionally **UNRESOLVED**. |
| 12. Determinism | Traversal, cell averaging, trace integration, ties, reductions, initial guesses, iteration/retry policy, seeds, and conservative grid restriction are controlled. Bitwise and diagnostic reproducibility are distinguished. | **PROJECT-ORIGINAL**; sufficiently precise. |

The accepted starting layout is simpler than a fully staggered pressure/velocity grid
because Candidate H evolves areal face flux rather than momentum. Its paired operators
still place flux on faces, conserve one value between neighboring cells, and make the
pressure operator symmetric on the mean-zero subspace. A staggered velocity layout
would add interpolation and solver complexity without repairing a demonstrated
conservation or energy defect in this quasi-static model. This disposition is a research
layout choice, not a production GPU decision.

## 5. Critical algebra audit

### 5.1 Shared flux and compatibility

Schedule R uses one face array $F^m$ in both balances. The authoritative continuity
equation is integrated in time and cell volume:

$$
\Delta V_C+\sum_{f\subset\partial C}s_{Cf}\Delta t_nA_fF_f^m=0,
$$

$$
\delta_tq_1+D_h(\widehat\phi^mF^m+j^m)=S_1^m.
$$

Every interval first supplies the canonical stored certificate

$$
\sum_C\Delta V_C=0.
$$

Each time-integrated interior-face value is formed once and referenced with both signs;
every perimeter value is exact zero. Summing the first equation in that certificate
ordering therefore gives

$$
\mathcal I_h(b^{n+1})=\mathcal I_h(b^n)
$$

is necessary. The corrected nonlinear representation stores

$$
x=(q_1^{n+1},\overline\mu^Q,p,\lambda_p)\in\mathbb R^{3N+1}
$$

and solves $N$ chemical, $N$ phase, $N$ bordered-continuity, and one gauge equation.
Multiplying the bordered pressure block by the area weights proves
$\Delta t_n\lambda_p|\Omega|=0$ for the certified trace and integrated assembly. No
row is dropped, no mean is subtracted, and no cellwise $\Delta V_C/\Delta t_n$ is formed
inside the pressure solve. This is **EXACT PROJECT ALGEBRA** conditional on the stored
and shared-object certificates; materialized-row roundoff and residual closure remain
numerical evidence to verify.

### 5.2 Phase closure and inventories

Because $q_0^{n+1}:=b^{n+1}-q_1^{n+1}$, the endpoint identity
$q_0+q_1=b$ holds by construction up to the arithmetic of one subtraction. Summing the
Phase 1 balance gives

$$
\mathcal I_h(q_1^{n+1})-\mathcal I_h(q_1^n)
=\Delta t_n\mathcal I_h(S_1^m).
$$

Subtracting that balance from gap continuity and using $S_0=-S_1$ gives the Phase 0
inventory. With no sources, both are invariant. These conclusions do not require a
pointwise maximum principle. They are **PROJECT-ORIGINAL** demonstrations using the
paired flux cancellation.

### 5.3 Pigment carrier consistency

Each pigment amount $a_{ik}$ is updated in conservative form with one complete face
flux $H_{ik}$ on a fixed admitted active carrier set. Persistent-zero carrier cells have
$q_i=a_{ik}=0$, zero source and incident carrier/pigment flux, and an eliminated hard
zero row. Active carriers remain above a calibrated positive floor at both endpoints;
support transitions, near-zero/negative carriers, unsupported amounts, and absent-
carrier injection reject before quotient or matrix assembly. Summing the active
balances therefore changes pigment only by the declared active-cell source. A pigment
scheme that omits the carrier's phase-diffusive flux still fails carrier consistency.
This is a **PROJECT-ORIGINAL** bounded rule; conservative support-changing transport
remains unresolved.

### 5.4 Fixed-gap energy

For fixed $b$, zero sources, and no external body-force power, the closed quartic
divided difference $\mathcal D_W$, midpoint quadratic-gradient derivative, summation by
parts, identical face interpolation, Darcy relation, and
$j=-\beta G_h\overline\mu^{\rm fg}$ give

$$
E_h^{n+1}-E_h^n
=-\Delta t_n\left(
\|F^m\|_{K^{-1},F}^2
+\|G_h\overline\mu^{\rm fg}\|_{\beta,F}^2
\right)\le0.
$$

The bulk and gradient chain steps are exact polynomial/quadratic identities over the
reals; no line quadrature is used in this branch. Floating roundoff and equation defects
remain measured and the monotonicity gate is sign aware. This is a **PROJECT-ORIGINAL**
finite-dimensional derivation. It reduces to the same narrow physical dissipation
structure as established fixed-domain CHHS schemes, but it is not presented as their
theorem or as a proof of nonlinear solvability.

### 5.5 Moving-gap work

For moving gap, the realized two-variable derivatives use deterministic composite
eight-node Gauss--Legendre quadrature with panel doubling and a finite failure cap. The
rational line integrals are not claimed exact. Their signed chain defect is

$$
\delta_{\rm chain}^Q
=E_h^{n+1}-E_h^n
-\langle\overline\mu^Q,\Delta q_1\rangle_C
-\langle\overline\chi_b^Q,\Delta b^n\rangle_C.
$$

Using both balances and the Darcy law yields the defect-inclusive reduced-model ledger:

$$
\begin{aligned}
E_h^{n+1}-E_h^n
={}&-\Delta t_n\|F^m\|_{K^{-1},F}^2
-\Delta t_n\|G_h\overline\mu^Q\|_{\beta,F}^2\\
&+\Delta t_n\langle f^m,F^m\rangle_F
+\Delta t_n\langle\overline\mu^Q,S_1^m\rangle_C\\
&+\sum_C(\overline\chi_{b,C}^Q-p_C^m)\Delta V_C^n
+\delta_{\rm chain}^Q.
\end{aligned}
$$

The direct-volume sum is the formal reduced-model moving-gap work for the step. It is
assembled from the same certified $\Delta V$ as continuity and is not top/bottom
traction or an actuator law; energy need not decrease during actuation. A power-form
report divides this completed scalar by the one common $\Delta t_n$ and never sums
cellwise gap rates. The defect-inclusive identity is exact by definition for solved
quadrature equations; it is not an exact AVF chain claim when
$\delta_{\rm chain}^Q\ne0$. Raw and defect-corrected budgets remain separate. This
construction is **PROJECT-ORIGINAL** and remains subject to targeted independent
closure verification.

Potential is fixed throughout every Schedule R step. A potential change occurs only at
a between-step control boundary with state frozen and records

$$
\Delta\mathcal W_\Phi
=\langle\rho_0b+\Delta\rho q_1,\Phi^+-\Phi^-\rangle_C.
$$

It is not folded into gap or source work. A density-matched common potential remains a
relative-transport null after this common control-energy offset is accounted for.

### 5.6 Gauge invariance and boundary power

The bordered construction retains all continuity rows and imposes
$\mathbf1^TM_Cp=0$. Exact compatibility proves $\lambda_p=0$. Adding a constant to a
diagnostic copy of $p$ leaves $G_hp$, $F$, phase transport, and pigment transport
unchanged. The authoritative per-step pressure-work change is
$-c\sum_C\Delta V_C=0$ for the certified history; a reported power divides this
completed scalar by $\Delta t_n$. Closed boundary
fluxes also eliminate all perimeter terms in summation by parts. Gauge invariance
therefore depends on the exact stored-volume/shared-face certificates, not a
compatibility tolerance or a sum of rounded cell rates. This is an **EXACT PROJECT
ALGEBRA** derivation whose floating realization remains to verify.

## 6. Time-schedule comparison and disposition

| Schedule | Fixed-gap status | Moving-gap adaptation | Shared total flux | Solve shape | Review disposition |
| --- | --- | --- | --- | --- | --- |
| C: coupled nonlinear convex split | Published analogues establish method-specific fixed-domain mass/energy results; the packet's displayed coupled form retains the cancellation | Adding $b^n,b^{n+1}$ does not supply a convexity inequality in both $(b,q_1)$ | Yes in the displayed coupled form | One nonlinear $q_1,\mu,p$ block; pigment after acceptance | Retain as the fixed-gap comparator; do not claim the moving-gap work law. |
| D: pressure-decoupled energy-law-preserving family | Han and Han--Wang establish modified laws for their fixed-domain perturbed/intermediate systems | Phase-first and pressure-corrected fluxes differ; their proofs do not cover prescribed local $b$ | No after the displayed split unless the method is recoupled | Nonlinear phase block plus pressure block; method-specific auxiliaries | Reject as the moving-gap reference. Recoupling removes the claimed decoupling benefit and requires a new derivation. |
| S: stabilized semi-implicit | The cited stabilized CH precedent is narrower; the packet exposes a capillary lag residual for full H | Can enforce exact gap continuity but does not eliminate the lag/work defect | Yes | Pressure block then linear mixed phase block; pigment after acceptance | Retain only as a future cost hypothesis measured against R; no energy guarantee. |
| R: monolithic AVF discrete gradient | Exact project fixed-gap decay for a converged step using the analytic quartic derivative | Uses quadrature joint derivatives, an explicit signed chain defect, and the same midpoint $F$ in both balances | Yes, identically | One square nonlinear $(q_1,\overline\mu^Q,p,\lambda_p)$ block; fixed-support pigment after atomic phase acceptance | Retain as the reference correctness schedule; targeted HDA-003 closure verification remains pending. |

The algebra shows why a projection or fractional-step label is insufficient. If phase
transport uses $F_A$ and continuity/pressure uses $F_D$, the uncancelled power is

$$
\langle G_h\mu_A,\widehat\phi_AF_A\rangle_F
-\langle F_D,\widehat\phi_DG_h\mu_D\rangle_F,
$$

which is not generally zero. Schedule R removes the mismatch by identity, not by an
assumption about solver ordering.

The specification does not prove that the nonlinear R block has a solution for every
admitted input or that an economical nonlinear algorithm exists. Those remain numerical
research questions. Review C found them bounded empirical risks, but this correction
task does not independently verify closure or authorize planning a realization.

## 7. Demonstration coverage

| Mandatory demonstration | Where audited | Finding |
| --- | --- | --- |
| Global gap-volume compatibility | [Invariant 1](h-discrete-invariants-and-gates.md#1-global-gap-volume-compatibility) | Certified stored increments and the actual shared-face integrated assembly carry separate exact certificates; balancing is provenance-visible and re-admitted. |
| Exact moving-gap continuity | [Invariant 2](h-discrete-invariants-and-gates.md#2-exact-local-moving-gap-continuity) | One accepted $F$, one time-integrated value per face, a zero bordered multiplier, and a normalized volume-unit cell residual are required. |
| $q_0+q_1=b$ | [Invariant 3](h-discrete-invariants-and-gates.md#3-summed-phase-closure-by-construction) | By construction at accepted endpoints; roundoff defect reported. |
| Per-phase inventory | [Invariant 4](h-discrete-invariants-and-gates.md#4-per-phase-inventory-and-conservative-exchange) | Exact face cancellation; no-source and source-corrected ledgers supplied. |
| Conservative exchange | [Invariant 4](h-discrete-invariants-and-gates.md#4-per-phase-inventory-and-conservative-exchange) | Cellwise $S_0=-S_1$ plus source work ledger. |
| Pigment inventory/carrier | [Invariant 6](h-discrete-invariants-and-gates.md#6-pigment-inventory-and-carrier-consistency) | Complete carrier flux on a fixed active set is mandatory; invalid/support-changing cells reject before assembly. |
| Zero perimeter contribution | [Invariant 7](h-discrete-invariants-and-gates.md#7-zero-boundary-contribution) | Exact for the declared zero-normal boundary arrays. |
| Pressure solvability/gauge | [Invariant 8](h-discrete-invariants-and-gates.md#8-pressure-solvability-and-gauge-invariance) | The bordered $3N+1$ system retains all rows; exact certificate implies $\lambda_p=0$ and gauge-independent work. |
| Fixed-gap free-energy decay | [Invariant 9](h-discrete-invariants-and-gates.md#9-fixed-gap-energy-decay) | Exact project algebra uses the analytic quartic derivative; floating monotonicity is sign-gated. |
| Moving-gap work residual | [Invariant 10](h-discrete-invariants-and-gates.md#10-moving-gap-energywork-residual) | Raw and defect-corrected budgets plus signed quadrature defect are separate; no monotonicity or exact-chain claim. |
| Fixed-gap narrower reduction | [Invariant 11](h-discrete-invariants-and-gates.md#11-fixed-gap-reduction) | Removes gap work and compatibility forcing and returns the narrower CHHS structure. |
| Independent consistency/order | [Invariant 17](h-discrete-invariants-and-gates.md#17-independent-manufactured-solution-gate) | Analytic nonconstant moving-gap fields and independently derived source/force data test phase, pressure, flux, chemical, and continuity error. |

The 19 required tests are instantiated in the [reference test
specification](h-reference-test-specification.md). Test 18 supplies a continuum
manufactured oracle independent of the candidate stencils; it complements rather than
replaces exact discrete-identity tests. Test grids and time steps are reproducible
fixture coordinates, not measured accuracy, performance, or minimum-resolution claims.
Test 19 independently reproduces the non-power-of-two-$\Delta t$ rate-rounding defect
and verifies that the stored-volume/shared-face integrated assembly does not alter the
physical trace to repair it.

Thresholds deliberately remain procedure-defined rather than numeric. Arithmetic,
nonlinear algorithm, and a possible double-precision CPU oracle have not been selected.
Any future plan would have to calibrate solve and quadrature thresholds by independent
tolerance tightening, separate solver/quadrature error from discretization change,
freeze the resulting gate version, and then evaluate untouched traces. A desired visual
outcome cannot set a tolerance.

## 8. Remaining unresolved questions and blockers

The following issues remain **UNRESOLVED** empirical risks after the bounded
specification corrections. Review C did not classify them as mathematical blockers,
but independent correction closure has not yet confirmed that disposition:

- existence, uniqueness, and practical convergence of the nonlinear schedule R solve
  for the admitted gap/parameter envelope;
- whether deterministic panel-doubled moving-gap quadrature can keep its explicitly
  reported chain defect below the registered gate throughout the admitted regime;
- a pointwise phase or pigment bound proof; violations remain reportable failures, and
  no limiter is authorized;
- conditioning above the fixed-support pigment floor and the absence of a conservative
  support-changing pigment method;
- evidence-based gap amplitude, slope, rate, and coefficient-contrast limits inside the
  continuum audit's shallow/slow regime;
- calibrated residual, conservation, work, and refinement thresholds after arithmetic
  and an oracle strategy are chosen;
- actual convergence order, minimum-resolved-droplet behavior, parasitic flux level,
  and whether the low-resolution backend resolves any desired morphology; and
- GPU feasibility of global variable-coefficient and nonlinear solves on the one
  eventually named target, without selecting storage formats or forecasting speed.

These are possible future experiments or specialist questions, not holes filled by
assertion. This correction task does not authorize those experiments. Any later
authorized realization must stop or report “not resolved” when a gate fails and cannot
compensate with clipping, undocumented force laws, visual tuning, or a switch to
Candidate M.

Physical questions already outside the continuum closure also remain outside the
discrete result: top/bottom wetting, transverse curvature, hysteresis, vertical motion,
plate structure, actuator dynamics, and inertial swirl/overshoot. Failing a reference
test must first be classified as input regime, algebra/implementation, solver,
resolution, continuum physics, optics, controls, or artistic direction.

## 9. Questions for specialist criticism

1. Does the finite-dimensional $E_h(b,q_1)$ and its quadrature derivative remain
   adequately conditioned on the declared $b\ge b_{\min}$ and coefficient domain, or
   is a stronger empirical admission guard required?
2. Does the fixed-panel square residual plus deterministic panel-doubling/re-solve
   sequence expose the moving-gap chain defect without introducing a discontinuous or
   circular nonlinear target?
3. Are harmonic $K_f$ and $\beta_f$ with arithmetic $b^m,\phi^m$ the best reference
   transmissibilities for discontinuous viscosity/mobility, or should an alternative be
   tested as a separately named method while retaining symmetry and positivity?
4. Is the fixed-support pigment rejection boundary adequate for a first research slice,
   and what separately reviewed conservative method would be required before carrier
   support may change?
5. Which nonlinear globalization and bordered-block preconditioning strategies can
   preserve all $3N+1$ residual components without hiding $\lambda_p$ or compatibility
   error?
6. Is Test 18's independently generated continuum oracle sufficient to separate
   sign/index/time-level defects from solver, quadrature, spatial, and temporal error?
7. Which nondimensional admission limits on gap amplitude, slope, and rate follow from
   the continuum asymptotics, and which must remain empirical failure boundaries?

## 10. Readiness basis

The bounded corrections now specify the state, certified trace, square bordered
residual, fixed-gap discrete derivative, moving-gap chain-defect accounting,
fixed-potential ordering, zero/invalid-carrier failure boundary, and independent
manufactured fixture. The
[correction record](h-discrete-audit-correction-record.md) maps each change back to
Review C.

Review D independently closed five corrections. This document does not verify that the
integrated-volume edit closes its remaining HDA-003 finding. No disposable
implementation plan, CPU/GPU realization, arithmetic choice, visual evaluation,
performance forecast, H/M comparison, or production-solver ADR is authorized until a
targeted independent review accepts this correction.

## Conclusion

**HDA-003 corrected in integrated volume units; targeted closure verification pending.**
