# Review C — Candidate H Discrete Numerics

Status: **independent AI-assisted adversarial numerical pre-review for specialist
criticism; no implementation, production-solver selection, performance claim, visual
scoring, H/M comparison, GPU layout, arithmetic precision, or texture format is
authorized**

Audit baseline: `92a094e7ea7ab1cd939f1e2c219cd29073762394`

Source branch: `planning/h-discrete-invariant-specification`

Review branch: `review/h-discrete-numerics`

Audit date: 2026-08-28

The specification's prior readiness conclusion was treated as a claim to test, not as a
premise. This review reconstructs Schedule R from the definitions, redoes the energy
and compatibility algebra, and checks the cited fixed-domain literature independently.
It proposes corrections only in this review; it does not edit the specification.

## 1. Scope, authority, and reproducible inputs

The selected apparatus remains the closed, saturated, two-liquid thin-gap cell in
[ADR 0006](../../adr/0006-closed-saturated-thin-gap-cell.md). The research order in
[ADR 0007](../../adr/0007-sequence-candidate-h-research-backend.md) remains sequencing,
not solver selection. The continuum authority remains the
[common contract](../mathematics/common-continuum-contract.md),
[Candidate H continuum specification](../mathematics/candidate-h-continuum-spec.md), and
[continuum-readiness audit](../mathematics/review-h-continuum-readiness.md). This review
also followed the [H-first gate](../h-first-research-backend-gate.md), the relevant
[bake-off requirements](../solver-bakeoff-brief.md), the
[cross-review synthesis](../cross-review-synthesis.md), and the
[roadmap](../../roadmap.md).

The five numerical documents under review are:

1. [Discrete state and operators](../numerics/h-discrete-state-and-operators.md).
2. [Time coupling and solves](../numerics/h-time-coupling-and-solves.md).
3. [Discrete invariants and gates](../numerics/h-discrete-invariants-and-gates.md).
4. [Reference-test specification](../numerics/h-reference-test-specification.md).
5. [Discrete-readiness review](../numerics/h-discrete-readiness-review.md).

The baseline blob identities are:

| Input | Blob at audit baseline |
| --- | --- |
| ADR 0006 | `41e064d31fc145202772ceff23940b377ad119df` |
| ADR 0007 | `b0a597b87bfc729dbcae4088a00bfa83ef392d4f` |
| Common continuum contract | `558c27881f0b5154554d987cb158b3e985d34063` |
| Candidate H continuum specification | `fbf7839924646a264a8a889a2f16d3ac2f6fdf9e` |
| H continuum-readiness audit | `ae1e715373f82fefbae2bc6263cd6b35a90e0e84` |
| H-first research gate | `58e7f8bf0f1d544289e476b71da0d2d71f8ccbde` |
| Solver bake-off brief | `4b407ff034aaa497c43f6898aaa7499ad17f87f8` |
| Cross-review synthesis | `3a28b2fd2bcf99d9be8f314ce8a032fc8cf0bc85` |
| Discrete state and operators | `feb50a3ef4bfb157fd9fc3a9b7016fc4cb4b1097` |
| Time coupling and solves | `ccb4732984f5a6b3a5dddd75940cd142fa9fc41b` |
| Discrete invariants and gates | `cb045bb3aa4e9c4b28950999d41515dcf3164047` |
| Reference-test specification | `49f35365fe7a806fc2ae77e233885039d7765723` |
| Discrete-readiness review | `d427b97506a1c58241216c50027fe715f2407e3c` |
| Roadmap | `e98e1174ef8313e89ebb1f2a08993b1aa32b2f42` |

The audit uses five evidence classes:

- **ALGEBRAIC IDENTITY** — follows exactly from the project's finite-dimensional
  definitions, subject to stated domain assumptions.
- **PUBLISHED FIXED-DOMAIN RESULT** — proved for the cited source's own variables,
  geometry, spaces, time schedule, and boundary conditions.
- **PROJECT ADAPTATION** — motivated by a published construction, but with a changed
  grid, operator, variable, coefficient, or coupling; the source proof does not transfer.
- **PROJECT-ORIGINAL DERIVATION** — derived in this project for local prescribed gap
  motion and not established by the cited sources.
- **EMPIRICAL OR UNRESOLVED** — requires an implementation, convergence evidence, a
  domain treatment, or further analysis.

## 2. Primary-source ledger and access limits

