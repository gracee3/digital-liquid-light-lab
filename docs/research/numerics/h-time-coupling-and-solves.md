# Candidate H Time Coupling and Solves

Status: **reference numerical design for specialist criticism; implementation and
production selection remain unauthorized**

Read with [state and operators](h-discrete-state-and-operators.md),
[invariants and gates](h-discrete-invariants-and-gates.md), and the
[reference tests](h-reference-test-specification.md). The continuum authority remains
the [Candidate H specification](../mathematics/candidate-h-continuum-spec.md); this
document does not add momentum, wall energy, plate traction, or another physical law.

## 1. Decision boundary and notation

This document compares four schedules:

1. a coupled nonlinear convex-splitting schedule in the established fixed-gap family;
2. a pressure-decoupled, energy-law-preserving fixed-gap CH--Darcy/CHHS family;
3. a linear stabilized semi-implicit project schedule; and
4. a monolithic average-vector-field (AVF) discrete-gradient schedule that supplies the
   reference moving-gap conservation/work algebra.

Only schedule 4 is selected as the **reference correctness schedule for disposable H
implementation planning**. That selection is not a production-solver decision and does
not require the eventual prototype to use one particular nonlinear algorithm. A proposed
implementation schedule may differ only after it reproduces the reference invariants and
work residuals on the declared gates.

For one step $t^n\to t^{n+1}$, write

$$
\delta_tz=\frac{z^{n+1}-z^n}{\Delta t_n},
\qquad
z^m=\frac{z^{n+1}+z^n}{2}.
$$

Prescribed forcing and sources use the exact interval averages supplied by the trace,
denoted $f^m$, $S_1^m$, and $R_{ik}^m$. A point sample at $t^{n+1/2}$ is equivalent only
when the trace definition makes it so. The gap uses both admitted endpoint arrays; its
rate is $\delta_tb$, never a separately sampled derivative.

