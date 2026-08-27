# Candidate H Continuum Specification

Status: **H1 continuum-ready for a discrete-invariant specification; not implementation
or production selection**

Candidate H is the viscous-dominated closure inside the
[Closed Saturated Thin-Gap Cell](../../adr/0006-closed-saturated-thin-gap-cell.md).
All symbols, phase/pigment equations, boundary conditions, source semantics, and
nondimensional groups come from the [common continuum contract](common-continuum-contract.md).
The [independent H continuum-readiness audit](review-h-continuum-readiness.md)
reproduces the project variation, conservation, pressure, and formal energy identities
and records the H1 disposition. This document does not select H for production, a grid,
a time method, or a pressure solver.

## 1. Native state and closure statement

The native continuum unknowns are

$$
p(\boldsymbol x,t),\quad \phi(\boldsymbol x,t),\quad
\mu(\boldsymbol x,t),\quad a_{ik}(\boldsymbol x,t),
$$

with prescribed $b$ and derived
$\boldsymbol F,q_i,\boldsymbol F_i,\bar{\boldsymbol u}$. Candidate H has no independent
momentum state.

| H-specific symbol | Rank/range | Meaning | SI unit |
| --- | --- | --- | --- |
| $K_H>0$ | scalar | areal Darcy mobility | $\mathrm{m^3\,(Pa\,s)^{-1}}$ |
| $\mathcal E_H$ | scalar | interface plus gravitational free energy | $\mathrm J$ |
| $\chi_b$ | scalar | conjugate of the chosen reduced free energy to prescribed gap at fixed $q_1$; not complete plate traction | $\mathrm{Pa}$ |
| $\mathcal D_H,\mathcal D_\phi\ge0$ | scalars | Darcy-drag and phase-diffusion power losses | $\mathrm W$ |
| $\mathcal W_f,\mathcal W_b,\mathcal W_S$ | signed scalars | body-force, gap-actuation, and material-source power | $\mathrm W$ |

For no-slip parallel plates and an instantaneously developed parabolic gapwise profile,
the classical Hele-Shaw permeability gives the areal mobility

$$
K_H(b,\phi)=\frac{b^3}{12\eta(\phi)}.
$$

