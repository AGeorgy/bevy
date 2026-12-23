import package::shaders::gradients::styles;

// Reconstruct the nearest regular center, clamped to the finite array.
// Clamp the floating cell before conversion so negative coordinates and
// very distant samples cannot wrap to an unrelated cell.
fn folded_point(p:vec2<f32>,data:vec4<f32>,copies:vec2<u32>)->vec2<f32>{
    let first=copies.x+select(0u,2u,data.w==2.0);
    let origin=-vec2(styles[first].z,styles[first+1u].z);
    let count=copies.y-select(0u,1u,data.w>1.0);
    let last=vec2(data.z,f32(count/u32(data.z)))-1.0;
    // Subtracting a far origin can round a sample across a half-cell
    // boundary. Compare the residuals at the two bracketing centers
    // independently on each axis. Ties keep the earlier cell.
    let lo=clamp(floor((p-origin)/data.xy),vec2(0.0),last);
    let hi=min(lo+1.0,last);
    let a=p-(origin+lo*data.xy);
    let b=p-(origin+hi*data.xy);
    return select(b,a,abs(a)<=abs(b));
}
