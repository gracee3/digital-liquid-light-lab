# Dependency and license audit

`glam = 0.33.6` is pinned exactly with default features disabled and only `std` enabled. Cargo's resolved feature tree confirms `glam feature "std"` and no default feature. glam is dual licensed MIT OR Apache-2.0. It supplies finite right-handed view and WebGPU/DirectX `[0,1]` depth projection matrices; no math types cross the simulation/render boundary.
