import package::shaders::gradients::styles;

fn maximum(v:vec2<f32>)->f32{return max(abs(v.x),abs(v.y));}

// For each curve consider its endpoints, coordinate extrema and intersections
// with both diagonals through the query point, all in physical target axes.
fn maximum_distance(offset:u32,p:vec2<f32>)->f32{
    let count=bitcast<u32>(styles[offset].z);
    var nearest=1e30;
    for(var i=0u;i<count;i++){
        let base=offset+5u+3u*i;
        let h=styles[base];
        let k=styles[base+1u];
        let origin=h.xy-p;
        let u=k.xy;
        let v=styles[base+2u].xy;
        if h.z==0.0 {
            let axis=u-h.xy;
            nearest=min(nearest,min(maximum(origin),maximum(u-p)));
            for(var j=0u;j<2u;j++){
                let n=vec2(1.0,select(1.0,-1.0,j==1u));
                if dot(n,axis)!=0.0 {
                    let t=clamp(-dot(n,origin)/dot(n,axis),0.0,1.0);
                    nearest=min(nearest,maximum(origin+t*axis));
                }
            }
        }else if h.z==1.0{
            let tau=6.28318530718;
            for(var j=0u;j<5u;j++){
                var mid=h.w;
                var delta=0.0;
                if j==0u {mid+=0.5*k.z;delta=0.5*k.z;}
                else if j<3u {
                    mid=atan2(v[j-1u],u[j-1u]);
                    mid+=0.25*tau;
                    delta=0.25*tau;
                }else{
                    let n=vec2(1.0,select(1.0,-1.0,j==4u));
                    let w=vec2(dot(n,u),dot(n,v));
                    let ratio=-dot(origin,n)/length(w);
                    if abs(ratio)>1.0 {continue;}
                    mid=atan2(w.y,w.x);
                    delta=acos(ratio);
                }
                for(var side=0u;side<2u;side++){
                    let t=mid+select(delta,-delta,side==0u);
                    if j==0u || fract((t-h.w)/tau)*tau<=k.z {
                        nearest=min(nearest,maximum(origin+u*cos(t)+v*sin(t)));
                    }
                }
            }
        }else{
            if h.z==2.0 {nearest=min(nearest,min(maximum(origin),maximum(origin+u+v)));}
            for(var j=0u;j<4u;j++){
                var mid=0.0;
                var delta=0.0;
                if j<2u {
                    if v[j]==0.0 {continue;}
                    mid=-u[j]/(2.0*v[j]);
                }else{
                    let n=vec2(1.0,select(1.0,-1.0,j==3u));
                    let a=dot(v,n);
                    let b=dot(u,n);
                    let c=dot(origin,n);
                    if a==0.0 {
                        if b==0.0 {continue;}
                        mid=-c/b;
                    }else{
                        let disc=b*b-4.0*a*c;
                        if disc<0.0 {continue;}
                        mid=-b/(2.0*a);
                        delta=sqrt(disc)/(2.0*a);
                    }
                }
                for(var side=0u;side<2u;side++){
                    let t=mid+select(delta,-delta,side==0u);
                    if h.z==3.0 || (t>=0.0 && t<=1.0){
                        nearest=min(nearest,maximum(origin+t*(u+t*v)));
                    }
                }
            }
        }
    }
    return nearest;
}

fn rectangle_edge(bounds:vec4<f32>,p:vec2<f32>)->bool{
    let q=max(bounds.xy-p,p-bounds.zw);
    return abs(max(q.x,q.y))<=0.75;
}

fn inspect_field(mode:u32,offset:u32,p:vec2<f32>,d:f32,n:vec2<f32>,paint:vec4<f32>)->vec4<f32>{
    let undefined=vec4(1.0,0.0,1.0,1.0);
    if mode==6u{
        if styles[offset].w==0.0 {return undefined;}
        if rectangle_edge(styles[offset+1u],p){return vec4(0.1,1.0,0.6,1.0);}
        if rectangle_edge(styles[offset+2u],p){return vec4(1.0,0.55,0.1,1.0);}
        return paint;
    }
    if mode==3u || mode==4u{
        if length(n)<0.0001{return undefined;}
        if mode==4u{return vec4(vec3(length(n)),1.0);}
        return vec4(0.5+0.5*normalize(n),0.5,1.0);
    }
    if mode==7u || mode==2u {
        let probe=styles[offset+3u];
        let target_point=styles[offset+4u];
        if probe.z>0.0 {
            let v=p-probe.xy;
            let ray=target_point.xy-probe.xy;
            if target_point.z>0.0{
                let t=clamp(dot(v,ray)/max(dot(ray,ray),0.000001),0.0,1.0);
                if length(v-ray*t)<1.0 || length(v-ray)<3.0 {
                    return select(vec4(1.0),vec4(0.25,1.0,0.65,1.0),target_point.z==2.0);
                }
            }else if length(v)<4.0{return select(undefined,vec4(1.0,0.7,0.0,1.0),target_point.z<0.0);}
        }
    }
    if mode==5u || mode==7u{
        let t=abs(fract(d/10.0+0.5)-0.5);
        let tint=select(vec3(0.12,0.48,0.86),vec3(0.95,0.32,0.14),d<0.0);
        return vec4(mix(vec3(1.0),tint,smoothstep(0.01,0.09,t)),1.0);
    }
    var value=d;
    if mode==2u{
        if bitcast<u32>(styles[offset].z)==0u{return undefined;}
        value=select(1.0,-1.0,d<0.0)*maximum_distance(offset,p);
    }
    return vec4(vec3(clamp(0.5+value/32.0,0.0,1.0)),1.0);
}

