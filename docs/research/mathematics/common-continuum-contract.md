# Common Continuum Contract for Candidates H and M

Status: **research specification; Candidate H audited H1; Candidate M blocked; not a
solver selection**

Authority: This document specializes the apparatus selected by
[ADR 0006](../../adr/0006-closed-saturated-thin-gap-cell.md). It does not change that
decision, choose a discretization, or authorize implementation. Read it with the
[cross-review synthesis](../cross-review-synthesis.md), the independent
[apparatus/physics review](../reviews/review-a-apparatus-physics.md) and
[numerical/interface review](../reviews/review-b-numerical-interface.md),
[Candidate H](candidate-h-continuum-spec.md),
[Candidate M](candidate-m-continuum-spec.md), and the
[mathematical review checklist](mathematical-review-checklist.md). Candidate H's
project-specific variation and work identity are independently re-derived in the
[H continuum-readiness audit](review-h-continuum-readiness.md).

The following labels keep source claims separate from project work:

- **SOURCE RESULT** means the linked primary source establishes the stated result in
  its own geometry and assumptions.
- **PROJECT DERIVATION** means the equation below is a proposed continuum adaptation
  for this apparatus; the cited sources do not establish that adaptation.
- **OPEN BLOCKER** means specialist work is required before the affected candidate can
  proceed to a discrete-invariant specification.

## 1. Apparatus and notation

The first backend represents a closed, saturated column of two liquids at every planar
point. It has no free surface, gas, vacuum, cavitation, reservoir, nonmaterial remainder,
vertical ordering, particle population, or sub-grid phase conversion.

Vectors are planar column vectors, second-order tensors are planar tensors, `grad` and
`div` act only in the plane, and `A:B = trace(A^T B)`. SI base dimensions are length
`L`, mass `M`, and time `T`.

| Symbol | Rank and admissible range | Meaning | SI unit |
| --- | --- | --- | --- |
| $\Omega\subset\mathbb R^2$ | fixed bounded Lipschitz domain | planar cell footprint | $\mathrm{m}^2$ as area |
| $\boldsymbol x=(x,y)$ | vector in $\Omega$ | planar position | $\mathrm m$ |
| $t\in[0,T_f]$ | scalar | time | $\mathrm s$ |
| $\boldsymbol n$ | unit vector | outward perimeter normal | $1$ |
| $b(\boldsymbol x,t)$ | scalar, $0<b_-\le b\le b_+<\infty$ | prescribed local plate gap | $\mathrm m$ |
| $b_t=\partial_t b$ | scalar | prescribed gap rate | $\mathrm{m\,s^{-1}}$ |
| $\bar{\boldsymbol u}$ | vector | volume-averaged planar velocity | $\mathrm{m\,s^{-1}}$ |
| $\boldsymbol F=b\bar{\boldsymbol u}$ | vector | total areal volume flux | $\mathrm{m^2\,s^{-1}}$ |
| $\alpha_i$ | scalar, intended in $[0,1]$ | volume fraction of physical liquid $i\in\{0,1\}$ | $1$ |
| $q_i=b\alpha_i$ | scalar, intended in $[0,b]$ | conservative areal amount of phase $i$ | $\mathrm m$ |
| $\boldsymbol F_i$ | vector | areal volume flux of phase $i$ | $\mathrm{m^2\,s^{-1}}$ |
| $S_i$ | scalar | conservative phase-exchange rate per planar area | $\mathrm{m\,s^{-1}}$ |
| $\phi=\alpha_1$ | scalar, intended in $[0,1]$ | binary order parameter/Phase 1 fraction | $1$ |
| $W(\phi)$ | scalar, nonnegative | dimensionless double-well density | $1$ |
| $c_W>0$ | scalar | double-well surface-energy normalization | $1$ |
| $\ell>0$ | scalar | diffuse-interface thickness scale | $\mathrm m$ |
| $\gamma>0$ | scalar | liquid-liquid interfacial tension | $\mathrm{N\,m^{-1}}=\mathrm{J\,m^{-2}}$ |
| $e_\Gamma$ | scalar, nonnegative | diffuse interfacial energy per occupied volume | $\mathrm{J\,m^{-3}}$ |
| $\mathcal E_\Gamma$ | scalar, nonnegative | gap-integrated diffuse interfacial energy | $\mathrm J$ |
| $\mu$ | scalar | chemical potential per exchanged liquid volume | $\mathrm{J\,m^{-3}}=\mathrm{Pa}$ |
| $M(\phi)>0$ | scalar | Cahn-Hilliard mobility | $\mathrm{m^2\,(Pa\,s)^{-1}}$ |
| $\boldsymbol j=-bM\nabla\mu$ | vector | Phase 1 diffusive areal volume flux | $\mathrm{m^2\,s^{-1}}$ |
| $\rho_i>0$ | scalar | pure-phase mass density | $\mathrm{kg\,m^{-3}}$ |
| $\eta_i>0$ | scalar | pure-phase dynamic viscosity | $\mathrm{Pa\,s}$ |
| $\Delta\rho=\rho_1-\rho_0$ | signed scalar | pure-phase density contrast | $\mathrm{kg\,m^{-3}}$ |
| $\Delta\eta=\eta_1-\eta_0$ | signed scalar | pure-phase viscosity contrast | $\mathrm{Pa\,s}$ |
| $\rho(\phi)$ | scalar, positive | mixture density per occupied volume | $\mathrm{kg\,m^{-3}}$ |
| $\eta(\phi)$ | scalar, positive | mixture dynamic viscosity | $\mathrm{Pa\,s}$ |
| $m=b\rho$ | scalar | mixture areal mass | $\mathrm{kg\,m^{-2}}$ |
| $\boldsymbol G$ | vector | mixture areal mass flux | $\mathrm{kg\,m^{-1}\,s^{-1}}$ |
| $p$ | scalar modulo a constant | depth-averaged constraint pressure | $\mathrm{Pa}$ |
| $\boldsymbol g$ | vector | prescribed in-plane gravity | $\mathrm{m\,s^{-2}}$ |
| $\Phi$ | scalar modulo a constant | gravitational potential per mass, $\boldsymbol g=-\nabla\Phi$ | $\mathrm{m^2\,s^{-2}}$ |
| $\boldsymbol f$ | vector | non-pressure volumetric force density | $\mathrm{N\,m^{-3}}$ |
| $c_{ik}$ | scalar, intended in $[0,c_{ik}^{\max}]$ | concentration of pigment $k$ in carrier phase $i$ | $\mathrm{kg\,m^{-3}}$ |
| $a_{ik}=q_i c_{ik}$ | scalar, nonnegative | conservative areal pigment amount | $\mathrm{kg\,m^{-2}}$ |
| $D_{ik}\ge0$ | scalar | pigment diffusivity within its carrier | $\mathrm{m^2\,s^{-1}}$ |
| $R_{ik}$ | scalar | areal pigment source | $\mathrm{kg\,m^{-2}\,s^{-1}}$ |
| $\mathcal W_b$ | scalar rate | formal prescribed-gap work in the chosen reduced energy identity | $\mathrm W$ |

