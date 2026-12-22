# First fullscreen frame on Metal

Apple M1 Pro, macOS arm64, existing debug target. The two fixtures use Bevy screenshot readback. The drawing consumer uses the SDF-only profile. The mixed consumer adds the stock UI renderer. No performance data collected.

From the repository root with the mbx shim first on PATH, run the following.

```sh
export CARGO_TARGET_DIR="$PWD/target" WGPU_BACKEND=metal
manifest=specs/008-bevy-sdf-ui/verification/features/Cargo.toml
cargo run --manifest-path "$manifest" --features drawing --bin circle
cargo run --manifest-path "$manifest" --features mixed --bin overlays
cargo run --manifest-path "$manifest" --features drawing --example sdf_ui_showcase
```

## Isolated camera

The circle passed six interior, exterior and clip probes. In particular (198,100) was green and (205,100) was black inside the disk but across the parent clip. Replacing the same entity’s shape with a rectangle, halving opacity and rotating the parent 90 degrees passed five more probes. Green measured 0.5028866 in linear light over black at both interior points. Both the clipped part and the previous location were black.

## Same-window cameras

The 3D camera clears to blue, an ordinary camera paints a red panel and a dedicated camera paints a green disk. The fixture samples four positions in logical pixels, in order (15,15), (80,80), (120,120), (280,220).

| Change | Observed |
| --- | --- |
| SDF above stock | RGGB |
| Stock above SDF | RRGB |
| Disk sent to ordinary camera | RRBB |
| Disk restored, stock panel sent to SDF camera | BGGB |
| Both restored | RGGB |
| Shift SDF viewport right by 40 | RRGB |
| Deactivate SDF camera | RRBB |
| Restore camera and resize to 480 × 360 | RGGB |
| Remove SDF camera | RRBB |

Both misplaced visuals emitted diagnostics. No stock renderer changes. The world fixture exercises a 3D camera clear, without a mesh. These sample checks do not establish full-image correctness, generic UI material diagnostics, fixed-node behavior, target rebinding, HDR, unsupported hardware or other platforms. Full acceptance remains open.
