# Candidate H Discrete Invariants and Gates

Status: **equation-level acceptance contract; no numerical result, implementation,
universal tolerance, or production authorization**

The state, placement, operators, and boundary rules are fixed by
[H discrete state and operators](h-discrete-state-and-operators.md). The reference time
levels are fixed by [H time coupling and solves](h-time-coupling-and-solves.md). This
document demonstrates what follows in exact discrete algebra and defines what a computed
run must measure when algebraic solves and arithmetic are inexact.

The demonstrations use corrected schedule R and abbreviate

$$
F=F^m,\quad \mu=\overline\mu^Q,\quad p=p^m,\quad
\chi_b=\overline\chi_b^Q,\quad S_i=S_i^m.
$$

Every statement assumes an admitted positive gap, symmetric positive $K_f$, nonnegative
$\beta_f$, one shared oriented face flux, and the declared closed boundary. It does not
assert pointwise phase or pigment bounds.

## 1. Global gap-volume compatibility

The discrete prescribed history is permitted only if every interval carries the
certified cell-volume increments from the state specification and satisfies

$$
\boxed{
\sum_C\Delta V_C^n
=\langle1,b^{n+1}-b^n\rangle_C=0.
}
$$

Telescoping over $n$ gives

$$
\langle1,b^N\rangle_C=\langle1,b^0\rangle_C
$$

for every permitted history, not only for a completed actuation cycle. Here the endpoint
difference is the canonical stored increment $\Delta V_C^n/|C|$. The deterministic
dependent-cell construction stores the nondependent sum $S^\dagger$ and its exact sign
reverse, so the integrated pressure right side consumes the same zero-sum arithmetic
certificate without first forming cell rates.
An arbitrary sampled continuum function whose analytic integral is zero is not
automatically permitted, and a numerical tolerance cannot certify a nonzero sum.

The authoritative discrete continuity statement is the integrated-volume equation

$$
\Delta V_C+(\mathcal B_{\Delta t}F)_C=0.
$$

Summing it in the declared contribution ordering gives

$$
\sum_C\Delta V_C
+\sum_{f\in\mathcal F_{\rm int}}
(\Delta\mathcal V_f-\Delta\mathcal V_f)=0.
$$

Each interior face is one stored time-integrated volume referenced twice with opposite
signs and each perimeter value is exact zero. The pressure compatibility condition is
therefore necessary, and the finite-volume continuity equation cannot create or destroy
missing volume. Dividing the completed exact-algebra equation by $|C|\Delta t$ recovers
$\delta_tb+D_hF=0$ for interpretation; that derived cell-rate form is not assembled.

An incompatible history is rejected. The recorded trace compiler may alter a requested
endpoint only through the provenance-visible dependent-volume correction, followed by
positivity and smoothness rechecks. If that correction fails, the command is rejected;
subtracting a mean inside the pressure solve is prohibited.

## 2. Exact local moving-gap continuity

Let $\mathcal B_{\Delta t}$ be the shared-face integrated-volume incidence from the
state specification. The bordered pressure/flux block uses

$$
\boxed{
(r_b^V)_C
=\Delta V_C+(\mathcal B_{\Delta t}F)_C
+\Delta t|C|\lambda_p=0.
}
$$

Exact compatibility and the gauge block imply $\lambda_p=0$, so every accepted step
therefore satisfies the physical integrated continuity equation cellwise. The familiar
rate form follows only as a derived exact-algebra statement after division by
$|C|\Delta t$. A nonzero computed $\lambda_p$
is not tolerated as a uniform leakage term; it fails the bordered-multiplier residual.

The volume change over cell $C$ is

$$
|C|(b_C^{n+1}-b_C^n)
=-\sum_{f\subset\partial C}s_{Cf}\Delta\mathcal V_f,
$$

which is the finite-volume control-volume statement without a pointwise approximation
to $\nabla\cdot F$. Each $\Delta\mathcal V_f=\Delta t A_fF_f$ is formed once and uses
the same accepted $F_f$ subsequently stored in both phase fluxes. In computation,
$r_b^V$ and $M_C^{-1}r_b^V$ are retained as fields as well as reduced norms; reporting
only their global sum is insufficient because local positive and negative defects can
cancel.

