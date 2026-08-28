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

Only schedule 4 is retained as the **reference correctness schedule pending targeted
HDA-003 closure verification**. That choice is not implementation authorization or a
production-solver decision and does not select a nonlinear algorithm. A future proposed
implementation schedule may differ only after it reproduces the reference invariants
and work residuals on the declared gates.

For one step $t^n\to t^{n+1}$, write

$$
\delta_tz=\frac{z^{n+1}-z^n}{\Delta t_n},
\qquad
z^m=\frac{z^{n+1}+z^n}{2}.
$$

Prescribed forcing and sources use the exact interval averages supplied by the trace,
denoted $f^m$, $S_1^m$, and $R_{ik}^m$. A point sample at $t^{n+1/2}$ is equivalent only
when the trace definition makes it so. The gap rate is the certified stored increment
$\delta_tb_C=\Delta V_C^n/(|C|\Delta t_n)$, never a separately sampled derivative or
a subtraction of independently rounded endpoints. It is a non-authoritative derived
quantity for admission and post-solve reporting. Schedule R continuity and pressure
assembly consume $\Delta V_C^n$ directly and never consume the cellwise rate array.

The potential policy is discrete and ordered. Starting from an accepted state at
$t^n$: (1) an optional control boundary changes $\Phi^-\to\Phi^+$ while
$b,q_i,a_{ik}$ remain fixed and records $\Delta\mathcal W_\Phi$; (2) the next gap and
source trace is compiled and admitted; (3) Schedule R holds the resulting
$\Phi^{[n]}=\Phi^+$ fixed at every nonlinear iterate and AVF node; (4) material
exchange occurs only through $S_i^m$ inside that step; and (5) pigment, if enabled, is
solved only after the phase block passes. Simultaneous or continuously varying
in-step $\Phi$ is not an alternate interpretation of this schedule.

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

The interval has exactly one total face flux $F^{n+1/2}$. Its one stored face-integrated
volume rate $\mathcal F_f=A_fF_f$ must appear in integrated continuity, while that same
$F_f$ must appear in phase transport:

$$
\boxed{
\Delta V_C^n+
\sum_{f\subset\partial C}s_{Cf}\Delta t_n\mathcal F_f^{n+1/2}=0
}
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
nonlinear iterate. The time-integrated face volume is formed once per face and shared by
both adjacent continuity rows. A predictor flux and its pressure-corrected flux are
different fluxes.

## 3. Schedule R — monolithic moving-gap discrete gradient

### 3.1 Prescribed data, independent unknowns, and derived fields

Let $N=N_xN_y$. Before the nonlinear solve, the following are prescribed and immutable:
grid operators and measures; $\Delta t_n>0$; accepted $b^n,q_1^n$; the certified
$\Delta V^n$ and once-formed $b^{n+1}$; fixed step potential $\Phi^{[n]}$; interval
averages $f^m,S_1^m$; and finite material coefficients. The compatibility certificate
$\sum_C\Delta V_C^n=0$ and every positive-gap trace gate must already pass.

The independent nonlinear unknown is

$$
\boxed{
x=\left(q_1^{n+1},\overline\mu^{Q},p^m,\lambda_p\right)
\in\mathbb R^{3N+1}.
}
$$

All $N$ pressure entries are stored. The scalar $\lambda_p$ is the bordered
compatibility multiplier, not pigment diffusivity. For a candidate $x$, derive, in this
order,

$$
q_0^{n+1}=b^{n+1}-q_1^{n+1},\qquad
\phi^{n+1}=q_1^{n+1}/b^{n+1},
$$

$$
b^m=\tfrac12(b^n+b^{n+1}),\qquad
\phi^m=\tfrac12(\phi^n+\phi^{n+1}),
$$

$$
K_C^m=\frac{(b_C^m)^3}{12\eta(\phi_C^m)},\qquad
\beta_C^m=b_C^mM(\phi_C^m),\qquad
\widehat\phi_f^m=(I_h\phi^m)_f,
$$

