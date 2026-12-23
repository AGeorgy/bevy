# Rust diagnostics for Bevy

Use the checkout's Rust version and the feature's agreed checks. Compare
`rustc -V` with the root and target manifests. Check `cargo clippy --version`
on the same toolchain. A named formatter such as `cargo +nightly fmt` may
use a different toolchain. A new worktree may need an explicit toolchain
such as `cargo +1.100.0 check -p bevy_ecs` if it lacks the directory override.

## Native SDF UI development on Apple Silicon

Default to LLVM with Mr Boxington (mbx) for development builds, checks and
tests of `bevy_sdf`, `bevy_sdf_ui`, `bevy_sdf_ui_render`, the showcase and
related probes. Use the existing macOS `target/debug` sequentially. Run
from the checkout root with the [Cargo shim](#default-cargo-path) active.
Leave the root target under [mbx management](#managed-targets).

```sh
unset CARGO_TARGET_DIR
command -v cargo
cargo test -p bevy_sdf -p bevy_sdf_ui -p bevy_sdf_ui_render --lib --tests
cargo run --example sdf_ui_showcase --no-default-features --features sdf_ui
```

Keep evidence in [fresh directories](rendering-verification.md) under
`.cargo/bevy-evidence/`. Do not create another target directory,
switch profiles or clean existing outputs or caches yourself. Record
the toolchain and backend. Match both for control and candidate builds,
including stock comparisons. Rebuild both sides when switching backends.

For an explicit Forge run or reproduction, first verify the managed root
link as described below. Check `docs/agents/sdf-forge doctor`
and replace only `cargo` above with `docs/agents/sdf-forge`. Preserve all flags
and test filters. The launcher uses Forge with Rust 1.100.1 directly, leaves
Cargo's incremental settings alone and disables LLVM fallback. Report missing
toolchains or plugins. Never stack Forge with mbx. Keep release builds and
cross-compilation on LLVM with mbx.

Run `docs/agents/sdf-forge store status` to inspect reuse. Forge uses
`~/.forge` or, in restricted sessions without write access to that store,
`.cargo/sdf-forge-home`. Keep both stores outside the managed target.

## Managed targets

On this Mac the Bevy shim uses one mbx cache for terminal and sandbox
builds at `$HOME/src/bevy/.cargo/mbx-cache`.
Run root builds from the checkout root with `CARGO_TARGET_DIR` unset and
omit `--target-dir` so mbx can maintain the `target` symlink. The shim
strips a stale `CARGO_TARGET_DIR` that names the checkout's root target.

Initialize each checkout from its root before any subdirectory build,
nested SDF probe or Forge run. The guard stops for a nonempty unmanaged
`target`, including in linked worktrees. Review its contents before any
adoption. If the root target is absent, create it with a small root build.

```sh
unset CARGO_TARGET_DIR
if [ ! -L "$PWD/target" ]; then
    cargo build -p bevy_ptr
fi
ls -ld "$PWD/target"
```

Proceed only if `target` is a live symlink into
`$HOME/src/bevy/.cargo/mbx-cache/targets/v1`.
Stop and report a remaining regular directory, broken link or unexpected
destination. For each nested drawing consumer or stock adapter command,
pass the existing root link explicitly so its binaries land in
`target/debug`. For example, from the checkout root run

```sh
cargo build --target-dir "$PWD/target" \
  --manifest-path specs/008-bevy-sdf-ui/verification/features/Cargo.toml \
  --features drawing --example sdf_ui_showcase
```

Nested SDF probes borrow the existing target without acquiring a managed
lease. The shim disables managed views and automatic garbage collection
for that invocation only. Run probes sequentially, with no simultaneous
mbx or Forge builds that could collect or modify the shared target.

Root builds use automatic mbx garbage collection with a 12 GiB
managed-target budget inside a 20 GiB combined mbx budget. Collection
can evict unused build state. Active builds and protected data can leave
usage above either budget. Keep evidence outside the cache and preserve
any required binaries before switching builds.

## Target size guard

On this Mac the `bevy-mbx` launcher, including the Cargo shim, and
`docs/agents/sdf-forge` use the local guard when installed at
`$HOME/.local/share/bevy-tools/bin/bevy-target-guard`. It checks supported
build commands such as `build`, `run`, `test`, `check` and `clippy`.
The guard measures only the checkout's `target/`, following the root
symlink. Other mbx data, Forge stores and evidence are outside this check.
An in-flight build can exceed the limit because the check runs at startup.

Custom Cargo aliases, IDEs and direct Cargo invocations can skip the check.
For these paths or when the guard is unavailable, check manually from the
repository root before building. On macOS, follow the root target symlink
if present.

```sh
du -skH "$PWD/target"
```

Stop at 50 GiB (52,428,800 KiB). This separate preflight guard never
deletes files. Do not bypass it or clean the target or caches yourself.

## Default Cargo path

Use mbx for local Bevy Cargo work, including routine edits and final
checks. Keep Cargo's original arguments and the normal LLVM backend.
Run commands from inside the checkout. On this Mac, new Zsh sessions put
`$HOME/.local/share/bevy-tools/shims/cargo` first in the repository and
linked worktrees. Check `command -v cargo` in the actual agent shell.

- When the shim is active, use ordinary commands such as
  `cargo test -p bevy_platform --lib`. Do not wrap them a second time.
- In other shells, prepend `$HOME/.local/share/bevy-tools/shims` to PATH for
  the Bevy task, including scripts, or use the explicit launcher
  `"$HOME/.local/share/bevy-tools/bin/bevy-mbx" test -p bevy_platform --lib`.
- On other machines with mbx installed, use `MBX_TARGET_VIEWS=0 mbx` followed
  by the Cargo arguments. If mbx is unavailable or conflicts with another
  compiler wrapper, report the limitation. Avoid stacking wrappers.

The local launcher uses [managed targets](#managed-targets).
A sandbox may use FIFO transport. Inspect mbx's cache summary
for actual reuse on builds that invoke the compiler.
An unchanged Cargo run can skip compilation entirely. Some subcommands
pass through without cacheable work. Use `MBX_DISABLE=1 cargo ...` for an
explicitly requested stock Cargo control or to diagnose an mbx failure. Report
such runs separately and rerun through mbx when possible.

## Optional diagnostics

The optional tools below may be on PATH or in a local Bevy tools directory.
For the current shell only, use
`export PATH="$HOME/.local/share/bevy-tools/bin:$PATH"` if that directory exists.
Run diagnostics from the repository root. If a diagnostic tool is missing,
continue the required checks with the selected backend and report any verification gap.

- **Environment.** Run `ohmyrust doctor --json` when diagnosing a toolchain
  problem or before trying a cache. Check the actual version, wrapper conflicts
  and missing tools. Treat installation and cleanup suggestions as advisory.
- **Changes.** Use `ohmyrust audit --changed --json` for local edits. The scanner
  checks whole changed files, including inherited code. Check file coverage.
  For committed changes, use the requested Git comparison and
  optionally `ohmyrust audit --cwd crates/bevy_ui_render --json` with the
  affected crate substituted. Only report findings supported by the diff,
  Bevy conventions and the agreed scope. Zero scanned files give no coverage.
- **Build time.** Add `--timings` to the relevant Cargo command. Analyze the
  matching report with `cargo faster timings PATH` or run
  `ohmyrust timings --json` for the latest report in the default target.
  Compare the same toolchain, profile, features, input and cache state. Time
  repeated edits separately from fresh builds and unchanged runs. Exclude
  lock waits from compiler comparisons. Parallel crate durations overlap.

Keep the existing Bevy lint configuration, test selection and verification
requirements. Skip automatic setup, repository scaffolding, blanket gates and
cache cleanup. Use one build accelerator at a time.
Preserve the user's existing targets and report compiler fallbacks. For rendering
claims verify output on the relevant backend.
