# Input

Samples use monotonic nanoseconds relative to a producer-private epoch. Tilt and gravity are normalized vectors; orientation and scalar pressure are optional; acceleration, angular velocity, contacts, and named controls remain portable data. Impulses/injections are discrete actions consumed exactly once. Desktop keyboard translation is only one producer and does not leak winit types across the boundary.

