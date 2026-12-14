# Validate radial gradient focal points

## Observe rendered output

From the repository root, run `cargo run --example radial_gradient`. Hold the left mouse button and move inside either right-hand shape. Its highlight follows the pointer while the outline and left-hand reference stay fixed. Moving outside stops updates to that shape. Press R to restore centered lighting.

For rim contact and exterior requests, use the `containment_and_recovery` renderer test and the [offscreen `fractional_ellipse_rim_color` test](#automated-image-comparison). Both supply offsets directly, bypassing pointer hit testing.

## Manual lighting review

SC-002 requires a human judgment in addition to the automated midpoint tests.

1. Show the reviewer only the unmarked image, with both shapes fully visible and no labels, pointer or guides. Use the original 1440 × 640 capture at `target/focal/review/lighting.png` if available.
2. Ask “Where is the white highlight relative to each shape’s center?” Record the circle first and the ellipse second. Keep expected directions and numeric results hidden until both answers are recorded.
3. Compare the answers with [SC-002](spec.md#measurable-outcomes). Both must be correct. An incorrect direction fails. An uncertain answer stays open for independent reassessment. Pixel measurements cannot settle it.

To reproduce the original reference in a checkout of `0f77240cc`, run `cargo test --example testbed_ui radial_focus::lighting_references -- --exact --ignored` on a native GPU. The archived fixture renders at 4× with white, blue and black stops at 0%, 50% and 100% in linear RGBA. For a new renderer evaluation, render the same unmarked geometry with the revision under test. The circle has radius 60 and offset (−20, −10) in a 160 × 160 tile. The ellipse has radii (80, 40) and offset (+30, −10) in the adjacent 200 × 160 tile. All dimensions are logical units.

## Automated checks

The retained tests run without any stored images, environment variables or custom testbed scenes. Use the default feature set for the native GPU checks.

```sh
cargo test -p bevy_ui --lib gradients::tests
cargo test -p bevy_ui_render --lib radial_gradient_tests
cargo test -p bevy_ui --lib --features serialize gradients::tests
cargo test --example radial_gradient
cargo check --example gradients --example stacked_gradients --example radial_gradient --example testbed_ui
cargo +nightly fmt --all -- --check
```

The [compatibility tests](../../crates/bevy_ui/src/gradients.rs) deserialize an inline pre-feature RON fixture and construct an older reflected gradient. Both should default to zero displacement. The renderer tests check the vertex layout, element-relative sizing, exact contact and recovery after resizing.

## Automated image comparison

On a native machine with a supported GPU, run the six [offscreen tests](../../tests/radial_gradient.rs) serially. They are ignored during ordinary test runs. Confirm that all six tests execute.

```sh
cargo test --test radial_gradient -- --ignored --test-threads=1 --nocapture
```

| Test | Expected result |
|---|---|
| `displaced_ellipse_preserves_rim_and_underlay` | On a 200-unit node, 25% moves the focus 50 units. At width 160 the same request moves it 40. The four rim colors and exposed blue layer stay fixed. Reset follows the center. |
| `displaced_radial_distances` | Check 18 pixels on circles and narrow ellipses in both orientations. Ray midpoints give sRGB 188 ± 1. With the last stop at 125%, the rim gives 124 ± 1 and the final stop gives black. |
| `focus_recovers_after_two_resize_cycles` | For a circle and an ellipse, resize the same node twice from 121 px wide to 60 px, then 30 px and back to 121 px. The opaque fill stays intact and the focus returns to its original 30 px offset after each cycle. |
| `exact_stop_opacity` | A displaced 50% opaque stop gives alpha 128 ± 1 both at the stop and one representable step past it. |
| `fractional_ellipse_rim_color` | Pixel (346, 376) is black at contact, white one step inside and black beyond the rim. |
| `hidden_focus_changes_border_color_without_moving_coverage` | Changing a hidden focus changes visible color and preserves alpha under the same crop. After resetting the focus while fully hidden, the first revealed image matches the original centered image. |

### Sample reference

For an ellipse with radii (80, 40) and horizontal displacement 50, sample the midpoints between the focus and the four extrema. Half-opacity white over a blue underlay gives red 188 ± 1 in sRGB. Use the [ray construction](research.md#reference-geometry-and-interactive-controls) to compute other sample positions.

## Precision cases

The fractional ellipse has radii (150.0390625, 150.1953125) and offset (90.0234375, 120.15625). Its normalized offset is exactly (3/5, 4/5). The test shifts the center by one representable step in the interior case to keep the intended highlight on the same pixel center. CPU tests also check fixed-center placement in both directions.

## Baseline equivalence

Compare existing artwork with the pre-feature renderer at `0a077b635` under identical transforms, clips, display settings and frame timing. A separately triangulated unclipped border can differ in Bevy before this feature. Only newly introduced differences are in scope.

### Standalone baseline entry point

The one-off benchmark and screenshot collector are available in the history at `0f77240cc`. The current branch keeps only the targeted GPU tests. See [the recorded comparison](tasks.md#focal-point-only-scope) for the original example captures and their results.

## Performance comparison

If renderer code changes, repeat the [matched timing protocol](tasks.md#t035--focal-only-metal-comparison) on the same adapter and profile. Alternate the original and candidate builds. Compare the median and p95 against the slowest corresponding original run. Repeat an exceedance before escalating it. Preserve 64 draw ranges, one variant, a 148-byte stride and 15 attributes for the fixed 64-circle workload.

## Web compatibility

Build the public example twice using the [Wasm guide](../../examples/README.md#wasm). Use distinct output directories. With both features enabled, WebGPU takes precedence.

```sh
for backend in webgl2 webgpu; do
  cargo build --locked --target wasm32-unknown-unknown --example radial_gradient --features "$backend" || break
  wasm-bindgen --target web --out-dir "target/focal/$backend" --out-name radial_gradient \
    target/wasm32-unknown-unknown/debug/examples/radial_gradient.wasm || break
done
```

Serve each output over localhost with a page that imports and calls the default initializer from `./radial_gradient.js`. Use a 1280 × 720 viewport, device scale 1, zero page margins and a focused canvas.

1. Check the browser context and Bevy adapter log. Require `webgl2` with `Gl`, then `webgpu` with `BrowserWebGpu`. Check for shader and pipeline errors.
2. Capture the initial frame. With the left button held, drag from the right circle’s center to (792, 302). Release and capture. Repeat from the right ellipse’s center to (936, 530).
3. Confirm only the selected highlight moves. Compare each shape’s silhouette against the initial frame using a background sample inside the canvas, away from the focus outline. For each shape, average the pixel-center coordinates tied for maximum RGB sum. Require each peak within one pixel per axis of its target.
4. Press R. Both highlights must return to the center, with the reset frame matching the initial frame.
