# SDF UI validation guide

The working renderer has passed the local [correctness gate](evidence/correctness.md). The [reduced baseline](evidence/baseline.md) controls entry into optimization. Run commands from the repository root after [preparation](#preparation).

## Preparation

Use George’s Mac with Metal, the checkout toolchain and [LLVM with mbx](../../docs/agents/rust-tools.md). Confirm the Bevy Cargo shim is active. Leave `CARGO_TARGET_DIR` unset for root builds. Use the same managed `target/debug` sequentially. Stop before any command that would create a second target, change profile or start a simulator or cache experiment. Use a fresh ignored evidence directory for each run.

```sh
unset CARGO_TARGET_DIR
command -v cargo
rustc -V
cargo clippy --version
git status --short --branch
git rev-parse HEAD
export WGPU_BACKEND=metal
mkdir -p "$PWD/.cargo/bevy-evidence"
EVIDENCE=$(mktemp -d "$PWD/.cargo/bevy-evidence/sdf-ui.XXXXXX")
export EVIDENCE
```

Confirm `EVIDENCE` exists before proceeding. Record the revision, backend and toolchain. Record any dirty build separately. Follow [focused verification](../../docs/agents/verification.md).

Before nested manifests or optional Forge runs, [verify the managed root link](../../docs/agents/rust-tools.md#managed-targets). If the root target is absent, run `cargo build -p bevy_ptr` from the checkout root first. Require a live `target` link into `$HOME/src/bevy/.cargo/mbx-cache/targets`. Pass `--target-dir "$PWD/target"` only on individual nested commands. Never create a nested target or export a global override. Stop at the [50 GiB guard](../../docs/agents/rust-tools.md#target-size-guard).

For new runs use the Cargo commands below. Earlier evidence notes include Forge reproduction commands. To reproduce them, use `docs/agents/sdf-forge` directly in place of `cargo` with the same arguments and target directory. Never stack Forge with mbx. Match the toolchain and compiler backend for each control and candidate. Rebuild both sides when switching backends and keep historical measurements separate.

## Routine optimization timing

Use the [three-minute total budget](contracts/benchmarks.md#routine-optimization-budget) for each step starting with O04. After untimed visual checks, run the following once from the repository root with a new directory outside target.

```sh
python3 -B specs/008-bevy-sdf-ui/verification/screen.py "$EVIDENCE/o04"
```

The default is scroll, 1920 × 1080 (Full HD), one bounds-only control followed by 8, 16, 32 and 64 pixel tiles. For a later step use `--case`, `--control` and `--variants` to choose one representative workload and its alternatives. Pass `--spent N` to charge earlier timing seconds to the same step. Never reset the deadline to complete missed runs. The runner includes startup and waits. Keep formal commands below for explicitly requested verification only.

## Feature isolation

Use the same output directory sequentially.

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

For the native macOS debug gallery, use the [editor controls and verification matrix](evidence/catalogue.md#native-debug-verification). The reference drawings and Metal captures use the same phase identifiers.

See [the standalone stress application](evidence/fixtures.md) for the native debug controls, deterministic captures, input-only verification and stock adapter. Run the timing commands below only after the visual gate.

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

After visual acceptance, save the untuned revision and enable O01 measurement. Follow [reduced gate B](contracts/benchmarks.md#reduced-gate-b) first. The three-repeat protocol below applies to later verification. Use [the complete scene definitions and procedure](contracts/benchmarks.md). These example invocations each cover just one repeat:

```sh
target/debug/examples/sdf_ui_showcase --bench-v1 smooth --size 1920x1080 --repeat 1 --report "$EVIDENCE/smooth-1080-1.json"
target/debug/examples/sdf_ui_stress --bench-v1 100000-dense50-animated --size native --repeat 1 --report "$EVIDENCE/dense50-native-1.json"
target/debug/examples/sdf_ui_stress --bench-v1 match-02 --size 1920x1080 --repeat 1 --report "$EVIDENCE/match-02-1080-1.json"
```

The stock-only adapter accepts the same match arguments. Link it to the pinned clean stock sources with the same example inputs and without the SDF package. Build both sides sequentially with the same LLVM toolchain and mbx against the existing debug target. Do not create a second target or modify clean upstream. Retain the two binaries independently. If this is unavailable, stock parity stays open.

For later exhaustive verification, each distinct size has four showcase, 18 stress and ten stock comparison cases. Use three repeats, five seconds warm-up then 30 seconds measured, matched AB pairs for comparisons. Require every showcase repeat to meet 60 FPS for at least 95% of frames. Stress measures scaling without an FPS floor. Hold incorrect output and crashes for correction. Record a 60-second stall as a timeout with no speedup claim. After attempting the available baselines, follow [the optimization contract](contracts/optimization.md) and repeat the same evidence collection. Use stock noise separately for median and p95. Report Mac debug results only, missing counters, unresolved stock equivalence and unavailable capabilities explicitly.

### Serial Mac control run

The exhaustive run is stopped. Preserve its evidence. For the shortened gate, `verification/short_baseline.py` consumes the existing runs directory with the original identity and budget.json. The latter records the start and deadline as Unix seconds. Never recreate the budget to retry. The runner reuses the saved scroll reports and skips existing cases. Do not restart the exhaustive command below until the later full verification phase.

Use the verified stock export and the isolated drawing consumer from [the fixture guide](evidence/fixtures.md). Keep the same native debug target for both builds.

```sh
export WGPU_BACKEND=metal RUST_LOG=warn
v=specs/008-bevy-sdf-ui/verification
cargo build --target-dir "$PWD/target" --manifest-path "$v/features/Cargo.toml" --features drawing --example sdf_ui_showcase --example sdf_ui_stress
cargo build --target-dir "$PWD/target" --manifest-path "$v/stock/Cargo.toml"
# Compare the instrumented captures with gate C before collecting timings.
EVIDENCE=$(mktemp -d "$PWD/.cargo/bevy-evidence/sdf-baseline.XXXXXX")
export EVIDENCE
python3 -B "$v/baseline.py" "$EVIDENCE/runs" > "$EVIDENCE/progress.log"
```

Use the same directory to resume between attempts. A changed identity or failed report requires investigation and a fresh directory. Keep the old directory. The runner captures O01 separately with `SDF_O01=1` before each untuned case and size. Leave this variable unset for production intervals. Only 01–06 currently qualify for the three alternating matched pairs. The runner invokes `sdf_ui_stress --compare-v1` with six paths in stock/untuned order and checks both metrics from raw samples. See [the control record](evidence/baseline.md) for limitations.

### Isolated viewport experiments

With the current drawing examples, `target/debug/examples/sdf_ui_stress --schedule-v1 O02` lists the A4 fixtures. Append exactly one `--variant o02-grid` or `--variant o02-tree` to an SDF capture or measurement. Omit the option or select `--variant untuned` to use the ordinary control. Use distinct report paths. The original control binaries remain archived separately. No selector is installed in normal interactive use.

```sh
DUMP="$EVIDENCE/scroll-grid.rgba" SDF_BOUNDED_CAPTURE=1 target/debug/examples/sdf_ui_showcase --capture-v1 scroll --size 1920x1080 --frame 150 --variant o02-grid
```

Check the actual mode, fallback and rejection count. A variant with no rejection supplies no evidence of saved work. A completed single run cannot justify a default change. See [initial comparisons](evidence/variants.md).

### Transformed bounds and paired spatial checks

Use the same drawing consumer and target as the viewport experiments. Append `--variant o03-bounds` to an SDF capture or measurement to enable the conservative fragment guard. The independent audit examples accept the same option. An untuned replay has no guard. The audit oracle always runs independently without variant arguments. Compare the output before timing.

```sh
DUMP="$EVIDENCE/arch.rgba" target/debug/examples/sdf_ui_showcase --capture-v1 audit-03 --size 256x256 --frame 17 --variant o03-bounds
DUMP="$EVIDENCE/arch-reference.rgba" target/debug/examples/sdf_reference --capture-v1 audit-03 --size 256x256 --frame 17
cmp "$EVIDENCE/arch.rgba" "$EVIDENCE/arch-reference.rgba"
```

For targeted A4 pairs, preserve the executable and source fingerprint. Supply `SDF_SESSION` as JSON with the same `source_sha256`, `fixture` case ID and schedule 1 on each side. Run the same 1080p case with the same executable, alternating untuned and selected mode for repeats 1 through 3. Save a sibling .log for each .json. The following audits six reports in acquisition order. It reads no other benchmark series.

```sh
mode=o03-bounds
python3 -B specs/008-bevy-sdf-ui/verification/spatial_pairs.py scroll "$mode" "$EVIDENCE/$mode"-{1,2,3}-{untuned,"$mode"}.json
```

`bounded_total` counts entries with a partial-screen guard across sampled frames. It does not measure fragments skipped. `rejected_total` counts whole entries removed by viewport indexing. These are separate measures. Inspections, unbounded fields and unsupported influence retain full evaluation.

### Screen tiles

Use `--variant o04-8`, `o04-16`, `o04-32` or `o04-64` on a capture or timed case. The number is the square tile side in physical pixels. Build the examples through Cargo with mbx as above. These untimed checks use an odd-sized replay to exercise partial edge tiles. Routine timing uses Full HD.

```sh
export SDF_BOUNDED_CAPTURE=1
for mode in untuned o04-8 o04-16 o04-32 o04-64; do
    DUMP="$EVIDENCE/$mode.rgba" target/debug/examples/sdf_ui_showcase --capture-v1 scroll --size 481x323 --frame 150 --variant "$mode"
    cmp "$EVIDENCE/untuned.rgba" "$EVIDENCE/$mode.rgba"
done
unset SDF_BOUNDED_CAPTURE
```

Check the actual mode, tile dimensions, membership count and fallback in addition to the pixels. Timing reports include per-frame `tiles.build_ns`, `tiles.mask_bytes`, `tiles.entries` and `tiles.memberships`. Build time covers CPU classification and packing. GPU uploads and submission waits are included in end-to-end frame time. For paired verification use the [pair audit](verification/spatial_pairs.py) with the matching session control, either `--control untuned` or `--control o03-bounds`. Keep separate report paths for each control, scene, tile size and repeat.

### Compact tile lists

Select `o05-serial` or `o05-parallel` on captures or a development screen. Both use 32-pixel tiles. The direct dependency on the workspace's `bevy_tasks` provides the existing compute pool. Compare against the same size mask once within the shared budget.

```sh
python3 -B specs/008-bevy-sdf-ui/verification/screen.py "$EVIDENCE/o05" --case scroll --control o04-32 --variants o05-serial o05-parallel
```

`tiles.list_bytes` includes the offset table, candidate IDs, padding and parameter vector. Each tile has an exclusive end offset. `tiles.unrestricted` gives the number of unbounded or otherwise unfiltered steps per frame, included in logical memberships. `tiles.bands` reports CPU partitions. The immediate control continues to report `tiles.mask_bytes`. Use fixed-phase captures to compare membership and storage, since time-driven trials sample different animation phases.

### Direct candidate evaluation

Select `o06-tiled` for direct traversal. Compare with `o05-serial` on the same Full HD scene. The capture-only `tile-layers` fixture exercises nested opacity and a clipped overlap at a tile edge. Use fresh output names.

```sh
for mode in untuned o06-tiled; do
    DUMP="$EVIDENCE/layers-$mode.rgba" target/debug/examples/sdf_ui_showcase --capture-v1 tile-layers --size 193x165 --frame 0 --variant "$mode"
done
cmp "$EVIDENCE/layers-untuned.rgba" "$EVIDENCE/layers-o06-tiled.rgba"
python3 -B specs/008-bevy-sdf-ui/verification/screen.py "$EVIDENCE/o06" --case scroll --control o05-serial --variants o06-tiled
```

O06 stores explicit record addresses for every tile instruction. The reported `unrestricted` count is zero because no step is implicit. Membership counts describe the prepared stream. They do not measure shader invocations.

### Empty tile exits

Use `o07-empty` with the same direct tile lists as `o06-tiled`. Run the same-target check before the budgeted screen.

```sh
cargo run --target-dir "$PWD/target" --manifest-path specs/008-bevy-sdf-ui/verification/features/Cargo.toml --features drawing --bin empty_tiles
python3 -B specs/008-bevy-sdf-ui/verification/screen.py "$EVIDENCE/o07" --case scroll --control o06-tiled --variants o07-empty
```

The report's `early_exit` section counts empty cells and eligible viewport pixels per frame. A tile with any instruction remains eligible for traversal. Check activation and fallback separately. Do not equate eligible area with avoided fragment launches or saved distance evaluations.

### Incremental tile preparation

Use a fresh evidence directory and the existing macOS debug target. The two untimed runs replay the same live edits. Compare the archived images before running the single development screen.

```sh
for mode in o07-empty o08-dirty; do
    mkdir "$EVIDENCE/$mode"
    SDF_EVIDENCE="$EVIDENCE/$mode" cargo run --target-dir "$PWD/target" --manifest-path specs/008-bevy-sdf-ui/verification/features/Cargo.toml --features drawing --bin dirty_tiles -- "$mode"
done
diff -rq "$EVIDENCE/o07-empty" "$EVIDENCE/o08-dirty"
python3 -B specs/008-bevy-sdf-ui/verification/screen.py "$EVIDENCE/o08" --case radius --control o07-empty --variants o08-dirty
```

Check `incremental.changed_instructions` and `incremental.dirty_tiles` for every frame. Subtract the refreshed count from `tiles.cells` to obtain reused lists. The count measures CPU list reuse. Rendering still covers the full target.

### Persistent output

Use the O08 full-redraw control and the two retained modes. Keep the existing macOS debug target and use a fresh evidence directory.

```sh
for mode in o08-dirty o09-layer o09-tiles; do
    mkdir "$EVIDENCE/$mode"
    SDF_EVIDENCE="$EVIDENCE/$mode" cargo run --target-dir "$PWD/target" --manifest-path specs/008-bevy-sdf-ui/verification/features/Cargo.toml --features drawing --bin dirty_tiles -- "$mode"
    diff -rq "$EVIDENCE/o08-dirty" "$EVIDENCE/$mode"
done
python3 -B specs/008-bevy-sdf-ui/verification/screen.py "$EVIDENCE/o09" --case reuse --control o08-dirty --variants o09-layer o09-tiles
```

The development-only reuse script holds the radius scene still until 1.5 seconds, then begins local radius edits. Separate the phases by sample start time. Inspect `cache.layer_bytes`, `cache.invalidated`, `cache.misses` and `cache.saved_pixels`. Misses count tiles requiring a shape redraw. Check actual mode and fallback before drawing conclusions.

### Selective tile membership

Use a fresh evidence directory. Compare live edits against O07 and time one Full HD recolor sequence against O09 tiles.

```sh
for mode in o07-empty o09-tiles o10-membership; do
    mkdir "$EVIDENCE/$mode"
    SDF_EVIDENCE="$EVIDENCE/$mode" cargo run --target-dir "$PWD/target" --manifest-path specs/008-bevy-sdf-ui/verification/features/Cargo.toml --features drawing --bin dirty_tiles -- "$mode"
    diff -rq "$EVIDENCE/o07-empty" "$EVIDENCE/$mode"
done
python3 -B specs/008-bevy-sdf-ui/verification/screen.py "$EVIDENCE/o10" --case recolor --control o09-tiles --variants o10-membership
```

The development-only recolor scene animates the fill of ten rectangles without moving them. Each O10 `change_kinds` array lists transform, geometry (including clips), material, ordering and shading flags in that order. Check that the material flag is set, `membership_edits` remains zero and `incremental.dirty_tiles` stays positive. The edit count measures individual list insertions and removals. It does not include repacking or GPU upload.

### Projected-size detail

Use the O10 full-detail control. Capture the same persistent entities as they pass threshold boundaries in both directions. Use fresh output names under the existing evidence directory.

```sh
for mode in o10-membership o11-auto; do
    mkdir "$EVIDENCE/$mode"
    SDF_EVIDENCE="$EVIDENCE/$mode" cargo run --target-dir "$PWD/target" --manifest-path specs/008-bevy-sdf-ui/verification/features/Cargo.toml --features drawing --bin lod_motion -- "$mode"
done
diff -rq "$EVIDENCE/o10-membership" "$EVIDENCE/o11-auto"
python3 -B specs/008-bevy-sdf-ui/verification/screen.py "$EVIDENCE/o11" --case lod --control o10-membership --variants o11-simple o11-silhouette o11-aggregate o11-negligible o11-auto
```

The development fixture `lod` also supports `--capture-v1 lod --size 1920x1080 --frame 140`. Each `detail_counts` array tracks full, simplified, silhouette, aggregate and zero-contribution entries in that order. Both members of a pair count toward the aggregate total. A zero count for all reduced levels means inactive. These counts describe the selected level, not hardware invocation counts.

### Extended detail checks

Use a fresh directory outside target, the same native debug builds and the existing three-minute allowance. Run `lod_motion` with `o10-membership` and `o11-extended`, with no profile argument, then with `pixels2`, `logical2`, `angular2` and `unknown`. Compare each pair at the same profile. These are explicit simulations on the Mac. They do not measure display density or viewing distance. The logical profile sets two pixels per UI unit. The angular profile uses 144 ppi at 800 mm, equivalent to twice the reference pixel diameter. Unknown metrics fall back to physical pixels.

```sh
export SDF_BOUNDED_CAPTURE=1
for mode in o10-membership o11-auto o11-extended; do
    DUMP="$EVIDENCE/$mode.rgba" target/debug/examples/sdf_ui_showcase --capture-v1 lod-10000 --size 1920x1080 --frame 0 --variant "$mode"
    cmp "$EVIDENCE/o10-membership.rgba" "$EVIDENCE/$mode.rgba"
done
unset SDF_BOUNDED_CAPTURE
python3 -B specs/008-bevy-sdf-ui/verification/screen.py "$EVIDENCE/large" --case lod-10000 --control o10-membership --variants o11-auto o11-extended
```

For application-side experiments call `Experiment::set_display` with a `DisplayPolicy` from the rendering diagnostics module. The default uses physical pixels. Supply reliable values explicitly. The display policy changes selection units only. Never convert AA or the zero-coverage proof to logical pixels.

### Fixed-zoom compound screen

Use the same LLVM debug showcase binary for all four paths and a fresh directory from [preparation](#preparation). Verify images before starting the single timed step.

```sh
for scene in cards-half cards-full; do
  for mode in fx-full fx-geometry fx-effects fx-both; do
    SDF_BOUNDED_CAPTURE=1 WGPU_BACKEND=metal DUMP="$EVIDENCE/$scene-$mode.rgba" \
      target/debug/examples/sdf_ui_showcase --capture-v1 "$scene" --size 1920x1080 --frame 0 --variant "$mode"
  done
done
```

Check the reductions in each receipt, then compare the four RGBA8 images at each size under SC-002. The full-size control should keep full detail. For the half-size timing cell use a fresh output directory and charge prior attempts with `--spent`.

```sh
python3 -B specs/008-bevy-sdf-ui/verification/screen.py "$EVIDENCE/fixed" \
  --case cards-half --control fx-full --variants fx-geometry fx-effects fx-both
```

The same clock covers the four trials and four separate O01 profiles. Apply the [fixed-zoom contract](contracts/benchmarks.md#fixed-zoom-compounds) before interpreting results.

### O12 motion checks

From the repository root, use a fresh absolute evidence directory outside the target tree. Keep the same Metal adapter and debug binaries throughout. The live probe captures the first submitted frame of each pose, including repeated poses after movement.

```sh
export WGPU_BACKEND=metal
cargo build --target-dir "$PWD/target" --manifest-path specs/008-bevy-sdf-ui/verification/features/Cargo.toml \
  --features drawing --bin pan_motion --example sdf_ui_showcase
for mode in o06-tiled o12-shift o12-resample o12-world; do
  mkdir "$EVIDENCE/$mode"
  SDF_REFERENCE="$EVIDENCE/o06-tiled" SDF_EVIDENCE="$EVIDENCE/$mode" target/debug/pan_motion "$mode" || exit 1
done
```

Compare all 15 RGBA8 frames per alternative with the matching O06 frame. Check exposed strips, overlapping shapes, fractional edges, the first stationary frame and the return to each scale. Inspect the counters for reused, redrawn, shifted, resampled, regenerated and previous-level pixels in that order. The last four are overlapping classifications. Only reused plus redrawn should equal the full target size.

After image checks pass, run one [bounded comparison](contracts/benchmarks.md#routine-optimization-budget). Account for earlier timing attempts with `--spent`.

```sh
python3 -B specs/008-bevy-sdf-ui/verification/screen.py "$EVIDENCE/screen" \
  --case pan-zoom --control o06-tiled --variants o12-shift o12-resample o12-world
```

The timing script holds each pose for 200 ms. Separate first frames after a transform change from stationary frames when interpreting the results.

### O13 procedural backgrounds

Use a fresh absolute evidence directory outside the target tree. Build the drawing probe from the repository root. Compare the same finite copies under fractional scroll and zoom before timing.

```sh
export WGPU_BACKEND=metal
cargo build --target-dir "$PWD/target" --manifest-path specs/008-bevy-sdf-ui/verification/features/Cargo.toml \
  --features drawing --example sdf_ui_showcase
python3 -B specs/008-bevy-sdf-ui/verification/compare_patterns.py "$EVIDENCE/images"
```

Check six exact image matches and the execution receipts. Only after these pass, run the two modes together under the [shared deadline](contracts/benchmarks.md#routine-optimization-budget). Charge earlier timing attempts with `--spent`.

```sh
python3 -B specs/008-bevy-sdf-ui/verification/screen.py "$EVIDENCE/screen" \
  --case patterns --control o06-tiled --variants o13-patterns
```

Expect nine top-level entries. The six pattern counters count grid fields, dot fields, indicators, dash rows, exceptional endpoints and fallback fields in that order. The expected vector is `[2, 1, 1, 1, 3, 0]`. The independent circle has no copies and contributes to none of these counters.

### Compact repetition and three-way zoom comparison

Use `Repetition::grid([6., 6.], [0, 124], [0, 79], false, [false; 2])?` for a 125 × 80 lattice. Attach it as `SdfCopies` alongside one `SdfShape`. The finite count is `Some(10_000)` and `copies()` is `None`. Use `replace` for one authored exception and `restore` to remove it. See [migration and inspection](contracts/interface.md#repetition-authoring).

Build the macOS debug drawing example using the O13 instructions above. From the repository root with a fresh absolute evidence directory outside target, run the untimed comparison first.

```sh
python3 -B specs/008-bevy-sdf-ui/verification/compare_repeat.py "$EVIDENCE/images"
```

The same executable must pass the image checks before timing. Use the existing shared budget for all three representations, all selected cells and the separate profiles.

```sh
python3 -B specs/008-bevy-sdf-ui/verification/repeat_screen.py "$EVIDENCE/screen" --images "$EVIDENCE/images"
```

Both commands accept `--cases` with identifiers such as `repeat-10-animated` or `repeat-100-one`. Fixed suffixes are `half`, `one` and `two`. Large explicit controls require `--large-controls` on both commands and remain deferred. The default 1,000 and 10,000 cases use an independent pixel check at 1× and time only the compact representation. Charge earlier timing attempts with `--spent`. Check `status.json` for missing, cancelled, deferred and inconclusive results. Never infer a crossover from a single development run.

### Pre-O14 correctness replay

These probes are untimed. From the repository root repeat [preparation](#preparation) to create a fresh `EVIDENCE` directory. Use an empty directory for each readback. The ordinary controls run without a selector.

```sh
set -e
export WGPU_BACKEND=metal
cargo build --target-dir "$PWD/target" --manifest-path specs/008-bevy-sdf-ui/verification/features/Cargo.toml \
  --features drawing --bin strokes --bin compound --bin contours --bin appearance --bin lens --bin fields
for probe in strokes compound contours appearance fields; do
  mkdir -p "$EVIDENCE/control-$probe"
  SDF_EVIDENCE="$EVIDENCE/control-$probe" "target/debug/$probe"
done
for mode in untuned o06-tiled; do
  mkdir -p "$EVIDENCE/$mode"
  export SDF_EVIDENCE="$EVIDENCE/$mode"
  target/debug/strokes "$mode"
  target/debug/strokes "$mode" mixed
  target/debug/compound "$mode"
  target/debug/lens "$mode"
  target/debug/lens "$mode" filled
  target/debug/fields "$mode"
  target/debug/fields "$mode" boundary
  mkdir -p "$EVIDENCE/$mode-unclipped"
  SDF_EVIDENCE="$EVIDENCE/$mode-unclipped" target/debug/fields "$mode" unclipped
done
for mode in inspect-raw inspect-raw-tiled inspect-exhausted inspect-exhausted-tiled; do
  mkdir -p "$EVIDENCE/$mode"
  SDF_EVIDENCE="$EVIDENCE/$mode" target/debug/fields "$mode"
done
```

Compare corresponding RGBA8 files in the two ordinary paths and the two pairs of diagnostic directories. Require matching file sets, dimensions and pixels, and check the numerical assertions in each process. The raw diagnostic packs the high 24 bits of a signed float before the display ramp. Forced exhaustion gives the query one cell visit. Normal hard-compound Distance displays verified values in gray. Probe can draw a green witness. Blue with a varying green channel marks explicit approximation, amber marks unsupported input and violet marks unresolved precision, including budget exhaustion. A missing witness is not a verified exact distance. This does not replace T118f’s retained-history tests.
