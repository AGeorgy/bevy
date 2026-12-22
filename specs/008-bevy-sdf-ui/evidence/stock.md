# Stock comparison review · T083

The stock adapter uses a clean export of **Fix start of non-spatial sounds playing at the wrong rate (#26793)** (`addd6a4822e8ef2cb462c224a9007d3fd555cf95`). The candidate starts at **feat(sdf-ui): add untimed stress scenes and deterministic replay** (`b7e817c55`) with uncommitted correctness changes. Both adapters share the [stimulus](../../../examples/shared/sdf_ui/matched.rs) and offscreen transport. They load separate renderers. No changes were made to stock source.

## Decision

- **01–06 satisfy the sampled visual checks.** Solid, rounded, circular, bordered, linear and radial fixtures are static. The matched input test verifies all 1,800 phases have identical geometry and paint. Both reference resolutions and the smaller control passed the one-pixel band, 5% coverage and one-code interior tests. These are candidates for the later comparison only after gate C.
- **07 is excluded.** At 1080p the first conic center is exactly at pixel (73,45). Stock returns black even for all-white stops on black, while the independent mask and SDF are fully covered. At 110 centers the stock mask is zero. The other 20 centers still exhibit a paint difference. The stock shader evaluates atan2 at the singular point. The SDF explicitly uses the first stop. The native and smaller controls avoid this exact center alignment.
- **08 is excluded.** The silhouette passes. Stock uses a Gaussian integral, while the requested SDF shadow uses a finite linear transition. Their supports differ. The dark background makes the exterior channel difference small and cannot prove equal shadow alpha or extent.
- **09 is excluded.** Stock rasterizes the transformed node quad and uses a local-distance ramp. At 1080p pixel (51,48), the left side of the rotated 63 × 47 rectangle is at x = 51.65. The sample center is 0.15 pixels outside. The one-pixel linear ramp requires 35% coverage. SDF returned 89/255 and stock returned zero. Capping the SDF at the node quad would remove valid coverage.
- **10 is excluded.** The clip hierarchy agrees. At 1080p the translated left edge is at x = 57.75 inside both clips. At (57,32) the required coverage is 25%. SDF returned 64/255 and stock zero. The same quad boundary limitation affects this moving example.

Only the matched sample set is classified here. No performance comparisons have run. Do not silently drop the four excluded cases or use the SDF output as a stock baseline.

## Measurement method

The [comparison script](../verification/compare_stock.py) captures ordinary paint and a separate opaque-white-on-black version of each case with shadow disabled. The latter preserves the gradient path, transforms, clip hierarchy and inward border. It checks all four channels and independently evaluates pixel-center coverage in double precision. It snaps authored origins with ties upward, multiplying integer grid coordinates before division to avoid changing exact half-pixel ties. The independent geometry uses Euclidean rounded corners and a one-physical-pixel linear transition. Every SDF mask agreed within one code of that reference and had zero deviations outside the contour band.

The table reports peak differences in 8-bit codes. Mask compares SDF to stock. Over counts pixels above 5% absolute coverage error. Interior compares colors where both masks and the reference indicate full coverage. RGBA includes edge effects. The last two columns compare each mask to independent geometry in unrounded code units. The sample phase is 150/60 seconds.

| Size | Case | Mask | Over | Interior | RGBA | SDF vs geometry | Stock vs geometry |
|---|---:|---:|---:|---:|---:|---:|---:|
| 520x480 | 01 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 520x480 | 02 | 7 | 0 | 1 | 6 | 0.500 | 6.737 |
| 520x480 | 03 | 2 | 0 | 1 | 2 | 0.470 | 2.360 |
| 520x480 | 04 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 520x480 | 05 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 520x480 | 06 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 520x480 | 07 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 520x480 | 08 | 7 | 0 | 1 | 6 | 0.500 | 6.737 |
| 520x480 | 09 | 16 | 520 | 1 | 14 | 0.500 | 15.973 |
| 520x480 | 10 | 7 | 0 | 1 | 6 | 0.263 | 6.737 |
| 1920x1080 | 01 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 1920x1080 | 02 | 3 | 0 | 1 | 3 | 0.458 | 2.901 |
| 1920x1080 | 03 | 1 | 0 | 1 | 1 | 0.465 | 1.112 |
| 1920x1080 | 04 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 1920x1080 | 05 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 1920x1080 | 06 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 1920x1080 | 07 | 255 | 110 | 108 | 217 | 0.000 | 255.000 |
| 1920x1080 | 08 | 3 | 0 | 1 | 3 | 0.458 | 2.901 |
| 1920x1080 | 09 | 89 | 22880 | 1 | 82 | 0.506 | 89.250 |
| 1920x1080 | 10 | 64 | 4290 | 1 | 59 | 0.317 | 63.750 |
| 3024x1964 | 01 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 3024x1964 | 02 | 2 | 0 | 1 | 2 | 0.499 | 1.641 |
| 3024x1964 | 03 | 1 | 0 | 1 | 1 | 0.497 | 1.000 |
| 3024x1964 | 04 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 3024x1964 | 05 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 3024x1964 | 06 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 3024x1964 | 07 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 3024x1964 | 08 | 2 | 0 | 1 | 2 | 0.499 | 1.641 |
| 3024x1964 | 09 | 64 | 16900 | 1 | 59 | 0.518 | 63.750 |
| 3024x1964 | 10 | 91 | 7540 | 1 | 84 | 0.511 | 91.375 |

### Motion controls at 520 × 480

| Frame | Case | Mask | Over | Interior | RGBA | SDF vs geometry | Stock vs geometry |
|---|---:|---:|---:|---:|---:|---:|---:|
| 0 | 09 | 7 | 0 | 1 | 6 | 0.500 | 6.737 |
| 0 | 10 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 75 | 09 | 82 | 5460 | 1 | 76 | 0.487 | 82.285 |
| 75 | 10 | 13 | 1690 | 1 | 12 | 0.193 | 12.814 |
| 300 | 09 | 7 | 0 | 1 | 6 | 0.500 | 6.737 |
| 300 | 10 | 0 | 0 | 1 | 1 | 0.000 | 0.000 |
| 450 | 09 | 115 | 8580 | 1 | 105 | 0.500 | 114.750 |
| 450 | 10 | 7 | 0 | 1 | 6 | 0.263 | 6.737 |

## Reproduction

Use the [stock setup](fixtures.md#matched-smoke-captures) and sequential native debug builds. Run from the repository root with NumPy installed and a fresh output directory per phase.

```sh
export WGPU_BACKEND=metal
python3 -B specs/008-bevy-sdf-ui/verification/compare_stock.py /private/tmp/sdf-check-150 --capture
python3 -B specs/008-bevy-sdf-ui/verification/compare_stock.py /private/tmp/sdf-check-75 --capture --case 9 10 --frame 75 --size 520x480
```

The SDF_COVERAGE environment flag is confined to the comparison capture path. Unset it for ordinary color images. The script prints diagnostic records and does not authorize timing. The input pair is fixed at SDR, one physical pixel per unit, no MSAA and linear RGBA8.

### Binary identities

SHA-256 recorded for the complete three-size sweep before the neutral-modifier follow-up. The initial renderer correction affected the coverage of unwarped primitives. The follow-up retained this behavior for identity edits. Matched scenes have no domain modifiers. After that follow-up, all six 04/09/10 masks at both primary resolutions and all four 04/07/09/10 control color captures reproduced byte for byte.

```text
6050482d9cde6a5bf4a7efde37d1a2bac87a9f9b85bf62e308f01bd145ce5638  target/debug/examples/sdf_ui_stress
cbb98851d8ea5bf985bf0a0ce963a9d5d07f8592b206cbc5a08061042f4097b6  target/debug/examples/sdf_ui_showcase
c6746bcc2748f523e46eb884f9930b07ec9f0a98226d0b6608ce948d399809e8  target/debug/examples/sdf_reference
20c87ec02aaa1b83d93af37bba74a972339f39a76867844ec148a70424c4d890  target/debug/sdf-stock-probe
```

Final local rebuild identities for the independent drawing, neutral edits and motion checks

```text
8b2c7e79ce863764e49aa1bc38bcd04bffa0d8107ad41983354442f88e9a08d1  target/debug/examples/sdf_ui_stress
025bc0f06da916cb2b5984ff39bd77ddb2fcbce6abc81149610d6ec124aebe9e  target/debug/examples/sdf_ui_showcase
4624aca8db95aa762dfd11cb60e0739fa27997ff3ea5e52717575e6274e3ae06  target/debug/examples/sdf_reference
abcb8158104bfd2fc9386bf11e51d2779e872f1e7bb4d6324e416ee7ca62ad25  target/debug/sdf-stock-probe
```
