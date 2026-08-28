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

After cell averaging, construct

$$
\widetilde\psi_C=(g_+)_C
-\frac{\mathcal I_h(g_+)}{\mathcal I_h(g_-)}(g_-)_C,
\qquad
\psi_C=\frac{\widetilde\psi_C}{\|\widetilde\psi\|_{\infty,C}}.
$$

Thus $\mathcal I_h(\psi)=0$ on each grid by the declared weighted construction. For
$0\le t\le T_a=1$, define

$$
s(t)=\sin^2(\pi t/T_a),
\qquad
b_C(t)=1+A_b s(t)\psi_C,
\qquad A_b=1/20.
$$

$s(0)=s(1)=s'(0)=s'(1)=0$ and $b\ge0.95$. One lobe presses while the other lifts, and
the gap returns to its initial value. This formula still must pass the H amplitude,
slope, rate, shallow-gap, and low-inertia admission checks; numerical smoothness does
not by itself prove physical validity.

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

The other phase carries no copy of this pigment. When $q_1=0$, set $a_{1k}=0$ and treat
the concentration only as the declared zero extension for flux evaluation.

## 3. Required output bundle

Every test retains:

- initial/final inventories and their complete time series;
- stepwise maxima/minima, nonfinite scan, bound/support amounts, and first failing index;
- native linear/nonlinear residual histories and iteration counts;
- local continuity, phase, Darcy, pressure, chemical, carrier-flux, chain, and energy
  residuals;
- $E_h,D_H,D_\phi,W_f,W_b,W_S$ separately;
- pressure compatibility and gauge;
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

## 7. Test 4 — volume-neutral paired press/lift

Use the gap history in section 2.3, uniform $\phi=\phi_c$, zero source/force, and
constant supported pigment concentration. Run the full $0\le t\le1$ cycle.

Measure:

- discrete gap volume and compatibility at every step;
- local $r_b$;
- $q_i-\alpha_i b$ for both phases;
- phase and pigment inventories;
- boundary flux;
- pressure gauge; and
- final return error after $b$ returns to one.

Pass interpretation: exact shared-flux algebra keeps $\phi$ and concentration uniform
while $q_i$ and $a_{ik}$ follow the local carrier amount. Dissipation may prevent a
general structured phase field from returning after a cycle, but this uniform fixture
has no chemical gradient and isolates the kinematics.

## 8. Test 5 — pressure compatibility and admissible history

Use the same admitted $b(t)$, uniform $\phi_c$, and zero differential force. At every
step form the pressure right side independently and retain its weighted sum before the
solve. Solve with mean-zero gauge and reconstruct $F$.

Negative control: create a distinct trace ID

$$
b_{\rm bad}(t)=b(t)+10^{-3}t
$$

in fixture units. It has nonzero global volume rate and must be rejected before pressure
iteration.

Pass interpretation: the admissible right side is mean-free and its pressure/continuity
residuals pass; the negative control returns an incompatibility reason with signed missing
volume and commits no state. “Solver converged” on the bad trace is a failure.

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

Pass interpretation: the actual update uses complete $F_1$, conserves inventory, and
creates no unsupported/cross-carrier pigment within the preregistered rule. A zero global
drift alone is insufficient.

## 12. Test 9 — fixed-gap free-energy decay

Use fixed $b=1$, $\phi_s$, zero source/nonconservative force, fixed $\Phi$, and no
pigment. Run schedule R on the time-step family.

At each accepted step measure

$$
\Delta E_h+\Delta t(D_H+D_\phi)
$$

and its decomposition into chain, Darcy, phase, and nonlinear solve residuals.

Pass interpretation: $E_h$ is nonincreasing step by step within the preregistered
decomposed residual gate, both dissipations are nonnegative, and the cumulative residual
closes. An energy-stable claim for schedule S or D requires its own proof/gate; it cannot
inherit this result.

## 13. Test 10 — moving-gap work budget

Use $\phi_s$ and the paired press/lift history, with zero source/nonconservative force.
Run the full cycle. Measure stepwise and cumulative

$$
\Delta E_h/\Delta t,
\quad D_H,\quad D_\phi,\quad
W_b=\langle\chi_b-p,\delta_tb\rangle_C,
\quad r_E,
$$

with pressure and $\chi_b$ components reported separately.

Pass interpretation: the signed reduced-model budget closes. Energy may rise while the
plates do positive formal work and need not return after the cycle because dissipation
and phase evolution are present. No physical plate-force, actuator-power, or monotonic-
actuation claim is allowed.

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

This test has three deterministic subcases:

1. In a diagnostic copy of the Test 1 input, place one nonfinite value at cell $C_{0,0}$.
   Pre-step validation must report variable, cell, and time and invoke no solver.
2. Use the incompatible gap trace from Test 5. It must fail compatibility before
   pressure iteration.
3. Run Test 9 with a deliberately insufficient declared nonlinear iteration limit. The
   step must report the final residual history as unconverged.

For every subcase, hash/identify the complete state before and after the rejected step,
verify no partial $q$, pressure-derived flux, pigment, or renderer representation was
committed, and preserve the reason code.

Pass interpretation: failure is immediate, reason-coded, provenance-complete, and
atomic. Replacing a nonfinite value, accepting an iteration-limited state, or presenting
partial output is a gate failure.

## 19. Test 16 — pressure gauge invariance

Use one admissible press/lift step from Test 10. Solve in the mean-zero gauge. Then add a
declared constant $c_p=P_r/3$ to the accepted pressure for diagnostic evaluation only.

Compare $G_hp$, $F$, $F_i$, phase residual, pigment flux, and
$-\langle p,\delta_tb\rangle_C$ before and after the shift.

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

Measure positivity, discrete volume, amplitude, maximum face slope, maximum interval
rate, rest endpoints, and declared $\delta G_b,I_c,I_t$ values.

Pass interpretation: only traces meeting all declared H admission conditions proceed.
The global expansion fails compatibility; the jump, cell-scale press/lift, and nonpositive
trace fail their respective smoothness/rate/positivity rules even if a discrete sum is
zero. Rejected traces are not automatically filtered or projected.

## 21. Cross-test sensitivity obligations

The following are independent axes, not interchangeable tuning knobs:

- grid spacing at fixed physical $\ell$;
- $\ell$ at sufficiently resolved grid;
- time step;
- nonlinear and linear tolerances;
- mobility $M$;
- gap amplitude, slope, and rate;
- stabilization $A_s$ for schedule S only;
- viscosity and density ratios; and
- pigment diffusivity and carrier support.

At least one low/nominal/high sweep per applicable axis is required before a numerical
claim, with all other physical inputs fixed. Interface-width and grid refinement cannot
be collapsed into one sweep because changing $\ell$ changes the continuum model while
changing $h$ changes its discretization.

## 22. Pass/fail report format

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
