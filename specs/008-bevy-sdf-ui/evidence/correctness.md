# Correctness gate C · Passed for macOS debug

**T084 and T085 closed.** George reviewed two sequences and explicitly delegated the remaining sequences and catalogue to Codex. The local review found no unresolved SDF rendering defect. This decision covers the agreed Apple M1 Pro Metal fixtures. It freezes the untuned identities only. No timing data was collected and no optimization work started.

## Human motion review

- **Moving lens (audit-10)** — George approved playback of the macOS debug capture. He saw no flicker or disappearing details.
- **Dashed line (audit-14)** — George approved playback. He saw no flickering or detached dots.

## Delegated visual review

Codex inspected the four remaining sequences as ordered frame sheets and compared every raw RGBA8 frame with its independent f64 drawing. The original viewer contained eight phases per sequence. The follow-up replay covered every frame from 0 through 105 at 128 × 128. All 424 pairs matched exactly, including all 32 earlier samples. Together with the two user-reviewed 60-frame sequences, this covers 544 distinct scene/frame pairs. The loop restart is outside the simulated sequence.

| Scene | Visual finding | Identical adjacent pairs |
|---|---|---:|
| 04a · Repeated disks | The small disk retained its contour as the larger disk moved across the viewport edge. No ownership seam. | 10 |
| 04b · Displaced shell | The wave carried the crests and hollow interiors continuously across cells. No filled holes or clipped crests. | 0 |
| 12 · Oblique join | The bevel stayed attached through translation and reversal. No cracks or detached pixels. | 5 |
| 13 · Remote shadow | The blocker moved the shadow boundary and exposed the lit surface without trails. | 1 |

Every hold also appeared in the corresponding reference. No unexplained discontinuity, missing frame or stale result was found. This is a review of rendered sequences, not a test of live presentation cadence.

Codex reviewed the ordinary, illuminated, field and Boolean gallery captures, the three geometry poses, nested joins, material edits and resets, appearance stages and twelve camera states. The clipped unbounded paths, empty limits and intentionally unavailable field markers agree with their specified behavior. The [image index](images.md) identifies the finite sets. The 846 live material edits matched their reconstructed images, and all resets returned the original source. Camera order, incompatible visual isolation and retargeting agreed with the recorded states.

An additional verification-only copy of the nested fixture put both inner disks at (−3, 0) with radius 6.37, retaining different paint. The independent f64 input received the same geometry. Codex visually checked coincident and nested XOR across the operator grid. Both the original and coincident 1,600-expression grids passed independently, each with a maximum difference of one sRGB code over 640,000 samples.

## Reproduction and correction

The clean starting revision was **feat(sdf-ui): add untimed stress scenes and deterministic replay** (`b7e817c55`). At 520 × 480 and frame 150, the original 02, 03, 04 and 09 Metal outputs reproduced the prior raw captures byte for byte. The border had four faded corner pixels per rectangle. The first corner gave 0.854902 coverage instead of 1. The rotated rectangle had peak independent coverage error 0.027556. The targeted 80 × 40 white-on-black test failed 22 pixels at a one-code limit.

The fullscreen shader used screen derivatives of sampled distance to convert an antialias width. Adjacent lanes at a corner can see different nearest sides. The combined derivative then overstates the pixel footprint. For unwarped Euclidean disks, boxes and ellipses under uniform scale, rotation or reflection the inverse transform gives the physical pixel size directly. Other transforms and metric-changing fields retain the sampled footprint. The exact distance, paint, child ordering and hard zero-width rule are unchanged.

The independent border test now has zero coverage error. The transformed rectangle has peak error 0.001961 after quantization. Adding a zero-strength wave, zero twist and neutral mask initially restored the corner defect. The renderer now distinguishes deformation from neutral controls. Replaying the edit on the same entities at the same coordinates produced identical bytes. An earlier two-row test confounded translation rounding with the neutral edit, so the final test changes only the controls.

## Scope of the conclusion