## 3. Summed phase closure by construction

Advance Phase 1 with

$$
\delta_tq_1+D_hF_1=S_1,
\qquad
F_1=\widehat\phi F+j,
$$

and define

$$
q_0=b-q_1,\qquad F_0=F-F_1,\qquad S_0=-S_1.
$$

Then in the same arithmetic used for the state construction,

$$
\boxed{q_0+q_1=b.}
$$

The identity is exact by construction except for the ordinary roundoff of forming and
later re-summing the arrays; there is no independent Phase 0 evolution error. Moreover,

$$
\begin{aligned}
\delta_tq_0+D_hF_0
&=\delta_tb-\delta_tq_1+D_h(F-F_1)\\
&=(\delta_tb+D_hF)-(\delta_tq_1+D_hF_1)\\
&=-S_1=S_0.
\end{aligned}
$$

Thus the derived phase also has an exact conservative balance. If an implementation
uses different phase and gap fluxes, this derivation exposes its unrecorded source term
$D_h[\widehat\phi(F_q-F_b)]$ even if it still overwrites $q_0=b-q_1$.

## 4. Per-phase inventory and conservative exchange

Taking the cell inner product of each phase balance with one gives

$$
\boxed{
\langle1,q_i^{n+1}\rangle_C-\langle1,q_i^n\rangle_C
=\Delta t\langle1,S_i\rangle_C.
}
$$

All face divergence terms vanish by pair cancellation and the closed perimeter. Without
sources, each phase inventory is constant. With material exchange,

$$
S_0=-S_1
$$

cellwise, hence

$$
\Delta\mathcal I_h(q_0)=-\Delta\mathcal I_h(q_1),
\qquad
\Delta\mathcal I_h(q_0+q_1)=0.
$$

For affine density,

$$
b\rho=\rho_0b+\Delta\rho q_1,
$$

so volume neutrality and the Phase 1 budget also give the exact discrete mixture-mass
ledger

$$
\boxed{
\Delta\mathcal I_h(b\rho)
=\Delta\rho\,\Delta t\langle1,S_1\rangle_C.
}
$$

This may be nonzero when densities differ. The ledger records mass changed by the
authoring operation; it does not call the operation a closed physical conversion.

## 5. Recovery under a changing gap

The evolved variable is $q_1$, never $\phi$. After the accepted solve,

$$
\phi^{n+1}=q_1^{n+1}/b^{n+1}.
$$

For an initially uniform fraction $\phi_*$, uniform generalized chemical potential,
and zero source, the face interpolation is also $\phi_*$. Therefore

$$
\begin{aligned}
q_1^{n+1}
&=q_1^n-\Delta tD_h(\phi_*F)\\
&=\phi_*b^n-\Delta t\phi_*D_hF\\
&=\phi_*b^{n+1}.
\end{aligned}
$$

The phase fraction remains uniform while each areal amount follows the prescribed local
gap. A remap of old $\phi$ or a phase-first update using a previous flux would not have
this property in general.

## 6. Pigment inventory and carrier consistency

For pigment $k$ in phase $i$,

$$
\delta_ta_{ik}+D_hH_{ik}=R_{ik},
$$

$$
H_{ik}=c_{ik}^{\rm up}F_i-\lambda_{ik}G_hc_{ik}.
$$

Summation over cells gives

$$
\boxed{
\langle1,a_{ik}^{n+1}\rangle_C-\langle1,a_{ik}^n\rangle_C
=\Delta t\langle1,R_{ik}\rangle_C.
}
$$

This inventory statement does not depend on whether advection is centered or upwind;
it depends on storing one face flux and using it with opposite signs in the adjacent
cells.

Carrier consistency is stronger than inventory. The advective pigment flux must use

$$
F_i=\widehat\phi_iF\pm j,
$$

including the equal-and-opposite Cahn--Hilliard phase diffusion. The diagnostic face
defect is

$$
r_{H,ik,f}
=H_{ik,f}-\left[
c_{ik,f}^{\rm up}(F_i)_f-\lambda_{ik,f}(G_hc_{ik})_f
\right].
$$

