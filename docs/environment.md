# Environment and diagnostics

`WGPU_BACKEND`, `WGPU_ADAPTER_NAME`, and `WGPU_POWER_PREF` are honored by wgpu. An automatically selected CPU adapter is rejected; explicitly selecting one permits startup with a prominent warning. Logs capture adapter/backend/device/driver data, surface formats, enabled features, timestamp-query support, and relevant limits.

`just doctor` prints toolchain versions and reports `nvidia-smi` and `vulkaninfo --summary` when installed. Their absence is a notice. Wayland, X11, Vulkan, Metal, and DX12 portability comes through winit/wgpu, but each claimed platform still requires measured acceptance.

