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

// The unsigned distance has a cusp on the contour itself. Use the
// segment normal or arc radius there, and the direction to the closest
// endpoint when the orthogonal projection falls outside the span.
fn span_normal(p:vec2<f32>,data:vec4<f32>,sweep:f32)->vec2<f32>{
    let q=p-data.xy;
    if sweep<0.0 {
        let v=data.zw-data.xy;
        let t=dot(q,v);
        if t<0.0 {return normalize(q);}
        if t>dot(v,v){return normalize(p-data.zw);}
        if all(v==vec2(0.0)){return vec2(1.0,0.0);}
        return normalize(vec2(-v.y,v.x));
    }
    let a=vec2(cos(data.w),sin(data.w));
    if all(q==vec2(0.0)){return a;}
    let theta=atan2(q.y,q.x)-data.w;
    let tau=6.28318530718;
    if theta-tau*floor(theta/tau)<=sweep {return normalize(q);}
    let b=vec2(cos(data.w+sweep),sin(data.w+sweep));
    let da=q-data.z*a;
    let db=q-data.z*b;
    let delta=select(db,da,dot(da,da)<=dot(db,db));
    if all(delta==vec2(0.0)){return normalize(q);}
    return normalize(delta);
}

// A square can contain a closed contour even if all four corners agree.
// x is the minimum distance to the square, y bounds field variation.
fn interval_bounds(cell:vec3<f32>, variation:f32)->vec2<f32>{
    return vec2(length(max(abs(cell.xy)-cell.z,vec2(0.0))),
        variation*(1.414214*cell.z+0.0001));
}

// Closest point on a finite exposed span for the probe's witness ray.
fn span_point(p:vec2<f32>,data:vec4<f32>,sweep:f32)->vec2<f32>{
    let q=p-data.xy;
    if sweep<0.0 {
        let v=data.zw-data.xy;
        if all(v==vec2(0.0)){return data.xy;}
        return data.xy+v*clamp(dot(q,v)/dot(v,v),0.0,1.0);
    }
    let a=data.z*vec2(cos(data.w),sin(data.w));
    if all(q==vec2(0.0)){return data.xy+a;}
    let theta=atan2(q.y,q.x)-data.w;
    let tau=6.28318530718;
    if theta-tau*floor(theta/tau)<=sweep{return data.xy+data.z*normalize(q);}
    let b=data.z*vec2(cos(data.w+sweep),sin(data.w+sweep));
    return data.xy+select(b,a,distance(q,a)<=distance(q,b));
}
