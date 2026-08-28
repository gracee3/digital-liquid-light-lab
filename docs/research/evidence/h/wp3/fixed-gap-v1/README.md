# WP3 fixed-gap CPU-oracle capsule

This capsule freezes source and canonical-result identity at
`b3146140e9b264e47e060b5be657735cc0e4f34e`. The implementation disposition is
**pending independent review**; this capsule is not acceptance authority.

The separately identified calibration controls were committed at `c153f86` before the
canonical card and result. The canonical rest solve passed with those unchanged
controls. Project-owned tests also cover pivoted/singular/nonfinite/ill-conditioned
linear systems, factors/permutation/backward error, nonlinear damping, globalization
failure, iteration cap, deterministic replay, admission gates, atomic rejection, and
the dense envelope.

Raw evidence remains untracked beneath `target/h-research/evidence/`. No GPU, desktop,
shader, moving-gap, manufactured-convergence, performance, or production claim is
contained here.
