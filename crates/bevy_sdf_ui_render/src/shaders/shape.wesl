import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import package::shaders::paint::over;

struct Record {
    x: vec4<f32>,
    y: vec4<f32>,
    bounds: vec4<f32>,
    color: vec4<f32>,
    info: vec4<u32>,
}

@group(0) @binding(0) var<storage, read> scene: array<Record>;

fn local_point(item: Record, pixel: vec2<f32>) -> vec2<f32> {
    let p = vec3(pixel, 1.0);
    return vec2(dot(item.x.xyz, p), dot(item.y.xyz, p));
}

@fragment
fn fs_main(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    var result = vec4(0.0);
    var index = 0u;
    while index < arrayLength(&scene) {
        let leaf = scene[index];
        let p = local_point(leaf, in.position.xy);
        let q = abs(p) - leaf.bounds.xy;
        let box_distance = length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0);
        let d = select(box_distance, length(p) - leaf.bounds.x, leaf.info.x == 0u);
        var coverage = clamp(0.5 - d / max(fwidth(d), 0.000001), 0.0, 1.0);
        if any(leaf.bounds.xy <= vec2(0.0)) { coverage = 0.0; }
        index += 1u;
        for (var j = 0u; j < leaf.info.y; j += 1u) {
            let clip = scene[index];
            let c = local_point(clip, in.position.xy);
            if any(c < clip.bounds.xy) || any(c > clip.bounds.zw) { coverage = 0.0; }
            index += 1u;
        }
        result = over(result, leaf.color, coverage);
    }
    return result;
}
