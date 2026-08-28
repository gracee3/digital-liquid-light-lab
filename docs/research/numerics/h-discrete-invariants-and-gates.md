# Candidate H Discrete Invariants and Gates

Status: **equation-level acceptance contract; no numerical result, implementation,
universal tolerance, or production authorization**

The state, placement, operators, and boundary rules are fixed by
[H discrete state and operators](h-discrete-state-and-operators.md). The reference time
levels are fixed by [H time coupling and solves](h-time-coupling-and-solves.md). This
document demonstrates what follows in exact discrete algebra and defines what a computed
run must measure when algebraic solves and arithmetic are inexact.

The demonstrations use schedule R and abbreviate

$$
F=F^m,\quad \mu=\overline\mu^m,\quad p=p^m,\quad
\chi_b=\overline\chi_b^m,\quad S_i=S_i^m.
$$

Every statement assumes an admitted positive gap, symmetric positive $K_f$, nonnegative
$\beta_f$, one shared oriented face flux, and the declared closed boundary. It does not
assert pointwise phase or pigment bounds.

## 1. Global gap-volume compatibility

The discrete prescribed history is permitted only if every interval satisfies

$$
\boxed{
\langle1,b^{n+1}-b^n\rangle_C=0.
}
$$

Telescoping over $n$ gives

$$
\langle1,b^N\rangle_C=\langle1,b^0\rangle_C
$$

for every permitted history, not only for a completed actuation cycle. The reference
test traces build their spatial shape with an exactly zero discrete weighted mean. An
arbitrary sampled continuum function whose analytic integral is zero is not automatically
a permitted discrete trace; its cell-average sum must pass before a pressure solve.

If exact moving-gap continuity holds cellwise,

$$
\delta_tb+D_hF=0,
$$

then summing it gives

$$
\langle1,\delta_tb\rangle_C+\langle1,D_hF\rangle_C=0.
$$

Each interior face occurs twice with opposite signs and each perimeter flux is zero, so
$\langle1,D_hF\rangle_C=0$. The pressure compatibility condition is therefore necessary,
and the finite-volume continuity equation cannot create or destroy the missing volume.

An incompatible history is rejected. Subtracting a mean inside the pressure solve would
change the commanded apparatus trace and is prohibited.

## 2. Exact local moving-gap continuity

The accepted pressure/flux block must satisfy in every cell

$$
\boxed{
r_{b,C}=\delta_tb_C+(D_hF)_C=0.
}
$$

The volume change over cell $C$ is

$$
|C|(b_C^{n+1}-b_C^n)
=-\Delta t\sum_{f\subset\partial C}s_{Cf}A_fF_f,
$$

which is the finite-volume control-volume statement without a pointwise approximation
to $\nabla\cdot F$. It uses the same accepted $F_f$ subsequently stored in both phase
fluxes. In computation, $r_b$ is retained as a field as well as reduced norms; reporting
only its global sum is insufficient because local positive and negative defects can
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

When $q_i=0$, admissibility requires $a_{ik}=0$ and the carrier diffusion coefficient
vanishes. There is no silent concentration value, cross-phase transfer, or replacement
carrier.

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

The pressure equation is

$$
A_{K,h}p
=-\delta_tb+D_h\left[K_f(\widehat\phi G_h\mu-f)\right],
\qquad A_{K,h}=-D_h(K_fG_h).
$$

Its right side has mean

$$
-\langle1,\delta_tb\rangle_C
+\left\langle1,D_h[K_f(\widehat\phi G_h\mu-f)]\right\rangle_C=0
$$

for an admitted trace. As fixed in the pressure specification, the split divergence is
assembled on the active interior faces and therefore cancels pairwise; the physical
combined boundary flux is prescribed zero. $A_{K,h}$ is symmetric positive
semidefinite, and its nullspace on the connected grid is exactly the constants. The
mean-zero gauge therefore supplies a unique pressure in the quotient space.

For any spatial constant $c$,

$$
G_h(p+c)=G_hp,
$$

so $F$, both phase fluxes, and every transported amount are gauge independent. The
formal pressure work is also invariant:

$$
-\langle p+c,\delta_tb\rangle_C
=-\langle p,\delta_tb\rangle_C
-c\langle1,\delta_tb\rangle_C
=-\langle p,\delta_tb\rangle_C.
$$

The gauge test must compare fluxes and work, not raw pressure arrays.

## 9. Fixed-gap energy decay

The AVF chain rule gives

$$
\frac{E_h^{n+1}-E_h^n}{\Delta t}
=\langle\mu,\delta_tq_1\rangle_C
+\langle\chi_b,\delta_tb\rangle_C.
$$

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

This is the selected scheme's exact-discrete algebra, not a claim that an unconverged
nonlinear solve, quadrature approximation, or another schedule decays energy.

## 10. Moving-gap energy/work residual

Keeping every term in the preceding derivation gives

$$
\boxed{
\begin{aligned}
\frac{E_h^{n+1}-E_h^n}{\Delta t}
&+\|F\|_{K^{-1},F}^2
+\|G_h\mu\|_{\beta,F}^2\\
&=\langle f,F\rangle_F
+\langle\chi_b-p,\delta_tb\rangle_C
+\langle\mu,S_1\rangle_C.
\end{aligned}}
$$

Define

$$
W_f=\langle f,F\rangle_F,
\qquad
W_b=\langle\chi_b-p,\delta_tb\rangle_C,
\qquad
W_S=\langle\mu,S_1\rangle_C.
$$

The computed signed budget residual is

$$
\boxed{
r_E=\frac{E_h^{n+1}-E_h^n}{\Delta t}
+D_H+D_\phi-W_f-W_b-W_S,
}
$$

