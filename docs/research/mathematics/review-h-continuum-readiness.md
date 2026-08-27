# Independent Review: Candidate H Continuum Readiness

Status: **H1 after the claim corrections listed in section 12; ready only for a
discrete-invariant specification, not implementation or production selection**

Review date: 2026-08-27

Review type: independent project re-derivation and primary-source pre-review. This is
AI-assisted research work, not a credentialed human-specialist opinion, an existence or
well-posedness proof, an apparatus measurement, a numerical result, or a benchmark.

## 1. Scope, baseline, and evidence language

This review audits Candidate H against the exact clean baseline commit
`a788e8a7beb883452713b6c98303517bffc5be2f`. It changes no baseline equation while the
audit is performed. The source blobs are:

| Baseline document | Git blob |
| --- | --- |
| `docs/research/mathematics/common-continuum-contract.md` | `d01b56dfbba06b67d183b6fbdf4526376919045f` |
| `docs/research/mathematics/candidate-h-continuum-spec.md` | `1323efe019bdf3a2206aa46fbf3721c869ca0932` |
| `docs/research/mathematics/candidate-m-continuum-spec.md` | `c248d40d13e20839e27d0c452f9962ec3fb56c56` |
| `docs/research/mathematics/mathematical-review-checklist.md` | `39d50d3fb4063f85fa60c3f6d32874c4381b08cd` |
| `docs/adr/0006-closed-saturated-thin-gap-cell.md` | `41e064d31fc145202772ceff23940b377ad119df` |
| `docs/research/cross-review-synthesis.md` | `3a28b2fd2bcf99d9be8f314ce8a032fc8cf0bc85` |
| `docs/research/solver-bakeoff-brief.md` | `4b407ff034aaa497c43f6898aaa7499ad17f87f8` |
| `docs/visual-direction.md` | `da1571f04853326875ec9bd8dbf535a387bafd72` |
| `docs/research/visual-reference-manifest.md` | `ea65955f5d027b710c3e9a5557fa817924b23cb2` |
| `docs/research/reviews/review-a-apparatus-physics.md` | `a90100ce59c73503b2b6ba77a69f819f3c81a8ce` |
| `docs/research/reviews/review-b-numerical-interface.md` | `5df753b081538de751eee9749948bbf54f824949` |

Candidate M and the two independent historical reviews are evidence and comparison
boundaries only. This review neither edits nor re-dispositions them.

Every conclusion uses exactly one of these labels:

- `DIRECTLY SUPPORTED`: a cited primary source supports the claim in its own stated
  geometry and regime, or the visual manifest directly records the visible/file fact.
- `ADAPTED`: a primary result supports a narrower analogue, while the project changes
  geometry, boundary topology, interface representation, or actuation.
- `FORMALLY DERIVED BY THE PROJECT`: the conclusion follows from the displayed project
  functional and equations; no cited paper is claimed to publish this local-gap result.
- `INFERRED`: the conclusion is a bounded research interpretation or target, not a
  source result or measured outcome.
- `UNRESOLVED`: evidence or a derivation needed for the stronger claim is absent.

### Source-access record

The DOI or official publisher/author record was checked for every source used to support
the disposition. Access success is not scientific validation, and access failure is not
evidence against a paper.