The exact occupancy identities are

$$
\alpha_0+\alpha_1=1,\qquad q_i=b\alpha_i,\qquad q_0+q_1=b.
$$

Phase 0 is a physical liquid, often optically clear. It is never canonicalized as an
empty state.

### Mixture closure

**PROJECT DERIVATION.** The common baseline uses affine volume-fraction interpolation:

$$
\rho(\phi)=\rho_0+(\rho_1-\rho_0)\phi,
\qquad
\eta(\phi)=\eta_0+(\eta_1-\eta_0)\phi.
$$

Positivity follows from positive pure-phase properties if $0\le\phi\le1$. Affine density is also what
makes the diffusive mixture-mass flux below exact. Affine viscosity is a declared
interfacial-mixture closure, not a statement that molecularly immiscible liquids mix.
Harmonic or logarithmic viscosity interpolation would define a different continuum
candidate and is not silently interchangeable with this baseline.

## 2. Admissible prescribed gap histories

Choose only reference scales $L$ (planar length), $B$ (gap), $U$ (planar velocity),
and $T=L/U$ for analysis; none is a production value. An admissible $b$ must satisfy:

1. **Positive bounded gap:** $0<b_-\le b(\boldsymbol x,t)\le b_+<\infty$.
2. **Volume neutrality:**
   $$
   \int_\Omega b(\boldsymbol x,t)\,dA=V_\Omega
   \quad\text{and}\quad
   \int_\Omega b_t\,dA=0
   $$
   for one constant cell volume $V_\Omega$.
3. **Spatial regularity:** at least $b(\cdot,t)\in W^{1,\infty}(\Omega)$ for the
   continuum coefficients; any later strong-form or convergence proof may require
   more regularity.
4. **Temporal regularity:** at least $b\in W^{1,\infty}(0,T_f;L^\infty(\Omega))$;
   no instantaneous gap jump is admissible.
5. **Bounded nondimensional amplitude, slope, and rate:**
   $$
   A_b=\frac{\|b-B\|_\infty}{B},\quad
   G_b=\frac{L}{B}\|\nabla b\|_\infty,\quad
   R_b=\frac{L}{BU}\|b_t\|_\infty
   $$
   must lie inside a later evidenced regime. The physical plate slope is
   $\|\nabla b\|_\infty=(B/L)G_b$; a shallow-gap derivation requires this to be
   small. This document invents no universal thresholds.
6. **Closed-boundary compatibility:** volume neutrality must make the Neumann pressure
   constraint solvable with $\boldsymbol F\cdot\boldsymbol n=0$. No boundary supplies
   the missing volume.
7. **Canonical-test rest:** $b_t(\cdot,0)=b_t(\cdot,T_f)=0$ for press/lift cycles,
   with forcing also returned to its declared rest state.

The allowable envelope must later be set by a thin-gap asymptotic derivation, physical
apparatus measurements, and convergence/sensitivity evidence. A control may directly
generate a volume-neutral field or project a requested field into this admissible set;
that is a planning semantic, not a numerical prescription.

These kinematic conditions do not by themselves validate Candidate H's local parabolic
permeability. The [H audit](review-h-continuum-readiness.md) restricts variable-gap H to
positive, spatially and temporally smooth, volume-neutral, small-slope, sufficiently
slow histories within $\delta\ll1$, $\delta G_b\ll1$, $I_c\ll1$, and $I_t\ll1$.
Sharp steps, creases, point-like presses, instantaneous changes, and rapid small-footprint
presses are inadmissible for H even if their gap integral is neutral. Candidate M must
establish its own envelope if its continuum blocker is later closed.

## 3. Moving-gap volume and phase conservation

For every fixed planar subregion $A\subset\Omega$, saturation gives the integral balance

$$
\frac{d}{dt}\int_A b\,dA=-\int_{\partial A}\boldsymbol F\cdot\boldsymbol n_A\,ds.
$$

**PROJECT DERIVATION.** Localization yields

$$
b_t+\nabla\cdot\boldsymbol F=0,
\qquad \boldsymbol F=b\bar{\boldsymbol u}.
$$

