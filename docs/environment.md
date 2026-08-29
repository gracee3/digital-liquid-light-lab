# Environment and diagnostics

`WGPU_BACKEND`, `WGPU_ADAPTER_NAME`, and `WGPU_POWER_PREF` are honored by wgpu. An automatically selected CPU adapter is rejected; explicitly selecting one permits startup with a prominent warning. Logs capture adapter/backend/device/driver data, surface formats, enabled features, timestamp-query support, and relevant limits.

`just doctor` prints toolchain versions and reports `nvidia-smi` and `vulkaninfo --summary` when installed. Their absence is a notice. Wayland, X11, Vulkan, Metal, and DX12 portability comes through winit/wgpu, but each claimed platform still requires measured acceptance.

Waypipe 0.11.x is the intended SSH-contained remote presentation path. The application rejects automatically selected CPU/software adapters and logs adapter name, backend, type, vendor/device IDs, driver, surface format, present mode, and limits. Direct Ethernet and Tailscale observations are environment-specific measurements, never performance guarantees. See the README for launch commands.
