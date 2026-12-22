fn unit_or_zero(v:vec2<f32>)->vec2<f32>{
    if all(v==vec2(0.0)){return vec2(0.0);}
    return normalize(v);
}
fn radial_field(kind:u32,p:vec2<f32>,v:vec4<f32>,extra:vec4<f32>)->f32{
    let a=v.x;
    let b=v.y;
    if kind==16u {
        let half_chord=sqrt((a-b)*(a+b));
        let chord=length(vec2(max(abs(p.x)-half_chord,0.0),p.y-b));
        var d=chord;
        if unit_or_zero(p).y*a<=b {d=min(chord,abs(length(p)-a));}
        return select(d,-d,length(p)<a && p.y<b);
    }
    if kind==17u {
        let q=vec2(abs(p.x),-p.y);
        let dir=vec2(sin(b),cos(b));
        let tangent=vec2(dir.y,-dir.x);
        let delta=q-dir*a;
        var d=length(delta-tangent*clamp(dot(tangent,delta),0.0,v.z));
        if atan2(q.x,q.y)<=b {d=min(d,abs(length(q)-a));}
        return d-v.w;
    }
    if kind==18u {
        let t=p-v.xy;
        let q=abs(vec2(dot(t,v.zw),dot(t,vec2(-v.w,v.z))));
        let h=(extra.x-extra.y)*(extra.x+extra.y)/(2.0*extra.y);
        if h*q.x>extra.x*(q.y+h){return length(q-vec2(extra.x,0.0));}
        let delta=q+vec2(0.0,h);
        let radius=h+extra.y;
        return (dot(delta,delta)-radius*radius)/(length(delta)+radius);
    }
    let c=v.zw;
    let field=max(length(p)-a,b-distance(p,c));
    let len=length(c);
    if len+b<=a {return field;}
    let n=c/len;
    let x=(a*a-b*b+len*len)/(2.0*len);
    let y=sqrt(max(a*a-x*x,0.0));
    var d=length(vec2(dot(p,n)-x,abs(dot(p,vec2(-n.y,n.x)))-y));
    if distance(unit_or_zero(p)*a,c)>=b {d=min(d,abs(length(p)-a));}
    if length(c+unit_or_zero(p-c)*b)<=a {d=min(d,abs(distance(p,c)-b));}
    return select(d,-d,field<0.0);
}
