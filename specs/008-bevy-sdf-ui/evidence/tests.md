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

## US2 Boolean composition

Using the native Forge launcher under target/debug on feature/bevy-sdf-ui at 4c08cc1bf. T022–T024 initial run with `docs/agents/sdf-forge test -p bevy_sdf -p bevy_sdf_ui -p bevy_sdf_ui_render --test composition --test blending --test compound --no-fail-fast` produced five behavioral failures. Empty operand lists lost nested shapes and failed to diagnose ambiguous wrappers. Hard minimum alone failed the intersection and nine-profile anchors and returned the cutter’s color at a tie.

T025–T032. `docs/agents/sdf-forge test -p bevy_sdf_ui --test composition` passed plain_layers_nested_and_empty_operands and wrapper_with_two_shapes_needs_an_operation after hierarchical resolution. The shared_source filter first returned no operand, then passed with live identities. operand_order first returned cutter before base and passed after rotating the final child to the front of evaluation only. base_promotion passed on its first run because that same sequence is reconstructed on every snapshot. source_removal failed with a stale occurrence after despawn. The explicit DrawSource case and quadratic cutoff anchors also failed before implementation in the combined run.

T033–T039. The composition harness now passes all nine tests. source_removal passed with a linked-spawn relationship. reparent initially returned only the root instead of nested sources and passed with the ordered program retaining each actual identity. camera_scope initially accepted a switch to an incompatible camera. cycle_guard initially permitted self-reference. Both passed after checking the source dependency path and target before attachment or replacement. The renderer must still check raw hierarchy edits during extraction.

T023/T040. The CPU profile checks failed for the initial hard-only implementation and a rounded tie of 0.49999994. Explicit equal-distance handling fixed the tie. gradient_weight_and_singular_ties first returned a defined value on a hard tie, then passed with separate derivatives. The compound binary first observed 8,484 mismatches at profile 0. After evaluation of the ordered program, all nine profile stages passed on Metal. T041. simple_projection in both the boundary and compound harnesses failed when only an endpoint or center was used. Nearest-span projections passed both CPU checks.

T042–T050. `docs/agents/sdf-forge test -p bevy_sdf -p bevy_sdf_ui_render --test boundary --test blending --test compound --no-fail-fast` now passes 5 boundary, 4 blend and 7 compound cases. compound_contour initially found the internal disk edge and passed after splitting line/circle spans. CPU tangent_cancellation already passed on those spans. The Metal contours probe still found a white tangent and filled inset centers. Feeding the exposed spans to the shader cleared both. exact_stroke first used all edges and missed the −4 anchor. approximate_interior then failed at −4 instead of −2. Both passed after separating exact and explicit approximate interior evaluation. The GPU approximate center went from black to white while fixed width stayed black.

T024/T051. The layer fixture first showed opaque blue instead of 50% blue. Added isolated ordered-layer compositing. The initial clip probe put overflow on the result itself, which clips descendants in Bevy. Moved overflow to the actual parent of the complete result and checked opposite sides of its boundary. All three live stages passed, including nested opacity, tie ownership, a transparent fill, override removal, ring promotion and empty group.

T052. A full ring initially returned no analytic contour. After decomposing it into two circular boundaries, ring_cutter_has_two_closed_contours passed. New live and gallery fixtures exercised camera-space shared motion and the eight-operation comparison board. See [composition evidence](composition.md) for reproduction and coverage limits. All nine native Metal fixtures passed, including the original isolated camera, mixed camera, strokes and base catalogue checks. No simulator or release builds and no benchmark measurements.

Final US2 checks used `docs/agents/sdf-forge test -p bevy_sdf -p bevy_sdf_ui -p bevy_sdf_ui_render --no-fail-fast` and scoped Clippy on the same packages with --no-deps --lib --tests -- -D warnings. 50 integration tests and 3 compile-fail doctests passed, none ignored. Rustfmt and git diff --check passed. The separate consumer initially flagged the number and complexity of Bevy system parameters. Reran Clippy on its drawing showcase and gallery, compound, contours, layers and live binaries with -D warnings -A clippy::type_complexity -A clippy::too_many_arguments to match the two workspace allowances. Passed. The last API cleanup removed the redundant operation argument from sequence, with the three-crate tests and lint repeated afterward.

## US4 catalogue and appearance

Started at 17b065edb using the existing native macOS debug target with Forge. T053–T056 initial command `docs/agents/sdf-forge test -p bevy_sdf -p bevy_sdf_ui_render --test catalogue --test fields --test effects --test reference --no-fail-fast` produced five behavioral failures. all_44_reset_shapes_are_live and characteristic_distances found absent constructors. normals_and_singularities had no disk normal. falloffs_and_remote_light returned constant intensity. never_accept_missing_or_nonfinite_samples accepted missing data. All five passed after the initial implementations. These are partial probes of the broader requirements.

T057–T059. The isolated expanded binary initially reported 17,218 mismatches. After adding the shader fields, the remaining 3,880 were all Q38, caused by the inside test being inverted. Corrected the sign and repeated the same comparison on Metal. 179,713 pixels matched, excluding points within 0.01 local units of the threshold. This tests matching sample coverage at the default parameters, not independent distance accuracy.

T060/T062 partial. The fields harness initially closed the polyline and returned zero at the crossing, and the cubic extrema check returned the control height 4 instead of 3. After implementing the open-chain field and quadratic derivative roots, all four field tests passed, including dimension limits. No performance work.

T065. `docs/agents/sdf-forge test -p bevy_sdf_ui_render --test effects` failed gradients_reject_invalid_edits, stops_preserve_order_and_resolve_auto_positions and later stock_positions_and_hints_are_retained before implementing stop validation, placement and stock conversion. The appearance binary first rendered white instead of a red/blue ramp. Its 12 cells passed after wiring the style data. The ramps binary passed all eleven color spaces and all four short/long hue pairs. The separate group shadow probe first lacked an offset. Replaying the complete ordered expression at the shifted position fixed the missing shadow without leaking operand effects.

T066–T068 partial. The blocking probe returned red 0.3515 instead of 0.1 before local blockers. Afterward the direct source was blocked, ambient remained, and the occlusion, shifted lens, closest-corner and removal cases passed. The initial gallery capture requested screens at fixed frames and returned an earlier page. Waiting for each completed capture before switching pages fixed the race. Readback found all 44 examples and four controls.

T057–T060. The added cubic_trace_tracks_both_extrema case failed when only endpoints were connected and passed with adaptive subdivision checked against a chord capsule. The expanded fixture then passed 228,659 sampled pixels with the four normalized corner profiles, quad, half-alpha self-crossing line, half-plane, perpendicular corner, semicircle, bounded cubic, short dash and reversing quadratic. Paths share the ordered geometry buffer and segment evaluation in shape.wesl. The cubic uses a caller-selected tolerance in local units.