Using $c\widehat\phi_iF$ instead would leave the untransported amount
$\pm c j$ and fails even if the global pigment inventory happens to remain constant.

This proof applies only after fixed-support admission. On active cells,
$q_i^n,q_i^{n+1}\ge q_{i,\rm pig}^{\min}>0$, so every concentration quotient and
coefficient is defined. On persistent-zero cells, $q_i^n=q_i^{n+1}=a_{ik}^n
=a_{ik}^{n+1}=0$, sources vanish, and every incident $F_i,H_{ik}$ is zero. The active
face graph therefore has no flux into the eliminated zero cells, and summing the active
balances gives the same global inventory identity without a missing interface term.

A cell entering or leaving exact zero, a carrier in $(0,q_{i,\rm pig}^{\min})$, a
negative carrier, an unsupported old amount, a nonzero zero-cell source, or a nonzero
incident carrier flux rejects the complete step before pigment assembly. Thus no
accepted support transition can invent or discard pigment. This first rule is
deliberately restrictive; it does not claim a conservative support-changing method.
There is no silent concentration value, epsilon division, cross-phase transfer, or
replacement carrier. If pigment is deferred in the earliest slice, this invariant is
reported **not evaluated**.

## 7. Zero boundary contribution

For every closed face,

$$
F_f=j_f=(F_i)_f=H_{ik,f}=0.
$$

Consequently, for every cell scalar $u$ and any of these face fluxes $X$,

$$
\langle u,D_hX\rangle_C=-\langle G_hu,X\rangle_F
$$

with no perimeter term. In particular:

- setting $u=1$ proves the inventory cancellations;
- setting $u=p$ converts pressure power to gap work;
- setting $u=\mu$ converts phase-flux divergence to capillary and diffusion power; and
- neutral reflected $\phi$ removes the discrete energy-variation boundary term.

Corner handling adds no face and therefore no hidden corner contribution.

## 8. Pressure solvability and gauge invariance

The pressure/gauge equation is assembled in integrated cell-volume units:

$$
\begin{bmatrix}
\widetilde A_{K,h}^{\Delta V}&\Delta tM_C\mathbf1\\
\mathbf1^TM_C&0
\end{bmatrix}
\begin{bmatrix}p\\\lambda_p\end{bmatrix}
=\begin{bmatrix}
-\Delta V+\mathcal B_{\Delta t}
\left[K_f(\widehat\phi G_h\mu-f)\right]\\0
\end{bmatrix},
\qquad
\widetilde A_{K,h}^{\Delta V}=-\mathcal B_{\Delta t}(K_fG_h).
$$

Its integrated right side has sum

$$
-\sum_C\Delta V_C
+\sum_{f\in\mathcal F_{\rm int}}
(\Delta\mathcal V_f-\Delta\mathcal V_f)=0
$$

for an admitted trace under the stored-volume and shared-face assembly certificates.
As fixed in the pressure specification, each split interior-face contribution is
time-scaled once and shared with opposite signs; the physical boundary value is exact
zero. In exact algebra
$\widetilde A_{K,h}^{\Delta V}=\Delta tM_CA_{K,h}$ represents the uniformly row-scaled
version of the same cell-inner-product-symmetric positive-semidefinite pressure
operator, and its nullspace on the connected grid is exactly the constants. The
bordered matrix is nonsingular on this one-nullspace problem and the lower row supplies
the area-weighted mean-zero pressure.

Multiplying the upper block by $\mathbf1^T$ gives

$$
\Delta t\lambda_p|\Omega|
=-\sum_C\Delta V_C=0.
$$

Thus $\lambda_p=0$ for the certified input and the upper block reduces to the physical
pressure equation without dropping a row. This proves both pressure solvability and the
absence of a hidden uniform continuity source.

For any spatial constant $c$,

$$
G_h(p+c)=G_hp,
$$

so $F$, both phase fluxes, and every transported amount are gauge independent. The
authoritative per-step formal pressure-work contribution is also invariant:

$$
-\sum_C(p_C+c)\Delta V_C
=-\sum_Cp_C\Delta V_C-c\sum_C\Delta V_C
=-\sum_Cp_C\Delta V_C.
$$

