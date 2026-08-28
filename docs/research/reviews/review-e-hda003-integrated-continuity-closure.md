# Review E: HDA-003 Integrated-Continuity Closure

Status: **independent targeted numerical review; documentation evidence only**

Review baseline: `c8d32e1b77ec38b599ce5e3cf90c76dda5490f3a`

Source branch: `planning/h-integrated-continuity-correction`

Review branch: `review/hda003-integrated-continuity-closure`

Review date: 2026-08-28

Finding under review: **HDA-003 only**

HDA-003 disposition: **`CLOSED`**

This review tests whether the integrated-volume correction closes the one finding left
partial by [Review D](review-d-h-discrete-correction-closure.md). It does not reopen the
five findings Review D closed, correct the specification, or authorize implementation,
production-solver selection, arithmetic or GPU-layout selection, performance claims,
visual scoring, or an H/M comparison.

## 1. Independence, inputs, and preflight

The review began in a new isolated worktree at the exact baseline above. `HEAD`, the
source branch, and the requested baseline all resolved to the same commit. The tracked
worktree and index were clean before review authoring.

The repository and prospective build output are on `/dev/nvme0n1p4`. Initial preflight
reported 39,072,680 KiB (about 37.3 GiB) available and 7,169,024 free inodes, exceeding
the required 5 GiB validation floor. Nothing was deleted to create space.

The controlling inputs were read in full:

- [Review C](review-c-h-discrete-numerics.md), especially HDA-003;
- [Review D](review-d-h-discrete-correction-closure.md), especially DCC-001;
- the [correction record](../numerics/h-discrete-audit-correction-record.md);
- [state and operators](../numerics/h-discrete-state-and-operators.md);
- [time coupling and solves](../numerics/h-time-coupling-and-solves.md);
- [invariants and gates](../numerics/h-discrete-invariants-and-gates.md);
- [reference tests](../numerics/h-reference-test-specification.md); and
- the [readiness review](../numerics/h-discrete-readiness-review.md).

I also read the complete eight-file diff from
`1e28842b6553dd73f5fb3771af334353dd1b534b` through the review baseline. The diff
changes the five numerical specification documents, the correction record, README, and
roadmap; it contains no implementation or continuum edit.

Before authoring, the preserved evidence had these identities:

| Preserved input | Git blob | SHA-256 |
| --- | --- | --- |
| Review C | `1c4d399e71ed5394577fabac3380edda232faad5` | `31dbaffe2ec7b8560faf763450d68228322108fb0f04db40f6d5fcae1a6b1f19` |
| Review D | `84a95085939c9e78af89a6f55d6063c991b702da` | `35c383f1d83e584275a85548b8e3e92d5baff118e53da01e17b52a0798adf5bf` |
| Correction record | `c95d4b227fde95439aa2c65922dcb75bf2ca92d8` | `4bfd03210abe4d91cd7db828aa7e959b0ac8ff75e95d4fc25cdcb3e676340f14` |
| Candidate M continuum specification | `c248d40d13e20839e27d0c452f9962ec3fb56c56` | `32161a44a9f2cef2a3c8edb2522696e3e43bcf9639776376859af4b82e9a8c89` |

No external result is needed to decide this finding. The closure rests on the corrected
finite-volume definitions, exact algebra, and independently reproduced binary64
arithmetic. No literature claim is extended by this review.

## 2. Governing system reconstructed independently

### 2.1 Unknowns and equation count

Schedule R retains the independent nonlinear unknown

$$
x=(q_1^{n+1},\overline\mu^Q,p,\lambda_p)\in\mathbb R^{3N+1}.
$$

The residual retains exactly:

| Block | Rows | Physical units |
| --- | ---: | --- |
| Chemical-potential/discrete-gradient relation $R_\mu$ | $N$ | Pa |
| Conservative Phase 1 balance $R_q$ | $N$ | $\mathrm{m\,s^{-1}}$ |
| Integrated bordered continuity $R_b^V$ | $N$ | $\mathrm{m^3}$ |
| Area-weighted pressure gauge $R_g$ | 1 | $\mathrm{Pa\,m^2}$ |
| **Total** | **$3N+1$** | block-scaled only for diagnostics |

No continuity row is removed. The scalar $\lambda_p$ is the additional unknown paired
with the one gauge row, so the gauge does not overconstrain the pressure field.

For HDA-003, the prescribed quantities are $\Delta t_n>0$, the admitted endpoint gap
record, its stored certified $\Delta V_C^n$, sources and forcing at their Schedule R time
levels, and accepted prior state. Gap fraction, face coefficients, $F_f^m$, face volume
rate, and time-integrated face volume are derived from a nonlinear candidate. Neither a
cell gap-rate array nor a separately reconstructed pressure compatibility vector is an
independent or derived assembly input.

### 2.2 The only normative continuity residual

For the one Schedule R total areal flux $F_f^m$,

$$
\mathcal F_f^m=A_fF_f^m,
\qquad
\Delta\mathcal V_f^m=\Delta t_n\mathcal F_f^m.
$$

The authoritative physical residual is

$$
\boxed{
R_C^{\rm cont}
=\Delta V_C^n
+\sum_{f\subset\partial C}s_{Cf}\Delta\mathcal V_f^m
=0.
}
$$

Its units close without a hidden conversion:

| Quantity | Units |
| --- | --- |
| $\Delta V_C=|C|(b_C^{n+1}-b_C^n)$ | $\mathrm{m^3}$ |
| $F_f$ | $\mathrm{m^2\,s^{-1}}$ |
| $A_fF_f=\mathcal F_f$ | $\mathrm{m^3\,s^{-1}}$ |
| $\Delta t_n\mathcal F_f=\Delta\mathcal V_f$ | $\mathrm{m^3}$ |
| $\Delta t_n|C|\lambda_p$ | $\mathrm{m^3}$ because $\lambda_p$ has units $\mathrm{m\,s^{-1}}$ |

Schedule R adds the border without changing the physical equation:

$$
\boxed{
(R_b^V)_C
=R_C^{\rm cont}+\Delta t_n|C|\lambda_p.
}
$$

Residual normalization may apply $M_C^{-1}$ and declared physical scales to measure
convergence. It does not replace, divide, or modify this volume-unit governing row.

### 2.3 One face object and one total flux

Each interior $F_f^m$ is evaluated once. Its $\mathcal F_f^m$ and
$\Delta\mathcal V_f^m$ are also formed once. The two adjacent cell rows reference that
same time-integrated value with $s_{C^-f}=+1$ and $s_{C^+f}=-1$. Every closed perimeter
face stores exact zero. The Phase 1 equation uses the same $F_f^m$ in

$$
\delta_tq_1+D_h(\widehat\phi^mF^m+j^m)=S_1^m.
$$

Thus the correction changes neither the shared-flux coupling nor the phase equation. It
only changes how the continuity/pressure rows consume the already shared total flux.

### 2.4 Normative data path

The complete admissible path is:

```text
performer command and paired-compensation manifest
-> proposed cell-volume changes and raw trace ID
-> predeclared dependent cell
-> stored nondependent Delta V values
-> deterministic nondependent reduction S-dagger
-> stored dependent Delta V = -S-dagger
-> dependent-last stored-volume certificate and admitted trace ID
-> once-formed endpoint gap
-> positivity and smooth/slow-history admission
-> one shared Delta mathcal V per face
-> integrated continuity residual
-> bordered nonlinear solve
```

This is the same trace reconstructed in Review D through the admission checks, followed
by the corrected integrated assembly. The dependent cell is fixed before trace
construction. A failed endpoint, positivity, slope, amplitude, rate, or shallow/slow
check rejects the trace; it does not move the dependent cell or modify the actuation.