For all schedules, a superscript on a face coefficient identifies the cell state from
which the [declared interpolation](h-discrete-state-and-operators.md#5-interpolation-and-coefficient-rules)
is formed. For the reference schedule,

$$
b^m=\tfrac12(b^n+b^{n+1}),\qquad
\phi^m=\tfrac12(\phi^n+\phi^{n+1}),
$$

$$
K_C^m=\frac{(b_C^m)^3}{12\eta(\phi_C^m)},
\qquad
\beta_C^m=b_C^mM(\phi_C^m),
\qquad
\widehat\phi_f^m=(I_h\phi^m)_f.
$$

$K_f^m$ and $\beta_f^m$ are the positive harmonic face values. Other positive symmetric
centering could preserve the sign argument, but it would be a separately identified
method and sensitivity axis.

Every nonlinear or linear solve is accepted only when all applicable normalized block
residuals pass, the pressure gauge passes, no coefficient or state is nonfinite, and no
iteration limit is exhausted. Reaching a maximum iteration count is failure, never
convergence by fiat.

## 2. Non-negotiable coupling identities

The interval has exactly one total face flux $F^{n+1/2}$. The same stored value must
appear in

$$
\delta_tb+D_hF^{n+1/2}=0
$$

and

$$
\delta_tq_1+D_h\left(\widehat\phi_fF^{n+1/2}+j^{n+1/2}\right)=S_1^m.
$$

The same $\widehat\phi_f$ must multiply $F$ in the phase equation and $G_h\mu$ in
Darcy's capillary term. Otherwise the two coupling powers do not cancel:

$$
\langle G_h\mu,\widehat\phi_fF\rangle_F
-\langle F,\widehat\phi_fG_h\mu\rangle_F=0.
$$

These equalities are stricter than “use the same velocity field” in prose. They require
the same face array, orientation, interpolation, coefficient time level, and accepted
nonlinear iterate. A predictor flux and its pressure-corrected flux are different fluxes.

## 3. Schedule R — monolithic moving-gap discrete gradient

### 3.1 Equations and exact time levels

First admit $b^{n+1}$ and its compatibility. Then solve simultaneously for
$q_1^{n+1}$, the mean-zero $p^m$, and the mixed chemical-potential state represented by
$\overline\mu^{m}$. Define the AVF derivatives
$\overline\mu^m,\overline\chi_b^m$ exactly as in the state document. The interval
equations are

$$
\boxed{\delta_tb+D_hF^m=0,}
$$

$$
\boxed{
F_f^m=-K_f^m\left[
(G_hp^m)_f+\widehat\phi_f^m(G_h\overline\mu^m)_f-f_f^m
\right],
}
$$

$$
j_f^m=-\beta_f^m(G_h\overline\mu^m)_f,
$$

$$
\boxed{
\delta_tq_1+D_h\left(\widehat\phi_f^mF_f^m+j_f^m\right)=S_1^m,
}
$$

$$
\langle1,p^m\rangle_C=0.
$$

Here $\phi^{n+1}=q_1^{n+1}/b^{n+1}$, so $K^m$, $\beta^m$, and
$\widehat\phi^m$ depend on the new unknown. The equations are therefore one nonlinear
block even before the quartic free energy is considered.

The phase fluxes are

$$
(F_1)_f^m=\widehat\phi_f^mF_f^m+j_f^m,
\qquad
(F_0)_f^m=F_f^m-(F_1)_f^m.
$$

After that block converges, derive $q_0^{n+1}=b^{n+1}-q_1^{n+1}$ and solve each
pigment balance with the already accepted carrier flux:

$$
\delta_ta_{ik}+D_hH_{ik}^m=R_{ik}^m,
$$

$$
H_{ik,f}^m=(c_{ik}^{m})_f^{\rm up}(F_i)_f^m
-\lambda_{ik,f}^m(G_hc_{ik}^m)_f,
$$

$$
c_{ik,C}^m=\tfrac12(c_{ik,C}^{n+1}+c_{ik,C}^n),
\qquad
\lambda_{ik,C}^m=\tfrac12(q_{i,C}^{n+1}+q_{i,C}^n)D_{ik}.
$$

The upwind donor is selected by the sign of the *accepted* $(F_i)_f^m$ and uses the
donor cell's midpoint concentration. Once $q_i^{n+1}$ and $F_i^m$ are fixed, this is one
linear conservative advection--diffusion system per pigment species, though a particular
linear algorithm is not selected here.

### 3.2 Dependency graph and solve count

```text
prescribed b^n,b^(n+1), traces
          |
          v
gap admission and compatibility
          |
          v
one nonlinear block: q1^(n+1) <-> AVF mu <-> p^m <-> F^m
          |
          +--> derive q0, phi, F0, F1, energy/work diagnostics
          |
          v
one linear conservative scalar solve per supported pigment
          |
          v
bound/support checks; accept all state or commit none
```

The physical block has three cell-scalar fields when the fourth-order phase operator is
written in mixed form: $q_1$, $\overline\mu$, and $p$. It is **one nonlinear coupled
solve**, not three sequential physical solves. A linearization exposes one variable-
coefficient pressure elliptic block and two second-order CH blocks per outer iteration;
that observation bounds algebraic structure but does not select Newton, Picard,
multigrid, Krylov, a preconditioner, or an iteration count.

### 3.3 Mass and energy/work statement

Using the AVF chain rule, phase equation, Darcy equation, and summation by parts gives

$$
\begin{aligned}
\frac{E_h^{n+1}-E_h^n}{\Delta t_n}
&+\|F^m\|_{K^{-1},F}^2
+\|G_h\overline\mu^m\|_{\beta,F}^2\\
&=\langle f^m,F^m\rangle_F
+\langle\overline\chi_b^m-p^m,\delta_tb\rangle_C
+\langle\overline\mu^m,S_1^m\rangle_C.
\end{aligned}
$$

This is **PROJECT-ORIGINAL** for the local moving-gap discrete model. It is an exact
algebraic identity only for exact discrete derivatives and solved equations. Computed
runs report the chain, nonlinear, pressure, and work-budget residuals separately.

At fixed gap, $f=0$, and $S_1=0$,

$$
E_h^{n+1}-E_h^n
=-\Delta t_n\left(
\|F^m\|_{K^{-1},F}^2
+\|G_h\overline\mu^m\|_{\beta,F}^2
\right)\le0.
$$

During moving-gap actuation no monotonic-energy claim is made: the signed formal work
$\langle\overline\chi_b^m-p^m,\delta_tb\rangle_C$ may supply or remove reduced-model
energy. It is not physical plate or actuator power.

### 3.4 Established and unestablished claims

- **DIRECTLY ADOPTED, fixed gap only:** AVF methods can reproduce energy conservation or
  dissipation for several fixed-domain semidiscrete PDEs, including Cahn--Hilliard
  ([Celledoni et al.](https://doi.org/10.1016/j.jcp.2012.06.022)).
- **PROJECT-ORIGINAL:** the coupled face-flux cancellation, local-gap AVF derivatives,
  pressure work, and shared-flux identity above.
- **UNRESOLVED:** existence and uniqueness of the nonlinear step, convergence order for
  local $b$, practical conditioning, and whether a cheaper factorization can retain the
  same identities.

The schedule is selected because it states a falsifiable reference identity, not because
its nonlinear solve is presumed cheap.

## 4. Schedule C — coupled nonlinear convex splitting

### 4.1 Established fixed-gap form

For $W(\phi)=\phi^2(1-\phi)^2$, use the global convex split

$$
W=W_c-W_e,
\qquad
W_c(\phi)=W(\phi)+\tfrac12\phi^2,
\qquad
W_e(\phi)=\tfrac12\phi^2.
$$

Indeed,

$$
W_c''(\phi)=12(\phi-\tfrac12)^2\ge0,
\qquad W_e''(\phi)=1.
$$

At fixed $b=B$, one first-order coupled schedule is

$$
F_f^{n+1}=-K_f^n\left[
G_hp^{n+1}+\widehat\phi_f^nG_h\mu^{n+1}-f_f^{n+1}
\right],
$$

$$
D_hF^{n+1}=0,
$$

$$
\delta_tq_1+D_h\left(
\widehat\phi_f^nF_f^{n+1}-\beta_f^nG_h\mu^{n+1}
\right)=S_1^{n+1},
$$

$$
\mu_C^{n+1}=C_\Gamma\left[
\frac{W_c'(\phi_C^{n+1})-W_e'(\phi_C^n)}\ell
-\ell L_h\phi_C^{n+1}
\right]+\Delta\rho\Phi_C.
$$

The same $\widehat\phi^n$ is used in both coupled terms. With zero force and source,
the convexity inequality and summation by parts give a fixed-gap energy inequality plus
nonnegative temporal-increment terms. The unknowns remain coupled and nonlinear through
$W_c'$.

Feng and Wise establish mass conservation, unconditional energy stability, and unique
solvability for their implicit-Euler, convex-splitting, mixed finite-element
Darcy--Cahn--Hilliard method on a fixed domain
([DOI](https://doi.org/10.1137/110827119),
[author manuscript](https://arxiv.org/abs/1105.1148)). Wise gives a fixed-gap finite-
difference/nonlinear-multigrid construction
([DOI](https://doi.org/10.1007/s10915-010-9363-4)), and Chen et al. analyze a
second-order nonlinear finite-difference CHHS scheme
([DOI](https://doi.org/10.3934/dcdsb.2018090)). Those proofs belong to their variables,
spaces, fixed geometry, and energy definitions; the displayed finite-volume schedule is
an **ADAPTED** comparison, not a restatement of their theorems.

### 4.2 Moving-gap adaptation and loss of proof

A tempting adaptation replaces $B\phi$ with $q_1=b\phi$, imposes
$\delta_tb+D_hF=0$, and evaluates the $b$-weighted chemical operator at $n+1$.
That retains exact inventories if the shared flux is kept, but the standard convex-
splitting inequality does not account for simultaneous changes of $q_1$ and $b$:

$$
E_h(b^{n+1},q_1^{n+1})-E_h(b^n,q_1^n)
$$

contains the changing cell and face gap weights and $\phi=q_1/b$. In particular, the
gradient term's joint dependence on $b$ and $G_h(q_1/b)$ is not covered by the cited
fixed-gap convexity proof. Defining a secant $\chi_b$ that closes this difference turns
the method into a discrete-gradient construction like schedule R.

Therefore after local-gap adaptation:

- exact gap/phase conservation can survive;
- pressure compatibility can survive;
- the cited unconditional fixed-gap energy proof **ceases to be established**;
- moving-gap work must be measured with an explicit geometric chain residual; and
- no monotonic-energy claim is permitted during actuation.

### 4.3 Solve structure and disposition

This is one nonlinear mixed block in $q_1,\mu,p$, with one pressure-like and two CH
second-order blocks in each linearization, followed by pigment solves. It avoids the AVF
line integral but does not solve the local-gap chain rule. It remains the fixed-gap
comparison and a possible nonlinear preconditioner model; it is **not selected as the
moving-gap reference schedule**.

## 5. Schedule D — pressure-decoupled energy-law-preserving families

### 5.1 What the primary papers establish

Han's fixed-gap CHHS method treats the convex-split CH step separately from a pressure
update, uses an intermediate capillary velocity and pressure stabilization, and proves a
modified unconditional energy law for its fully discrete finite-element scheme with
variable viscosity and mobility
([DOI](https://doi.org/10.1007/s10915-015-0055-y),
[author manuscript](https://arxiv.org/abs/1410.8846)). The pressure update is a
constant-coefficient Poisson solve because the method approximates a perturbed/pseudo-
compressible Darcy constraint.

Han and Wang analyze two fixed-domain Cahn--Hilliard--Darcy schedules
([DOI](https://doi.org/10.1002/num.22036)). Their first uses old velocity in phase
transport and has a time-step condition; their second uses an intermediate velocity and
has an unconditional discrete energy law. That CHD model retains a time derivative in
the Darcy velocity, so its kinetic-like difference supplies an energy term absent from
quasisteady Candidate H.

These are important fixed-geometry results. Neither paper has prescribed local
$b(x,y,t)$, $q_1=b\phi$, exact $D_hF=-\delta_tb$, the project's pressure work, or the
project's no-independent-momentum closure.

### 5.2 Phase-first adaptation

A literal phase-first project schedule would be

$$
\delta_tq_1+D_h\left(
\widehat\phi_f^nF_f^n-\beta_f^nG_h\mu^{n+1}
\right)=S_1^{n+1},
$$

followed by

$$
F_f^{n+1}=-K_f^{n+1}\left(
G_hp^{n+1}+\widehat\phi_f^{n+1}G_h\mu^{n+1}-f_f^{n+1}
\right),
$$

$$
\delta_tb+D_hF^{n+1}=0.
$$

It needs one nonlinear two-scalar CH solve, then one variable-coefficient pressure solve.
It conserves the global $q_1$ inventory because both phase fluxes are closed, but the
interval phase flux uses $F^n$ while moving-gap continuity uses $F^{n+1}$. For uniform
$\phi_*$,

$$
q_1^{n+1}-\phi_*b^{n+1}
=-\Delta t\,\phi_*D_h(F^n-F^{n+1}),
$$

so uniform composition is not preserved unless the two fluxes happen to agree. This
violates the required shared-flux semantics.

### 5.3 Capillary predictor and pressure corrector

An operator split might instead form

$$
\widetilde F=-K^n(\widehat\phi^nG_h\mu^{n+1}-f^m),
$$

use $\widetilde F$ in the phase equation, then correct

$$
F=\widetilde F-K^nG_hp
$$

so $\delta_tb+D_hF=0$. The pressure correction changes the total material flux. Unless
$D_h(\widehat\phi^nK^nG_hp)=0$, the phase amount transported by $\widetilde F$ is not
the amount transported by $F$. Adding that missing conservative correction after the
pressure solve either introduces another phase substep with a new energy term or
iterates back to the coupled equations.

At fixed gap, Han's modified pressure energy can control the split for his perturbed
constraint. Under locally moving $b$, the pressure correction also does the formal work
$-\langle p,\delta_tb\rangle_C$ and has no published companion gap conjugate. The fixed-
gap proof therefore does not transfer.

### 5.4 Solve structure and disposition

The attractive count is one nonlinear mixed CH solve (two scalar fields) plus one scalar
pressure Poisson/variable-coefficient solve, sequentially, then one solve per pigment.
Auxiliary-variable variants can make the phase step linear but introduce modified energy
and auxiliary state. For local $b^3/\eta$ and an exact prescribed divergence, a constant-
coefficient pressure update is not algebraically the same pressure problem.

The family is **retained as a fixed-gap literature comparator and rejected as the
moving-gap reference schedule**. A future decoupled adaptation must prove that its one
accepted interval flux appears in both balances and derive every pressure-correction and
gap-work term; fixed-gap “unconditional stability” is not enough.

## 6. Schedule S — linear stabilized semi-implicit shared flux

### 6.1 Exact proposed ordering

This project comparison deliberately preserves the one-flux continuity semantics while
lagging capillary coupling. From the accepted state at $n$:

1. build $K^n,\beta^n,\widehat\phi^n$, and $\mu^n$;
2. solve the compatible pressure problem
   $$
   F_f^\star=-K_f^n\left[
   G_hp^\star+\widehat\phi_f^nG_h\mu^n-f_f^m
   \right],
   \qquad
   \delta_tb+D_hF^\star=0;
   $$
3. solve the linear mixed phase system
   $$
   \delta_tq_1+D_h\left(
   \widehat\phi_f^nF_f^\star-\beta_f^nG_h\mu^{n+1}
   \right)=S_1^m,
   $$
   $$
   \mu_C^{n+1}=C_\Gamma\left[
   \frac{W'(\phi_C^n)+A_s(\phi_C^{n+1}-\phi_C^n)}\ell
   -\frac\ell{b_C^{n+1}}D_h\left((I_hb^{n+1})G_h\phi^{n+1}\right)_C
   \right]+\Delta\rho\Phi_C,
   $$
   with $q_1^{n+1}=b^{n+1}\phi^{n+1}$; and
4. use $F^\star$ and the accepted phase-diffusive flux to update pigments.

$A_s\ge0$ is a declared numerical stabilization parameter, not physical mobility or
surface tension. The schedule requires one variable-coefficient pressure solve followed
by one linear two-scalar mixed CH solve, then one linear solve per pigment. Depending on
the eventual algebraic factorization, the mixed CH block may require two scalar elliptic
subsolves; no factorization is selected here.

This order uses **exactly the same** $F^\star$ in moving-gap continuity and phase
advection. It therefore preserves inventories and the uniform-fraction moving-gap
identity. It does not use the same chemical potential in Darcy power and phase power.

### 6.2 Guarantee boundary

Stabilized semi-implicit Cahn--Hilliard schemes can have fixed-domain energy guarantees
for specified discretizations and sufficiently characterized stabilization; those
conditions are not a universal constant
([Li, Qiao, and Tang](https://doi.org/10.1137/140993193),
[author manuscript](https://arxiv.org/abs/1410.7541)). That result is for a periodic
Fourier-spectral Cahn--Hilliard equation without Darcy coupling or moving gap.

For the displayed H schedule, the attempted energy cancellation leaves at least

$$
R_{\rm lag}
=\left\langle
\widehat\phi^nF^\star,
G_h(\mu^{n+1}-\mu^n)
\right\rangle_F,
$$

plus the discrete geometric-chain and explicit-coefficient defects. $R_{\rm lag}$ has no
fixed sign and is not controlled merely by choosing $A_s$ for the bulk potential.
Consequently:

- exact gap continuity, phase inventory, summed closure, and pigment inventory can hold;
- fixed-gap free-energy decay for the **full H coupling is not established**;
- moving-gap energy is a measured residual, not a law;
- $A_s$ must be swept and recorded as a numerical parameter; and
- an observed nonincreasing energy sequence is evidence for that run only, not a proof.

Pressure/phase corrector iteration can reduce $R_{\rm lag}$. Once iterated until the same
new $\mu$, coefficients, and $F$ satisfy both blocks, the schedule has become a block
iteration for the monolithic equations rather than a genuinely one-pass decoupling.

### 6.3 Disposition

This is the preferred **cost-reduction hypothesis for later planning**, not the reference
correctness method. It may be considered for a disposable implementation only alongside
schedule R or a future double-precision CPU oracle and only if the fixed-gap energy and
moving-gap work gates pass under tolerance, time-step, stabilization, and grid sweeps.
No speed or GPU performance claim is made.

## 7. Algebraic shared-flux comparison

Let a schedule use $F_b$ in gap continuity and $F_q$ in phase advection. With no source
and $j=0$, the closure defect for $q_0=b-q_1$ is

$$
\delta_t(q_0+q_1-b)=0
$$

by construction, but the *claimed Phase 0 conservative flux* obeys

$$
\delta_tq_0+D_h\bigl((1-\widehat\phi)F_b-j\bigr)
=D_h\bigl(\widehat\phi(F_q-F_b)\bigr)
$$

when the Phase 1 equation used $F_q$. Thus deriving $q_0$ hides, but does not repair, a
two-flux physical inconsistency. The right side vanishes algebraically only when the
stored interval flux is shared or when a special field happens to make its divergence
zero.

Similarly, if Darcy uses $(\widehat\phi_D,\mu_D,F_D)$ and phase advection uses
$(\widehat\phi_q,\mu_q,F_q)$, the uncancelled capillary power is

$$
R_{\rm coupling}
=\langle G_h\mu_q,\widehat\phi_qF_q\rangle_F
-\langle F_D,\widehat\phi_DG_h\mu_D\rangle_F.
$$

No projection or fractional-step name makes this zero. Schedule R sets every factor
identically; schedule C does so only in its coupled form; schedule D does not after a
pressure correction; schedule S shares $F$ but leaves a chemical-potential lag defect.

## 8. Comparison matrix

| Property | Coupled convex split C | Decoupled D | Stabilized S | Reference AVF R |
| --- | --- | --- | --- | --- |
| Published fixed-gap analogue | Feng--Wise/Wise/Chen et al.; mass and energy law for their schemes | Han and Han--Wang; modified energy laws for their fixed-domain schemes | stabilized CH alone under method-specific assumptions | AVF dissipation for several fixed-domain semidiscretizations |
| Project fixed-gap shared flux | yes | no after phase-first/pressure correction unless recoupled | yes | yes |
| Project fixed-gap full-H energy statement | derivable for the displayed coupled first-order split | not transferred from cited perturbed/intermediate schemes | not established because of $R_{\rm lag}$ | exact algebraic decay for a converged step |
| Local moving-gap compatibility | can impose exactly | pressure solve can impose it, but on a different flux | exact | exact |
| Local moving-gap work | missing geometric convexity proof | missing shared-flux and pressure-correction work | measured residual only | exact reference identity plus computed residuals |
| Physical block solves per step | one nonlinear $q_1,\mu,p$ block | one nonlinear two-field CH block, then one pressure block | one pressure block, then one linear two-field CH block | one nonlinear $q_1,\mu,p$ block |
| Pigment | one linear scalar system per species after phase | same, but carrier flux ambiguity must first be resolved | one per species | one per species |
| Nonlinear solve | yes | CH step normally yes in convex-split version | no in displayed version | yes |
| Global reductions/elliptic work | yes | yes | yes | yes, including AVF/work checks |
| Moving-gap disposition | not selected | rejected | exploratory cost-reduction hypothesis | **selected reference correctness schedule** |

“Unconditional energy stability” in the first row is never transported across columns,
geometries, energy definitions, auxiliary variables, or pressure constraints.

## 9. Residuals, convergence, and failure semantics

All equations are nondimensionalized with the run's declared $L,B,U,T_r=L/U$, flux
$F_r=BU$, gap-rate $B/T_r$, and positive pressure/chemical scale $P_r$. Residual norms
are taken only after nondimensionalization. For a block equation $\mathcal R(z)=0$,
report

$$
\widehat r_{\mathcal R}
=\frac{\|\mathcal R(z)\|}
{\|\mathcal T_{\rm left}\|+\|\mathcal T_{\rm right}\|+r_{\rm ref}},
$$

where the denominator contains the norms of the equation's assembled terms and one
positive physical reference-scale norm $r_{\rm ref}$. This denominator is fixed before
the run and does not contain machine epsilon or the requested tolerance.

At minimum, retain separate normalized histories for:

- moving-gap continuity;
- Phase 1 balance;
- chemical-potential/discrete-gradient relation;
- Darcy constitutive balance;
- pressure gauge and compatibility;
- each pigment equation;
- AVF chain defect;
- total energy/work budget; and
- each native linear and nonlinear algebraic residual.

The stopping rule is a logical **and** across all active physical blocks, not only a
preconditioned algebraic residual. A planned implementation must predeclare:

- norm and nondimensional scale per block;
- absolute physical floor and relative target;
- maximum nonlinear and linear iterations;
- stagnation window and required decrease;
- line-search or damping policy;
- retry/time-step-reduction policy, including its finite maximum; and
- which complete previous state is restored after failure.

No universal tolerance is assigned before arithmetic precision and an oracle/convergence
study exist. Thresholds are set by tightening the solve until physical diagnostics reach
a plateau well below the discretization changes observed under $\Delta t$ and grid
refinement, then preregistering a stricter value for evaluation runs. A threshold chosen
after seeing the desired morphology is invalid.

Any nonfinite value, nonpositive required coefficient, incompatible pressure right side,
iteration-limit exhaustion, stagnation, failed work residual, or rejected bound/support
state aborts the whole step. Pigment is not committed if the phase block fails, and no
partial new state is presented to rendering.

## 10. Determinism requirements

Shared traces and refinement studies require:

- fixed cell/face orientation and traversal order;
- analytic or documented deterministic cell averaging of initial data;
- interval-averaged traces evaluated by a specified deterministic rule;
- deterministic upwind zero-flux tie handling;
- deterministic reduction trees for inventories, gauges, residuals, and energy;
- fixed solver initial guesses, iteration order, iteration limits, and retry policy;
- no convergence decision based on nondeterministic reduction order;
- a recorded seed and generator if any stochastic fixture is later added; and
- conservative restriction by area averaging when comparing grids.

Bitwise repeatability is required for the same executable, inputs, arithmetic mode, and
named device/software stack if the eventual method and backend support it. Cross-device
or cross-precision comparisons use the preregistered normalized diagnostics and may not
be called bitwise deterministic. Every deviation is recorded rather than hidden behind a
reseed or reordered reduction.

## 11. GPU-mapping risks without a storage decision

The reference Cartesian cell/face topology offers regular local operator application,
but all schedules retain global elliptic communication and convergence reductions.
Specific risks are:

- the pressure nullspace and mean-zero reductions;
- variable $b^3/\eta$ and $bM$ coefficient contrast;
- the mixed fourth-order phase block;
- nonlinear global coupling in C and R;
- AVF line-integral evaluation and chain/work reductions in R;
- absent-carrier conditioning in pigment ratios;
- deterministic reductions and failure reporting; and
- one all-or-nothing state commit after multi-block convergence.

Schedule D's constant-coefficient pressure appeal does not survive exact local
$b^3/\eta$ transmissibility without changing the pressure equation. Schedule S reduces
nonlinear coupling but adds stabilization and lag-residual sweeps. These are planning
risks only; no texture, buffer, precision, solver library, iteration forecast, or speed
claim follows.

## 12. Schedule decision

- **Chosen:** schedule R as the moving-gap reference correctness schedule because it
  uses one total flux, a compatible pressure, and a discrete two-variable chain rule.
- **Retained for fixed-gap comparison:** schedule C, bounded to the fixed-gap energy
  guarantee its algebra supports.
- **Rejected for the moving-gap reference:** schedule D because its predictor/corrector
  fluxes or perturbed pressure constraint do not satisfy the required same-flux semantics
  without recoupling.
- **Retained only as an implementation cost hypothesis:** schedule S, because it keeps
  conservation/shared flux but has no proved full-H fixed-gap or moving-gap energy law.

A future double-precision CPU realization of schedule R may be proposed as an oracle for
the disposable backend. This packet does not implement it, select production arithmetic,
or excuse a GPU prototype from the same residual and invariant gates.
