# Implementation checks

T001 started on feature/bevy-sdf-ui at clean HEAD e6596db8eb55b1ecfa60f567f092430bf1b869da (docs only over addd6a4822e8ef2cb462c224a9007d3fd555cf95). No dirty inputs.
Native aarch64-apple-darwin, rustc 1.100.0 (0ef1bc386), Cargo 1.100.0, Clippy 0.1.100.
The mbx shim at ~/.local/share/bevy-tools/shims/cargo is first on PATH. No competing wrapper. Cargo metadata confirms /Users/georgeananchenko/src/bevy/target with existing debug directory. Use that directory for the isolated consumer too. No measurements.

T002–T004. `cargo test -p bevy_sdf_ui_render --test features`, public_profiles. Before wiring, the isolated consumer rejected the absent sdf_ui feature. After forwarding, all five normal trees matched, including stock defaults without SDF and combined defaults with both renderers. Dependency resolution needed network access.

T004. `CARGO_TARGET_DIR="$PWD/target" cargo test --manifest-path specs/008-bevy-sdf-ui/verification/features/Cargo.toml --features drawing` passed default_group_already_provides_both_plugins. Both plugins present, both duplicate attempts refused.

T005–T009. Ran `cargo test -p bevy_sdf --test geometry` (legal_zero_and_invalid_numbers accepted NaN, ring_edits_are_atomic allowed thickness 3 with radius 2), `cargo test -p bevy_sdf_ui --test validation` (reflected_batch_rejects_all_on_one_bad_edit accepted the bad pair), `cargo test -p bevy_sdf_ui_render --test views` (dedicated_camera_without_render_app missing Camera, inactive_missing_or_empty_target_has_no_viewport accepted zero size, queued_pipeline_cannot_draw marked ready) and `cargo test -p bevy_sdf_ui --test layout` (parent_retarget_reaches_leaf missed the layout query). All passed in `CARGO_NET_OFFLINE=true cargo test -p bevy_sdf -p bevy_sdf_ui -p bevy_sdf_ui_render --no-fail-fast` alongside the feature test and three compile-fail doctests. These are CPU checks. Render-world cleanup and actual camera output require the Metal fixture.

T010–T013 (initial cases only). `cargo test -p bevy_sdf_ui_render -p bevy_sdf --test geometry --test views --no-fail-fast` failed signed_distance_at_circle_and_box_edges (missing boundary) and clipped_circle_uses_viewport_origin_and_scale (unconverted target point). `cargo test -p bevy_sdf_ui_render --test showcase` failed pan_zoom_and_reset_preserve_selection (unchanged zoom). After implementing circle/box fields, local sampling and navigation, the combined command above passed 11 integration tests and 3 compile-fail doctests. Remaining primitive probes, fixed roots and the full input matrix stay open.

Scoped lint passed with `cargo clippy --no-deps -p bevy_sdf -p bevy_sdf_ui -p bevy_sdf_ui_render --lib --tests -- -D warnings`. Replaced native hypot with Bevy math operations and used the nonzero record size directly. macOS debug linking emitted a compact unwind table size warning for the windowed binaries. See [actual Metal checks](views.md).
