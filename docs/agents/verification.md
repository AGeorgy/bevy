# Focused Rust verification

Run from the checkout being tested with Python 3.10+ and the project's Rust
toolchain. Check the [backend selection](rust-tools.md) first. On a clean PR checkout
invoke the script by absolute path from a development checkout. Keep private
tooling off the PR branch.

For native SDF UI work on this Mac, default to LLVM with mbx. Run from
the repository root. For the SDF camera integration tests, run

```sh
unset CARGO_TARGET_DIR
cargo clippy --no-deps -p bevy_sdf_ui_render --test views -- -D warnings
cargo test -p bevy_sdf_ui_render --test views
```

For nested SDF manifests follow the [managed target checks](rust-tools.md#managed-targets)
first. Pass `--target-dir "$PWD/target"` only to those commands.

The verification script selects the local Cargo shim when installed.
Its standalone mbx fallback disables managed targets. For an explicit Forge check,
replace `cargo` in the direct commands above with `docs/agents/sdf-forge`.
Keep the same rustfmt, test selection and result checks. For mbx, use

```sh
python3 .agents/tools/verify-changes.py --dry-run
python3 .agents/tools/verify-changes.py --base main
python3 .agents/tools/verify-changes.py crates/bevy_ptr/tests/moving_ptr.rs \
  --expect moving_ptr_assign_drop_is_unwind_safe
```

- Default discovery compares the working tree with the merge base of HEAD
  and `speckit` on feature branches or `main` elsewhere. It includes untracked
  files. Explicit file paths replace discovery. Inspect the dry run for missing
  targets, especially after renames, manifest changes or shared shader edits.
  Dry runs read Cargo metadata and may resolve the lockfile. Use `--locked`
  and `--offline` when appropriate.
- The script checks changed Rust files with rustfmt, resolves packages and
  named examples or integration tests through Cargo metadata, runs scoped
  Clippy with warnings denied and executes the selected test harnesses.
  Library Clippy includes test code. Select integration tests explicitly
  when a library change affects them. Pass `--features` or
  `--no-default-features` to match the required configuration.
- Use `--filter` for one substring across targets and repeat `--expect` for
  exact test names. A zero-pass selection or missing name fails. For targets
  without tests, report compile and lint results separately and verify the
  behavior through an appropriate test or example. Never count them as tested.
- For a GPU integration suite, inspect its ignored tests first. The following
  runs ordinary tests and then the ignored tests serially on a capable host.

```sh
python3 .agents/tools/verify-changes.py tests/radial_gradient.rs \
  --gpu-test radial_gradient --expect focus_recovers_after_two_resize_cycles
```

Record commands, revisions, enabled features, executed counts and any skipped
checks in the existing task record. For a regression retain the failing case
and passing rerun. Keep [rendering evidence](rendering-verification.md), web
checks and any required project CI separate. A local pass covers only the
targets and conditions exercised.

Test the helpers with `python3 -B -m unittest discover -s .agents/tools/tests -v`.
