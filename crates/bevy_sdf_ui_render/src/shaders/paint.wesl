fn coverage(d: f32, spread: f32) -> f32 {
    if spread == 0.0 { return select(0.0, 1.0, d <= 0.0); }
    return clamp(0.5 - d / spread, 0.0, 1.0);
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
