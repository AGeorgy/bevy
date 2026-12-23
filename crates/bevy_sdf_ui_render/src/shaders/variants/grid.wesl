import package::shaders::gradients::styles;

// The header holds the physical viewport origin, column count and table
// offset. The table begins with tile size and vec4 stride, then row-major masks.
fn tile_index(pixel:vec2<f32>)->u32 {
    let header=styles[0];
    let base=u32(header.w);
    let params=styles[base];
    let cell=vec2<u32>(max(pixel-header.xy,vec2(0.0))/params.x);
    return cell.y*u32(header.z)+cell.x;
}

fn tile_row(pixel:vec2<f32>)->u32 {
    let base=u32(styles[0].w);
    return base+1u+tile_index(pixel)*u32(styles[base].y);
}

fn tile_contains(row:u32,entry:u32)->bool {
    let bits=styles[row+entry/64u];
    let lane=u32(bits[(entry/16u)%4u]);
    return (lane & (1u<<(entry%16u)))!=0u;
}