**SOURCE RESULT / PROJECT ADAPTATION.** The $b^2/(12\eta)$ velocity permeability is the
standard low-inertia parallel-plate result, and variable fixed depth enters a
depth-averaged mobility in
[Thompson, Juel, and Hazel](https://doi.org/10.1017/jfm.2014.100). Their problem is a
sharp air finger in a fixed topography. The project's local time-dependent $b$, diffuse
two-liquid interface, and volume-neutral plate work are adaptations.

The Candidate H force balance is

$$
K_H^{-1}\boldsymbol F
+\nabla p+\phi\nabla\mu-\boldsymbol f=\boldsymbol 0,
$$

or

$$
\boxed{
\boldsymbol F=-K_H
\left(\nabla p+\phi\nabla\mu-\boldsymbol f\right).
}
$$

Here $\mu=\mu_\Gamma+\Delta\rho\Phi$. Hence the phase-dependent gravity force in the
balance is $\Delta\rho\phi\boldsymbol g$, while the common
$\rho_0\boldsymbol g$ component has already been absorbed into $p$. The capillary
convention is $-\phi\nabla\mu_\Gamma$; replacing it by
$\mu_\Gamma\nabla\phi$ requires the matching pressure shift and is not a second force.

The dimensions close:
$K_H^{-1}\boldsymbol F$, $\nabla p$, $\phi\nabla\mu$, and $\boldsymbol f$ are all
$\mathrm{N\,m^{-3}}$.

## 2. Complete Candidate H equation set

The closed continuum hypothesis is

$$
b_t+\nabla\cdot\boldsymbol F=0,
$$

$$
\boldsymbol F=-\frac{b^3}{12\eta(\phi)}
\left(\nabla p+\phi\nabla\mu-\boldsymbol f\right),
$$

$$
\partial_t(b\phi)
+\nabla\cdot\left(\phi\boldsymbol F-bM(\phi)\nabla\mu\right)=S_1,
$$

$$
\mu=\frac{\gamma}{c_W}
\left[
\frac{W'(\phi)}{\ell}
-\frac{\ell}{b}\nabla\cdot(b\nabla\phi)
\right]
+\Delta\rho\Phi,
$$

$$
q_1=b\phi,\qquad q_0=b(1-\phi),
$$

$$
\boldsymbol F_1=\phi\boldsymbol F-bM\nabla\mu,\qquad
\boldsymbol F_0=(1-\phi)\boldsymbol F+bM\nabla\mu,
$$

$$
S_0=-S_1,
$$

plus, for each supported pigment,

$$
\partial_t a_{ik}
+\nabla\cdot\left(c_{ik}\boldsymbol F_i
-q_iD_{ik}\nabla c_{ik}\right)=R_{ik},
\qquad a_{ik}=q_ic_{ik}.
$$

This is a **PROJECT DERIVATION**. The fixed-gap Darcy-Cahn-Hilliard structure and an
energy-dissipative fixed-domain formulation are supported by
[Feng and Wise](https://doi.org/10.1137/110827119); unequal-density fixed-gap
Hele-Shaw-Cahn-Hilliard structure is supported by
[Dedè, Garcke, and Lam](https://doi.org/10.1007/s00021-017-0334-5). Neither paper
establishes the boxed moving-gap system.

## 3. Pressure closure and boundary compatibility

Combining Darcy closure with moving-gap continuity gives the instantaneous pressure
problem

$$
\nabla\cdot\left[
K_H(\nabla p+\phi\nabla\mu-\boldsymbol f)
\right]=b_t
$$

with

$$
K_H(\nabla p+\phi\nabla\mu-\boldsymbol f)\cdot\boldsymbol n=0,
\qquad
\int_\Omega p\,dA=0.
$$

Its Neumann compatibility condition is exactly
$\int_\Omega b_t\,dA=0$. This is why a uniform expansion, contraction, or unpaired pull
cannot be repaired by pressure in the closed apparatus.

The phase, chemical-potential, pigment, and neutral-wetting no-flux conditions are those
in the common contract. No reservoir pressure or boundary composition is present.

## 4. Formal phase and mass balances

Integrating the phase equations over the closed domain gives

$$
\frac{d}{dt}\int_\Omega q_1\,dA=\int_\Omega S_1\,dA,
\qquad
\frac{d}{dt}\int_\Omega q_0\,dA=-\int_\Omega S_1\,dA.
$$

Their sum is the prescribed constant gap volume. With affine density,

$$
\frac{d}{dt}\int_\Omega b\rho\,dA
=\Delta\rho\int_\Omega S_1\,dA.
$$

Thus each liquid inventory is an exact invariant only when its integrated exchange
source vanishes. Bounds on $\phi$ and pigment concentration are mandatory later
diagnostics, not consequences of these integral balances.

## 5. Formal free-energy, work, and dissipation balance

Define total conservative free energy

$$
\mathcal E_H
=\mathcal E_\Gamma
+\int_\Omega\left(\rho_0 b+\Delta\rho q_1\right)\Phi\,dA.
$$

For simultaneous variations of $q_1=b\phi$ and prescribed $b$, the variational chain
rule for the chosen reduced free energy gives

$$
\frac{d\mathcal E_H}{dt}
=\int_\Omega \mu\,\partial_tq_1\,dA
+\int_\Omega\chi_b b_t\,dA,
$$

where the gap conjugate of that reduced energy at fixed $q_1$ is

$$
\chi_b=e_\Gamma-\phi\mu_\Gamma+\rho_0\Phi
\quad [\chi_b]=\mathrm{Pa}.
$$

Using the phase equation, no-flux conditions, Darcy balance, and
$\nabla\cdot\boldsymbol F=-b_t$ yields the formal identity

$$
\mathcal D_H=\int_\Omega K_H^{-1}|\boldsymbol F|^2\,dA,
$$

$\mathcal D_\phi=\int_\Omega bM|\nabla\mu|^2dA$ is the shared phase-diffusion
dissipation defined in the common contract.

$$
\boxed{
\frac{d\mathcal E_H}{dt}
+\mathcal D_H+\mathcal D_\phi
=\mathcal W_f+\mathcal W_b+\mathcal W_S,
}
$$

with

$$
\mathcal W_f=\int_\Omega\boldsymbol f\cdot\boldsymbol F\,dA,
$$

$$
\boxed{
\mathcal W_b=\int_\Omega(\chi_b-p)b_t\,dA,
}
$$

$$
\mathcal W_S=\int_\Omega\mu S_1\,dA.
$$

All terms have units watts. The mechanical pressure contribution from the moving plates
within this reduced identity is $-\int p b_t dA$;
$\int\chi_b b_t dA$ accounts for changing the gap weight of interface and common
gravitational energy. Because $\int b_t dA=0$, the pressure work is invariant under an
additive pressure gauge.

This is a **formal balance**, not an existence proof and not a discrete energy guarantee.
In particular, the constant-gap Feng-Wise law does not transfer unchanged: the local
gap creates $\chi_b b_t$, pressure work, and variable coefficients. The
[H audit](review-h-continuum-readiness.md) independently reproduces the boundary term,
signs, units, and gauge invariance. Regularity and well-posedness remain specialist
questions rather than properties established by this formal calculation.

The boxed $\mathcal W_b$ is **formal work in the chosen reduced model**. It is not a
complete physical top/bottom traction, force-displacement relation, structural law, or
actuator-power model. The declared energy omits top/bottom wall energies, transverse
meniscus curvature, contact-angle hysteresis, normal viscous traction corrections,
vertical kinetic energy, and plate/actuator mechanics. Adding any of them changes the
energy, boundary variation, or closure rather than reinterpreting $\chi_b-p$.

$\mathcal W_S=\int\mu S_1dA$ likewise records only the change of the declared reduced
free and gravitational energy caused by material exchange. It is not complete physical
source power for converting, injecting, or removing immiscible liquids. Closed-energy
tests set $S_i=0$; any authored exchange requires a separate external ledger for mass,
chemistry/enthalpy, source apparatus, and incoming energy.

For fixed $b$, zero source, and no nonconservative force, the right side vanishes after
including conservative gravity in $\mathcal E_H$. Darcy drag and CH diffusion then make
$\mathcal E_H$ nonincreasing.

## 6. Prescribed gap actuation

Candidate H treats plate shape as an external history, not a structural unknown. A
smooth, shallow, sufficiently slow, volume-neutral local press/lift generates the
reduced pressure needed to satisfy $\nabla\cdot\boldsymbol F=-b_t$. The controller's
formal reduced-model ledger supplies or receives $\mathcal W_b$; this is not a prediction
of physical actuator effort. H does not model:

- plate inertia, elasticity, or force-displacement feedback;
- individual top/bottom wall motion or complete normal/tangential plate traction;
- vertical kinetic energy induced by moving plates;
- top/bottom wall free energy, transverse meniscus curvature, or contact-angle
  hysteresis;
- fluid entry, cavitation, or gas when a plate lifts;
- unpaired or global gap change; or
- a wall-film/contact-angle correction to the $b^3/12\eta$ permeability; or
- sharp, creased, step-like, point-like, instantaneous, or rapid local plate
  deformation.

[Savina, Akinyemi, and Savin](https://doi.org/10.1088/1751-8121/aa9adc) and
[Zheng, Kim, and Stone](https://doi.org/10.1103/PhysRevLett.115.174501) establish
gap-rate effects only in their spatially uniform/global, sharp-interface, source-fed
geometries. They do not establish this local closed actuation law.

## 7. Regime assumptions and limiting behavior

Kinematic admissibility under the common contract is necessary but insufficient for
variable-gap H. The H envelope admits only $b$ that remains positive, volume-neutral,
and spatially and temporally smooth enough for the displayed derivatives, variational
chain rule, and local parabolic profile:

$$
b\ge b_->0,
\qquad
\int_\Omega b_t\,dA=0.
$$

Candidate H is credible only while the neglected inertia and gapwise-profile corrections
are asymptotically small. With the common reference scales, require evidence for

$$
\delta=\frac{B}{L}\ll1,
\qquad
\delta G_b=\|\nabla b\|_\infty\ll1,
$$

$$
I_c=\frac{\rho_rUB^2}{\eta_rL}\ll1,
\qquad
I_t=\frac{\rho_rB^2}{\eta_rT}\ll1.
$$

The gap must vary slowly enough in plane and time for a local parabolic profile to remain
a defensible leading-order closure. This specification assigns no universal cutoff;
the mathematical derivation and later sensitivity evidence must establish an admissible
envelope. Viscosity ratio, density ratio, $Ca$, $Bo_\Delta$, $Cn$, $Pe_\phi$, gap
amplitude, slope, and rate also remain explicit rather than hidden tuning axes.
Sharp steps, creases, point-like presses, instantaneous changes, and rapid
small-footprint presses are inadmissible even when volume-neutral. A smooth local press
paired with distributed lift remains a research target; apparatus and sensitivity
evidence must establish its allowable amplitude, slope, and rate.

At fixed gap $b=B$,

$$
\nabla\cdot\bar{\boldsymbol u}=0,
\qquad
\bar{\boldsymbol u}
=-\frac{B^2}{12\eta(\phi)}
(\nabla p+\phi\nabla\mu-\boldsymbol f),
$$

which is the intended fixed-gap Darcy-CH limit. At $\gamma\to0$, capillary restoration
vanishes but phase transport remains declared. At $M\to0$, phase diffusion vanishes;
the resulting material-interface limit is formal and may lose diffuse-interface
relaxation or regularity.

## 8. Capabilities and known exclusions

Within its stated regime H can represent as research hypotheses:

- pressure-driven two-liquid rearrangement in a saturated thin gap;
- smooth, shallow, sufficiently slow volume-neutral squeeze/lift displacement with
  strong $b^3$ mobility variation;
- viscosity- and density-contrast response;
- capillary relaxation, interface stretching, and diffuse immediate coalescence;
- quasi-static reversal and cessation; and
- carrier-consistent pigment transport.

These are hypotheses until later numerical and apparatus evidence exists. Classical
viscous fingering depends on geometry, capillary number, viscosity contrast, and
wetting-film corrections
([Saffman and Taylor](https://doi.org/10.1098/rspa.1958.0085);
[Park and Homsy](https://doi.org/10.1017/S0022112084000367)); those sharp displacement
results do not predict this closed diffuse cell's morphology.

H cannot credibly produce, as physical consequences of this closure:

- inertial overshoot, oscillation, or ballistic impulse response;
- persistent lateral momentum or inertia-driven vortical motion after forcing stops;
- high-Reynolds-number shear instability;
- physically predictive drainage-film timing, sub-grid breakup, or microdroplets;
- free-surface waves, liquid-air refraction, gas bubbles, or cavitation;
- plate compliance or reservoir-fed pull; or
- vertical wall films, layer order, and non-neutral top/bottom wetting.

An artistic renderer may shape the represented liquid-liquid meniscus response, but it
must not turn these exclusions into physical H claims.

## 9. Candidate H continuum tests

In addition to every common test, specialist review should evaluate these exact or
limiting statements before discretization:

| Test | Candidate H expectation |
| --- | --- |
| Homogeneous fixed-gap pressure forcing | Darcy flux scales as $B^3/\eta$; the closed domain admits only compatible forcing |
| Homogeneous moving-gap phase | pressure flux satisfies $\nabla\cdot\boldsymbol F=-b_t$ while $\phi$ remains uniform |
| Fixed-gap unforced equilibrium | $\boldsymbol F=0$, spatially constant generalized $\mu$, and nonincreasing formal energy |
| Density-matched tilt | gravity absorbed into pressure; $\boldsymbol F=0$ from tilt alone |
| Gap cycle | exact continuum volume/phase return when the state is reversible; formal reduced-model work is recorded; any hysteresis arises from dissipation, phase evolution, or forcing, not volume creation or a claimed plate-traction law |
| Low-inertia reduction of M | an accepted M closure must reduce to the same H force balance, including $12\eta/b$ wall drag and identical capillary convention |

No numerical tolerance, manufactured field, grid, or solver is selected here.

## 10. Source-to-equation provenance

| H element | Primary basis | Disposition |
| --- | --- | --- |
| $b^3/(12\eta)$ areal mobility | classical Hele-Shaw asymptotics; fixed variable-depth use in [Thompson et al.](https://doi.org/10.1017/jfm.2014.100) | adopted locally under shallow, low-inertia assumptions; moving $b$ is adapted |
| Moving-gap continuity | [Savina et al.](https://doi.org/10.1088/1751-8121/aa9adc) | adapted from uniform $b(t)$ with sources to local volume-neutral $b(x,y,t)$ and closed boundary |
| Darcy-CH coupling/energy structure | [Feng and Wise](https://doi.org/10.1137/110827119) | fixed-gap structure adopted; gap weighting and work newly derived |
| Unequal-density volume-averaged phase flow | [Dedè et al.](https://doi.org/10.1007/s00021-017-0334-5) | density-flux principle compared/adapted; no moving-gap result claimed |
| Mobility/interface asymptotics | [Magaletti et al.](https://doi.org/10.1017/jfm.2012.461) | comparison only; no universal project scaling adopted |
| Immediate diffuse merger warning | [Yue et al.](https://doi.org/10.1063/1.2364144) | comparison only; no drainage prediction claimed |

## 11. Viability disposition

| Question | Candidate H disposition |
| --- | --- |
| Closed at continuum level? | **H1 formal yes.** The independent audit reproduces the state, equations, boundary/gauge data, phase/pigment fluxes, source budgets, pressure compatibility, and narrowed formal energy/work identity. |
| Required project derivations | Gap-weighted chemical potential, local moving-gap pressure problem, and $\chi_b-p$ reduced-model work term; independently reproduced in the H audit. |
| Formal invariants | Gap volume; phase and pigment source budgets; summed phase/gap closure; mixture-mass budget. |
| Energy accounting | Darcy drag and phase diffusion dissipate in the formal model; body force, reduced gap work, and reduced material-exchange energy are recorded. Complete plate traction and physical source power are not claimed. |
| Remaining mathematical questions | Well-posedness under local $b$; weak-chain-rule regularity; evidence-based amplitude/slope/rate envelope; viscosity interpolation sensitivity; top/bottom wetting/transverse curvature; physical plate traction; physical source-energy convention. |
| Human specialist questions | Is the local parabolic closure valid for the intended $A_b,G_b,R_b$ envelope? What moving-wall, transverse-curvature, wetting, and physical-traction terms survive a consistent three-dimensional reduction? |
| Ready for discrete-invariant specification? | **Yes under H1, within the narrowed formal contract.** This permits the next research specification only; it is not implementation authorization, bake-off eligibility, a numerical result, or solver selection. |