The power-form diagnostic divides this completed scalar by the common $\Delta t$; it
does not sum cellwise rates. The gauge test must compare fluxes and work, not raw
pressure arrays.

## 9. Fixed-gap energy decay

At time-independent $b$, Schedule R uses the polynomial divided difference
$\mathcal D_W$ for the quartic bulk energy and the midpoint derivative for the
quadratic gradient energy. Therefore, in exact real algebra,

$$
\frac{E_h^{n+1}-E_h^n}{\Delta t}
=\langle\mu,\delta_tq_1\rangle_C
$$

There is no numerical AVF quadrature in this branch and $\delta_tb=0$. The potential is
fixed throughout the step.

Testing the Phase 1 equation with $\mu$ yields

$$
\begin{aligned}
\langle\mu,\delta_tq_1\rangle_C
&=\langle G_h\mu,\widehat\phi F+j\rangle_F
+\langle\mu,S_1\rangle_C\\
&=\langle G_h\mu,\widehat\phi F\rangle_F
-\|G_h\mu\|_{\beta,F}^2
+\langle\mu,S_1\rangle_C.
\end{aligned}
$$

The Darcy equation is

$$
K_f^{-1}F+G_hp+\widehat\phi G_h\mu-f=0.
$$

Testing it with $F$ gives

$$
\|F\|_{K^{-1},F}^2
+\langle F,G_hp\rangle_F
+\langle F,\widehat\phi G_h\mu\rangle_F
-\langle f,F\rangle_F=0.
$$

Since

$$
\langle F,G_hp\rangle_F
=-\langle p,D_hF\rangle_C
=\langle p,\delta_tb\rangle_C,
$$

the coupling terms cancel. At fixed gap, zero nonconservative force, and zero phase
source,

$$
\boxed{
E_h^{n+1}-E_h^n
=-\Delta t\left(
\|F\|_{K^{-1},F}^2
+\|G_h\mu\|_{\beta,F}^2
\right)\le0.
}
$$

This is the selected scheme's exact-discrete algebra, not a transferred published
theorem and not a claim that an unconverged nonlinear solve or another schedule decays
energy. In floating arithmetic, the direct endpoint energy, polynomial chain check,
and equation residuals are all retained. A step reports nonincrease only if

$$
E_h^{n+1}-E_h^n
+\Delta t(D_H+D_\phi)
$$

lies within the preregistered signed residual allowance and no positive energy increase
exceeds that allowance. Near rest, equality within the calibrated arithmetic floor is
reported instead of strict decay.

## 10. Moving-gap energy/work residual

For moving gap, let $\mu=\overline\mu^Q$ and
$\chi_b=\overline\chi_b^Q$ be the accepted composite-quadrature derivatives and define
the signed energy defect

$$
\delta_{\rm chain}^Q
=E_h^{n+1}-E_h^n
-\langle\mu,q_1^{n+1}-q_1^n\rangle_C
-\langle\chi_b,\Delta b^n\rangle_C.
$$

Positive means the direct endpoint energy increase exceeds the quadrature-predicted
increment. Keeping every term in the phase/Darcy derivation and testing the
integrated-volume continuity equation with pressure gives the authoritative step budget

$$
\boxed{
\begin{aligned}
E_h^{n+1}-E_h^n
&+\Delta tD_H+\Delta tD_\phi\\
&=\Delta t\langle f,F\rangle_F
+\Delta\mathcal W_b^{\rm red}
+\Delta t\langle\mu,S_1\rangle_C
+\delta_{\rm chain}^Q,
\end{aligned}}
$$

where

$$
\boxed{
\Delta\mathcal W_b^{\rm red}
=\sum_C(\chi_{b,C}-p_C)\Delta V_C
=\langle\chi_b-p,\Delta b\rangle_C.
}
$$

No cellwise rate array enters this identity. Dividing the completed scalar equation by
the one common $\Delta t$ gives the power-form diagnostic

$$
\boxed{
\begin{aligned}
\frac{E_h^{n+1}-E_h^n}{\Delta t}
&+\|F\|_{K^{-1},F}^2
+\|G_h\mu\|_{\beta,F}^2\\
&=\langle f,F\rangle_F
+\frac{\Delta\mathcal W_b^{\rm red}}{\Delta t}
+\langle\mu,S_1\rangle_C
+\frac{\delta_{\rm chain}^Q}{\Delta t}.
\end{aligned}}
$$

