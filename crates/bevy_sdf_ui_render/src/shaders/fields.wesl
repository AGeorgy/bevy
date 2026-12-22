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
    if mode==7u {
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
