# Performance protocol

A **target** is a desired budget. A **hypothesis** predicts behavior before evidence. A **measured result** records an observed value with reproducible provenance. Never substitute one for another.

| Scenario | Target | Hypothesis | Measured result |
|---|---:|---|---|
| Desktop reference on RTX 3090 | 120 simulation Hz | A GPU-resident 2D slice can approach the budget | |
| Mobile balanced | 60 simulation Hz | Reduced precision/dimensions may fit a mobile envelope | |

Future results must record commit, dirty state, timestamp, OS/kernel, CPU, adapter/vendor/device, driver, backend, wgpu version, profile/material/scene hashes, resolution, warm-up, sample count, per-pass timestamp queries, median/p95/p99 GPU time, CPU frame time, render time, memory estimate, thermal/power state, and anomalies. The current analytic preview is not a benchmark.

