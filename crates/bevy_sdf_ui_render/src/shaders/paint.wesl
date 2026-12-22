fn over(destination: vec4<f32>, color: vec4<f32>, coverage: f32) -> vec4<f32> {
    let alpha = color.a * coverage;
    return vec4(color.rgb * alpha, alpha) + destination * (1.0 - alpha);
}