| Primary source | Access during audit | Original scope and permitted use here |
| --- | --- | --- |
| [Feng and Wise (2012)](https://doi.org/10.1137/110827119) | SIAM DOI abstract and [author manuscript](https://arxiv.org/abs/1105.1148) accessible; direct command-line DOI retrieval returned HTTP 403 | Fixed-domain Darcy--Cahn--Hilliard PDE and discrete mass/energy analysis. It supports the fixed-gap family, not CH-b or moving-plate work. |
| [Dedè, Garcke, and Lam (2018)](https://doi.org/10.1007/s00021-017-0334-5) | Springer DOI abstract accessible; [author manuscript](https://arxiv.org/abs/1701.05070) located | Fixed-geometry, diffuse, unequal-density Hele--Shaw model using volume-averaged velocity. It does not derive local prescribed gap motion. |
| [Savina, Akinyemi, and Savin (2018)](https://doi.org/10.1088/1751-8121/aa9adc) | IOP DOI redirected to an anti-bot page; [author manuscript](https://arxiv.org/abs/1711.02533) and author-institution thesis record accessible | Sharp two-fluid free boundary, spatially uniform time-dependent gap, sinks/sources, and no surface tension. It is only a moving-gap analogue. |
| [Thompson, Juel, and Hazel (2014)](https://doi.org/10.1017/jfm.2014.100) | Cambridge DOI abstract accessible and marked open access | Air finger in a liquid-filled channel with fixed spatial depth variation. It directly distinguishes depth-dependent mobility from transverse-curvature pressure jump, but has neither local time-dependent plates nor two gap-filling liquids. |
| [Park and Homsy (1984)](https://doi.org/10.1017/S0022112084000367) | Cambridge DOI abstract and PDF accessible | Sharp two-phase displacement between closely spaced fixed planes, with a wall-wetting displaced fluid and small aspect ratio and capillary number. It does not establish the project's neutral depth-averaged wetting closure. |
| [Zheng, Kim, and Stone (2015)](https://doi.org/10.1103/PhysRevLett.115.174501) | APS official abstract accessible; direct DOI retrieval returned HTTP 403 | Sharp, radial, injection-driven lifting cell with globally time-dependent gap. It does not establish closed, volume-neutral local press/lift. |
| [Huh and Scriven (1971)](https://doi.org/10.1016/0021-9797(71)90188-3) | Elsevier DOI abstract accessible | Full-dimensional moving solid/liquid/fluid contact line; no-slip gives singular stress and dissipation. It warns against claiming that the reduced neutral-wall baseline solves contact-line physics. |
| [Saffman and Taylor (1958)](https://doi.org/10.1098/rspa.1958.0085) | DOI resolved, but the Royal Society landing page returned HTTP 403; an archival primary-paper copy was readable | Fixed-gap porous/Hele--Shaw displacement and instability when a less viscous fluid drives a more viscous one. It is morphology/regime context only. |

## 2. Gap-weighted first variation

Let

$$
C=\frac{\gamma}{c_W},\qquad
e_\Gamma=C\left(\frac{\ell}{2}|\nabla\phi|^2+\frac{W(\phi)}{\ell}\right),
\qquad q_1=b\phi.
$$

### 2.1 Independent conserved variable and boundary term

`FORMALLY DERIVED BY THE PROJECT`: $q_1$, not $\phi$, is the independent material
amount. At fixed $b$, $\delta\phi=\delta q_1/b$, and direct variation gives

$$
\begin{aligned}
\delta_{q_1}\mathcal E_\Gamma
&=\int_\Omega bC\left[
\frac{W'(\phi)}{\ell}\delta\phi
+\ell\nabla\phi\cdot\nabla\delta\phi
\right]dA\\
&=\int_\Omega C\left[
\frac{W'(\phi)}{\ell}
-\frac{\ell}{b}\nabla\cdot(b\nabla\phi)
\right]\delta q_1\,dA
+\int_{\partial\Omega}C\ell(\boldsymbol n\cdot\nabla\phi)
\delta q_1\,ds.
\end{aligned}
$$

The natural neutral boundary condition $\boldsymbol n\cdot\nabla\phi=0$ removes the
displayed variational boundary term. The separate condition
$\boldsymbol n\cdot\nabla\mu=0$ removes diffusive material flux; it is not a substitute
for the first condition.

`FORMALLY DERIVED BY THE PROJECT`: the audited chemical potential is therefore

$$
\boxed{
\mu_\Gamma=C\left[
\frac{W'(\phi)}{\ell}
-\frac{\ell}{b}\nabla\cdot(b\nabla\phi)
\right].
}
$$

No sign or factor of $b$ is missing. Replacing the second term by
$-C\ell\Delta\phi$ at nonuniform $b$ would omit
$-C\ell\nabla(\log b)\cdot\nabla\phi$.

### 2.2 Normalization

For $W(\phi)=\phi^2(1-\phi)^2$ on $0\le\phi\le1$,

$$
c_W=\int_0^1\sqrt{2W(s)}\,ds
=\sqrt2\int_0^1s(1-s)\,ds
=\frac{\sqrt2}{6}.
$$

`FORMALLY DERIVED BY THE PROJECT`: for the one-dimensional stationary profile obeying
$\ell|\phi'|=\sqrt{2W(\phi)}$, the energy per unit physical interface area is

$$
\frac{\gamma}{c_W}\int_{-\infty}^{\infty}
\left(\frac{\ell}{2}|\phi'|^2+\frac{W(\phi)}{\ell}\right)dz
=\frac{\gamma}{c_W}\int_0^1\sqrt{2W(s)}\,ds=\gamma.
$$

This checks the chosen normalization only. It does not prove that a depth-averaged
diffuse interface reproduces top/bottom meniscus energy.

### 2.3 Simultaneous amount/gap variation

For independent variations $(\delta q_1,\delta b)$,

$$
b\,\delta\phi=\delta q_1-\phi\,\delta b.
$$

After the same integration by parts,

$$
\delta\mathcal E_\Gamma
=\int_\Omega\mu_\Gamma\,\delta q_1\,dA
+\int_\Omega(e_\Gamma-\phi\mu_\Gamma)\,\delta b\,dA
+\int_{\partial\Omega}C\ell(\boldsymbol n\cdot\nabla\phi)
(\delta q_1-\phi\delta b)\,ds.
$$

`FORMALLY DERIVED BY THE PROJECT`: under the neutral condition, the geometric
conjugate of this chosen reduced interfacial energy at fixed $q_1$ is exactly
$e_\Gamma-\phi\mu_\Gamma$. The apparent gradient dependence of $\delta b$ is already
contained in the integration-by-parts step and in $\mu_\Gamma$; no second local-$b$
term remains.

Adding

$$
\mathcal E_g=\int_\Omega(\rho_0b+\Delta\rho q_1)\Phi\,dA
$$

gives

$$
\mu=\mu_\Gamma+\Delta\rho\Phi,
\qquad
\boxed{\chi_b=e_\Gamma-\phi\mu_\Gamma+\rho_0\Phi}.
$$

`FORMALLY DERIVED BY THE PROJECT`: $\chi_b$ is the derivative of the *declared reduced
free energy* with respect to $b$ at fixed $q_1$. It is not, by this calculation, the
complete physical traction on either plate.

### 2.4 Regularity boundary

`UNRESOLVED`: the displayed calculation is valid as a formal calculation for positive
smooth $b$ and sufficiently regular $\phi$ and variations. A convenient strong setting
is $b\in C^1$ in space and time with a positive lower bound and $\phi\in C^2$ in space
and $C^1$ in time. Extending the chain rule and boundary traces to the baseline's weak
$W^{1,\infty}$ gap assumptions is a well-posedness/regularity task, not a reason to
change the formal equation.

## 3. Dimensional and fixed-gap checks

`FORMALLY DERIVED BY THE PROJECT`: every audited term has the stated SI dimension.

| Quantity | Independent check |
| --- | --- |
| $b_t,\nabla\cdot\boldsymbol F$ | $\mathrm{m/s}$ from $[\boldsymbol F]=\mathrm{m^2/s}$ |
| $\partial_tq_i,\nabla\cdot\boldsymbol F_i,S_i$ | $\mathrm{m/s}$ |
| $e_\Gamma$ | $(\mathrm{N/m})(1/\mathrm m)=\mathrm{Pa}$ |
| $\mathcal E_\Gamma=\int be_\Gamma dA$ | $\mathrm m\,\mathrm{Pa}\,\mathrm{m^2}=\mathrm J$ |
| $\mu_\Gamma,\Delta\rho\Phi,\chi_b,p$ | $\mathrm{Pa}=\mathrm{J/m^3}$ |
| $\boldsymbol j=-bM\nabla\mu$ | $\mathrm m[\mathrm{m^2/(Pa\,s)}][\mathrm{Pa/m}]=\mathrm{m^2/s}$ |
| $b\rho$ and $\rho\boldsymbol F+\Delta\rho\boldsymbol j$ | $\mathrm{kg/m^2}$ and $\mathrm{kg/(m\,s)}$ |
| $K_H=b^3/(12\eta)$ | $\mathrm{m^3/(Pa\,s)}$ |
| $K_H^{-1}\boldsymbol F,\nabla p,\phi\nabla\mu,\boldsymbol f$ | $\mathrm{Pa/m}=\mathrm{N/m^3}$ |
| $a_{ik}=q_ic_{ik}$ and its balance terms | $\mathrm{kg/m^2}$ and $\mathrm{kg/(m^2\,s)}$ |
| $\int K_H^{-1}|\boldsymbol F|^2dA$ | $[\mathrm{Pa\,s/m^3}][\mathrm{m^4/s^2}]\mathrm{m^2}=\mathrm W$ |
| $\int bM|\nabla\mu|^2dA$ | $\mathrm W$ |
| $\int(\chi_b-p)b_t dA$ | $\mathrm{Pa}[\mathrm{m/s}]\mathrm{m^2}=\mathrm W$ |
| $\int\boldsymbol f\cdot\boldsymbol FdA,\int\mu S_1dA$ | $\mathrm W$ |

`FORMALLY DERIVED BY THE PROJECT`: when $b=B$ is spatially and temporally constant,

$$
\frac1b\nabla\cdot(b\nabla\phi)=\Delta\phi,
\qquad \nabla\cdot\boldsymbol F=0,
$$

and

$$
\bar{\boldsymbol u}=\frac{\boldsymbol F}{B}
=-\frac{B^2}{12\eta(\phi)}
(\nabla p+\phi\nabla\mu-\boldsymbol f).
$$

`ADAPTED`: this is the intended fixed-gap Darcy--Cahn--Hilliard structure supported in
its own fixed geometry by [Feng and Wise](https://doi.org/10.1137/110827119) and, for
unequal density, by
[Dedè, Garcke, and Lam](https://doi.org/10.1007/s00021-017-0334-5). Those sources do
not publish the local-$b$ chemical potential or gap-work identity.

## 4. Volume, phase, mass, and pigment balances

With $\boldsymbol j=-bM\nabla\mu$,

$$
\boldsymbol F_1=\phi\boldsymbol F+\boldsymbol j,
\qquad
\boldsymbol F_0=(1-\phi)\boldsymbol F-\boldsymbol j.
$$

`FORMALLY DERIVED BY THE PROJECT`: the phase fluxes sum exactly:

$$
\boldsymbol F_0+\boldsymbol F_1=\boldsymbol F.
$$

For $S_0+S_1=0$, summing
$\partial_tq_i+\nabla\cdot\boldsymbol F_i=S_i$ gives

$$
\partial_t(q_0+q_1)+\nabla\cdot\boldsymbol F=0.
$$

Thus compatible initial data preserve $q_0+q_1=b$ precisely when the prescribed gap
obeys $b_t+\nabla\cdot\boldsymbol F=0$.

`FORMALLY DERIVED BY THE PROJECT`: closed total and phase boundaries give

$$
\frac d{dt}\int_\Omega b\,dA=0,
\qquad
\frac d{dt}\int_\Omega q_i\,dA=\int_\Omega S_i\,dA.
$$

For a spatially uniform $\phi=\phi_*$, uniform generalized chemical potential, and
$S_i=0$,

$$
\partial_t(b\phi_*)+\nabla\cdot(\phi_*\boldsymbol F)
=\phi_*(b_t+\nabla\cdot\boldsymbol F)=0.
$$

`FORMALLY DERIVED BY THE PROJECT`: smooth gap motion redistributes $q_i=\alpha_i b$
without spuriously changing uniform phase fraction.

With affine density,

$$
\rho_0\boldsymbol F_0+\rho_1\boldsymbol F_1
=\rho\boldsymbol F+\Delta\rho\boldsymbol j,
$$

so

$$
\partial_t(b\rho)+\nabla\cdot
(\rho\boldsymbol F+\Delta\rho\boldsymbol j)=\Delta\rho S_1.
$$

`ADAPTED`: the distinction between volume-averaged velocity and unequal-density mass
flux follows the fixed-geometry theory of
[Dedè, Garcke, and Lam](https://doi.org/10.1007/s00021-017-0334-5). Gap integration and
local moving-gap continuity are project adaptations.

`FORMALLY DERIVED BY THE PROJECT`: pigment transport is carrier-consistent only with
the full phase flux:

$$
\partial_t(q_ic_{ik})
+\nabla\cdot(c_{ik}\boldsymbol F_i-q_iD_{ik}\nabla c_{ik})=R_{ik}.
$$

Using $c_{ik}\phi_i\boldsymbol F$ alone would omit the pigment carried by phase
diffusion. With zero boundary flux, its inventory changes only by $\int R_{ik}dA$.
Bounds and absent-carrier support remain discrete diagnostics, not consequences of this
integral identity.

### Material exchange

`FORMALLY DERIVED BY THE PROJECT`: $S_0=-S_1$ preserves occupied volume but, when
$\Delta\rho\ne0$, changes total mass at rate $\Delta\rho\int S_1dA$. The term
$\int\mu S_1dA$ in the H identity records the change of the declared model free and
gravitational energy under that conversion.

`UNRESOLVED`: $\int\mu S_1dA$ is not a complete physical energy supply for converting,
injecting, or removing actual immiscible liquids. Chemistry, enthalpy, source apparatus,
and any incoming mass energy are outside H. Closed-energy and dissipation tests must set
$S_i=0$; authored exchange requires a separately labeled external source ledger.

## 5. Darcy flux and pressure compatibility

`DIRECTLY SUPPORTED`: classical fixed-gap Hele--Shaw theory gives the
$b^2/(12\eta)$ mean-velocity permeability between no-slip parallel plates
([Park and Homsy](https://doi.org/10.1017/S0022112084000367)). In a different
sharp-interface setting, the official abstract of
[Thompson, Juel, and Hazel](https://doi.org/10.1017/jfm.2014.100) directly confirms that
fixed spatial depth variation changes depth-averaged mobility through viscous
resistance.

`ADAPTED`: Candidate H uses the corresponding areal mobility

$$
K_H=\frac{b^3}{12\eta(\phi)},
$$

locally under a prescribed time-dependent gap and diffuse two-liquid mixture. Thompson
et al. instead study a sharp air finger in fixed topography; Savina et al. use a sharp
interface and uniform $b(t)$; neither source derives this combined closure.

Candidate H states

$$
\boldsymbol F=-K_H(\nabla p+\phi\nabla\mu-\boldsymbol f).
$$

Combining this with $\nabla\cdot\boldsymbol F=-b_t$ gives

$$
\nabla\cdot[K_H(\nabla p+\phi\nabla\mu-\boldsymbol f)]=b_t.
$$

`FORMALLY DERIVED BY THE PROJECT`: no-through-flow is exactly

$$
K_H(\nabla p+\phi\nabla\mu-\boldsymbol f)\cdot\boldsymbol n=0.
$$

Integrating the pressure equation therefore yields the necessary compatibility

$$
\int_\Omega b_t\,dA=0.
$$

Pressure cannot repair an unpaired volume change. This is the local closed-cell
specialization of a moving-gap control-volume balance, not a result claimed from the
uniform-gap source problem of
[Savina, Akinyemi, and Savin](https://doi.org/10.1088/1751-8121/aa9adc).

`FORMALLY DERIVED BY THE PROJECT`: $p\mapsto p+C(t)$ leaves flux unchanged. It also
leaves plate work unchanged because

$$
-\int_\Omega[p+C(t)]b_t\,dA
=-\int_\Omega p b_t\,dA-C(t)\int_\Omega b_t\,dA
=-\int_\Omega p b_t\,dA.
$$

## 6. Gravity and tilt semantics

Write $\rho=\rho_0+\Delta\rho\phi$ and
$\boldsymbol g=-\nabla\Phi$.

`FORMALLY DERIVED BY THE PROJECT`: the common-density body force is a pressure
gradient. With physical pressure $p_{\rm phys}$, define
$p=p_{\rm phys}+\rho_0\Phi$. The H balance then contains differential gravity through

$$
\phi\nabla(\Delta\rho\Phi)
=-\Delta\rho\phi\boldsymbol g
$$

inside the pressure/chemical-potential bracket, while the common component is absorbed
by $p$.

`ADAPTED`: unequal-density diffuse Hele--Shaw coupling is supported in fixed geometry by
[Dedè, Garcke, and Lam](https://doi.org/10.1007/s00021-017-0334-5); the pressure shift
inside this closed local-gap apparatus is the project's specialization.

`FORMALLY DERIVED BY THE PROJECT`: when $\Delta\rho=0$, uniform gravity changes pressure
only and produces no relative phase rearrangement. Density-matched tilt is therefore a
mandatory null test. When $\Delta\rho\ne0$, the differential term may drive relative
rearrangement while total volume remains closed. Neither case is free-surface tray
sliding.

## 7. Energy identity and sign audit

The declared energy is

$$
\mathcal E_H=\mathcal E_\Gamma
+\int_\Omega(\rho_0b+\Delta\rho q_1)\Phi\,dA.
$$

From section 2,

$$
\frac{d\mathcal E_H}{dt}
=\int_\Omega\mu\,\partial_tq_1\,dA
+\int_\Omega\chi_b b_t\,dA.
$$

Multiplying the Phase 1 balance by $\mu$ and integrating by parts gives

$$
\int_\Omega\mu\,\partial_tq_1\,dA
=\int_\Omega\phi\boldsymbol F\cdot\nabla\mu\,dA
-\underbrace{\int_\Omega bM|\nabla\mu|^2dA}_{\mathcal D_\phi}
+\int_\Omega\mu S_1dA.
$$

Dotting the Darcy balance with $\boldsymbol F$ gives

$$
\underbrace{\int_\Omega K_H^{-1}|\boldsymbol F|^2dA}_{\mathcal D_H}
+\int_\Omega\boldsymbol F\cdot\nabla p\,dA
+\int_\Omega\phi\boldsymbol F\cdot\nabla\mu\,dA
-\int_\Omega\boldsymbol f\cdot\boldsymbol F\,dA=0.
$$

The pressure sign is fixed by

$$
\int_\Omega\boldsymbol F\cdot\nabla p\,dA
=-\int_\Omega p\nabla\cdot\boldsymbol F\,dA
=\int_\Omega p b_t\,dA.
$$

`FORMALLY DERIVED BY THE PROJECT`: substitution reproduces, with no sign change,

$$
\boxed{
\frac{d\mathcal E_H}{dt}+\mathcal D_H+\mathcal D_\phi
=\int_\Omega\boldsymbol f\cdot\boldsymbol F\,dA
+\int_\Omega(\chi_b-p)b_t\,dA
+\int_\Omega\mu S_1\,dA.
}
$$

Both dissipation terms are nonnegative for $K_H>0$ and $M\ge0$.

`FORMALLY DERIVED BY THE PROJECT`: at fixed gap with $S_1=0$ and no nonconservative
force,

$$
\frac{d\mathcal E_H}{dt}=-(\mathcal D_H+\mathcal D_\phi)\le0.
$$

This is the required fixed-gap unforced reduction. The source-supported analogue is the
fixed-domain Darcy--Cahn--Hilliard energy structure of
[Feng and Wise](https://doi.org/10.1137/110827119); the local-gap identity remains a
project derivation.

### What the gap-work term does and does not mean

`FORMALLY DERIVED BY THE PROJECT`:

$$
\mathcal W_b=\int_\Omega(\chi_b-p)b_t\,dA
$$

is the exact work term required to close the *chosen reduced-model energy identity*.
Its pressure part is gauge independent, and its $\rho_0\Phi$ contribution cancels the
common-density part introduced by the shifted pressure.

`UNRESOLVED`: this formula is not a complete top-plate or bottom-plate traction law.
The energy contains no top/bottom wall free energy, resolved transverse meniscus
curvature, contact-angle or hysteresis energy, normal viscous traction correction,
vertical kinetic energy, plate elasticity/inertia, actuator mechanics, or force sensor
model. [Thompson, Juel, and Hazel](https://doi.org/10.1017/jfm.2014.100) explicitly
separate depth-dependent mobility from a transverse-curvature pressure jump in their
fixed, air-finger geometry; omitting that physics here is a model boundary, not proof
that it vanishes physically.

`UNRESOLVED`: a physical plate-force prediction would require a consistent
three-dimensional or asymptotically reduced stress/energy calculation with individual
wall kinematics and wetting. $\chi_b-p$ must therefore be named a formal reduced-energy
conjugate, not measured or complete plate traction.

## 8. Validity envelope and wetting

`DIRECTLY SUPPORTED`: classical Hele--Shaw and lubrication reductions require a shallow
gap and low inertia in their respective fixed or uniformly changing geometries.
[Park and Homsy](https://doi.org/10.1017/S0022112084000367) explicitly assume a small
gap-to-transverse-length ratio and small capillary number for their wall-wetting sharp
displacement theory. This does not set universal project cutoffs.

`INFERRED`: the only defensible variable-gap H research envelope is a stricter subset of
the common kinematic histories:

$$
b\ge b_->0,\qquad \int_\Omega b_t\,dA=0,\qquad
\delta=\frac BL\ll1,qquad
\delta G_b=\|\nabla b\|_\infty\ll1,
$$

$$
I_c=\frac{\rho_rUB^2}{\eta_rL}\ll1,
\qquad
I_t=\frac{\rho_rB^2}{\eta_rT}\ll1,
$$

with spatially and temporally smooth $b$ and a gap rate slow enough for a local
instantaneously developed parabolic profile to remain credible. Later asymptotic,
apparatus, and sensitivity evidence must set the actual amplitude, slope, rate, and
material ranges.

`INFERRED`: a sharp local press, crease, step, point load, instantaneous command, or
rapidly changing small footprint is inadmissible for H. It violates the smooth/small-
slope/slow-profile premise even if its integral is volume-neutral. A smooth radial
press paired with distributed lift is a research target, not a claim that arbitrary
press gestures lie inside the continuum model.

`DIRECTLY SUPPORTED`: the Huh--Scriven result shows unbounded stress and dissipation for
the classical no-slip moving-contact-line idealization in its full-dimensional
solid/liquid/fluid geometry
([Huh and Scriven](https://doi.org/10.1016/0021-9797(71)90188-3)).

`INFERRED`: $\boldsymbol n\cdot\nabla\phi=0$ and
$\boldsymbol n\cdot\nabla\mu=0$ form a deliberately limited neutral sidewall/no-flux
research baseline. They do not model preferential wetting, pinning, or hysteresis.

`UNRESOLVED`: both liquids are depth averages, so top/bottom wetting layers, transverse
curvature, individual plate contact angles, wall-film deposition, and their contribution
to mobility and plate work are absent. Adding any of them requires a new energy,
boundary variation, and regime argument; they are not renderer physics.

## 9. Visual-cluster audit

This section audits the six planning clusters through the unchanged
[visual direction](../../visual-direction.md) and
[manifest](../visual-reference-manifest.md). The fourteen JPEGs were not rendered,
copied, or treated as repository assets for this review. They are still-image morphology
and optical evidence only.

| Cluster or cross-cutting target | Candidate H disposition | Label |
| --- | --- | --- |
| Cellular Emulsion | Rounded two-phase domains and viscous/capillary relaxation are natural H research targets. The stills do not establish that H produces their scale distribution, packing, or history. | `INFERRED` |
| Saturated Multiphase Projection | H can supply two liquid path amounts and carrier pigment. High chroma, dark overlaps, and projection response require a separately validated optical model and display pipeline. | `INFERRED` |
| Refractive Orbs | Clear Phase 0 inclusions can be represented as occupied liquid, never bubbles or void. Rim shape, magnification, refraction, and apparent three-dimensional orb geometry are optical closures not supplied by H. | `INFERRED` |
| Radial Pressure Forms | A smooth, volume-neutral radial press/lift can drive an instantaneous Darcy response and is a natural H target. The stills do not establish pressure, plate motion, sequence, or force, and sharp local presses are inadmissible. | `INFERRED` |
| Stretched Marbling | Viscous advection can plausibly stretch a resolved interface into ribbons. Achievable length, fold, minimum width, breakup, and persistence are unproved until resolution and sensitivity gates pass. | `INFERRED` |
| Optical Fantasy | The manifest directly records large circles, radial rays, and interference-like bands over a material-looking scene; it does not establish their cause. They remain an optional optical/instrument law, not a solver requirement. | `DIRECTLY SUPPORTED` |
| Persistent swirl, overshoot, or ballistic release | H has no independent momentum state, so these are outside its physical closure. Adding undocumented inertial force memory would change the candidate rather than improve H. | `FORMALLY DERIVED BY THE PROJECT` |
| Microdroplet and sub-interface detail | The minimum meaningful $d_{\min}/\ell$ and grid-to-interface scale are not selected, and no resolved/dispersed population exists. The apparent finest still detail is deferred. | `UNRESOLVED` |
| Motion and pacing | A still supplies no onset, trajectory, momentum, relaxation time, reversal, or performer pacing evidence. Licensed video or controlled observation remains required. | `DIRECTLY SUPPORTED` |

`INFERRED`: this mapping makes cellular emulsions and smooth radial pressure response
the most direct H morphology/actuation hypotheses. Stretched marbling is plausible but
unproved. Clear orbs and saturated projection are joint material/optical targets.
Persistent swirl and overshoot are outside H, and microdroplet scale separation remains
deferred.

## 10. Primary-source geometry mismatch ledger

| Audited element | Nearest primary result | Geometry mismatch | Conclusion label |
| --- | --- | --- | --- |
| Fixed-gap Darcy--CH energy | [Feng and Wise](https://doi.org/10.1137/110827119) | Fixed domain/depth; no prescribed local $b$, plate work, or project pigment/optics | `ADAPTED` |
| Unequal-density volume-averaged phase flow | [Dedè et al.](https://doi.org/10.1007/s00021-017-0334-5) | Fixed Hele--Shaw geometry; no locally moving plates | `ADAPTED` |
| Moving-gap continuity | [Savina et al.](https://doi.org/10.1088/1751-8121/aa9adc) | Uniform $b(t)$, sharp free boundary, sinks/sources, no surface tension | `ADAPTED` |
| Variable-depth mobility | [Thompson et al.](https://doi.org/10.1017/jfm.2014.100) | Fixed topography and sharp air finger; also retains transverse curvature | `ADAPTED` |
| Wetting/capillary displacement | [Park and Homsy](https://doi.org/10.1017/S0022112084000367) | Fixed plates, sharp interface, displaced-fluid wall wetting, small $Ca$ | `UNRESOLVED` |
| Time-dependent lifting | [Zheng et al.](https://doi.org/10.1103/PhysRevLett.115.174501) | Global lift plus radial injection, not closed local volume-neutral actuation | `ADAPTED` |
| Classical fingering | [Saffman and Taylor](https://doi.org/10.1098/rspa.1958.0085) | Fixed gap, sharp displacement, pressure-driven open experiment | `INFERRED` |
| CH-b variation and $\chi_b-p$ work | No located primary source publishes the combined local-gap diffuse closed-cell identity | Project energy and topology are specific to this repository | `FORMALLY DERIVED BY THE PROJECT` |
| Complete physical plate traction | No audited source closes two gap-filling liquids, local moving gap, CH-b, wall energy, and actuator mechanics together | Required three-dimensional/asymptotic physics is absent | `UNRESOLVED` |

## 11. Blocking tests and outcome definitions

The readiness outcomes are:

- **H0 — stop:** a dimensional, variational, conservation, pressure-compatibility,
  gravity, or energy-sign failure prevents any H discrete work.
- **H1 — continuum-ready for the next research document:** the formal H continuum
  contract is internally coherent after bounded wording corrections. H1 permits only a
  discrete-invariant specification and later disposable research prototype sequence.
- **H2 — fixed-gap only:** the fixed-gap equations close, but local variable-gap
  variation, compatibility, or work fails. Only fixed-gap discrete-invariant work may
  proceed; plate actuation remains blocked.

The audit would assign H0 if any of these held: phase sums failed; pressure required
missing volume; dimensions failed; density-matched tilt drove relative motion; fixed-gap
unforced energy grew by sign error; pigment ignored carrier phase flux; or an unmodeled
free surface, gas, reservoir, or momentum state was required for closure.

The audit would assign H2 if the CH-b fixed-gap reduction remained valid but the
$q_1$/$b$ variation, neutral boundary term, Neumann compatibility, gauge invariance, or
moving-gap energy identity could not be reproduced.

`FORMALLY DERIVED BY THE PROJECT`: none of those algebraic blockers occurs. The phase
and pressure signs, fixed-gap reduction, inventory budgets, density-contrast gravity,
carrier flux, and formal energy identity reproduce independently.

## 12. Required claim corrections

The following documentation corrections are part of H1 rather than optional polish:

1. `FORMALLY DERIVED BY THE PROJECT`: define $\chi_b$ explicitly as the conjugate of
   the *chosen reduced free energy* at fixed $q_1$.
2. `UNRESOLVED`: state that
   $\mathcal W_b=\int(\chi_b-p)b_t\,dA$ is a formal model-work identity, not complete
   physical top/bottom traction or a plate/actuator constitutive law.
3. `UNRESOLVED`: explicitly exclude wall energies, transverse meniscus curvature,
   top/bottom contact-angle hysteresis, normal viscous traction corrections, vertical
   kinetic energy, plate mechanics, and sharp or rapid plate deformation.
4. `INFERRED`: restrict variable-gap H claims to positive, smooth, volume-neutral,
   small-slope, sufficiently slow histories satisfying the stated shallow/low-inertia
   regime; call sharp local presses inadmissible.
5. `UNRESOLVED`: clarify that $\int\mu S_1dA$ closes only the declared model-energy
   change. Physical conversion/source energy is external and closed-energy tests use
   $S_i=0$.
6. `INFERRED`: backlink Candidate H to this audit and record H1 readiness without
   describing H as a production choice, a numerical result, or a benchmark.

`INFERRED`: if those corrections are not made, the safer textual disposition is H2 because the
baseline's plate-work wording can be read as a stronger physical closure than was
derived.

## 13. Questions for a human specialist

`UNRESOLVED`: a specialist review should answer these without changing H1 into a
production claim:

1. What ordered three-dimensional reduction justifies local
   $b^3/[12\eta(\phi)]$ for the intended amplitude, slope, viscosity ratio, and actuation
   rate envelope?
2. Which regularity class supports the CH-b chain rule and energy identity for weak
   solutions with time-dependent coefficients?
3. Does the leading-order two-liquid reduction require a transverse-curvature,
   wall-energy, or wetting correction even when vertical order is deliberately absent?
4. How should two plate motions that realize the same $b(x,y,t)$ differ in wall work,
   shear, and optical normals?
5. What apparatus measurements can set admissible bounds for $\delta G_b$, $I_c$,
   $I_t$, $R_b$, and gap amplitude without fitting to a desired image?
6. Is affine viscosity adequate over the intended ratio, or should an alternative be a
   separately identified continuum variant?
7. What physical operation, if any, should material exchange represent, and what mass
   and energy supply accompanies it?
8. What minimum $d_{\min}/\ell$ and convergence evidence can support resolved filament
   and droplet claims?

## 14. Final disposition

**H1.** `FORMALLY DERIVED BY THE PROJECT`: Candidate H's gap-weighted chemical
potential, Darcy flux, local pressure compatibility, phase/mass/pigment budgets,
density-contrast gravity, fixed-gap reduction, and formal energy signs are internally
consistent. The audit does not find an algebraic reason to fall back to H2 or stop at
H0.

**Readiness:** after the six claim corrections in section 12, Candidate H is ready for a
discrete-invariant specification. It is not yet a numerical scheme, GPU backend,
passing prototype, benchmark, production solver, or physical plate-force model.
Variable-gap work remains restricted to the smooth shallow/slow envelope; later
evidence must establish actual bounds.

`UNRESOLVED`: Candidate M remains unchanged and blocked on its own
profile/momentum/energy derivation. No H/M comparison protocol begins here.
