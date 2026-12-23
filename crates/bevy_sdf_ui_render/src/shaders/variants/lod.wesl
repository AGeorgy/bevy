import package::shaders::paint::coverage;

// Flat, single-coat silhouettes with a proven similarity transform.
fn silhouette(distance:f32,scale:f32,aa:f32)->f32{
    return coverage(distance,(1.0/scale)*aa);
}

// Preserve source-over ordering at partially covered edges, even when two
// coincident shapes have different colors and opacity.
fn over_sample(back:vec4<f32>,fill:vec4<f32>,opacity:f32,amount:f32)->vec4<f32>{
    let a=fill.a*amount;
    let paint=vec4(fill.rgb*a,a)*opacity;
    return paint+back*(1.0-paint.a);
}
