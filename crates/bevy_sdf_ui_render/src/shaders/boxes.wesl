fn profile_height(t: f32, style: u32) -> f32 {
    if style==1u {return (1.0-t*t)*0.5;}
    if style==2u {return 0.63661977237*cos(1.570796327*t);}
    return 2.0/3.0-t*t+t*t*t/3.0;
}

fn corner_distance(q: vec2<f32>, r: f32, style: u32) -> f32 {
    if r==0.0 || style==0u {
        let v=q+r;
        return length(max(v,vec2(0.0)))+min(max(v.x,v.y),0.0)-r;
    }
    let p=vec2(abs(q.x-q.y),r+q.x+q.y)/r;
    if p.x-p.y>=1.0 {return max(q.x,q.y);}
    var lo=0.0;
    var hi=1.0;
    for (var i=0u;i<28u;i++){
        let delta=(hi-lo)/3.0;
        let l=lo+delta;
        let h=hi-delta;
        if distance(p,vec2(l,profile_height(l,style)))<distance(p,vec2(h,profile_height(h,style))) {
            hi=h;
        }else{lo=l;}
    }
    let t=(lo+hi)*0.5;
    let d=distance(p,vec2(t,profile_height(t,style)))*r*0.707106781;
    return select(d,-d,p.x<=1.0 && p.y<profile_height(p.x,style));
}

fn disk_hull(p:vec2<f32>, ends:vec4<f32>, radii:vec2<f32>)->f32{
    let span=ends.zw-ends.xy;
    let len=length(span);
    let dr=radii.y-radii.x;
    if len<=abs(dr){return min(distance(p,ends.xy)-radii.x,distance(p,ends.zw)-radii.y);}
    let n=span/len;
    let slope=dr/len;
    let q=p-ends.xy;
    let along=dot(q,n);
    let lateral=abs(dot(q,vec2(-n.y,n.x)));
    let t=clamp(along+slope*lateral/sqrt(1.0-slope*slope),0.0,len);
    return length(q-t*n)-radii.x-t*slope;
}