| Primary source | Independently checked published scope | Disposition here |
| --- | --- | --- |
| Feng and Wise, *Analysis of a Darcy--Cahn--Hilliard Diffuse Interface Model for the Hele-Shaw Flow and Its Fully Discrete Finite Element Approximation* ([SIAM record](https://doi.org/10.1137/110827119), [author manuscript](https://arxiv.org/abs/1105.1148)) | Fixed domain; implicit Euler plus convex splitting; standard pressure finite elements and mixed CH finite elements; mass conservation, a scheme-specific discrete energy law, unconditional energy stability, and unique solvability. | **PUBLISHED FIXED-DOMAIN RESULT** only for that scheme. It does not prove this finite-volume AVF schedule, prescribed local $b$, nonzero flux divergence, or $(\chi_b-p)b_t$ work. |
| Wise, *Unconditionally Stable Finite Difference, Nonlinear Multigrid Simulation of the Cahn--Hilliard--Hele--Shaw System of Equations* ([Springer record](https://doi.org/10.1007/s10915-010-9363-4), [author publication record](https://stevenmwise.github.io/publications/)) | Fixed-domain cell-centered finite differences with convex splitting; the official abstract states unconditional energy stability and unique solvability and reports observed first-order time and second-order space convergence. | **PUBLISHED FIXED-DOMAIN RESULT** for Wise's scheme and **PROJECT ADAPTATION** only as a cell-centered/mixed precedent. No local moving gap is covered. |
| Han and Wang, *Decoupled Energy-Law Preserving Numerical Schemes for the Cahn--Hilliard--Darcy System* ([Wiley record](https://doi.org/10.1002/num.22036), [public author draft](https://www.math.fsu.edu/~aluffi/archive/paper493.pdf)) | Fixed domain; one explicit-velocity scheme with a time-step condition and one intermediate-velocity scheme with an unconditional discrete energy law. The paper retains a Darcy-velocity time derivative and uses method-specific intermediate states. | **PUBLISHED FIXED-DOMAIN RESULT** only for those schedules. The intermediate flux and retained time derivative do not prove Candidate H's quasi-static, locally moving-gap shared-flux schedule. |
| Celledoni et al., *Preserving Energy resp. Dissipation in Numerical PDEs Using the Average Vector Field Method* ([Elsevier record](https://doi.org/10.1016/j.jcp.2012.06.022), [author manuscript](https://arxiv.org/abs/1202.4555)) | After a spatial semidiscretization, exact AVF integration preserves energy for a constant skew matrix and dissipates it for a constant negative-semidefinite matrix. The paper states formal second order and notes that exact evaluation is available for its polynomial examples; approximate quadrature is not the exact identity. | **PROJECT ADAPTATION**. Candidate H uses a constrained, state-dependent Darcy operator, prescribed $b$, two energy variables, and external work. Its proof must come from the displayed project algebra, not from the AVF theorem. |

The SIAM, Springer, Wiley, and Elsevier official publication records were independently
located. SIAM and Springer exposed abstracts/metadata; Wiley's page was intermittently
blocked to direct retrieval but its official indexed record and public author draft were
available; Elsevier exposed its official abstract and the arXiv author manuscript supplied
the equation-level AVF check. No primary source found in this audit treats the project's
combination of cellwise prescribed moving gap, $q_1=b\phi$, nonzero-divergence Darcy
flux, and the signed reduced work $(\chi_b-p)b_t$. That combination remains a
**PROJECT-ORIGINAL DERIVATION**.

The claim-level provenance ledger is:

| Evidence class | Claims in this audit |
| --- | --- |
| Published result | The source-specific fixed-domain mass/energy and solvability statements summarized above. |
| Project adaptation | Cell-centered finite-volume placement, harmonic variable-coefficient transmissibilities, a mixed split CH operator, and use of an AVF discrete gradient outside the cited constant-structure setting. |
| Project-original derivation | The $E_h(b,q_1)$ variation, $I_h^*$ gap conjugate, nonzero-divergence shared flux, exact discrete compatibility, capillary cancellation, and $(\overline\chi_b-p)\delta_tb$ ledger. |
| Unsupported or unresolved | Nonlinear existence/uniqueness for Schedule R, a universally exact moving-gap quadrature, pointwise bounds, zero-carrier pigment algebra as written, convergence order, and any physically calibrated minimum structure. |
| Access limitation | Publisher full text was unavailable for some records; equation-level claims use the linked author manuscripts and no unavailable text is inferred. |

## 3. Independent reconstruction of Schedule R

Let $N=N_xN_y$ be the number of cells and let

$$
N_f=(N_x-1)N_y+N_x(N_y-1)
$$

be the number of active interior faces. Boundary faces carry prescribed values and are
not degrees of freedom. All cell arrays below contain $N$ values; all active face arrays
contain $N_f$ values.

### 3.1 Prescribed quantities for one interval

The following must be known before the nonlinear solve:

| Quantity | Location/time | Role |
| --- | --- | --- |
| $h_x,h_y,|C|,A_f,d_f$, orientation and adjacency | grid | fixed geometry and weights |
| $\Delta t_n>0$ | interval | time increment |
| $b^n,b^{n+1}$ | cells/endpoints | admitted prescribed gap; $b^n,b^{n+1}>0$ |
| $q_1^n$ and derived $q_0^n,\phi^n$ | cells/$n$ | accepted old phase state |
| $a_{ik}^n$ and supported $c_{ik}^n$ | cells/$n$ | accepted old pigment state |
| $f^m,S_1^m,R_{ik}^m$ | faces or cells/interval average | external force and conservative source data |
| $\Phi$ | cells | fixed potential for the Schedule R identity as currently written |
| $\ell,C_\Gamma,\rho_0,\Delta\rho,\eta_0,\eta_1,M,D_{ik}$ | run data | finite material/model coefficients |

The source representation supplies $S_0^m=-S_1^m$ from the same stored value. The gap
rate is derived from endpoints:

$$
\delta_tb=(b^{n+1}-b^n)/\Delta t_n.
$$

It is not separately prescribed.

### 3.2 Unknowns and derived quantities

The natural mixed nonlinear unknown is

$$
z=\left(q_1^{n+1},\overline\mu^m,p^m\right).
$$

$q_1^{n+1}$ and $\overline\mu^m$ have $N$ values. Pressure has $N-1$
independent values after the mean-zero constraint, or $N$ stored values plus an explicit
gauge equation. The gap conjugate $\overline\chi_b^m$ is a post-solve functional, not
an independent unknown.

For a candidate $z$, derive in this order:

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
\beta_C^m=b_C^mM(\phi_C^m),
$$

then harmonic $K_f^m,\beta_f^m$ and arithmetic
$\widehat\phi_f^m=(I_h\phi^m)_f$. On each active face,

$$
F_f(z)=-K_f^m\left[(G_hp^m)_f+\widehat\phi_f^m
(G_h\overline\mu^m)_f-f_f^m\right],
$$

$$
j_f(z)=-\beta_f^m(G_h\overline\mu^m)_f,
$$

$$
(F_1)_f=\widehat\phi_f^mF_f+j_f,\qquad
(F_0)_f=F_f-(F_1)_f.
$$

The same stored $F_f$ and the same stored $\widehat\phi_f^m$ occur in continuity,
Darcy power, and phase transport. No predictor flux appears in Schedule R.

### 3.3 Cell equations and the missing explicit residual form

Define the line states

$$
b_\theta=b^n+\theta(b^{n+1}-b^n),\qquad
q_\theta=q_1^n+\theta(q_1^{n+1}-q_1^n).
$$

The mixed chemical equation implied, but not displayed as a Schedule R residual, is

$$
(R_\mu)_C=\overline\mu_C^m-
\int_0^1(\mu_h)_C(b_\theta,q_\theta;\Phi)\,d\theta=0.
$$

The remaining cell residuals are

$$
(R_b)_C=\delta_tb_C+(D_hF(z))_C=0,
$$

$$
(R_q)_C=\delta_tq_{1,C}+
\left[D_h(\widehat\phi^mF(z)+j(z))\right]_C-S_{1,C}^m=0.
$$

The gauge is

$$
g_p=\langle1,p^m\rangle_C=0.
$$

These formulas reconstruct a finite nonlinear system, but the packet never assembles
them into one explicit nonlinear residual vector. That omission matters because the
$N$ continuity rows have rank $N-1$ on an exactly compatible trace. Two square
representations are possible:

- use $N-1$ mean-zero pressure coordinates and $N-1$ independent continuity equations,
  giving $3N-1$ unknowns and $3N-1$ equations; or
- store all $N$ pressure values, add a gauge mechanism, and explicitly replace the
  redundant compatibility row or use an augmented scalar constraint.

Writing all $N$ continuity rows, all $N$ phase rows, all $N$ chemical rows, and the
gauge produces $3N+1$ stored equations but only $3N$ independent equations when
compatibility is exact. If $\overline\mu$ is evaluated and eliminated rather than
stored as a mixed unknown, the corresponding count is $2N$ independent equations for
$2N$ stored $(q_1,p)$ values, including the gauge. Neither interpretation is
overdetermined or underdetermined in exact algebra, but an implementation plan needs
the representation made explicit.

### 3.4 Face and boundary equations

Each active interior face has one oriented $G_h$, one arithmetic interpolation, one
harmonic transmissibility, and one value each of $F,j,F_0,F_1$. These are derived face
equations, not additional unknowns. Each boundary face has

$$
F=j=F_0=F_1=H_{ik}=0.
$$

Neutral scalar ghosts, if allocated, satisfy
$\phi_g=\phi_C$, $\mu_g=\mu_C$, and $c_g=c_C$. A pressure ghost is diagnostic and
satisfies the combined condition

$$
G_hp+\widehat\phi G_h\mu-f=0,
$$

not an additional homogeneous pressure condition. The active pressure equation excludes
both split boundary contributions, which is algebraically equivalent to including the
combined zero Darcy flux. At a corner the two normal boundary faces are independent;
there is no diagonal or corner flux equation.

### 3.5 Pigment equations after the phase block

For each pigment species in carrier $i$, $a_{ik}^{n+1}$ supplies $N$ additional
unknowns and the conservative balance supplies $N$ equations:

$$
\delta_ta_{ik}+D_hH_{ik}^m=R_{ik}^m,
$$

$$
H_{ik,f}^m=(c_{ik}^m)_f^{\rm up}(F_i)_f^m
-\lambda_{ik,f}^m(G_hc_{ik}^m)_f,
$$

$$
c_{ik,C}^m=\tfrac12\left(\frac{a_{ik,C}^{n+1}}{q_{i,C}^{n+1}}
+c_{ik,C}^n\right),\qquad
\lambda_{ik,C}^m=\tfrac12(q_{i,C}^{n+1}+q_{i,C}^n)D_{ik}.
$$

For strictly positive carrier endpoints, the accepted $F_i$ fixes the upwind donor and
this is a linear system in $a_{ik}^{n+1}$. It is not a defined $N$-unknown linear system
when an endpoint carrier amount is zero unless zero-carrier degrees of freedom and
constraints are specified; section 7 records this defect.

### 3.6 Conditions for finite and positive coefficients

The reconstructed system is finite on the following domain:

- $h_x,h_y,\Delta t_n,\ell>0$ and all run coefficients are finite;
- $b_C^n,b_C^{n+1}>0$ for every cell, which makes every straight line state
  $b_{\theta,C}>0$;
- $\eta(\phi_C^m)>0$ and $M(\phi_C^m)>0$ and both are finite, so cell $K^m,\beta^m$
  and their harmonic face values are finite and positive;
- the active face graph is connected, giving only the constant pressure nullspace;
- the exact compatibility condition $\langle1,b^{n+1}-b^n\rangle_C=0$ holds;
- exact AVF integrals exist along the whole line; the polynomial $W$ is finite for all
  finite $\phi$, while $b_\theta>0$ prevents the only displayed division singularity;
  and
- for the pigment system, either $q_i^n,q_i^{n+1}>0$ or a separately defined
  zero-carrier constraint removes every undefined quotient.

Pointwise $0\le q_1\le b$ is not required for the quartic energy to be algebraically
finite. It remains a physical/numerical diagnostic. It can nevertheless be required by
the declared domains of $\eta$, $M$, and the pigment carrier solve.

## 4. Independent spatial, dimensional, and pressure audit

### 4.1 Units

The governing units close:

| Expression | Unit check |
| --- | --- |
| $K(Gp+\widehat\phi G\mu-f)$ | $\mathrm{m^3/(Pa\,s)}\,\mathrm{Pa/m}=\mathrm{m^2/s}=F$ |
| $D_hF$ and $\delta_tb$ | $\mathrm{m/s}$ |
| $\beta G\mu$ | $\mathrm{m^3/(Pa\,s)}\,\mathrm{Pa/m}=\mathrm{m^2/s}=j$ |
| $D_hF_i$, $\delta_tq_i$, $S_i$ | $\mathrm{m/s}$ |
| $cF_i$ and $qD\,Gc$ | $\mathrm{kg/(m\,s)}=H$ |
| $D_hH$, $\delta_ta$, $R$ | $\mathrm{kg/(m^2\,s)}$ |
| $\langle p,\delta_tb\rangle_C$ and $\langle\chi_b,\delta_tb\rangle_C$ | $\mathrm{J/s}$ |
| $\langle f,F\rangle_F$ | $\mathrm{J/s}$ |
| $\|F\|_{K^{-1},F}^2$ and $\|G\mu\|_{\beta,F}^2$ | $\mathrm{J/s}$ |

The cell/face weights are therefore not optional normalization factors; they supply the
physical area needed by energy, work, and inventory.

### 4.2 Summation by parts

For an interior face $f=L\to R$, its contribution to the cell inner product is

$$
|C|u_L\frac{A_fF_f}{|C|}
-|C|u_R\frac{A_fF_f}{|C|}
=-A_f(u_R-u_L)F_f.
$$

Since $\omega_f=A_fd_f$ and $(G_hu)_f=(u_R-u_L)/d_f$, summing gives exactly

$$
\langle u,D_hF\rangle_C=-\langle G_hu,F\rangle_F.
$$

The closed boundary contributes zero and corners contribute no measure. Thus
$D_h=-G_h^*$ under the declared weighted products, and

$$
\langle u,-D_h(aG_hu)\rangle_C=\langle G_hu,aG_hu\rangle_F\ge0
$$

for nonnegative symmetric face $a$. This is an **ALGEBRAIC IDENTITY**.

### 4.3 Pressure compatibility, nullspace, and gauge

The reconstructed pressure equation is

$$
-D_h(K_fG_hp)=-\delta_tb+
D_h[K_f(\widehat\phi G_h\overline\mu-f)].
$$

The divergence term has zero weighted sum. The right side is in the range if and only
if

$$
\langle1,\delta_tb\rangle_C=0.
$$

For positive $K_f$ on the connected active-face graph,

$$
\langle p,-D_h(K_fG_hp)\rangle_C=\|G_hp\|_{K,F}^2.
$$

The kernel therefore contains only constants; the mean-zero gauge makes pressure unique.
Adding a constant changes no gradient or flux. It changes pressure work by

$$
-c\langle1,\delta_tb\rangle_C,
$$

which vanishes only under exact compatibility. A nonzero “small enough” compatibility
defect is not an exact solvability condition and makes pressure work gauge dependent.

### 4.4 Face interpolation

Arithmetic interpolation and positive harmonic transmissibilities are symmetric,
consistent, and positive when their cell arguments are positive. For a smooth positive
coefficient on a uniform grid, both approximate its face value to second order. They
reduce to the constant value when left and right states agree. These properties are
sufficient for the displayed sign and cancellation arguments. They do not establish a
maximum principle, robustness at discontinuous coefficients, or an optimal
transmissibility; those remain empirical sensitivity questions.

## 5. Independent AVF and energy/work audit

### 5.1 Spatially discrete energy and its exact derivatives

The audited energy is

$$
E_h=C_\Gamma\left[
\left\langle b,\frac{W(\phi)}\ell\right\rangle_C
+\frac\ell2\langle G_h\phi,(I_hb)G_h\phi\rangle_F
\right]
+\langle\rho_0b+\Delta\rho q_1,\Phi\rangle_C,
\qquad \phi=q_1/b.
$$

At fixed $b$, $\delta\phi=\delta q_1/b$. At fixed $q_1$,
$\delta\phi=-\phi\,\delta b/b$. Applying the exact adjoints $D_h=-G_h^*$ and
$I_h^*$ gives

$$
\mu_h=C_\Gamma\left[
\frac{W'(\phi)}\ell
-\frac\ell bD_h((I_hb)G_h\phi)
\right]+\Delta\rho\Phi,
$$

and

$$
\chi_{b,h}=C_\Gamma\left[
\frac{W-\phi W'}\ell
+\ell\frac\phi bD_h((I_hb)G_h\phi)
+\frac\ell2I_h^*((G_h\phi)^2)
\right]+\rho_0\Phi.
$$

The signs and the $I_h^*$ term are correct. In particular, the last term is the direct
variation of the face gap weight and is the geometric contribution most easily omitted.
The derivatives have pressure units and satisfy

$$
\delta E_h=\langle\mu_h,\delta q_1\rangle_C
+\langle\chi_{b,h},\delta b\rangle_C.
$$

This is an **ALGEBRAIC IDENTITY** for the declared $E_h$.

### 5.2 Exact line integral and chain rule

If the two line integrals are evaluated exactly, the fundamental theorem of calculus
gives

$$
E_h^{n+1}-E_h^n
=\langle\overline\mu,q_1^{n+1}-q_1^n\rangle_C
+\langle\overline\chi_b,b^{n+1}-b^n\rangle_C.
$$

This result does not need the AVF paper's constant dissipative-matrix theorem; it follows
directly from the finite-dimensional path derivative. It is therefore a
**PROJECT-ORIGINAL DERIVATION** in the moving-gap setting.

The distinction between exact and approximate evaluation is essential. At fixed gap,
$\phi_\theta$ is affine in $\theta$. For
$W(\phi)=\phi^2(1-\phi)^2$, the bulk part of $\mu_h$ is cubic in $\theta$ and the
gradient part is linear. Two-node Gauss--Legendre quadrature therefore integrates the
fixed-gap chemical line integral exactly in exact arithmetic. With locally moving gap,
terms such as

$$
b_\theta W(q_\theta/b_\theta)
=\frac{q_\theta^2}{b_\theta}
-\frac{2q_\theta^3}{b_\theta^2}
+\frac{q_\theta^4}{b_\theta^3}
$$

and $G_h(q_\theta/b_\theta)$ are rational, not bounded-degree polynomials in
$\theta$. No fixed polynomial quadrature order is exact for every admitted step.

If quadrature produces $\widetilde\mu,\widetilde\chi_b$, then

$$
r_{\rm chain}=\frac{E_h^{n+1}-E_h^n}{\Delta t}
-\langle\widetilde\mu,\delta_tq_1\rangle_C
-\langle\widetilde\chi_b,\delta_tb\rangle_C
$$

is generally nonzero. The exact chain identity has been replaced by a measured defect.
“Below a tolerance” is not the same theorem. Near equilibrium, dissipation can be
smaller than an arbitrarily small positive chain defect, so a norm threshold alone does
not guarantee stepwise energy decrease.

### 5.3 Capillary cancellation and dissipative signs

Testing the phase equation by the same $\overline\mu$ gives

$$
\langle\overline\mu,\delta_tq_1\rangle_C
=\langle G_h\overline\mu,\widehat\phi F\rangle_F
-\|G_h\overline\mu\|_{\beta,F}^2
+\langle\overline\mu,S_1\rangle_C.
$$

Testing Darcy's equation by the same $F$ gives

$$
\|F\|_{K^{-1},F}^2
+\langle F,G_hp\rangle_F
+\langle F,\widehat\phi G_h\overline\mu\rangle_F
-\langle f,F\rangle_F=0.
$$

The capillary terms are identical scalar face products and cancel exactly. This is not
a continuum analogy: it depends on the same face $\widehat\phi$, the same $F$, the same
$G_h\overline\mu$, the same orientation, and the same face weights. Variable $K^m$
and $\beta^m$ do not require a time derivative in this proof; once frozen at one
positive symmetric value for the interval, they make the two quadratic forms
nonnegative.

Using continuity and summation by parts,

$$
\langle F,G_hp\rangle_F
=-\langle p,D_hF\rangle_C
=\langle p,\delta_tb\rangle_C.
$$

For exact line derivatives and exact solved equations,

$$
\frac{E_h^{n+1}-E_h^n}{\Delta t}
+\|F\|_{K^{-1},F}^2
+\|G_h\overline\mu\|_{\beta,F}^2
=\langle f,F\rangle_F
+\langle\overline\chi_b-p,\delta_tb\rangle_C
+\langle\overline\mu,S_1\rangle_C.
$$

Thus the signed moving-gap reduced-work identity is internally correct under its stated
hypotheses. It remains formal model work, not top/bottom traction, wall energy,
transverse meniscus work, or actuator power.

At fixed gap, fixed $\Phi$, $f=0$, and $S_1=0$, it reduces to

$$
E_h^{n+1}-E_h^n=-\Delta t\left(
\|F\|_{K^{-1},F}^2
+\|G_h\overline\mu\|_{\beta,F}^2
\right)\le0.
$$

This is a valid **PROJECT-ORIGINAL DERIVATION** for exact Schedule R. It is not Feng--
Wise's, Wise's, or Han--Wang's published scheme or solvability theorem.

### 5.4 Explicitly time-dependent potential

The displayed energy depends on $\Phi$, but Schedule R defines AVF derivatives only for
$(b,q_1)$ at fixed $\Phi$. If gravity changes during an accepted step, the exact
symmetric product identity is

$$
\Delta\langle\rho_0b+\Delta\rho q_1,\Phi\rangle_C
=\langle\rho_0\Phi^m,\Delta b\rangle_C
+\langle\Delta\rho\Phi^m,\Delta q_1\rangle_C
+\langle\rho_0b^m+\Delta\rho q_1^m,\Delta\Phi\rangle_C.
$$

The last term is potential work. The packet says such a term is needed but defines
neither its exact time level nor a residual or test. The two-run density-matched tilt
test keeps $\Phi$ fixed within each run and is unaffected. A dynamically changed
gravity trace is not fully specified.

### 5.5 Fixed-gap reduction and formal consistency

Setting $b^n=b^{n+1}=B$ gives $D_hF=0$, removes gap work, and yields

$$
\mu_h=C_\Gamma\left[W'(\phi)/\ell-\ell L_h\phi\right]
+\Delta\rho\Phi
$$

with the project's cell-centered finite-volume Darcy--CH structure. The reduction is
exact to that project stencil. It is only analogous to, not algebraically identical
with, the cited finite-element, finite-difference convex-splitting, or decoupled schemes.

For smooth positive fields on the uniform grid, centered $G_h$, arithmetic $I_h$,
harmonic smooth-coefficient transmissibilities, and finite-volume divergence are
formally second-order spatial approximations in cell-average form. For smooth time
traces, endpoint midpoints and exact interval averages approximate midpoint values to
$O(\Delta t^2)$, and exact AVF integration is symmetric, so Schedule R is formally
second order in time. This is a consistency statement only. Without a stability,
solvability, and convergence analysis it does not prove global second-order error.

## 6. Conservation and carrier audit

### 6.1 Gap, phase closure, and inventories

Summing continuity over cells cancels every active face and gives exact global gap
volume conservation when the trace is compatible. Advancing only $q_1$ and defining

$$
q_0^{n+1}=b^{n+1}-q_1^{n+1}
$$

makes $q_0+q_1=b$ true by construction. Subtracting the Phase 1 balance from gap
continuity gives the Phase 0 balance with $S_0=-S_1$. Hence

$$
\mathcal I_h(q_i^{n+1})-\mathcal I_h(q_i^n)
=\Delta t\,\mathcal I_h(S_i^m).
$$

These are **ALGEBRAIC IDENTITIES** and need no phase maximum principle. Uniform
$\phi_*$ is also preserved under an admitted gap history when $G_h\mu=0$ and
$S_1=0$, because the exact same $F$ appears in both updates.

### 6.2 Pigment inventory and carrier flux

If $H_{ik}$ is well defined and has one antisymmetric value per active face, summing its
balance gives

$$
\mathcal I_h(a_{ik}^{n+1})-\mathcal I_h(a_{ik}^n)
=\Delta t\,\mathcal I_h(R_{ik}^m).
$$

Using $F_i=\widehat\phi_iF\pm j$ in the advective pigment term is the correct discrete
carrier semantics. Omitting $\pm j$ can conserve global pigment while leaving the
pigment behind when its carrier diffuses; the counterfactual diagnostic in Test 8 is
therefore well targeted.

The inventory proof does not cure an undefined concentration. If
$q_i^{n+1}=0$, then $a_{ik}^{n+1}/q_i^{n+1}$ cannot be placed in the advertised linear
system before $a_{ik}^{n+1}=0$ has been imposed. If $q_i^{n+1}<0$, the supported
concentration and nonnegative diffusion coefficient lose their declared meaning. The
dependency graph currently solves pigment before the final bound/support gate, so this
is an implementation-defining omission rather than merely a diagnostic risk.

## 7. Findings

Severity meanings in this review are:

- `BLOCKER` — a contradiction or missing mathematical closure not repairable by a
  bounded specification edit;
- `REQUIRED-CORRECTION` — a bounded edit required before the current readiness claim
  can authorize implementation planning;
- `RISK` — unresolved analysis or empirical behavior that a disposable plan may
  intentionally test with failure-aware gates;
- `CLARIFICATION` — a claim boundary or wording correction that does not alter the
  equations; and
- `ACCEPTED` — independently reconstructed and supported within its stated domain.

No `BLOCKER` was found.

### HDA-001 — `ACCEPTED` — finite-volume topology, units, adjoints, and walls

The cell/face placement, physical weights, oriented incidence, arithmetic interpolation,
harmonic positive transmissibilities, active-face boundary representation, and corner
treatment are unambiguous. The units close and $D_h=-G_h^*$ exactly under the declared
inner products. This supports conservation, pressure symmetry, and zero boundary power.

### HDA-002 — `REQUIRED-CORRECTION` — Schedule R does not state one square nonlinear residual

- **Affected claim/equation:** “one nonlinear block” in
  [Schedule R](../numerics/h-time-coupling-and-solves.md#3-schedule-r--monolithic-moving-gap-discrete-gradient)
  and the readiness claim that the nonlinear residual is fixed.
- **Independent derivation/counterexample:** the mixed formulation needs
  $R_\mu=0$, $R_q=0$, $R_b=0$, and a gauge. $R_\mu$ is inferable from the AVF
  definition but never displayed. All $N$ continuity rows plus a gauge give one
  redundant equation on an exactly compatible trace. A solver must use mean-zero
  pressure coordinates, replace a row, project only the residual space after preserving
  the raw compatibility defect, or add a gauge multiplier. These are not the same
  residual vector.
- **Consequence:** an implementation plan cannot specify normalized nonlinear residuals,
  Jacobian blocks, or gauge enforcement without making an undocumented mathematical
  choice. The underlying equations are not over- or underdetermined; their algebraic
  representation is incomplete.
- **Smallest sufficient correction:** display $R_\mu,R_q,R_b$; define the pressure
  coordinate/gauge mechanism and the exact independent equation count; state whether
  $\overline\mu$ is an unknown or an eliminated functional; and define the residual
  vector on which convergence is decided.
- **Readiness effect:** yes. This is a prerequisite bounded correction.

### HDA-003 — `REQUIRED-CORRECTION` — a compatibility threshold is not pressure compatibility

- **Affected claim/equation:** the gap admission rule that
  $\langle1,b^{n+1}-b^n\rangle_C$ need only satisfy a preregistered threshold, versus
  the claimed exact pressure solvability and gauge-invariant work.
- **Independent derivation/counterexample:** for every numerical $p$,
  $\langle1,-D_h(KG_hp)\rangle_C=0$. If the prescribed gap increment has nonzero
  weighted sum, the pressure equation has no exact solution. Adding $p\mapsto p+c$
  changes pressure work by
  $-c\langle1,\delta_tb\rangle_C$, so work is not gauge invariant either.
- **Consequence:** a solver may stagnate at a compatibility-controlled residual floor or
  silently solve a projected, different gap history while still passing a loose
  normalized threshold.
- **Smallest sufficient correction:** define a permitted mathematical trace by exact
  discrete zero mean. Treat floating evaluation error as a separately reported trace-
  construction defect; do not call the trace compatible or the work gauge invariant
  unless the stored pressure right side is in the discrete range. If finite arithmetic
  cannot construct exact zero sum, prescribe a provenance-visible balancing operation
  in the trace generator, not in the pressure solve.
- **Readiness effect:** yes. This is a prerequisite bounded correction.

### HDA-004 — `ACCEPTED` — one total flux, phase closure, and inventory algebra

Schedule R uses exactly one $F$ and one $\widehat\phi$ in continuity, phase transport,
and capillary power. With closed faces, $q_0=b-q_1$, $F_0=F-F_1$, and
$S_0=-S_1$, both phase inventories and the mixture-mass ledger follow exactly. Pigment
inventory and complete-carrier transport also follow when the pigment quotient is
defined. Bounds remain diagnostics and are not used in these proofs.

### HDA-005 — `REQUIRED-CORRECTION` — approximate AVF quadrature does not preserve the claimed exact law

- **Affected claim/equation:** the exact AVF chain rule and fixed-gap energy decay,
  combined with permission to approximate the line integral and merely drive
  $r_{\rm chain}$ below a threshold.
- **Independent derivation/counterexample:** approximate derivatives yield
  $\Delta E/\Delta t+D_H+D_\phi-W_f-W_b-W_S=r_{\rm chain}$ plus equation-solve
  defects. Any nonzero defect removes the exact identity. At fixed gap, two-node
  Gauss--Legendre exactly integrates the cubic chemical derivative, but moving $b$
  creates rational integrands for which no fixed polynomial quadrature degree is
  universally exact. Near rest, a small positive defect can exceed the true
  dissipation and permit an energy increase.
- **Consequence:** “exact reference identity,” “fixed-gap decay,” and a quadrature-
  approximated realized schedule are conflated. A generic normalized threshold cannot
  restore an exact theorem.
- **Smallest sufficient correction:** prescribe exact fixed-gap AVF evaluation; for
  moving gap either prescribe an exact discrete-gradient evaluation or explicitly define
  the realized method as an approximate work-residual method with independent adaptive
  quadrature refinement. State the sign-aware condition required before reporting
  fixed-gap monotonicity and retain $r_{\rm chain}$ separately from physical work.
- **Readiness effect:** yes. The mathematical exact-integral system is coherent, but the
  executable reference evaluation must be bounded before planning.

### HDA-006 — `REQUIRED-CORRECTION` — time-varying gravity has no complete discrete work equation

- **Affected claim/equation:** the state document says a changing $\Phi$ needs a
  separately declared potential-work term, while Schedule R, its residuals, and its
  tests define none.
- **Independent derivation/counterexample:** the exact extra term is
  $\langle\rho_0b^m+\Delta\rho q_1^m,\delta_t\Phi\rangle_C$ when gravitational
  chemical and gap terms use $\Phi^m$. Omitting it changes the energy budget whenever
  $\Phi^{n+1}\ne\Phi^n$.
- **Consequence:** a dynamically changed tilt/gravitation trace can neither close the
  stated work ledger nor distinguish external potential work from a numerical defect.
- **Smallest sufficient correction:** either prohibit $\Phi$ changes within an accepted
  Schedule R run/step, or define $\Phi^m$, the potential-work term, its residual, and a
  deterministic test. Keep the existing two-run fixed-$\Phi$ tilt-null test distinct.
- **Readiness effect:** yes for dynamic gravity; a fixed-$\Phi$ restriction is a bounded
  sufficient correction.

### HDA-007 — `REQUIRED-CORRECTION` — the pigment solve is undefined at zero or invalid carrier amount

- **Affected claim/equation:** the claim that each pigment is one linear conservative
  solve after the phase block, with
  $c^{n+1}=a^{n+1}/q_i^{n+1}$, while exact zero carrier is allowed and phase bounds are
  checked after the pigment solve.
- **Independent derivation/counterexample:** if $q_i^{n+1}=0$, the unknown
  $a_{ik}^{n+1}$ is divided by zero before the support condition
  $a_{ik}^{n+1}=0$ has been imposed. If $q_i^{n+1}<0$, the advertised nonnegative
  $\lambda=q_iD$ and supported concentration are invalid. The zero extension applies
  only after both $q=0$ and $a=0$ are known; it does not define the linear-system row.
- **Consequence:** the coefficient matrix, degrees of freedom, and failure order are
  ambiguous for any enabled pigment whose carrier is absent in a cell or vanishes over
  a step. Current Test 2 has no pigment and therefore does not exercise this path.
  Silent epsilon division, clipping, or cross-carrier transfer would violate the
  specification.
- **Smallest sufficient correction:** perform phase/carrier domain validation before
  pigment assembly; define whether exact-zero carrier cells eliminate $a$ with a hard
  zero constraint, use an active-set conservative flux rule, or reject the step; define
  faces adjacent to that set and source behavior; and preserve a complete amount ledger.
  No epsilon denominator is implicit.
- **Readiness effect:** yes. The phase-only system remains plannable, but the declared
  pigment subsystem does not until this bounded rule is supplied.

### HDA-008 — `ACCEPTED` — exact capillary cancellation and moving-gap reduced work

With exact line derivatives, solved residuals, exact compatibility, fixed $\Phi$, and
positive coefficients, the $I_h^*$ geometric term, shared face interpolation, SBP,
and Darcy pressure power reproduce the stated signed work identity. No additional gap-
weight variation is missing. The result is project-original and does not represent
physical plate traction or actuator mechanics.

### HDA-009 — `RISK` — nonlinear solvability and globalization remain empirical but need not block planning

- **Affected claim/equation:** existence, uniqueness, and practical convergence of the
  Schedule R nonlinear step.
- **Independent derivation/counterexample:** the fixed-domain convexity theorems do not
  apply to the joint rational $(b,q_1)$ AVF system. No contradiction or singularity is
  forced on the positive admitted domain, but no theorem guarantees a solution for every
  parameter or time step.
- **Consequence:** a disposable plan must expect rejected steps and a bounded region of
  solvability; it cannot report nonconvergence as a continuum failure without further
  classification.
- **Smallest sufficient correction:** none before planning beyond HDA-002. The plan may
  choose and preregister an initial guess, continuation/damping, maximum iterations,
  retry cap, stagnation rule, and atomic rollback, then measure them. Domain checks must
  cover every AVF quadrature node and nonlinear iterate.
- **Readiness effect:** no. The task explicitly does not require a solvability theorem,
  and the failure semantics are otherwise suitable for a disposable experiment.

### HDA-010 — `REQUIRED-CORRECTION` — the tests lack an independent nontrivial manufactured solution

- **Affected claim/equation:** the readiness claim that the 17 tests can expose the
  realization of all relevant equations, signs, indexing, interpolation, and formal
  order.
- **Independent derivation/counterexample:** constant states and conservation tests can
  pass with paired sign errors; energy diagnostics can close if the same erroneous
  operator is used in both update and audit; three-level self-convergence can converge
  cleanly to the wrong modified equation. None of the 17 fixtures has a known
  nontrivial exact solution for $q,\mu,p,F$ against which truncation error is measured.
  Han--Wang's primary paper itself uses manufactured forcing to check temporal
  convergence of its different scheme.
- **Consequence:** the suite separates solver error from self-refinement change but
  cannot independently establish the expected space/time order or reliably localize
  every sign/index/time-level defect.
- **Smallest sufficient correction:** add a versioned smooth manufactured-solution
  fixture with closed-wall-compatible analytic $b,q_1,\mu,p$ and independently derived
  force/source terms, plus direct operator/SBP residual checks. Measure spatial and
  temporal truncation separately and keep the manufactured forcing outside physical
  validation.
- **Readiness effect:** yes. This is a bounded test-specification correction, not a
  continuum or solver change.

### HDA-011 — `CLARIFICATION` — fixed-gap reduction is a project scheme, not a published one

- **Affected claim/equation:** language that the fixed-gap limit returns an “established
  narrower formulation.”
- **Independent derivation/counterexample:** setting $b=B$ exactly returns the project's
  finite-volume AVF CH--Darcy stencil. Feng--Wise uses implicit-Euler convex-split finite
  elements; Wise uses a distinct convex-split finite-difference scheme; Han--Wang uses
  decoupled intermediate states. Their theorems are method specific.
- **Consequence:** without a wording boundary, readers may transfer unique solvability,
  time order, or energy guarantees that were not proved for Schedule R.
- **Smallest sufficient correction:** say “reduces to the project's fixed-gap
  finite-volume AVF formulation, with the same physical dissipation structure as
  narrower published schemes,” and list which published guarantees do not transfer.
- **Readiness effect:** no after clarification; the project fixed-gap algebra itself is
  correct.

### HDA-012 — `RISK` — bounds and minimum structures remain empirical diagnostics

- **Affected claim/equation:** phase/pigment bounds, absent-carrier conditioning, and the
  minimum-resolved-droplet gate.
- **Independent derivation/counterexample:** quartic Cahn--Hilliard has no pointwise
  maximum principle here, and the circular tanh profile is not an exact finite-radius
  equilibrium. Grid/time/interface-width/mobility sweeps can identify numerical
  sensitivity but cannot by themselves turn diffuse disappearance into a sharp-interface
  physical claim.
- **Consequence:** bound excursions, parasitic flux, droplet disappearance, and a
  minimum meaningful scale remain measured outcomes for the named method and regime.
- **Smallest sufficient correction:** none beyond HDA-007. Preserve raw excursions,
  report “not resolved” below the evidenced band, and do not clip or infer sub-grid
  breakup.
- **Readiness effect:** no. The current diagnostic-only disposition is appropriate.

## 8. Explicit answers to mandatory questions 1–20

1. **Does spatial placement remove every interpolation ambiguity?** Mostly. The phase,
   pressure, and energy layout is unambiguous. The pigment quotient and active degrees
   of freedom at exact zero carrier are not; see HDA-007.
2. **Are discrete units consistent?** Yes. Every governing balance, constitutive flux,
   dissipation, and work term closes dimensionally under the declared cell/face weights.
3. **Does admissible gap history guarantee positive $b$ and pressure compatibility?**
   Positivity of the straight endpoint path follows from positive endpoints. The
   threshold wording does not guarantee exact pressure compatibility; see HDA-003.
4. **Is exactly one total face flux used in continuity and phase transport?** Yes for
   Schedule R. The same derived face array is used in both equations.
5. **Does pressure have the declared compatibility and only a constant nullspace?** Yes
   when the gap increment is exactly zero mean, $K_f>0$, and the active grid is
   connected. Otherwise the equation is inconsistent, not approximately solvable in
   the claimed exact sense.
6. **Do divergence and gradient satisfy the required adjoint identity?** Yes. Direct
   face cancellation proves $D_h=-G_h^*$ with zero boundary flux.
7. **Do face averages preserve positivity, symmetry, consistency, and fixed-gap
   reduction?** Yes for positive finite cell coefficients. Harmonic $K$ and $\beta$ and
   arithmetic $b,\phi$ have those properties. Pigment $\lambda$ needs the zero-carrier
   rule in HDA-007.
8. **Is $q_0+q_1=b$ true after every update/source?** Yes by construction from one
   subtraction, including conservative exchange, subject only to ordinary floating
   re-summation error.
9. **Are phase and pigment inventories conserved by the actual boundaries/sources?**
   Both phase inventories are. Pigment inventory is too whenever its flux system is
   defined; exact-zero carrier currently prevents a universal statement.
10. **Is pigment transported by its carrier phase flux?** Yes in the displayed flux:
    it uses the complete $F_i=\widehat\phi_iF\pm j$, not total $F$ or advective flux
    alone. HDA-007 concerns existence of the concentration, not this carrier choice.
11. **Do wall/corner treatments remove every claimed boundary contribution?** Yes for
    the neutral, closed baseline. Active boundary fluxes are zero, pressure uses the
    combined Darcy condition, and no corner flux exists.
12. **Does discrete capillary power cancel with the specified interpolation?** Yes. The
    two terms are the same weighted face scalar product with opposite signs. The result
    would fail if either $F$, $\widehat\phi$, $G_h\mu$, time level, or face weights
    differed.
13. **Does AVF satisfy an exact chain rule for every energy term?** The mathematical
    exact line integral does, including the gap-weighted gradient term and gravity at
    fixed $\Phi$. A quadrature approximation generally does not.
14. **What quadrature accuracy is required and what is lost?** Exact directional
    integration is required for the exact chain identity. At fixed gap, two-node
    Gauss--Legendre is exact for the declared quartic energy's chemical derivative. With
    moving gap there is no universal finite polynomial degree because the integrands are
    rational. Any nonzero quadrature error replaces exact decay/work by a measured chain
    defect and can remove monotonicity near rest.
15. **Does time-dependent gap produce the signed work without omitted geometry?** Yes
    for exact AVF, fixed $\Phi$, exact compatibility, and solved equations. The
    $I_h^*$ term supplies the face-gap geometric variation and pressure supplies
    $-\langle p,b_t\rangle$. Dynamically changing $\Phi$ has a separate missing term;
    see HDA-006.
16. **Does Schedule R reduce exactly to the declared fixed-gap scheme?** It reduces
    exactly to the project's fixed-gap finite-volume AVF scheme and its displayed
    dissipation identity. It does not become any cited published scheme or inherit its
    theorem; see HDA-011.
17. **Are exchange, forcing, gap actuation, and other work terms mutually consistent?**
    At fixed $\Phi$, yes as a formal discrete ledger:
    $\langle\mu,S_1\rangle$, $\langle f,F\rangle$, and
    $\langle\chi_b-p,b_t\rangle$ follow from the same equations. Physical source and
    actuator energy remain outside the closure. Changing $\Phi$ is incomplete.
18. **Is the nonlinear problem sufficiently defined despite no solvability theorem?**
    The mathematical exact-integral equations are inferable and finite on a positive
    domain, and the missing theorem is an acceptable research risk. The explicit square
    residual/gauge representation in HDA-002 and executable AVF/domain rules in
    HDA-005/HDA-007 are required before planning is authorized.
19. **Are out-of-range phase, near-zero carrier, and coefficient failures handled
    without clipping or undefined evaluation?** Silent clipping is correctly prohibited
    and positive coefficient failures are reason-coded. Exact-zero/negative carrier is
    not yet defined before pigment assembly, so the complete answer is no; see HDA-007.
20. **Do the tests distinguish the requested failure classes?** They distinguish input-
    regime rejection, nonlinear failure, atomic rollback, conservation, work, and
    unresolved-interface sensitivity reasonably well. They do not independently
    distinguish a self-consistent wrong stencil from convergence to the intended PDE;
    a manufactured solution is required by HDA-010.

## 9. Solvability and implementation-planning disposition

The following are acceptable decisions for a later bounded implementation plan rather
than missing mathematical equations:

- nonlinear method, preconditioner, and linear solver;
- initial guess, continuation, damping, and line-search details once their coefficient-
  domain guard is explicit;
- normalized numerical thresholds after arithmetic and oracle/tolerance studies;
- finite iteration and retry counts, provided exhaustion rejects the whole step;
- deterministic reduction implementation on the eventually named device; and
- whether an approved double-precision CPU path is used as a validation instrument.

The packet already requires normalized physical-block residuals, finite iteration caps,
stagnation detection, reason-coded failure, restoration of the exact prior state, and
deterministic replay inputs. Those are adequate planning requirements. A nonlinear
existence theorem is not necessary for a disposable experiment whose purpose includes
mapping failure and solvability.

The following are not optional solver choices because they define the mathematical
problem or its falsification:

1. the square residual/gauge representation in HDA-002;
2. exact compatibility semantics in HDA-003;
3. the AVF evaluation and claim boundary in HDA-005;
4. fixed versus time-varying $\Phi$ semantics in HDA-006;
5. the zero/invalid-carrier pigment system in HDA-007; and
6. the independent manufactured-solution gate in HDA-010.

These are bounded documentation corrections. They do not require a continuum change,
new physical law, implementation API, GPU layout, precision choice, or production
solver decision.

## 10. Consistency, accuracy, and test discrimination

The constant-state, quiescent-rest, density-matched tilt, shared-flux press/lift,
inventory, exchange, carrier counterfactual, energy, work, near-equilibrium, gauge, and
failure-propagation fixtures each target a distinct algebraic property. The grid/time/
interface-width/mobility sweeps correctly avoid treating visual smoothness as
convergence. The circular-inclusion fixture correctly solves a constrained discrete
stationarity problem rather than calling the raw tanh circle exact.

Formal consistency is nevertheless not measured against truth by the existing suite:

- the three-level time study estimates self-convergence and should report an order only
  when solver and spatial errors are separated;
- the three-level grid study estimates self-convergence and can converge to a wrong
  modified equation;
- constant states do not exercise nontrivial pressure/capillary/source signs;
- the energy gate can be circular if update and diagnostic reuse the same faulty
  operator without an independent chain/operator check; and
- the minimum-droplet study distinguishes “resolved for this diffuse method” from “not
  resolved,” but not diffuse-model physics from a hypothetical sharp-interface law.

A manufactured solution is therefore necessary for numerical verification, though its
forcing is not a physical interaction and supplies no visual or performance evidence.
It should independently exercise variable coefficients, nonconstant $p$ and $\mu$,
closed boundary conditions, source/force signs, and separate $h$ and $\Delta t$
refinement. An additional direct random-array SBP/adjoint identity test should check the
weighted operator implementation to its arithmetic floor.

## 11. Findings-to-document and invariant matrix

Abbreviations: **SO** = state/operators, **TC** = time coupling/solves, **IG** =
invariants/gates, **RT** = reference tests, and **RR** = readiness review.

| Finding | SO | TC | IG | RT | RR | Affected invariant or gate |
| --- | :---: | :---: | :---: | :---: | :---: | --- |
| HDA-001 | X |  | X |  | X | units, SBP, wall power, pressure symmetry |
| HDA-002 |  | X | X |  | X | chemical residual, nonlinear convergence, gauge/equation count |
| HDA-003 | X | X | X | X | X | gap compatibility, pressure solvability, gauge work |
| HDA-004 | X | X | X | X | X | shared flux, phase closure/inventory, carrier flux |
| HDA-005 | X | X | X | X | X | AVF chain, fixed-gap decay, moving-gap work residual |
| HDA-006 | X | X | X | X | X | external potential work, tilt trace semantics |
| HDA-007 | X | X | X | X | X | pigment support, bounds, linear solve, failure ordering |
| HDA-008 | X | X | X | X | X | capillary cancellation, formal gap work |
| HDA-009 |  | X | X | X | X | nonlinear solvability, globalization, rejected step |
| HDA-010 |  | X | X | X | X | consistency/order, sign/index detection, refinement |
| HDA-011 |  | X | X |  | X | fixed-gap reduction and source-proof boundary |
| HDA-012 | X |  | X | X | X | pointwise bounds, parasitic flux, minimum structure |

## 12. Severity summary and prerequisite corrections

| Severity | Findings |
| --- | --- |
| `BLOCKER` | none |
| `REQUIRED-CORRECTION` | HDA-002, HDA-003, HDA-005, HDA-006, HDA-007, HDA-010 |
| `RISK` | HDA-009, HDA-012 |
| `CLARIFICATION` | HDA-011 |
| `ACCEPTED` | HDA-001, HDA-004, HDA-008 |

The exact prerequisites are:

1. publish one square Schedule R residual and gauge/equation-count convention;
2. make exact stored discrete volume neutrality the compatibility condition and keep
   any floating trace-construction defect separate;
3. specify exact fixed-gap AVF evaluation and a non-circular moving-gap quadrature/
   chain-defect policy with the corresponding guarantee boundary;
4. freeze $\Phi$ within Schedule R steps or add the exact potential-work term and test;
5. define conservative zero/invalid-carrier pigment degrees of freedom, faces, sources,
   and pre-assembly failure ordering; and
6. add a nontrivial independently derived manufactured-solution/operator test for
   spatial and temporal consistency.

These corrections preserve the apparatus, continuum equations, Schedule R's shared-
flux structure, Candidate M, and every implementation/production boundary.

## 13. Formal conclusion

**Ready only after bounded specification corrections.**