T063/T064 partial. `docs/agents/sdf-forge test -p bevy_sdf --test fields` reproduced missing ordered shell and offset behavior and missing domain folds in edits_keep_order_and_validate_ranges and domains_repeat_without_moving_the_source. Both tests then passed, including validation and zero deformation. Two initial expanded coverage runs printed the comparison result but did not exit, and a third attempt with deferred checking did not exit either. Stopped those processes and switched the offscreen fixture to Bevy's externally driven headless pattern with a bounded readback loop. The headless rerun passed 228,659 samples and exited normally.

T066. The groups_keep_all_lights_and_never_schedule_empty_work case first returned five groups for accumulated lighting. Corrected grouping and checked all three modes with 55 weak inverse-falloff sources. The Metal appearance binary observed the expected 0.25 output in every mode and zero behind an off-region disk blocker. A separate local disk test covered maximum accumulation and ambient attenuation.

T056. frame_identity_and_motion_are_required and edge_tolerance_never_relaxes_color_or_gradient_limits first accepted mismatched metadata and bad samples with a length-only comparison. After validating the case, size, index, coordinates, sample availability, distance, edge coverage, gradient presence, components, magnitude and color separately, all three reference tests passed. These use constructed probes, pending the separate T069 capture runner.

T067 partial. The blurred hard red/blue stop initially returned pure blue at the split. Sampling a 5 × 5 binomial kernel over premultiplied surface contributions produced both colors while preserving the solid interior. The mask case initially returned white where the mask disabled coverage. The updated appearance fixture passed grid, fog, bloom, mask modulation, displacement and removal. The filter samples at output resolution inside the fragment path. The planned separate pass sequence remains open.

The original windowed gallery once stayed open after validating the tiles. The fixture now disables camera submission and waits for Metal before exiting. An appearance run overlapped a gallery run and exhausted its update budget. Switched the new offscreen fixtures to a common headless runner that polls readback completion. After broadening filter taps to reduce visible steps, the interior plateau check failed. Constraining the tap spacing to include each sample footprint inside the requested axis radius restored the unchanged red and blue interiors. Repeated the probes sequentially. See [catalogue evidence](catalogue.md) for reproduction and limits.

Final focused checks used `docs/agents/sdf-forge test -p bevy_sdf -p bevy_sdf_ui -p bevy_sdf_ui_render --no-fail-fast`. 67 integration tests and three compile-fail doctests passed with zero ignored. The same three packages passed Clippy with --no-deps --lib --tests -- -D warnings. The isolated drawing consumer built the showcase. Its showcase, gallery, expanded, appearance and ramps targets passed Clippy with the workspace allowances for type_complexity and too_many_arguments. Rustfmt and git diff --check passed. These checks cover working renderer behavior. The remaining US4 audits and independent comparison work are recorded in [catalogue](catalogue.md).

After the final effect changes, the appearance fixture passed on the constrained filter radius. Rebuilt and reran ramps, expanded, compound, contours, layers, live, circle, catalogue, strokes, overlays and gallery in sequence with the same debug target. All exited successfully. The final gallery capture included the lighting/effects switch. Rechecked the isolated consumer lint after moving the offscreen fixtures to their common runner.

## US4 diagnostics, modifiers, references and effect passes

Resumed from 2f5842379 with the native Forge launcher and existing macOS target/debug. The checklist files were unchanged. No benchmarking or optimization trials.

- T054/T061. `docs/agents/sdf-forge test -p bevy_sdf --test fields` initially failed screen_axes_survive_rotation_and_anisotropic_scale, quadratic_tie_and_zero_have_no_direction, tight_curve_and_sweep_bounds and analytic_normals_match_independent_slopes. Added contour extrema and diagonal crossings in the target frame, analytic nearest-point derivatives and explicit tie handling. The Metal fields fixture first returned black at a box corner with distance 4. All eight pixel probes passed after connecting diagnostic storage and the field shader.
- T062. separate_painted_bounds failed with no padding. Stroke, AA and transformed shadow extents now give the expected target rectangle. wave_reaches_beyond_original_bounds and smooth_join_gradient_retains_magnitude then failed before deformation bounds and weighted derivatives. Both now pass.
- T063/T064. distant_cell_can_own_the_contour and perimeter_does_not_duplicate_corners_or_rows initially missed distant copies and returned an empty grid. Exhaustive evaluation returned 1.999999 vs 2, checked to 0.00001 on both sides. one_sided_and_folded_cells reproduced an unwanted negative copy. decorative_joins_and_details initially produced a hard minimum. All 17 field cases passed after adding the new transforms and treatments.
- T067. The isolated_surface_keeps_operands_and_drops_final_clip_and_opacity unit test initially found no passes, then a truncated expression. Preserving combination records and dropping only the output clip and opacity fixed it. The offscreen Metal appearance harness passed its twelve surface checks, including independent backdrop and shadow, blur, bloom and live removal.
- T069. capture_contract rejected a valid capture before implementation and analytic_reference_anchors missed the inset band. All five reference cases passed after checked parsing, create-new packed output and an independent scalar implementation. audit-02 originally mismatched 11,100 pixels at 256² because the rotated diagnostic node excluded viewport corners. Enlarging the inspection region kept the original square and covered the image. See [visual audit](visual-audit.md).

T061–T064 continuation. maximum_axis_compound_uses_only_exposed_spans and regular_zeroes_and_undefined_corners first failed on Euclidean-only projection and missing regular edge direction. Both passed after target-axis projection and tangent handling. refine_warped_contour_and_enclosed_island initially returned the query point instead of a contour witness. The bounded search passed the enclosed disk, independent 20,000-point contour comparison, insufficient search radius and discontinuous-field checks. The expanded fields fixture passed twelve Metal probes including the explicit unresolved indicator.

T067/T070. folded_cross_does_not_leave_zeroes_on_detached_axis_tips found a false distance zero at (50,0). Restricting the Q38 parabola to its valid quadrant fixed that anchor and the four axis-tip probes in the lit gallery. The isolated texture bloom originally repeated brightness 0.31398875 at adjacent samples. The Gaussian kernel passed the seven-pixel decreasing falloff test. The browser check of the visual report switched from audit-01 to audit-04b at frame 17, displayed a black difference panel and returned matching raw bytes at the pointer.

