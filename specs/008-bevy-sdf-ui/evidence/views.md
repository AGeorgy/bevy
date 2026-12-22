# First fullscreen frame on Metal

Apple M1 Pro, macOS arm64, existing debug target. The two fixtures use Bevy screenshot readback. The drawing consumer uses the SDF-only profile. The mixed consumer adds the stock UI renderer. No performance data collected.

From the repository root with the repository’s native SDF launcher, run the following.

```sh
export CARGO_TARGET_DIR="$PWD/target" WGPU_BACKEND=metal
manifest=specs/008-bevy-sdf-ui/verification/features/Cargo.toml
docs/agents/sdf-forge run --manifest-path "$manifest" --features drawing --bin circle
docs/agents/sdf-forge run --manifest-path "$manifest" --features mixed --bin overlays
docs/agents/sdf-forge run --manifest-path "$manifest" --features drawing --example sdf_ui_showcase
```

## Isolated camera

The circle passed six interior, exterior and clip probes. In particular (198,100) was green and (205,100) was black inside the disk but across the parent clip. Replacing the same entity’s shape with a rectangle, halving opacity and rotating the parent 90 degrees passed five more probes. Green measured 0.5028866 in linear light over black at both interior points. Both the clipped part and the previous location were black.

## Same-window cameras

The 3D camera clears to blue, an ordinary camera paints a red panel and a dedicated camera paints a green disk. The fixture samples four positions in logical pixels, in order (15,15), (80,80), (120,120), (280,220).

| Change | Observed |
| --- | --- |
| SDF above stock | RGGB |
| Stock above SDF | RRGB |
| Disk sent to ordinary camera | RRBB |
| Disk restored, stock panel sent to SDF camera | BGGB |
| Both restored | RGGB |
| Shift SDF viewport right by 40 | RRGB |
| Deactivate SDF camera | RRBB |
| Restore camera and resize to 480 × 360 | RGGB |
| Switch to existing texture, sample window | RRBB |
| Sample 320 × 240 texture | BGGB |
| Switch back to window | RGGB |
| Remove SDF camera | RRBB |

Both misplaced visuals emitted diagnostics. No stock renderer changes. The world fixture exercises a 3D camera clear, without a mesh. These sample checks do not establish full-image correctness, unregistered material diagnostics, HDR, unsupported hardware or other platforms. Full acceptance remains open.

T011 continued. The isolated fixture now also samples a fixed white disk at logical (280,60) outside its parent's clip before and after the parent rotates. Both samples stayed white. The mixed fixture repeated all twelve stages including target rebinding. These are native macOS debug checks.

T018. Run `docs/agents/sdf-forge run --manifest-path "$manifest" --features drawing --bin strokes` with the environment above. The offscreen Metal texture passed 4,096 rotated box probes, 3,072 each for scaled center, fixed inner, fixed outer and zero width, and 256 near the stretched disk's horizontal axis. These probes test hard coverage on selected portions of the contours.

T019. Run `docs/agents/sdf-forge run --manifest-path "$manifest" --features drawing --bin catalogue`. All 13 base types appear in a 4×5 grid with extra degeneracy and sweep cases. Threshold coverage is compared to the CPU implementation outside a 0.01-unit band at the contour. The strokes fixture now also compares fixed and scaled strokes over the rotated ellipse. Arbitrary curved paths with anisotropic transforms still need independent fixed-width verification.

## US1 gallery checkpoint

The final catalogue run checked 81,825 pixels across 20 cells. The four added cells exercise a collapsed triangle, a point, a Bézier and clipped dashes under a horizontal stretch. All five Metal fixtures (circle, catalogue, strokes, gallery and overlays) passed. The mixed fixture also showed that warnings keyed by entity alone suppressed a change of conflict direction. After keying by entity and kind, rerunning overlays logged both directions for the same entity, the other misplaced panel, and the missing camera after despawn. All twelve visual stages still passed.

To check the real gallery window and optionally keep a PNG, run the following with the environment above.

```sh
SDF_CAPTURE=/tmp/sdf-gallery-render.png docs/agents/sdf-forge run --manifest-path "$manifest" --features drawing --bin gallery
```

All 20 tiles had visible content. The first 13 are the base shape examples. The next two switch stroke units and reset the selection. The bottom row selects the primary geometry parameter, stroke thickness, rotation, opacity or edge spread. Drag a tile horizontally, drag blank space to pan and use the wheel or pinch to zoom. R resets one tile and Home restores the view. The isolated consumer builds the same example source as the root showcase.

This checks the base story only. The full editor parameter matrix belongs to T068. The current shader uses a local derivative approximation for fixed strokes on rounded boxes, radial bands and paths with positive geometric radius. The explicit ellipse, sharp box, polygon and zero-radius open path branches measure in the transformed frame. Extreme inputs, general coincident edges and the independent reference/motion gate remain open. No simulator, mobile hardware, release build or performance measurements.
