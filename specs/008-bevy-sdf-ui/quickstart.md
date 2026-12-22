# Validation guide for the planned feature

**Status** — Future acceptance guide. No SDF code or evidence is supplied by the plan. Commands referring to the proposed package, examples or baseline adapter become runnable after implementation. Run from the repository root. Do not start timings during planning.

## Preparation

Use George’s Mac with Metal, the checkout toolchain, the existing macOS debug target and the [mbx shim](../../docs/agents/rust-tools.md). No alternate target, profile, simulator or cache experiment. Existing debug builds may still consume space. Stop before a command that would change the target location. Keep evidence outside the target tree.

```sh
export PATH="$HOME/.local/share/bevy-tools/shims:$PATH"
command -v cargo
rustc -V
cargo clippy --version
git status --short --branch
git rev-parse HEAD
export WGPU_BACKEND=metal
export EVIDENCE="$(mktemp -d "$HOME/Downloads/sdf-ui-evidence.XXXXXX")"
```

Expect the Bevy shim, Rust compatible with 1.100.0 and a known revision. Use an existing writable evidence parent if Downloads is unavailable. Archive reviewed evidence before cleanup. Record any dirty build separately. Follow [focused verification](../../docs/agents/verification.md).

## Feature isolation

Future commands for the agreed existing debug target. The feature names are planned, not installed. Use the same output directory sequentially.

```sh
cargo tree -p bevy --no-default-features --features sdf_ui -e normal
cargo run --features sdf_ui --example sdf_ui_showcase
```

The first dependency tree must include layout and omit stock UI drawing. The second selects stock defaults as well, allowing the two-camera comparison. Inspect overlaid transparent regions, camera order and independent recovery on the same window. Timed SDF-only examples use the profile below.

## Correctness before timing

For each story first run its new assertion against the incomplete behavior, confirm the intended failure, then repeat against the change. Reject skipped or zero-test results. The planned integration test targets are listed in [the plan](plan.md#source-code-repository-root).

```sh
cargo test -p bevy_sdf --test geometry
cargo test -p bevy_sdf_ui --test composition
cargo test -p bevy_sdf_ui_render --test views
cargo test -p bevy_sdf_ui_render --test catalogue
cargo test -p bevy_sdf_ui_render --test fixtures
cargo clippy -p bevy_sdf -p bevy_sdf_ui -p bevy_sdf_ui_render --all-targets
cargo run --no-default-features --features sdf_ui --example sdf_ui_showcase
cargo run --no-default-features --features sdf_ui --example sdf_ui_stress -- --count 1000
```

- **Layout and views** — A stock camera remains unchanged beside a selected SDF view. Place one incompatible visual on each camera. Only those visuals are skipped and diagnosed. Correct targeting restores them without disrupting other content. Scroll nested clips, resize, rotate a 2× stretched ellipse by 45° and compare both stroke modes. Check fixed nodes and clip overrides.
- **Composition** — In the same container switch layers → union → smooth union. Check the first paint at a hard tie, red through transparent paint, independent mixing and group override/reset. Two circles followed by a rectangle cut two holes. Remove a circle to restore one hole’s area. Restore the original tree and remove the rectangle to promote the second circle. Reorder children and check the new last child supplies paint. Compare a zero-radius path and a 5-unit slot radius at two visual stroke widths. Check the true inward band at the overlap of two radius-5 disks and the 50% versus 75% opacity examples.
- **Catalogue** — Compare every [parameter entry](contracts/parameters.md) and every [source case](coverage.md#source-audit-acceptance-cases), both parts of case 4 included. Record ordinary and edge values, invalid edit recovery, zoom and effect toggles. Compare all nine profiles with [independent values](contracts/blending.md). Desktop interaction must be usable without text. Mobile behavior remains unverified until separately authorized.
- **Fixtures** — Require exact counts per measured frame, fixed distributions and preserved edits after returning from benchmark mode. Validate phase snapshots, containment, repeated seed and overlap outside timed trials.

For the native macOS debug gallery, use the [editor controls, Forge commands and verification matrix](evidence/catalogue.md#native-debug-verification). The reference drawings and Metal captures use the same phase identifiers.

See [the standalone stress application](evidence/fixtures.md) for the native debug controls, deterministic captures, input-only verification and stock adapter. The timing commands below remain reserved for the later measurement phase.

## Matched images

Build sequentially and retain copies of the resulting executables with their actual revision IDs and asset directory identities. Never attribute a dirty binary to clean HEAD. Example for one candidate still after a clean candidate build:

```sh
cargo build --no-default-features --features sdf_ui --example sdf_ui_showcase --example sdf_ui_stress
tools=.agents/tools/render-verification
python3 "$tools/capture.py" "$EVIDENCE/candidate" --revision HEAD --backend metal --scene audit-05-frame0 --size 256 256 --frames 1 -- target/debug/examples/sdf_ui_showcase --capture-v1 audit-05 --size 256x256 --frame 0
```

For the independent reference, the proposed test fixture generator uses the same capture arguments and writes a packed RGBA8 file to DUMP. Record its own version and review its analytic cases before comparison. Use the same scene metadata for both. With the reviewed reference in `$EVIDENCE/reference`:

```sh
python3 "$tools/compare_pixels.py" "$EVIDENCE/reference" "$EVIDENCE/candidate" "$EVIDENCE/diff" --tolerance 1
```

This generic diff is diagnostic. Compare coverage separately from paint and opacity. SC-002’s edge band is one physical pixel, maximum absolute coverage difference 0.05. CHK016 independently constrains geometry, bounds, derivatives, interior color, lights and effects. Compare continuous motion using matched phases. Stream comparisons and retain summary plus failures and representative frames to avoid accumulating full raw sequences. Missing details, shifted edges, wrong order, stale pixels and flicker fail even if aggregate scores look good.

## Measurement and optimization

After visual acceptance, save the untuned revision and enable O01 measurement. Use [the complete scene definitions and procedure](contracts/benchmarks.md). These example invocations each cover just one repeat:

```sh
target/debug/examples/sdf_ui_showcase --bench-v1 smooth --size 1920x1080 --repeat 1 --report "$EVIDENCE/smooth-1080-1.json"
target/debug/examples/sdf_ui_stress --bench-v1 100000-dense50-animated --size native --repeat 1 --report "$EVIDENCE/dense50-native-1.json"
target/debug/examples/sdf_ui_stress --bench-v1 match-02 --size 1920x1080 --repeat 1 --report "$EVIDENCE/match-02-1080-1.json"
```

The proposed stock-only adapter accepts the same match arguments. Link it to the pinned clean stock sources with the same example inputs and without the SDF package. Build sequentially through mbx against the existing debug target. Do not create a second target or modify clean upstream. Retain the two binaries independently. If this is unavailable, stock parity stays open.

Each distinct size has four showcase, 18 stress and ten stock comparison cases. Use three repeats, five seconds warm-up then 30 seconds measured, matched AB pairs for comparisons. Require every showcase repeat to meet 60 FPS for at least 95% of frames. Stress measures scaling without an FPS floor. Hold incorrect output and crashes for correction. Record a 60-second stall as a timeout with no speedup claim. After attempting the available baselines, follow [the optimization contract](contracts/optimization.md) and repeat the same evidence collection. Use stock noise separately for median and p95. Report Mac debug results only, missing counters, unresolved stock equivalence and unavailable capabilities explicitly.