- [Numeric anchors](numeric.md) and [input manifest](scene-manifest.md) passed their automated checks.
- [Image evidence](images.md) records catalogue edits, independent frames, camera isolation and motion sampling. The two human approvals and the delegated review are recorded separately above.
- [Stock comparisons](stock.md) support 01–06 on the checked Mac. Exclude 07–10 for the documented center, shadow and raster-boundary differences. No stock code changed. The SDF masks match the analytic coverage reference within one code at the checked dimensions. No tolerances were widened.
- The four other target platforms remain unverified. Full-resolution stress readback of every workload is not claimed. Neither a timing run nor an optimization experiment is part of this evidence.

## Frozen untuned identities

The reviewed source is **fix(sdf-ui): preserve antialiasing width at borders and corners** (`ddbe75e6007def5cdcf6f1f73b31fb634b50f3cf`, Git tree `a8d231550faa87ad31bb56d7cd33d1122b4532a3`). The stock export is pinned to `addd6a4822e8ef2cb462c224a9007d3fd555cf95`. Only review records changed after the reviewed commit. The scratch coincident probe used the existing debug directory and did not modify the renderer.

[The SHA-256 manifest](gate-c.sha256) identifies the version-one inputs, contracts, dependency locks, scalar oracle and four retained binaries. All 39 entries verified against the workspace and the local snapshot. All four binary hashes also matched the earlier final rebuild record in [stock.md](stock.md). From the repository root, run `shasum -a 256 -c specs/008-bevy-sdf-ui/evidence/gate-c.sha256` before using these inputs again. A mismatch requires investigation before reusing the evidence.

Local evidence root on the review Mac is `/private/tmp/sdf-correctness.KwE3uj`. The `gate-c` subdirectory holds local copies, `continuous.html` packages the replay, `gate-check.log` records comparisons and `coincident` contains the extra fixture. These temporary files may be cleared by macOS. The manifest and Git identities are the durable records.

## Pre-O14 retrospective gate

**Passed for the four specified local cases.** The [requirements](../spec.md#four-requirements-before-o14) were checked against the working changes from `7118d1025` using SDF Forge on Apple M1 Pro Metal, macOS debug. This supplements the historical gate above. It does not replace the frozen identities. See [test details and intermediate failures](tests.md#pre-o14-correctness-checks) and [reproduction](../quickstart.md#pre-o14-correctness-replay).

| Task | Original failure | Corrected and independently reviewed outcome |
|---|---|---|
| T118h · STROKE | 1,152 unexpected samples in the initial axis-aligned probe | Scaled 4-unit outlines measure 8 pixels at sides and 4 at top and bottom. Fixed remains 4. Rotation, cutout, subpixel AA, paint invariance and restoration passed. Three frame pairs. |
| T118i · CANCEL | 1,072 unexpected pixels for coincident ellipses | Seven pairs preserve both backgrounds through hard subtraction and XOR, including wrappers, neutral masks and internal tangency. Distinct crossings, slivers and a surviving sibling remained visible. |
| T118j · LENS | 1,356 mismatches at half strength | Seven moving stroke frames, three filled controls and one shared mixed frame matched. The individual transitions, narrow combined alpha, clipping, checkerboard, open-line continuity and restoration passed. |
| T118k · PRECISION | Exact inspection displayed the operand minimum | Thirteen pairs distinguished exact, approximate, unsupported and unresolved cases in Distance and Probe with and without a stroke. Maximum observed absolute error at the two numeric anchors was below 0.002 render pixel. |

The final 34 pairs (68 frames) matched byte for byte between untuned and O06 tiled rendering or their paired diagnostic variants. Each task also has separate reference assertions. The mixed frame is counted once. Review checked the source techniques, implementation, tests and fixes against the starting revision. No outstanding review blocker remained. Bounded implicit queries can explicitly report unresolved results. Cancellation proofs are sufficient conditions, not a general equivalence solver. The covered poses do not establish live cache invalidation (T118f), other devices, performance or general visual parity.
