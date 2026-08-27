# Specialist Mathematical Review Checklist

Status: **review instrument for continuum mathematics; not an implementation gate or
solver scorecard**

Use this checklist with the [common continuum contract](common-continuum-contract.md),
[Candidate H specification](candidate-h-continuum-spec.md), and
[Candidate M specification](candidate-m-continuum-spec.md). The apparatus itself is
fixed by [ADR 0006](../../adr/0006-closed-saturated-thin-gap-cell.md). A reviewer may
accept, correct, or block each derivation without ranking H against M aesthetically.

## 1. Current disposition

- Candidate H: **conditionally closed**; it may proceed only after specialist acceptance
  or correction of its gap-weighted variation, local permeability regime, and plate-work
  identity.
- Candidate M: **blocked**; M1 and M2 are inequivalent profile closures, and neither has
  yet been derived as one mass-momentum-energy system under local moving gap.
- Shared interface: **conditional recommendation for CH-b**, not preselection by
  implementation convenience.
- Next stage: discrete-invariant specification is permissible for H only after the H
  continuum conditions close, and for M only after the explicit M blocker closes. This
  does not authorize a one-candidate bake-off.

## 2. Explicit blocking criteria

Mark the affected candidate **not ready for discretization** if any of these holds:

- an equation is dimensionally inconsistent or uses an undefined/rank-ambiguous symbol;
- the two phase equations do not sum exactly to
  $b_t+\nabla\cdot\boldsymbol F=0$;
- $S_0+S_1\ne0$ for a permitted material-exchange action;
- pressure compatibility relies on boundary inflow, gas, compressibility, or an unpaired
  gap-volume change;
- a constant-depth chemical potential is reused without varying the $b$-weighted energy;
- capillary force and chemical potential do not share one pressure convention;
- unequal-density momentum uses a mass flux different from the phase-derived
  $\boldsymbol G$;
- a claimed energy identity omits pressure/geometric work from prescribed $b_t$;
- an M profile coefficient, wall drag, moving-wall term, or kinetic-energy moment is
  inserted without one consistent derivation;
- pigment is advected by total velocity while its carrier uses a different complete
  phase flux;
- density-matched tilt produces relative phase motion from uniform gravity alone;
- diffuse merger is described as predictive physical film drainage;
- a fixed-gap or zero-inertia limit fails to recover the stated simpler model;
- a free surface, gas, reservoir, vertical order, N-phase mixture, particle population,
  or sub-grid conversion is needed to close the equations; or
- a numerical method, tolerance, precision, storage layout, or performance assumption is
  being used to conceal a continuum ambiguity.

## 3. Dimensional-consistency audit

Every row below has been checked algebraically; a specialist should verify the physical
interpretation as well as the units.

| Equation or term | Required common unit | Check |
| --- | --- | --- |
| $b_t$, $\nabla\cdot\boldsymbol F$ | $\mathrm{m\,s^{-1}}$ | [ ] |
| $\partial_tq_i$, $\nabla\cdot\boldsymbol F_i$, $S_i$ | $\mathrm{m\,s^{-1}}$ | [ ] |
| $e_\Gamma$ | $\mathrm{J\,m^{-3}}=\mathrm{Pa}$ | [ ] |
| $\mathcal E_\Gamma=\int be_\Gamma dA$ | $\mathrm J$ | [ ] |
| $\mu_\Gamma$, $\Delta\rho\Phi$ | $\mathrm{J\,m^{-3}}=\mathrm{Pa}$ | [ ] |
| $\boldsymbol j=-bM\nabla\mu$ | $\mathrm{m^2\,s^{-1}}$ | [ ] |
| $m=b\rho$ | $\mathrm{kg\,m^{-2}}$ | [ ] |
| $\boldsymbol G=\rho\boldsymbol F+\Delta\rho\boldsymbol j$ | $\mathrm{kg\,m^{-1}\,s^{-1}}$ | [ ] |
| $K_H=b^3/(12\eta)$ | $\mathrm{m^3\,(Pa\,s)^{-1}}$ | [ ] |
| H terms $K_H^{-1}\boldsymbol F$, $\nabla p$, $\phi\nabla\mu$, $\boldsymbol f$ | $\mathrm{N\,m^{-3}}$ | [ ] |
| M momentum $\partial_t(m\bar{\boldsymbol u})$ | $\mathrm{N\,m^{-2}}$ | [ ] |
| M force terms $-b\nabla p$, $\nabla\cdot(b\tau)$, $-12\eta\bar{\boldsymbol u}/b$, $-b\phi\nabla\mu$, $b\boldsymbol f$ | $\mathrm{N\,m^{-2}}$ | [ ] |
| $a_{ik}=q_ic_{ik}$ | $\mathrm{kg\,m^{-2}}$ | [ ] |
| pigment balance terms | $\mathrm{kg\,m^{-2}\,s^{-1}}$ | [ ] |
| drag, diffusion, stress, body, plate, and source power terms | $\mathrm W$ after planar integration | [ ] |

