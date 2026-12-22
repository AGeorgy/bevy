# Boolean composition on Apple M1 Pro

Native macOS debug, Metal and the original target/debug. The following checks exercise the working renderer. The independent catalogue review, baseline and optimization phases remain pending.

## Inspect the showcase

From the checkout root with the native SDF launcher installed, run

```sh
export CARGO_TARGET_DIR="$PWD/target" WGPU_BACKEND=metal
manifest=specs/008-bevy-sdf-ui/verification/features/Cargo.toml
docs/agents/sdf-forge run --manifest-path "$manifest" --features drawing --example sdf_ui_showcase
```

Open the two-circle button or press B. Each row shows union, intersection, subtraction and XOR from left to right. The first row is hard and the second is smooth. The lower left compares ordinary layers with an explicit union. The lower right cuts through two joined rectangles inside a clipping parent.

| Action | Key or gesture |
| --- | --- |
| Switch between ordinary painting and a union | G or tap the lower-left circles |
| Change smooth profile | P or curve icon |
| Replace child paints with mint and restore them | C or concentric disks |
| Toggle mixing without changing the silhouette | M or two colors |
| Reverse layer order | O or opposing arrows |
| Pause motion | Space or pause icon |
| Adjust strength, including zero | Up and Down |
| Restore automatic strength | R |

## Renderer checks

Run each binary through the same manifest and drawing feature. Use SDF_BOOLEAN_CAPTURE with a PNG path for the optional gallery capture.

```sh
for scene in compound contours layers live gallery; do
    docs/agents/sdf-forge run --manifest-path "$manifest" --features drawing --bin "$scene" || exit 1
done
```

- **compound** compares the four hard and four smooth operations on overlapping red and blue disks. Each of the nine profile stages had zero mismatches against the CPU implementation. It excludes a 0.01-unit band around zero and allows 0.012 linear RGB error. Independent numeric anchors and cutoff cases are in the blending harness. CPU and shader agreement alone cannot establish reference correctness.
- **contours** checks the two-disk union at five times the scale of the radius-five reference. The CPU reference center is −4 and the explicit approximate interior is −2. The three-unit inset leaves the center clear by default and covers it in approximate mode. Fixed width stays clear even with approximate mode requested. Identical subtraction and XOR and a tangent intersection left no painted pixels. A disk, a box and a nested hole retained their outlines.
- **layers** checks red below blue on black. Group alpha 0.5 produced half blue, per-shape alpha 0.5 produced quarter red plus half blue, and two nested half opacities produced quarter blue. The hard first-wins tie, disabled paint, hard paint on a smooth silhouette and live removal of the shared override passed. A clipped scrolling-panel hierarchy contains a subtraction with a ring and a union of two panels. Both sides of the clip were sampled. Deleting the base promoted the ring and deleting the ring left an empty result.
- **live** checks the same disk cutting two separate panels. The source remains in a separate clipped hierarchy. Moving its parent, changing its radius and deleting it produced RR--BBB, RRR--BR, RR----R and RRRBBBB at seven fixed samples. R and B identify red and blue and a dash identifies background. The final sample also checks a foreground layer moving away, returning in reversed order and changing order again.
- **gallery** checks the base controls and switches to the Boolean board. The capture checks for visible content in each of the eight examples. The animated showcase and the deterministic fixtures serve different purposes. The fixture does not simulate every button or physical touch.

## Limits

Exact analytic span projection currently covers similarity-transformed disks and full circular bands, transformed sharp boxes and polygon edges. Hard compounds outside the span representation now use [bounded stroke refinement](visual-audit.md#implicit-strokes). Precision remains conditional on a supported continuous expression and a resolved search. Side classification uses finite precision. Very small intervals and ill-conditioned transforms still need independent investigation. The sampled layer checks do not prove frame-by-frame motion on every device. No timings were collected.
