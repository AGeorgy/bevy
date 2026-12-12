# Validation guide — Radial focus

Run from the Bevy workspace root with the repository Rust toolchain, example assets, a display and a supported graphics adapter. Use identical window settings, device scale, adapter, frame, color space and camera before and after. Record actual physical resolution and scale. The [public field](contracts/radial-gradient.md), new tests and RadialFocus scene are planned work. The baseline examples already exist.

## Capture the unchanged examples

The current run is **macOS debug only**. All baseline tests use the same testbed example binary. No release, web or separate CI feature build is needed for T001–T005. On this Mac use Rust 1.97.1 and the existing lockfile and cached crates. Omit the offline and locked flags when first resolving dependencies on a fresh machine.

The harness registers both original example setups directly and selects an offscreen UI camera. The capture frame is index 100 after 100 fixed 16 ms ticks, with a 1280 × 720 sRGB target at scale 1. The visible capture retains the original background. The transparent pass removes the solid underlay and clears to transparent black. Both use the same layout, animation and gradient stops. PNGs preserve all four channels. The comparison uses stored sRGB bytes and linear alpha, with no unpremultiplication.

```sh
export RUSTUP_TOOLCHAIN=1.97.1
export BEVY_RADIAL_BASELINE=before
cargo test --locked --offline --example testbed_ui radial_focus::visible_references -- --exact --ignored --nocapture
cargo test --locked --offline --example testbed_ui radial_focus::centered_performance -- --exact --ignored --nocapture
```

These T002 commands write to `target/focal/before/visible/` and `target/focal/before/performance/`. The collector refuses to overwrite an existing evidence directory. Keep the original evidence outside any Cargo cleanup. At T026 use only the standalone test in after mode for image comparisons. At T035 use after mode for performance. Never repeat before mode on candidate code.

Before changing gradient behavior, retain both the ordinary baseline and a matching transparent-target capture of the gradient layer with its original opacity. Use the same capture setup afterward. Compare corresponding pixels on a 0–255 scale. Maximum absolute error is 1 per red, green, blue and opacity channel. Any visible change fails, even within that limit. Measure opacity before opaque composition. If only window screenshots are available, keep opacity open. Rerun if loading or animation timing differs. A missing capture is an open check.

## Baseline equivalence

Before feature edits, record the revision and capture settings, including authored stops, layer order, node bounds, transform, clip, target format, frame and scale. For each original example capture the same gradient stack before opaque composition using a transparent clear and unchanged layer definitions. Isolate other content without changing layout. Preserve RGBA and document the color space and alpha convention. An opaque reference is valid. Its fully covered opaque pixels should retain full alpha, including when the capture target has a transparent clear. Never edit the original stops to force partial alpha. Preserve the same fixture and settings for candidate captures.

If a separate fixture is necessary, compare its resolved layer descriptions with the original and its visible output against the corresponding original crop over the same underlay. Require both the matched crop and repeat captures to meet SC-003. Retain the originals, repeated RGBA images, equivalence report and exact invocation. Missing, stale or unstable evidence blocks behavior changes. Do not overwrite an existing baseline or substitute an opaque window capture for alpha.

### Standalone baseline entry point

The native test-only helper in `examples/testbed/radial_focus.rs` runs independently of the planned RadialFocus scene. Run from the repository root with the toolchain above. The first command runs the four synthetic comparison tests. The second runs the explicit GPU test.

```sh
cargo test --locked --offline --example testbed_ui radial_focus::comparison
BEVY_RADIAL_BASELINE=before cargo test --locked --offline --example testbed_ui radial_focus::baseline_equivalence -- --exact --ignored --nocapture
```

Keep the GPU test ignored during ordinary unit runs. Require exactly one executed baseline test and a fresh report for each explicit invocation. A zero-test result fails the gate. Capture twice into separate run directories below `target/focal/before/alpha/`. Compare the repeats and validate the original crops as described above. At T026 use `BEVY_RADIAL_BASELINE=after` with the same command and compare against the preserved before set. Missing references must fail, never silently regenerate.

