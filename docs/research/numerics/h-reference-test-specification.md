# Candidate H Reference Test Specification

Status: **reproducible numerical-design fixtures; no run has been performed and no
threshold, resolution, precision, performance, visual score, or production status is
claimed**

Authority and algebra: [state and operators](h-discrete-state-and-operators.md),
[time coupling and solves](h-time-coupling-and-solves.md), and
[invariants and gates](h-discrete-invariants-and-gates.md).

The tests below are defined before implementation so a later result cannot be selected
for appearance. All measurements are raw-state numerical evidence. Rendering is absent.

## 1. Reference coordinate system and run cards

Unless a test overrides a value, use nondimensional coordinates

$$
\widehat\Omega=[0,1]\times[0,1],\qquad \widehat B=1,
\qquad \widehat T=1.
$$

The fixture normalization uses

$$
\widehat\ell=1/16,\qquad
\widehat\eta_0=\widehat\eta_1=1,\qquad
\widehat M=1,\qquad C_\Gamma=1,
$$

with $\Delta\rho=0$, no nonconservative force, no source, and no pigment diffusion
unless overridden. These are numerical fixture values, not material calibration or
production defaults.

The canonical three-level spatial family is

$$
N_x=N_y\in\{32,64,128\}.
$$

The canonical three-level time family is

$$
\Delta\widehat t\in\{1/64,1/128,1/256\}.
$$

These values identify test inputs; they do not assert that any level resolves the
continuum or is suitable for a backend. If the coarsest level fails the gap/interface
admission rules, the entire family is reported as not resolved and a replacement family
receives a new fixture version rather than silently changing this one.

Every run card freezes:

- test and fixture version;
- exact analytic formula and cell-averaging rule;
- grid, time-step list, final time, and observation times;
- $b$, $q_i$, $a_{ik}$, material coefficients, $\ell$, mobility, potential, force,
  sources, and all dimensionless groups;
- schedule ID and every stabilization/auxiliary parameter;
- residual norms/scales, nonlinear and linear stopping rules, iteration limits, retry
  policy, and deterministic reduction rule;
- arithmetic mode and compiler/toolchain;
- source commit, branch, and dirty state; and
- for measured GPU work, adapter, backend, driver, OS, and diagnostic-readback reason.