where $D_H=\|F\|_{K^{-1},F}^2$ and
$D_\phi=\|G_h\mu\|_{\beta,F}^2$. Report $r_E$ and its components at every step and
integrated over the trace. A nonzero AVF quadrature chain defect is separately reported,
not reassigned to $W_b$.

No sign is required of $E_h^{n+1}-E_h^n$ while $b$ changes. The only required statement
is closure of the formal reduced-model budget within the predeclared numerical threshold.
$W_b$ is not complete physical plate traction or actuator power, and $W_S$ is not complete
physical source energy.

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
| Local moving-gap residual | $\varepsilon_b=\|\delta_tb+D_hF\|_C/[\|\delta_tb\|_C+\|D_hF\|_C+(B/T_r)|\Omega|^{1/2}]$ |
| Gap inventory | $\varepsilon_V^n=|\langle1,b^n-b^0\rangle_C|/Q_r$ |
| Cell closure | $\varepsilon_\Sigma^\infty=\|q_0+q_1-b\|_{\infty,C}/B$ and $\varepsilon_\Sigma^1=\|q_0+q_1-b\|_{1,C}/Q_r$ |
| Phase budget | $\varepsilon_{Q_i}^n=|\mathcal I_h(q_i^n)-\mathcal I_h(q_i^0)-\sum_{r<n}\Delta t_r\mathcal I_h(S_i^r)|/Q_r$ |
| Mixture-mass budget | residual of $\Delta\mathcal I_h(b\rho)-\Delta\rho\sum\Delta t\mathcal I_h(S_1)$ divided by a declared positive mass scale |
| Pigment budget | $\varepsilon_{A_{ik}}^n=|\mathcal I_h(a_{ik}^n)-\mathcal I_h(a_{ik}^0)-\sum\Delta t\mathcal I_h(R_{ik})|/A_{ik,r}$ |
| Pressure compatibility | $|\langle1,\delta_tb\rangle_C|/[\|\delta_tb\|_{1,C}+(B/T_r)|\Omega|]$ |
| Pressure gauge | $|\langle1,p\rangle_C|/(P_r|\Omega|)$ |
| Pressure equation | norm of the mean-free elliptic residual divided by the sum of its nondimensional assembled-term norms plus one reference norm |
| Darcy equation | $\|K^{-1}F+G_hp+\widehat\phi G_h\mu-f\|_F/[(P_r/L)|\Omega|^{1/2}]$ after consistent nondimensionalization |
| Carrier flux | $\|r_{H,ik}\|_F/[\|H_{ik}\|_F+\|c^{\rm up}F_i\|_F+\|\lambda G_hc\|_F+H_{ik,r}|\Omega|^{1/2}]$ |
| Energy/work | $\varepsilon_E=|r_E|/[|\Delta E/\Delta t|+D_H+D_\phi+|W_f|+|W_b|+|W_S|+E_r/T_r]$ |
| Chain rule | $|r_{\rm chain}|/[|\Delta E/\Delta t|+|\langle\mu,\delta_tq\rangle|+|\langle\chi_b,\delta_tb\rangle|+E_r/T_r]$ |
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
- $\langle1,b^{n+1}-b^n\rangle_C$ satisfies the preregistered compatibility threshold;
- the trace generator and discrete cell averages are recorded;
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

1. gap trace passes admission and compatibility;
2. all nonlinear/linear block residuals pass before iteration limits;
3. pressure gauge, local continuity, phase balance, and discrete-gradient relation pass;
4. no value or coefficient is nonfinite or outside its required algebraic domain;
5. phase and pigment bounds/support diagnostics are evaluated on the unaltered candidate
   state;
6. energy/work and source/inventory ledgers pass their applicable gates; and
7. either the whole state is committed or the exact previous state is retained and the
   failure propagates.

Silent clipping is never a recovery. A future conservative limiter or redistribution is
an explicit additional method and must report transferred amount, donor/receiver cells,
effect on $q_0+q_1=b$, pigment support, and the energy/work residual before and after.

## 16. Gate matrix and interpretation

| Gate family | Pass evidence | Failure interpretation |
| --- | --- | --- |
| Trace/gap | admitted smooth history; compatibility and local $r_b$ pass | input regime, trace generation, pressure, or shared-flux failure, kept distinct |
| Phase closure/inventory | both closure norms and both source-corrected inventories pass | discretization/solve/correction failure; appearance cannot offset it |
| Pressure | compatibility, native residual, mean gauge, and shifted-gauge flux/work comparison pass | incompatible input or pressure/nullspace failure |
| Bounds/support | extrema, violation amounts, carrier support, and correction ledger satisfy preregistered rule | numerical bound/support failure; no clipping pass |
| Pigment | source-corrected inventory and complete carrier-flux defect pass | pigment discretization or carrier inconsistency |
| Fixed-gap energy | every accepted unforced/source-free step is nonincreasing within the decomposed residual gate | method/solve/chain failure; an occasional later decrease does not repair a growing step |
| Moving-gap work | signed stepwise and cumulative reduced-model budget closes; no monotonicity required | chain, pressure work, coupling, solver, or trace-accounting failure |
| Equilibrium/rest | parasitic flux, state drift, energy drift, and nonfinite diagnostics pass | numerical equilibrium or stopping failure |
| Refinement/sensitivity | declared observables and residuals show a bounded, interpretable trend | not resolved; do not claim a meaningful droplet/filament scale |
| Failure propagation | incompatible, nonfinite, or unconverged step commits no partial state and produces reason-coded evidence | implementation-control failure |

Possible statuses are **pass**, **fail**, **not evaluated**, **not applicable**, and **not
resolved**. Missing evidence is never a pass. Gate results are numerical evidence only
for the recorded grid, time step, precision, schedule, tolerances, parameters, commit,
and hardware/software stack; they are not production or physical-apparatus validation.
