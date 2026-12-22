fn paired_arc(x:f32,y:f32,h:f32,b:f32,r:f32)->f32{
    if b*x>h*y {return length(vec2(x-h,y-b));}
    return abs(length(vec2(x,y))-r);
}
// Exact zero on circle boundaries even when the fast length intrinsic rounds.
fn circle_delta(q:vec2<f32>,r:f32)->f32{
    let l=length(q);
    if l+r==0.0{return 0.0;}
    return (dot(q,q)-r*r)/(l+r);
}
fn curve_field(kind:u32,p:vec2<f32>,v:vec4<f32>)->f32{
    let q=abs(p);
    let a=v.x;
    let b=v.y;
    switch kind{
        case 20u:{
            let r=0.5*(b+1.0/b);
            let t=q/a;
            if t.x<=1.0 && t.y<=b+t.x*(r-b){return a*(r-distance(t,vec2(1.0,r)));}
            return a*min(distance(t,vec2(0.0,b)),distance(t,vec2(1.0,0.0)));
        }
        case 21u:{
            let y=((v.w-b)*(v.w-b)-(v.w-v.z)*(v.w-v.z)+a*a)/(2.0*a);
            let x=sqrt(max((v.w-b)*(v.w-b)-y*y,0.0));
            let t=vec2(q.x,p.y+a*0.5);
            let delta=t-vec2(-x,y);
            let u=delta.y*x+delta.x*y;
            if u>0.0 && u<a*delta.x{return length(delta)-v.w;}
            return min(circle_delta(t,b),circle_delta(t-vec2(0.0,a),v.z));
        }
        case 22u:{
            let t=vec2(q.x,0.5*a-p.y);
            if t.x+t.y>a{return distance(t,vec2(0.25,0.75)*a)-a*0.353553391;}
            let d=min(length(t-clamp((t.x+t.y)*0.5,0.0,0.5*a)),distance(t,vec2(0.0,a)));
            return select(d,-d,t.x<t.y);
        }
        case 23u:{
            let t=vec2(max(q.x,q.y),min(q.x,q.y));
            let d=t-v.xy;
            let m=max(d.x,d.y);
            if m>0.0{return length(max(d,vec2(0.0)))+v.z;}
            return v.z-length(vec2(max(b-t.x,0.0),-m));
        }
        case 24u:{return length(q-min(a,0.5*(q.x+q.y)))-b;}
        case 25u:{
            if a==0.0 {return q.y;}
            var lo=0.0;
            var hi=max(q.x,sqrt(max(p.y/a,0.0)));
            for (var i=0u;i<32u;i++){
                let x=(lo+hi)*0.5;
                if x-q.x+2.0*a*x*(a*x*x-p.y)<0.0{lo=x;}else{hi=x;}
            }
            return length(vec2(q.x-hi,p.y-a*hi*hi));
        }
        case 27u:{
            if p.y<0.0{return max(length(p)-a,p.y-b);}
            let d=q-v.xy;
            return length(max(d,vec2(0.0)))+min(max(d.x,d.y),0.0);
        }
        case 29u:{
            let t=q/a;
            var lo=0.0;
            var hi=v.z;
            for(var i=0u;i<32u;i++){
                let y=(lo+hi)*0.5;
                if 2.0*y-t.y-t.x*y/sqrt(y*y+2.0*b)<0.0{lo=y;}else{hi=y;}
            }
            return a*distance(t,vec2(sqrt(hi*hi+2.0*b),hi));
        }
        case 30u:{
            let unit=a*0.2;
            let x=q.x;
            let y=q.y-unit;
            let fold=abs(y-unit)-3.0*unit;
            let u=vec2(select(p.x,-p.x,p.y<0.0),-y);
            var d=length(u-clamp((u.x+u.y)*0.5,0.0,unit));
            d=min(d,length(vec2(x,-fold)-clamp((x-fold)*0.5,0.0,(2.0*unit))));
            d=min(d,length(vec2(min(x,abs(x-(2.0*unit))),y-clamp(y,0.0,(2.0*unit)))));
            return select(d,-d,2.0*x+fold+abs(fold+(2.0*unit))<(2.0*unit));
        }
        case 31u:{
            let h=a*sin(b);
            let base=a*cos(b);
            let x=abs(p.x-floor(p.x/(4.0*h))*(4.0*h)-2.0*h);
            return min(paired_arc(x,p.y+base,h,base,a),paired_arc(2.0*h-x,base-p.y,h,base,a));
        }
        default:{
            let t=p-v.xy;
            let d=vec2(dot(t,v.zw),dot(t,vec2(-v.w,v.z)));
            if kind==32u{return d.x;}
            return length(max(d,vec2(0.0)))+min(max(d.x,d.y),0.0);
        }
    }
}
