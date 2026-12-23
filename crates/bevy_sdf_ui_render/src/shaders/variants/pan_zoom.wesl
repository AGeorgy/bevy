import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var<uniform> mapping: vec4<f32>;

// Exposed strips and all uncertain AA neighborhoods are overwritten by
// exact scissored SDF draws before this layer is presented.
@fragment
fn reproject(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let pos=in.position.xy*mapping.z+mapping.xy-vec2(0.5);
    let at=vec2<i32>(floor(pos));
    let f=fract(pos);
    let a=textureLoad(source,at,0);
    if all(f==vec2(0.0)) {return a;}
    let b=textureLoad(source,at+vec2<i32>(1,0),0);
    let c=textureLoad(source,at+vec2<i32>(0,1),0);
    let d=textureLoad(source,at+vec2<i32>(1,1),0);
    return mix(mix(a,b,f.x),mix(c,d,f.x),f.y);
}