Define

$$
W_f=\langle f,F\rangle_F,
\qquad
W_b=\Delta\mathcal W_b^{\rm red}/\Delta t,
\qquad
W_S=\langle\mu,S_1\rangle_C.
$$

The raw and defect-corrected signed budget residuals are

$$
\boxed{
r_E^{\rm raw}=\frac{E_h^{n+1}-E_h^n}{\Delta t}
+D_H+D_\phi-W_f-W_b-W_S,
}
$$

$$
\boxed{
r_E^{\rm corrected}=r_E^{\rm raw}
-\frac{\delta_{\rm chain}^Q}{\Delta t}.
}
$$

where $D_H=\|F\|_{K^{-1},F}^2$ and
$D_\phi=\|G_h\mu\|_{\beta,F}^2$. For exactly solved quadrature equations,
$r_E^{\rm raw}=\delta_{\rm chain}^Q/\Delta t$ and
$r_E^{\rm corrected}=0$. Both residuals, the signed defect in J and J/s, quadrature
refinement history, and every physical component are reported stepwise and cumulatively.
The corrected identity is exact by definition; the underlying moving-gap AVF chain
rule is not called exact when $\delta_{\rm chain}^Q\ne0$.

No sign is required of $E_h^{n+1}-E_h^n$ while $b$ changes. The only required statement
is closure of the defect-corrected formal reduced-model budget and independent
subordination of $\delta_{\rm chain}^Q$ under their predeclared gates. $W_b$ is not
complete physical plate traction or actuator power, and $W_S$ is not complete physical
source energy.

Potential is fixed during every Schedule R step. If a control boundary changes it
between accepted states, the state is held fixed and the separate external-control
entry is

$$
\boxed{
\Delta\mathcal W_\Phi
=\langle\rho_0b+\Delta\rho q_1,\Phi^+-\Phi^-\rangle_C.
}
$$

The ledger order is potential jump, next gap/source admission, then the fixed-potential
Schedule R step. The jump is not included in $W_b$ or $W_S$. When $\Delta\rho=0$, a
common potential change contributes only the common-density control-energy offset and
the corresponding pressure representation; it cannot drive relative phase transport.

## 11. Fixed-gap reduction

Set $b^n=b^{n+1}=B$ in every cell. Then

$$
I_hb=B,\qquad\delta_tb=0,\qquad D_hF=0,
$$

