// Nearest distance to a retained span, including its limiting endpoints.
fn span_distance(p: vec2<f32>, data: vec4<f32>, sweep: f32) -> f32 {
    let q=p-data.xy;
    if sweep<0.0 {
        let v=data.zw-data.xy;
        if all(v==vec2(0.0)) {return length(q);}
        return length(q-v*clamp(dot(q,v)/dot(v,v),0.0,1.0));
    }
    if all(q==vec2(0.0)) {return data.z;}
    let theta=atan2(q.y,q.x)-data.w;
    let tau=6.28318530718;
    if theta-tau*floor(theta/tau)<=sweep {return abs(length(q)-data.z);}
    let a=data.z*vec2(cos(data.w),sin(data.w));
    let b=data.z*vec2(cos(data.w+sweep),sin(data.w+sweep));
    return min(length(q-a),length(q-b));
}

// A square can contain a closed contour even if all four corners agree.
// x is the minimum distance to the square, y bounds field variation.
fn interval_bounds(cell:vec3<f32>, variation:f32)->vec2<f32>{
    return vec2(length(max(abs(cell.xy)-cell.z,vec2(0.0))),
        variation*(1.414214*cell.z+0.0001));
}