The specification contains no alternative authoritative path through a reconstructed
gap derivative, per-cell division, divide/remultiply transform, per-cell face
re-evaluation, or pressure-only compatibility array. Optimized or preconditioned
assembly must demonstrate equivalence to the stored-increment, shared-face reference
ordering.

## 3. Exhaustive rate-form occurrence audit

I searched every document changed by the correction for $\delta_tb$, `Delta V` divided
by `Delta t`, “gap rate,” “rate form,” “rate array,” “volume rate,” and equivalent
wording. Every remaining occurrence falls into the following declared class:

| Corrected document and occurrence | Classification | Can feed continuity or pressure assembly? |
| --- | --- | --- |
| State sections 2 and 8.1: $\delta_tb=\Delta V/(|C|\Delta t)$ and gap-rate gates | Derived admission/reporting diagnostic from the certified record | No; the text says non-authoritative and forbids reconstruction |
| State section 8.2: rate-form pressure equation and its compatibility condition | Explanatory real-algebra form immediately preceding the normative integrated block | No; it is explicitly labeled explanatory |
| State sections 8.1–8.2: references to cell rates, divide/remultiply, and rounded rates | Prohibitions and failure conditions | No |
| State sections 2 and 8.2: $\mathcal F=A_fF_f$ | Authoritative **face** volume rate, formed once before common time integration | Yes, only through the shared $\Delta\mathcal V_f$ object; this is not a cell gap-rate array |
| Time sections 1 and 3.2: definition of $\delta_tb$ | Derived admission/post-solve quantity and explicit non-input | No |
| Time sections 2–3 and schedules C/D/S: continuity equations | Integrated $\Delta V+\mathcal B_{\Delta t}F=0$ in every displayed schedule | Yes, in volume units only |
| Time sections 3.2, 3.6, 9, and 10: cell-rate references | Prohibitions, completed-scalar power reporting, reference scales, or deterministic checks | No |
| Time phase equations using $\delta_tq_i$ | The unchanged conservative **phase** rate equation, not gap compatibility | Not as a gap/pressure input |
| Invariants 1–3: $\delta_tb+D_hF=0$ in phase-closure algebra | Derived interpretation obtained after the integrated equation; used to show the complementary phase balance | No separate array is assembled |
| Invariant 9 and fixed-gap reduction: $\delta_tb=0$ and $\langle p,\delta_tb\rangle$ | Fixed-gap proof shorthand where the gap increment is identically zero | No moving-gap pressure input |
| Invariants 10 and 14: gap-rate and power references | Admission diagnostic or division of a completed scalar work value | No |
| Tests 5, 10, 16, and 19 | Explicit negative controls, prohibited witness, or completed-scalar power diagnostics | No |
| Test 18 continuum $b_t$ and $e_{b,\rm oracle}^{\rm rate}$ | Independent manufactured-continuum oracle diagnostic | No; the test expressly forbids feeding it to pressure assembly |
| Readiness review and correction record | Historical description of DCC-001 and explicit statements that the path is removed | No |
| README and roadmap | No continuity rate equation | Not applicable |

The search therefore found no surviving normative cellwise
$\Delta V_C/\Delta t_n$ input to pressure or continuity assembly. The only normative
continuity residual is the integrated-volume residual in section 2.2 above.

## 4. Compatibility proof

### 4.1 Stored-volume certificate

Let the predeclared dependent cell be $C^\dagger$. The trace compiler deterministically
reduces all nondependent stored increments to $S^\dagger$, stores

$$
\Delta V_{C^\dagger}=-S^\dagger,
$$

and adds that value last. The authoritative stored representation therefore has the
certificate

$$
\sum_C\Delta V_C=S^\dagger+(-S^\dagger)=0.
$$

The endpoint divides each certified cell volume by its own cell area only after this
certificate; the pressure residual consumes the original stored volumes. The
construction therefore also remains meaningful if cell areas differ, although the
current specified grid is uniform.