[Savina, Akinyemi, and Savin](https://doi.org/10.1088/1751-8121/aa9adc)
derive the analogous divergence modification for a sharp two-fluid Hele-Shaw problem
with a spatially uniform time-dependent gap and sinks/sources. That source does not
establish local $b(\boldsymbol x,t)$, a closed finite cell, diffuse interfaces, or the
project energy law.

The phase balances are

$$
\partial_t q_i+\nabla\cdot\boldsymbol F_i=S_i,
\qquad
S_0+S_1=0,
$$

with the shared flux split

$$
\boldsymbol F_1=\phi\boldsymbol F+\boldsymbol j,
\qquad
\boldsymbol F_0=(1-\phi)\boldsymbol F-\boldsymbol j.
$$

Thus $\boldsymbol F_0+\boldsymbol F_1=\boldsymbol F$, and summing the two phase
equations gives the prescribed gap equation exactly at continuum level. The named
quantities are deliberately distinct:

- $\bar{\boldsymbol u}$ is velocity, not conserved volume per unit width;
- $\boldsymbol F$ is total areal volume flux;
- $\boldsymbol F_i$ includes advective and diffusive phase transport;
- $\boldsymbol j$ is equal-and-opposite liquid-volume diffusion, not a source; and
- $S_1=s$, $S_0=-s$ is local conservative material exchange, not boundary injection.

The corresponding exact mixture-mass balance is

$$
\partial_t(b\rho)+\nabla\cdot\boldsymbol G=\Delta\rho\,S_1,
\qquad
\boldsymbol G=\rho\boldsymbol F+\Delta\rho\,\boldsymbol j.
$$

**SOURCE RESULT / PROJECT ADAPTATION.** Unequal-density diffuse-interface theories show
that volume-averaged velocity is not itself the density flux and that the diffusive mass
flux must enter momentum transport
([Abels, Garcke, and Grün](https://doi.org/10.1142/S0218202511500138);
[Dedè, Garcke, and Lam](https://doi.org/10.1007/s00021-017-0334-5)). Those models
have fixed geometry. Multiplication by the project gap and use of the local moving-gap
constraint are adaptations, not results of those papers.

If $\rho_0\ne\rho_1$, material exchange preserves occupied liquid volume but changes
mass by $\Delta\rho\int S_1dA$. It is therefore an externally accounted conversion or
authoring operation, not a closed-system mass invariant. Closed-energy tests set
$S_i=0$ unless an incoming mass, velocity, and energy convention is declared. In
Candidate H, $\int\mu S_1dA$ records only the change of the declared reduced free and
gravitational energy. It is not complete physical source power: chemistry, enthalpy,
source-apparatus work, and other incoming energy remain outside the model and require a
separately labeled ledger.

## 4. Shared binary phase-interface model

### 4.1 Option CH-b: gap-weighted Cahn-Hilliard

Let

$$
W(\phi)=\phi^2(1-\phi)^2,
\qquad
c_W=\int_0^1\sqrt{2W(s)}\,ds.
$$

**PROJECT DERIVATION.** The gap-integrated interfacial free energy is

$$
\mathcal E_\Gamma[b,\phi]
=\int_\Omega b\,e_\Gamma(\phi,\nabla\phi)\,dA,
\qquad
e_\Gamma=\frac{\gamma}{c_W}
\left(\frac{\ell}{2}|\nabla\phi|^2+\frac{W(\phi)}{\ell}\right).
$$

$e_\Gamma$ has units $\mathrm{J\,m^{-3}}$ and $\mathcal E_\Gamma$ has units joules.
Varying the conservative amount $q_1=b\phi$ at fixed $b$, integrating by parts, and
using the neutral natural boundary condition gives

$$
\mu_\Gamma=\frac{\delta\mathcal E_\Gamma}{\delta q_1}
=\frac{\gamma}{c_W}
\left[
\frac{W'(\phi)}{\ell}
-\frac{\ell}{b}\nabla\cdot(b\nabla\phi)
\right].
$$

The $(1/b)\nabla\cdot(b\nabla\phi)$ term is required by variation of the
gap-weighted energy. Reusing the constant-depth $-\ell\Delta\phi$ chemical potential
would omit a gap-gradient term.

With $\boldsymbol g=-\nabla\Phi$, define the differential chemical potential

$$
\mu=\mu_\Gamma+\Delta\rho\,\Phi,
\qquad
\boldsymbol j=-bM(\phi)\nabla\mu.
$$

Then the shared Phase 1 equation is

$$
\partial_t(b\phi)
+\nabla\cdot\left(\phi\boldsymbol F-bM\nabla\mu\right)=S_1.
$$

The equivalent capillary force per occupied volume is
$-\phi\nabla\mu_\Gamma$; $\mu_\Gamma\nabla\phi$ differs by
$\nabla(\phi\mu_\Gamma)$ and therefore by a pressure redefinition. Each candidate
must use one convention consistently. The differential gravity contribution is
$\Delta\rho\phi\boldsymbol g$.

For stress bookkeeping, let $\kappa=\gamma\ell/c_W>0$ (a scalar with units
$\mathrm{N}$), let $\boldsymbol I$ be the dimensionless planar identity tensor, and
define the in-plane
Korteweg-like stress

$$
\boldsymbol\Sigma_\Gamma
=\left(e_\Gamma-\phi\mu_\Gamma\right)\boldsymbol I
-\kappa\nabla\phi\otimes\nabla\phi.
$$

At constant $b$, $\nabla\cdot(b\boldsymbol\Sigma_\Gamma)
=-b\phi\nabla\mu_\Gamma$. At spatially varying $b$, direct differentiation gives

$$
\nabla\cdot(b\boldsymbol\Sigma_\Gamma)
=-b\phi\nabla\mu_\Gamma
+(e_\Gamma-\phi\mu_\Gamma)\nabla b.
$$

Thus a constant-depth stress divergence cannot be copied into the variable-gap problem
without also accounting for its geometric plate-traction term. The candidate equations
use the chemical-force form $-b\phi\nabla\mu_\Gamma$ and keep gap geometry/work
explicit. Whether an inertial depth integration moves part of the displayed geometric
term into plate traction is one of Candidate M's specialist questions.

At fixed $b$, this has the structure of Darcy-Cahn-Hilliard and
Cahn-Hilliard/momentum models studied in primary literature
([Feng and Wise](https://doi.org/10.1137/110827119);
[Dedè, Garcke, and Lam](https://doi.org/10.1007/s00021-017-0334-5)). Neither source
derives the project local moving-gap energy, chemical potential, or plate work.

The formal phase-diffusion dissipation is

$$
\mathcal D_\phi=\int_\Omega bM|\nabla\mu|^2\,dA\ge0.
$$

Mobility controls physical/model diffusion and relaxation; $\ell$ controls interface
thickness and the smallest meaningful represented structure. They are continuum-model
parameters as well as later resolution parameters. The sharp-interface scaling reported
by [Magaletti et al.](https://doi.org/10.1017/jfm.2012.461) belongs to a fixed-domain
Cahn-Hilliard/Navier-Stokes asymptotic problem and does not set universal project values.
This continuum specification sets no grid-to-$\ell$ ratio. The later numerical
specification must declare a minimum meaningful structure through a dimensionless
$d_{\min}/\ell$, demonstrate its sensitivity, and make no resolved-physics claim for
features below that declared scale.

Polynomial Cahn-Hilliard does **not** mathematically guarantee $0\le\phi\le1$ pointwise.
Singular potentials or particular degenerate mobilities alter that analysis. Phase bounds
therefore remain a mandatory diagnostic rather than an asserted invariant.

When two same-phase diffuse profiles overlap, CH-b permits immediate diffuse-interface
merger. This is the prototype's declared immediate-coalescence policy, not prediction of
drainage-film rupture. [Yue, Zhou, and Feng](https://doi.org/10.1063/1.2364144) show
premature diffuse-interface coalescence in a different three-dimensional drop/interface
problem; that result motivates the warning but does not predict this cell's merger time.

### 4.2 Option CDI-b: gap-weighted conservative second-order transport

The fixed-volume conservative diffuse-interface equation studied by
[Mirjalili, Ivey, and Mani](https://arxiv.org/abs/1803.01262) uses diffusion and
interface sharpening in a second-order PDE. Its direct gap-weighted adaptation would be

$$
\partial_t(b\phi)+\nabla\cdot(\phi\boldsymbol F+\boldsymbol j_{\mathrm{CDI}})=S_1,
$$

$$
\boldsymbol j_{\mathrm{CDI}}
=-b\Gamma_\phi
\left[
\ell\nabla\phi-\phi(1-\phi)
\frac{\nabla\phi}{|\nabla\phi|}
\right],
$$

where $\Gamma_\phi$ is a velocity scale and the unit normal needs a declared
$|\nabla\phi|=0$ convention. It conserves $q_1$ under no flux at continuum level.

The published boundedness result is tied to a specified constant-volume discrete scheme
and parameter restrictions; it is not a continuum maximum principle for the local
moving-gap adaptation. More importantly, second-order phase-field models do not possess
a known thermodynamic energy law from which their capillary term follows
([Mirjalili, Khanwale, and Mani](https://doi.org/10.1016/j.jcp.2022.111795)). Adopting
a Cahn-Hilliard free-energy force alongside CDI-b would be an additional comparison,
not a derived joint model. Its regularization flux would still contribute
$\Delta\rho\boldsymbol j_{\mathrm{CDI}}$ to mass and must be included in Candidate M's
momentum flux, as emphasized for fixed-volume conservative phase fields by
[Mirjalili and Mani](https://doi.org/10.1016/j.jcp.2020.109918).

### 4.3 Recommendation

**Bounded research recommendation:** use CH-b as Candidate H's continuum interface
model under the H1 disposition in the
[H audit](review-h-continuum-readiness.md). The audit independently reproduces the
gap-weighted variation and narrows its gap-work meaning; it does not prove
well-posedness, physical plate traction, or a numerical energy law. CH-b remains the
recommended common interface hypothesis for any future M closure, subject to M's
blocked energy derivation. This keeps later comparison focused on flow closure and
provides the same conserved amount, capillary semantics, chemical potential, mobility,
interface scale, and formal free-energy budget. CDI-b remains a documented alternative,
not a third candidate. It should be reconsidered only if boundedness/coarsening evidence
outweighs the loss of a common derived energy structure and its moving-gap equation is
derived rather than assumed.

## 5. Pigment mathematics and optical path

Pigment $k$ carried by phase $i$ uses $a_{ik}=q_i c_{ik}$ as the evolved continuum
amount. **PROJECT DERIVATION:**

$$
\partial_t a_{ik}
+\nabla\cdot\left(c_{ik}\boldsymbol F_i
-q_iD_{ik}\nabla c_{ik}\right)=R_{ik}.
$$

This equation uses the complete carrier flux $\boldsymbol F_i$, including phase
diffusion, rather than $b\alpha_i\bar{\boldsymbol u}$ alone. The factor $q_i$ makes
pigment diffusion vanish with its carrier. The primitive concentration is interpreted
only where $q_i>0$; admissible states satisfy

$$
0\le a_{ik}\le c_{ik}^{\max}q_i,
\qquad a_{ik}=0\ \text{where}\ q_i=0.
$$

The continuum equation conserves $\int a_{ik}dA$ when $R_{ik}=0$ and its boundary flux
vanishes, but it does not by itself guarantee the concentration bound. Conservative
injection prescribes $R_{ik}$ and records its integral. Pigment exchange between phases
is prohibited in the first model; adding it would require equal-and-opposite transfer
kinetics and partition data.

Pigment is **physically passive and optically active**: it does not alter $\rho$, $\eta$,
$\gamma$, $M$, or $\mu$. For wavelength $\lambda$, one compatible Beer-Lambert optical
depth is

$$
\tau_\lambda
=\sum_i\zeta_{i,\lambda}q_i
+\sum_{i,k}\xi_{ik,\lambda}a_{ik},
$$

where wavelength $\lambda$ has units metres, $\zeta_{i,\lambda}$ has units
$\mathrm{m^{-1}}$, $\xi_{ik,\lambda}$ has units
$\mathrm{m^2\,kg^{-1}}$. Thus $q_i$ is the per-phase optical path thickness without
vertical order. Interface-normal/curvature diagnostics may support the separately
labeled artistic meniscus response; no liquid-air normal exists.

For planning-level optical semantics, define the effective upper-plate normal relative
to a flat lower reference plane by the dimensionless three-vector

$$
\boldsymbol n_b
=\frac{(-\partial_xb,-\partial_yb,1)}
{\sqrt{1+|\nabla b|^2}}.
$$

If physical deformation is divided between two plates, $b$ alone does not determine
their two individual normals; that placement must be separately prescribed. Where
$|\nabla\phi|>0$, the represented in-plane liquid-liquid normal and curvature proxy are

$$
\boldsymbol n_\Gamma=\frac{\nabla\phi}{|\nabla\phi|},
\qquad
\mathcal K_\Gamma=-\nabla\cdot\boldsymbol n_\Gamma
\quad [\mathcal K_\Gamma]=\mathrm{m^{-1}}.
$$

They are undefined away from the diffuse interface and must carry validity semantics.
The planning `ThinLayerOpticalState` therefore means physical $b$, $q_i$, phase identity,
carrier pigment $a_{ik}$ or supported $c_{ik}$, an effective/prescribed plate normal,
and valid liquid-liquid interface diagnostics. It contains no free-liquid-surface normal
or vertical layer order. Any dark/bright meniscus, edge focusing, refraction, or
caustic-like response remains renderer work; meniscus response is an explicitly
**artistic real-time approximation** rather than a continuum-force result. This is a
semantic contract, not a code or storage definition.

The carrier-flux principle is analogous to the consistent scalar transport developed
for fixed-volume phase fields by
[Mirjalili, Khanwale, and Mani](https://web.stanford.edu/group/ctr/ResBriefs/2022/15_Mirjalili.pdf).
That source does not establish pigment chemistry, CH-b, or moving-gap transport.

## 6. Gravity and performer forcing

Decompose density as $\rho=\rho_0+\Delta\rho\phi$. In a closed saturated cell,

$$
b\rho\boldsymbol g
=b\rho_0\boldsymbol g+b\Delta\rho\phi\boldsymbol g.
$$

Because $\boldsymbol g=-\nabla\Phi$, the uniform common-density term is absorbed into
the constraint pressure by $p^*=p+\rho_0\Phi$. Only density contrast, or another
differential material force, drives relative rearrangement. A density-matched cell has a
tilt-null response after the pressure adjusts. Tilt is not a free-surface tray sliding
bodily downhill.

Forcing categories remain separate continuum inputs:

| Category | Continuum meaning | Conservation/work consequence |
| --- | --- | --- |
| Physical gravity | Conservative potential $\Phi$; only $\Delta\rho$ drives phase contrast | Included in free energy; common component shifts pressure |
| Local mechanical impulse | Time-bounded declared $\boldsymbol f_I(\boldsymbol x,t)$ | Adds $\int\boldsymbol f_I\cdot\boldsymbol F\,dA$ in H or $\int b\boldsymbol f_I\cdot\bar{\boldsymbol u}\,dA$ in M |
| Shear/stirring | Declared tangential volumetric force $\boldsymbol f_S$ | Same external-work ledger; walls may absorb net momentum |
| Angular/centrifugal action | Either a declared rotating-frame law with centrifugal, Euler, and (for M) Coriolis terms, or a nonphysical force law | Cannot be inferred from an `angular impulse` label; H has no inertial memory |
| Prescribed gap actuation | Changes admissible $b$, never a hidden body force | Formal pressure/reduced-energy work ledger required; not complete plate traction |
| Conservative material exchange | $S_0=-S_1$ | Preserves volume; may change mass and reduced free energy; physical source energy is external |
| Pigment injection | $R_{ik}$ | Changes pigment inventory and optics, not liquid volume |
| Future artistic force | Explicitly nonphysical, separately labeled | Deferred; never silently called gravity or plate mechanics |

The conceptual interaction vocabulary is not an implementation API.

## 7. Boundary and initial conditions

For both candidates, the perimeter is closed:

$$
\boldsymbol F\cdot\boldsymbol n=0,
\qquad
\boldsymbol j\cdot\boldsymbol n=0,
\qquad
\boldsymbol F_i\cdot\boldsymbol n=0.
$$

Pigment has no total carrier-relative boundary flux:

$$
\left(c_{ik}\boldsymbol F_i-q_iD_{ik}\nabla c_{ik}\right)
\cdot\boldsymbol n=0.
$$

The CH-b neutral-wetting baseline is

$$
\boldsymbol n\cdot\nabla\phi=0,
\qquad
\boldsymbol n\cdot\nabla\mu=0.
$$

It represents a $90^\circ$ neutral in-plane intersection at the perimeter. It excludes
preferential wall affinity, pinning, hysteresis, and prescribed non-neutral contact
angles. Because both liquids occupy the plate depth average, top/bottom wetting layers
are not resolved. Nor are transverse meniscus curvature, top/bottom wall energies,
contact-angle hysteresis, or wall-film corrections. Non-neutral wetting remains deferred
until material/contact evidence and a gap-consistent wall-energy variation exist. These
are unresolved physical extensions, not renderer physics. The no-slip moving-contact-line
singularity identified by [Huh and Scriven](https://doi.org/10.1016/0021-9797(71)90188-3)
is therefore not claimed to be solved.

Fix the pressure gauge by

$$
\int_\Omega p(\boldsymbol x,t)\,dA=0.
$$

Initial data must satisfy $q_i(0)=b(0)\alpha_i(0)$,
$q_0(0)+q_1(0)=b(0)$, intended phase bounds, and pigment support/bounds. Candidate M
also requires $\nabla\cdot(b\bar{\boldsymbol u})=-b_t$ initially; Candidate H obtains
its flux from its instantaneous pressure closure. The M tangential side condition is
left candidate-specific, but it must do no unrecorded boundary work.

## 8. Shared nondimensionalization

Use reference properties $\rho_r,\eta_r$, reference mobility $M_r$, gravity magnitude
$g_r$, and the scales $L,B,U,T=L/U$. Pigment groups use the applicable $D_{ik}$.
No Earth-specific liquid values are defaults.

| Group | Definition | Meaning and candidate use | Visual influence / limiting statement | Fairness treatment |
| --- | --- | --- | --- | --- |
| Gap aspect ratio | $\delta=B/L$ | Shallow-gap premise; H and M | confinement; $\delta\to0$ supports depth averaging | hold common |
| Gap amplitude | $A_b=\|b-B\|_\infty/B$ | coefficient variation; H and M | press/lift contrast; $A_b\to0$ gives fixed uniform $b=B$ | hold common histories |
| Gap slope | $G_b=(L/B)\|\nabla b\|_\infty$ | nondimensional geometry gradient; actual slope $\delta G_b$ | focusing around gap relief; $G_b\to0$ removes local relief | hold common |
| Gap actuation rate | $R_b=L\|b_t\|_\infty/(BU)$ | squeeze rate; H and M | lag/pressure during actuation; $R_b\to0$ gives stationary geometry | hold common history; candidates report native work |
| In-plane Reynolds | $Re_L=\rho_rUL/\eta_r$ | primarily M | momentum persistence and reversal; $Re_L\to0$ removes planar inertial freedom | report; do not force H outside regime |
| Convective inertia/drag | $I_c=Re_L\delta^2=\rho_rUB^2/(\eta_rL)$ | H requires small; M may retain it | overshoot and advective memory; $I_c\to0$ approaches H drag balance | map through matched flux/time observables |
| Unsteady inertia/drag | $I_t=\rho_rB^2/(\eta_rT)$ | H requires small; M closure depends on it | response lag/cessation; $I_t\to0$ gives quasisteady gap profile | map and sweep |
| Drag/inertia | $\mathscr D=12/I_c$ | reciprocal comparison for M | wall-damped versus persistent motion; $\mathscr D\to\infty$ is drag dominated | report candidate-native |
| Capillary | $Ca=\eta_rU/\gamma$ | H and M | deformation versus restoration; $Ca\to0$ is capillary dominated and $Ca^{-1}\to0$ removes capillary force | hold common or match deformation |
| Weber | $We=\rho_rU^2L/\gamma=Re_LCa$ | M chiefly | inertial/interface competition; $We\to0$ removes inertial interface deformation | report, not an H eligibility target |
| Density-contrast Bond | $Bo_\Delta=|\Delta\rho|g_rL^2/\gamma$ | H and M | differential tilt versus capillarity; zero gives tilt-null | hold common |
| Cahn | $Cn=\ell/L$ | shared CH-b | diffuse width/minimum meaningful feature; $Cn\to0$ is only a formal sharp limit | hold common continuum value, later sweep |
| Phase Péclet | $Pe_\phi=UL/(M_r\mu_r)$, $\mu_r=\gamma/\ell$ | shared CH-b | advection versus phase diffusion; $Pe_\phi\to\infty$ is vanishing mobility | hold common where stable; sweep |
| Mobility | $\mathcal M=M_r\mu_r/(UL)=Pe_\phi^{-1}$ | shared CH-b | relaxation/coarsening; $\mathcal M\to0$ gives material advection formally | hold common |
| Pigment Péclet | $Pe_{ik}=UL/D_{ik}$ | both | carrier mixing versus detail; $Pe_{ik}\to\infty$ removes pigment diffusion | hold by pigment/material trace |
| Density ratio | $R_\rho=\rho_1/\rho_0$ | both; mass consistency crucial for M | differential gravity and momentum; $R_\rho\to1$ is density matched | hold common |
| Viscosity ratio | $R_\eta=\eta_1/\eta_0$ | both | mobility contrast/fingering tendency; $R_\eta\to1$ gives uniform viscosity | hold common |

There are no universal validity thresholds in this document. H and M share physical
geometry, phase, and forcing groups. Candidate-specific inertia/drag parameters should
be compared through matched observable flux, response time, and deformation rather than
by pretending their native closure coefficients are identical.

## 9. Continuum invariants and budgets

| Quantity | Expected statement | Classification | Conditions / caveat |
| --- | --- | --- | --- |
| Total gap volume | $d\int b\,dA/dt=0$ | exact prescribed invariant | admissible $b$ and closed perimeter |
| Phase inventory | $d\int q_i dA/dt=\int S_i dA$ | exact continuum budget | no phase boundary flux |
| Summed closure | $q_0+q_1=b$ and summed residual zero | exact algebraic/continuum identity | consistent initial data and flux/source sums |
| Mixture mass | $d\int b\rho dA/dt=\Delta\rho\int S_1dA$ | exact continuum budget | affine density and consistent $\boldsymbol G$ |
| Pigment | $d\int a_{ik}dA/dt=\int R_{ik}dA$ | exact continuum budget | no pigment boundary flux |
| Phase/pigment bounds | intended intervals | diagnostic expectation | not guaranteed by polynomial CH-b or transport alone |
| Interface energy | variational $\mathcal E_\Gamma$ | formal energy functional | gap-weighted derivation; not a proof of solutions |
| Phase diffusion | $\mathcal D_\phi\ge0$ | formal dissipation | $M\ge0$ and no-flux boundary |
| Momentum | source/drag/wall balance, M only | balance, not invariant | closed walls and drag exchange momentum |
| Kinetic energy | Candidate M only | formal identity if its flux/profile closure supports it | currently blocked for a unique M closure |
| Darcy drag / viscous stress | nonnegative dissipation | formal inequality term | closure-specific |
| Body-force work | force dotted with matching volume flux/velocity | diagnostic/formal work | sign and provenance recorded |
| Gap-actuation work | pressure plus chosen reduced-free-energy geometry conjugate | formal model work, not complete plate traction | independently reproduced for H; M profile contribution unresolved |
| Material exchange work | $\int\mu S_1dA$ plus any separately declared physical source ledger | reduced-model source term / unresolved physical supply | H tests set $S_i=0$ unless external energy is declared; source velocity and energy also needed for M |

A discrete method must earn its own versions of these properties. This document does not
claim that a continuum identity survives a grid, solver tolerance, limiter, or time step.

## 10. Common observables and candidate-native state

| Meaning | Common observable | Candidate H native state | Candidate M native state |
| --- | --- | --- | --- |
| Prescribed geometry | $b,b_t$ | coefficient/history | coefficient/history |
| Phase amounts | $q_0,q_1$ | $b,\phi$ | $b,\phi$ |
| Phase fraction | $\alpha_i=q_i/b$ | $\phi$ and $1-\phi$ | $\phi$ and $1-\phi$ |
| Total areal flux | $\boldsymbol F$ | primary Darcy flux | $b\bar{\boldsymbol u}$ |
| Pressure | gauge-fixed $p$ and pressure work | elliptic constraint state | moving-gap constraint multiplier |
| Interface location | chosen $\phi$ isocontour, normally $\phi=1/2$ | derived | derived |
| Chemical potential | $\mu$ | native CH-b state/diagnostic | native CH-b state/diagnostic |
| Capillary diagnostic | $\nabla\phi$, interface normal where defined, $\mu_\Gamma$, optional curvature proxy | derived | derived |
| Pigment amount | $a_{ik}$ and supported $c_{ik}$ | conservative carrier field | conservative carrier field |
| Energy/work | $\mathcal E_\Gamma$, phase dissipation, body/plate/source work | drag budget | kinetic, viscous, drag, and work budgets if M closes |
| Optical path | $q_i$ and $a_{ik}$ | semantic export | semantic export |
| Velocity/momentum | $\bar{\boldsymbol u}=\boldsymbol F/b$ | derived, no independent momentum | $\bar{\boldsymbol u}$ and $b\rho\bar{\boldsymbol u}$ native |
| Later numerical evidence | normalized closure, inventory, bounds, residuals, sensitivity | later discrete diagnostics | later discrete diagnostics |

The renderer-facing contract uses the common physical meanings, not pressure potentials,
profile coefficients, solver residuals, or other candidate-native fields.

## 11. Canonical continuum tests

No tolerance is assigned here.

| Test | Prescribed continuum data | Expected outcome |
| --- | --- | --- |
| Constant-gap rest | fixed $b$, equilibrium $\phi$, zero forcing | zero H flux; zero M velocity; inventories and energy stationary |
| Static circular inclusion | fixed $b$, CH equilibrium profile | spatially constant generalized chemical potential and candidate-native pressure balance; no claim of exact sharp Laplace law at finite $\ell$ |
| Density-matched tilt | $\Delta\rho=0$, change $\boldsymbol g$ | pressure absorbs common force; no relative phase motion |
| Density-contrast tilt | $\Delta\rho\ne0$ | differential rearrangement consistent with $Bo_\Delta$, closed volume, and energy/work balance |
| Volume-neutral press/lift | smooth $b_t$, zero integral, rest endpoints, shallow/slow H envelope | $\nabla\cdot\boldsymbol F=-b_t$, exact gap/phase closure, recorded formal pressure/reduced-energy work; no physical plate-force claim |
| Uniform phase under moving gap | constant initial $\phi$, $S=0$ | uniform $\phi$ remains a solution when chemical/differential forces are uniform; $q_i=\alpha_i b$ changes with the gap |
| Conservative material exchange | compact $S_1=-S_0$ | phase budgets change only by source; gap unchanged; unequal-density mass change recorded |
| Pigment follows one carrier | pigment in one phase, no cross-interface exchange | $a_{ik}$ uses that phase's complete flux, stays unsupported where carrier is absent in the admissible solution |
| Fixed-gap reduction | $b=B$, $b_t=0$ | ordinary divergence-free volume flux; H reduces to fixed-gap Darcy-CH; M must reduce to its fixed-gap stated closure |
| Zero-inertia reduction | remove M time/convective/in-plane-stress terms | M wall-drag balance must reduce to H if the same coefficient and phase force are used |
| Zero surface tension | $\gamma\to0$ with phase equation otherwise declared | capillary force/energy vanish; this singular limit does not remove the need for an interface transport law |
| Vanishing mobility | $M\to0$ | phase diffusion vanishes and interface becomes materially advected; equilibrium regularization and mathematical well-posedness may be lost |

## 12. Primary-source adaptation ledger

Every use below identifies the source geometry and the project's relationship to it.

| Primary source | Original problem | Project use | What it does not establish |
| --- | --- | --- | --- |
| [Savina, Akinyemi, and Savin (2017)](https://doi.org/10.1088/1751-8121/aa9adc) | sharp two-fluid, spatially uniform moving gap, planar free boundary, sinks/sources, no surface tension | **Compare/adapt** moving-gap volume balance | local $b(x,y,t)$, closed finite boundary, diffuse energy, or volume-neutral actuator |
| [Feng and Wise (2012)](https://doi.org/10.1137/110827119) | binary diffuse Darcy-Cahn-Hilliard on a fixed domain/depth | **Adopt** fixed-gap structure; **adapt** gap weighting and plate work | local moving gap, unequal-density mass flux, or project discretization |
| [Dedè, Garcke, and Lam (2018)](https://doi.org/10.1007/s00021-017-0334-5) | unequal-density diffuse Hele-Shaw model at fixed gap | **Compare/adapt** volume-averaged density and capillary/Darcy coupling | prescribed local plate motion or this energy identity |
| [Abels, Garcke, and Grün (2012)](https://doi.org/10.1142/S0218202511500138) | full-dimensional fixed-domain binary CH/momentum model, unequal density | **Adopt** mass-flux/momentum-consistency requirement; **adapt** depth integration | thin-gap profile coefficients, wall drag, or moving plates |
| [Mirjalili, Ivey, and Mani (2020)](https://arxiv.org/abs/1803.01262) | fixed-volume incompressible second-order conservative phase field and specified discretization | **Compare** CDI-b and boundedness claim | moving-gap maximum principle or thermodynamic capillary law |
| [Mirjalili and Mani (2021)](https://doi.org/10.1016/j.jcp.2020.109918) | fixed-volume two-phase momentum with conservative second-order phase transport | **Adopt** consistent mass/momentum-flux requirement; **compare** kinetic-energy mechanism | depth averaging, local $b$, wall drag, or plate work |
| [Mirjalili, Khanwale, and Mani (2023)](https://doi.org/10.1016/j.jcp.2022.111795) | fixed-volume second-order phase-field surface-force comparisons | **Compare** force semantics and lack of native energy law | universal force choice or moving-gap balance |
| [Logvinov (2016)](https://doi.org/10.1016/j.actaastro.2016.02.022) | constant-gap, miscible displacement under microgravity; hierarchy of depth-averaged models | **Compare** parabolic-profile inertial and wall-drag closures | immiscible CH coupling, local moving gap, closed boundary, or energy law |
| [Plouraboué and Hinch (2002)](https://doi.org/10.1063/1.1446884) | fixed-gap sharp two-layer Kelvin-Helmholtz stability with gapwise profile analysis | **Compare** inertial profile sensitivity | general nonlinear two-phase moving-gap closure |
| [Thompson, Juel, and Hazel (2014)](https://doi.org/10.1017/jfm.2014.100) | sharp air finger in a channel with fixed spatial depth variation | **Compare** $b$-dependent permeability/topography | two liquids under local time-dependent plate motion |
| [Zheng, Kim, and Stone (2015)](https://doi.org/10.1103/PhysRevLett.115.174501) | sharp radial air/oil displacement with global lifting and injection | **Compare** gap-rate effects | closed volume-neutral local press/lift |
| [Magaletti et al. (2013)](https://doi.org/10.1017/jfm.2012.461) | fixed-domain binary CH/Navier-Stokes sharp-interface asymptotics | **Compare** $Cn$/mobility limits | a universal moving-gap mobility or resolution rule |
| [Yue, Zhou, and Feng (2006)](https://doi.org/10.1063/1.2364144) | three-dimensional diffuse-interface drop/interface coalescence | **Compare** topology warning | project merger time or drainage physics |

## 13. Common-contract disposition

The apparatus, conserved variables, moving-gap continuity, source semantics, shared
CH-b hypothesis, pigment transport, gravity semantics, boundary conditions, observables,
and continuum tests are bounded enough for specialist criticism. They are not a proof of
well-posedness and do not authorize a numerical method.

Candidate H has the H1 continuum disposition recorded in the
[independent audit](review-h-continuum-readiness.md) after narrowing its plate-work,
source-energy, and variable-gap claims. H1 permits the next discrete-invariant
specification only; it is not implementation authorization, a numerical result, a
benchmark, or production selection. Candidate M cannot proceed until its depth-averaged
momentum/profile and moving-plate work closure are selected by a bounded derivation; see
[Candidate M](candidate-m-continuum-spec.md). No conclusion here ranks the candidates or
starts an H/M comparison protocol.
