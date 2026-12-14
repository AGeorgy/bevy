# Radial gradient measurements

These files support the [fork branch](https://github.com/AGeorgy/bevy/tree/aa7407ec598b99f94bcf5511078a7bc6fc4c20ed). The benchmark compares the baseline UI and renderer sources from `451aa55b1` with the feature versions in the same debug workspace. The three changed runtime source files are `crates/bevy_ui/src/gradients.rs`, `crates/bevy_ui_render/src/gradient.rs` and `crates/bevy_ui_render/src/gradient.wesl`.

## Metal benchmark

Apple M1 Pro · macOS 27.2.1 · Rust 1.100.0 · debug · 14 December 2026

| 64 circles | Median update | p95 update |
| --- | ---: | ---: |
| `main` at `451aa55b1`, centered | 11.821 ms | 13.328 ms |
| This PR, centered | 11.821 ms | 12.872 ms |
| This PR, offset (−10, −5) px | 11.759 ms | 12.707 ms |

The table shows medians of five run-level statistics for each case. Each round alternated the order of the two centered builds and finished with the displaced case.

## Repeat a run

Use a disposable checkout of the matching revision. Temporarily replace `examples/testbed/ui.rs` with the matching harness. Use `main.rs` for the baseline and `feature.rs` for the two feature cases.

```sh
export WGPU_BACKEND=metal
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

| Single formula vs shortcut | Frame delta | Faster rounds | Completion wait delta | Faster rounds |
| --- | ---: | ---: | ---: | ---: |
| Centered | +0.021 ms | 10/24 | -0.005 ms | 16/24 |
| Displaced | +0.102 ms | 10/24 | -0.008 ms | 14/24 |

These measurements isolate the [single-formula change](https://github.com/AGeorgy/bevy/compare/1cb4593cc...aa7407ec5) between two versions of the PR. For each of 24 rounds we subtracted the previous block median from the new block median, then took the median of those differences. Negative numbers mean faster. The completion interval includes synchronization after the app update and does not measure GPU execution directly.

The same 64-circle scene ran in four persistent processes. Two used the baseline executable (A and B), one used the previous PR (C centered and D displaced), and one used this PR (S centered and T displaced). Only one process rendered at a time. Each process warmed up for 120 frames. Each block used 15 settling frames and 80 timed frames. Each case occupied each of the six positions four times. This comparison adds 11,520 measured frames.

[Block results](balanced/rounds.csv) · [Raw samples](balanced/frames.csv) · [Statistics](balanced/stats.txt)

To reproduce, use the same testbed replacement procedure above with [balanced/main.rs](balanced/main.rs) on 451aa55b1 and [balanced/feature.rs](balanced/feature.rs) on 1cb4593cc and aa7407ec5. Build each with `cargo +1.100.0 test --example testbed_ui --no-run`. Copy the three executables beside [run.py](balanced/run.py) as `main`, `old` and `natural`, respectively. Run `python3 run.py` and then `python3 analyze.py` in that directory. The statistics list the paired median followed by the seventh and eighteenth ordered differences as a guide to variation.

## Rendering checks

Five Metal regressions passed, including the translucent stop and adjacent value. A supplemental [interval check](interval_reference.rs) matched all 917,504 pixels across 14 frames against the previous shader. To repeat, append the check to `tests/radial_gradient/render.rs` in disposable checkouts of both PR revisions. Set `DUMP` to a different absolute output file for each revision and run `cargo test --test radial_gradient -- --ignored interval_reference`. Both raw RGBA files had SHA-256 `0b7c35ef63075ddb26dc7f277016b1d64c19c609a50dbe5bc1edffd8aee90a94`.

All three native images and eight browser images were captured again. They are byte-identical to their counterparts in the previous evidence commit.

## Native example captures

The [interactive example](https://github.com/AGeorgy/bevy/blob/aa7407ec598b99f94bcf5511078a7bc6fc4c20ed/examples/ui/styling/radial_gradient.rs) was run with a 920 × 660 logical window. A temporary capture system called the example’s own focus update with normalized offsets (−0.20, −0.18) for the circle and (+0.23, −0.17) for the ellipse, then triggered reset. The PNGs are direct Bevy window captures. Compare the initial and reset files with `cmp centered.png reset.png`.

## Browser checks

The [interactive example](https://github.com/AGeorgy/bevy/blob/aa7407ec598b99f94bcf5511078a7bc6fc4c20ed/examples/ui/styling/radial_gradient.rs) was built separately for WebGL2 and WebGPU with Rust 1.100.0 and wasm-bindgen 0.2.128. The [smoke test](browser/smoke.cjs) uses Playwright 1.62.0 with headless Chromium 151.0.7922.34 on macOS, 1280 × 720, device scale 1. Each backend was verified from the browser context and Bevy’s adapter log.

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
npm install --prefix "$out" playwright@1.62.0
export PW="$out/node_modules/playwright"
node "$PW/cli.js" install chromium --only-shell
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
for backend in webgl2 webgpu; do
  cargo +1.100.0 build --locked --target wasm32-unknown-unknown --example radial_gradient --features "$backend" || break
  wasm-bindgen --target web --out-dir "$out/$backend" --out-name radial_gradient target/wasm32-unknown-unknown/debug/examples/radial_gradient.wasm || break
  node "$out/smoke.cjs" "$backend" || break
done
```
