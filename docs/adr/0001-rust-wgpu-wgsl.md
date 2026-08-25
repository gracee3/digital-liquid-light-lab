# ADR 0001: Rust, wgpu, and WGSL

Status: Accepted

Context: The lab needs native portability, explicit GPU control, and shared shader semantics.

Decision: Use Rust 1.97.1, wgpu 30.0.1, stable winit 0.30.12, and WGSL without a game engine.

Consequences: We own lifecycle and pipeline plumbing; backend portability comes with capability variation.

Alternatives: Vulkan-only, WebGPU JavaScript, or a game engine.

Reconsider when: wgpu cannot expose a required measurable capability or maintenance cost blocks research.

