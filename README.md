# Radial gradient measurements

These files support the [fork branch](https://github.com/AGeorgy/bevy/tree/c87feba6e6f54d905185bba76924cd01741c0281). The benchmark compares the baseline UI and renderer sources from `09695a8fb` with the feature versions in the same debug workspace. The three changed runtime source files are `crates/bevy_ui/src/gradients.rs`, `crates/bevy_ui_render/src/gradient.rs` and `crates/bevy_ui_render/src/gradient.wesl`.

## Repeat a run

Use a disposable checkout of the matching revision. Temporarily replace `examples/testbed/ui.rs` with the matching harness. Use `main.rs` for the baseline and `feature.rs` for the two feature cases.

```sh
export WGPU_BACKEND=metal
export RESULT="$(mktemp -d)"
unset OFFSET
# For the displaced feature run only, uncomment the following line.
# export OFFSET=1
cargo +1.97.1 test --example testbed_ui -- centered_performance --exact --ignored
cat "$RESULT/report.json"
```

Each process renders 64 three-stop circles of radius 30 px into a 512 × 512 texture. The displaced case uses a fixed offset of (−10, −5) px. Each update waits for the GPU. The app disables pipelined rendering, warms up for 120 frames, then measures 600 frames. Assertions check the pipeline and draw ranges before and after timing.

The rows in [summary.csv](summary.csv) are in execution order. Each median averages the two middle observations. Each p95 is the 570th sorted value. [frames.csv](frames.csv) records milliseconds per update rounded to six decimal places. This measures the whole offscreen update on one machine, including CPU work and GPU synchronization. It cannot isolate shader cost or establish release performance.

## Native example captures

The [interactive example](https://github.com/AGeorgy/bevy/blob/c87feba6e6f54d905185bba76924cd01741c0281/examples/ui/styling/radial_gradient.rs) was run with a 920 × 660 logical window. A temporary capture system called the example’s own focus update with normalized offsets (−0.20, −0.18) for the circle and (+0.23, −0.17) for the ellipse, then triggered reset. The PNGs are direct Bevy window captures. Compare the initial and reset files with `cmp centered.png reset.png`.
