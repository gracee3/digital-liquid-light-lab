# ADR 0006: interactive kinematic plate preview

Status: accepted for this vertical slice.

## Decision

Add an optional typed pointer sample and an `InteractivePlateBackend` behind the existing simulation boundary. The desktop host accumulates standard window events and distributes normalized motion over fixed updates. The renderer consumes an interpolated pitch/yaw representation and draws an indexed 1.6×1.0 two-triangle plate with a right-handed camera, WebGPU depth projection, and procedural diagnostic UV shading. The analytic preview remains selectable.

Full normalized drag maps to π radians. Pitch clamps at ±70°, yaw wraps, angular speed caps at 8 rad/s, and release damps exponentially at 3.5 s⁻¹. These constants define deterministic interaction, not material physics.

## Consequences

Waypipe can carry frames and input through existing SSH without a new service or port. This preview contains no field texture, compute pass, fluid solve, physical lighting, cursor locking, multi-GPU work, Candidate H replay, benchmark, or WP7 conformance claim.
