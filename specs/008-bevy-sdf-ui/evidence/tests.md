# Implementation checks

T001 started on feature/bevy-sdf-ui at clean HEAD e6596db8eb55b1ecfa60f567f092430bf1b869da (docs only over addd6a4822e8ef2cb462c224a9007d3fd555cf95). No dirty inputs.
Native aarch64-apple-darwin, rustc 1.100.0 (0ef1bc386), Cargo 1.100.0, Clippy 0.1.100.
The mbx shim at ~/.local/share/bevy-tools/shims/cargo is first on PATH. No competing wrapper. Cargo metadata confirms /Users/georgeananchenko/src/bevy/target with existing debug directory. Use that directory for the isolated consumer too. No measurements.

T002–T004. `cargo test -p bevy_sdf_ui_render --test features`, public_profiles. Before wiring, the isolated consumer rejected the absent sdf_ui feature. After forwarding, all five normal trees matched, including stock defaults without SDF and combined defaults with both renderers. Dependency resolution needed network access.

T004. `CARGO_TARGET_DIR="$PWD/target" cargo test --manifest-path specs/008-bevy-sdf-ui/verification/features/Cargo.toml --features drawing` passed default_group_already_provides_both_plugins. Both plugins present, both duplicate attempts refused.

T005–T009. Ran `cargo test -p bevy_sdf --test geometry` (legal_zero_and_invalid_numbers accepted NaN, ring_edits_are_atomic allowed thickness 3 with radius 2), `cargo test -p bevy_sdf_ui --test validation` (reflected_batch_rejects_all_on_one_bad_edit accepted the bad pair), `cargo test -p bevy_sdf_ui_render --test views` (dedicated_camera_without_render_app missing Camera, inactive_missing_or_empty_target_has_no_viewport accepted zero size, queued_pipeline_cannot_draw marked ready) and `cargo test -p bevy_sdf_ui --test layout` (parent_retarget_reaches_leaf missed the layout query). All passed in `CARGO_NET_OFFLINE=true cargo test -p bevy_sdf -p bevy_sdf_ui -p bevy_sdf_ui_render --no-fail-fast` alongside the feature test and three compile-fail doctests. These are CPU checks. Render-world cleanup and actual camera output require the Metal fixture.

T010–T013 (initial cases only). `cargo test -p bevy_sdf_ui_render -p bevy_sdf --test geometry --test views --no-fail-fast` failed signed_distance_at_circle_and_box_edges (missing boundary) and clipped_circle_uses_viewport_origin_and_scale (unconverted target point). `cargo test -p bevy_sdf_ui_render --test showcase` failed pan_zoom_and_reset_preserve_selection (unchanged zoom). After implementing circle/box fields, local sampling and navigation, the combined command above passed 11 integration tests and 3 compile-fail doctests. Remaining primitive probes, fixed roots and the full input matrix stay open.

Scoped lint passed with `cargo clippy --no-deps -p bevy_sdf -p bevy_sdf_ui -p bevy_sdf_ui_render --lib --tests -- -D warnings`. Replaced native hypot with Bevy math operations and used the nonzero record size directly. macOS debug linking emitted a compact unwind table size warning for the windowed binaries. See [actual Metal checks](views.md).

## Camera rebinding and continued development

The existing native target/debug was present on resumption. The current repository instructions select docs/agents/sdf-forge for SDF debug work on this Mac. Its doctor confirmed aarch64-apple-darwin Rust 1.100.1, with no LLVM fallback. All commands below use the original target directory.

T008. `docs/agents/sdf-forge test -p bevy_sdf_ui_render --test views` reproduced a zero scale accepted by rebinding_requires_a_valid_target_and_viewport and an addition overflow in invalid_viewport_cannot_wrap_back_onto_the_target. After checking scale and remaining target extent before addition, the same six tests passed.

T008, T011. The mixed overlays invocation in [views](views.md) first produced BGBB at stage 9 instead of BGGB when switching to an existing texture. Refreshing projection on SDF render target changes restored BGGB. All 12 stages passed on Apple M1 Pro Metal, including size and scale assertions on both targets.

T012. `docs/agents/sdf-forge test -p bevy_sdf_ui_render --test showcase` failed dragging_the_disk_edits_its_radius_in_local_units and pinch_keeps_the_content_beneath_the_moving_midpoint. The shared input state now distinguishes dragging from panning and preserves the pinch anchor. Both cases and pan_zoom_and_reset_preserve_selection passed with --test showcase --test views. This covers input state, not physical touch hardware.

T014. `docs/agents/sdf-forge test -p bevy_sdf_ui_render --test views pending_materials` failed to recognize a registered material component. The typed registry and paint detection passed all seven tests in the views harness. The mixed Metal fixture then diagnosed an unready MaterialNode<PanelMaterial> and preserved the co-located SDF disk in both camera orders. Extensions register their request types explicitly. T017's showcase built through the isolated consumer with --features drawing --example sdf_ui_showcase.

T018. The strokes binary first failed the 45-degree fixed-width check at pixel (177,161) with zero green instead of white. After adding signed band limits, physical distance to transformed edges and independent premultiplied coat compositing, all six stages passed. See [views](views.md).

T010. `docs/agents/sdf-forge test -p bevy_sdf --test geometry` reproduced the missing catalogue in directed_sweeps_and_empty_bands, ellipse_and_asymmetric_corners, open_paths_and_point_strokes and polygon_winding_concavity_and_star. All seven original cases passed after the geometry additions. An extra sharp_corner_does_not_flatten_the_interior_field case then exposed zero instead of −4 inside a mixed sharp and rounded box.

T010/T019. Adding the signed interior term made all eight geometry tests pass. The catalogue fixture first found 8,586 pixel mismatches with the circle/box shader. The expanded shader passed 65,441 comparisons across the sixteen cells. The strokes fixture also passed 65,524 fixed-width and 65,528 scaled-width samples on a 45° ellipse stretched 2× in x. These comparisons share math with the renderer and do not replace the independent reference phase.

T019 continuation. The additional collinear triangle, collapsed segment, quadratic and dash tests found 200 mismatched pixels. Ignoring collinear contours while preserving empty scene handling and measuring fixed-width open paths in the transformed frame brought the expanded catalogue to zero mismatches across 81,825 sampled pixels.

T020. `docs/agents/sdf-forge test -p bevy_sdf_ui_render --test showcase` initially failed gallery_edits_are_independent_and_rejected_inputs_do_not_replace_geometry, gallery_has_thirteen_distinct_shapes_and_a_moving_dash and field_edits_and_reset_are_scoped_to_the_current_tile. After replacing the single circle editor with per-tile state, all six tests passed. The text-free control row covers one primary geometry parameter per shape, stroke width, rotation, opacity and AA. The broader public parameter matrix is still open.

T021. Repeated `docs/agents/sdf-forge test -p bevy_sdf -p bevy_sdf_ui -p bevy_sdf_ui_render --no-fail-fast` with CARGO_TARGET_DIR set to the existing repository target. Passed 24 integration cases and three compile-fail doctests, none ignored. Scoped Clippy with --no-deps --lib --tests and -D warnings passed for all three packages. Rustfmt checked the changed Rust sources. Rebuilt the showcase through the drawing consumer and reran the [Metal fixtures](views.md#us1-gallery-checkpoint). No performance gate has opened.
