# Untimed SDF workloads

Worktree based on **feat(sdf-ui): add nested editing and fix hard-edge rendering** (`abeb2d549`). Native macOS debug, Apple M1 Pro, Metal, Forge, the existing target/debug. No timing data or optimization trials. This covers T071–T079. The [fixture contract](../contracts/benchmarks.md) specifies stimulus version 1.

## Interactive application

From the repository root, run

```sh
export CARGO_TARGET_DIR="$PWD/target" WGPU_BACKEND=metal
manifest=specs/008-bevy-sdf-ui/verification/features/Cargo.toml
docs/agents/sdf-forge build --manifest-path "$manifest" --features drawing --example sdf_ui_stress --example sdf_ui_showcase
target/debug/examples/sdf_ui_stress --count 1000
```

With no arguments the default is 1,000 spread-out opaque shapes at rest. The title reports the requested count, the last submitted top-level count, distribution, motion and physical size. Submission counts refer to encoded draws. Inspect captures separately for pixel correctness.

| Control | Action |
|---|---|
| 1, 2, 3 | Select 1,000, 10,000 or 100,000 |
| Left and Right | Cycle static and animated versions of spread100, dense100 and dense50 |
| Up and Down | Double or halve the count, with a minimum of one |
| Equals and Minus | Change the count by one |
| Space and R | Pause or resume, and reset the motion phase |
| F and Escape | Toggle borderless fullscreen, and close after pending GPU work completes |

The untuned path evaluates each submitted expression across the full target. A large load can leave the window slow to respond. Start with a smaller count when inspecting the controls. Counts and transforms are checked before submission. The renderer splits large streams at complete top-level boundaries and preserves polygon data, clips, nested Boolean expressions and opacity layers. It never uses a partial expression to satisfy a binding limit. Non-splittable programs outside device limits are diagnosed.

## Capture and input verification

Use fresh absolute paths. Example commands use the same binaries as the interactive app.

```sh
out=$(mktemp -d)
stress=target/debug/examples/sdf_ui_stress
gallery=target/debug/examples/sdf_ui_showcase
"$stress" --verify-v1 1000-dense50-animated --size 1920x1080 --report "$out/inputs.json"
"$stress" --verify-v1 diag-panels --size native --report "$out/panels.json"
DUMP="$out/stress.rgba" "$stress" --capture-v1 1000-dense50-animated --size 512x320 --frame 150
DUMP="$out/zoom.rgba" "$gallery" --capture-v1 zoom --size 512x320 --frame 300
docs/agents/sdf-forge run --manifest-path "$manifest" --features drawing --bin stress_live
```

The verify command constructs inputs at frames 0, 150, 300 and 450. Reports include a same-build fingerprint and explicit null timing data. Stress and diagnostic reports record conservative painted bounds before the AA fringe and optional effects, ordered as left, top, right, bottom. The bounds for every diagnostic at each 1080p anchor were checked against the viewport. On this Mac native input dimensions came from the main display reported by system_profiler. Capture requires explicit dimensions, uses one linear RGBA8 drawable and stores raw bytes. Frame j selects j/60 seconds for j from 0 to 1799. Interactive motion uses continuous elapsed time. The standalone scripts run in separate processes so the gallery's edits, selection and camera are untouched. Timing became available after gate C. See [the control protocol](../quickstart.md#serial-mac-control-run).

## Observations

- All 18 stress inputs passed allocation, motion and containment tests at both 1920 × 1080 and 3024 × 1964 for four quarter-turn anchors. The 8, 24 and 64 pixel counts were (598, 299, 103), (5996, 3003, 1001) and (59999, 30004, 9997).
- The windowed probe captured nine stages at 480 × 320. It started with 37 entries, selected 38, traversed all six scenarios, paused, reset and exited. It checked the scene count, submission count, window title and rendered content.
- Metal returned all six 1,000-shape cases at 512 × 320. At 240 × 168 it also returned 10,000 and 100,000 entries for dense50-animated at frame 150. The large captures test ordered submissions at a reduced pixel count.
- A 1,000-shape spread100-static capture at 1920 × 1080 repeated byte-for-byte. The 3024 × 1964 smoke capture used 37 dense50-animated entries. Full-resolution GPU execution of the entire matrix remains unverified.
- All four showcase scripts submitted 146 entries at 512 × 320 at frame 300. The smooth script repeated byte-for-byte. Every diagnostic produced a four-phase input report at 1920 × 1080. The independent capture routes returned diag-sparse (1,000 at 480 × 320), diag-dense (5,000), diag-panels (200), diag-lines (10,000) and diag-zoom (50,000). The last four used 320 × 192. All diagnostic captures used frame 150.
- No mobile, Windows, Linux, release, performance or stock eligibility claim follows from these checks.

## Overlap

Each entry gives pre-occlusion incidences divided by occupied pixels, excluding the AA fringe. A distance test handles the interior and exterior. Near the edge the checker intersects the open pixel square with the contour in screen axes, including thickened dashes and the stationary points and corner distances of the quadratic stroke. Both dense opacities share the same geometry. Static scenes use phase zero. The dense ratio exceeded spread at every anchor.

