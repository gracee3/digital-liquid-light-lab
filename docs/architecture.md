# Architecture

The CPU owns configuration, window lifecycle, monotonic input snapshots, the fixed-step accumulator, command encoding, and diagnostics. The GPU owns render resources now and will own all evolving solver fields later. Routine simulation readback is prohibited: explicit diagnostics and exports must justify synchronization.

Simulation time advances in profile-selected fixed increments independent of redraw cadence. Catch-up is bounded; interpolation retains the fractional remainder; excessive backlog is discarded and logged. `SimulationBackend` returns a GPU-object-free representation. The renderer consumes that representation and a target view, and cannot observe input or advance state.

The bootstrap analytic representation proves those seams only. Evolution can add Grid2D, HeightField2D, VolumeField3D, or ParticleGrid3D transports without making the renderer own simulation. Portable limits and explicit capability logs guard wgpu backends. Mobile profiles reduce dimensions, rate, precision, pressure, and optics work. FLIP/APIC and full volumetric work remain research paths, not commitments.

