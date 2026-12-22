# Untimed sequence manifest · T081

Revision **feat(sdf-ui): add untimed stress scenes and deterministic replay** (`b7e817c55`) plus the local correctness changes. Input version 1, seed 42. The [fixture contract](../contracts/benchmarks.md) controls ordering and physical units. All new checks used macOS debug on the same Apple M1 Pro. Native dimensions are 3024 × 1964.

## Coverage proof

The [fixture tests](../../../crates/bevy_sdf_ui_render/tests/fixtures.rs) regenerated all 18 primary scenes at both target dimensions at four quarter turns. The allocations for 8, 24 and 64 pixels were 598/299/103, 5996/3003/1001 and 59999/30004/9997. Type is the ordered index modulo 13. Static scenes keep phase zero. Dense 100% and 50% variants use identical initial geometry and motion.

For continuous containment, each index retains its seed across counts. Each center moves at most 12 pixels per axis. The largest rotated radius is at most 64 × √2 × 1.25 / 2. Including translation and a one-pixel fringe gives less than 70 pixels against a minimum 80-pixel spread margin. Dense centers have at least 16 pixels of slack inside the central half of each axis. The test checks the margins and enclosing disks for all 100,000 indices in both placements and both sizes. Smaller counts share those centers and the same maximum diameter bound.

The 600-frame period repeats exactly at offsets 600 and 1200. All four 146-entry showcase scripts were checked at every phase of that period and both sizes. Scroll and zoom intentionally cross the viewport. The radius script changes ten top-left radii and the smooth script changes the cutoff of four outer nested operations. The [matched tests](../../../crates/bevy_sdf_ui_render/tests/matched.rs) separately checked the ten 130-item inputs at every frame from 0 through 1799, including clip, transform, order and palette.

## Overlap replay

The six fresh primary reports recompute both distributions at each phase. Entries are shape-pixel incidences / distinct occupied pixels and their ratio before occlusion. No run used timing data. Every count agrees with the request and all 24 dense ratios strictly exceed spread.

| Physical target | Count | Frame | Spread | Dense |
|---|---:|---:|---|---|
| 1920 × 1080 | 1000 | 0 | 300968 / 298434 = 1.0085 | 301088 / 252422 = 1.1928 |
| 1920 × 1080 | 1000 | 150 | 459101 / 446299 = 1.0287 | 458748 / 335715 = 1.3665 |
| 1920 × 1080 | 1000 | 300 | 301036 / 294463 = 1.0223 | 301051 / 251298 = 1.1980 |
| 1920 × 1080 | 1000 | 450 | 176183 / 174652 = 1.0088 | 176443 / 162861 = 1.0834 |
| 1920 × 1080 | 10000 | 0 | 2950267 / 1505394 = 1.9598 | 2950099 / 516128 = 5.7158 |
| 1920 × 1080 | 10000 | 150 | 4494983 / 1653806 = 2.7180 | 4495384 / 548416 = 8.1970 |
| 1920 × 1080 | 10000 | 300 | 2950765 / 1486228 = 1.9854 | 2950937 / 527133 = 5.5981 |
| 1920 × 1080 | 10000 | 450 | 1729119 / 1179389 = 1.4661 | 1729765 / 499210 = 3.4650 |
| 1920 × 1080 | 100000 | 0 | 29472433 / 1746162 = 16.8784 | 29472698 / 555011 = 53.1029 |
| 1920 × 1080 | 100000 | 150 | 44909476 / 1809514 = 24.8185 | 44905579 / 592355 = 75.8086 |
| 1920 × 1080 | 100000 | 300 | 29473356 / 1769554 = 16.6558 | 29471835 / 575284 = 51.2301 |
| 1920 × 1080 | 100000 | 450 | 17274214 / 1716483 = 10.0637 | 17272176 / 542507 = 31.8377 |
| 3024 × 1964 | 1000 | 0 | 301056 / 300127 = 1.0031 | 301166 / 297649 = 1.0118 |
| 3024 × 1964 | 1000 | 150 | 458873 / 457168 = 1.0037 | 458779 / 440417 = 1.0417 |
| 3024 × 1964 | 1000 | 300 | 301127 / 300057 = 1.0036 | 300877 / 292120 = 1.0300 |
| 3024 × 1964 | 1000 | 450 | 176411 / 176206 = 1.0012 | 176291 / 173918 = 1.0136 |
| 3024 × 1964 | 10000 | 0 | 2950397 / 2511299 = 1.1748 | 2950323 / 1353253 = 2.1802 |
| 3024 × 1964 | 10000 | 150 | 4495200 / 3357103 = 1.3390 | 4495356 / 1463417 = 3.0718 |
| 3024 × 1964 | 10000 | 300 | 2949955 / 2444748 = 1.2066 | 2949249 / 1344543 = 2.1935 |
| 3024 × 1964 | 10000 | 450 | 1728414 / 1579981 = 1.0939 | 1728711 / 1103272 = 1.5669 |
| 3024 × 1964 | 100000 | 0 | 29472613 / 5314129 = 5.5461 | 29472507 / 1525342 = 19.3219 |
| 3024 × 1964 | 100000 | 150 | 44905275 / 5406656 = 8.3056 | 44905584 / 1582118 = 28.3832 |
| 3024 × 1964 | 100000 | 300 | 29472618 / 5338580 = 5.5207 | 29472078 / 1547854 = 19.0406 |
| 3024 × 1964 | 100000 | 450 | 17273418 / 5171556 = 3.3401 | 17272200 / 1497747 = 11.5321 |


All counts and ratios reproduced the previous [fixture evidence](fixtures.md#overlap). Diagnostic fingerprints below correspond to phases 0, 150, 300 and 450. Each diagnostic was rebuilt at both sizes and every recorded bound stayed within its target. The fingerprint identifies the input representation for this build only.

| Target | Diagnostic | Count | Fingerprints |
|---|---|---:|---|
| 1920x1080 | sparse | 1000 | d88f5427e58f01b4 d88f5427e58f01b4 d88f5427e58f01b4 d88f5427e58f01b4 |
| 1920x1080 | dense | 5000 | ddf9015c9c6ee097 ea640e9c0a77323a effc243ee993f76d 1a91f01fb73aae9e |
| 1920x1080 | panels | 200 | ec970c2950fa543f 2191b3035843cd7f 533d31e12c8409f0 2191b3035843cd7f |
| 1920x1080 | lines | 10000 | e205d97b14f9630a b59cfbdc710e1932 f911673aa7dcfc56 60488dce3f8bb89d |
| 1920x1080 | zoom | 50000 | b3fe8068cf33fe91 de8964f9a60c31e1 fe0fa239a5ec5989 de8964f9a60c31e1 |
| 3024x1964 | sparse | 1000 | 9a4a0526b2f3e602 9a4a0526b2f3e602 9a4a0526b2f3e602 9a4a0526b2f3e602 |
| 3024x1964 | dense | 5000 | 70c554317b7c4e8e e912d40395a590c7 cc4c2159bffda075 05f70a786622cfec |
| 3024x1964 | panels | 200 | d9b2fefcd2ac23c1 9bf4fd3caed21c24 a68b71b9fd2b6b32 9bf4fd3caed21c24 |
| 3024x1964 | lines | 10000 | b69b4a3c860c4f42 58037982f4971fb7 e6960820b59dd454 9079f99fc8157f15 |
| 3024x1964 | zoom | 50000 | 23d70f7ad188e481 b28c0baac04c418e b8cb6994749d42e1 b28c0baac04c418e |

This validates inputs. The previous reduced-resolution large-scene readbacks do not establish full-size GPU execution of the complete stress matrix.
