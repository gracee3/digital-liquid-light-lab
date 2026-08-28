# Candidate H Discrete State and Operators

Status: **research specification for specialist criticism; no implementation,
precision, storage layout, performance claim, or production solver is authorized**

Authority: [ADR 0006](../../adr/0006-closed-saturated-thin-gap-cell.md),
[ADR 0007](../../adr/0007-sequence-candidate-h-research-backend.md), the
[common continuum contract](../mathematics/common-continuum-contract.md), the
[Candidate H continuum specification](../mathematics/candidate-h-continuum-spec.md),
and the [H continuum-readiness audit](../mathematics/review-h-continuum-readiness.md).
Time levels and solve schedules are specified separately in
[H time coupling and solves](h-time-coupling-and-solves.md); demonstrations and
acceptance logic are in [H discrete invariants and gates](h-discrete-invariants-and-gates.md).

This document evaluates and accepts the proposed uniform Cartesian finite-volume
layout as the **reference research layout**. “Reference” means that independent closure
verification has one unambiguous algebraic target. Review C's bounded corrections are
incorporated here, but implementation planning remains unauthorized until that closure
is independently verified. This document does not select a production method or a GPU
representation.

The evidence labels used throughout the numerics packet are:

- **DIRECTLY ADOPTED** — a cited primary result is used only in its published fixed-
  geometry setting;
- **ADAPTED** — a published construction informs a changed geometry, variable, or
  coefficient, and the published proof is not claimed for the change;
- **PROJECT-ORIGINAL** — the displayed discrete definition or derivation is made by
  this project; and
- **UNRESOLVED** — the claimed property needs analysis or evidence not supplied here.

## 1. Discrete domain, indices, and locations

The first research grid restricts the fixed planar footprint to the rectangle

$$
\Omega=[0,L_x]\times[0,L_y]
$$

and partitions it into $N_xN_y$ uniform finite volumes. This is a discrete research
restriction inside the apparatus selected by ADR 0006, not a change to the continuum
apparatus. Curved boundaries, cut cells, mesh adaptivity, and non-Cartesian grids require
new operator and boundary proofs.

Let

$$
h_x=L_x/N_x,\qquad h_y=L_y/N_y,\qquad |C|=h_xh_y.
$$

Cell $C_{ij}$ has $0\le i<N_x$, $0\le j<N_y$ and center
$((i+\tfrac12)h_x,(j+\tfrac12)h_y)$. An $x$-face is
$f^x_{i+1/2,j}$ and is oriented in $+x$; a $y$-face is
$f^y_{i,j+1/2}$ and is oriented in $+y$. For an interior oriented face $f$, $L(f)$
and $R(f)$ are its lower- and higher-coordinate cells, $A_f$ is its physical face
length, and $d_f$ is the center-to-center distance. Thus

$$
A_f=\begin{cases}h_y,&f\text{ is an }x\text{-face},\\h_x,&f\text{ is a }y\text{-face},\end{cases}
\qquad
d_f=\begin{cases}h_x,&f\text{ is an }x\text{-face},\\h_y,&f\text{ is a }y\text{-face}.
\end{cases}
$$

The active face set $\mathcal F_h^\circ$ contains each interior face once. Boundary
faces exist for flux bookkeeping but carry prescribed zero normal total, phase-
diffusive, phase, and pigment fluxes. There is no corner degree of freedom.

The reference placement is:

| Location | Quantities |
| --- | --- |
| Cell center | prescribed $b^n$; evolved $q_1^n$ and $a_{ik}^n$; derived $q_0^n$, $\phi^n$, $c_{ik}^n$, $\rho^n$, $\eta^n$, $M^n$; unknown $\mu$ and $p$; sources $S_i$, $R_{ik}$; potential $\Phi$; energy conjugate $\chi_b$ |
| Oriented face | total areal flux $F_f$; phase-diffusive flux $j_f$; phase fluxes $(F_0)_f,(F_1)_f$; pigment flux $H_{ik,f}$; normal force $f_f$; interpolated $b_f$, $\phi_f$, permeability $K_f$, and mobility coefficient $\beta_f=(bM)_f$ |

All “cell values” are finite-volume cell averages unless a formula explicitly says it
is a point sample. Test initialization must use analytic cell averages or a documented
quadrature whose error is independently refined.

## 2. Units and state table

The discrete variables retain the continuum SI units; a finite-volume value does not
gain or lose a factor of cell area.