$$
\mu_h=C_\Gamma\left[
\frac{W'(\phi)}\ell-\ell L_h\phi
\right]+\Delta\rho\Phi,
$$

and the fixed-gap time-discrete chemical unknown is exactly

$$
\overline\mu^{\rm fg}
=C_\Gamma\left[
\frac{\mathcal D_W(\phi^n,\phi^{n+1})}\ell
-\ell L_h\phi^m
\right]+\Delta\rho\Phi.
$$

and

$$
\frac{F_f}{B}
=-\frac{B^2}{12\eta_f^{\rm tr}}
\left(G_hp+\widehat\phi G_h\mu-f\right)_f,
$$

where $\eta_f^{\rm tr}$ denotes the viscosity implicit in the harmonic permeability
transmissibility. This is the finite-volume fixed-gap Darcy--Cahn--Hilliard form with a
divergence-free areal flux, split CH operator, mass conservation, and unforced energy
decay.

Feng--Wise, Wise, Guo--Xia--Xu, and Chen et al. establish narrower fixed-gap schemes in
their own finite-element, finite-difference, or LDG spaces
([Feng--Wise](https://doi.org/10.1137/110827119);
[Wise](https://doi.org/10.1007/s10915-010-9363-4);
[Guo--Xia--Xu](https://doi.org/10.1016/j.jcp.2014.01.037);
[Chen et al.](https://doi.org/10.3934/dcdsb.2018090)). The reduction above is
**ADAPTED**; those publications do not prove this finite-volume stencil or any local-gap
work identity.

## 12. Normalized diagnostics

Every run declares $L,B,U,T_r=L/U$, $F_r=BU$, a positive pressure/chemical scale
$P_r$, energy scale $E_r=\gamma B L$, phase-inventory scale
$Q_r=B|\Omega|$, and for pigment a positive declared $A_{ik,r}$ such as
$c_{ik}^{\max}B|\Omega|$. The exact scale definition is frozen in the run manifest and
is common across a refinement family.

The mandatory diagnostics are:

| Diagnostic | Definition |
| --- | --- |
| Local moving-gap residual | $\varepsilon_b^V=\|M_C^{-1}[\Delta V+\mathcal B_{\Delta t}F]\|_C/[\|\Delta b\|_C+\|M_C^{-1}\mathcal B_{\Delta t}F\|_C+B|\Omega|^{1/2}]$; this is the authoritative volume-unit residual |
| Gap inventory | $\varepsilon_V^n=|\langle1,b^n-b^0\rangle_C|/Q_r$ |
| Exact trace certificate | Boolean equality $\sum_C\Delta V_C=S^\dagger-S^\dagger=0$ under the stored reduction; also report the raw-to-admitted dependent correction and endpoint-reconstruction roundoff separately |
| Integrated assembly certificate | Boolean identity that the pressure right side references those exact stored $\Delta V_C$, each stored interior $\Delta\mathcal V_f$ once with each sign, and exact-zero boundary values; any structural failure rejects before solve |
| Materialized-row roundoff | $\varepsilon_{\rm rhs}^{\rm mat}=|\operatorname{reduce}_C(\widetilde r_C^{\Delta V})|/[\sum_C|\widetilde r_C^{\Delta V}|+B|\Omega|]$, plus its signed numerator in $\mathrm{m^3}$; measured from the actual materialized pressure right side and never substituted for either exact certificate |
| Cell closure | $\varepsilon_\Sigma^\infty=\|q_0+q_1-b\|_{\infty,C}/B$ and $\varepsilon_\Sigma^1=\|q_0+q_1-b\|_{1,C}/Q_r$ |
| Phase budget | $\varepsilon_{Q_i}^n=|\mathcal I_h(q_i^n)-\mathcal I_h(q_i^0)-\sum_{r<n}\Delta t_r\mathcal I_h(S_i^r)|/Q_r$ |
| Mixture-mass budget | residual of $\Delta\mathcal I_h(b\rho)-\Delta\rho\sum\Delta t\mathcal I_h(S_1)$ divided by a declared positive mass scale |
| Pigment budget | $\varepsilon_{A_{ik}}^n=|\mathcal I_h(a_{ik}^n)-\mathcal I_h(a_{ik}^0)-\sum\Delta t\mathcal I_h(R_{ik})|/A_{ik,r}$ |
| Pressure compatibility diagnostic | $|\sum_C\Delta V_C|/[\sum_C|\Delta V_C|+B|\Omega|]$ in volume units; informative only, never a substitute for the exact trace and assembly certificates |
| Pressure gauge | $|\langle1,p\rangle_C|/(P_r|\Omega|)$ |
| Bordered multiplier | $|\lambda_p|/(B/T_r)$ |
| Pressure equation | norm of the integrated bordered upper-row residual divided by the sum of its nondimensional assembled-term norms plus one reference norm |
| Chemical equation | $\|R_\mu\|_C/[\|\overline\mu^Q\|_C+\|\mathcal Q_b\mu_h\|_C+P_r|\Omega|^{1/2}]$ |
| Darcy equation | $\|K^{-1}F+G_hp+\widehat\phi G_h\mu-f\|_F/[(P_r/L)|\Omega|^{1/2}]$ after consistent nondimensionalization |
| Carrier flux | $\|r_{H,ik}\|_F/[\|H_{ik}\|_F+\|c^{\rm up}F_i\|_F+\|\lambda G_hc\|_F+H_{ik,r}|\Omega|^{1/2}]$ |
| Raw energy/work | $|r_E^{\rm raw}|/[|\Delta E/\Delta t|+D_H+D_\phi+|W_f|+|W_b|+|W_S|+E_r/T_r]$ |
| Defect-corrected energy/work | $|r_E^{\rm corrected}|/[|\Delta E/\Delta t|+D_H+D_\phi+|W_f|+|W_b|+|W_S|+|\delta_{\rm chain}^Q|/\Delta t+E_r/T_r]$ |
| Chain defect | $|\delta_{\rm chain}^Q|/[|\Delta E|+|\langle\mu,\Delta q\rangle_C|+|\langle\chi_b,\Delta b^n\rangle_C|+E_r]$; retain its sign and J value |
| Potential jump | direct endpoint-energy jump minus $\Delta\mathcal W_\Phi$, normalized by $|\Delta E_\Phi|+|\Delta\mathcal W_\Phi|+E_r$ |
| Parasitic flux | $\|F\|_F/(F_r|\Omega|^{1/2})$ and $\|F\|_{\infty,F}/F_r$ |

Each denominator contains a physical reference scale rather than machine epsilon. This
makes rest cases finite and keeps pass thresholds separate from normalization.

For phase and pigment bounds, report extrema, violating cell counts, and normalized
amounts

$$
\frac{B_{q_i}^-+B_{q_i}^+}{Q_r},
\qquad
\frac{B_a^-+B_a^+}{A_{ik,r}}.
$$

Pointwise bounds remain diagnostics unless a later method supplies a proof. An exactly
zero requested threshold is not assumed before arithmetic is selected.

## 13. Threshold-setting procedure

This packet intentionally invents no universal precision-dependent tolerance. Before a
prototype evaluation, the implementation plan must:

1. select an arithmetic mode and, if approved, a higher-accuracy CPU/oracle path;
2. run each deterministic fixture through a nested solver-tolerance ladder while holding
   grid and time step fixed;
3. identify the plateau where tightening algebraic tolerances no longer changes the
   physical diagnostics materially;
4. verify that this plateau lies below changes caused by independent $\Delta t$ and grid
   refinement;
5. choose pass thresholds with a preregistered margin above repeatability/roundoff noise
   and below the smallest failure the gate is intended to detect;
6. freeze norms, scales, reductions, observation windows, and thresholds before visual
   output is examined; and
7. repeat the calibration when precision, operator, schedule, solver, compiler, driver,
   or named device changes.

If no separated plateau exists, the diagnostic is **unresolved/failed**, not granted a
looser post hoc threshold. Analytic identities such as source sums and face-flux
definitions should converge to the arithmetic/solve floor; physical observable errors
need not.

## 14. Gap-history admission gate

Before each run and before each interval pressure solve, verify:

- all $b_C^n$ and line states between endpoints are positive;
- the stored certificate gives $\sum_C\Delta V_C=0$ exactly under its declared
  reduction; a nonzero sum is rejection regardless of diagnostic tolerance;
- the integrated pressure assembly consumes those stored increments, one common
  $\Delta t$ scaling per face, paired interior signs, and exact-zero boundary values;
  failure of this structural certificate rejects before nonlinear iteration;
- the raw requested trace, dependent cell, signed balancing correction, admitted trace,
  reduction certificate, and discrete cell averages are recorded;
- positivity, amplitude, slope, rate, and smoothness are rechecked after balancing; a
  failed dependent correction is not moved, clipped, or mean-subtracted;
- the endpoints required to be at rest have zero interval rate;
- discrete amplitude $A_b$, slope $\|G_hb\|_\infty$, and rate
  $\|\delta_tb\|_\infty$ remain inside the declared evidence envelope;
- the declared $\delta$, $\delta G_b$, $I_c$, and $I_t$ eligibility values remain inside
  the H shallow/small-slope/low-inertia envelope; and
- no step, crease, point support, instantaneous jump, or rapid small-footprint history is
  hidden by undersampling.

The continuum documents assign no universal envelope bounds. A disposable plan must
start conservatively, sweep amplitude/slope/rate, and classify the admissible region from
asymptotic specialist advice plus grid/time sensitivity. A failed trace is rejected as an
input-regime failure; it is not a pressure-solver failure and is never smoothed without a
new trace ID and provenance.

## 15. Bounds, corrections, and step acceptance

The accepted state is all-or-nothing. The step acceptance sequence is:

1. any potential control jump occurs at fixed accepted state and its exact
   $\Delta\mathcal W_\Phi$ entry passes;
2. the gap trace and integrated-volume assembly pass their exact certificates,
   positivity, and smooth/slow admission;
3. all square nonlinear residuals and quadrature refinement pass before their limits;
4. pressure gauge, bordered multiplier, local continuity, phase balance, derived face
   definitions, and discrete-gradient relation pass;
5. no phase-block value or coefficient is nonfinite or outside its required algebraic
   domain;
6. for every enabled pigment, carrier bounds and the fixed-support partition pass
   **before** any pigment quotient or matrix is assembled;
7. every active-set pigment solve and its inventory/bound diagnostics pass on the
   unaltered candidate;
8. raw/defect-corrected energy-work, source, potential, and inventory ledgers pass; and
9. either the whole state is committed or the exact previous state is retained and the
   failure propagates.

Silent clipping is never a recovery. A future conservative limiter or redistribution is
an explicit additional method and must report transferred amount, donor/receiver cells,
effect on $q_0+q_1=b$, pigment support, and the energy/work residual before and after.

## 16. Gate matrix and interpretation

| Gate family | Pass evidence | Failure interpretation |
| --- | --- | --- |
| Trace/gap | exact stored and integrated-assembly certificates plus admitted smooth history; $\lambda_p$ and local $M_C^{-1}r_b^V$ pass | input regime, trace construction, pressure, or shared-flux failure, kept distinct |
| Phase closure/inventory | both closure norms and both source-corrected inventories pass | discretization/solve/correction failure; appearance cannot offset it |
| Pressure | exact trace/assembly certificates, integrated bordered residual/multiplier, mean gauge, and shifted-gauge flux/work comparison pass | incompatible input, assembly, or pressure/nullspace failure |
| Bounds/support | extrema, violation amounts, and fixed-support pre-assembly admission satisfy the preregistered rule | numerical bound/support failure; no clipping or undefined quotient |
| Pigment | fixed active set, source-corrected inventory, and complete carrier-flux defect pass; or explicitly not evaluated when deferred | pigment domain, discretization, or carrier inconsistency |
| Fixed-gap energy | every accepted unforced/source-free step is nonincreasing within the decomposed residual gate | method/solve/chain failure; an occasional later decrease does not repair a growing step |
| Moving-gap work | signed defect is subordinate and the defect-corrected stepwise/cumulative budget closes; no monotonicity required | quadrature chain, pressure work, coupling, solver, or trace-accounting failure |
| Potential control | every between-step jump matches $\Delta\mathcal W_\Phi$ and the next solve keeps $\Phi$ fixed | control ordering or external-work accounting failure |
| Equilibrium/rest | parasitic flux, state drift, energy drift, and nonfinite diagnostics pass | numerical equilibrium or stopping failure |
| Refinement/sensitivity | declared observables and residuals show a bounded, interpretable trend | not resolved; do not claim a meaningful droplet/filament scale |
| Failure propagation | incompatible, nonfinite, or unconverged step commits no partial state and produces reason-coded evidence | implementation-control failure |

Possible statuses are **pass**, **fail**, **not evaluated**, **not applicable**, and **not
resolved**. Missing evidence is never a pass. Gate results are numerical evidence only
for the recorded grid, time step, precision, schedule, tolerances, parameters, commit,
and hardware/software stack; they are not production or physical-apparatus validation.

## 17. Independent manufactured-solution gate

The nontrivial manufactured fixture in
[Test 18](h-reference-test-specification.md#21-test-18--independent-manufactured-solution)
is mandatory for correction closure. Its analytic continuum fields and force/source
oracle are generated independently of $G_h,D_h,I_h$ and the Schedule R residual. The
gate requires separate phase, chemical-potential, pressure-modulo-gauge, face-flux, and
continuity errors; at least three spatial levels and multiple time steps; and the
expected second-order trends only after solver, temporal/spatial, and quadrature errors
are independently subordinated.

The exact discrete identity fixtures remain separate. Manufactured convergence cannot
prove bitwise conservation or SBP, while self-consistent conservation/energy tests can
pass a paired sign or indexing error. Closure requires both families. Failure to
separate solver tolerance, time error, space error, and $\delta_{\rm chain}^Q$ is **not
resolved**, not an order pass.
