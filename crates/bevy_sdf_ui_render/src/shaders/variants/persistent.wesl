import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var layer: texture_2d<f32>;

// One physical texel per pixel. The destination still supplies the current
// backdrop through premultiplied source-over blending.
@fragment
fn present(in: FullscreenVertexOutput) -> @location(0) vec4<f32>{
    return textureLoad(layer,vec2<i32>(in.position.xy),0);
}
