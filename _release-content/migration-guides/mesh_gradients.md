---
title: Mesh gradients in Bevy UI
pull_requests: []
---

`bevy::ui::Gradient` now includes `Gradient::Mesh(MeshGradient)` for two-dimensional gradients defined by a grid of colored points.

- Add a `Gradient::Mesh(mesh)` arm to exhaustive matches on `Gradient`. Use `mesh.points()` to access the points in row-major order.
- If an existing wildcard arm already handles unsupported gradients, no change is required.
- Existing linear, radial, and conic gradient constructors are unchanged.

Mesh gradients have no color stops. For `Gradient::Mesh`, `is_empty()` always returns `false` and `get_single()` always returns `None`, even when every point has the same color.
