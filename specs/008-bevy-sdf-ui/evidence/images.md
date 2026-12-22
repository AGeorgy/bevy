# Metal image index · T082

Native macOS debug, Apple M1 Pro. The [stock review](stock.md) contains the mask, paint and independent coverage comparisons. Numerical anchors are in [numeric.md](numeric.md). The [gate record](correctness.md) separates George’s two playback approvals from the remaining delegated visual review. This index covers the local captures only.

## Archive convention

The fixtures accept an optional absolute SDF_EVIDENCE directory. Use a fresh directory for each run. Each lossless file contains tightly packed RGBA8 rows. The writer swaps blue and red on BGRA readbacks without changing the transfer function. Logs identify dimensions and source formats. The gallery exports PNGs separately.

| Archive name | Meaning and result |
|---|---|
| geometry-P-NNN | P selects scale 0.25, 0.5 or 1 with matching offsets (0,0), (1.25,−2.25) and (−3.25,1.25). NNN is the first case, in steps of 48. Each 256 × 192 sRGB image has eight columns of 32-pixel tiles. The matrix log records the row, field and value for every occupied tile. All 558 cases passed at all three poses. |
| nested-NN | NN is the outer operator index, 00–39. Each 160 × 100 sRGB frame contains all 40 inner operators as 20-pixel tiles, row major. Index modulo four selects union, intersection, subtraction or XOR. The first four are hard, followed by the nine profiles in contract order. All 640,000 samples passed the separate f64 check. |
| styles-NNN-P | 192 × 192 linear frames in eight columns of 24-pixel tiles. NNN starts at zero in steps of 64. Phase 0 resets, 1 applies edits and 2 reconstructs them on new entities. The last reset starts at 896. All 846 edits matched reconstruction byte for byte and all resets restored the initial frame. On the final run 743 edits differed visibly from reset. |
| fields | 256 × 832 sRGB inspection sheet. All 52 cases passed, including analytic normals, maximum-axis projections and the nine smooth gradient magnitudes. Display precision is separate from the underlying numerical test. |
| edges and edges-neutral | Two 80 × 40 linear frames. The first half contains a two-pixel inward border. The second contains a clockwise quarter-turn at 1.1 scale. The neutral edit replay was byte-identical at the same locations. |
| appearance-00…04 | Five 400 × 300 sRGB states. Includes material changes, lights, masks, filtered surfaces and removal checks. All twelve appearance cases passed. |
| overlay-00…11 | Same-window stock and SDF cameras. Stages 0–6 use 800 × 600, stages 7–8 and 10–11 use 960 × 720, and stage 9 retargets to 320 × 240. All sampled states passed, including rejection of incompatible visuals and recovery. |
| editor.png, boolean.png, lit.png, bands.png | Windowed selection, nested operation and zoom replay, preset lighting and effects, and modifier inspection. The lit image shows the retained holes, independent shadows and the intentionally clipped unbounded paths. All 44 tiles and four appearance controls were present. |

For the live material sweep, cases 0–497 visit each of the 166 non-geometry controls in [page order](catalogue.md#editing-a-tile). Each triple is reset, low, high. Cases 498–717 cross interpolation space, ramp type, radial extent and fill/stroke target. Cases 718–845 use the seven-bit effect mask in page 23 order. These comparisons test edit consistency. They are not independent reference images for every paint combination.

## Independent drawings and motion

The [independent comparison](../verification/compare_audits.py) produced 216 pairs. Each of the 16 cases passed at frames 0 and 17 at 256² and 31 at 192². Six moving cases (04a, 04b, 10, 12, 13, 14) passed at eight phases from 0 to 105 in steps of 15, at 128². Lens and dash cases also passed every consecutive frame from 0 through 59 at 128². All raw channels matched exactly. The subsequent T084 review filled in frames 0–105 for 04a, 04b, 12 and 13, including the eight earlier samples. See the gate record for the visual findings and coincident-operand check.

## Reproduce

From the checkout root, after building the [debug examples](fixtures.md), run

```sh
export CARGO_TARGET_DIR="$PWD/target" WGPU_BACKEND=metal
export SDF_EVIDENCE="$(mktemp -d)"
manifest=specs/008-bevy-sdf-ui/verification/features/Cargo.toml
for scene in matrix styles fields nested edges appearance strokes contours layers live expanded ramps; do
    docs/agents/sdf-forge run --manifest-path "$manifest" --features drawing --bin "$scene" > "$SDF_EVIDENCE/$scene.log" || exit 1
done
docs/agents/sdf-forge run --manifest-path "$manifest" --features mixed --bin overlays
SDF_EXPANDED_CAPTURE="$SDF_EVIDENCE/editor.png" SDF_BOOLEAN_CAPTURE="$SDF_EVIDENCE/boolean.png" SDF_LIT_CAPTURE="$SDF_EVIDENCE/lit.png" SDF_FIELDS_CAPTURE="$SDF_EVIDENCE/bands.png" docs/agents/sdf-forge run --manifest-path "$manifest" --features drawing --bin gallery
python3 -B specs/008-bevy-sdf-ui/verification/compare_nested.py "$SDF_EVIDENCE"
python3 -B specs/008-bevy-sdf-ui/verification/compare_audits.py --frame 0 17
python3 -B specs/008-bevy-sdf-ui/verification/compare_audits.py --size 192 --frame 31
python3 -B specs/008-bevy-sdf-ui/verification/compare_audits.py --size 128 --case 04a 04b 10 12 13 14 --frame 0 15 30 45 60 75 90 105
python3 -B specs/008-bevy-sdf-ui/verification/compare_audits.py --size 128 --case 10 14 --frame {0..59}
```

The stock and nested comparison scripts require NumPy. Keep SC-002’s one-pixel band and 0.05 coverage limit. CHK016 still applies independently to geometry, gradients and paint. Windows, Linux, iOS and Android remain unverified. No timing commands were used.
