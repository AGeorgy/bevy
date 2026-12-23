// The CPU adds a derivative guard and sends physical target coordinates.
// Keep edge equality and uncertain comparisons inside the evaluation path.
fn outside_support(pixel:vec2<f32>, extent:vec4<f32>)->bool {
    return any(pixel < extent.xy) || any(pixel > extent.zw);
}