### 4.2 Face cancellation and global continuity

Summing the physical integrated rows gives

$$
\begin{aligned}
\sum_CR_C^{\rm cont}
&=\sum_C\Delta V_C
+\sum_{f\in\mathcal F_{\rm int}}
  \left(\Delta\mathcal V_f-\Delta\mathcal V_f\right)
+\sum_{f\subset\partial\Omega}0\\
&=0.
\end{aligned}
$$

The proof receives all seven required premises:

1. the dependent-last certificate covers the actual stored $\Delta V$ array;
2. one $\Delta\mathcal V_f$ object exists per interior face;
3. adjacent rows use opposite orientation signs;
4. every external face value is exact zero;
5. neither adjacent cell recomputes its face value;
6. the complete step uses one common $\Delta t_n$ when forming face-time volumes; and
7. the active face graph is connected, consistent with the declared one-dimensional
   pressure nullspace.

This is an algebraic and topological certificate for the authoritative representation.
It is not a claim that an arbitrary later reduction of already materialized cell rows
must be bitwise zero.

### 4.3 Four distinct floating-point quantities

The correction now separates four objects that Review D found conflated:

| Object | Meaning | Acceptance role |
| --- | --- | --- |
| Stored-volume certificate | Dependent-last identity over the exact stored $\Delta V$ values | Boolean trace-admission predicate |
| Shared-face assembly certificate | Object/sign/boundary identity over the exact inputs referenced by pressure rows | Boolean pre-solve assembly predicate |
| Materialized-row reduction | Deterministic numerical sum after local row arithmetic | Measured floating assembly diagnostic with a later calibrated envelope |
| Nonlinear residual and $\lambda_p$ | Numerical evidence from the bordered solve | Separate convergence/failure predicates |

An implementation must reject before the solve if either exact structural certificate
fails. It must also report the materialized pressure-right-side reduction, but cannot
change $b$, $\Delta V$, a face value, or the gauge to make that diagnostic vanish. No
universal tolerance is asserted before arithmetic and solver choices exist.

## 5. Pressure block and gauge

With $M_C=\operatorname{diag}(|C|)$ and the integrated incidence operator
$\mathcal B_{\Delta t_n}$, the pressure definitions are

$$
\widetilde A_{K,h}^{\Delta V}
=-\mathcal B_{\Delta t_n}(K_f^mG_h),
$$

$$
\widetilde r^{\Delta V}
=-\Delta V^n
+\mathcal B_{\Delta t_n}
 \left[K_f^m(\widehat\phi_f^mG_h\overline\mu^Q-f^m)\right].
$$

The bordered block is

$$
\boxed{
\begin{bmatrix}
\widetilde A_{K,h}^{\Delta V}&\Delta t_nM_C\mathbf1\\
\mathbf1^TM_C&0
\end{bmatrix}
\begin{bmatrix}p^m\\\lambda_p\end{bmatrix}
=
\begin{bmatrix}\widetilde r^{\Delta V}\\0\end{bmatrix}.
}
$$

Every upper row has volume units; the lower row retains the area-weighted mean-zero
gauge $\mathbf1^TM_Cp=0$. Relative to the former rate block, the complete upper block,
right side, and multiplier column are multiplied by the same positive scalar
$\Delta t_n$. The lower gauge is unchanged. This row scaling preserves the solution,
nullspace, equation count, and gauge meaning.

The shared-face certificate gives

$$
\mathbf1^T\widetilde A_{K,h}^{\Delta V}=0,
\qquad
\mathbf1^T\widetilde r^{\Delta V}=0.
$$

Summing all upper rows therefore yields

$$
\Delta t_n\lambda_p\,\mathbf1^TM_C\mathbf1
=\Delta t_n\lambda_p|\Omega|=0.
$$

