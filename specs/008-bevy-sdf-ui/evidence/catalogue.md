# Expanded gallery and appearance checks

The working renderer now has a third showcase page using the 44 reset entries in [the parameter catalogue](../contracts/parameters.md). The [geometry source](https://iquilezles.org/articles/distfunctions2d/) was consulted in the browser. The implementation uses Bevy's existing polygon and quadratic fields where possible and additional analytic formulas elsewhere. All checks here use the native Apple M1 Pro Metal backend and the checkout's existing debug target. There are no frame-time results.

## Reproduce

From the repository root with the local Forge launcher installed, run

```sh
export CARGO_TARGET_DIR="$PWD/target" WGPU_BACKEND=metal
manifest=specs/008-bevy-sdf-ui/verification/features/Cargo.toml
docs/agents/sdf-forge run --manifest-path "$manifest" --features drawing --example sdf_ui_showcase
```

Press V or select the four-square icon to open the expanded gallery. Read Q01 through Q44 in rows of eight from the upper left. G cycles linear, radial, conic, distance, direction and solid paint. L toggles illumination. E toggles effects. Space pauses motion. The four lower-right controls provide the same actions. Move the pointer or a touch over the rounded rectangle or triangle while effects are enabled to position the softness lens. Wheel or pinch to zoom and drag a gap to pan. Press V again to return.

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

## Editing a tile

Select a tile with the pointer or Tab. Drag horizontally on the tile or one of its bottom handles. Left and Right select a handle and Up and Down change its value. Shift multiplies the step by ten and Option divides it by ten. Home and End select low and high examples. Zero requests zero. A rejected edit turns the active handle red and keeps the last valid value. Drag gaps to pan. Wheel or pinch to zoom.

Use the triangular arrows or the bracket keys to change pages. The arc resets the selected tile, including its material. The X icon closes the panel. R and Escape perform the same actions. The last badge identifies the page. On the geometry page, click the triangle badge or press X to replace that tile with the next supplemental example. This starts a new draft for that tile. The sequence is capsule, dashes, quad, polyline, half-plane, corner, semicircular band and cubic bounds. The cubic preview uses a local flatness tolerance of 0.05 and a separate analytic extrema box. The next step returns to the original tile.

The upper toolbar selects the previous or next field, jumps to low or high examples, removes or adds list items and cycles entries or modifier orders. The ring and steps icons cycle diagnostics and modifiers. List and order controls appear only where applicable. These controls use the same local input route as a keyboard edit.

The table gives handle order from left to right. Values use local logical pixels, clockwise radians, linear RGBA and seconds except where indicated. The [catalogue](../contracts/parameters.md) gives API domains and coupled limits. Gallery preview presets and the independent capture inputs are separate. A local override takes precedence over the associated whole-board preset. R removes those overrides.

| Page | Controls in order |
|---|---|
| 0 | Geometry in [constructor order](../../../examples/shared/sdf_ui/catalogue.rs). Point pairs use x then y. Q02 ends with the corner profile and a common normalized diagonal offset. Zero returns to the individual natural setbacks. Equals inserts and Minus removes vertices in Q33 and the supplemental polyline. Left and Right reach further banks of ten handles. Q15 switches between vertex and edge radius. |
| 1 | Translation x/y, scale x/y, angle and antialias spread in render pixels |
| 2 | Solid fill RGBA then stroke RGBA. Alpha zero disables visible paint. |
| 3 | Width, inner/center/outer placement and fixed-screen switch |
| 4 | Solid/linear/radial/conic/distance/direction, angle, fractional center x/y, radial extent, radii x/y, interpolation, fill/stroke target and distance span |
| 5 | Current stop RGBA, position, auto/fraction/absolute mode and midpoint hint. Equals inserts a copy and Minus removes one while keeping at least one stop. Page Up and Page Down select stops. Fill and stroke retain separate lists. |
| 6 | Signed starting distance |
| 7 | Offset, shell half-width, spacing, band half-width and phase. A zero editor half-width removes that modifier. |
| 8 | Wave amplitude, wavelength and phase, bend, twist and domain rotation |
| 9 | Repetition type, pitch x/y, origin or pivot x/y, count, angle, alternation and symmetric grid radii. Modes cover none, grid, mirrored grid, row, mirror, octants, polar fold, polar copies, bounded grid and perimeter. |
| 10 | Ambient and disk intensities, source x/y, radius, range, falloff and additive/maximum blending |
| 11 | Source RGB, blocker x/y and radius, softness, ambient occlusion radius and strength |
| 12 | Glow radius and intensity, bloom radius and intensity, blur, shadow x/y, softness and alpha |
| 13 | Lens x/y, radius, feather and added softness |
| 14 | Grid pitch x/y, phase x/y, width and alpha, fog x/y, range and alpha |
| 15 | Displacement x/y, field displacement, mask strength and first texel RGBA of a mask starting at 2 × 2 |
| 16 | Glow RGBA then bloom RGBA |
| 17 | Shadow, grid and fog RGB then fog falloff |
| 18 | Direct/accumulated/grouped light evaluation, group count, ambient RGBA and disk alpha |
| 19 | Inclusive first and last column, first and last row, vertical alternation. Overrides symmetric grid radii. |
| 20 | Column and row, cell translation x/y, scale, rotation and reflection. Use a bounded grid or perimeter on page 9. |
| 21 | Light motion switch, period, phase, amplitudes x/y and dash speed in local pixels per second. Space pauses motion. |
| 22 | Mask width, height, zero-based x/y and selected texel RGBA. Each dimension can reach 64 in this editor. |
| 23 | Independent enable switches for glow, bloom, blur, shadow, lens, grid, fog, lighting, occlusion and mask. Turning an effect off preserves its parameters. |

On pages 10, 11 and 18, Equals duplicates the current disk light, blocker or ambient light respectively. Page Up and Page Down select entries in either direction. Minus removes the selected item while retaining at least one entry. Lighting evaluation, falloff for each disk and blocker geometry remain editable. Shared blend and occlusion settings persist through selection.

On page 7, Page Up and Page Down step through the six orders of offset, shell and repeated bands. Page 8 cycles through the 24 orders of wave, bend, twist and rotation. To see the differences, set nonzero amplitudes and widths before cycling. The distance and domain selections are independent.

The editor limits discrete geometry counts to 4096, explicit polar and light group counts to 256 and grid indices to ±16. These are practical preview limits. Shape constructors retain their own domains.

On the Boolean board, T cycles nine decorations on the hard union, intersection and subtraction examples. Equals and Minus adjust span, brackets adjust depth, and comma and period adjust count. I switches interior quality. D cycles diagnostic views. P changes the smooth profile, C overrides the group paint and M changes mixing. R clears the manual smoothing, decoration and inspection choices.

### Nested editing

On B, press N or select the ring in the wide lower panel for the outer operation. The rectangle selects the inner operation. Tab switches between the two levels. The selected icon turns turquoise. Press Escape or select the same icon again to leave nested editing.

- Left and Right cycle union, intersection, subtraction and XOR. Up and Down adjust smoothing by one local unit. The arrows, Minus and Plus icons inside the panel perform these actions.
- P cycles profiles. C toggles the level’s paint override. M toggles paint mixing. O reverses that level’s actual children, so subtraction always reads the current last child as its base.
- J and L translate horizontally. U and K translate vertically. Brackets rotate and the Minus and Equals keys scale the selected level. Comma and period resize the cutter. Space pauses motion.
- R resets the selected level. The outer level starts as subtraction and owns the cutter. The inner level starts as the union of two panels. Changing the inner transform leaves the cutter attached to the common parent.

### Audit viewer

A opens the audit viewer without destroying gallery edits. Left and Right cycle 01 through 15, with 04a and 04b separate. Up and Down move the phase by 15 frames. A or Escape returns to the gallery. The viewer calls the same production scene builder as the capture interface. The independent scalar reference stays outside the renderer.

## Native debug verification

The gallery replay selected the outer level, increased its strength, switched to the inner level, changed union to intersection and adjusted its strength. The left-only area cleared and the intersection retained its paint. The same replay checked all eight comparison tiles, a circle drag from 50 to 55, an arrow edit to 54, reset to 50, tile switching, zoom in and out, lighting, shell bands and the transition to audit 01. Manual inspection of the two Mac captures confirmed the highlighted inner level and the selected rounded rectangle with its controls.

Run the additional checks using the same environment and manifest as above.

```sh
docs/agents/sdf-forge test --manifest-path "$manifest" --features drawing --example sdf_ui_showcase
for scene in matrix nested styles gallery; do
    docs/agents/sdf-forge run --manifest-path "$manifest" --features drawing --bin "$scene" || exit 1
done
```

| Check | Enumerated inputs | Observed result |
|---|---|---|
| Geometry and modifiers | 52 reset examples, 356 field endpoints, six range orders and all 144 range/domain orders. Three zoom and translation settings. | 1,714,176 pixel comparisons against CPU geometry, including 3,647 within 0.01 local units of an edge. Zero mismatches. |
| Nested paint and geometry | Four operations with a hard variant and nine smooth profiles at each level, giving 40 × 40 ordered pairs. | 640,000 RGB comparisons against CPU composition. Zero mismatches within 0.012 linear RGB per channel. |
| Material updates | 498 reset and endpoint inputs for 166 non-geometry controls, 220 gradient configurations across fills and strokes, and 128 subsets of seven surface effects. | All 846 live renders matched freshly constructed equivalents byte for byte. Every reset recovered the reference tile. 739 cases changed the image relative to reset. |
| Independent drawings | Both 04 variants and the other 14 scenes, frames 0 and 17 at 256² and frame 31 at 192². | All 48 matched the independent double-precision drawings exactly in RGBA8. |

These exhaustive counts apply to the stated finite sets. A control can produce the same image as reset when its example uses the default value, a feature is inactive or its change lies outside the sampled region. The material check tests consistent updates and reset. It does not independently prove the intended appearance of all 846 configurations. The geometry and nested sweeps share CPU field and composition logic. See [the field audit](visual-audit.md) for the independent checks and precision limits. Full motion acceptance, device coverage and the later correctness gate remain separate. Only macOS debug was exercised. No timing data was collected.

## Original verification pass

The final window capture showed all 44 reset entries with lighting and effects enabled. The reduced filter spacing softened the previously visible bloom steps. This run exposed a faint residual near the Q38 axis tips. The subsequent folded-interval correction passed the analytic test and four gallery pixel checks. The clipped parabola and wave deliberately continue beyond the preview tile. The oversize-frame shutdown workaround applies to verification fixtures only.

All 12 native fixtures passed on the updated shader. In addition to the four described above, the original circle, catalogue, strokes, compound, contours, layers, live and overlays probes passed. No other platform or build profile was tested.
