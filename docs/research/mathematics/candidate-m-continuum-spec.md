# Candidate M Continuum Specification

Status: **not closed at continuum level; blocked before discrete-invariant specification**

Candidate M is the proposed variable-gap depth-averaged momentum family inside the
[Closed Saturated Thin-Gap Cell](../../adr/0006-closed-saturated-thin-gap-cell.md).
It uses the [common continuum contract](common-continuum-contract.md), including the
conditional shared gap-weighted Cahn-Hilliard model. This document attempts the bounded
derivation requested by the roadmap. It does not label M as Navier-Stokes, Brinkman, or
unsteady Hele-Shaw, because no one derived closure below yet supports such a name.

## 1. Non-negotiable conservative variables

Let

$$
\boldsymbol F=b\bar{\boldsymbol u},
\qquad
m=b\rho(\phi),
\qquad
\boldsymbol P=m\bar{\boldsymbol u}.
$$

$\boldsymbol P$ is the conserved planar momentum per footprint area and has units
$\mathrm{kg\,m^{-1}\,s^{-1}}$. The phase-diffusion mass flux is not optional:

$$
\boldsymbol G=\rho\boldsymbol F+\Delta\rho\boldsymbol j
=b\rho\bar{\boldsymbol u}+\Delta\rho\boldsymbol j,
$$

$$
\partial_t m+\nabla\cdot\boldsymbol G=\Delta\rho S_1.
$$