then the declared harmonic face $K_f^m,\beta_f^m$ and

$$
F_f^m=-K_f^m\left[(G_hp^m)_f
+\widehat\phi_f^m(G_h\overline\mu^Q)_f-f_f^m\right],
\qquad
j_f^m=-\beta_f^m(G_h\overline\mu^Q)_f.
$$

For continuity, form exactly one integrated face volume rate and one time-integrated
face volume per face,

$$
\mathcal F_f^m=A_fF_f^m,
\qquad
\Delta\mathcal V_f^m=\Delta t_n\mathcal F_f^m.
$$

The latter is stored once and scattered with opposite orientation signs to adjacent
cells. Closed-boundary values are exactly zero. No cellwise gap-rate array is derived
inside this dependency path.

Finally derive

$$
(F_1)_f^m=\widehat\phi_f^mF_f^m+j_f^m,
\qquad
(F_0)_f^m=F_f^m-(F_1)_f^m,
$$

and the quadrature gap conjugate $\overline\chi_b^Q$. Boundary values of all four
phase/total fluxes are prescribed zero. No face flux is an independent unknown in this
square representation.

### 3.2 The square Schedule R residual

Let $\mathcal Q_b$ denote the fixed-gap analytic derivative or one fixed-panel
moving-gap quadrature rule $\mathcal Q_P$ in section 3.4, as selected solely by whether
every certified $\Delta V_C^n$ is zero. The panel count $P$ is fixed throughout one
nonlinear solve, so each solve has one finite residual map. Define the $N$-cell chemical
residual

$$
\boxed{
(R_\mu)_C=\overline\mu_C^Q-
\bigl[\mathcal Q_b\mu_h(b_\theta,q_\theta;\Phi^{[n]})\bigr]_C.
}
$$

The phase and integrated bordered-continuity residuals are

$$
\boxed{
(R_q)_C=\frac{q_{1,C}^{n+1}-q_{1,C}^n}{\Delta t_n}
+\left[D_h(\widehat\phi^mF^m+j^m)\right]_C-S_{1,C}^m,
}
$$

$$
\boxed{
(R_b^V)_C
=\Delta V_C^n
+\sum_{f\subset\partial C}s_{Cf}\Delta\mathcal V_f^m
+\Delta t_n|C|\lambda_p,
}
$$

with the scalar gauge residual

$$
\boxed{R_g=\mathbf1^TM_Cp^m=\langle1,p^m\rangle_C.}
$$

The nonlinear system is exactly

$$
\boxed{\mathcal R_R(x)=(R_\mu,R_q,R_b^V,R_g)=0.}
$$

It has $N+N+N+1=3N+1$ equations for $3N+1$ unknowns. No continuity row is dropped and
the gauge is not an extra equation on $N$ pressure unknowns without an extra scalar.
Let $\mathcal B_{\Delta t_n}$ be the integrated-volume face-incidence assembly from the
state document. Writing
$\widetilde A_{K,h}^{\Delta V}=-\mathcal B_{\Delta t_n}(K_f^mG_h)$ and

$$
\widetilde r^{\Delta V}
=-\Delta V^n+\mathcal B_{\Delta t_n}\left[K_f^m
(\widehat\phi_f^mG_h\overline\mu^Q-f^m)\right]
$$

makes $(R_b^V,R_g)=0$ exactly the bordered block

$$
\begin{bmatrix}
\widetilde A_{K,h}^{\Delta V}&\Delta t_nM_C\mathbf1\\
\mathbf1^TM_C&0
\end{bmatrix}
\begin{bmatrix}p^m\\\lambda_p\end{bmatrix}
=\begin{bmatrix}\widetilde r^{\Delta V}\\0\end{bmatrix}.
$$

Multiplication by $\mathbf1^T$ gives
$\Delta t_n\lambda_p|\Omega|=\mathbf1^T\widetilde r^{\Delta V}$. The declared
assembly certificate consumes the actual stored $\Delta V$ values, then consumes every
time-integrated interior-face value once with each sign and every boundary value as
exact zero. Therefore

