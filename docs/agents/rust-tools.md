# Rust diagnostics for Bevy

Use the checkout's Rust version and the feature's agreed checks. Compare
`rustc -V` with the root and target manifests. Check `cargo clippy --version`
on the same toolchain. A named formatter such as `cargo +nightly fmt` may
use a different toolchain. A new worktree may need an explicit toolchain
such as `cargo +1.100.0 check -p bevy_ecs` if it lacks the directory override.

## Default Cargo path

Use mbx for all local Bevy Cargo work, including routine edits and final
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

The launcher keeps managed targets disabled. It uses the shared Bevy cache
when writable and an ignored `.cargo/mbx-cache/` per checkout in restricted
sessions. A sandbox may use FIFO transport. Verify reuse with mbx's cache
summary on two matching builds with separate empty target directories.
An unchanged Cargo run can skip compilation entirely. Some subcommands
pass through without cacheable work. Use `MBX_DISABLE=1 cargo ...` for an
explicitly requested stock Cargo control or to diagnose an mbx failure. Report
such runs separately and rerun through mbx when possible.

## Optional diagnostics

The optional tools below may be on PATH or in a local Bevy tools directory.
For the current shell only, use
`export PATH="$HOME/.local/share/bevy-tools/bin:$PATH"` if that directory exists.
Run diagnostics from the repository root. If a diagnostic tool is missing,
continue the required checks through mbx and report any verification gap.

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
cache cleanup. Test one build accelerator at a time in a disposable directory.
Preserve the user's existing targets and report compiler fallbacks. For rendering
claims verify output on the relevant backend.