## 4. Gap-weighted variational derivation

- [ ] Confirm $q_1=b\phi$, rather than $\phi$ alone, is the conserved variational
  amount.
- [ ] Recompute the first variation of
  $\int b(\gamma/c_W)[\ell|\nabla\phi|^2/2+W(\phi)/\ell]dA$.
- [ ] Confirm
  $$
  \mu_\Gamma=\frac{\gamma}{c_W}
  \left[\frac{W'(\phi)}{\ell}
  -\frac{\ell}{b}\nabla\cdot(b\nabla\phi)\right].
  $$
- [ ] Confirm the neutral natural boundary terms are exactly those stated.
- [ ] Confirm the simultaneous $(q_1,b)$ variation gives
  $\chi_b=e_\Gamma-\phi\mu_\Gamma+\rho_0\Phi$ with no omitted local-$b$ derivative.
- [ ] Identify regularity needed to justify the integrations by parts.
- [ ] State whether a wall energy or transverse-curvature term is asymptotically required;
  do not insert one without changing the energy and boundary conditions together.

**Block H and M** if the gap-gradient chemical-potential term or the geometric conjugate
is incorrect and no corrected shared model is supplied.

## 5. Phase/gap closure and pressure compatibility

- [ ] Verify
  $\boldsymbol F_1=\phi\boldsymbol F+\boldsymbol j$ and
  $\boldsymbol F_0=(1-\phi)\boldsymbol F-\boldsymbol j$.
- [ ] Sum the phase equations explicitly and recover moving-gap continuity.
- [ ] Verify $q_0+q_1=b$ is preserved from compatible initial data.
- [ ] Verify closed-boundary integration gives constant $\int b dA$.
- [ ] For H, derive
  $\nabla\cdot[K_H(\nabla p+\phi\nabla\mu-\boldsymbol f)]=b_t$ and its Neumann data.
- [ ] For M, confirm pressure acts as the multiplier for
  $\nabla\cdot(b\bar{\boldsymbol u})=-b_t$.
- [ ] Confirm pressure work is gauge independent because $\int b_t dA=0$.
- [ ] Confirm initial M velocity satisfies the constraint.

**Block** if a requested gap history lacks the zero-integral compatibility condition or
if pressure is expected to create missing volume.

## 6. Mass and momentum consistency

- [ ] Re-derive affine mixture mass from pure-phase fluxes:
  $$
  \rho_0\boldsymbol F_0+\rho_1\boldsymbol F_1
  =\rho\boldsymbol F+\Delta\rho\boldsymbol j.
  $$
- [ ] Confirm
  $\partial_t(b\rho)+\nabla\cdot\boldsymbol G=\Delta\rho S_1$.
- [ ] Confirm every proposed M convective tensor uses this same $\boldsymbol G$.
- [ ] Confirm tensor orientation is defined so
  $(\bar{\boldsymbol u}\otimes\boldsymbol G)_{ij}=\bar u_iG_j$.
- [ ] Verify the conservative momentum variable is $b\rho\bar{\boldsymbol u}$.
- [ ] Assign or prohibit the momentum source $\boldsymbol R_P$ when $S_1\ne0$.
- [ ] Distinguish volume-conserving material exchange from mass conservation when
  $\rho_0\ne\rho_1$.

**Block M** if its phase diffusion changes density transport without the same correction
in momentum transport.

## 7. Surface tension, wetting, and topology

- [ ] Verify the chosen force is $-\phi\nabla\mu_\Gamma$ or the pressure-equivalent
  $\mu_\Gamma\nabla\phi$, never their unadjusted sum.
- [ ] Confirm differential gravity is included once through
  $\mu=\mu_\Gamma+\Delta\rho\Phi$.
- [ ] Check static diffuse-interface equilibrium uses constant generalized $\mu$ and the
  corresponding candidate-native pressure balance.
- [ ] Confirm polynomial CH-b does not claim a pointwise maximum principle.
- [ ] Confirm mobility and interface thickness are exposed parameters.
- [ ] Confirm neutral perimeter wetting excludes preference, pinning, hysteresis, and
  non-$90^\circ$ contact angle behavior.
- [ ] Confirm top/bottom films and vertical contact geometry are not represented.
- [ ] Confirm same-phase profile overlap is labeled immediate diffuse-interface
  coalescence, not drainage-film prediction
  ([Yue, Zhou, and Feng](https://doi.org/10.1063/1.2364144)).
- [ ] Confirm there is no sub-grid breakup/coalescence or resolved/dispersed conversion.

## 8. External-work accounting

- [ ] For H, independently derive
  $$
  \dot{\mathcal E}_H+\mathcal D_H+\mathcal D_\phi
  =\int\boldsymbol f\cdot\boldsymbol FdA
  +\int(\chi_b-p)b_t dA+\int\mu S_1dA.
  $$
- [ ] Check $K_H^{-1}|\boldsymbol F|^2\ge0$ and $bM|\nabla\mu|^2\ge0$.
- [ ] For M1, reproduce the kinetic-energy identity using the mass balance and
  $\bar{\boldsymbol u}\otimes\boldsymbol G$.
- [ ] Verify $2b\eta|D|^2$ and $12\eta|\bar{\boldsymbol u}|^2/b$ are nonnegative.
- [ ] Recompute the M2 $(\beta-1)|\bar{\boldsymbol u}|^2\nabla\cdot\boldsymbol G/2$
  remainder and the profile moments $\beta=6/5$, $\theta=54/35$.
- [ ] Identify all pressure, profile-change, slope, normal-wall-motion, and vertical
  kinetic-energy terms surviving at the retained M order.
- [ ] Assign incoming velocity and energy for material exchange or prohibit it in energy
  tests.
- [ ] Keep conservative gravity in the potential/free-energy ledger and all other forces
  in an external-work ledger.

**Block H** if its corrected moving-gap energy balance cannot be stated. **Block M**
unless one M alternative has a derived kinetic-plus-interface energy balance, including
moving-plate terms.

## 9. Boundary and initial compatibility

- [ ] Total, phase-diffusive, and pigment fluxes have zero normal component.
- [ ] H pressure Neumann data match total no-through flux.
- [ ] M no-penetration and tangential stress/velocity conditions make boundary work
  explicit.
- [ ] The chosen M sidewall closure is compatible with the asymptotic derivation and fair
  comparison; zero tangential traction is not mislabeled physical no-slip.
- [ ] Initial phase amounts sum to $b(0)$ and pigment is supported only by its carrier.
- [ ] Initial pressure/flux or velocity satisfies moving-gap compatibility.
- [ ] Canonical press/lift tests begin and end with $b_t=0$.

## 10. Fixed-gap and H/M limiting relationship

- [ ] Setting $b=B$ recovers $\nabla\cdot\bar{\boldsymbol u}=0$.
- [ ] H reduces to its stated fixed-gap Darcy-CH equations, while source and pigment
  semantics remain unchanged.
- [ ] M reduces to one explicitly named fixed-gap mean-momentum closure.
- [ ] Removing M inertia and in-plane stress with $C_D=12$ recovers H's
  $b^3/(12\eta)$ flux and identical phase-force convention.
- [ ] Density matching removes relative gravity response in both candidates.
- [ ] $\gamma\to0$ and $M\to0$ are described as formal/singular limits, not automatic
  well-posed physical models.

## 11. Nondimensional regimes

- [ ] Define and dimension-check $\delta,A_b,G_b,R_b,Re_L,I_c,I_t,Ca,We,Bo_\Delta,
  Cn,Pe_\phi,Pe_{ik},R_\rho,R_\eta$, mobility, and drag/inertia ratio.
- [ ] Confirm the actual plate slope is $\delta G_b$.
- [ ] Confirm H requires evidence that $I_c,I_t$ are asymptotically small.
- [ ] For M, derive the admissible order/range of $I_c,I_t$ rather than guessing a
  universal Reynolds cutoff.
- [ ] State which groups are held physically common and which are compared through
  matched observables.
- [ ] Do not use Earth-specific materials or a visually pleasing run as a validity
  threshold.

## 12. Pigment/carrier consistency

- [ ] Confirm $a_{ik}=q_ic_{ik}$ is the conservative variable.
- [ ] Confirm advective pigment flux is $c_{ik}\boldsymbol F_i$, including phase
  diffusion.
- [ ] Confirm diffusion $-q_iD_{ik}\nabla c_{ik}$ vanishes with absent carrier.
- [ ] Confirm $a_{ik}=0$ where $q_i=0$ and the concentration bound is a later gate.
- [ ] Confirm pigment transfer across the liquid-liquid interface is prohibited unless a
  conservative partition/kinetic law is added.
- [ ] Confirm pigment does not affect density, viscosity, interfacial tension, mobility,
  or chemical potential in this first model.
- [ ] Confirm optical path derives from $q_i$ and $a_{ik}$ without vertical order.

## 13. Tilt and performer semantics

- [ ] Absorb the uniform common-density gravity component into pressure.
- [ ] Confirm only $\Delta\rho$ or another differential force causes gravity-driven
  relative rearrangement.
- [ ] Retain density-matched tilt as a null test.
- [ ] Keep mechanical impulse, shear, rotating-frame force, gap actuation, material
  exchange, and pigment injection as separate inputs and work/source ledgers.
- [ ] Do not infer centrifugal/Coriolis physics from an angular-control name.
- [ ] Do not claim free-surface tray behavior.

## 14. Primary-source provenance check

For every borrowed or analogous equation, record all five dimensions of provenance:

- [ ] original geometry and dimensionality;
- [ ] constant, spatially variable, or time-dependent gap;
- [ ] sharp or diffuse interface;
- [ ] open/source-fed or closed boundary topology; and
- [ ] **adopt**, **adapt**, or **compare only** disposition.

The minimum source set to verify is:

- [Savina, Akinyemi, and Savin](https://doi.org/10.1088/1751-8121/aa9adc) for a
  narrower moving-gap sharp problem;
- [Feng and Wise](https://doi.org/10.1137/110827119) for fixed-gap
  Darcy-Cahn-Hilliard structure;
- [Dedè, Garcke, and Lam](https://doi.org/10.1007/s00021-017-0334-5) for fixed-gap
  unequal-density diffuse Hele-Shaw flow;
- [Abels, Garcke, and Grün](https://doi.org/10.1142/S0218202511500138) and
  [Mirjalili and Mani](https://doi.org/10.1016/j.jcp.2020.109918) for consistent
  phase-mass/momentum transport in fixed geometry;
- [Logvinov](https://doi.org/10.1016/j.actaastro.2016.02.022) and
  [Plouraboué and Hinch](https://doi.org/10.1063/1.1446884) for inequivalent inertial
  depth/profile closures; and
- the surface-tension, mobility, variable-depth, lifting-cell, contact-line, and
  coalescence sources in the common ledger.

**Block** any equation presented as directly published when it is actually a local-gap,
diffuse-interface, or closed-boundary adaptation.

## 15. Canonical continuum-test review

| Test | H mathematically defined? | M mathematically defined? | Blocking observation |
| --- | --- | --- | --- |
| Constant-gap rest | yes | M1 yes; M2 conditional | unexplained flux/velocity or energy growth |
| Static circular inclusion | conditional diffuse equilibrium | conditional diffuse equilibrium | incompatible capillary/pressure convention |
| Density-matched tilt | yes, null | yes, null | relative material motion from common gravity |
| Density-contrast tilt | yes | skeleton yes | missing differential-force or work term |
| Volume-neutral press/lift | yes, formal work | continuity yes; momentum/work blocked | volume error or unaccounted plate/profile work |
| Uniform phase, moving gap | yes | skeleton yes | $\phi$ changes without differential/source cause |
| Conservative material exchange | phase budget yes; energy declared | phase budget yes; momentum source unresolved | source sums do not close or mass change hidden |
| Pigment follows carrier | yes | yes | use of total rather than carrier flux |
| Fixed-gap reduction | yes | M1/M2 distinct | failure to recover declared fixed model |
| Zero-inertia M to H | target H defined | conditional on $C_D=12$ and matching force | different permeability or force convention |
| Zero surface tension | formal singular limit | formal singular limit | undeclared capillary residual |
| Vanishing mobility | formal singular limit | formal singular limit | unacknowledged loss of relaxation/regularity |

## 16. Candidate viability table

| Criterion | Candidate H | Candidate M |
| --- | --- | --- |
| Closed at continuum level | **Conditional yes** | **No** |
| Supporting primary sources | Feng-Wise; Dedè-Garcke-Lam; Savina-Akinyemi-Savin; fixed variable-depth literature | Abels-Garcke-Grün; Mirjalili-Mani; Logvinov; Plouraboué-Hinch; Savina-Akinyemi-Savin |
| Project-specific derivations | gap-weighted $\mu$; local pressure compatibility; $\chi_b-p$ plate work | all common adaptations plus one joint profile/momentum/energy/moving-wall derivation |
| Principal assumptions | shallow, slowly varying gap; low convective/unsteady inertia; local parabolic no-slip profile; neutral perimeter wetting | shallow gap; one defensible inertial/unsteady ordering; consistent gapwise profile; same CH-b and mass flux |
| Formal invariants/budgets | gap, phases, pigments, mixture mass; free energy with drag/diffusion/work | same material budgets; momentum balance; M1 formal mean energy only |
| Energy/work accounting | stated, conditional on specialist variational check | M1 algebraic identity but profile hybrid; M2 missing profile-energy closure; moving-plate/source terms unresolved |
| Unresolved terms | local-gap well-posedness, admissible slope/rate, wetting/transverse corrections, source energy | $\beta$, $\theta$, drag, stress, profile evolution/memory, moving-wall momentum, sidewall, source momentum/energy |
| Visual capabilities within credible regime | viscous pressure response, squeeze flow, quasi-static relaxation, viscosity/density contrast, diffuse resolved topology | prospective momentum persistence, cessation/reversal, vortical/inertial response after closure |
| Known exclusions | inertial overshoot/vortical persistence plus all apparatus deferrals | arbitrary 3D/high-Re behavior plus all apparatus deferrals |
| Human specialist questions | Is CH-b variation/work correct and the local parabolic regime defensible? | Which one-profile or moment model follows from the ordered 3D problem, and what moving-wall terms survive? |
| Ready for discrete specification | **Conditional after specialist acceptance/correction** | **No; explicit blocker** |

## 17. Specialist disposition record

For each candidate, record:

- reviewer and relevant expertise;
- documents and source versions reviewed;
- accepted equations and assumptions;
- corrections with dimensional and variational derivation;
- unresolved questions and whether each is blocking;
- approved nondimensional regime statement;
- fixed-gap and H/M-limit result;
- energy/work disposition; and
- final answer: `ready`, `conditionally ready with listed prerequisite`, or `not ready`.

A `ready` result permits only the later discrete-invariant specification. It does not
select a production solver, authorize implementation, begin the bake-off, or assign
visual points.
