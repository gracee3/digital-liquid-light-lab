# WP3 fixed-gap CPU oracle implementation record

Status: **implemented; calibration controls frozen; canonical evidence pending**

Date: 2026-08-28

WP3 adds a disposable, serial `f64` dense linear wrapper, damped-Newton driver, and
atomic fixed-gap Schedule R oracle inside `liquid-light-h-research`. It is not a GPU or
production solver, performance backend, or benchmark.

## Contracts

- `h-dense-linear-result-v1` exposes the row permutation, dense L/U factors, pivots,
  pivot ratio, labeled max-|U|/max-|A| growth heuristic, recomputed residual,
  normalized backward error, solution norm, and explicit `condition=not-computed`.
  Only `Admissible` contains a solution.
- The wrapper sets and verifies `faer::Par::Seq`. The resolved dependency graph has no
  Rayon, sparse, random, or NPY feature.
- `h-damped-newton-result-v1` solves the scaled system, maps the update through declared
  variable scales, uses merit only for globalization, and visits `1,1/2,...` through
  the card cap. Its Armijo rule is the serialized
  `phi_trial <= phi_base - c alpha ||R_hat||^2`.
- Residual and scaled-update block criteria are both required. FD, linear,
  globalization, stagnation, iteration-cap, and nonfinite failures remain distinct.
- `h-fixed-gap-oracle-v1` admits no solved run outside `nx<=16`, `ny<=16`, `N<=256`.
  A checkpoint is materialized only after residual, inventory, energy, gauge, and
  evidence gates pass; failure returns no checkpoint and cannot mutate the old card.

## Calibration boundary

`wp3-calibration-rest-v1` is the separately identified calibration card. Its explicit
linear, Newton, FD, Armijo, stagnation, residual/update, energy, and work caps are
frozen in this implementation commit before any canonical card result is generated.
They are bounded project engineering controls, not universal guarantees, and will not
be retuned after a desired canonical outcome is observed.

Tests independently cover pivoted/singular/nonfinite/ratio-rejected systems, factor and
permutation exposure, backward error, an analytic nonlinear root, failed globalization,
linear failure, iteration cap, deterministic replay, rest and displaced initial states,
atomic rejection, fixed-gap inventory/energy/gauge anchors, and envelope rejection.
Moving gap, manufactured convergence, GPU, desktop, renderer, pigment, optics, and
performance remain deferred.