$$
\mathbf1^T\widetilde r^{\Delta V}
=-\sum_C\Delta V_C^n
+\sum_{f\in\mathcal F_{\rm int}}
(\Delta\mathcal V_f^m-\Delta\mathcal V_f^m)=0
$$

in that certificate ordering. Since $\Delta t_n>0$, exact compatibility forces
$\lambda_p=0$. A failed trace or assembled face-pair certificate rejects before the
first nonlinear iteration. A nonzero multiplier in a computed candidate is a
residual/failure diagnostic; it never repairs an input trace.

$R_\mu$ has units Pa, $R_q$ has units $\mathrm{m\,s^{-1}}$, $R_b^V$ has units
$\mathrm{m^3}$, $R_g$ has units $\mathrm{Pa\,m^2}$, and $\lambda_p$ has
units $\mathrm{m\,s^{-1}}$. The derived
face-definition residuals, retained independently although they add no unknowns, are

$$
R_{F,f}=F_f^m+K_f^m\left[(G_hp^m)_f
+\widehat\phi_f^m(G_h\overline\mu^Q)_f-f_f^m\right],
$$

$$
R_{j,f}=j_f^m+\beta_f^m(G_h\overline\mu^Q)_f,
$$

and the algebraic $R_{F_i}$ from the two displayed phase-flux definitions. They have
flux units $\mathrm{m^2\,s^{-1}}$. If face coefficients are materialized rather than
inlined, retain identity residuals

$$
R_{\widehat\phi,f}=\widehat\phi_f^m-(I_h\phi^m)_f,
\quad
R_{K,f}=K_f^m-\mathcal H(K_L^m,K_R^m),
\quad
R_{\beta,f}=\beta_f^m-\mathcal H(\beta_L^m,\beta_R^m).
$$

Likewise a cached $\overline\chi_b^Q$ retains its quadrature-definition identity
residual. Boundary-face residuals are the prescribed values
$F=j=F_0=F_1=0$; corners add no equation. The exact trace certificate, signed chain
defect, quadrature-refinement comparison, potential-jump ledger, and pigment residuals
are scalar/post-block predicates defined in their own sections. None is an uncounted
unknown in $\mathcal R_R$. These checks catch a materialized derived array that does not
match the square residual without changing the $3N+1$ count.

This upper block is precisely the former rate block multiplied by the one common
$\Delta t_n$ in exact algebra. The reference floating assembly nevertheless scales
each face contribution once before paired scatter and never independently evaluates
$\Delta V_C^n/\Delta t_n$. An internal preconditioner may rescale equations only if
its reported governing residual and compatibility checks remain the integrated-volume
ones and it demonstrates equivalence to this ordering.

### 3.3 Admissible coefficient domain and success predicate

The residual is evaluated only when:

- $\Delta t_n,\ell,b_{\min}$ and all declared reference scales are finite and positive;
- the certified endpoint gaps and every line value $b_\theta$ satisfy
  $b_{\theta,C}\ge b_{\min}>0$;
- $q_1^n,q_1^{n+1}$ and every AVF line value are finite;
- $\eta(\phi^m)>0$, $M(\phi^m)>0$, and the resulting cell and harmonic face
  $K^m,\beta^m$ are finite and positive;
- every quadrature-node $\phi_\theta,\mu_h,\chi_{b,h}$ is finite;
- the active face graph is connected; $\Phi^{[n]}$ is fixed; and
- the exact stored-volume and integrated face-pair assembly certificates pass before
  the first nonlinear iteration.

If a constitutive domain additionally requires $0\le\phi\le1$, that is a declared
coefficient-domain guard. The quartic energy alone is finite outside this interval, so
no undocumented bound projection is implied. A globalization method may reject trial
iterates outside the domain but may not clip them.

After nondimensionalization, the independent convergence diagnostics are

