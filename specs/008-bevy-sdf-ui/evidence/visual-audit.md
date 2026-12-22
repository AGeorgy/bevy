# Field and image audit

All builds used native macOS debug, Forge and the original target/debug on Apple M1 Pro. The GPU captures use Metal. This is a working-renderer check. The stress application and independent acceptance review are still outstanding.

## Inspect fields and modifiers

Open V in the showcase. D cycles through paint, contour bands, local distance, screen-axis maximum distance, direction, magnitude, bounds and a pointer probe. M cycles offset plus shell, repeated bands, wave, twist and mirrored perimeter copies. The same entity keeps its paint while the field view changes. These shortcuts are scoped to this page.

Distance is displayed as grayscale with zero at mid-gray and limits at ±16. Direction is encoded in red and green. Magenta means the sample is singular or the requested representation is unavailable. Green and orange boxes show geometric and painted extents. A white segment connects the pointer to a projected contour. The refined probe uses green for a bounded result and amber when the requested precision is unresolved. The probe does not invent a nearest point for a discontinuous field.

Finite repetitions retain every explicit placement. Compare the first two copies of radius 1 with a third of radius 14 in audit-04a. Both the original and mirrored arrangements returned 2 at a point 4 units from the first center. The unbounded grid, one-sided row, reflected grid and polar domain modifiers fold coordinates. Use explicit placements for varying sizes and offsets. Arbitrary discontinuities and cell overlap are not certified by the fold.

The bounded probe checks a local variation bound before excluding a square. Opposite signs give a crossing bracket. A square with matching corner signs alone is never excluded. Precision failure is explicit for unsupported base fields, discontinuous folds and unverified search extents. This is a CPU probe. General implicit field refinement inside the GPU stroke path remains open.

## Dedicated surfaces

A view with blur or bloom uses a full-target RGBA16Float array. Each filtered result has its own source pass. The source keeps the complete postfix expression and shaded premultiplied surface. It leaves out ancestor clips, group opacity, masks on the final color and drop shadows. The composite pass reads those isolated layers with a Gaussian kernel, handles off-target samples analytically, then applies the remaining effects and destination compositing. A view with no filtered surface keeps the direct path. Pending pipelines cannot reuse stale surfaces. The untuned allocation grows with the number of filtered results and the target resolution. It does not establish a performance or memory budget.

## Reproduce the reference comparisons

From the repository root, run

```sh
export CARGO_TARGET_DIR="$PWD/target" WGPU_BACKEND=metal
docs/agents/sdf-forge build -p bevy_sdf_ui_render --example sdf_reference
docs/agents/sdf-forge build --manifest-path specs/008-bevy-sdf-ui/verification/features/Cargo.toml --features drawing --example sdf_ui_showcase
python3 -B specs/008-bevy-sdf-ui/verification/compare_audits.py --frame 0 17
python3 -B specs/008-bevy-sdf-ui/verification/compare_audits.py --size 192 --frame 31
```

The script prints the temporary output directory. Its self-contained report.html supports switching cases and frames and inspecting raw linear bytes at the pointer. The preview shows those bytes directly. Each binary accepts `--capture-v1 CASE --size WxH --frame J`, with J/60 seconds as the phase. DUMP must name a new absolute file. Invalid cases, malformed sizes, missing paths, duplicate outputs and incomplete readbacks fail. Capture arguments select audit scenes only. The stress scene names are pending the stress application.

The reference uses independent f64 geometry and paint in tests/support/oracle.rs, sharing only capture transport with the candidate. It uses interval contraction for the quadratic and an explicit exposed-arc construction for the inset. The candidate builds Bevy entities and reads actual RGBA8 bytes. The two programs produce one frame apiece without shared geometry evaluators.

| Group | Cases | Coverage |
| --- | --- | --- |
| Fields | 01–03 | Smooth union, rotated maximum-axis square, quadratic arch |
| Repetition | 04a and 04b | Moving variable disks, displaced repeating bands |
| Boolean and AA | 05–08 | Union inset, perpendicular XOR, cubic smoothing, linear edge ramp |
| Appearance | 09–11 | Weak light sum, moving lens, translucent crossing |
| Detail | 12–15 | Oblique chamfer, moving shadow blocker, clipped dashes, two-minimum quadratic |

All 16 pairs at 256² for each of frames 0 and 17 and all 16 at 192² for frame 31 matched exactly. The script allows one byte of channel difference, reports the maximum separately and fails on larger errors. Static scenes repeat at the requested phases. The variable-copy, wave, lens, chamfer, blocker and dash fixtures change with time. These checks cover 48 selected pairs, not every parameter, every pixel format or every animation frame. The numerical tests and captured pixels serve different purposes. This evidence does not certify the complete gallery against independent references.

## Remaining evidence

The on-screen direction and magnitude views include a sampled derivative path. CPU probes independently expose analytic gradients and explicit ties. Neither path establishes a complete analytic GPU derivative implementation for every nested or deformed field. General implicit full-frame stroke refinement, all edge configurations in the gallery, and all storyboard variations of each audit remain open. The reference images are targeted examples, including a rounded rectangle for the lens and a hard blocker for occlusion. They do not replace the complete requirements matrix, independent motion review or device coverage. Tasks with unfinished criteria remain unchecked.
