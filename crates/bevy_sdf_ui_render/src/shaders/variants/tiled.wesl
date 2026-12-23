import package::shaders::variants::lists::{list_range,list_seek};

// A tile stores global addresses. Restrict its range to this ordered draw.
fn draw_range(pixel:vec2<f32>,base:u32,length:u32)->vec2<u32>{
    let offsets=list_range(pixel);
    var first=offsets.x;
    if base!=0u {first=list_seek(first,offsets.y,base);}
    return vec2(first,list_seek(first,offsets.y,base+length));
}

// Neighbor coordinates of the physical 2x2 derivative quad. Adjacent pixels
// may execute different programs, so never differentiate a divergent result.
fn quad_step(pixel:vec2<f32>)->vec2<f32>{
    return vec2(1.0)-2.0*vec2<f32>(vec2<u32>(pixel)&vec2(1u));
}