$$
\varepsilon_\mu=
\frac{\|R_\mu\|_C}
{\|\overline\mu^Q\|_C+\|\mathcal Q_b\mu_h\|_C
+P_r|\Omega|^{1/2}},
$$

$$
\varepsilon_q=
\frac{\|R_q\|_C}
{\|\delta_tq_1\|_C+\|D_hF_1\|_C+\|S_1^m\|_C
+(B/T_r)|\Omega|^{1/2}},
$$

$$
\varepsilon_b=
\frac{\|M_C^{-1}R_b^V\|_C}
{\|\Delta b\|_C
+\|M_C^{-1}\mathcal B_{\Delta t_n}F\|_C
+\Delta t_n|\lambda_p||\Omega|^{1/2}
+B|\Omega|^{1/2}},
$$

$$
\varepsilon_g=\frac{|R_g|}{P_r|\Omega|},
\qquad
\varepsilon_{\lambda_p}=\frac{|\lambda_p|}{B/T_r}.
$$

Each face residual is normalized by the sum of the norms of its assembled flux terms
plus the declared $F_r$ reference norm. The precise reduction tree and all thresholds
are preregistered after the tolerance study; no arithmetic-dependent number is invented
here.

Solver success is the logical **and** of: valid certified input and integrated assembly;
all nonlinear iterates
and final coefficients in the admitted domain; $\varepsilon_\mu,\varepsilon_q,
\varepsilon_b,\varepsilon_g,\varepsilon_{\lambda_p}$ and every derived face residual
below its frozen threshold; moving-gap quadrature convergence under section 3.4; no
nonfinite value, iteration-limit exhaustion, or stagnation; and passage of the
post-solve inventory, work, and bound gates. Otherwise the complete step is rejected and
the exact prior accepted state is restored. An initial guess, globalization algorithm,
linear solver, and finite retry schedule remain bounded implementation-plan decisions,
not missing equations.

### 3.4 AVF evaluation and chain defect

If $\Delta V_C^n=0$ for every cell, Schedule R uses the closed quartic divided
difference $\mathcal D_W$ and midpoint gradient derivative in the state document.
There is no line quadrature in this branch. The fixed-gap chain rule is an exact
polynomial/quadratic identity over the reals; floating-point roundoff and solved
equation defects are still reported.

If any gap increment is nonzero, the reference realized method uses deterministic
composite eight-node Gauss--Legendre quadrature on $[0,1]$. On each of $P$ equal panels,
indexed $0\le k<P$, the nodes and mapped weights are

