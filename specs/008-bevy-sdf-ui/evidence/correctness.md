# Correctness gate C · Pending

**Do not start baseline measurement or optimization.** This macOS debug review establishes a local correction and a bounded evidence set. T084 and T085 remain open pending human motion review and acceptance of the local visual catalogue. No baseline is frozen.

## Reproduction and correction

The clean starting revision was **feat(sdf-ui): add untimed stress scenes and deterministic replay** (`b7e817c55`). At 520 × 480 and frame 150, the original 02, 03, 04 and 09 Metal outputs reproduced the prior raw captures byte for byte. The border had four faded corner pixels per rectangle. The first corner gave 0.854902 coverage instead of 1. The rotated rectangle had peak independent coverage error 0.027556. The targeted 80 × 40 white-on-black test failed 22 pixels at a one-code limit.

The fullscreen shader used screen derivatives of sampled distance to convert an antialias width. Adjacent lanes at a corner can see different nearest sides. The combined derivative then overstates the pixel footprint. For unwarped Euclidean disks, boxes and ellipses under uniform scale, rotation or reflection the inverse transform gives the physical pixel size directly. Other transforms and metric-changing fields retain the sampled footprint. The exact distance, paint, child ordering and hard zero-width rule are unchanged.

The independent border test now has zero coverage error. The transformed rectangle has peak error 0.001961 after quantization. Adding a zero-strength wave, zero twist and neutral mask initially restored the corner defect. The renderer now distinguishes deformation from neutral controls. Replaying the edit on the same entities at the same coordinates produced identical bytes. An earlier two-row test confounded translation rounding with the neutral edit, so the final test changes only the controls.

## Scope of the conclusion

- [Numeric anchors](numeric.md) and [input manifest](scene-manifest.md) passed their automated checks.
- [Image evidence](images.md) records catalogue edits, independent frames, camera isolation and motion sampling. Manual inspection of stills and automated motion comparisons do not constitute human playback approval.
- [Stock comparisons](stock.md) support 01–06 on the checked Mac. Exclude 07–10 for the documented center, shadow and raster-boundary differences. No stock code changed. The SDF masks match the analytic coverage reference within one code at the checked dimensions. No tolerances were widened.
- The four other target platforms remain unverified. Full-resolution stress readback of every workload is not claimed. Neither a timing run nor an optimization experiment is part of this evidence.

Before closing the gate, record the human review and any failures with scene and frame identity, correct confirmed local defects and rerun their checks. Freeze source, binary and input identities only after acceptance.