// A hard compound query returns signed local distance, quality and a
// screen-space witness. Only verified distances get the exact display.
fn show_projection(mode:u32,raw:bool,query:vec4<f32>,p:vec2<f32>,probe:vec4<f32>)->vec4<f32>{
    if query.y==2.0 {return vec4(0.5,0.0,1.0,1.0);}
    if query.y==3.0 {return vec4(1.0,0.7,0.0,1.0);}
    if raw {
        // Verification-only RGBA8 output. Keep the high 24 bits of the
        // float, independent of the display ramp and alpha blending.
        let bits=bitcast<u32>(query.x);
        return vec4(vec3<f32>(vec3(bits>>8u,bits>>16u,bits>>24u)&vec3(255u))/255.0,1.0);
    }
    let value=clamp(0.5+query.x/32.0,0.0,1.0);
    if query.y==1.0{return vec4(0.0,value,1.0,1.0);}
    if mode==7u && probe.z>0.0 {
        let v=p-probe.xy;
        let ray=query.zw-probe.xy;
        let t=clamp(dot(v,ray)/max(dot(ray,ray),0.000001),0.0,1.0);
        if length(v-ray*t)<1.0 || length(v-ray)<3.0 {return vec4(0.25,1.0,0.65,1.0);}
    }
    return vec4(vec3(value),1.0);
}

fn unit(v:vec2<f32>)->vec2<f32>{
    if all(v==vec2(0.0)){return vec2(0.0);}
    return normalize(v);
}

// Keep the displacement to the nearest point and detect competing minima.
// A shared endpoint reported by two spans is still a single nearest point.
fn nearer(best:vec4<f32>,v:vec2<f32>,edge:vec2<f32>)->vec4<f32>{
    let r=length(v);
    let eps=0.000002*max(1.0,r);
    let n=select(unit(v),edge,r==0.0);
    if r<best.x-eps {return vec4(r,n,0.0);}
    if abs(r-best.x)<=eps && distance(n,best.yz)>0.0001 {return vec4(best.xyz,1.0);}
    return best;
}

fn trace_gradient(offset:u32,p:vec2<f32>,d:f32)->vec2<f32>{
    var best=vec4(1e30,0.0,0.0,0.0);
    let tau=6.28318530718;
    let count=bitcast<u32>(styles[offset].z);
    for(var i=0u;i<count;i++){
        let base=offset+5u+3u*i;
        let h=styles[base];
        let k=styles[base+1u];
        let q=p-h.xy;
        if h.z==0.0 {
            let axis=k.xy-h.xy;
            if all(axis==vec2(0.0)){continue;}
            let delta=q-axis*clamp(dot(q,axis)/dot(axis,axis),0.0,1.0);
            best=nearer(best,delta,unit(vec2(axis.y,-axis.x)));
        }else if h.z==1.0 {
            let r=k.x;
            let a=vec2(cos(h.w),sin(h.w));
            let b=vec2(cos(h.w+k.z),sin(h.w+k.z));
            best=nearer(best,q-r*a,a);
            best=nearer(best,q-r*b,b);
            if any(q!=vec2(0.0)){
                let angle=atan2(q.y,q.x)-h.w;
                if angle-tau*floor(angle/tau)<=k.z {
                    let n=normalize(q);
                    best=nearer(best,(length(q)-r)*n,n);
                }
            }else if r<=best.x {best=vec4(r,0.0,0.0,1.0);}
        }
    }
    if best.w!=0.0{return vec2(0.0);}
    return select(best.yz,-best.yz,d<0.0);
}

fn ellipse_gradient(p:vec2<f32>,r:vec2<f32>)->vec2<f32>{
    let flip=r.y>r.x;
    let q=select(abs(p),abs(p.yx),flip);
    let axes=select(r,r.yx,flip);
    let gap=(axes.x-axes.y)*(axes.x+axes.y);
    if gap==0.0{return unit(p);}
    let n=q*axes;
    var g=vec2(1.0,0.0);
    if q.y==0.0 {
        if n.x<gap{return vec2(0.0);}
    }else{
        var lo=n.y;
        var hi=length(n);
        for(var i=0u;i<32u;i++){
            let t=0.5*(lo+hi);
            let u=n/vec2(t+gap,t);
            if dot(u,u)>1.0 {lo=t;}else{hi=t;}
        }
        g=unit(q/vec2(hi+gap,hi));
    }
    return select(g,g.yx,flip)*sign(p);
}

fn cross_gradient(p:vec2<f32>,r:vec2<f32>)->vec2<f32>{
    let flip=abs(p.y)>abs(p.x);
    let q=select(abs(p),abs(p.yx),flip);
    let z=q-r;
    let m=max(z.x,z.y);
    if z.x==z.y || q.x==q.y{return vec2(0.0);}
    let axis=select(vec2(0.0,1.0),vec2(1.0,0.0),z.x>z.y);
    var g=axis;
    if m>0.0 {g=unit(max(z,vec2(0.0)));}
    if m<0.0 {g=unit(vec2(max(r.y-q.x,0.0),0.0)-axis*m);}
    g=select(g,g.yx,flip);
    if any((p==vec2(0.0)) & (g!=vec2(0.0))){return vec2(0.0);}
    return g*sign(p);
}

fn parabola_gradient(p:vec2<f32>,a:f32)->vec2<f32>{
    if a==0.0{return vec2(0.0,sign(p.y));}
    var lo=0.0;
    var hi=max(abs(p.x),sqrt(max(0.0,p.y/a)));
    for(var i=0u;i<32u;i++){
        let x=0.5*(lo+hi);
        if x-abs(p.x)+2.0*a*x*(a*x*x-p.y)<0.0 {lo=x;}else{hi=x;}
    }
    if p.x==0.0 && hi>0.000001{return vec2(0.0);}
    return unit(p-vec2(sign(p.x)*hi,a*hi*hi));
}