Since $\Delta t_n>0$ and $|\Omega|>0$, exact compatibility implies
$\lambda_p=0$. A computed nonzero multiplier remains separately measured evidence of
assembly or solve error; it is not leakage, a trace correction, or a way to conceal an
inadmissible command.

## 6. Independent three-cell regression

### 6.1 Stored certificate and prohibited rate path

I independently evaluated the Test 19 binary64 construction with Ruby 3.3.8 and checked
it again with Python 3.14.4. Taking $V_a=T_r=1$ for the dimensionless arithmetic gives

```text
Delta V_1       = 0x1.999999999999ap-4
Delta V_2       = 0x1.999999999999ap-3
S-dagger        = 0x1.3333333333334p-2
Delta V_dagger  = -0x1.3333333333334p-2
dependent-last  = 0x0.0p+0
```

The independently divided rates reproduce the required defects exactly:

| $\Delta t/T_r$ | Three rounded rates in $V_a/T_r$ | Reduced defect |
| --- | --- | --- |
| `0x1.999999999999ap-4` ($0.1$) | $1$, $2$, $-3.0000000000000004$ | `-0x1.0000000000000p-51` = $-2^{-51}$ |
| `0x1.1111111111111p-6` ($1/60$) | $6$, $12$, $-18.000000000000004$ | `-0x1.0000000000000p-48` = $-2^{-48}$ |

This reproduces the original defect: a stored zero-sum volume certificate need not
survive independent cellwise division. The corrected assembly never consumes either
rate array.

### 6.2 Shared-face integrated path

For the two nonzero face rates

$$
\mathcal G_{12}=0.25V_a/T_r,
\qquad
\mathcal G_{2\dagger}=-0.375V_a/T_r,
$$

each $g_f=\operatorname{fl}(\Delta t\mathcal G_f)$ is formed once. The materialized
non-pressure rows are exactly the declared

$$
\begin{bmatrix}
-\Delta V_1+g_{12}\\
-\Delta V_2-g_{12}+g_{2\dagger}\\
-\Delta V_\dagger-g_{2\dagger}
\end{bmatrix}.
$$

The stored-object certificate is zero at both time steps:

$$
-(S^\dagger-S^\dagger)
+(g_{12}-g_{12})
+(g_{2\dagger}-g_{2\dagger})=0.
$$

The two internal face values are nonzero, are reused with opposite signs, and all
external faces are exact zero. No gap or local increment is changed. Test 19 requires
the integrated bordered preflight and solve, hashes the unchanged physical records,
separates row roundoff from solver tolerance and $\lambda_p$, and fails if a cellwise
division path is reintroduced. It is a normative HDA-003 regression linked from the
correction record and readiness evidence; it does not replace the broader pressure and
trace gates.

### 6.3 Non-blocking reduction-tree clarification

The two required rate defects above reproduce exactly. I found one narrower ambiguity in
the separately reported materialized-row example. Test 19 says that rows are evaluated
left to right and “reduced in $(C_1,C_2,C^\dagger)$ order,” then reports
$-2^{-56}V_a$ for $\Delta t=1/60$. With the displayed row evaluation:

- a left fold $((r_1+r_2)+r_\dagger)$ gives exact `0x0.0p+0`;
- a right-associated ordered tree $r_1+(r_2+r_\dagger)$ gives the documented
  `-0x1.0000000000000p-56`;
- both trees give exact zero at $\Delta t=0.1$.

Thus the documented $-2^{-56}$ is reproducible, but only the leaf order—not the
association—is explicit in that sentence. This does not affect HDA-003 closure: the
quantity is deliberately non-authoritative, both exact certificates remain zero, the
$-2^{-51}$ and $-2^{-48}$ defect controls are unaffected, and the determinism contract
already requires the eventual run card to name its reduction tree. The Test 19 run card
should record the chosen parenthesization before execution; changing that diagnostic
tree must never change physical state or compatibility. This is a non-blocking fixture
clarification, not a compatibility, pressure, or readiness defect.

## 7. Ten closure questions

