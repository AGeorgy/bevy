# Rust diagnostics for Bevy

Use the checkout's Rust version and the feature's agreed checks. Compare
`rustc -V` with the root and target manifests. Check `cargo clippy --version`
on the same toolchain. A named formatter such as `cargo +nightly fmt` may
use a different toolchain. Keep the final reference build on stock Cargo
and LLVM.

The optional tools below may be on PATH or in a local Bevy tools directory.
For the current shell only, use
`export PATH="$HOME/.local/share/bevy-tools/bin:$PATH"` if that directory exists.
Run from the repository root. If a tool is unavailable, use Cargo and report
any verification gap.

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