No universal pass tolerance appears in this document. The
[threshold-setting procedure](h-discrete-invariants-and-gates.md#13-threshold-setting-procedure)
must be completed and frozen before evaluation.

## 2. Deterministic initialization primitives

Coordinates below are nondimensional. Cell data are analytic cell averages. If those
averages are not available in closed form, use one documented tensor quadrature order
for every grid and verify it independently by quadrature refinement.

### 2.1 Constant and smooth phase fields

Use

$$
\phi_c=3/8
$$

for the nontrivial constant state and

$$
\phi_s(x,y)=\frac12+\frac1{20}
\left[\cos(2\pi x)+\cos(2\pi y)\right]
$$

for a smooth nonequilibrium state. The latter lies in $[0.4,0.6]$. Initialize
$q_1=b\phi$ and $q_0=b-q_1$ from the same averaged data; do not average $q$ and $\phi$
independently in a way that violates the product definition.

### 2.2 Diffuse circular inclusion

For center $x_0=(1/2,1/2)$ and radius $R$, define

$$
r=|x-x_0|,
\qquad
\phi_R(x,y)=\frac12\left[
1-\tanh\left(\frac{r-R}{\sqrt2\ell}\right)
\right].
$$

This is an initialization profile, not an exact finite-radius CH equilibrium. A
near-static fixture is obtained by solving the discrete constrained stationarity problem

$$
\mu_C=\lambda,\qquad
\mathcal I_h(q_1)=\mathcal I_h(q_{1,R})
$$

at fixed $b$, then using that state without changing its inventory. The stationarity
solve has its own residual and iteration cap.

### 2.3 Smooth volume-neutral press/lift

Let

$$
x_+=(1/3,1/2),\qquad x_-=(2/3,1/2),\qquad \sigma=1/8,
$$

$$
g_\pm(x)=\exp\left(-\frac{|x-x_\pm|^2}{2\sigma^2}\right).
$$

After cell averaging, construct the requested smooth shape

$$
\widetilde\psi_C=(g_+)_C
-\frac{\mathcal I_h(g_+)}{\mathcal I_h(g_-)}(g_-)_C,
\qquad
\psi_C=\frac{\widetilde\psi_C}{\|\widetilde\psi\|_{\infty,C}}.
$$

The analytic intention is $\mathcal I_h(\psi)=0$ on each grid, but this ratio alone is
not the finite-arithmetic pressure certificate. For every interval, the trace compiler
forms the requested cell-volume increments, uses the predeclared dependent cell
$C^\dagger$ containing $x_-$ (ties resolved by lowest lexicographic index), stores the
nondependent sum and its sign reverse, and emits the exact certificate described in the
[state specification](h-discrete-state-and-operators.md#81-certified-stored-gap-increment).
The admitted endpoint, signed dependent correction, and raw request retain distinct
trace IDs. Positivity and smoothness are rechecked after correction.

For $0\le t\le T_a=1$, define

$$
s(t)=\sin^2(\pi t/T_a),
\qquad
b_C(t)=1+A_b s(t)\psi_C,
\qquad A_b=1/20.
$$

$s(0)=s(1)=s'(0)=s'(1)=0$ and $b\ge0.95$. One lobe presses while the other lifts, and
the gap returns to its initial value. This formula is the requested path; each admitted
discrete interval is the certified stored increment derived from it. The corrected path
still must pass the H amplitude, slope, rate, shallow-gap, and low-inertia admission
checks; numerical smoothness does not by itself prove physical validity.

### 2.4 Compact conservative exchange source

Define the $C^\infty$ bump

$$
\mathcal B(\xi)=
\begin{cases}
\exp[-1/(1-\xi^2)],&|\xi|<1,\\
0,&|\xi|\ge1.
\end{cases}
$$

Let $r_C$ be the cell average of
$\mathcal B(|x-(1/2,1/2)|/(3/20))$. Define

$$
h(t)=30t^2(1-t)^2,
\qquad \int_0^1h(t)dt=1,
$$

and for a declared exchanged amount $\Delta Q=Q_r/100$,

$$
S_{1,C}(t)=\Delta Q\,h(t)\frac{r_C}{\mathcal I_h(r)},
\qquad S_{0,C}(t)=-S_{1,C}(t).
$$

The exact interval source is the analytic time integral of $h$ over the step, not a
point approximation. The initial state is chosen so this source does not intentionally
cross a phase bound.

### 2.5 Pigment field

For one pigment in Phase 1, set $c_{1k}^{\max}=1$ in fixture units and

$$
c_{1k}(x,y)=\frac14
\left[1+\frac12\cos(2\pi x)\cos(2\pi y)\right],
\qquad
a_{1k}=q_1c_{1k}.
$$

The other phase carries no copy of this pigment. A pigment-enabled run also declares
$q_{1,\rm pig}^{\min}$ through the threshold-calibration process. The only valid
zero-carrier state is $(q_1,a_{1k})=(0,0)$, and no quotient is evaluated there. The
fixed-support rules determine whether the zero cell is eliminated or the step is
rejected.

## 3. Required output bundle

Every test retains:

- initial/final inventories and their complete time series;
- stepwise maxima/minima, nonfinite scan, bound/support amounts, and first failing index;
- native linear/nonlinear residual histories and iteration counts;
- local continuity, phase, Darcy, pressure, chemical, carrier-flux, chain, and energy
  residuals;
- $E_h,D_H,D_\phi,W_f,W_b,W_S$, $\delta_{\rm chain}^Q$,
  $r_E^{\rm raw}$, and $r_E^{\rm corrected}$ separately;
- exact gap certificates, raw/admitted trace IDs, balancing corrections, pressure
  compatibility, the shared-face integrated assembly certificate, its materialized-row
  roundoff diagnostic, gauge, and $\lambda_p$;
- quadrature panel/refinement histories and every between-step potential jump with
  $\Delta\mathcal W_\Phi$;
- active/persistent-zero carrier sets, rejected support transitions, and eliminated
  pigment rows;
- all retries/rejected steps with the pre-retry state identity; and
- conservative snapshots needed for cross-grid restriction at declared observation
  times.

Readback of evolving fields is justified only for these numerical diagnostics or an
explicit export. Presentation output is not part of the bundle.

## 4. Test 1 — constant-state preservation

Initial data: fixed $b=1$, $\phi=\phi_c$, $q_1=b\phi_c$, $q_0=b-q_1$, constant
supported pigment concentration $c_{1k}=1/4$, and zero force/sources. The constant
chemical potential may be nonzero, but its gradient is zero.

Run to $T=1$ on all three grid and time levels.

Measure:

- $\|q_1^n-q_1^0\|_{\infty,C}/B$;
- $\|a_{1k}^n-a_{1k}^0\|_{\infty,C}/(c^{\max}B)$;
- $\|F\|$, $\|j\|$, pressure gauge, inventories, and energy drift; and
- every equation residual.

Pass interpretation: state, flux, inventories, and energy remain at the calibrated
algebraic/roundoff floor with no systematic grid/time trend. Any spatial pattern is a
stencil, boundary, coefficient, or solve failure.

## 5. Test 2 — fixed-gap quiescent rest

Initial data: $b=1$, pure Phase 0 ($q_1=0,q_0=1$), no pigment, force, potential
contrast, or source. Run a long hold to $T=4$ using the same step family.

Measure all state extrema, nonfinite scans, $F$, $j$, pressure, energy, and iteration
counts.

Pass interpretation: the exact rest state remains unchanged; no Phase 1 or pigment is
created. This test catches zero-state and absent-carrier code paths separately from the
nontrivial constant mixture in Test 1.

## 6. Test 3 — density-matched tilt null

Use fixed $b=1$, $\phi_s$, no source, and $\rho_1=\rho_0$. Run two otherwise identical
traces:

$$
\Phi_0=0,
\qquad
\Phi_g(x,y)=-g[x\cos(\pi/7)+y\sin(\pi/7)],
\qquad g=1
$$

in fixture units. Because $\Delta\rho=0$, the reduced chemical potential is independent
of $\Phi_g$; common gravity is a pressure gauge shift in the physical pressure.

Measure paired differences in $q_i$, $F_i$, $a_{ik}$ if present, energy excluding the
recorded constant common-density potential offset, and pressure. The mean-zero shifted
pressure $p$ should agree between traces; the reconstructed physical pressure
$p_{\rm phys}=p-\rho_0\Phi$ should differ by exactly the common hydrostatic gradient.

Pass interpretation: material/flux trajectories agree at the deterministic comparison
floor, and the two pressure representations have exactly the declared relation. Any
relative phase response to matched-density tilt fails the continuum semantics.

Add a control-boundary subcase at an accepted state: hold $b,q_i,a_{ik}$ fixed, change
$\Phi_0\to\Phi_g$, evaluate both endpoint energies independently, and record

$$
\Delta\mathcal W_\Phi
=\langle\rho_0b+\Delta\rho q_1,\Phi_g-\Phi_0\rangle_C.
$$

No Schedule R iteration or material exchange occurs during the jump. Then run the next
step with $\Phi_g$ fixed at every residual and quadrature evaluation. Repeat the reverse
jump. The energy jumps must match their signed control-work entries and cancel on the
frozen round trip. In the density-matched pair, the subsequent relative phase/flux
trajectory remains the null result above. Treating an in-step interpolated $\Phi$ as
free or folding this jump into $W_b$ fails the test.

## 7. Test 4 — volume-neutral paired press/lift

Use the gap history in section 2.3, uniform $\phi=\phi_c$, zero source/force, and
constant supported pigment concentration. Run the full $0\le t\le1$ cycle.

Measure:

- the exact stored gap-volume certificate and raw/admitted correction at every step;
- the integrated assembly certificate, local volume-unit $r_b^V$, and
  $M_C^{-1}r_b^V$;
- $q_i-\alpha_i b$ for both phases;
- phase and pigment inventories;
- boundary flux;
- pressure gauge; and
- final return error after $b$ returns to one.

Pass interpretation: the certificate is exact before every solve and the bordered
multiplier converges to zero. Exact shared-flux algebra keeps $\phi$ and concentration uniform
while $q_i$ and $a_{ik}$ follow the local carrier amount. Dissipation may prevent a
general structured phase field from returning after a cycle, but this uniform fixture
has no chemical gradient and isolates the kinematics.

## 8. Test 5 — pressure compatibility and admissible history

Use the same admitted $b(t)$, uniform $\phi_c$, and zero differential force. At every
step verify the stored $\Delta V$ certificate. Form the pressure right side directly in
volume units: apply the one common $\Delta t$ once to each stored face-integrated
volume rate, share that result with opposite signs, use exact-zero boundary values, and
consume the original stored $\Delta V$ without division. Retain the exact structural
certificate and a separate deterministic reduction of the materialized cell rows
before the solve. Solve the bordered system and reconstruct $F$.

Negative control: create a distinct trace ID

$$
b_{\rm bad}(t)=b(t)+10^{-3}t
$$

in fixture units. Its analytic/requested volume change is nonzero, so it is not eligible
for a construction-roundoff balance. If the trace compiler evaluates a dependent-cell
correction for diagnostics, it must record that new actuation and reject it under the
correction-provenance/smoothness gate; it may not silently relabel the request as a
paired trace. No pressure iteration occurs.

Pass interpretation: the admissible stored-volume and actual integrated-assembly
certificates both pass, $\lambda_p$ converges to its calibrated solver floor, and the
volume-unit pressure/continuity residuals pass. The materialized-row floating residual
is reported separately from the exact certificates and nonlinear tolerance. The
negative control returns an incompatibility/provenance reason with signed missing
volume and commits no state. A tolerance-only pass, a cellwise $\Delta V/\Delta t$
pressure input, or “solver converged” on the bad trace is a failure.

## 9. Test 6 — phase-inventory conservation

Use fixed $b=1$, $\phi_s$, zero sources/force, and run to $T=1$. The interface may
relax and flow; neither phase inventory may drift.

Measure both source-corrected inventory residuals, cell closure, total boundary flux,
and any correction amount.

Pass interpretation: both inventories remain at the calibrated conservation floor on
every accepted step. A later compensating drift does not repair an earlier failed step.

## 10. Test 7 — conservative material exchange

Use fixed $b=1$, uniform $\phi=1/2$, the source in section 2.4, and zero force. Run
through $T=1$ with $S_0=-S_1$ represented from the same stored value.

Measure:

$$
\Delta\mathcal I_h(q_1),\quad
\Delta\mathcal I_h(q_0),\quad
\Delta\mathcal I_h(b),\quad
\Delta\mathcal I_h(b\rho),
$$

against $+\Delta Q,-\Delta Q,0,$ and $\Delta\rho\Delta Q$, respectively. Record
$\langle\mu,S_1\rangle$ as reduced-model source work and mark physical source energy
unresolved.

Pass interpretation: exchange is equal and opposite cellwise and globally, the gap is
unchanged, and the mass/source ledgers close. Any clipping invoked to keep bounds is a
separate recorded failure/method, not part of this fixture.

## 11. Test 8 — pigment carrier consistency

Use fixed $b=1$, smooth nonequilibrium $\phi_s$, the Phase 1 pigment in section 2.5,
zero pigment source, and a nonzero declared $D_{1k}$ in one subcase and $D_{1k}=0$ in
another. Capillary relaxation supplies both advective and phase-diffusive carrier flux.

Measure:

- pigment inventory;
- $r_{H,1k}$ on every face;
- separate $c^{\rm up}\widehat\phi F$, $c^{\rm up}j$, and carrier-relative diffusion
  contributions;
- pigment amount in cells failing carrier support; and
- pigment bound extrema/amounts.

Counterfactual diagnostic: evaluate, without advancing state, the residual produced by
omitting $c^{\rm up}j$. It must be nonzero wherever phase diffusion transports pigment.

Also run four fixed-support/domain subcases before any pigment matrix assembly:

1. **Persistent zero:** use pure Phase 0, $q_1^n=q_1^{n+1}=a_{1k}^n=0$, zero
   $R_{1k}$, and zero incident $F_1$. The Phase 1 pigment row is eliminated,
   $a_{1k}^{n+1}=0$, and no quotient is evaluated.
2. **Unsupported amount:** set one diagnostic-copy zero-carrier cell to
   $a_{1k}^n>0$. The step rejects with the amount and cell recorded.
3. **Support transition or near-zero active carrier:** prescribe a diagnostic-copy
   carrier endpoint outside both $\mathcal A_1$ and $\mathcal Z_1$. The step rejects
   before division; no epsilon denominator or clipping appears.
4. **Absent-carrier injection/flux:** on a persistent-zero cell, separately request
   nonzero $R_{1k}$ and nonzero incident $F_1$. Each request rejects and commits no
   pigment or phase state.

Pass interpretation: the active-set update uses complete $F_1$, conserves inventory,
and creates no unsupported/cross-carrier pigment. The persistent-zero subcase executes
without a quotient; every invalid/support-changing subcase rejects atomically before
assembly. A zero global drift alone is insufficient. If the earliest research slice
defers pigment, all of Test 8 is **not evaluated**, not passed.

## 12. Test 9 — fixed-gap free-energy decay

Use fixed $b=1$, $\phi_s$, zero source/nonconservative force, fixed $\Phi$, and no
pigment. Run schedule R on the time-step family.

At each accepted step evaluate the closed polynomial $\mathcal D_W$ and midpoint
gradient derivative, then measure

$$
\Delta E_h+\Delta t(D_H+D_\phi)
$$

and its decomposition into direct fixed-gap polynomial-chain, Darcy, phase, and
nonlinear solve residuals. No moving-gap line quadrature is permitted in this test.

Pass interpretation: the polynomial/quadratic chain identity reaches its calibrated
roundoff/solve floor, $E_h$ is nonincreasing step by step under the signed residual gate,
both dissipations are nonnegative, and the cumulative residual closes. At rest, equality
within the floor is the expected result. An energy-stable claim for schedule S or D
requires its own proof/gate; it cannot inherit this result.

## 13. Test 10 — moving-gap work budget

Use $\phi_s$ and the paired press/lift history, with zero source/nonconservative force.
Run the full cycle. The authoritative per-step reduced gap work is assembled directly
from the certified increments,

$$
\Delta\mathcal W_b^{\rm red}
=\sum_C(\chi_{b,C}-p_C)\Delta V_C.
$$

Only after that scalar is complete may its diagnostic power be formed as
$W_b=\Delta\mathcal W_b^{\rm red}/\Delta t$. Measure stepwise and cumulative

$$
\Delta E_h/\Delta t,
\quad D_H,\quad D_\phi,\quad
\Delta\mathcal W_b^{\rm red},\quad
W_b=\Delta\mathcal W_b^{\rm red}/\Delta t,
\quad \delta_{\rm chain}^Q/\Delta t,
\quad r_E^{\rm raw},\quad r_E^{\rm corrected},
$$

with pressure and $\chi_b$ components, Gauss--Legendre panel refinements, and derivative
differences reported separately. Repeat at least one interval with a stricter quadrature
gate to show the chain defect changes independently of the physical work terms.

Pass interpretation: the signed **defect-corrected** reduced-model budget closes and the
separately signed chain defect is subordinate to its frozen gate. The raw residual need
not be zero; for exactly solved quadrature equations it equals
$\delta_{\rm chain}^Q/\Delta t$. Energy may rise while the plates do positive formal
work and need not return after the cycle because dissipation and phase evolution are
present. No exact moving-gap AVF-chain, physical plate-force, actuator-power, or
monotonic-actuation claim is allowed.

## 14. Test 11 — circular inclusion and parasitic flux

Use fixed $b=1$, $R=1/4$, and the profile in section 2.2. Produce a near-static state by
the declared constrained stationarity solve at fixed Phase 1 inventory. Then run an
unforced hold over $T=1$.

Measure:

- stationarity residual $\|\mu-\lambda\|$;
- $\|F\|_{2,F}$ and $\|F\|_{\infty,F}$ over the hold;
- pressure/capillary balance residual;
- inclusion area from $q_1$, equivalent radius, centroid, and circularity;
- energy and phase inventory drift; and
- sensitivity to grid, time step, interface width, mobility, and solve tolerance.

Pass interpretation: residual flow and shape drift decrease toward an evidenced floor
under independent refinement. This is a finite-$\ell$ diffuse equilibrium test, not a
claim of exact sharp-interface Laplace pressure.

## 15. Test 12 — time-step sensitivity

Use the moving-gap work fixture from Test 10 on one fixed spatial level and run
$\Delta t=1/64,1/128,1/256$. Compare at common times using no temporal interpolation.

For observable $z$, define fine-reference differences

$$
e_{\Delta t}(z)=\|z_{\Delta t}-z_{\Delta t/2}\|,
\qquad
p_t=\log_2\frac{e_{\Delta t}}{e_{\Delta t/2}}
$$

when both errors are separated from solver noise. Compare conservative $q_i$, flux-time
integrals, energy, work, inclusion/interface measures, and all normalized residuals.

Pass interpretation: observables and budgets show a bounded convergent trend and solver
residuals remain below temporal differences. If ratios are dominated by roundoff,
nonlinear tolerance, or a changing event time, report order as not resolved rather than
inventing it.

## 16. Test 13 — three-level grid refinement

Use $32^2,64^2,128^2$, one common sufficiently refined time step from Test 12, and both
the fixed-gap relaxation and moving-gap work fixtures. Initialize each grid from analytic
cell averages. At common times, restrict fine $b,q_i,a_{ik}$ to the next coarser grid by
exact area averaging; derive $\phi$ only after restriction. Gauge-fix pressure before
comparison. Face-flux comparison uses conservative face aggregation.

Define

$$
e_h(z)=\|z_h-\mathcal R z_{h/2}\|,
\qquad
p_h=\log_2\frac{e_h}{e_{h/2}}
$$

when meaningful.

Pass interpretation: inventories remain conservative on every level and declared
physical observables/residuals show a bounded refinement trend. A visually smoother
field without convergence is not a pass.

## 17. Test 14 — minimum-resolved-droplet behavior

At fixed gap, run separate circular inclusions with initial diameter ratios

$$
d/\ell\in\{2,4,6,8\}
$$

on every grid level, using the radial profile and identical center. The largest default
diameter is then $1/2$, leaving four nominal interface widths between its interface and
the nearest wall. These ratios are sampling points, not a claim that any one is
physically resolved. Use zero force/source and observe to a common mobility-scaled time.

Measure inventory, equivalent diameter, interface thickness, peak/minimum $\phi$,
shape/circularity, energy, disappearance or merger time if any, bound excursions, and
grid/time/mobility sensitivity. Classify disappearance as diffuse relaxation/numerical
resolution, never sub-grid breakup.

Pass interpretation: declare $d_{\min}/\ell$ only after identifying the smallest band
whose conservative and geometric observables agree under the two finest grid/time
comparisons and whose interface is demonstrably represented. Everything below the
declared band is **not resolved** and earns no morphology or microdroplet claim.

## 18. Test 15 — nonfinite detection and solver-failure propagation

This test has five deterministic subcases:

1. In a diagnostic copy of the Test 1 input, place one nonfinite value at cell $C_{0,0}$.
   Pre-step validation must report variable, cell, and time and invoke no solver.
2. Use the incompatible gap trace from Test 5. It must fail compatibility before
   pressure iteration.
3. Run Test 9 with a deliberately insufficient declared nonlinear iteration limit. The
   step must report the final residual history as unconverged.
4. Use a moving-gap Test 10 step with a deliberately insufficient maximum quadrature
   panel count. Quadrature exhaustion must reject the converged algebraic candidate.
5. Use the unsupported and support-transition pigment inputs from Test 8. Carrier-domain
   validation must reject before pigment matrix assembly or division.

For every subcase, hash/identify the complete state before and after the rejected step,
verify no partial $q$, pressure-derived flux, pigment, or renderer representation was
committed, and preserve the reason code.

Pass interpretation: failure is immediate, reason-coded, provenance-complete, and
atomic. Replacing a nonfinite value, accepting an iteration-limited state, or presenting
partial output is a gate failure.

## 19. Test 16 — pressure gauge invariance

Use one admissible press/lift step from Test 10. Solve in the mean-zero gauge. Then add a
declared constant $c_p=P_r/3$ to the accepted pressure for diagnostic evaluation only.

Compare $G_hp$, $F$, $F_i$, phase residual, pigment flux, and the authoritative
per-step pressure work $-\sum_Cp_C\Delta V_C$ before and after the shift. The diagnostic
power $-\sum_Cp_C\Delta V_C/\Delta t$ may also be reported, but it is obtained only by
dividing the completed scalar work and never by a cell-rate assembly.

Pass interpretation: gradients, fluxes, transported state, and work agree at the
deterministic evaluation floor while the raw pressure mean shifts by $c_p$. A pinned-cell
alternative solve may be added, but it must be gauge-normalized before pressure-array
comparison.

## 20. Test 17 — gap admission and sharp-history rejection

Evaluate without evolving state:

- the smooth admitted history from section 2.3;
- a uniform global expansion $b=1+10^{-3}t$;
- a one-step temporal jump with the same final volume;
- a cell-supported press paired by a distant cell lift; and
- a history with one nonpositive gap cell.

Measure raw requested volume, exact stored $\Delta V$ certificate, dependent correction,
endpoint-reconstruction diagnostic, positivity, amplitude, maximum face slope, maximum
interval rate, rest endpoints, and declared $\delta G_b,I_c,I_t$ values.

Pass interpretation: only traces meeting all declared H admission conditions and the
exact certificate proceed. The global expansion fails requested-volume/provenance
admission; it is not silently balanced. The jump, cell-scale press/lift, and nonpositive
trace fail their respective smoothness/rate/positivity rules even if a discrete sum is
zero. Rejected traces are not automatically filtered or projected.

## 21. Test 18 — independent manufactured solution

This is a continuum-manufactured verification fixture, not a physical forcing trace.
It is intentionally independent of the finite-volume stencil so a paired sign,
indexing, interpolation, or time-level error cannot generate its own reference answer.

### 21.1 Analytic fields and closed boundary

On $\widehat\Omega=[0,1]^2$, let $\omega=2\pi$ and

$$
\Psi(x,y)=\cos(2\pi x)\cos(2\pi y),
\qquad
\Theta(x,y)=\cos(2\pi x)\cos(4\pi y).
$$

Use $0\le t\le1/4$, $\epsilon_b=1/20$, $\epsilon_\phi=1/25$, and

$$
b=1+\epsilon_b\sin(\omega t)\Psi,
\qquad
\phi=\frac12+\epsilon_\phi\cos(\omega t)\Theta,
\qquad q_1=b\phi.
$$

Thus $0.95\le b\le1.05$, $0.46\le\phi\le0.54$, and
$\int_\Omega b\,dA=1$ for all $t$. The exact gap rate and a closed-wall total flux are

$$
b_t=\epsilon_b\omega\cos(\omega t)\Psi,
$$

$$
F^{\rm ex}=\frac{\epsilon_b\omega\cos(\omega t)}{8\pi^2}\nabla\Psi.
$$

Because $\Delta\Psi=-8\pi^2\Psi$,
$b_t+\nabla\cdot F^{\rm ex}=0$ pointwise. Also
$\partial_n\Psi=0$, so $F^{\rm ex}\cdot n=0$ on every wall. The finite-arithmetic
cell averages are still passed through the same certified $\Delta V$ construction; an
analytic zero integral alone is not the pressure certificate.

Choose smooth variable positive coefficients

$$
\eta(\phi)=1+\frac12\phi,
\qquad
M(\phi)=1+\frac14\phi,
\qquad
K=\frac{b^3}{12\eta(\phi)},
$$

and the nonconstant mean-zero pressure

$$
p^{\rm ex}=\left[1+\frac1{10}\sin(\omega t)\right]\Psi.
$$

Set $\Phi=0$ for the whole fixture and define the continuum chemical potential from the
Candidate H equation, not from a stencil:

$$
\mu^{\rm ex}=C_\Gamma\left[
\frac{W'(\phi)}\ell
-\frac\ell b\nabla\cdot(b\nabla\phi)
\right].
$$

The analytic derivative identities used by the oracle include

$$
\nabla\cdot(b\nabla\phi)
=\nabla b\cdot\nabla\phi+b\Delta\phi,
\qquad
\Delta\Theta=-20\pi^2\Theta,
$$

$$
\phi_t=-\epsilon_\phi\omega\sin(\omega t)\Theta.
$$

Define the force and conservative phase source analytically by

$$
\boxed{
f^{\rm ex}=\nabla p^{\rm ex}
+\phi\nabla\mu^{\rm ex}+K^{-1}F^{\rm ex},
}
$$

$$
\boxed{
S_1^{\rm ex}
=\partial_t(b\phi)
+\nabla\cdot\left(\phi F^{\rm ex}-bM(\phi)\nabla\mu^{\rm ex}\right),
\qquad S_0^{\rm ex}=-S_1^{\rm ex}.
}
$$

For independent evaluation, the source is equivalently expanded as

$$
S_1^{\rm ex}
=b\phi_t+\nabla\phi\cdot F^{\rm ex}
-\nabla[bM(\phi)]\cdot\nabla\mu^{\rm ex}
-bM(\phi)\Delta\mu^{\rm ex},
$$

where the cancellation used
$\nabla\cdot F^{\rm ex}=-b_t$. These formulas make $b,\phi,\mu,p,F,K,$ and $M$
smooth and nonconstant. Every scalar is composed of cosine modes and smooth positive
denominators, so $\partial_n\phi=\partial_n\mu=\partial_np=0$; consequently phase
diffusion and total flux have zero wall-normal component. The manufactured force
satisfies the same combined closed-wall Darcy condition.

### 21.2 Independent oracle boundary

The oracle must be generated from the analytic formulas above by a separately
maintained symbolic or arbitrary-accuracy scalar evaluator. It must not call
$G_h,D_h,I_h$, the Schedule R residual, coefficient-interpolation code, or a production
source/force builder. The run record hashes the symbolic expressions, generated
evaluator, compiler/interpreter, and independently refined quadrature settings.

Oracle cell values are analytic cell averages or independently converged tensor
quadrature of the continuum fields. Oracle face values are independently integrated
normal face averages. Exact interval averages of $f^{\rm ex}$ and $S_1^{\rm ex}$ are
obtained analytically where practical or by a separately refined time quadrature whose
change is below the error band being measured. A future double-precision CPU oracle is
permitted as a proposal, but this fixture selects no arithmetic and implements none.

The forcing and source files are generated before and outside the numerical run. A
reference built by applying the candidate discrete operator to sampled $b,q,\mu,p$ is
invalid, even if it makes the residual exactly zero.

### 21.3 Runs and error norms

Use $N=32,64,128$ for the spatial study and
$\Delta t=h^2$ through $T=1/4$, so the formally second-order temporal contribution is
higher order than the expected $O(h^2)$ spatial error. Use $N=256$ and

$$
\Delta t\in\{1/32,1/64,1/128,1/256\}
$$

for the temporal study. If the fixed spatial error or any upstream numerical floor
obscures an order, report **not resolved**; do not change the fixture after seeing the
answer. All inputs use independently integrated cell/face/interval averages.

At endpoint and midpoint observation times report separately:

$$
e_q=\|q_{1,h}-\mathcal P_Cq_1^{\rm ex}\|_C,
\qquad
e_\mu=\|\overline\mu_h^Q-\mathcal P_C\mu^{\rm ex}(t^m)\|_C,
$$

$$
e_p=\left\|
(p_h-\mathcal P_Cp^{\rm ex})
-\frac{\langle1,p_h-\mathcal P_Cp^{\rm ex}\rangle_C}{|\Omega|}
\right\|_C,
$$

$$
e_F=\|F_h-\mathcal P_FF^{\rm ex}(t^m)\|_F,
$$

and both continuity quantities

$$
e_{b,\rm solve}^{V}
=\left\|M_C^{-1}\left[\Delta V+\mathcal B_{\Delta t}F_h\right]\right\|_C,
$$

$$
e_{b,\rm oracle}^{\rm rate}=\left\|
\delta_t\mathcal P_Cb^{\rm ex}
+D_h\mathcal P_FF^{\rm ex}(t^m)
\right\|_C.
$$

The first quantity is derived from the actual integrated governing residual and retains
its own volume/gap-increment normalization. The second is an independently sampled
continuum rate-error diagnostic; it never feeds pressure assembly. If an integrated
oracle error is desired, form the continuum face-time integrals independently and
compare them directly with $\Delta V$, rather than reconstructing $\Delta V$ from a
rounded rate array.

Normalize each by the matching oracle norm plus its declared positive physical
reference scale. Also retain pointwise maxima, the chemical residual $R_\mu$, the
Darcy face residual, source-balance residual, exact compatibility certificate,
$\lambda_p$, and $\delta_{\rm chain}^Q$.

For smooth fields, the centered finite-volume operators and symmetric smooth-coefficient
interpolation are expected to show second-order spatial convergence, and Schedule R is
expected to show second-order temporal convergence when its nonlinear and quadrature
errors are subordinate. These are formal expectations to test, not guaranteed results.
Report pairwise observed orders for every error; pressure is always compared modulo its
area-weighted gauge.

### 21.4 Error separation and pass interpretation

At one fixed $(h,\Delta t)$, first tighten nonlinear/linear tolerances until all solution
errors stop tracking the solve residual. Independently repeat the moving-gap solve with
successively stricter quadrature gates and verify that changes in
$\delta_{\rm chain}^Q$ separate from $e_q,e_p,e_F,e_\mu$. Then perform the time family
at fixed grid and the $\Delta t=h^2$ spatial family. Refine the independent oracle
quadrature once more to show it is subordinate to the smallest reported error.

Pass interpretation requires bounded, approximately second-order trends for
$q_1,\mu,p$ modulo gauge, and $F$ in the separated regime; continuity's solved residual
at the calibrated algebraic floor; the oracle continuity truncation behaving at its
formal space/time order or better; and no sign/index/boundary defect localized in the
direct residual fields. A clean self-convergence trend without agreement with this
oracle is not a pass. A failed order is classified separately as solver tolerance,
quadrature chain, spatial discretization, temporal discretization, boundary/indexing,
or unresolved separation; it is not called model-regime or visual failure by default.

The exact conservation, SBP, gauge-shift, and energy-identity tests remain mandatory.
Manufactured convergence does not replace them because a nonzero truncation error may
coexist with exact discrete conservation, while an internally reused wrong stencil can
pass an identity test and fail this independent oracle.

## 22. Test 19 — HDA-003 integrated-continuity arithmetic regression

This is a discrete assembly regression, not a physical actuation or precision choice.
Use a closed $3\times1$ auxiliary finite-volume grid with cells
$C_1,C_2,C^\dagger$, two interior faces $f_{12},f_{2\dagger}$ oriented left to right,
and exact-zero flux on every exterior face. Declare $C^\dagger$ before constructing the
increment. Let $V_r=BL^2$ be the run's volume scale and define the dyadic auxiliary
increment unit $V_a=2^{-20}V_r$. Start from uniform $b_C^n=B$ on the equal-area
$3\times1$ cells. Store the two nondependent values and dependent-last balance

$$
\Delta V_1=0.1V_a,
\qquad
\Delta V_2=0.2V_a,
\qquad
\Delta V_\dagger=-S^\dagger,
\qquad
S^\dagger=\operatorname{reduce}(\Delta V_1,\Delta V_2).
$$

All three increments are unequal and nonzero. The fixture record stores their native
bit patterns, the declared reduction order $(C_1,C_2)$, the sign-reversed dependent
value, and the dependent-last certificate. It then forms and admits the physical gap
endpoints once. Their gap changes are approximately $3\times10^{-7}B$,
$6\times10^{-7}B$, and $-9\times10^{-7}B$, respectively, so positivity is explicit;
all ordinary trace-admission checks are still evaluated. If a declared H envelope
rejects even this fixed fixture, the test reports that rejection rather than changing a
gap or increment.

### 22.1 Independent rate-rounding witness

The following binary64 witness is a required independent artifact demonstrating why
the prohibited rate assembly is not equivalent. It does not select arithmetic for a
future backend; every eventual implementation additionally repeats the fixture in its
declared arithmetic.

```text
Delta V_1:          0x1.999999999999ap-4 V_a
Delta V_2:          0x1.999999999999ap-3 V_a
S-dagger:           0x1.3333333333334p-2 V_a
Delta V_dagger:    -0x1.3333333333334p-2 V_a
dependent-last sum: 0x0.0p+0 V_a

Delta t = 0.1 = 0x1.999999999999ap-4 T_r
independent rate sum:
 -0x1.0000000000000p-51 V_a/T_r

Delta t = 1/60 = 0x1.1111111111111p-6 T_r
independent rate sum:
 -0x1.0000000000000p-48 V_a/T_r
```

For $\Delta t=0.1$, the three independently rounded rates are
$1$, $2$, and $-3.0000000000000004$ in $V_a/T_r$; for $1/60$ they are
$6$, $12$, and $-18.000000000000004$. The nonzero sums must be reproduced by the
independent witness evaluator and recorded. This path is then discarded: it cannot
provide a pressure input, compatibility decision, or correction to the stored volumes.

### 22.2 Shared-face integrated assembly

Choose constant positive permeability, constant phase, and zero chemical gradient.
Prescribe the two finite, nonzero, face-integrated non-pressure volume rates

$$
\mathcal G_{12}=0.25\,V_a/T_r,
\qquad
\mathcal G_{2\dagger}=-0.375\,V_a/T_r
$$

through the declared force data. These dyadic rate values and their oriented signs are
part of the fixture rather than later tuning parameters.

For each of the two time steps above:

1. evaluate each $\mathcal G_f$ once;
2. form $g_f=\operatorname{fl}(\Delta t\,\mathcal G_f)$ once;
3. reference that exact stored $g_f$ with opposite signs in its two adjacent cell rows;
4. store every exterior contribution as exact zero; and
5. construct the integrated non-pressure right side directly as

   $$
   \begin{bmatrix}
   -\Delta V_1+g_{12}\\
   -\Delta V_2-g_{12}+g_{2\dagger}\\
   -\Delta V_\dagger-g_{2\dagger}
   \end{bmatrix}.
   $$

The actual structural compatibility certificate is

$$
\boxed{
-\left(S^\dagger-S^\dagger\right)
+(g_{12}-g_{12})
+(g_{2\dagger}-g_{2\dagger})=0.
}
$$

It uses the same stored increments and face objects as the three rows. A separately
reduced sum of the materialized rows is retained as floating assembly residual in
$V_a$, but it is not substituted for the exact structural certificate and is not mixed
with nonlinear tolerance. The required binary64 artifact evaluates each displayed row
from left to right and reduces rows in $(C_1,C_2,C^\dagger)$ order. With the prescribed
rates, that materialized reduction is $0$ at $\Delta t=0.1$ and
$-0x1.0000000000000p-56\,V_a$ at $\Delta t=1/60$. The latter is later-arithmetic
roundoff, not failure of the stored-volume or shared-object certificate. Other declared
arithmetic modes record their own result without changing any physical increment.

Run the bordered pressure preflight and solve using the integrated operator
$\widetilde A_{K,h}^{\Delta V}$, the uniformly scaled multiplier column
$\Delta tM_C\mathbf1$, and the unchanged mean-zero gauge. The pressure-dependent face
flux is likewise evaluated once per interior face and paired. Exact algebra predicts
$\lambda_p=0$; the computed $\lambda_p$ and integrated cell residual are compared with
their preregistered solver/tolerance floors. The test records separately:

- the exact stored-volume certificate;
- the exact shared-object/sign assembly certificate;
- the floating materialized-row reduction before the solve;
- native linear and nonlinear residuals; and
- the computed gauge and $\lambda_p$ histories.

### 22.3 Pass and failure interpretation

Pass requires both exact certificates for both awkward time steps, nonzero internal
face values, exact-zero external values, an unchanged hash of every $b$ and $\Delta V$
record, a converged integrated bordered residual, and $\lambda_p$ at the calibrated
solver floor. The old independently divided rate sums must reproduce the nonzero
counterexample but must never enter the solve.

The following fail distinctly:

- changing any physical gap or local $\Delta V$ to repair the rate witness is a trace-
  provenance failure;
- reconstructing $\Delta V$ by multiplying rounded rates by $\Delta t$ is an assembly
  failure;
- unequal stored face values or signs on the two sides of one face are an assembly-
  certificate failure before nonlinear iteration;
- an exact-certificate pass with an excessive materialized-row residual is a floating
  assembly/tolerance-separation failure; and
- a valid assembled right side with an unconverged bordered residual or multiplier is
  a solver failure, not a compatibility failure.

No universal numeric tolerance is assigned. Row, solve, and multiplier thresholds are
calibrated only after arithmetic is selected and remain separate from the Boolean
stored-volume and assembly certificates.

## 23. Cross-test sensitivity obligations

The following are independent axes, not interchangeable tuning knobs:

- grid spacing at fixed physical $\ell$;
- $\ell$ at sufficiently resolved grid;
- time step;
- nonlinear and linear tolerances;
- moving-gap quadrature panel/gate refinement, separately from nonlinear tolerance;
- mobility $M$;
- gap amplitude, slope, and rate;
- stabilization $A_s$ for schedule S only;
- viscosity and density ratios; and
- pigment diffusivity, fixed carrier support, and $q_{i,\rm pig}^{\min}$ calibration.

At least one low/nominal/high sweep per applicable axis is required before a numerical
claim, with all other physical inputs fixed. Interface-width and grid refinement cannot
be collapsed into one sweep because changing $\ell$ changes the continuum model while
changing $h$ changes its discretization.

## 24. Pass/fail report format

For each test, report:

| Field | Required content |
| --- | --- |
| Identity | fixture version, run ID, commit, schedule, complete parameter hash |
| Provenance | branch/dirty state, toolchain, arithmetic, and named hardware/software if measured |
| Admission | passed/rejected gap, initial-state, coefficient, and source checks |
| Numerical result | pass, fail, not evaluated, not applicable, or not resolved for each gate |
| Threshold provenance | calibration study and frozen threshold version |
| Raw evidence | residual/inventory/bound/energy time series and conservative snapshots |
| Failure | first failing time/cell/face/block, prior residual history, retry and atomic-state result |
| Interpretation | numerics, physics, resolution, input regime, or unresolved—never visual preference |

The suite authorizes no visual scoring or H/M comparison. Its eventual passage would be
evidence that one bounded H discretization behaves consistently on these fixtures, not
that Candidate H is physically complete or selected for production.