| Symbol | Role | Unit | Required state rule |
| --- | --- | --- | --- |
| $b_C^n$ | prescribed gap | $\mathrm m$ | $b_C^n>0$ and the whole trace passes the discrete admission test |
| $\Delta V_C^n=|C|(b_C^{n+1}-b_C^n)$ | canonical stored cell-volume increment | $\mathrm{m^3}$ | exact compatibility certificate; it is the only gap increment used by continuity and work |
| $q_{1,C}^n$ | evolved Phase 1 areal amount | $\mathrm m$ | conserved by flux/source update, never reconstructed from a separately evolved $\phi$ |
| $q_{0,C}^n=b_C^n-q_{1,C}^n$ | derived Phase 0 amount | $\mathrm m$ | defined by subtraction after every accepted solve |
| $\phi_C^n=q_{1,C}^n/b_C^n$ | derived Phase 1 fraction | $1$ | division is valid because admitted $b_C^n>0$ |
| $\mu_C$, $p_C$, $\chi_{b,C}$ | chemical potential, gauge pressure, reduced-energy gap conjugate | $\mathrm{Pa}$ | $p$ is area-weighted mean-zero; $\chi_b$ is not physical plate traction |
| $\lambda_p$ | bordered pressure-compatibility multiplier | $\mathrm{m\,s^{-1}}$ | a converged compatible step has $\lambda_p=0$; this is distinct from pigment diffusivity $\lambda_{ik}$ |
| $a_{ik,C}^n$ | evolved pigment amount | $\mathrm{kg\,m^{-2}}$ | conservative and tied to carrier $q_i$ |
| $c_{ik,C}^n=a_{ik,C}^n/q_{i,C}^n$ | supported pigment concentration | $\mathrm{kg\,m^{-3}}$ | interpreted only where $q_{i,C}^n>0$ |
| $S_{i,C}^{n+1/2}$ | interval-averaged phase exchange | $\mathrm{m\,s^{-1}}$ | $S_0=-S_1$ cellwise |
| $R_{ik,C}^{n+1/2}$ | interval-averaged pigment source | $\mathrm{kg\,m^{-2}\,s^{-1}}$ | recorded in the pigment inventory ledger |
| $F_f$, $j_f$, $(F_i)_f$ | total, diffusive, and phase areal volume flux | $\mathrm{m^2\,s^{-1}}$ | one oriented value is shared by both adjacent cells |
| $\mathcal F_f=A_fF_f$ | face-integrated total volume rate | $\mathrm{m^3\,s^{-1}}$ | one stored value per face; both adjacent continuity rows reference it with opposite orientation signs |
| $\Delta\mathcal V_f^n=\Delta t_n\mathcal F_f$ | time-integrated face volume | $\mathrm{m^3}$ | the common $\Delta t_n$ is applied once to the stored face value before paired scatter |
| $H_{ik,f}$ | complete pigment flux | $\mathrm{kg\,m^{-1}\,s^{-1}}$ | advects with the complete carrier phase flux |
| $K_f$ | areal Darcy mobility | $\mathrm{m^3\,(Pa\,s)^{-1}}$ | symmetric and strictly positive on an admitted state |
| $\beta_f=(bM)_f$ | phase mobility coefficient | $\mathrm{m^3\,(Pa\,s)^{-1}}$ | symmetric and nonnegative; the H baseline uses positive $M$ |

The canonical stored gap data are $\Delta V_C^n$ and the once-formed endpoint. A gap
rate may be derived after certification for admission diagnostics, continuum-form
reporting, and post-solve work-rate reporting:

$$
(\delta_t b)_C^{n+1/2}
=\frac{\Delta V_C^n}{|C|\Delta t_n}
=\frac{b_C^{n+1}-b_C^n}{\Delta t_n}.
$$

The last difference denotes the increment carried by the same certified trace record;
it is not re-created by subtracting two independently rounded endpoint files. This
rate array is **non-authoritative**: it cannot feed continuity or pressure assembly and
cannot be used to reconstruct $\Delta V$. The record stores $b^n$, $\Delta V^n$, the
once-formed endpoint $b^{n+1}=b^n+\Delta V^n/|C|$, and its construction certificate.
Continuity and pressure consume $\Delta V$ directly in volume units. Gap-rate gates and
power-form diagnostics derive rates only from the accepted record. A separately sampled
or re-differenced $b_t$ is prohibited.

## 3. Inner products and norms

For cell scalars $u,v$ and interior-face scalars $X,Y$, define

$$
\langle u,v\rangle_C=\sum_{C\in\mathcal C_h}|C|u_Cv_C,
$$

$$
\langle X,Y\rangle_F
=\sum_{f\in\mathcal F_h^\circ}\omega_fX_fY_f,
\qquad \omega_f=A_fd_f.
$$

The corresponding norms are $\|u\|_C^2=\langle u,u\rangle_C$ and
$\|X\|_F^2=\langle X,X\rangle_F$. A coefficient-weighted face norm is

$$
\|X\|_{a,F}^2=\langle X,aX\rangle_F.
$$

The physical finite-volume inventory is

$$
\mathcal I_h(u)=\langle 1,u\rangle_C.
$$

$L^1$ and $L^\infty$ diagnostics use

$$
\|u\|_{1,C}=\sum_C|C||u_C|,
\qquad
\|u\|_{\infty,C}=\max_C|u_C|.
$$

These weights are part of the specification. Replacing them with an unweighted array
dot product changes the energy, compatibility, and normalization statements.

## 4. Gradient, divergence, and variable-coefficient operators

For an interior face oriented from $L$ to $R$, the cell-to-face gradient is

$$
(G_hu)_f=\frac{u_R-u_L}{d_f}.
$$

For an oriented normal face flux $X_f$, the finite-volume divergence is

$$
(D_hX)_C=\frac1{|C|}\sum_{f\subset\partial C}s_{Cf}A_fX_f,
$$

where $s_{Cf}=+1$ when the stored face orientation points outward from $C$ and
$s_{Cf}=-1$ otherwise. Boundary values in this sum are the prescribed physical fluxes,
zero for the closed H perimeter.

The Laplacian and variable-coefficient diffusion operators are

$$
L_hu=D_hG_hu,
\qquad
L_{a,h}u=D_h(a_fG_hu).
$$

The sign convention makes $L_{a,h}$ negative semidefinite for $a_f\ge0$. The positive
elliptic operator used in solver statements is

$$
A_{a,h}=-D_h(a_fG_h).
$$

For zero normal boundary flux, direct face cancellation gives the required discrete
summation-by-parts identity

$$
\boxed{
\langle u,D_hX\rangle_C=-\langle G_hu,X\rangle_F.
}
$$

Consequently,

$$
\langle u,L_{a,h}v\rangle_C
=-\langle G_hu,a_fG_hv\rangle_F,
$$