**SOURCE RESULT / PROJECT ADAPTATION.** Fixed-domain unequal-density diffuse-interface
models require a diffusive mass flux in momentum transport for thermodynamic or kinetic-
energy consistency
([Abels, Garcke, and Grün](https://doi.org/10.1142/S0218202511500138);
[Mirjalili and Mani](https://doi.org/10.1016/j.jcp.2020.109918)). Neither source derives
the gap-integrated $m$, local moving-gap flux $\boldsymbol G$, wall drag, or plate work.

The pressure is a Lagrange multiplier enforcing

$$
\boxed{
b_t+\nabla\cdot(b\bar{\boldsymbol u})=0.
}
$$

It is not an equation of state. The gauge is $\int_\Omega p\,dA=0$, and
$\bar{\boldsymbol u}\cdot\boldsymbol n=0$ at the closed perimeter. Volume neutrality
is the compatibility condition.

| M-specific symbol | Rank/range | Meaning | SI unit |
| --- | --- | --- | --- |
| $\boldsymbol P$ | planar vector | conservative areal momentum | $\mathrm{kg\,m^{-1}\,s^{-1}}$ |
| $\boldsymbol D$ | symmetric planar tensor | mean in-plane strain rate | $\mathrm{s^{-1}}$ |
| $\boldsymbol\tau_\parallel$ | symmetric planar tensor | mean in-plane viscous stress | $\mathrm{Pa}$ |
| $C_D>0$ | scalar | wall-drag profile coefficient | $1$ |
| $\boldsymbol R_P$ | planar vector | externally accounted areal momentum source | $\mathrm{N\,m^{-2}}$ |
| $\beta,\theta>0$ | scalars | second and third normalized gap-profile moments | $1$ |
| $\mathcal K_M\ge0$ | scalar | mean-field kinetic energy | $\mathrm J$ |
| $\mathcal W_{S,M}$ | signed scalar | material-exchange contribution to total power | $\mathrm W$ |

## 2. Terms that any acceptable M must reconcile

For a planar tensor use

$$
\boldsymbol D(\bar{\boldsymbol u})
=\tfrac12\left(\nabla\bar{\boldsymbol u}
+\nabla\bar{\boldsymbol u}^{T}\right),
\qquad
\boldsymbol\tau_\parallel=2\eta(\phi)\boldsymbol D(\bar{\boldsymbol u}).
$$

A candidate depth-integrated momentum equation must state, rather than mix implicitly:

- the convective profile/momentum-flux coefficient;
- the in-plane stress profile coefficient;
- the plate-drag coefficient and any unsteady memory;
- how changing $b$ modifies the assumed gapwise profile and vertical velocity;
- whether sloping/moving plates deliver planar momentum beyond pressure work;
- the same mass flux $\boldsymbol G$ in phase mass and momentum transport;
- the $-b\phi\nabla\mu$ capillary/differential-gravity force convention;
- the source momentum associated with $S_1$; and
- a kinetic-plus-free-energy budget.

The leading-order depth-integrated force terms have consistent units
$\mathrm{N\,m^{-2}}$:

$$
-b\nabla p,\qquad
\nabla\cdot(b\boldsymbol\tau_\parallel),qquad
-\frac{C_D\eta}{b}\bar{\boldsymbol u},qquad
-b\phi\nabla\mu,qquad
b\boldsymbol f.
$$

$C_D$ is dimensionless. The fixed-gap parabolic Stokes profile gives $C_D=12$. That
coefficient alone does not determine the inertial profile closure.

$\boldsymbol R_P$ denotes an externally accounted areal momentum source and has units
$\mathrm{N\,m^{-2}}$. It is zero unless a material-exchange momentum convention is
explicitly active.

## 3. M1: unit-shape-factor, formally energy-compatible mean closure

Define the convective tensor explicitly by

$$
(\bar{\boldsymbol u}\otimes\boldsymbol G)_{ij}
=\bar u_iG_j.
$$

The simplest conservative mean-field hypothesis is

$$
\boxed{
\partial_t\boldsymbol P
+\nabla\cdot(\bar{\boldsymbol u}\otimes\boldsymbol G)
=-b\nabla p
+\nabla\cdot(b\boldsymbol\tau_\parallel)
-\frac{12\eta}{b}\bar{\boldsymbol u}
-b\phi\nabla\mu
+b\boldsymbol f+\boldsymbol R_P.
}
\tag{M1}
$$

Together with the common moving-gap, phase, chemical-potential, and pigment equations,
M1 is algebraically conservative. Its no-penetration boundary is supplemented by zero
tangential traction,

$$
\bar{\boldsymbol u}\cdot\boldsymbol n=0,
\qquad
(b\boldsymbol\tau_\parallel\boldsymbol n)\cdot\boldsymbol t=0,
$$

$\boldsymbol t$ is either choice of unit tangent, so the side boundary does no unrecorded
tangential work. This is a project baseline, not a claim that a physical sidewall is
slip-free; a resolved sidewall boundary layer or
no-slip condition would be a different closure and a separate fairness variable.

### M1 formal energy identity

For $S_1=0$ and $\boldsymbol R_P=0$, define

$$
\mathcal K_M=\int_\Omega\frac12m|\bar{\boldsymbol u}|^2\,dA.
$$

Because M1 transports momentum with exactly the mixture mass flux $\boldsymbol G$,
dotting M1 with $\bar{\boldsymbol u}$ and adding the common phase/free-energy balance
formally gives

$$
\boxed{
\frac{d}{dt}(\mathcal K_M+\mathcal E_H)
+\int_\Omega 2b\eta|\boldsymbol D|^2\,dA
+\int_\Omega\frac{12\eta}{b}|\bar{\boldsymbol u}|^2\,dA
+\int_\Omega bM|\nabla\mu|^2\,dA
=\mathcal W_f+\mathcal W_b.
}
$$

Here

$$
\mathcal W_f=\int_\Omega b\boldsymbol f\cdot\bar{\boldsymbol u}\,dA,
\qquad
\mathcal W_b=\int_\Omega(\chi_b-p)b_t\,dA,
$$

and $\mathcal E_H,\chi_b$ are defined in the
[H specification](candidate-h-continuum-spec.md). The pressure work is
$-\int p b_t dA$ because
$\nabla\cdot(b\bar{\boldsymbol u})=-b_t$. The capillary work
$-b\phi\bar{\boldsymbol u}\cdot\nabla\mu$ cancels the advective contribution in the
phase free-energy rate. Each displayed integral has units watts.

If stress, wall drag, phase diffusion, forcing, gap motion, and sources are all removed,
the written M1 transport conserves its mean kinetic-plus-interface energy formally.
With the physical positive viscosity and mobility retained, the displayed stress, drag,
and phase terms dissipate it. This statement concerns M1's equation algebra, not the
validity of its gapwise profile assumption.

With material exchange, the formal source contribution becomes

$$
\mathcal W_{S,M}
=\int_\Omega\left[
\mu S_1+\bar{\boldsymbol u}\cdot\boldsymbol R_P
-\frac12|\bar{\boldsymbol u}|^2\Delta\rho S_1
\right]dA.
$$

An exchange convention must prescribe $\boldsymbol R_P$ and the associated incoming or
converted kinetic energy. For example, preserving local velocity under a density change
would use $\boldsymbol R_P=\Delta\rho S_1\bar{\boldsymbol u}$ and would add the expected
$\tfrac12|\bar{\boldsymbol u}|^2\Delta\rho S_1$ kinetic-energy change. This is not yet
selected; all closed-energy tests must set $S_1=0$.

### Why M1 is not yet justified

The unit convective shape factor makes the mean kinetic-energy algebra close. The
$12\eta\bar{\boldsymbol u}/b$ drag, however, comes from a parabolic no-slip gapwise
profile, while a unit inertial shape factor corresponds to treating the mean velocity as
if no second profile moment were required. No reviewed primary source derives this exact
combination for two unequal-density diffuse liquids under local moving $b$. M1 is a
coherent formal balance, but currently an ad hoc profile hybrid.

## 4. M2: parabolic-profile inertial closure

For the normalized parabolic profile $f(\zeta)=6\zeta(1-\zeta)$ on $0\le\zeta\le1$,

$$
\int_0^1f\,d\zeta=1,
\qquad
\beta=\int_0^1f^2\,d\zeta=\frac65,
\qquad
\theta=\int_0^1f^3\,d\zeta=\frac{54}{35}.
$$

A commonly used parabolic-profile mean-momentum form would replace the M1 convective
flux by $\beta\bar{\boldsymbol u}\otimes\boldsymbol G$:

$$
\boxed{
\partial_t\boldsymbol P
+\nabla\cdot(\beta\bar{\boldsymbol u}\otimes\boldsymbol G)
=-b\nabla p
+\nabla\cdot(b\boldsymbol\tau_\parallel)
-\frac{12\eta}{b}\bar{\boldsymbol u}
-b\phi\nabla\mu
+b\boldsymbol f+\boldsymbol R_P.
}
\tag{M2-skeleton}
$$

[Logvinov](https://doi.org/10.1016/j.actaastro.2016.02.022) discusses a hierarchy of
constant-gap depth-averaged models with in-plane inertia/stress and wall drag, and
parabolic-profile shallow averaging produces the $6/5$ momentum factor in related
confined-flow models. That source studies miscible displacement under microgravity, not
this binary diffuse, local moving-gap, closed geometry.

M2-skeleton is **not closed**. For variable $m$ and $\boldsymbol G$,

$$
\bar{\boldsymbol u}\cdot
\left[
\partial_t(m\bar{\boldsymbol u})
+\nabla\cdot(\beta\bar{\boldsymbol u}\otimes\boldsymbol G)
\right]
$$

contains the non-divergence remainder

$$
\frac{\beta-1}{2}|\bar{\boldsymbol u}|^2\nabla\cdot\boldsymbol G
$$

in addition to the M1 kinetic-energy form. Meanwhile the actual parabolic-profile
gap-integrated kinetic energy carries factor $\beta$, and its advective energy flux
depends on the third moment $\theta$, not $\beta$ alone. A one-field mean velocity does
not determine all these profile moments once $b$, density, viscosity, and actuation vary.

[Plouraboué and Hinch](https://doi.org/10.1063/1.1446884) show in a fixed-gap sharp
two-layer stability problem that inertial Hele-Shaw behavior depends on the gapwise
profile rather than following automatically from an Euler-Darcy term. Their analysis
does not supply this nonlinear moving-gap closure.

M2 therefore needs one of the following, derived as a unit:

- an additional profile-shape/moment state with evolution and dissipation;
- an asymptotic closure that supplies consistent $\beta$, energy flux, stress, drag,
  and moving-gap terms; or
- a justified memory/nonlocal wall law in the unsteady regime.

Adding a correction solely to cancel the displayed energy remainder would not constitute
a physical depth-averaging derivation.

## 5. Moving plates and geometric momentum

For pressure nearly uniform across a shallow gap, $-b\nabla p$ is the leading planar
pressure force after the pressure traction on sloping plates is accounted for. In an
inertial model, however, a prescribed local $b(\boldsymbol x,t)$ also changes:

- the vertical velocity required to satisfy plate kinematics;
- the coordinate dependence of a profile $f(z/b)$;
- gapwise kinetic energy;
- wall shear during profile development;
- planar traction from sloping moving surfaces; and
- the relative order of $b_t$, slope, convective inertia, and wall drag.

The conservative variables $m$ and $\boldsymbol P$ account algebraically for changing
areal mass, and pressure supplies the clear leading work $-\int p b_t dA$. They do not
prove that all profile-change momentum and kinetic-energy terms are negligible. Neither
M1 nor M2 has yet been derived from a three-dimensional moving-boundary problem to the
retained asymptotic order. This is an **OPEN BLOCKER**, not an implementation detail.

## 6. Fixed-gap and zero-inertia limits

At $b=B$ and $b_t=0$, both skeletons impose
$\nabla\cdot\bar{\boldsymbol u}=0$ and reduce to their respective fixed-gap mean-momentum
forms. They still differ in convective profile factor and energy semantics.

If time derivative, convection, and in-plane stress are asymptotically negligible, and
if the accepted wall coefficient is exactly $12$, either skeleton gives

$$
\frac{12\eta}{b}\bar{\boldsymbol u}
=-b(\nabla p+\phi\nabla\mu-\boldsymbol f),
$$

so

$$
\boldsymbol F=b\bar{\boldsymbol u}
=-\frac{b^3}{12\eta}
(\nabla p+\phi\nabla\mu-\boldsymbol f).
$$

This is exactly Candidate H's force law. The formal reduction is a required consistency
check, not evidence that M is valid away from the limit.

## 7. Regime parameters and admissible inertia

Both M alternatives require a shallow geometry,

$$
\delta=B/L\ll1,
\qquad
\delta G_b=\|\nabla b\|_\infty\ll1.
$$

The ratios

$$
I_c=Re_L\delta^2=\frac{\rho_rUB^2}{\eta_rL},
\qquad
I_t=\frac{\rho_rB^2}{\eta_rT}
$$

compare convective and unsteady inertia with wall drag. H occupies the
$I_c,I_t\ll1$ limit. M is intended to retain additional freedom when one or both are not
negligible, but this document cannot declare an admissible upper range until the profile
derivation is chosen. Large $Re_L$ alone does not invalidate depth averaging if
$Re_L\delta^2$ remains small; conversely, rapid actuation can invalidate an instantaneous
parabolic profile even at modest planar velocity.

In-plane viscous stress is smaller than wall drag by a nominal $O(\delta^2)$ factor away
from planar boundary layers. Retaining it while omitting profile corrections requires an
explicit asymptotic ordering. $Ca$, $We$, $Bo_\Delta$, $Cn$, $Pe_\phi$, density and
viscosity ratios, $A_b$, $G_b$, and $R_b$ have the common definitions and must remain
visible. No universal Reynolds or Womersley threshold is asserted.

## 8. Gravity, impulse, shear, and angular forcing

Physical tilt enters M through $-b\phi\nabla(\Delta\rho\Phi)$ after common-density
gravity is absorbed into pressure. Density-matched tilt is therefore a null test for
relative material motion, just as in H.

M can retain momentum after a finite mechanical impulse and can represent cessation and
reversal differently from H, but only inside the eventual profile regime. A shear force
is an explicit $b\boldsymbol f_S$. A physical rotating frame requires separately stated
centrifugal, Euler, and Coriolis terms; a conceptual angular impulse does not authorize a
silent vorticity or swirl source. Prescribed gap actuation changes $b$ and its work
ledger, not $\boldsymbol f$. Material exchange and pigment injection retain the common
source meanings.

## 9. Formal invariants and unresolved budgets

| Quantity | M1 | M2-skeleton |
| --- | --- | --- |
| Gap volume | exact prescribed invariant | exact prescribed invariant |
| Phase/gap closure | exact continuum identity | exact continuum identity |
| Phase and pigment inventories | exact source budgets | exact source budgets |
| Mixture mass | exact budget using $\boldsymbol G$ | exact budget using $\boldsymbol G$ |
| Total planar momentum | balance, not invariant: walls, drag, pressure, capillarity, and forcing exchange momentum | same, plus profile-flux ambiguity |
| Interface energy | common formal CH-b functional | common formal CH-b functional |
| Mean kinetic energy | formal identity for the written unit-factor flux | unsupported by the one-moment skeleton |
| Viscous/drag dissipation | nonnegative for written stress and $C_D=12$ | formally nonnegative, but coefficients not jointly derived |
| Phase diffusion | nonnegative formal dissipation | nonnegative formal dissipation |
| Body-force work | explicit | explicit |
| Plate work | leading $(\chi_b-p)b_t$ term; missing-profile contribution unresolved | same, with stronger profile/moment conflict |
| Exchange work | requires $\boldsymbol R_P$ and mass-energy convention | same |

The M1 energy identity is a property of the proposed equations, not evidence that those
equations are the correct depth average. The M2 gap makes the absence of a derived
profile-energy closure explicit.

## 10. Continuum tests capable of distinguishing M1 and M2

No numerical tolerance or implementation is specified.

| Test | Required continuum consequence | What it probes |
| --- | --- | --- |
| Fixed-gap single-phase impulse/decay | wall-damped mean velocity and pressure response | drag, unsteady profile, kinetic-energy coefficient |
| Fixed-gap planar shear | stress/drag balance and side condition | need for in-plane stress and sidewall closure |
| Volume-neutral single-phase press/lift | exact moving-gap continuity and pressure work | geometric momentum and profile adaptation |
| Density-matched two-phase impulse | no differential gravity; phase mass flux remains momentum-consistent | unequal-density terms removed without changing interface law |
| Unequal-density diffuse translation | $\boldsymbol G$ transports momentum, not $m\bar{\boldsymbol u}$ alone | phase-diffusion mass flux |
| Fixed-gap zero-inertia path | convergence of the continuum terms to Candidate H | H/M limiting relationship |
| Cessation/reversal | declared kinetic decay and work sign | inertia versus drag without visual scoring |
| Gap cycle with rest endpoints | closed volume, pressure/geometric work, no unaccounted energy | moving-plate closure |

## 11. Smallest work that can close M

The smallest responsible mathematical task is a specialist-reviewed depth integration
starting from one three-dimensional, two-incompressible-liquid Navier-Stokes-Cahn-
Hilliard model with:

1. no-slip plates whose prescribed separation is $b(\boldsymbol x,t)$;
2. one explicit shallow-gap ordering for $\delta,A_b,G_b,R_b,I_c,I_t,Cn$;
3. one stated gapwise velocity and vertical-velocity ansatz, or an evolved profile
   moment;
4. affine density and the same phase-diffusive mass flux as this contract;
5. integrated mass, planar momentum, and kinetic-plus-interface energy derived together;
6. fixed-gap and zero-inertia reductions; and
7. a record of every discarded boundary/profile term.

The smallest discriminating evidence question is then: for a single liquid under one
smooth volume-neutral press/lift and one impulse/decay history, which derived closure
reproduces gap-resolved pressure, mean flux, and work as $\delta$ is reduced? This may be
answered analytically, by a manufactured asymptotic solution, or by specialist-approved
gap-resolved evidence. It is closure evidence, not the H/M bake-off.

## 12. Source-to-equation provenance

| M element | Primary basis | Disposition |
| --- | --- | --- |
| Diffusive mass flux in momentum | [Abels et al.](https://doi.org/10.1142/S0218202511500138); [Mirjalili and Mani](https://doi.org/10.1016/j.jcp.2020.109918) | consistency requirement adopted; local gap multiplication adapted |
| Fixed-gap unequal-density diffuse Hele-Shaw limit | [Dedè et al.](https://doi.org/10.1007/s00021-017-0334-5) | comparison and zero-inertia target; no inertial moving-gap model borrowed |
| Constant-gap inertial/stress/drag hierarchy | [Logvinov](https://doi.org/10.1016/j.actaastro.2016.02.022) | M2 comparison only; original flow is miscible and fixed-gap |
| Profile-sensitive inertial behavior | [Plouraboué and Hinch](https://doi.org/10.1063/1.1446884) | supports blocker; no nonlinear project equation adopted |
| Moving-gap continuity | [Savina, Akinyemi, and Savin](https://doi.org/10.1088/1751-8121/aa9adc) | uniform-gap sharp result adapted to local closed gap |
| Phase force comparison | [Mirjalili, Khanwale, and Mani](https://doi.org/10.1016/j.jcp.2022.111795) | capillary-force semantics compared; CH-b variation remains project-derived |

## 13. Viability disposition

| Question | Candidate M disposition |
| --- | --- |
| Closed at continuum level? | **No.** The conservation skeleton is bounded, but no single profile closure jointly establishes inertia, drag, in-plane stress, local moving-gap terms, and energy. |
| Plausible alternatives | **M1:** unit convective factor with a clean formal mean-energy law but hybrid parabolic drag. **M2:** parabolic $6/5$ momentum factor and drag, but missing moment/energy/geometric closure. |
| Formal invariants | Gap/phase/pigment/mass budgets are available from the common contract. Momentum is a wall/force balance, not a closed invariant. |
| Energy/work accounting | M1 has a formal written identity; M2 does not. Both lack a primary-derived moving-profile/plate contribution and exchange-source convention. |
| Visual capabilities if eventually justified | lateral momentum, cessation/reversal memory, inertial deformation, and vortical response within the derived thin-gap regime; none is yet validated or scored |
| Known exclusions | free surfaces, gas/cavitation, reservoirs, global separation, particles, sub-grid topology, vertical layering, and arbitrary high-Re/3D motion |
| Human specialist questions | Which gapwise ansatz/order is defensible? Are $\beta$, $C_D$, stress, and energy moments compatible? Which moving-wall terms survive? What sidewall and source momentum laws close the budget? |
| Ready for discrete-invariant specification? | **No.** Complete the bounded depth-integration task above first. Writing a discretization now would fossilize an unreviewed continuum choice. |
