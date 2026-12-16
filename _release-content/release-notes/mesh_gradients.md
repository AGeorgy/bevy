---
title: Mesh gradients
authors: ["@AGeorgy"]
pull_requests: []
---

Bevy UI now supports mesh gradients, which are smooth two-dimensional color surfaces controlled by a grid of colored points. Shifting a point alters the shape of the color transitions, rendering mesh gradients useful for animated backgrounds and borders.

You can create a `MeshGradient` from row-major `MeshGradientPoint` values and apply it in a `BackgroundGradient` or `BorderGradient`. Mesh gradients combine with existing gradient layers and support rounded corners, clipping, transparency, and UI transforms.

Grids range from 2×2 to 16×16. `MeshGradient::new` and `MeshGradient::from_colors` infer the dimensions from fixed-size rows. For runtime grids, `MeshGradient::try_from_vec` checks the dimensions and point count. You can edit points directly through `point_mut` or `points_mut`. Points can coincide or cross to create folds and sharp color transitions. The renderer skips a layer with unusable numeric values until you correct them.

Surface positions are evaluated on the GPU based on the control points. Adaptive tessellation automatically adjusts each patch according to its curvature and physical size on the screen. The default color path interpolates linear RGB at vertices to minimize fragment work, whereas `MeshGradientColorInterpolation::Bicubic` evaluates a smoother color surface per fragment. All existing UI gradient color spaces, including their short and long hue paths, are supported. The renderer utilizes uniform buffers and standard vertex and fragment shaders, including on WebGL2.

The `mesh_gradient` example offers draggable colored points, RGBA editing, grid presets, reset and animation controls, and synchronized background and border previews. The `gradients` example includes a compact mesh preview, and `many_gradients --mesh --animate` tests animated mesh gradients at scale.