so $A_{a,h}$ is symmetric positive semidefinite and has constants in its nullspace on
the connected grid. This exact negative-adjoint pairing, not the formal order of each
stencil alone, is mandatory for the pressure and energy arguments. Staggered finite-
volume work likewise uses negative-adjoint gradient and divergence operators, but the
specific CH-b operator here is **PROJECT-ORIGINAL**; see
[Cai et al.](https://doi.org/10.4208/cicp.070114.170614a).

The fourth-order Cahn--Hilliard term is represented in split second-order form: first
compute cell-centered $\mu$ from a variable-coefficient second-order operator on
$\phi$, then compute $D_h(\beta_fG_h\mu)$. No direct biharmonic stencil is part of
this specification.

## 5. Interpolation and coefficient rules

For a cell scalar $u$, the symmetric arithmetic interpolation on an interior face is

$$
(I_hu)_f=\frac{u_L+u_R}{2}.
$$

Its weighted adjoint $I_h^*$ is defined, rather than guessed, by

$$
\langle X,I_hu\rangle_F=\langle I_h^*X,u\rangle_C.
$$

For strictly positive cell coefficients $x_L,x_R$, define the harmonic face value

$$
\mathcal H(x_L,x_R)=\frac{2x_Lx_R}{x_L+x_R}.
$$

The reference rules are:

| Quantity | Cell construction | Interior-face construction | Reason |
| --- | --- | --- | --- |
| gap in the discrete energy | $b_C$ | $b_f^E=(I_hb)_f$ | symmetric variation and a defined $I_h^*$ conjugate |
| phase fraction in capillary/advection coupling | $\phi_C=q_{1,C}/b_C$ | $\widehat\phi_f=(I_h\phi)_f$ at the schedule's declared time level | identical face value makes Darcy/phase coupling cancel in the energy proof |
| viscosity | $\eta_C=\eta_0+(\eta_1-\eta_0)\phi_C$ | not independently interpolated | preserves the continuum affine closure |
| permeability | $K_C=b_C^3/(12\eta_C)$ | $K_f=\mathcal H(K_L,K_R)$ | positive symmetric normal transmissibility |
| mobility coefficient | $\beta_C=b_CM(\phi_C)$ | $\beta_f=\mathcal H(\beta_L,\beta_R)$ | positive symmetric diffusion coefficient |
| pigment diffusivity coefficient | $\lambda_{ik,C}=q_{i,C}D_{ik}$ on the admitted active carrier set | harmonic mean on active--active faces; exactly zero on the boundary of persistent-zero carrier cells | no quotient or diffusion coefficient is evaluated on an invalid or changing carrier support |

No coefficient is clipped to make these formulas legal. If an iterate or candidate
accepted state makes $b$, $\eta$, $K$, or required $M$ nonpositive, the solver reports
the first cell and fails the step. When pigment is enabled, the stricter carrier domain
in section 9 is validated before pigment assembly. A nonlinear line search may restrict
an *iteration* to the coefficient domain; that is solver globalization, not permission
to alter the accepted physical state.

Arithmetic $\widehat\phi_f$ is selected for the reference energy coupling. An upwind or
limited phase fraction may be studied later only if the *same* resulting face value is
used in both $\widehat\phi_fF_f$ and $\widehat\phi_f(G_h\mu)_f$ and its added energy
term is derived. It is not silently interchangeable with this baseline.

## 6. Discrete free energy and fixed-state variations

Let $C_\Gamma=\gamma/c_W$ and $\phi=q_1/b$ cellwise. For fixed gravitational
potential $\Phi$, define the spatially discrete reduced energy

$$
\boxed{
\begin{aligned}
E_h(b,q_1;\Phi)
={}&C_\Gamma\left[
\left\langle b,\frac{W(\phi)}\ell\right\rangle_C
+\frac\ell2\langle G_h\phi,(I_hb)G_h\phi\rangle_F
\right]\\
&+\langle \rho_0b+\Delta\rho q_1,\Phi\rangle_C.
\end{aligned}}
$$

This is a finite-volume quadrature of the already declared continuum energy. It adds no
wall energy, transverse curvature, contact-angle energy, vertical kinetic energy,
physical plate traction, or actuator mechanics.

Define $\mu_h$ and $\chi_{b,h}$ by the exact finite-dimensional variation

$$
\delta E_h=\langle\mu_h,\delta q_1\rangle_C
+\langle\chi_{b,h},\delta b\rangle_C.
$$

At a fixed state $(b,q_1)$, summation by parts gives

$$
\boxed{
(\mu_h)_C=C_\Gamma\left[
\frac{W'(\phi_C)}\ell
-\frac\ell{b_C}D_h\big((I_hb)G_h\phi\big)_C
\right]+\Delta\rho\Phi_C.
}
$$

The matching gap conjugate at fixed $q_1$ is

$$
\boxed{
\begin{aligned}
(\chi_{b,h})_C={}&C_\Gamma\left[
\frac{W(\phi_C)-\phi_CW'(\phi_C)}\ell
+\ell\frac{\phi_C}{b_C}D_h\big((I_hb)G_h\phi\big)_C\\
&\qquad+\frac\ell2I_h^*\big((G_h\phi)^2\big)_C
\right]+\rho_0\Phi_C.
\end{aligned}}
$$

The $I_h^*$ term is essential: the face gap weight in the gradient energy changes when
$b$ changes. Replacing this discrete conjugate with a point-sampled continuum
$e_\Gamma-\phi\mu_\Gamma$ would generally break the finite-dimensional chain rule.

For one time interval with one fixed potential $\Phi^{[n]}$, let

$$
b_\theta=b^n+\theta\Delta b^n,
\quad \Delta b_C^n=\Delta V_C^n/|C|,\qquad
q_\theta=q_1^n+\theta(q_1^{n+1}-q_1^n),\qquad0\le\theta\le1.
$$

The mathematical moving-gap average-vector-field derivatives are the line integrals

$$
\overline\mu_h^{n+1/2}=\int_0^1\mu_h(b_\theta,q_\theta)\,d\theta,
\qquad
\overline\chi_{b,h}^{n+1/2}=\int_0^1\chi_{b,h}(b_\theta,q_\theta)\,d\theta.
$$

When those integrals are evaluated exactly, they satisfy the finite-dimensional chain
rule

$$
\boxed{
E_h^{n+1}-E_h^n
=\langle\overline\mu_h,q_1^{n+1}-q_1^n\rangle_C
+\langle\overline\chi_{b,h},\Delta b^n\rangle_C.
}
$$

Average-vector-field methods preserve an energy or dissipation law for several fixed-
domain PDE semidiscretizations, including Cahn--Hilliard
([Celledoni et al.](https://doi.org/10.1016/j.jcp.2012.06.022)). Its use for this
state-dependent Darcy operator and two-variable local-gap energy is **ADAPTED and
PROJECT-ORIGINAL**. No cited paper proves the displayed H work identity.

For a time-independent positive gap, the quartic bulk part has an exact algebraic
evaluation. With $a=\phi_C^n$, $d=\phi_C^{n+1}$, define the polynomial divided
difference

$$
\mathcal D_W(a,d)
=a+d-2(a^2+ad+d^2)+(a^3+a^2d+ad^2+d^3).
$$

For $W(\phi)=\phi^2(1-\phi)^2$, this equals
$[W(d)-W(a)]/(d-a)$ when $d\ne a$ and equals $W'(a)$ when $d=a$; the displayed
polynomial is used in both cases, so no small-denominator branch exists. The exact
fixed-gap chemical discrete derivative is

$$
\boxed{
(\overline\mu_h^{\rm fg})_C=C_\Gamma\left[
\frac{\mathcal D_W(\phi_C^n,\phi_C^{n+1})}{\ell}
-\frac{\ell}{b_C}D_h\left((I_hb)G_h\phi^m\right)_C
\right]+\Delta\rho\Phi_C^{[n]}.
}
$$

The bulk identity is exact as a polynomial identity over the reals, and the quadratic
gradient term is exact at the midpoint. “Exact” here means algebraic exactness of the
declared discrete derivative; a realized floating-point evaluation still has roundoff
and equation-solve defects, which are measured separately. Equivalently, exact
two-node Gauss--Legendre integration would integrate the cubic bulk line integrand, but
the closed polynomial is the reference evaluation.

When $b$ moves, $\phi_\theta=q_\theta/b_\theta$ makes the line integrands rational.
Analytic antiderivatives with logarithmic near-equal-gap limits exist term by term in
principle, but no complete, numerically stable analytic evaluator for the coupled
cell/face energy is adopted in this research slice. The realized moving-gap method
therefore uses the deterministic composite quadrature specified in the
[time-coupling document](h-time-coupling-and-solves.md#34-avf-evaluation-and-chain-defect),
producing $\overline\mu_h^Q$ and $\overline\chi_{b,h}^Q$. Define its signed chain defect

$$
\boxed{
\delta_{\rm chain}^Q
=E_h^{n+1}-E_h^n
-\langle\overline\mu_h^Q,q_1^{n+1}-q_1^n\rangle_C
-\langle\overline\chi_{b,h}^Q,\Delta b^n\rangle_C.
}
$$

$\delta_{\rm chain}^Q$ has units of energy; positive means the endpoint energy increase
exceeds the increment predicted by the quadrature derivatives. It is never silently
folded into $W_b$, source work, or dissipation. The defect-inclusive moving-gap budget
is an exact accounting identity by definition, but a nonzero defect is not an exact
moving-gap AVF chain rule.

Schedule R holds $\Phi^{[n]}$ bitwise fixed throughout each nonlinear step. Potential
changes occur only at a recorded control boundary between accepted steps while
$b,q_1,$ and every pigment amount remain fixed. A jump
$\Phi^-\rightarrow\Phi^+$ has the exact external-control work

$$
\boxed{
\Delta\mathcal W_\Phi
=E_h(b,q_1;\Phi^+)-E_h(b,q_1;\Phi^-)
=\langle\rho_0b+\Delta\rho q_1,\Phi^+-\Phi^-\rangle_C.
}
$$

It has units of energy and is stored outside the Schedule R step budget. The next step
uses $\Phi^+$ at every AVF node and coefficient evaluation. Continuous in-step tilt is
not part of the corrected reference schedule.

## 7. Closed perimeter, ghosts, and corners

The physical boundary rules are imposed on face fluxes:

$$
F_f=j_f=(F_0)_f=(F_1)_f=H_{ik,f}=0,
\qquad f\subset\partial\Omega.
$$

If ghost cells are used to evaluate neutral gradients, they are even reflections:

$$
\phi_g=\phi_C,\qquad \mu_g=\mu_C,\qquad c_{ik,g}=c_{ik,C},
$$

so their outward normal gradients vanish. Pressure does **not** use an independent
homogeneous-Neumann condition. A diagnostic pressure ghost is chosen to satisfy the
combined Darcy boundary condition

$$
(G_hp)_f+\widehat\phi_f(G_h\mu)_f-f_f=0,
$$

which makes $F_f=0$. In the neutral baseline $(G_h\mu)_f=0$, so the pressure gradient
balances the normal applied force.

At a corner, the two orthogonal boundary faces are handled independently. A reflected
ghost across $x$ is copied only in $x$, and likewise in $y$; a diagonal ghost is never
used by these five-point operators. No flux passes through a zero-area corner and no
corner value is counted twice.

These boundary rules make every perimeter term in the summation-by-parts identities
zero. A future non-neutral wetting condition would alter the energy and boundary
variation and is outside this specification.

## 8. Pressure operator, compatibility, and gauge

### 8.1 Certified stored gap increment

Every admitted interval stores cell-volume increments $\Delta V_C^n$, not merely two
independently sampled endpoint arrays. The trace compiler uses this deterministic
construction:

1. Cell-average the requested endpoint change and record the raw requested trace ID.
2. Select one dependent cell $C^\dagger$ declared by the fixture or performer-trace
   manifest before evaluating the interval. It lies in the manifest's designated smooth
   compensation lobe; it is never selected post hoc to make a command pass.
3. For $C\ne C^\dagger$, store
   $\Delta V_C^n=|C|\Delta b_C^{\rm request}$. Reduce these values with the declared
   cell order and reduction tree to the stored scalar
   $S^\dagger=\sum_{C\ne C^\dagger}\Delta V_C^n$.
4. Store $\Delta V_{C^\dagger}^n=-S^\dagger$ by sign reversal of that same scalar and
   certify the total by adding the dependent value last. Hence
   $\sum_C\Delta V_C^n=S^\dagger-S^\dagger=0$ in the same arithmetic used to build the
   integrated pressure right side.
5. Form $\Delta b_C^n=\Delta V_C^n/|C|$ once and
   $b_C^{n+1}=b_C^n+\Delta b_C^n$ once. The stored increment, not endpoint
   re-subtraction, supplies the continuity and pressure rows directly. Any reported
   $\delta_tb$ is derived later and is not an assembly input.

The certificate contains the raw and admitted trace IDs, $C^\dagger$, reduction order,
$S^\dagger$, the signed dependent-cell correction relative to the request, its
$L^1/L^\infty$ size, and the once-formed endpoint hash. Thus the construction is not a
hidden mean subtraction. A physical nonzero-volume command generally creates a large,
visible balancing correction and fails provenance or smoothness admission; it is not
silently reinterpreted as a paired press/lift.

A performer command becomes eligible only through a trace manifest that already maps
the requested press to an explicit smooth compensating lift (or vice versa), with both
lobes and their raw physical-volume intent recorded. The dependent cell corrects only
the remaining discrete construction/reduction residue inside that declared lobe; it
does not invent the compensating actuation. The raw command, paired mapping, and admitted
increment remain separately inspectable.

The normative data path is

```text
gap command
-> certified stored Delta V
-> positivity and smooth/slow-history admission
-> integrated-volume continuity residual
-> bordered pressure/nonlinear solve
```

There is no permitted path through a cellwise $\Delta V_C/\Delta t$ array and no later
multiply-back reconstruction of $\Delta V$.

After balancing, the compiler rechecks every endpoint and straight line state against
$b_{\min}>0$, and reruns the amplitude, face-slope, rate, and shallow/slow-history
gates. If the dependent correction violates positivity or any trace gate, the interval
is rejected. The compiler does not move $C^\dagger$, clip the correction, or retry with
a hidden projection. An author may issue a newly identified performer trace with an
explicit smooth compensating lobe, which is then certified afresh.

Exact compatibility is the certificate predicate

$$
\boxed{
\sum_C\Delta V_C^n
=\sum_C|C|(b_C^{n+1}-b_C^n)=0,
}
$$

where the endpoint difference denotes the canonical stored increment. A separately
reduced diagnostic defect may quantify endpoint-reconstruction roundoff, but no
tolerance turns a nonzero pressure right-side mean into an admissible trace.

### 8.2 Pressure equation and bordered gauge

At the time level declared by a schedule, the face Darcy flux is

$$
F_f=-K_f\left[(G_hp)_f+\widehat\phi_f(G_h\mu)_f-f_f\right].
$$

Over the reals, combining it with moving-gap continuity produces the familiar rate form

$$
D_h\left[K_f\left(G_hp+\widehat\phi_fG_h\mu-f\right)\right]
=\delta_tb.
$$

Equivalently, with $A_{K,h}=-D_h(K_fG_h)$,

$$
A_{K,h}p
=-\delta_tb+D_h\left[K_f(\widehat\phi_fG_h\mu-f)\right].
$$

In this split equation, both divergences are assembled on the active interior faces;
the already prescribed physical boundary value is $F_f=0$, so there is no independent
boundary contribution on the right side. Equivalently, one may assemble the combined
Darcy flux first and impose its boundary value as zero. If a pressure ghost is
reconstructed for diagnostics, its gradient satisfies the combined condition in
section 7; it is not an extra homogeneous pressure condition.

Because all boundary fluxes vanish, the right side is in the range of $A_{K,h}$ if and
only if

$$
\boxed{\langle1,\delta_tb\rangle_C=0.}
$$

This rate form is explanatory continuum/discrete notation only. The gap-history
admission step verifies the stored-volume certificate before any pressure solve, and
the actual pressure and continuity assembly below never forms a cellwise
$\Delta V_C/\Delta t$. It does not repair an incompatible trace by subtracting its
mean.

Let $N=N_xN_y$, let $\mathbf1\in\mathbb R^N$ be the all-ones vector, and let
$M_C=\operatorname{diag}(|C|)$ be the cell mass matrix. For an oriented areal face flux
$X_f$ define the single face-integrated volume rate and time-integrated face volume

$$
\mathcal F_f[X]=A_fX_f,
\qquad
\Delta\mathcal V_f^n[X]=\Delta t_n\mathcal F_f[X],
$$

and the integrated-volume incidence operator

$$
\boxed{
(\mathcal B_{\Delta t_n}X)_C
=\sum_{f\subset\partial C}s_{Cf}\Delta\mathcal V_f^n[X].
}
$$

$\mathcal F_f[X]$ has units $\mathrm{m^3\,s^{-1}}$ and
$\Delta\mathcal V_f^n[X]$ has units $\mathrm{m^3}$. On an interior face, the face
rate is evaluated once, multiplied by the one common scalar $\Delta t_n$ once, stored,
and referenced by the two adjacent cells with opposite $s_{Cf}$. A closed-boundary
face stores exactly zero. In exact algebra
$\mathcal B_{\Delta t_n}X=\Delta t_nM_CD_hX$, but computing $M_CD_hX$ cellwise and
then scaling its rows is not the reference floating-point assembly.

The physical integrated continuity residual requested of every cell is

$$
\boxed{
R_C^{\rm cont}
=\Delta V_C^n+(\mathcal B_{\Delta t_n}F)_C=0.
}
$$

Every term has volume units. Schedule R's bordered residual retains the existing symbol
and multiplier:

$$
\boxed{
(R_b^V)_C=R_C^{\rm cont}+\Delta t_n|C|\lambda_p.
}
$$

Thus the $N$ continuity rows are uniformly scaled by $\Delta t_n$ relative to their
former rate form. The unknown $\lambda_p$ and its units $\mathrm{m\,s^{-1}}$ do not
change.

The reference pressure representation stores all $N$ pressure values and the scalar
compatibility multiplier $\lambda_p$. Define the uniformly scaled pressure operator and
non-pressure right side

$$
\widetilde A_{K,h}^{\Delta V}
=-\mathcal B_{\Delta t_n}(K_fG_h),
$$

$$
\widetilde r^{\Delta V}
=-\Delta V
+\mathcal B_{\Delta t_n}\left[K_f(\widehat\phi_fG_h\mu-f)\right].
$$

The pressure/gauge block is the explicit bordered system

$$
\boxed{
\begin{bmatrix}
\widetilde A_{K,h}^{\Delta V}&\Delta t_nM_C\mathbf1\\
\mathbf1^TM_C&0
\end{bmatrix}
\begin{bmatrix}p\\\lambda_p\end{bmatrix}
=\begin{bmatrix}\widetilde r^{\Delta V}\\0\end{bmatrix}.
}
$$

$\widetilde A_{K,h}^{\Delta V}p$, $\widetilde r^{\Delta V}$, and
$\Delta t_n\lambda_pM_C\mathbf1$ have units $\mathrm{m^3}$; the scalar gauge row has
units $\mathrm{Pa\,m^2}$. The lower row is exactly the unchanged area-weighted gauge

$$
\boxed{\langle1,p\rangle_C=0.}
$$

A linear solver must operate in the mean-zero subspace or project residual/search
vectors inside an algebraically equivalent realization of this bordered system while
leaving the physical right side unchanged. Pinning an arbitrary cell or dropping a
continuity row is not the reference gauge; either would define a different residual.

Left-multiplying the integrated-volume upper block by $\mathbf1^T$ gives

$$
\Delta t_n\lambda_p\,\mathbf1^TM_C\mathbf1
=\mathbf1^T\widetilde r^{\Delta V}.
$$

Each active interior-face contribution in $\widetilde r^{\Delta V}$ is the same stored
time-integrated volume with opposite signs, and each boundary contribution is stored
zero. The actual assembly certificate is evaluated in this reference order:

$$
\boxed{
\mathcal C_{\rm asm}
=-\left(S^\dagger-S^\dagger\right)
+\sum_{f\in\mathcal F_{\rm int}}
\left(\Delta\mathcal V_f-\Delta\mathcal V_f\right)
+\sum_{f\subset\partial\Omega}0
=0.
}
$$

The certificate consumes the exact stored $\Delta V$ values and the exact stored face
objects used by the pressure right side; it is not inferred by summing independently
formed cell rates. Hence $\mathbf1^T\widetilde r^{\Delta V}=0$ in the declared
certificate ordering, and since $\Delta t_n>0$ and
$\mathbf1^TM_C\mathbf1=|\Omega|>0$, the exact algebra gives $\lambda_p=0$. Conversely,
failure of the trace or assembled face-pair certificate rejects the interval before the
nonlinear solve; a nonzero multiplier is never permission to repair it.

This statement does not claim that arbitrary floating-point row accumulation, matrix
application, or a later reduction is bitwise exact merely because the real-number
identity holds. The certified quantities are the dependent-last stored-volume sum,
one-time-scaled stored face values, their paired signs, and exact boundary zeros.
Materialized cell-row sums, nonlinear residuals, and the computed multiplier remain
numerical diagnostics. An optimized assembly must demonstrate identity of those stored
inputs and signs with the reference ordering. It may use algebraic row scaling as a
preconditioner, but it may not construct $\Delta V/\Delta t$, reconstruct $\Delta V$
from rates, or use such a rate array to define pressure compatibility.

The compatibility report retains the exact Boolean trace and assembly certificates and
the normalized stored-volume defect

$$
\varepsilon_{\rm compat}
=\frac{|\sum_C\Delta V_C|}
{\sum_C|\Delta V_C|+B|\Omega|},
$$

where $B$ is the declared gap scale. A deterministic reduction of a materialized
$\widetilde r^{\Delta V}$ must additionally report

$$
\varepsilon_{\rm rhs}^{\rm mat}
=\frac{\left|\operatorname{reduce}_C
(\widetilde r_C^{\Delta V})\right|}
{\sum_C|\widetilde r_C^{\Delta V}|+B|\Omega|}
$$

and its signed numerator in $\mathrm{m^3}$. That one completed scalar may be divided by
$\Delta t_n$ for a rate diagnostic only. Neither numerical value is the compatibility
certificate. The positive reference term avoids a precision-dependent denominator at
rest; it is not a pass tolerance. A structural-certificate failure rejects before the
solve; a materialized residual outside its later preregistered arithmetic envelope is a
distinct floating-assembly failure. Failure reports the step, signed missing volume,
normalized defect, trace ID, exact structural check that failed, and whether the
request was analytically or discretely volume-neutral.

## 9. Phase, material exchange, and pigment fluxes

For whichever time centering the accepted schedule declares, define

$$
j_f=-\beta_f(G_h\mu)_f,
$$

$$
(F_1)_f=\widehat\phi_fF_f+j_f,
\qquad
(F_0)_f=(1-\widehat\phi_f)F_f-j_f.
$$

The sums are algebraic on each stored face:

$$
(F_0)_f+(F_1)_f=F_f.
$$

Only $q_1$ is advanced. $q_0=b-q_1$ is then exact by construction, and its conservative
update follows from the shared total flux and $S_0=-S_1$; no second phase solve is
allowed to drift from the closure.

Material exchange uses interval-averaged cell sources and

$$
S_{0,C}^{n+1/2}=-S_{1,C}^{n+1/2}
$$

bit-for-bit in the source representation. It changes neither $b$ nor the summed phase
source. The mixture-mass ledger records
$\Delta\rho\,\Delta t\langle1,S_1\rangle_C$. The reduced-energy source term is
$\langle\mu,S_1\rangle_C$ at the schedule's matching time level; it is not complete
physical source power.

For pigment $k$ in carrier phase $i$, the conservative state is $a_{ik}$, with

$$
q_i\ge0,\qquad a_{ik}\ge0,\qquad
0\le a_{ik}\le c_{ik}^{\max}q_i.
$$

The valid zero-carrier state is exactly $(q_i,a_{ik})=(0,0)$. Concentration is a
derived quantity only on the strictly positive carrier set:

$$
c_{ik,C}=a_{ik,C}/q_{i,C}\quad\text{when }q_{i,C}>0.
$$

The symbol $c=0$ on a persistent-zero cell is only a non-reading convention for a
zero face product; it is not a concentration value and never defines a quotient or a
linear-system coefficient.

The first reference pigment method uses a **fixed-support admission rule** for each
accepted interval. Before pigment assembly, partition the cells into

$$
\mathcal A_i=\{C:q_{i,C}^n\ge q_{i,\rm pig}^{\min},
q_{i,C}^{n+1}\ge q_{i,\rm pig}^{\min}\},
$$

$$
\mathcal Z_i=\{C:q_{i,C}^n=q_{i,C}^{n+1}=0\}.
$$

The positive support floor $q_{i,\rm pig}^{\min}>0$ has units m and is a preregistered
conditioning gate selected only after arithmetic/tolerance study; this document assigns
no universal value. A cell in neither set—including a support transition, a value strictly between
zero and the floor, a negative carrier, or $q_i>b$—rejects the whole pigment-enabled
step before any pigment matrix is assembled. The unaltered values and first failing
cell are recorded. There is no epsilon denominator, clipping, or replacement carrier.

On every $C\in\mathcal Z_i$, require $a_{ik,C}^n=0$,
$R_{ik,C}^m=0$, and $(F_i)_f=0$ on every incident face. The new amount is the eliminated
hard constraint $a_{ik,C}^{n+1}=0$; it is not an additional balance unknown. Any source
injection into an absent carrier, or any nonzero carrier flux incident on a zero-support
cell, rejects the step. This deliberately conservative first method does not attempt to
model carrier-support birth, death, or through-flow.

On an active--active face, concentration and the complete pigment flux are

The complete pigment face flux is

$$
\boxed{
H_{ik,f}=c_{ik,f}^{\rm up}(F_i)_f
-\lambda_{ik,f}(G_hc_{ik})_f.
}
$$

The donor for an incoming carrier flux is the active upstream cell: $L$ if
$(F_i)_f>0$ and $R$ if $(F_i)_f<0$. If the flux is exactly zero, the advective product
is zero without reading a donor. A face adjacent to $\mathcal Z_i$ has
$(F_i)_f=H_{ik,f}=0$ by admission, so there is no undefined zero-cell donor. Pigment
diffusion is evaluated only on active--active faces; it is exactly zero if either
adjacent cell is in $\mathcal Z_i$. The concentration time level is declared in the
coupling document. Advecting with $F$ or only $\widehat\phi_iF$ is prohibited because
it omits the carrier's phase-diffusive flux.

Pigment sources $R_{ik}$ alter only $a_{ik}$ and are integrated in the inventory ledger.
There is no pigment transfer between phases. A source that requests pigment in an absent
carrier, creates a carrier-support transition, or exceeds the declared supported bound
is rejected. It is never silently moved to another carrier. On the fixed active set,
one antisymmetric face flux and the cell source balance conserve the complete pigment
inventory; on $\mathcal Z_i$, both amount and incident flux remain zero. Because support
transitions are rejected atomically, no accepted cell can enter or leave zero support by
discarding or inventing pigment.

The earliest phase/pressure research slice may defer all pigment solves until carrier
admissibility has been demonstrated. Such runs report pigment gates as **not evaluated**,
not passed. Once a pigment is enabled, the complete fixed-support contract above is
mandatory. A future conservative support-changing method is a separately reviewed
extension with explicit degrees of freedom, face fluxes, source rules, and an amount
ledger.

## 10. Recovery, bounds, and prohibited corrections

After an accepted moving-gap step, recover

$$
q_{0,C}^{n+1}=b_C^{n+1}-q_{1,C}^{n+1},
\qquad
\phi_C^{n+1}=q_{1,C}^{n+1}/b_C^{n+1}.
$$

No remap of old $\phi$ is performed. In particular, if $\phi^n=\phi_*$ is uniform,
$S_1=0$, $G_h\mu=0$, and the same $F$ satisfies gap and phase balances, then

$$
q_1^{n+1}=q_1^n-\Delta tD_h(\phi_*F)
=\phi_*\bigl(b^n-\Delta tD_hF\bigr)=\phi_*b^{n+1},
$$

so the fraction remains uniform exactly in the algebra.

Polynomial Cahn--Hilliard supplies no pointwise maximum principle. The following are
diagnostics, not asserted invariants:

$$
0\le q_1\le b,\qquad0\le q_0\le b,
$$

$$
0\le a_{ik}\le c_{ik}^{\max}q_i,
\qquad a_{ik}=0\text{ where }q_i=0.
$$

Every accepted step reports extrema and the conservative violation amounts

$$
B_{q_1}^-=\langle1,[-q_1]_+\rangle_C,
\qquad
B_{q_1}^+=\langle1,[q_1-b]_+\rangle_C,
$$

$$
B_{a}^-=\langle1,[-a_{ik}]_+\rangle_C,
\qquad
B_a^+=\langle1,[a_{ik}-c_{ik}^{\max}q_i]_+\rangle_C.
$$

Silent clipping of $q_i$, $\phi$, $a_{ik}$, or $c_{ik}$ is forbidden. A future bound-
preserving flux limiter or conservative redistribution would be a named method with its
own transferred amount, affected cells/faces, inventory proof, energy/work residual,
and convergence study. Until then, a bound excursion is preserved in diagnostics and
classifies the run as failed or outside the evidenced regime; it is not cosmetically
repaired.

For a phase-only run, these remain post-solve diagnostics with the declared acceptance
policy. For a pigment-enabled run, $0\le q_i\le b$ and the fixed-support partition in
section 9 are additional **pre-assembly** domain predicates: a failing candidate phase
block causes atomic step rejection before any concentration or pigment coefficient is
evaluated. Pigment bounds are then checked on the solved, unaltered pigment candidate
before the all-or-nothing commit.

## 11. Layout disposition and alternatives

| Layout | Conservation and compatibility | Energy accounting | Solve/GPU risk | Disposition |
| --- | --- | --- | --- | --- |
| Cell-centered scalars with one oriented normal flux per face (this document) | Finite-volume cancellation is exact; pressure naturally has one cell nullspace | $D_h=-G_h^*$ and symmetric face coefficients support the displayed proof | regular Cartesian work, but elliptic/global reductions and nonlinear coupling remain risks | **Reference research layout** |
| Fully collocated cell-centered scalars and vector flux | needs an additional face-flux reconstruction; checkerboard/null modes and two nonidentical continuity fluxes are possible | cancellation depends on reconstruction not yet defined | superficially simple storage, but pressure stabilization may perturb exact continuity | rejected for the reference specification |
| Mixed finite element or local discontinuous Galerkin | published fixed-gap mass/energy analyses exist for particular spaces | proofs are method- and weak-form-specific | mesh/connectivity, quadrature, and element-local data add prototype complexity | valid future comparison, not the reference layout |
| Vertex-centered phase with cell pressure | conservative $q=b\phi$ and coefficient transfer need another dual-volume ledger | gap and phase energies live on different complexes unless a new adjoint pair is proved | more interpolation and corner cases | rejected absent a new derivation |

Feng and Wise prove mass conservation and a discrete energy law for their fixed-domain
mixed finite-element convex-splitting method
([DOI](https://doi.org/10.1137/110827119),
[author manuscript](https://arxiv.org/abs/1105.1148)). Wise and Guo et al. establish
fixed-gap finite-difference or LDG energy-stable schemes
([Wise](https://doi.org/10.1007/s10915-010-9363-4);
[Guo, Xia, and Xu](https://doi.org/10.1016/j.jcp.2014.01.037)). Those results motivate
the split representation but do not prove the local-$b$ operators, work term, pigment
transport, or schedule in this packet.

## 12. Decisions frozen by this document

For independent closure verification, the corrected discrete contract fixes:

1. a rectangular uniform Cartesian finite-volume research grid;
2. cell-centered conservative amounts and scalar potentials with oriented face fluxes;
3. the weighted cell/face inner products and the exact $D_h=-G_h^*$ relationship;
4. symmetric arithmetic phase/gap interpolation and positive harmonic transmissibilities;
5. a split second-order CH representation;
6. direct zero boundary fluxes, neutral reflected scalar ghosts, and independent corner
   faces;
7. certified stored volume increments, one-time-scaled shared face volumes, and the
   bordered mean-zero pressure gauge in integrated volume units;
8. $q_0=b-q_1$ and $\phi=q_1/b$ recovery without remapping or clipping;
9. cellwise equal-and-opposite material exchange;
10. a fixed-support complete carrier-phase pigment flux with deterministic donor and
    zero-carrier rejection semantics;
11. an exact analytic fixed-gap quartic discrete derivative and a separately exposed
    moving-gap quadrature chain defect; and
12. step-frozen potential with separately recorded between-step control work.

This document does **not** freeze arithmetic precision, data format, memory layout,
linear/nonlinear algorithm, preconditioner, implementation API, resolution, or
production tolerances. HDA-003 is corrected in integrated volume units; targeted
closure verification remains pending.
