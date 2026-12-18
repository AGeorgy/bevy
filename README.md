# Radial gradient measurements

These files support the [fork branch](https://github.com/AGeorgy/bevy/tree/bc18e4fec62e6183f0bdc4a40489840784d9686f). The benchmark compares the baseline UI and renderer sources from `2dd36e64b` with the feature versions in the same debug workspace. The three changed runtime source files are `crates/bevy_ui/src/gradients.rs`, `crates/bevy_ui_render/src/gradient.rs` and `crates/bevy_ui_render/src/gradient.wesl`.

## Metal benchmark

Apple M1 Pro · macOS 27.3 · Rust 1.100.0 · debug · 18 December 2026

| 64 circles | Median update | p95 update |
| --- | ---: | ---: |
| `main` at `2dd36e64b`, centered | 10.807 ms | 11.701 ms |
| This PR, centered | 11.130 ms | 12.001 ms |
| This PR, offset (−10, −5) px | 10.870 ms | 11.955 ms |

The table shows medians of five run-level statistics for each case. Each round alternated the order of the two centered builds and finished with the displaced case.

## Repeat a run

Use a disposable checkout of the matching revision. Temporarily replace `examples/testbed/ui.rs` with the matching harness. Use `main.rs` for the baseline and `feature.rs` for the two feature cases.

```sh
export WGPU_BACKEND=metal CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
export RESULT="$(mktemp -d)"
unset OFFSET
# For the displaced feature run only, uncomment the following line.
# export OFFSET=1
cargo +1.100.0 test --example testbed_ui -- centered_performance --exact --ignored
cat "$RESULT/report.json"
```

Each process renders 64 three-stop circles of radius 30 px into a 512 × 512 texture. The displaced case uses a fixed offset of (−10, −5) px. Each update waits for the GPU. The app disables pipelined rendering, warms up for 120 frames, then measures 600 frames. Assertions check the pipeline and draw ranges before and after timing.

The rows in [summary.csv](summary.csv) are in execution order. Each median averages the two middle observations. Each p95 is the 570th sorted value. [frames.csv](frames.csv) records milliseconds per update rounded to six decimal places. This measures the whole offscreen update on one machine, including CPU work and GPU synchronization. It cannot isolate shader cost or establish release performance.

## Balanced comparison

`median(abs(A − B)) = 0.113 ms`

| PR vs upstream `2dd36e64b` | Frame delta | Faster rounds | Completion wait delta | Faster rounds |
| --- | ---: | ---: | ---: | ---: |
| Centered | -0.0785 ms | 16/24 | -0.040 ms | 24/24 |
| Displaced | -0.081 ms | 16/24 | -0.081 ms | 24/24 |

For each of 24 rounds we subtracted the baseline (A + B) / 2 from the new block median, then took the median of those differences. Negative numbers mean faster. The completion interval includes synchronization after the app update and does not measure GPU execution directly.

The same 64-circle scene ran in three persistent processes. Two used the baseline executable (A and B) and one used this PR (S centered and T displaced). Only one process rendered at a time. Each process warmed up for 120 frames. Each block used 15 settling frames and 80 timed frames. Each case occupied each of the four positions six times. This comparison adds 7,680 measured frames.

[Block results](balanced/rounds.csv) · [Raw samples](balanced/frames.csv) · [Statistics](balanced/stats.txt)

To reproduce, use the same testbed replacement procedure above with [balanced/main.rs](balanced/main.rs) on 2dd36e64b and [balanced/feature.rs](balanced/feature.rs) on bc18e4fec. Build each with `cargo +1.100.0 test --example testbed_ui --no-run`. Copy the two executables beside [run.py](balanced/run.py) as `main` and `feature`, respectively. Run `python3 run.py` and then `python3 analyze.py` in that directory. The statistics list the paired median followed by the seventh and eighteenth ordered differences as a guide to variation.

### Large gradients

A second run used four 512 × 512 tiles on a 1024 × 1024 target with a radius of 240 px and a displaced offset of (−80, −40) px. Twelve balanced rounds covered 3,840 frames. Median paired changes were -0.198 ms centered and -0.237 ms displaced. Repeat with `BIG=1 python3 run.py` and `BIG=1 python3 analyze.py`.

[Large blocks](balanced/large-rounds.csv) · [Large raw samples](balanced/large-frames.csv) · [Large statistics](balanced/large-stats.txt)

## ExtractedUiLayout

Apple M1 Pro · macOS 27.3 · Metal · Rust 1.100.0 · debug · 64 circles · 24 × 4 × 3 × 80 = 23,040

| | `2dd36e64b` − [#25289](https://github.com/bevyengine/bevy/pull/25289) | `2dd36e64b` |
| --- | --- | --- |
| `main` | [A](four/A.rs) | [C](four/C.rs) |
| `focal_offset` | [B](four/B.rs) · `cbffda7a5` | [D](four/D.rs) · `bc18e4fec` |

| Median update (ms) | A | B | C | D |
| --- | ---: | ---: | ---: | ---: |
| static | 13.331 | 13.104 | 12.892 | 12.950 |
| animate | 13.627 | 13.484 | 13.275 | 12.968 |
| resize | 14.850 | 15.150 | 14.550 | 14.586 |

| Median paired Δ (ms) | Layout (C − A) | Layout (D − B) | Focal (B − A) | Focal (D − C) |
| --- | ---: | ---: | ---: | ---: |
| static | -0.202 | -0.147 | -0.080 | -0.026 |
| animate | -0.548 | -0.526 | -0.180 | -0.141 |
| resize | -0.448 | -0.516 | +0.015 | -0.096 |

| | A, C | B, D |
| --- | --- | --- |
| static | `CENTER` | `CENTER` |
| animate | `position = CENTER` × 64 / frame | `focal_offset = offset` × 64 / frame |
| resize | 48–64 px · `CENTER` | 48–64 px · `CENTER` |

120 warm-up frames · 16 settling frames · 80 timed frames · `wall = edit + update + wait`

[Block results](four/rounds.csv) · [Raw samples](four/frames.csv) · [Statistics](four/stats.txt) · [Paired differences](four/effects.csv) · [run.py](four/run.py) · [analyze.py](four/analyze.py)

[Reproduction steps](four/reproduce.sh) · `bash "$evidence/four/reproduce.sh"` · `2dd36e64b` · `37a48e309` · `cbffda7a5` · `bc18e4fec` · [Cargo.lock](four/Cargo.lock)

## Browser checks

[bc18e4fec · 18 December 2026 · SHA-256](browser/verification.json)

The [interactive example](https://github.com/AGeorgy/bevy/blob/bc18e4fec62e6183f0bdc4a40489840784d9686f/examples/ui/styling/radial_gradient.rs) was built separately for WebGL2 and WebGPU with Rust 1.100.0 and wasm-bindgen 0.2.128. The [smoke test](browser/smoke.cjs) uses Playwright 1.62.1 with headless Chromium 151.0.7922.34 on macOS, 1280 × 720, device scale 1. Each backend was verified from the browser context and Bevy’s adapter log.

| Backend | Circle peak | Ellipse peak | Pixels changed after reset |
| --- | --- | --- | ---: |
| [WebGL2](browser/webgl2/results.json) · [ANGLE Metal](browser/webgl2/adapter.txt) | (792.5, 302.5) | (935, 530.5) | 0 |
| [WebGPU](browser/webgpu/results.json) · [Metal 3, non-fallback](browser/webgpu/browser.json) | (792.5, 302.5) | (935, 530.5) | 0 |

All four matching PNGs were byte-identical across the two backends. Both passed without shader or pipeline errors. The references and silhouettes remained unchanged. [WebGL2 captures](browser/webgl2) · [WebGPU captures](browser/webgpu)

The test drags the circle from (848, 342) to (792, 302) and the ellipse from (848, 562) to (936, 530). Each peak is the mean of the brightest pixel centers, with a tolerance of one pixel per axis. The script checks the reference shapes, the inactive shape, all four silhouettes, and the full frame after pressing R. These checks cover automated mouse input in Chromium on this Mac.

### Repeat the browser checks

Run from the root of the PR checkout. Copy [smoke.cjs](browser/smoke.cjs) to `target/focal/browser/smoke.cjs` first. Use wasm-bindgen-cli 0.2.128.

```sh
rustup target add --toolchain 1.100.0 wasm32-unknown-unknown
out="$PWD/target/focal/browser"
npm install --prefix "$out" playwright@1.62.1
export PW="$out/node_modules/playwright"
node "$PW/cli.js" install chromium --only-shell
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
for backend in webgl2 webgpu; do
  cargo +1.100.0 build --locked --target wasm32-unknown-unknown --example radial_gradient --features "$backend" || break
  wasm-bindgen --target web --out-dir "$out/$backend" --out-name radial_gradient target/wasm32-unknown-unknown/debug/examples/radial_gradient.wasm || break
  node "$out/smoke.cjs" "$backend" || break
done
```

## `cbffda7a5` · 14 December 2026

### CPU precision and timing

The [isolated CPU test](cpu/measure.rs) compares both versions of `radial_payload` using 100,000 ellipses with exactly representable rim points. Each point is also sampled one representable step inside and outside. Both versions classified all 300,000 cases correctly. For the 100,000 interior samples, the previous coefficient differed from the analytic reference rounded to f32 in 210 cases. The new calculation matched all of them. These were coefficient differences, not observed image defects.

| Focus | Previous | Compensated | Paired change |
| --- | ---: | ---: | ---: |
| Centered | 21.35 ns | 21.33 ns | -0.06% |
| Interior | 145.04 ns | 138.93 ns | -4.11% |
| One step inside | 140.42 ns | 134.84 ns | -4.06% |
| Rim contact | 225.63 ns | 217.53 ns | -3.60% |

These are debug nanoseconds per CPU payload calculation, with 24 alternating pairs of 65,536 calls per case. The centered path returns before this helper. The paired change is the median of within-round percentages. The results are specific to this Mac. Browser checks cover rendering and input, not performance.

Append the contents of [measure.rs](cpu/measure.rs) to `crates/bevy_ui_render/src/gradient.rs` in a disposable checkout of cbffda7a5. Run `cargo +1.100.0 test -p bevy_ui_render --lib cpu_compare -- --nocapture`. [Timing data](cpu/samples.csv)

### Rendering checks

All six Metal regressions passed, including the two-cycle resize test. The shader file was unchanged. For the [interval check](interval_reference.rs) and [precision check](precision_frames.rs), all 1,966,080 pixels across 30 frames matched the prior implementation. Append both checks to `tests/radial_gradient.rs` in disposable checkouts of both PR revisions. Set `DUMP` and `PRECISION` to distinct absolute paths for each run. Run `cargo test --test radial_gradient -- --ignored --test-threads=1 interval_reference precision_frames` and compare the corresponding raw RGBA files. The interval hash was `0b7c35ef63075ddb26dc7f277016b1d64c19c609a50dbe5bc1edffd8aee90a94` and the precision hash was `231a74ba5960d70100e33873d2ba6ccd954ec44742bebcd7866549d0352eb5e9` (SHA-256).

### Native example captures

The [interactive example](https://github.com/AGeorgy/bevy/blob/cbffda7a5da4caf310c7d0ddb8b1feb7b02d8ccf/examples/ui/styling/radial_gradient.rs) was run with a 920 × 660 logical window. A temporary capture system called the example’s own focus update with normalized offsets (−0.20, −0.18) for the circle and (+0.23, −0.17) for the ellipse, then triggered reset. The PNGs are direct Bevy window captures. Compare the initial and reset files with `cmp centered.png reset.png`.