**Dedicated transparency control** — In addition to both unchanged examples, capture an isolated centered 60-unit circle on transparent black with alpha stops 1, 0.5 and 1 at 0%, 50% and 100%, default hints and no opaque underlay. Require partial alpha in the interior, including valid samples on both sides of the midpoint. Apply the [sample reference](#sample-reference) and compare before and after within one 8-bit step. Failure of this control blocks T005 even if both ordinary examples match. Use the same stops with the displaced focus in T014.

## Automated image comparison

Starting with T008, the separate native story fixture runs via `BEVY_RADIAL_FOCUS_CHECK=1 cargo run --example testbed_ui -- RadialFocus`. Add the invocation to the fixture when implementing it. Run the enabled cases for the current story and prior stories. Use identical input cases for each failing and passing pair. Archive separate reports in `target/focal/<stage>/`, including the case name, frame, scale, expected and measured values, per-axis and channel maxima, offending coordinates and failure count. Return failure for missing captures, empty sample sets, nonfinite values or exceeded limits. A skipped case cannot pass.

- Calibrate with synthetic pairs covering equality, a one-step pass, a two-step failure, a two-pixel shift, an opaque hole and a spill. Compare alpha before opaque composition. For color comparisons use the same representation on both sides.
- Compute targets from the authored full shape and known ray fractions independently of production distance math. At each of the four extrema E the expected midpoint is halfway from the known effective focus F to E. Locate the measured transition from image samples along the ray using the distinct reference stop colors. Use a separate high-contrast rim marker in the gradient stops for contour measurements when the terminal color extends past the rim. Keep lighting-review images unmarked. Measure at pixel centers in display space. Enforce SC-001/002 position limits, including a one-pixel maximum midpoint distance. Use the [sample reference](#sample-reference) for opacity, hints and extended stops. Keep geometric midpoint measurements separate from channel comparisons.
- For the shader failure case use a 60-pixel circle with focus (−20, −10) relative to its center at 1×. The horizontal extrema give midpoint targets (−40, −5) and (20, −5). The original centered distance cannot place both correctly. Require a midpoint failure with a passing zero-offset control. Keep the same payload and fixture for the passing rerun.
- For FR-002 change only the middle radial layer in a three-layer stack. Compare each untouched layer in isolation, its geometry and ordering, and the unobscured region of the composite. Allow the changed fade to reveal underlying artwork. For FR-006 compare every fully retained pixel with the current unclipped reference, including the first frame after hidden edits. Derive excluded, retained and crossing pixels from the intended transformed masks independently of actual output. Apply SC-003 and SC-005 below.
- For SC-004 compare decoded focus and inset in display space, and use image evidence for coverage and recovered highlight location. Keep both geometric and image evidence for two complete cycles.

### Sample reference

For the isolated numerical cases use a single sample per pixel, no postprocessing, a transparent target and fully covered pixels. Use physical pixel centers (column + 0.5, row + 0.5) mapped into the gradient’s local coordinates at the actual scale. Independently intersect the forward ray from the known focus F through sample X with the known circle or ellipse. Let u be the distance from F to X divided by the distance from F to that intersection. At F use zero. Continue past the rim for u > 1. Use a double-precision geometric reference independent of the production shader.

For each of the four rays toward the extrema, compare actual pixel centers bracketing the nominal midpoint. Calculate the expected alpha separately at each center as `0.5 + abs(u − 0.5)` for 0 ≤ u ≤ 1 and 1 beyond the rim. Only u = 0.5 has expected alpha 0.5. Never compare a filtered average of neighbors with the ideal minimum. For example, at 1× with an integer-aligned center and F = (−20, −10), the pixel center (−40.5, −5.5) has expected alpha about 0.51266, or 131/255 after rounding. Include this case and a two-step error in the synthetic tests. Compare each measured byte with the rounded expected byte, allowing at most one step.

Use two additional isolated opaque black-to-white gradients in linear RGBA with explicit stops. Compare raw linear RGB in a linear target before display conversion. Alpha stays 1. The table gives exact ray landmarks. For nearby actual pixels evaluate the functions at their own u, using the same one-step limit per channel.

| Case | Authored stops | Expected linear intensity |
|---|---|---|
| Hint | Black at 0% with hint 0.25, white at 100% | At u = 0.125, 0.25, 0.5 and 1 expect 0.25, 0.5, 2/3 and 1. Use 2u through 0.25, then 0.5 + (u − 0.25) / 1.5 through 1. |
| Extended | Black at 0%, white at 125%, default hint | At u = 0.5, 1, 1.125, 1.25 and 1.5 expect 0.4, 0.8, 0.9, 1 and 1. Use min(u / 1.25, 1). |

Use the displaced circle from T012 centered in a 240 × 240 logical-unit node to leave room beyond the rim. Sample both sides of the focus along rays to opposite extrema at 1× and 2×. Require a reported sample near every landmark and include the actual coordinates and expected bytes. Apply the unhinted halfway-color rule only to the original unhinted reference shapes.

## Precision cases

For the fractional ellipse regression, use radii (150.0390625, 150.1953125), offset (90.0234375, 120.15625) and center (0.4765625, 0.34375). The normalized offset is exactly (3/5, 4/5). Test contact, the next smaller f32 on the vertical axis and twice the contact offset. In the interior case raise the center’s y coordinate by the same step to keep the requested highlight on the sampled pixel. On the 512 × 512 target, pixel (346, 376) must be opaque black, white and black respectively. The CPU test also checks the unchanged interior position at a fixed center in both directions.


At 1× include radii (1024, 4) and (4, 1024). On each short axis use offsets 3.999, 4 and 4.001 pixels. Also use (80, 40) with offset (72, 32) outside the ellipse but inside its bounding rectangle. Repeat with scale (2, 0.5) on the node. Include a tiny (0.25, 0.25) shape, zero axes and a nonfinite input as separate numeric cases. Check both the widened result and the narrowed vertex values. Require finite valid payloads, a positive coefficient for nonzero interior requests, unchanged strictly interior offsets within numerical precision, directional containment at contact and the original centered fallback for degenerate inputs. Compare known ray fractions 0, 0.5, 1 and 1.25 in display space, using the one-pixel limit for spatial errors. For subpixel geometry use numeric evidence alongside the resolvable image cases.

## Automated checks

```sh
cargo test -p bevy_ui --lib gradient
cargo test -p bevy_ui --features serialize --lib gradient
cargo test -p bevy_ui_render --lib gradient
cargo test --example testbed_ui radial_focus
cargo test --example radial_gradient
cargo check --example radial_gradient --example gradients --example stacked_gradients --example testbed_ui
cargo +nightly fmt --all -- --check
```

Starting with T020, also run the root integration tests using the existing root RON dev dependency.

```sh
cargo test --test radial_gradient
cargo test --test radial_gradient --features serialize
```

The baseline run predates the new tests. Record which tests exist at that revision. From T004 onward require the synthetic comparison tests to run in the example test target. Run the separate baseline test explicitly at T005 and T026. Confirm the new cases actually run in the filtered output as each story lands. Require passing authoring, layout, clipping, near-rim and compatibility checks from the [plan](plan.md#test-interface). The shader validation must cover all 11 regular color spaces with antialiasing both on and off. A successful build alone cannot establish appearance.

## Web compatibility

Use the repository [Wasm guide](../../examples/README.md#wasm) and the `wasm32-unknown-unknown` target. Run separately because enabling WebGPU overrides WebGL2.

```sh
export CARGO_TARGET_DIR="$PWD/target/focal/web/temp"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
for backend in webgl2 webgpu; do
  out="$PWD/target/focal/web/$backend"
  mkdir -p "$out"
  cargo check --locked --target wasm32-unknown-unknown --example testbed_ui --features "$backend" || break
  cargo build --locked --target wasm32-unknown-unknown --example testbed_ui --features "$backend" || break
  wasm-bindgen --target web --out-dir "$out" --out-name testbed_ui \
    "$CARGO_TARGET_DIR/wasm32-unknown-unknown/debug/examples/testbed_ui.wasm" || break
  sed 's@./target/wasm_example.js@./testbed_ui.js@' examples/wasm/index.html > "$out/index.html"
  ln -sfn "$PWD/assets" "$out/assets"
done
unset CARGO_TARGET_DIR CARGO_PROFILE_DEV_DEBUG CARGO_INCREMENTAL
python3 -m http.server 8000 --bind 127.0.0.1 --directory target/focal/web/webgl2
```

Serve the second backend by changing the final directory to `webgpu` after stopping the first server. Use the wasm-bindgen CLI matching Cargo.lock (0.2.128 for these results). Open localhost port 8000 at 1280 × 720, scale 1. Focus the canvas and advance with Space, counting 15 actual scene transitions from Image. Wait for each scene to respond. Bevy must report Gl or BrowserWebGpu as appropriate. Record the browser, adapter, shader diagnostics and canvas capture. The unmarked highlight targets in canvas pixels are (120,120), (100,350) and (150,590). Compare the rotated clipped band with the neighboring full band at equal tile-local positions, then press C three times to show the full band, hide it and restore the original crop. Require no spill or unexpected fallback. The controls are outside the measured crop. Archive results under the corresponding backend directory. Temporary build files and generated bindings can be discarded after inspection.

## Observe rendered output

```sh
cargo run --example testbed_ui -- RadialGradient
cargo run --example radial_gradient
cargo run --example testbed_ui -- RadialFocus
```

Close the first run before the second. Use the existing scene for regression checks. In the proposed RadialFocus scene use a contrasting underlay and opaque white, saturated blue and black stops at 0%, 50% and 100%. Keep full endpoints visible. Use a 1× reference scale, then repeat at 2× with expected positions converted to physical pixels. Change node sizes inside the fixed testbed window.

| Case | Action | Expected evidence |
|---|---|---|
| Circle | Radius 60, move focus left 20 and up 10 | Brightest point moves to target. Center and 120-pixel diameter stay fixed. |
| Ellipse | Width 160, height 80, move focus right 30 and up 10, then place it one pixel inside the short axis | Stable outline, no gaps. Compare border with corresponding background band. Interior remains clear on border-only node. |
| Defaults | Compare omission, zero and reset. Move the gradient center right 20 pixels, then resize. Repeat with a fixed offset (−20, −10). | Zero follows the center. The fixed offset travels with it while interior. |
| Responsive | Use radius 60 and a centered-anchor 25% horizontal offset. Shrink the element width from 200 to 160 at 1×. | Focus is 50 then 40 pixels right of the gradient center. Clipping alone leaves it unchanged. |
| Translucency | Give the circular midpoint half opacity over a contrasting layer and move the highlight. | Midpoint color and half opacity remain together halfway along each ray. Only the fade moves within the unchanged boundaries. |
| Ancestor clipping | Hide the focus and cut across a rotated rounded border. Fully hide it, edit offset, stops and size, then reveal it. | The first visible frame matches the corresponding portion of the latest unclipped artwork. |
| Resize | Step twice through original, contact, smaller, collapsed and original sizes with offset (+24, −18) | Circle contacts at radius 30. Ellipse contacts at radii (40, 22.5). At contact and beyond, focus remains strictly inside along the same ray within one displayed pixel of the rim. Collapse matches no-focus behavior. Growth restores the request. |

For each full shape compare the midpoint stop with the halfway point from the highlight to each of the four extrema. Measure from pixel centers with one displayed pixel tolerance for each target, center coordinate and dimension. Record the reviewer’s direction judgments for both complete unmarked images before revealing the expected directions. The circle must read upper left and the ellipse upper right. An incorrect direction fails. Uncertainty remains open for independent reassessment under the same rule. Check the opaque scenes for seams and unintended underlay exposure, including transformed and clipped copies. Verify strict interior placement numerically as a screenshot cannot distinguish every subpixel offset.

For SC-005 compare the same transformed artwork with and without the ancestor clip. Fully retained pixels, including smoothed corners, must meet the one-step limit. Only pixels straddling a clip boundary may acquire additional blending. Fully excluded pixels and the border opening must receive zero gradient contribution. No geometry tolerance excuses a hole or spill. Capture the first revealed frame separately from the settled image.

## Performance comparison

For this macOS run compare debug with debug only. The dedicated workload uses 64 centered circles on a 512 × 512 offscreen target at scale 1, three stops per circle and a 30-unit radius. Measure wall time around one application update plus a blocking GPU completion wait. Inspect prepared UI phase items and pipeline descriptors outside the timed interval. Counts describe prepared draw ranges rather than GPU hardware counters. The current debug evidence cannot establish release performance.

Use the same build profile, adapter, resolution, presentation mode, fixed scene, sample source, layer and stop counts for baseline and candidate. Disable frame caps and capture overhead. Record frame time in milliseconds. Discard 120 warm-up frames and measure 600 frames per run, five runs per configuration. Record the median and p95 of each run, plus draw counts, batch boundaries, vertex layout and pipeline variants. Repeat for the candidate with a nonzero offset.

Use the slowest original run for each statistic as the observed upper bound. If the median of the five centered candidate results exceeds either corresponding bound, repeat the matched comparison once. A repeated exceedance blocks acceptance pending investigation and explicit disposition. An inconsistent result stays open until a stable comparison is available. Report nonzero-offset cost separately and justify the change. Any structural regression against the [plan](plan.md#technical-context) blocks acceptance regardless of timings. This comparison defines when to escalate a regression. No slowdown budget has been approved.

Run each candidate separately, after other builds and captures finish. The after-mode harness allocates a new numbered directory on a repeat run. The same guard prevents overwriting the original baseline.

```sh
BEVY_RADIAL_BASELINE=after cargo test --example testbed_ui radial_focus::centered_performance -- --exact --ignored --nocapture
BEVY_RADIAL_BASELINE=after cargo test --example testbed_ui radial_focus::offset_performance -- --exact --ignored --nocapture
```

## Native story and reference captures

On macOS debug, run from the repository root with the baseline toolchain. Choose a fresh stage for each story comparison. The public radial_gradient example shows a fixed column and a draggable column. Hold the left mouse button over either right-hand shape to reposition its highlight. Press R to restore both defaults. The RadialFocus testbed scene includes circles, a translucent midpoint, a starting hint, an extended stop, layered gradients, ellipses and rotated clipped borders. RadialFocusEditor keeps the MDN reference separate from the handles. Drag the square to translate the center and focus together. Drag the circle to change only the offset.

```sh
cargo run --example radial_gradient
cargo run --example testbed_ui -- RadialFocus
cargo run --example testbed_ui -- RadialFocusEditor
BEVY_RADIAL_FOCUS_CHECK=1 BEVY_RADIAL_STAGE=review/native cargo run --example testbed_ui -- RadialFocus
cargo test --example testbed_ui radial_focus::lighting_references -- --exact --ignored --nocapture
cargo test --example testbed_ui radial_focus::fractional_ellipse_rim_color -- --exact --ignored --nocapture
cargo test --example testbed_ui radial_focus::exact_stop_opacity -- --exact --ignored --nocapture
cargo test --example testbed_ui radial_focus::nested_clip_edges -- --exact --ignored --nocapture
cargo test --example testbed_ui radial_focus::touching_clip_edges -- --exact --ignored --nocapture
cargo test --example testbed_ui radial_focus::magnified_border_clip_parity -- --exact --ignored --nocapture
cargo test --example testbed_ui radial_focus::mdn_reference -- --exact --ignored --nocapture
cargo test --example testbed_ui radial_focus::all_gradient_pipelines -- --exact --ignored --nocapture
BEVY_RADIAL_BASELINE=after cargo test --example testbed_ui radial_focus::baseline_equivalence -- --exact --ignored --nocapture
```

In RadialFocus, keys 1–6 select zero, shifted center, fixed offset, shifted center with that offset, and the 200- and 160-unit percentage cases. Keys 7, 8, 9 and 0 select the original size, rim contact, smaller size and collapsed radius. The automated test also changes the layout twice without rewriting the offset. C cycles the clipped example between full, hidden and cropped. The MDN test measures the unmarked red-to-blue reference at physical pixel centers at 1× and 2× and dispatches synthetic pointer drags on both handles. Manual input remains a separate check. See [the reference geometry](research.md#reference-geometry-and-interactive-controls).

For a larger unmarked comparison, the lighting_references test reuses the scene’s displaced circle and ellipse at 4× and writes `target/focal/review/lighting.png`.

The exact-stop regression places a 121 × 121 node at the target origin with radius 60 and focal displacement (+30, 0). Pixel (105, 60) samples the midpoint. A centered copy samples the same stop at (218, 60). At (105, 188) the distance is 30 and the middle stop is one representable step below 30, with a first stop at −100. Require alpha 128 ± 1 in all three cases.

For the ellipse with focus at (0, −39), require an opaque tile and a peak within one physical pixel per axis of the focus. Check both pixel columns straddling the vertical axis between the top rim and the focus. Compare their colors with the ray intersection at each pixel center, allowing one step per channel. The testbed logs these samples under `near rim`.

Compare the rotated border with an ordinary 110-unit crop and a 55-unit crop under 2× scale. A child cancels the scale so both crops cover the same area. Exercise centered and displaced gradients with antialiasing on and off at both display scales. Require the same retained pixels as the full border under SC-005.

The separate contour capture uses coincident white and black stops at 100%. For each scale the comparator writes `contours-*.png`, `measurements-*.json` and `border-*.json` alongside the ordinary captures. The independent mask checks the transformed rounded band and opening, plus ancestor visibility, with separate counts for channel failures, spill and geometric coverage errors. Inspect the first offending coordinate on failure.


The full story checks 40 border comparisons at each scale. In addition to the scaled and ordinary crops, it tests a redundant fractional ancestor, one and two identical white stops, and 13 fractional or rotated transforms with antialiasing both on and off. The separate nested_clip_edges test intersects two 100-unit square clips rotated 45° apart over a 160 × 160 gradient. Compare every pixel center to the analytic octagon. All eight edges must contribute.

## Boundary and capacity regressions

In `touching_clip_edges`, the shared edge passes through x = 64.5. Require zero painted pixels at contact and with a one-unit gap. For a one-unit overlap only column 63 may be painted, for exactly 128 pixels. The CPU tests also cover an oblique line intersection and reflected boundary ownership.

Run `cargo test -p bevy_ui_render --lib gradient::clip` for dimension rounding, the 2²⁴ address boundary, rollback and frame recovery. These checks inject small limits and use arithmetic at the upper boundary. They do not allocate a 256 MiB device texture.

The opening check transforms all four pixel corners back into border-local coordinates. If all four corners lie in the convex opening, the entire pixel lies there. At 15° the straight-edge test distinguishes 0.65 pixels of clearance from 0.55. The magnified parity check compares every retained pixel against the unclipped reference at 1× and 2× UI transform scale and requires zero contribution beyond the parent crop.

### Separate shared UI antialiasing regression

Run `cargo test --example testbed_ui radial_focus::magnified_border_boundaries -- --exact --ignored --nocapture` separately. This strict check expects zero alpha for every pixel wholly inside the opening or wholly beyond the outer curve of a 64-unit rounded border translated by −0.25 units. It counts both regions before asserting, so a failure in one cannot mask a failure in the other. At 2× UI magnification it currently fails even without ancestor clipping. The parity check above must not be used as evidence that the underlying smoothing issue is fixed. See [the reproduction](research.md#shared-ui-border-antialiasing).