1. **Is the exact stored-volume certificate authoritative? — Yes.** The dependent-last
   stored $\Delta V$ certificate is a Boolean admission predicate and supplies the
   actual pressure/continuity inputs.
2. **Is continuity assembled entirely in per-step volume units? — Yes.** Every term in
   $R_C^{\rm cont}$ and $R_b^V$ has units $\mathrm{m^3}$.
3. **Is each time-integrated face flux computed once and shared? — Yes.** One
   $\Delta\mathcal V_f=\Delta tA_fF_f$ object is referenced by both adjacent rows.
4. **Is every external face exactly closed? — Yes.** Boundary face-time volumes are
   exact zero by construction.
5. **Has every authoritative $\Delta V/\Delta t$ path been removed? — Yes.** Remaining
   cell-rate occurrences are explicitly diagnostic, explanatory, historical, or
   prohibited.
6. **Does pressure assembly consume the same integrated representation? — Yes.** Its
   right side uses stored $-\Delta V$ and the same shared integrated face objects; no
   pressure-specific rate vector exists.
7. **Is the bordered gauge system still square and compatible? — Yes.** It retains
   $3N+1$ unknowns and rows, all continuity equations, one scalar gauge, and a uniformly
   scaled upper block; exact compatibility implies $\lambda_p=0$.
8. **Does the regression expose the original defect? — Yes.** The prohibited rate
   arrays give exactly $-2^{-51}$ at $\Delta t=0.1$ and $-2^{-48}$ at $1/60$, while the
   integrated structural certificate remains zero.
9. **Are later floating residuals reported without changing physical state? — Yes.**
   Materialized-row reduction, nonlinear residuals, and $\lambda_p$ are separate
   diagnostics/failure evidence; no repair of $b$ or $\Delta V$ is allowed.
10. **Does any remaining issue prevent disposable implementation planning? — No.** The
    diagnostic reduction-tree association noted in section 6.3 must be recorded in the
    future run card, but it neither changes the governing residual nor leaves an
    implementation-planning ambiguity in the physical system.

## 8. Closure determination

HDA-003 is **`CLOSED`**. The correction satisfies Review D's bounded follow-up:

- the pressure/continuity representation consumes certified volumes without per-cell
  time division;
- common time scaling and paired face insertion are normative;
- structural compatibility and materialized numerical evidence are both defined and
  kept distinct; and
- Test 19 exercises the exact defect with two awkward non-power-of-two time steps.

The correction record's `CORRECTED-PENDING-TARGETED-VERIFICATION` entry points to the
actual normative equations and regression. This review supplies that targeted
verification; it does not edit the record.

## 9. Validation and preservation

Final repository checks produced the following evidence:

- the capacity recheck immediately before validation reported 39,063,172 KiB available
  and 7,168,917 free inodes on `/dev/nvme0n1p4`, still above the 5 GiB floor;
- all eight relative Markdown targets resolve, and this review introduces no fragment
  link requiring anchor resolution;
- staged and baseline-relative `git diff --check` completed without error;
- `just validate` passed `cargo fmt --all --check`, `cargo check --workspace
  --all-targets`, all workspace unit and documentation tests, and
  `cargo clippy --workspace --all-targets -- -D warnings`;
- the baseline-to-review diff contains exactly this new review path; and
- Review C, Review D, the correction record, Candidate M, every other historical review,
  code, shaders, manifests, dependencies, assets, build configuration, and JPEGs have no
  baseline-relative change. The four explicit preservation hashes in section 1 remained
  identical after validation.

## 10. Formal conclusion

**HDA-003 is closed; all required discrete-specification corrections are closed, and Candidate H is ready for disposable implementation planning.**

This conclusion authorizes only the planning-readiness status that Review C made
conditional on the six bounded specification corrections. It does not authorize
implementation itself, production selection, an arithmetic or GPU-layout choice,
performance claims, visual scoring, or an H/M comparison.
