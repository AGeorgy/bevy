fn coverage(d: f32, spread: f32) -> f32 {
    if spread == 0.0 { return select(0.0, 1.0, d <= 0.0); }
    return clamp(0.5 - d / spread, 0.0, 1.0);
}

// Soften the two boundaries independently. Moving the half-coverage
// positions would change stroke width. A narrow stroke can be translucent
// even at its center when the two ramps overlap.
fn stroke_ramps(d:f32,edges:vec2<f32>,spread:f32,open:bool,integrate:bool)->vec2<f32>{
    if edges.x==edges.y {return vec2(0.0);}
    // An open centerline has unsigned distance. Preserve its direct
    // outer ramp through zero softness. Filter taps integrate both sides
    // of the strip, including at zero softness.
    if open {
        let half_width=0.5*(edges.y-edges.x);
        let first=select(0.0,coverage(d+half_width,spread),integrate);
        return vec2(0.0,coverage(d-half_width,spread)-first);
    }
    return vec2(coverage(d-edges.x,spread),coverage(d-edges.y,spread));
}

// Integrate the area where the stroke covers the fill separately. Multiplying
// independent mask averages would introduce a seam at coincident edges.
fn coats(fill: vec4<f32>, stroke: vec4<f32>, body: f32, inner: f32, outer: f32) -> vec4<f32> {
    let band = max(outer - inner, 0.0);
    let overlap = clamp(body - inner, 0.0, band);
    let fa = fill.a * (body - overlap * stroke.a);
    let sa = stroke.a * band;
    return vec4(fill.rgb * fa + stroke.rgb * sa, fa + sa);
}
