# Input

Samples use monotonic nanoseconds relative to a producer-private epoch. Tilt and gravity are normalized vectors; orientation and scalar pressure are optional; acceleration, angular velocity, contacts, and named controls remain portable data. Impulses/injections are discrete actions consumed exactly once. Desktop keyboard translation is only one producer and does not leak winit types across the boundary.

The backward-compatible optional pointer sample carries normalized position, accumulated normalized delta, and primary-button state. Coordinates are right-positive/up-positive. The desktop host converts physical cursor positions against the logical viewport and divides accumulated motion across scheduled fixed steps without loss. Primary release, focus loss, and cursor exit cancel dragging. Waypipe forwards these standard Wayland window events through SSH; no separate input service exists.
