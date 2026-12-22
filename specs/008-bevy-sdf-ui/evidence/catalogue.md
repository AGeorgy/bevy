# Expanded gallery and appearance checks

The working renderer now has a third showcase page using the 44 reset entries in [the parameter catalogue](../contracts/parameters.md). The [geometry source](https://iquilezles.org/articles/distfunctions2d/) was consulted in the browser. The implementation uses Bevy's existing polygon and quadratic fields where possible and additional analytic formulas elsewhere. All checks here use the native Apple M1 Pro Metal backend and the checkout's existing debug target. There are no frame-time results.

## Reproduce

From the repository root with the local Forge launcher installed, run

```sh
export CARGO_TARGET_DIR="$PWD/target" WGPU_BACKEND=metal
manifest=specs/008-bevy-sdf-ui/verification/features/Cargo.toml
docs/agents/sdf-forge run --manifest-path "$manifest" --features drawing --example sdf_ui_showcase
```

Press V or select the four-square icon to open the expanded gallery. Read Q01 through Q44 in rows of eight from the upper left. G cycles linear, radial, conic, distance, direction and solid paint. L toggles illumination. E toggles effects. Space pauses motion. The four lower-right controls provide the same actions. Move the pointer or a touch over the rounded rectangle or triangle while effects are enabled to position the softness lens. Wheel or pinch to zoom and drag to pan. Press V again to return.

For automated checks, use the same environment and run the fixtures one at a time.

```sh
for scene in expanded appearance ramps gallery; do
    docs/agents/sdf-forge run --manifest-path "$manifest" --features drawing --bin "$scene" || exit 1
done
```

Set SDF_CAPTURE to a separate absolute PNG path per run for optional image output. For gallery, SDF_CAPTURE is the base page. SDF_BOOLEAN_CAPTURE, SDF_EXPANDED_CAPTURE and SDF_LIT_CAPTURE select the other snapshots.

## Observations

- **expanded** compared 261,426 hard-coverage samples across 64 cells with zero mismatches. The first 44 are the reset shapes. The next four compare normalized circular, parabolic, cosine and cubic corners. The remaining cells cover additional paths and ordered edits. The comparison omits the 0.01-unit band at the threshold. A single polyline crossing itself was tested with half opacity. The cubic example uses a chord-error tolerance while its bounds use derivative roots.
- **appearance** checks independent fill and stroke ramps, angular and signed-distance coordinates, a shifted closest-corner radial extent, additive and maximum accumulation, disk and point sources, blockers, ambient loss, glow, an offset shadow, a moving lens and restoration after removal. A red/blue hard color stop tests interior blur. Direct, accumulated and three-group evaluation each preserved 55 inverse-tail contributions. Grid, fog, bloom, mask opacity and displacement are also sampled.
- **ramps** exercises the 11 Bevy interpolation options, comparing linear and sRGB midpoint anchors and checking distinct results for the four short/long hue pairs. It also checks that the completed Boolean result casts one offset shadow without operand shadows. The base renderer still has no stock UI drawing dependency.
- **gallery** checks the original base and Boolean pages, samples visible content across the 44 new tiles and four controls, and activates the gradient, light, effect and pause inputs. The lit capture exercises all 44 entities. The app uses the normal windowed renderer. The verification fixture drains the GPU after the last capture.

## Still open

These are development probes. The CPU and GPU fields share mathematical assumptions. Independent reference images, tolerance review, all parameter extremes, full motion replay and other platforms remain unverified. A passing hard-coverage grid cannot establish distance or derivative accuracy everywhere. The full gallery editing matrix, analytic field diagnostics, fixed-axis maximum metric, painted bounds, finite and variable repetition, decorative combinations, general implicit-boundary refinement and reference capture runner remain incomplete.

The current effect filter samples the surface directly in a single fullscreen shader. Large radii can reveal sampling structure. Separate full-resolution effect passes remain pending. Occlusion uses explicit disk blockers in receiver-local space. Arbitrary scene geometry is not automatically a blocker. Masks use supplied normalized RGBA texels. The expanded page exposes representative controls, with further settings currently available through ECS only. Gate W is still open.

## Last verification pass

The final window capture showed all 44 reset entries with lighting and effects enabled. The reduced filter spacing softened the previously visible bloom steps. A faint residual near the axis tips of Q38 under blur still needs comparison against an independent contour reference. The clipped parabola and wave deliberately continue beyond the preview tile. The oversize-frame shutdown workaround applies to verification fixtures only.

All 12 native fixtures passed on the updated shader. In addition to the four described above, the original circle, catalogue, strokes, compound, contours, layers, live and overlays probes passed. No other platform or build profile was tested.