| Size | Count | Frame | Spread | Dense |
|---|---:|---:|---:|---:|
| 1920 × 1080 | 1000 | 0 | 300968 / 298434 = 1.0085 | 301088 / 252422 = 1.1928 |
| 1920 × 1080 | 1000 | 150 | 459101 / 446299 = 1.0287 | 458748 / 335715 = 1.3665 |
| 1920 × 1080 | 1000 | 300 | 301036 / 294463 = 1.0223 | 301051 / 251298 = 1.1980 |
| 1920 × 1080 | 1000 | 450 | 176183 / 174652 = 1.0088 | 176443 / 162861 = 1.0834 |
| 1920 × 1080 | 10000 | 0 | 2950267 / 1505394 = 1.9598 | 2950099 / 516128 = 5.7158 |
| 1920 × 1080 | 10000 | 150 | 4494983 / 1653806 = 2.7180 | 4495384 / 548416 = 8.1970 |
| 1920 × 1080 | 10000 | 300 | 2950765 / 1486228 = 1.9854 | 2950937 / 527133 = 5.5981 |
| 1920 × 1080 | 10000 | 450 | 1729119 / 1179389 = 1.4661 | 1729765 / 499210 = 3.4650 |
| 1920 × 1080 | 100000 | 0 | 29472433 / 1746162 = 16.8784 | 29472698 / 555011 = 53.1029 |
| 1920 × 1080 | 100000 | 150 | 44909476 / 1809514 = 24.8185 | 44905579 / 592355 = 75.8086 |
| 1920 × 1080 | 100000 | 300 | 29473356 / 1769554 = 16.6558 | 29471835 / 575284 = 51.2301 |
| 1920 × 1080 | 100000 | 450 | 17274214 / 1716483 = 10.0637 | 17272176 / 542507 = 31.8377 |
| 3024 × 1964 | 1000 | 0 | 301056 / 300127 = 1.0031 | 301166 / 297649 = 1.0118 |
| 3024 × 1964 | 1000 | 150 | 458873 / 457168 = 1.0037 | 458779 / 440417 = 1.0417 |
| 3024 × 1964 | 1000 | 300 | 301127 / 300057 = 1.0036 | 300877 / 292120 = 1.0300 |
| 3024 × 1964 | 1000 | 450 | 176411 / 176206 = 1.0012 | 176291 / 173918 = 1.0136 |
| 3024 × 1964 | 10000 | 0 | 2950397 / 2511299 = 1.1748 | 2950323 / 1353253 = 2.1802 |
| 3024 × 1964 | 10000 | 150 | 4495200 / 3357103 = 1.3390 | 4495356 / 1463417 = 3.0718 |
| 3024 × 1964 | 10000 | 300 | 2949955 / 2444748 = 1.2066 | 2949249 / 1344543 = 2.1935 |
| 3024 × 1964 | 10000 | 450 | 1728414 / 1579981 = 1.0939 | 1728711 / 1103272 = 1.5669 |
| 3024 × 1964 | 100000 | 0 | 29472613 / 5314129 = 5.5461 | 29472507 / 1525342 = 19.3219 |
| 3024 × 1964 | 100000 | 150 | 44905275 / 5406656 = 8.3056 | 44905584 / 1582118 = 28.3832 |
| 3024 × 1964 | 100000 | 300 | 29472618 / 5338580 = 5.5207 | 29472078 / 1547854 = 19.0406 |
| 3024 × 1964 | 100000 | 450 | 17273418 / 5171556 = 3.3401 | 17272200 / 1497747 = 11.5321 |

## Matched smoke captures

The external adapter uses the clean base **Fix start of non-spatial sounds playing at the wrong rate (#26793)** (`addd6a4822e8ef2cb462c224a9007d3fd555cf95`). The stock manifest contains no SDF dependency. Both sides import the same immutable stimulus description. Build the candidate first to populate the isolated consumer lockfile. On a fresh checkout, prepare the stock export once, then build sequentially in the existing debug target.

```sh
stock=specs/008-bevy-sdf-ui/verification/stock
bash "$stock/prepare.sh"
docs/agents/sdf-forge build --manifest-path "$stock/Cargo.toml"
DUMP="$out/stock.rgba" target/debug/sdf-stock-probe --capture-v1 match-07 --size 520x480 --frame 150
DUMP="$out/sdf.rgba" "$stress" --capture-v1 match-07 --size 520x480 --frame 150
```

The preparation script exports the pinned commit to a temporary directory and creates a local ignored upstream link. It refuses to replace an existing link. The lockfile uses the already resolved candidate dependency versions. No stock source was edited.

All ten pairs were captured at 520 × 480 at frame 150. The table shows maximum absolute channel difference in linear RGBA8 and the number of pixels with any channel difference above one byte. These are diagnostics. Eligibility needs separate edge, interior, gradient and motion review at reference dimensions.

| Case | Maximum | Pixels above one byte |
|---|---:|---:|
| 01 | 2 | 260 |
| 02 | 11 | 3120 |
| 03 | 5 | 2080 |
| 04 | 34 | 520 |
| 05 | 2 | 260 |
| 06 | 2 | 260 |
| 07 | 2 | 260 |
| 08 | 12 | 2948 |
| 09 | 20 | 6194 |
| 10 | 9 | 260 |

The first run put the origin of a 21-pixel-tall rectangle at 9.5 instead of 10. Snapping the origin before motion on both sides reduced the maximum difference in match-01 from 117 to 2. A center-row conic regression test then reproduced reversed quarter turns on Metal. Explicit horizontal directions reduced match-07 from 83 to 2. The largest remaining differences are the inward border and transformed rectangle. Shadow equivalence also remains conditional. No stock pair has been admitted to performance comparisons.

SHA-256 identities for the matched smoke captures, recorded before switching builds

```text
c7e54bef63b32e019b164ced166d413c2d067365a38ba41e2c648ac92d092aab  target/debug/examples/sdf_ui_stress
3a2227e9e5ee006c20e72a720d291d77843a7f3b910e8a570581d2958cfd2d97  target/debug/examples/sdf_ui_showcase
e592465a11839e2675d82a2c10cc9c579ea13526cdc316959947a23b34fb872f  target/debug/sdf-stock-probe
```