$$
\theta_{k,r}=\frac{k+1/2}{P}+\frac{\xi_r}{2P},
\qquad
\widehat w_{k,r}=\frac{w_r}{2P},
\qquad
w_r=\frac{2}{(1-\xi_r^2)[P_8'(\xi_r)]^2},
$$

where $\xi_r$ are the eight roots of the standard Legendre polynomial $P_8$.

The same nodes, weights, panel order, cell/face traversal, and reduction tree evaluate
both $\mu_h$ and $\chi_{b,h}$. Quadrature refinement is a finite outer continuation, not
an adaptively changing residual inside a nonlinear iteration:

1. Set $P=1$, hold $\mathcal Q_P$ fixed, and solve the complete $3N+1$ system.
2. If it converges, set $P\leftarrow2P$, use the previous solution only as the declared
   initial guess, and solve the new fixed-$P$ square system without committing either
   candidate.
3. At the refined candidate, evaluate both $\mathcal Q_{P/2}$ and $\mathcal Q_P$ on
   the same line state. Compare their derivative arrays and signed chain defects, and
   also compare the two converged endpoint states with a term-scaled norm.
4. Accept the refined candidate only when the solution change, both derivative
   differences, the change in normalized chain defect, and the absolute normalized
   chain defect satisfy their separately preregistered quadrature gates. Otherwise
   repeat step 2.

A predeclared maximum panel count or any failed intermediate solve terminates with step
failure, never the last estimate relabeled as converged. Thus every inner problem is
square and smooth wherever its fixed quadrature integrands are smooth; the outer
quadrature decision is explicit and deterministic.

For the accepted quadrature arrays define

$$
\delta_{\rm chain}^Q=E_h^{n+1}-E_h^n
-\langle\overline\mu^Q,q_1^{n+1}-q_1^n\rangle_C
-\langle\overline\chi_b^Q,\Delta b^n\rangle_C.
$$

It has units J and is positive when direct endpoint energy exceeds the quadrature-
predicted change. This quadrature is not claimed exact for the rational moving-gap line
integrands. Quadrature continuation makes the defect explicit and controlled; it does not
turn the AVF literature into a proof of this moving-gap evaluator.

### 3.5 Pigment dependency and solve count

Only after the complete $3N+1$ phase/pressure block passes are $q_0,\phi,F_0,F_1$
eligible for pigment pre-assembly validation. For carrier $i$, form the fixed active set
$\mathcal A_i$ and persistent-zero set $\mathcal Z_i$ from the state document. Any
support transition, invalid/near-zero active carrier, nonzero incident carrier flux on
$\mathcal Z_i$, unsupported old pigment, or source into $\mathcal Z_i$ rejects the
whole step before a quotient is evaluated.

For each enabled pigment, the independent unknowns are
$\{a_{ik,C}^{n+1}:C\in\mathcal A_i\}$ and there is exactly one conservative balance
equation per active cell,

$$
\frac{a_{ik,C}^{n+1}-a_{ik,C}^{n}}{\Delta t_n}
+(D_hH_{ik}^m)_C=R_{ik,C}^m,
\qquad C\in\mathcal A_i,
$$

with

$$
c_{ik,C}^m=\tfrac12\left(
\frac{a_{ik,C}^{n+1}}{q_{i,C}^{n+1}}
+\frac{a_{ik,C}^{n}}{q_{i,C}^{n}}
\right),
\qquad
\lambda_{ik,C}^m=\tfrac12(q_{i,C}^{n+1}+q_{i,C}^{n})D_{ik}.
$$

Active--active faces use the accepted $(F_i)_f^m$ and its active donor. Faces incident
on $\mathcal Z_i$ have $F_i=H_{ik}=0$ and no concentration read. Every zero cell has
the eliminated constraint $a_{ik}^{n+1}=0$. Thus there are
$|\mathcal A_i|$ unknowns and $|\mathcal A_i|$ equations, and the system is linear once
the carrier block is accepted. Pigment support change is deliberately rejected rather
than hidden in an ill-defined row. A phase-only first slice may defer these systems and
report every pigment gate as not evaluated.

The complete dependency graph is

```text
accepted state -> optional recorded Phi jump -> certified gap/source trace
       -> exact compatibility and positive/smooth-gap admission
       -> one square nonlinear block (q1, mu_Q, p, lambda_p)
       -> quadrature/domain/residual/inventory/work checks
       -> derive q0, phi, F0, F1
       -> pigment carrier-domain and fixed-support admission
       -> one square linear active-set solve per enabled pigment
       -> pigment inventory/bound checks
       -> commit every field, or commit none
```

A linearization of the nonlinear block exposes one bordered variable-coefficient
pressure block and two second-order CH blocks. That observation bounds algebraic
structure but selects no Newton/Picard method, solver library, preconditioner, iteration
count, arithmetic, or GPU layout.

### 3.6 Mass and energy/work statement

Using the quadrature derivatives, phase equation, Darcy equation, the integrated-volume
continuity residual, and summation by parts gives the authoritative per-step accounting
identity

$$
\boxed{
\begin{aligned}
E_h^{n+1}-E_h^n
&+\Delta t_n\|F^m\|_{K^{-1},F}^2
+\Delta t_n\|G_h\overline\mu^Q\|_{\beta,F}^2\\
&=\Delta t_n\langle f^m,F^m\rangle_F
+\Delta\mathcal W_b^{\rm red}
+\Delta t_n\langle\overline\mu^Q,S_1^m\rangle_C
+\delta_{\rm chain}^Q,
\end{aligned}}
$$

where the formal reduced-model gap work is evaluated directly from the certified
stored volume increments,

$$
\boxed{
\Delta\mathcal W_b^{\rm red}
=\sum_C(\overline\chi_{b,C}^Q-p_C^m)\Delta V_C^n
=\langle\overline\chi_b^Q-p^m,\Delta b^n\rangle_C.
}
$$

No cellwise $\Delta V_C/\Delta t_n$ array participates in this derivation or in the
solve. Dividing the completed scalar identity by the one common $\Delta t_n$ gives the
reported power form

$$
\boxed{
\begin{aligned}
\frac{E_h^{n+1}-E_h^n}{\Delta t_n}
&+\|F^m\|_{K^{-1},F}^2
+\|G_h\overline\mu^Q\|_{\beta,F}^2\\
&=\langle f^m,F^m\rangle_F
+\frac{\Delta\mathcal W_b^{\rm red}}{\Delta t_n}
+\langle\overline\mu^Q,S_1^m\rangle_C
+\frac{\delta_{\rm chain}^Q}{\Delta t_n},
\end{aligned}}
$$

up to separately measured equation-solve defects. Define the non-authoritative
power diagnostic $W_b=\Delta\mathcal W_b^{\rm red}/\Delta t_n$. Equivalently,

$$
r_E^{\rm corrected}
=\frac{\Delta E_h}{\Delta t_n}+D_H+D_\phi-W_f-W_b-W_S
-\frac{\delta_{\rm chain}^Q}{\Delta t_n}
$$

is the equation/work residual, while the uncorrected left side equals
$\delta_{\rm chain}^Q/\Delta t_n$ for an exactly solved quadrature system. This is an
exact bookkeeping identity by the definition of the defect. It is not an exact
moving-gap AVF energy identity when $\delta_{\rm chain}^Q\ne0$, and the defect is never
renamed physical work.

At fixed gap, the analytic discrete derivative has
$\delta_{\rm chain}^{\rm fg}=0$ in exact algebra. With $f=0$ and $S_1=0$,

$$
E_h^{n+1}-E_h^n
=-\Delta t_n\left(
\|F^m\|_{K^{-1},F}^2
+\|G_h\overline\mu^{\rm fg}\|_{\beta,F}^2
\right)\le0.
$$

A computed run may report monotonicity only after direct endpoint-energy roundoff,
equation residuals, and the fixed-gap chain check are bounded with the sign-aware gate.
Near a true rest state it reports equality within that floor, not a fabricated strict
decrease.

During gap actuation no monotonicity claim is made. The signed $W_b$ remains formal
reduced-model work, not physical plate/actuator power. Force and phase-source work use
the fixed interval data $f^m,S_1^m$. Potential does not change inside this ledger; the
between-step jump

$$
\Delta\mathcal W_\Phi
=\langle\rho_0b+\Delta\rho q_1,\Phi^+-\Phi^-\rangle_C
$$

is a separate exact external-control entry before the next Schedule R solve. This
ordering prevents potential work, gap work, and material-exchange work from being
mutually reassigned.

### 3.7 Established and unestablished claims

- **DIRECTLY ADOPTED, fixed domain only:** AVF methods can reproduce energy
  conservation or dissipation for several semidiscrete PDEs, including
  Cahn--Hilliard
  ([Celledoni et al.](https://doi.org/10.1016/j.jcp.2012.06.022)).
- **EXACT PROJECT ALGEBRA:** the fixed-gap quartic divided difference, bordered gauge,
  shared-face cancellation, certified compatibility, and defect-inclusive accounting.
- **PROJECT-ORIGINAL ADAPTATION:** the locally moving-gap residual, deterministic
  quadrature policy, gap work, fixed-support pigment rule, and potential-control
  ordering. No cited proof covers them.
- **EMPIRICAL/UNRESOLVED:** nonlinear existence and convergence, the quadrature panel
  count needed in the admitted regime, practical conditioning, actual space/time order,
  and whether a cheaper factorization can retain the same identities. The independent
  manufactured fixture in Test 18 is required evidence for the formal order.

Schedule R remains a falsifiable reference system. HDA-003 is corrected in integrated
volume units, but the edit does not yet authorize implementation planning; targeted
closure verification is pending.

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

A tempting adaptation replaces $B\phi$ with $q_1=b\phi$, imposes the integrated
continuity row $\Delta V+\mathcal B_{\Delta t}F=0$, and evaluates the $b$-weighted
chemical operator at $n+1$.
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
$b(x,y,t)$, $q_1=b\phi$, the project's integrated moving-gap continuity row, the
project's pressure work, or the project's no-independent-momentum closure.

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
\Delta V+\mathcal B_{\Delta t}F^{n+1}=0.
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

so $\Delta V+\mathcal B_{\Delta t}F=0$. The pressure correction changes the total
material flux. Unless
$D_h(\widehat\phi^nK^nG_hp)=0$, the phase amount transported by $\widetilde F$ is not
the amount transported by $F$. Adding that missing conservative correction after the
pressure solve either introduces another phase substep with a new energy term or
iterates back to the coupled equations.

At fixed gap, Han's modified pressure energy can control the split for his perturbed
constraint. Under locally moving $b$, the pressure correction also does the formal
per-step work $-\sum_Cp_C\Delta V_C$ and has no published companion gap conjugate. The
fixed-gap proof therefore does not transfer.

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
   \Delta V+\mathcal B_{\Delta t}F^\star=0;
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
| Project fixed-gap full-H energy statement | derivable for the displayed coupled first-order split | not transferred from cited perturbed/intermediate schemes | not established because of $R_{\rm lag}$ | exact algebraic decay for a converged step using the analytic quartic discrete derivative |
| Local moving-gap compatibility | can impose certified exact compatibility | pressure solve can impose compatibility, but on a different flux | can use the certified input | certified input and bordered multiplier |
| Local moving-gap work | missing geometric convexity proof | missing shared-flux and pressure-correction work | measured residual only | defect-inclusive quadrature work budget; no exact-chain claim when $\delta_{\rm chain}^Q\ne0$ |
| Physical block solves per step | one nonlinear $q_1,\mu,p$ block | one nonlinear two-field CH block, then one pressure block | one pressure block, then one linear two-field CH block | one square nonlinear $(q_1,\overline\mu^Q,p,\lambda_p)$ block |
| Pigment | only after the common fixed-support admission rule | same, but carrier flux ambiguity must first be resolved | only after fixed-support admission | one active-set linear system per enabled species; support changes reject |
| Nonlinear solve | yes | CH step normally yes in convex-split version | no in displayed version | yes |
| Global reductions/elliptic work | yes | yes | yes | yes, including AVF/work checks |
| Moving-gap disposition | not selected | rejected | exploratory cost-reduction hypothesis | **reference correctness schedule pending targeted HDA-003 closure verification** |

“Unconditional energy stability” in the first row is never transported across columns,
geometries, energy definitions, auxiliary variables, or pressure constraints.

## 9. Residuals, convergence, and failure semantics

All equations are nondimensionalized with the run's declared $L,B,U,T_r=L/U$, flux
$F_r=BU$, gap-rate $B/T_r$, cell-volume scale $V_r=BL^2$, and positive
pressure/chemical scale $P_r$. The physical continuity rows remain in volume units;
normalization may apply $M_C^{-1}$ and the declared $B$ scale, but it does not alter or
replace those governing rows. Residual norms are taken only after that declared block
normalization. For a block equation $\mathcal R(z)=0$, report

$$
\widehat r_{\mathcal R}
=\frac{\|\mathcal R(z)\|}
{\|\mathcal T_{\rm left}\|+\|\mathcal T_{\rm right}\|+r_{\rm ref}},
$$

where the denominator contains the norms of the equation's assembled terms and one
positive physical reference-scale norm $r_{\rm ref}$. This denominator is fixed before
the run and does not contain machine epsilon or the requested tolerance.

At minimum, retain separate normalized histories for:

- integrated-volume moving-gap continuity and its materialized-row roundoff field;
- Phase 1 balance;
- chemical-potential/discrete-gradient relation;
- Darcy constitutive balance;
- pressure gauge, bordered multiplier, exact stored-volume certificate, and exact
  shared-face assembly certificate;
- each pigment equation;
- AVF derivative refinement and signed chain defect;
- raw and defect-corrected energy/work budgets;
- every between-step potential jump and $\Delta\mathcal W_\Phi$;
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

Any nonfinite value, nonpositive required coefficient, invalid trace certificate,
invalid integrated-assembly certificate, nonzero bordered-multiplier residual,
iteration-limit exhaustion, stagnation, quadrature-limit exhaustion, failed work
residual, or rejected bound/fixed-support state aborts the whole step. The exact
certificates are structural predicates; the subsequently materialized floating cell-row
sum and nonlinear residual are measured numerical quantities with independently
calibrated gates. Pigment is not assembled if the carrier domain fails, is not committed
if any block fails, and no partial new state is presented to rendering.

## 10. Determinism requirements

Shared traces and refinement studies require:

- fixed cell/face orientation and traversal order;
- analytic or documented deterministic cell averaging of initial data;
- interval-averaged traces evaluated by a specified deterministic rule;
- deterministic upwind zero-flux tie handling;
- deterministic reduction trees for inventories, gauges, residuals, and energy;
- the certified gap increment's dependent cell, stored nondependent sum, sign-reversed
  dependent value, and certificate reduction order;
- one stored $\mathcal F_f$ and one stored
  $\Delta\mathcal V_f=\Delta t_n\mathcal F_f$ per face, with the same object scattered
  to adjacent rows under opposite declared signs, exact-zero perimeter values, and one
  common step scalar $\Delta t_n$ applied at face formation;
- a prohibition on reconstructing $\Delta V$ from separately rounded rates or feeding
  any diagnostic $\Delta V/(|C|\Delta t)$ array into pressure/continuity assembly;
- an equivalence check showing that any optimized pressure assembly produces the same
  stored-increment references, shared-face pairs, boundary zeros, and uniformly
  time-scaled pressure block as the reference ordering;
- fixed Gauss--Legendre node/panel traversal and deterministic panel doubling;
- explicit ordering and identity of every between-step potential jump;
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
- active-carrier conditioning and fixed-support rejection in pigment ratios;
- deterministic reductions and failure reporting; and
- one all-or-nothing state commit after multi-block convergence.

Schedule D's constant-coefficient pressure appeal does not survive exact local
$b^3/\eta$ transmissibility without changing the pressure equation. Schedule S reduces
nonlinear coupling but adds stabilization and lag-residual sweeps. These are planning
risks only; no texture, buffer, precision, solver library, iteration forecast, or speed
claim follows.

## 12. Schedule decision

- **Retained reference:** schedule R because it uses one total flux, a certified
  compatible pressure, an exact fixed-gap discrete derivative, and an explicit
  moving-gap quadrature defect. HDA-003 is corrected in integrated volume units;
  targeted closure verification is still pending.
- **Retained for fixed-gap comparison:** schedule C, bounded to the fixed-gap energy
  guarantee its algebra supports.
- **Rejected for the moving-gap reference:** schedule D because its predictor/corrector
  fluxes or perturbed pressure constraint do not satisfy the required same-flux semantics
  without recoupling.
- **Retained only as an implementation cost hypothesis:** schedule S, because it keeps
  conservation/shared flux but has no proved full-H fixed-gap or moving-gap energy law.

A future double-precision CPU realization of schedule R may be proposed as one oracle
instrument after the corrected specification is independently closed. This packet does
not implement it, authorize implementation planning, select production arithmetic, or
excuse any future realization from the same residual and invariant gates.
