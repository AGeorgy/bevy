# Parameter catalogue — alignment CHK003

This planning contract implements [FR-004 and the recorded settings decision CHK004](../spec.md#functional-requirements). [Q and U references](../coverage.md) identify shape and source examples. Defaults below are proposed authoring and reset values. The timed scenes supply their own explicit values. Equivalent parameterizations can share one type.

## Common domains

- All continuous inputs are finite. Distances use shape-local logical pixels unless labeled otherwise. R means any finite signed number, L means nonnegative, P means strictly positive, F means [0,1], N means integer ≥1. Point pairs are in R². Widths, heights and lengths are full spans. Explicit ranges override these conventions. No implicit polygon, nesting or primitive-count cap.
- Default center at the computed node center. Local +x points right and +y down. Rotation starts at zero along +x, positive clockwise, in radians. A turn is 2π. Orientations are R modulo a turn. Sweeps range from 0 to a full turn, never wrap the upper endpoint to zero. Stock gradient angles follow stock conventions.
- Local geometry precedes inherited layout transforms. Reuse stock layout, scroll, pivot, clip and fixed-root units and defaults. Shape-local offset (0,0), rotation 0 and scale (1,1) inherit identity behavior. Zero extent of a closed figure means empty geometry unless a specific limit is given. Reflecting a shape preserves its inside. No inverse or direction is assumed at a singularity.
- Reject invalid initial values or edits before insertion or replacement, including nonfinite inputs and violations involving multiple properties. Validate a coupled edit as one change. Preserve the last valid state on rejection. Report unsupported device limits separately. A legal extreme must not be silently clamped to an editor range. For a singular transform with no area follow inherited clipping and omit collapsed area. Preserve explicitly defined open-path point limits in local geometry.
- Showcase each row at its defaults, every legal finite endpoint and the stated coupled limits. For unbounded ranges provide direct manipulation with scalable increments, including both signs where legal. For open endpoints include a nearby valid value. Exercise discrete choices independently. Use icon-only controls, handles and reset for all settings, including nested groups. The diagnostic display may distinguish undefined direction with a neutral marker.

## Primitives

Unless stated otherwise spans, radii, lengths, rise and thickness are L. Endpoints A and B default to (−40,0) and (40,0). Open paths use the stroke settings below. PLAN-01 adds geometric radius 0 L independent of stroke. At zero they are centerlines with no Boolean area. Positive radius forms a rounded band around the traced path, including clipped dash intervals and curve endpoints. Paint settings never change its cutting extent. Closed shapes may disable either coat. Unbounded figures are restricted to the active view and inherited clips for inspection.

| ID | Shape and default parameters | Domain, dependency or limit |
|---|---|---|
| Q01 | Circle radius 50 | Zero is empty even with stroke. |
| Q02 | Rounded box 120 × 80, radii 8, 16, 24, 32 clockwise from top left | Each radius ≥0. Sums of adjacent tangent setbacks cannot exceed the side they share. See profiles below. |
| Q03 | Chamfer box 120 × 80, cut 12 | Cut ≤ half shorter side. Zero gives Q04. |
| Q04 | Box 120 × 80 | Sharp corners. |
| Q05 | Oriented box A, B, thickness 20 | A and B are end-edge midpoints. Coincident endpoints are empty. |
| Q06 | Segment A, B | Coincident ends give a stroke-width dot. |
| Q07 | Rhombus diagonals 100, 60 | Horizontal and vertical spans vary independently. |
| Q08 | Isosceles trapezoid top 60, base 100, height 70 | Either width may individually vanish for a triangle. Both zero or height zero is empty. |
| Q09 | Parallelogram width 90, height 60, top offset 20 | Offset R relative to bottom. Zero offset is rectangular. |
| Q10 | Equilateral triangle side 90 | Common side for all edges. |
| Q11 | Isosceles triangle base 80, height 100 | Point toward −y at rest. |
| Q12 | Triangle (−40,30), (10,−45), (50,20) | Either winding. Collinear vertices give empty area. |
| Q13 | Uneven capsule A, B, end radii 20 and 10 | Convex hull of disks. For center distance ≤ absolute radius difference, the larger disk contains the other. Equal radii give a capsule. |
| Q14 | Regular pentagon circumradius 50 | Five sides. |
| Q15 | Regular hexagon circumradius 50 | Six sides. Apothem = circumradius × cos(π/6). Author either measure, derive the other. |
| Q16 | Regular octagon circumradius 50 | Eight sides. |
| Q17 | Hexagram circumradius 50 | Six tips, default inner radius 50/√3 scaled with outer radius. |
| Q18 | Pentagram circumradius 50 | Five tips, default inner ratio (3−√5)/2. |
| Q19 | Regular star tips 5, outer radius 50, inner radius 25 | Integer tips ≥3, 0 ≤ inner ≤ outer. Alternate radii every π/tips. Inner zero collapses the filled area. |
| Q20 | Pie radius 50, start 0, sweep π/2 | Empty at zero sweep, disk at a full turn. |
| Q21 | Cut disk radius 50, chord y = 10 | Signed y in [−radius,radius]. Retain local y ≤ chord y. Extremes give empty or full disk. |
| Q22 | Arc centerline radius 45, start 0, sweep π, round band width 10 | Round end caps. Zero sweep reduces to a disk of half the band width. Width zero gives no band. |
| Q23 | Ring outer radius 50, thickness 10, start 0, sweep 2π | Thickness ≤ radius. Radial cuts at open ends. Thickness equal to radius yields a sector. Zero sweep or thickness is empty. |
| Q24 | Horseshoe centerline radius 36, sweep π, straight leg length 25, band width 10 | Sweep in (0,2π]. Extend tangents at each end. At full turn omit legs. |
| Q25 | Vesica width 100, height 60 | Minor span ≤ major span. Equal dimensions give a disk. |
| Q26 | Oriented vesica tips A, B, thickness 40 | Full thickness ≤ distance between tips. Coincident tips require zero thickness. |
| Q27 | Moon outer radius 50, cutter radius 45, cutter offset (24,0) | Offset R². Disjoint cutter preserves disk, complete containment by cutter gives empty. |
| Q28 | Circle cross nominal half-span 50, concavity 0.6 | U1 normalized curve h in (0,1], scaled by half-span. |
| Q29 | Egg cap separation 60, top and bottom radii 16 and 30, bulge 0.8 | Separation P, radii L, absolute radius difference < separation, bulge in (0,1]. U1 side-circle radius = (separation + both radii)/(2 × bulge). At bulge 1 use the limiting tangent construction. |
| Q30 | Heart nominal scale 80 | Scale the U1 unit contour uniformly. |
| Q31 | Cross arm span 100, thickness 28, inward offset 0 | Thickness ≤ span, inward offset L up to half thickness. Offset zero gives sharp orthogonal arms. Label U1’s interior bound. |
| Q32 | Rounded X diagonal endpoint square side 60, end radius 10 | Zero side gives a disk. |
| Q33 | Polygon vertices (−40,−30), (40,−30), (10,0), (40,30), (−40,30) | At least three vertices, either winding, implicit closure. Ignore zero-length edges. Use even–odd interior for crossings. No covered area means empty. |
| Q34 | Ellipse radii (50,30) | Equal positive radii give Q01. Either zero gives empty area. |
| Q35 | Parabola y = c x², c = 0.02 per logical pixel | c in R. c = 0 gives the entire horizontal line. Open path. |
| Q36 | Parabola segment width 100, height 40 | Vertex at origin, endpoints (±width/2,height). Zero height is a horizontal segment. Width zero traces the segment from origin to (0,height). |
| Q37 | Quadratic Bézier A, control (0,−60), B | Arbitrary points. Retain the traced interval at a reversal. All equal gives a dot when stroked. |
| Q38 | Blobby cross nominal scale 50, bulge 0.5 | U1 normalized height parameter in (0,1], scaled uniformly. |
| Q39 | Tunnel width 80, straight wall height 40 | Arch radius half width. Zero wall height gives a semicircle. |
| Q40 | Stairs 5 steps, run 16, rise 12 | Count N. Total width and height are count times run and rise. |
| Q41 | Quadratic circle nominal scale 50 | Scale U1 unit contour uniformly. |
| Q42 | Hyperbola nominal scale 50, normalized product 0.25, half extent 1 | Product P, extent L in U1 normalized coordinates. Zero extent collapses the open curve to a point. |
| Q43 | Cool S nominal scale 100 | Scale U1 unit contour uniformly. |
| Q44 | Circle wave radius 22, half aperture π/3 | Radius P, aperture in (0,π/2]. Repeat paired arcs along x. |

## Other geometry and diagnostics

| Kind | Inputs, defaults and valid limits |
|---|---|
| Capsule | A, B and shared radius 12. Q13 with equal radii. |
| Dashed segment | A, B, dash 12 P, gap 6 L, phase 0 R modulo period, phase speed 0 R in logical pixels/s. Clip centerline intervals before adding round caps. At phase zero the first dash begins at A. Positive phase advances toward B. Zero gap is continuous. |
| Quad | Q33 with exactly four points. Reset to the corners of Q04. |
| Polyline | Vertices A, (0,−40), B. At least two. Round joins and caps. Stroke once across crossings. Hollow mode uses a shell around the thick path. |
| Half-plane and corner | Origin (0,0), outward normal angle 0. Interior has nonpositive projection. A corner intersects this with a second half-plane rotated by π/2. |
| Semicircular band | Q23 with sweep π, same other settings. |
| Cubic bounds example | A, (−20,−60), (20,60), B. Editable points. Show curve and endpoint plus interior extrema in both axes. |
| Field | Default Euclidean. Interior quality defaults to exact, with an explicit approximate option for hard compounds. Fixed-width strokes stay exact. Screen-axis maximum distance for U3 shapes. Inspection choices are finished paint (default), signed or unsigned distance as applicable, gradient direction, gradient magnitude, geometric bounds, painted bounds and nearest-distance probe at the pointer or touch position. Contour band period 10 P, phase 0 R. |
| Corner profile | Circular default, parabola, cosine or cubic. Natural setback by default. In normalized comparison mode divide requested diagonal offset in U6 units by √2−1, 1/2, 2/π or 2/3 respectively, then validate actual adjacent setbacks. |

## Combination and modification

Each modifier starts absent. Listed values are defaults when explicitly added. Apply in authored order. Use the [paint and operand rules](../spec.md#functional-requirements) including retained paint coordinates, first-wins ties and final-boundary strokes.

| Family | Settings and defaults | Coupling and limits |
|---|---|---|
| Ordinary node or explicit composition | Ordered layers, opacity 1 F, no paint override | Ordinary children keep appearance. Explicit Boolean defaults to hard union. Also intersection, subtraction and XOR. Subtraction takes the last operand as base and applies preceding operands in hierarchy order. Layout-only nodes contribute no operand. Repeated references count individually. Other operations fold from the left. Zero children give empty, one preserves geometry. |
| Smooth composition | Off by default. When enabled use quadratic with k = 2 L, equivalent to cutoff width 8. Mix fills on for smooth unions and corresponding XOR joins. | Also cubic, quartic, exponential, root, sigmoid, circular, circular approximation and circular geometric. Zero means hard. k is equal-field lowering except for circular geometric, where it is diagonal contour extent and radius is k/(1−1/√2). Use [blend references](blending.md), including operator-specific support. |
| Decorative joins | Round or chamfer radius 8 L, columns or stairs with span 16 L and count 4, soft union radius 8 L | Union, intersection or subtraction where U15 provides the style. Column count integer ≥2, stairs N. Zero span or radius gives hard operation. |
| Detail | Pipe radius 4 P, engrave width 4 P, groove or tongue half-width 4 P and depth 3 P. Frame defaults to an outline with four columns of span 16 and engraving width 4. | Explicit combination of the selected pair of fields. Omit a detail to remove it. Compare perpendicular and oblique intersections. |
| Range changes | Offset 4 R (positive expands), onion half-thickness 3 L, repeated bands spacing 12 P, half-thickness 2 L, phase 0 R modulo spacing | Shell at zero thickness has no filled area. Repeated half-thickness ≤ spacing/2. |
| Repetition | Grid pitch (100,100) P², origin (0,0), unrestricted by default. Optional inclusive integer index ranges per axis, default −2 through 2 if bounded. | Also one-axis, one-sided from index 0, mirrored alternation, folded grid and perimeter of a rectangular array (default 7 × 4, counts N, pitch as above). Start index ≤ end. Do not duplicate corners or single rows. |
| Polar and mirrors | Polar copies 8 N, start 0, pivot (0,0), optional alternate reflection off. Reflection axis angle 0 through origin. Octant folding uses 45°. | Individual rotation and fixed 45° rotation share the common angle units. One polar copy is identity at start 0. |
| Cell variation | Local offsets (0,0), scale 1 P and rotation 0 per cell, optionally varied by cell index | Default identical copies. Explicit variation records apply to specified integer indices, with unchanged copies elsewhere. Include larger neighbors beyond adjacent cells. |
| Deformation | Bend 0 R radians per local pixel along x, twist 0 R radians per local pixel of radius about (0,0), wave amplitude 0 R along y, wavelength 40 P along x, phase 0 radians | Zero strengths restore original geometry. A signed field displacement has amplitude 0 R and a normalized mask F (neutral 0.5). Coordinate displacement uses a pair of amplitudes (0,0) in R² and a two-channel normalized mask. Mask defaults to constant neutral. Distortion may produce approximate fields. |

## Paint and effects

Colors below are straight linear RGBA tuples, RGB in [0,1] and alpha F, interpreted through stock color conversions. Light intensity can exceed 1. Multiply color alpha by the corresponding coat opacity. Evaluate each paint before linear-light premultiplied mixing. Copy the completed layer or group through its clip and group opacity once.

| Family | Settings and defaults | Coupling and limits |
|---|---|---|
| Coats | Closed fill on, white (1,1,1,1), opacity 1 F. Stroke off, black (0,0,0,1), opacity 1 F, width 2 L centered. Open paths default to stroke only with white stroke. | Both may be disabled. A compound inherits fills and has no stroke unless explicitly painted. Support inner, centered and outer stroke placement for closed contours. Default scaling with geometry or fixed width in render pixels. Zero width disappears. |
| Antialiasing | Edge spread 1 L in render pixels | Zero gives a hard threshold. Positive linear spread covers 50% at the edge. Preserve physical width through zoom. |
| Gradient paint | Solid default. Linear angle 0, radial center 50% × 50% and closest corner (PLAN-02), conic center 50% × 50% and start 0. Gradient reset stops opaque black to white over the complete range. | Use [stock stops and interpolation](../../../crates/bevy_ui/src/gradients.rs). Center components may extend outside the box. Angles in radians. Other radial extents are closest or farthest side, farthest corner, explicit circle radius 50 P, ellipse radii (50,30) P². |
| Stops | Ordered colors, auto or explicit positions, hint 0.5 F between neighbors. Default interpolation follows the corresponding stock gradient. | Nonempty list, one stop is constant. Positions are signed local lengths or percentages, conic positions signed radians, auto positions use stock distribution. Retain coincident stop order. Include all stock color spaces and hue paths. Field ramps use the same stops on signed distance (default 0 to 10), repeated bands use the diagnostic period. Direction colors map a turn to a conic ramp. |
| Surface effects | Off until enabled. Glow, bloom and blur radius 8 L, glow and bloom white, intensity 1 L. Soft drop shadow black at opacity 0.5 F, offset (4,4), softness 8 L. | Zero softness gives a sharp shadow, zero blur restores source. Mask-driven color and opacity modulation default to white and 1 F. Mask strength 0 F. Mask-driven softness 0 L and offsets as above. |
| Lens | Pointer or touch center, initial (0,0), radius 40 P, edge feather 12 L, additional softness 6 L | Zero softness restores edge. Stroke width and backdrop unaltered. |
| Lights | No lights by default. Ambient white intensity 1 L. Point at (0,−60) or shape source (default disk radius 10), opaque white intensity 1 L, range 100 P. Squared falloff by default. | Also linear and inverse. For distance d ≥0 and range r use max(1−d/r,0) to power 1 or 2, or r/(r+d) for finite-at-origin inverse. Use distance zero inside area source. Additive default or channel maximum, multiply resulting illumination with paint. Direct, accumulated and grouped comparison modes (group count N, default 1). Fog and background falloff use the same profiles. |
| Shadows and ambient occlusion | Cast shadows off. Soft light radius 8 L, zero selects hard visibility. Occlusion off, influence radius 32 P, strength 0.4 F. | Include blockers anywhere between source and receiver. Apply effects once to completed Boolean geometry. Preserve inverse-falloff tails and effect extent. |
| Diagnostic grid and motion | Grid spacing (16,16) P², width 1 L, phase (0,0), white at 0.2 opacity. Motion off, period 10 seconds P, phase 0 radians, amplitude (10,0) R² for animated points or light positions. | Grid width at most the shorter spacing. Animate a selected position or control point with sinusoidal displacement. Performance sequences override these visual defaults. |

## References and limits of authority

Geometric families follow [Quilez’s 2D functions](https://iquilezles.org/articles/distfunctions2d/), [gradients](https://iquilezles.org/articles/distgradfunctions2d/), [repetition](https://iquilezles.org/articles/sdfrepetition/) and [corners](https://iquilezles.org/articles/roundedboxes/). U10–U18 and the [research assessment](../../../.specify/assessments/bevy-sdf-ui/research.md) supply the remaining behavior. Numeric presets, coordinate conventions and validation choices are local planning decisions. Do not infer universal source-author defaults or device capacities from them.

### Compact placement edits

For regular layouts, an override has a unique integer key. Moving or scaling it replaces the authored cell, including its previous footprint. The shared shape still supplies its geometry. A restored cell resumes the underlying transform and mirror parity. Check both orientations of the U5 case, then shrink the oversized endpoint and verify the ordinary cell is absent until restored. For a finite row the first and last cells remain selectable beyond the ends. For an infinite domain, compare at negative coordinates and far from the origin. See [compact repetition](optimization.md#compact-domain-repetition).