Final focused verification used the same target with `docs/agents/sdf-forge test -p bevy_sdf -p bevy_sdf_ui -p bevy_sdf_ui_render --no-fail-fast`. 91 checks passed including three compile-fail examples, none ignored. Scoped Clippy with warnings denied covered the three packages, library tests, integration tests and sdf_reference. The isolated drawing consumer's showcase, fields, gallery, expanded, appearance and ramps also passed Clippy with the workspace allowances for Bevy system parameter count and type complexity. Rustfmt and whitespace checks passed.

All 13 Metal fixture binaries exited successfully. The eight original diagnostic samples now have four more covering the warped nearest point, an unresolved discontinuity, perimeter spacing and the geometric bound. The gallery replay confirmed all 44 tiles in field mode with shell edits. The field suite also checks transformed circle support, egg cap extrema, oriented lens tips and a negative cut-disk chord. Audit tests 04a and 04b cover both a nonadjacent owner and displaced hollow bands. No timing trials ran.

## US4 implicit contours, analytic derivatives and interactive editing

Native macOS debug only. All builds and checks used the repository Forge launcher and the existing target/debug. No stress, timing or optimization runs.

- T061. The initial quadratic GPU gradient failed at 0.9734455 against √0.5. The corrected chain rule passed all nine profiles. The maximum projection test initially lacked a witness API. It now verifies the screen-space minimizing point and distance on a rotated square. The [field audit](visual-audit.md) details the 52 GPU cells and tolerances.
- T064. Two ellipse unions failed their center inset checks before interval refinement. Both passed afterward. The additional enclosed-hole and discontinuous-grid cases passed after the fixture isolated its panels with ancestor clipping. The latter intentionally emits a precision warning.
- T055. The effects suite now covers the separate 04a and 04b cases and targeted probes for 07 through 15. It checks profile cutoffs, zoom-independent edge coverage, weak light sums, lens movement, crossing alpha, oblique chamfer samples, remote shadow visibility, clipped dash phases and quadratic ties. Some assertions exercise the scalar reference itself. GPU comparison remains a separate check.
- T053, T068 and T070. The first per-field catalogue test had no editable row API. All 44 main and eight additional rows now exercise edits and low/high examples. A normalized radius initially rounded one step outside the legal box span. The high example now rounds inward only when the inverse conversion would exceed the side. The showcase tests cover five behaviors including variable vertices, independent coat stops, finite-grid variation, control-page construction and teardown of all 16 audit scenes. See [the controls and remaining checks](catalogue.md#editing-a-tile). The all-settings and exhaustive visual gates remain open.

The three packages passed 99 tests with no ignored tests using the existing package command. Five more tests passed via the drawing manifest with the showcase example selected. Focused Clippy passed for the three crates and the isolated consumer. Native Metal runs passed for circle, catalogue, strokes, compound, contours, layers, live, overlays, expanded, appearance, ramps, fields and gallery. Some original window event loops stayed open after readback. The image-target checks now use the existing offscreen harness for deterministic completion. The gallery still exercises a window, waits for submission and checks an actual drag, arrow edit, reset, field display and transition to audit 01. The expanded fixture compared 261426 samples with zero mismatches. The independent script compared 16 cases at frame 17 and returned zero erroneous bytes in each.

## US4 nested editing and complete finite gallery sweeps

All runs used the existing macOS debug target on Apple silicon. The launcher was docs/agents/sdf-forge with the drawing consumer, plus the mixed consumer for overlays. No timing data was collected.

### T053 · Catalogue tests

- The independent reset table in crates/bevy_sdf_ui_render/tests/catalogue.rs fixes every control value for the 44 primary and eight supplemental geometries. Existing edit tests still cover rejected values and both finite examples for every geometry handle.
- The initial nested and saved-source tests could not find the editing interfaces. The first independent effect switch test rejected page 23. The completed tests check per-level reset, source selection without reordering, the six and 24 modifier orders, rollback, rebuilding every page and disabling and restoring components.
- The exact-zero test first returned −0.0000017881393 at (28.5, 31.5) on the 120-unit heart. The first complete hard-edge sweep found 848 mismatches. The earlier geometry check omitted samples within 0.01 local units of an edge. The new comparison includes them and uses the endpoint-inclusive hard coverage rule.
- The CPU and GPU now use perpendicular distance for interior segment projections and retain explicit endpoint distances. Heart and S calculations stay in local units. The GPU uses squared differences divided by the sum of lengths for circular egg caps and the vesica. These changes avoid reconstructing a nearly zero residual through division and multiplication. The final sweep reported zero mismatches without excluding any sample.

### T068 · Live controls

The [gallery guide](catalogue.md#editing-a-tile) describes nested controls, source lists, ordering and per-effect switches. The same validated draft supplies edits to the live gallery and the style readback. The renderer keeps an ordered Bevy hierarchy. The two levels can change their operations, profiles, paint, child ordering and transforms independently. A real window replay changed only the inner union into an intersection and checked the cleared and retained regions before continuing to a tile edit and wheel zoom.

### T070 · Untimed verification

The three package suites passed 101 tests, including documentation tests. The isolated showcase passed 10 tests. No tests were ignored. Focused Clippy with warnings denied covered the packages, showcase and new probes using the existing Bevy system signature allowances in the isolated consumer. Formatting and whitespace checks passed.

An initial startup readback in the window fixture showed an empty first tile. An early offscreen contour capture also showed empty cells. The gallery, contour and three new sweep fixtures now observe readiness of the fullscreen SDF pipelines in the render world before capture. The waits remain bounded. A blank image still fails the pixel assertions. The contour probe deliberately requests a discontinuous field and the overlay probe deliberately misroutes visuals. Their expected diagnostics are retained.

The [verification matrix](catalogue.md#native-debug-verification) distinguishes scalar references, CPU field comparisons and live-versus-rebuilt consistency. The independent script returned zero maximum channel error for all 48 requested images. The later full correctness review, stress example and performance phases are separate tasks. No other platform or profile was used.

## US3 · Separate untimed stress application

T071–T073 first failed on the absent fixture, argument and shared comparison modules. Added checks for seed outputs, largest remainders including ties, count and containment failures, dual-resolution input replay, five diagnostic scenes, four reset scripts, argument isolation, duplicate file rejection and six ways paired stimuli can disagree. T074–T079 use the same physical-pixel inputs as those tests. The renderer test first lacked a legal split function. Its completed assertions cover payload records, whole postfix programs, opacity layers and an oversized indivisible program.

The capture initially attempted to access the render sub-app after its transfer to the pipelined renderer. Setup now installs the submission receipt before finalizing plugins. The interactive test caught a missed input transition and a window shutdown that failed to complete after the final capture. The fixture injects keys on the first full update after each readback. The app deactivates the camera and drains pending GPU work on cancellation. The final nine-stage run returned success. The conic probe initially observed approximately (0.25, 0, 0.75) on the right ray. Both horizontal rays passed after the shader correction.

Native macOS debug, Forge, Apple M1 Pro Metal, existing target/debug only. Three-package test suite passed 114 checks, no ignored tests. The isolated drawing consumer built and exercised both example harnesses, with 11 showcase tests and one stress test. The live state test is compiled into both harnesses. Clippy with warnings denied passed for the renderer library and tests, both examples, stress_live, ramps and the isolated stock adapter. The example probe uses the workspace allowances for Bevy system parameter count and type complexity. See [fixture evidence](fixtures.md) for all sizes, counts, limitations and the stock differences. No benchmark or optimization trial ran.

## US5 untimed correctness

T080–T083 ran on the existing macOS debug target with Forge and Metal. The independent f64 checks cover geometry, gradients and paint. The complete sequence and matched input checks are recorded in [the manifest](scene-manifest.md). The three SDF packages passed 120 tests with no failures or ignores. Focused Clippy covered the renderer library, tests, reference example, both examples and the drawing fixtures. Rustfmt and whitespace checks passed.

The initial edge fixture failed 22 pixels including four faded border corners. The targeted correction and subsequent neutral-edit regression are described in [the gate record](correctness.md). The first archive writer rejected a linear RGBA8 surface. The replacement preserves raw channel values, converts BGRA order when necessary and rejects missing or incorrectly sized data. The rerun passed. The independent mask checker initially rounded the middle column of a 1080p grid one pixel left because it divided before multiplying. The reference now computes the rational cell center before snapping. No renderer input or tolerance was changed for that correction.

All 216 independent raw image comparisons returned zero differing bytes. The separate nested f64 check had no pixel above one sRGB code. All 24 distribution measurements reproduced the previous incidence and occupancy counts. The [image index](images.md) lists the readbacks and [stock evidence](stock.md) identifies four exclusions. At the end of T083 the motion review was still outstanding. Its disposition follows.

## T084 and T085 · Local review and identity freeze

George approved Moving lens and Dashed line, then authorized Codex to review the remaining cases. The [correctness record](correctness.md) contains the observations, scope, known stock exclusions and verified [identity manifest](gate-c.sha256). No renderer changes were needed.

- On the Mac, the existing target/debug binaries ran `python3 -B specs/008-bevy-sdf-ui/verification/compare_audits.py --size 128 --case 04a 04b 12 13 --frame {0..105}` with the Metal backend. All 424 frame pairs matched exactly. The 120 saved lens and dash pairs also matched on recheck.
- Rechecked the 16 input reports, material reconstruction and reset bytes, neutral controls, independent nested images and stock comparison records. All 30 stock records reproduced the prior data, including the four documented exclusions. No excluded pair counts as a pass.
- The coincident variant used a temporary copy of verification/features/src/nested.rs with the blue operand and CPU sample changed from (3, 0), radius 6.71, to (−3, 0), radius 6.37. The same change was made to the independent blue distance in compare_nested.py. The Forge-built macOS debug probe returned zero CPU mismatches. The f64 check found zero pixels above one sRGB code.
- No cases were skipped within these replays. The earlier package tests and lint results remain the recorded source checks. Other devices, exhaustive full-resolution stress rendering and performance results remain outside this decision.

## T086–T089 · Timing and O01

The first synthetic timing and statistics runs failed the warm-up reset, timeout, invalid data and comparison assertions. After implementation, all 127 package checks and 12 example checks passed. Focused Clippy with warnings denied passed for the renderer library and tests, drawing examples and stress_live (with the workspace system-parameter allowances), and the isolated stock adapter. Rustfmt and whitespace checks passed. Native macOS debug, Forge, Apple M1 Pro Metal, existing target/debug only.

The first stock profile stopped on Bevy's retryable shader state. The next timed out before sample collection. The diagnostic retry identified 131 phase entries for 130 fixtures including a layout node. The harness now waits for pending shader imports and counts distinct authored entities on ready pipelines. The 01, 04, 05 and 06 readiness probes passed. These preliminary records remain outside the timed series.

All 24 eligible full-size paint captures (01–06, both renderers, both sizes) matched the gate C bytes at frame 150. The four scripts and the 1,000-item dense translucent animation at 800 × 420, frame 150, also matched the frozen executables. The latter crosses a submission boundary. The 16 independent audit cases at 256 × 256 frames 0 and 17 and 192 × 192 frame 31 had zero differing bytes. See [the controls](baseline.md) for hardware and limitations.

## T092–T095 · Initial spatial experiments

The selector test initially lacked the registry and schedule. A keep-all implementation failed the panning reference. The selector, schedule, argument and viewport tests passed after implementation. The renderer unit tests additionally exercise actual control restoration with offscreen geometry. Focused Clippy passed for the renderer library and tests, isolated drawing examples, stress_live and the stock adapter. The example harnesses passed 12 tests. The final focused library, argument and variant rerun passed 11 tests. See [the viewport evidence](variants.md) for image coverage and remaining formal comparisons.

## T095–T097 · Viewport measurements and transformed bounds

The macOS debug commands used the existing target and `docs/agents/sdf-forge`. The control revision was `80fb1e48f`. For T096, `test -p bevy_sdf_ui_render --test variants` against a geometry-only test interface reproduced five failures. The clip, finite-range, exact-query, stroke/shadow and wave footprint tests failed. The sampled deformed circle reached (−15.5, −12.5) outside the initial y minimum of −10.93. The existing U4 analytic extrema check passed before changes.

After T097 all ten variant tests passed. The U4 test transforms samples from triangle, oriented box, segment, sector, quadratic, flattened cubic, bounded parabola, cut disk, egg, star and oriented vesica contours. It checks the unbounded parabola fallback separately. The renderer unit test keeps operands, field inspection, blur and repeated grids unrestricted and checks viewport origin and reset. Commands after wiring the shader included the following.

```sh
export CARGO_TARGET_DIR="$PWD/target" WGPU_BACKEND=metal
docs/agents/sdf-forge test -p bevy_sdf_ui_render --lib --test variants --test views --test arguments --test reports --test timing --test effects --test reference --test catalogue --test compound
docs/agents/sdf-forge clippy --no-deps -p bevy_sdf_ui_render --lib --tests -- -D warnings
docs/agents/sdf-forge test --manifest-path specs/008-bevy-sdf-ui/verification/features/Cargo.toml --features drawing --example sdf_ui_showcase --example sdf_ui_stress
```

The focused renderer run passed 65 tests and the example harnesses passed 12, with no ignores. Clippy also passed for both drawing examples, stress_live and stock with the previously documented allowances. The focused variants rerun passed after changing trigonometry to Bevy math. See [the spatial evidence](variants.md) for executable identity, image checks and timing coverage.

## T098–T099 · Screen grid

Native Apple Silicon, macOS debug, Forge, existing target. For T098, `docs/agents/sdf-forge test -p bevy_sdf_ui_render --test variants` first ran with a single keep-all cell. Three tests failed. The grid violated partial edge dimensions, retained an offscreen entry in tile (0,0) and lacked a tile selector. All 13 variant tests passed after wiring O04. The independent mask test checks every entry in every cell, including a nonzero viewport origin, exact boundaries, unknown support and multiple 64-entry words. It also checks a mask budget one word too small.

The renderer tests verify a capacity failure preserves the original style data, reports the bounds fallback and clears state on reset. A one-cell mask covering every entry cannot claim work savings. The T095–T097 focused commands above passed 70 renderer tests and 12 example tests, none ignored. Clippy with warnings denied passed for the renderer library and tests, the isolated drawing examples and stress_live with the documented Bevy allowances, and the stock adapter. The [tile record](variants.md#o04-screen-grid) lists image checks and timing limits.

### Short timing protocol

The initial tests rejected the new request and observed five warm-up seconds in the development clock. After separating the protocols, `docs/agents/sdf-forge test -p bevy_sdf_ui_render --test arguments --test timing --no-fail-fast` passed all nine tests. The final focused run passed 72 renderer tests and 12 example tests, zero ignored. All three Clippy checks passed again. Verified the runner's shared deadline at 180 seconds and with prior time charged. Recomputed all five development medians and p95 values from raw samples and checked the grid dimensions, byte counts, activation and formal-comparison exclusion. No exhaustive sweep ran.

## T100–T101 · Ordered candidate lists

With `docs/agents/sdf-forge test -p bevy_sdf_ui_render --test variants`, three new tests failed against the dense mask interface. The first tile decoded as empty, unrestricted entries consumed the wrong representation and the two selectors were missing. After implementation all 16 variant tests passed. The test scans every tile independently at four sizes, checks original indices and duplicate placements across 4,107 inputs, compares both builders byte for byte and rejects a budget one word too small. The renderer test also checks the actual fallback and unchanged scene.

On the existing macOS debug target, the focused renderer test command from T095–T097 passed 76 tests. Both isolated example harnesses passed another 12. No ignores. Clippy with warnings denied passed for the renderer library and tests, drawing examples, stress_live and stock with the existing allowances. The isolated test's band-count assertion was added after the initial lint flagged the unread field. Rustfmt and whitespace checks passed.

The [O05 evidence](variants.md#o05-compact-per-tile-lists) records 14 byte-identical captures, independent checks of raw medians, p95, charged time, capacity and activation. Only the single development screen ran. No multi-platform or formal paired performance result is claimed.

## T102–T103 · Fullscreen tile evaluation

On the Mac, `docs/agents/sdf-forge test -p bevy_sdf_ui_render --test variants` first ran the new tests against the previous list representation. Three failed. The overlap test interpreted a payload as an instruction, the split-draw test read IDs 0/1/2 instead of offsets 0/4095/8194, and the selector was missing. The final rerun passed all 19 variant tests. The overlap check compares every pixel across a 67 × 35 viewport against a complete ordered program. It includes a repeated translucent coat, layer delimiters, partial cells and a capacity shortfall.

The first Metal implementation passed the initial image checks but included even distant Boolean programs in every tile. `docs/agents/sdf-forge test -p bevy_sdf_ui_render --lib direct_tiles_include_or_exclude` initially reported zero bounded instructions where all four were expected. It passed after a common group extent was applied. Adding an unproven stroke restores unrestricted evaluation. The final focused run used the same T095–T097 commands and the existing macOS debug target. All 80 renderer and 12 example tests passed with no ignores. Clippy passed for the renderer library/tests, drawing examples, stress_live and stock with the existing allowances. Rustfmt and whitespace checks passed.

The [O06 record](variants.md#o06-fullscreen-tile-evaluation) covers 14 final Metal comparisons, both development screens and remaining limitations. Raw screen samples were checked for dimensions, counts, activation, storage, median and nearest-rank p95. No exhaustive benchmarks ran.

## T104–T105 · Empty tile exits

The initial keep-everything model in `docs/agents/sdf-forge test -p bevy_sdf_ui_render --test variants` reported zero backdrop pixels where the first frame expected 1,251. The selector was also missing. After implementation all 22 variant tests passed. A 65 × 35 target exercises motion into a three-pixel corner tile and removal. Unknown support keeps cells occupied. A separate render-world test distinguishes a scene with fewer candidates in every cell from a scene with genuinely empty cells.

The final focused T095–T097 commands passed 84 renderer and 12 example tests with no ignores. Clippy with warnings denied covered the library and tests, drawing examples, stress_live, empty_tiles and stock, with the established allowances for Bevy systems in the drawing consumer. Rustfmt and whitespace checks passed.

The [live probe](../verification/features/src/empty_tiles.rs) reused one 99 × 67 Metal target through four readbacks. It checked disk interiors and the backdrop beyond the antialias fringe as the moving disk crossed tile boundaries, disappeared and the last disk was removed. The [O07 record](variants.md#o07-empty-tile-exits) also covers 12 byte comparisons, including edges, plus the single budgeted timing screen. The full T106 sweep is deferred.

## T107–T108 · Change tracking

The initial full-rebuild implementation failed all three new tests in `docs/agents/sdf-forge test -p bevy_sdf_ui_render --test variants`. An idle frame refreshed eight cells instead of zero, the group edit refreshed eight instead of two, and the new selector was missing. The final 26 variant tests passed. The cache comparisons include edits, removal, slot shifts, duplicates, changed record offsets, unknown influence, viewport origin, tile-size changes, capacity fallback and a 96-frame sequence across partial cells and draw boundaries. Each packed result was compared with independent full reconstruction. The snapshot test also checks style-only changes and clip and vertex payloads.

Using the existing macOS debug target with SDF Forge, the focused renderer command recorded for T095–T097 passed 89 tests. Both example harnesses passed another 12. None were ignored. Clippy with warnings denied passed for the renderer library and tests, drawing examples, stress_live, dirty_tiles and stock using the established drawing consumer allowances. Rustfmt and whitespace checks passed.

The [live probe](../verification/features/src/dirty_tiles.rs) ran separately with full and incremental tile preparation. All 12 paired images matched byte for byte. Only the intentional idle pair was unchanged across consecutive steps. Another five paired Full HD captures matched at frame 150. The [O08 record](variants.md#o08-incremental-tile-preparation) documents the short screen and limitations. No exhaustive benchmarks ran.

## T109–T110 · Persistent output

With `docs/agents/sdf-forge test -p bevy_sdf_ui_render --test variants`, all three new tests failed against full redraw. Idle reuse reported zero of 2,275 pixels, clean regions were rewritten and both selectors were missing. All 29 variant tests passed after implementation. The tests cover cold starts, missing invalidation data, idle frames, an edit to a three-pixel corner tile, adjacent dirty runs, alpha removal and control restoration.

Using only the existing native macOS debug target, the T095–T097 focused commands passed 93 renderer tests and 12 example tests with no ignores. Clippy passed for the renderer library/tests, dirty_tiles, both examples, stress_live and stock with the existing drawing-consumer allowances. The test-only write counter now uses a fixed array as required by Clippy. Formatting and whitespace checks passed.

The [probe](../verification/features/src/dirty_tiles.rs) adds a final backdrop-only change to the O08 sequence. The two retained modes each matched 13 full-redraw frames. Only the intentional idle pair was unchanged between adjacent frames. Both modes also matched three Full HD images apiece. The [O09 evidence](variants.md#o09-persistent-output) includes all charges, activation, saved pixels and limits. Formal pairs and full sweeps remain deferred.

## T111–T112 · Selective membership updates

The first `docs/agents/sdf-forge test -p bevy_sdf_ui_render --test variants` run used the existing dirty-list rebuild. It reported four list writes for a recolor that required zero, and the selector was missing. The final 32 variant tests passed. A 96-frame sequence checked insertion, removal, duplicates and address shifts against a fresh ordered table on every frame. Other checks covered moves inside one span, crossing one tile boundary, reordering, lighting, removal and idle reuse. The renderer unit test independently varies transform, geometry, material, ordering and shading data, including relocation of unchanged style payloads.

Using the existing macOS debug target with SDF Forge, the focused T095–T097 commands passed 98 renderer checks and 12 example checks with no ignores. Clippy passed for the renderer library/tests, drawing examples, stress_live, dirty_tiles and stock with the established allowances. Formatting and whitespace checks passed.

The [live edit probe](../verification/features/src/dirty_tiles.rs) adds overlapping translucent disks, a stacking change, a radius change and recoloring. All 17 frames of each retained mode matched O07 full redraw byte for byte. Only the deliberate idle pair matched its preceding frame. Another five Full HD pairs matched. See [the O10 record](variants.md#o10-selective-membership) for the short timing result. No exhaustive comparisons ran.

## T113–T114 · Projected detail

`docs/agents/sdf-forge test -p bevy_sdf_ui_render --test variants` first ran the new tests against a full-only selector using local diameter. All three failed. The selector retained full detail below a threshold, ignored hysteresis and measured the wrong projected size. The final 35 variant tests passed. The renderer also verifies that thin strokes, open paths, effects, operands and inspection stay at full detail and that separating coincident shapes cancels aggregation.

The T095–T097 focused commands on the existing macOS debug target passed 102 renderer checks and 12 example checks with no ignores. Clippy passed for the renderer library/tests and stock. The first example lint invocation misplaced the lod_motion binary option after the compiler-argument separator. The corrected invocation passed for both examples and dirty_tiles, stress_live and lod_motion with the established allowances. Formatting and whitespace checks passed.

The [live motion probe](../verification/features/src/lod_motion.rs) replayed ten steps on the same entities in each mode. The automatic path and the O10 full-detail path matched byte for byte at each step. A disk moved from between pixel centers onto one at step 8 and back. The probe checked that its center sample lit only on that step. The [O11 evidence](variants.md#o11-projected-detail) also covers 20 still comparisons and the budgeted development run. Formal verification remains deferred.

### Reopened T113–T114

`docs/agents/sdf-forge test -p bevy_sdf_ui_render --test variants` reproduced failures for apparent-size normalization, removal of straight subdivisions and the quadratic chord envelope. The new fixtures test initially rejected the unknown large scene. Rerunning the focused native debug checks after implementation passed 106 renderer checks, 12 example checks and 9 fixture checks with no ignores. The nested guard test checks separation, overlap, a stroked group and an incompatible outer operation. Clippy passed for the renderer library/tests, drawing consumer, motion probe and stock. Formatting and whitespace checks passed.

Compared 50 same-target live frames and six Full HD stills against O10. The paired output was byte-identical. Recalculated median and p95 from the three sampled frames per mode and checked dimensions, counts, activation and the shared deadline. See [the extended evidence](variants.md#reopened-o11--complex-geometry-and-display-scale). The prior 96-entry checks remain historical evidence. Broader O14–O18 comparisons and device testing remain open.

### Fixed-zoom compound probe

SDF Forge macOS debug passed 120 tests across the two examples and the renderer library, variants, views, arguments, reports, timing, effects, reference, catalogue and compound suites. Focused Clippy passed for the renderer and drawing probes with the existing probe allowances. The two new tests exercise independent selectors and reconstruct the five per-axis weights from the original 17 bilinear samples. See [Metal captures and limitations](variants.md#fixed-zoom-compounds).

### O12 pan and zoom

The first SDF Forge run of `test -p bevy_sdf_ui_render --test variants pan_zoom` failed on an unrecognized selector (one failure, 40 filtered). The starting tree was `04d81c44c`. The expanded comparison checks overlap and newly exposed pixels, coverage near a transformed edge, regeneration after temporary reuse and invalidation on content changes.

All four focused O12 checks passed after the planner implementation. Live rendering and timing are tracked under T116.

Final renderer checks passed 113 tests with zero ignored, including five O12 tests. SDF Forge ran `test -p bevy_sdf_ui_render --lib --test variants --test views --test arguments --test reports --test timing --test effects --test reference --test catalogue --test compound` and `clippy --no-deps -p bevy_sdf_ui_render --lib --tests -- -D warnings`. Focused formatting and whitespace checks passed.

Independent review against `04d81c44c` found two in-scope issues. O12-R1 could carry temporary pixels into a shifted layer or another zoom level. The renderer now rejects that history before changing pose and regenerates the first settled frame. The fifth regression test covers both sequences. O12-R2 reported storage through O09 counters. O12 now reports a layer capacity upper bound. Independent recheck cleared both findings.

The initial showcase CLI and fixture test rejected the missing script. Final Forge runs passed 13 showcase, three stress and three live probe tests, for 132 focused tests including the renderer. Drawing and stock probe Clippy checks passed. O12-R3 concerned a self-comparison if reference and candidate directories coincided. The live probe now rejects matching canonical paths, including symlink aliases. A negative check confirmed rejection before capture. Independent review cleared R3. After the fix the probe passed its three tests again and captured 60 Full HD frames in separate directories. All 45 comparisons passed byte for byte. [Timing and limitations](variants.md#o12-pan-and-zoom) include the intentionally deferred formal matrix.

### O13 procedural backgrounds

Against `a3288c0a7`, SDF Forge `test -p bevy_sdf_ui_render --test variants patterns` first failed at the missing O13 selector (one failure, 45 filtered). The showcase also rejected the new script in its first failing fixture test. All four initial renderer comparisons then passed, covering finite rows and grids, seam and scale changes, larger neighbors on either end, a smaller replacement, and unsupported layouts.

O13-R1 (medium) exposed a sign error at a seam when subtracting a distant origin rounded the coordinate to a half-cell. A disk regression first produced 0 instead of −0.00012207031. Compare the residuals from both bracketing centers independently on each axis. The disk and the rectangle at −1/512 with centers −65535, −21845, 21845, 65535 now agree with exhaustive distances. O13-R2 (low) removed a dependence on unrelated tile rejection from activation accounting. Require a matching selector and a complete nonempty sequence with folded fields in every sample and no experiment fallback.

The SDF Forge debug command `test -p bevy_sdf_ui_render --lib --test variants --test views --test arguments --test reports --test timing --test effects --test reference --test catalogue --test compound` passed 118 tests with zero ignored, including five O13 checks. Renderer `clippy --no-deps -p bevy_sdf_ui_render --lib --tests -- -D warnings` and scoped rustfmt passed.

Final drawing checks passed 31 tests (17 showcase, seven stress, seven pan_motion). The shared harness tests run under each target. Focused drawing and stock Clippy checks, rustfmt and whitespace checks passed. Independent read-only review against `a3288c0a7` cleared O13-R1 and O13-R2 after fixes. The first partial capture run stopped after three matched frames for the seam correction. The final binary passed all six Full HD comparisons and the independent distance scan. See [measurements and limitations](variants.md#o13-procedural-backgrounds). No exhaustive run or other target was used.

### Compact O13 verification

The starting point was `23310c9cf`. The initial storage test failed against the explicit-only API. The new fixture parser rejected the missing repetition script and the Python harness tests lacked the new runner. Additional red checks covered opposing gradients, a far row center and ignored polar edits. See the [representation contract](../contracts/optimization.md#compact-domain-repetition).

The packing test measures the actual vector count, independent of inline type size. At 10, 100, 1,000 and 10,000 regular placements, the descriptor occupies four 16-byte vectors. A single replacement adds three vectors (112 bytes total) at every count. The explicit reference and hybrid inputs are independently constructed. No regular transform array is requested from the procedural authoring API.

The final field suite passed 29 tests. The renderer passed 122 tests across the library, arguments, catalogue, compound, effects, reference, reports, timing, variants and views. The drawing probe passed 20 showcase, nine stress and nine pan_motion tests, including shared harness tests in each target. SDF Forge used the existing macOS debug target. Focused Clippy covered the three SDF crates with `--lib --tests --no-deps -- -D warnings`. An argument test now consumes the parsed matrix fields, resolving an initial unused-field failure.

Independent review against `23310c9cf` cleared six findings after correction.

| Finding | Resolution |
|---|---|
| R1 · conflicting minimizers | Preserve a common derivative, return zero on disagreement and retain the unsupported state separately. |
| R2 · editor coverage | Preserve the legacy folds and add compact unlimited choices and polar edits. |
| R3 · distant center | Rebase infinite queries in mirror periods so padding cannot reject a valid center. |
| R4 · unsupported field | Reject only the affected top-level result before upload, preserving siblings. |
| R5 · wide plateau | Search all potentially tied gradients, including distant overlapping rectangles. |
| R6 · activation | Distinguish compact descriptors from successful hybrid recognition. |

The three Python checks passed, covering placement receipts, animated coverage and interpretation of noisy or incomplete crossover evidence. Drawing and stock Clippy passed. The live Metal field probe passed including nine smooth derivative anchors. The final [image record](variants.md#compact-domain-repetition) covers all three paths plus independent compact-only checks.

The historical 40-placement probe also passed all six byte-exact comparisons on the final binary. In total the capture checks covered 56 Full HD images. The 14 timed runs and 14 diagnostic processes used a single 110.051-second budget charge. Formal repeats remain deferred under T118d.

## Pre-O14 correctness checks

Starting revision `7118d1025ebc6c075cbcc647ce7a310df88750fe`. An existing separate edit in `examples/ui/sdf_ui_showcase.rs` was present at the start (SHA-256 `f2e08fca8dbee657b69c4027c995cbf5f07b3165e6d91de71b0364b8b0e5963c`). The probes use the existing macOS debug target via SDF Forge with Metal. No timings. [Requirements](../spec.md#four-requirements-before-o14) · [Source rationale](../research.md#correctness-before-o14). Raw local evidence under `/private/tmp/sdf-pre14.B2P1X2` may be reclaimed by the OS.

### T118h · Compound stroke scaling

The original 640 × 320 Metal probe failed on 1,152 of 39,424 initial samples with AA off and on. Errors were confined to scaled top, bottom and hole boundaries. Fixed widths passed. The first implementation passed the perpendicular cuts but review H-R1 identified a paint metric coupled to the stroke selection. H-R2 identified that the 5% comparison allowance must be restricted to the AA edge band.

H-R1 reproduced a change from 131 to 55 in the distance ramp and 112 to 96 in Distance when selecting a scaled width at a sample four screen pixels inside the top. Separate local stroke spans preserve the screen field for fill and inspection. The five stroke selections now give identical ramp and inspection samples. H-R2 tightened all channels outside the one-pixel AA band to one code and checks the opaque backdrop. H-R3 reproduced 77/255 instead of 64/255 on a centered quarter-unit stroke. Geometric normals on segments and arcs now avoid differentiating an unsigned distance at zero. Blur and bloom retain the original fill spread.

The intermediate implementation produced black across the older contour control. Restricting local-band logic to its own shader specialization restored the control, including the green/black/black hole samples. This establishes the effect of the change on the tested path, without identifying a Metal driver cause. The unbounded-control diagnostic remains expected. The `hf` rerun passed 39,424 initial, 45,776 rotated and 39,424 restored perpendicular samples per mode. Independent review cleared H-R1 through H-R3.

Use `docs/agents/sdf-forge build --manifest-path specs/008-bevy-sdf-ui/verification/features/Cargo.toml --features drawing --bin strokes --bin contours` from the repository root. Run `target/debug/strokes` and `target/debug/contours` for the older controls. Run `target/debug/strokes <mode>` and `target/debug/strokes <mode> mixed` with `WGPU_BACKEND=metal` and fresh absolute `SDF_EVIDENCE` directories for each of `untuned` and `o06-tiled`. Three 640 × 650 pairs and the additional 128 × 64 mixed implicit ellipse and scaled box pair matched byte for byte. The original controls, 8 compound tests and focused Clippy passed.

### T118i · Hard Boolean cancellation

`i-red.log` records 1,072 unexpected pixels out of 9,600 in the first transparent image across all 12 combinations of operation, coats and AA. The initial geometric identity check cleared those cases while keeping the 0.25-pixel sliver and 12-pixel separation crossing. Nine existing blend profiles also passed. The independent f64 ellipse membership oracle tests parity and subtraction separately from the candidate shader.

Review I-R1 and I-R2 showed that paint-only masks, neutral modifier lists, equal displacement with different paint and singleton wrappers could hide identical geometry. Each case had 292 spurious pixels. I-R3 added an ellipse with semiaxes (8,4) offset by 2 inside a (10,5) cutter. Internal tangency produced 33 unexpected pixels. Moving the inner ellipse another 0.25 pixel left a genuine protrusion. See `ir3-red.log`.

The final seven 600 × 40 pairs in `ir-untuned` and `ir-o06-tiled` matched byte for byte, including restoration. The 30 configurations cover transparent and contrasting backdrops, a surviving sibling and a displaced positive control. The latter asserts visible geometry only, with the expected unsupported implicit precision warning. Nine boundary and nine compound tests, the nine blend profile controls and focused Clippy passed. Independent review cleared I-R1–R3.

Build the same drawing manifest with `--bin compound` and run `target/debug/compound <mode>` in both modes with separate evidence directories. Omit the mode to check the original profiles. The proof compares complete ordered geometry after omitting paint-only finishes. A separate sufficient containment test accepts aligned, unmodified single disks or ellipses sharing a linear map when the normalized L1 center displacement plus the maximum semiaxis ratio is at most 1. No general equivalence of arbitrary implicit programs is claimed.

### T118j · Stroke lens

Case 10 now compares the two stroke transitions to separate f64 ramps. The first 256 × 768 scene failed with 1,356 mismatches at half strength (`j-red.log`). Red fill and green stroke expose the inner ramp and outer alpha independently on a transparent surface. A second set checks stroke-only paint above a sharp checkerboard. A two-pixel stroke checks overlapping ramps, a twelve-pixel stroke separates them and zero width checks suppression. The triangle has a clip. Restoring strength zero must restore the original image.

Review J-R1 found a discontinuity on a quarter-pixel open centerline. The tiny-strength sample dropped from 159 to 64 rather than staying at 159 (`jr-red.log`). The direct open path now keeps its unsigned centerline transition as softness increases. Off-target filtered taps retain their existing two-sided integration. The open line checked 159 at zero and tiny strength, 143 at half, 138 at full, then 159 after restoration. The separate filled lens process retains the earlier control.

The earlier contour control went black with the first lens shader, including simple disk and box controls. Moving implicit refinement after clipping alone did not restore it. Restricting filtered replay to the existing composite stages restored the control. Both composite stages still sample the isolated surface and replay off-target taps. The final `jf` logs show the expected 1/0/0 hole, all 12 appearance/removal controls and 11 exact untuned versus tiled pairs. Open-line center codes were 159, 159, 143, 138, 138, 138, 159. Independent review cleared J-R1 and the composite guard. This is not a claim of equivalence for every off-target filter tap.

With the same drawing manifest build `--bin lens --bin strokes --bin contours --bin appearance`. Run `target/debug/lens <mode>`, `target/debug/lens <mode> filled` and `target/debug/strokes <mode> mixed` in separate processes with fresh evidence paths. The mixed target now includes an active lens. Also run `target/debug/contours` and `target/debug/appearance`. The 13 effects tests and focused Clippy passed. Live cache invalidation remains T118f.

### T118k · Hard compound inspection

The original Distance view gave gray 112 for the center of the ellipse union, consistent with the raw minimum −2 instead of the exposed boundary −3.2. The corresponding Probe view also failed to distinguish the modes. See `k-red2.log`. The control uses semiaxes (5,4) and centers (±c,0) with c = 3, 2, 3. The independent exact value is −4√(1 − c²/25) and the raw value is c − 5. The diagnostic readback preserves the high 24 bits of the float before mapping it to display intensity. It is not a lossless 32-bit readback.

A first unclipped restoration failed, so the final checks include unclipped and clipped inputs. Refinement now replays signed hard geometry without paint. K-R1 forces a single iteration through the real search to check exhaustion. K-R2 checks the fixed outline outside a narrow inspection window. K-R3 initially displayed midgray at both a real zero and a tangent-only intersection. A positive neighbor of a zero is insufficient to certify an exposed boundary. Implicit zero queries require strict samples of both signs within tolerance.

The first integrated replay exposed black output in the older contour fixture, whose only hard query is unsupported. That configuration now signals unsupported precision without enabling projection. The final control passed. The driver-level cause of the earlier black output was not established. Independent review cleared K-R1–R3 and the final shader guards.

The final `kg-*` captures compared 13 pairs including clipped, unclipped, raw, exhausted and tangent controls. For c = 3 and 2, the measured values were −3.2011719 and −3.6679688 against −3.2 and −3.6660607. Approximate mode gave −2 and −3. The actual boundary was gray (128,128,128) and the unsupported grid was amber. Tangent-only contact and exhausted search were violet. The narrow inspection window left the fixed outline four pixels wide. All 21 earlier pairs were repeated under `guard` and matched. After K, H’s Distance code is 96 across all five stroke selections, reflecting the same local distance. The paint ramp remains 131.

### Final focused checks

[Replay commands and diagnostic key](../quickstart.md#pre-o14-correctness-replay). The final `kg-check0` through `kg-check5` logs cover the six drawing probes and their focused checks. SDF Forge ran `test -p bevy_sdf --test boundary` (10) and `test -p bevy_sdf_ui_render --test compound --test effects --test reference` (9, 13 and 7). The renderer library passed 15 tests. Focused Clippy, scoped rustfmt and whitespace checks passed. No ignored tests were counted. Existing strokes, compound, contours, appearance and fields controls passed. No timing, exhaustive matrix, mobile checks, retained-history replay or O14 work ran.
