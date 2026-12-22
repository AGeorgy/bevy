import package::shaders::gradients::styles;

fn rotate_point(p:vec2<f32>,angle:f32)->vec2<f32>{
    let s=sin(angle);
    let c=cos(angle);
    return vec2(p.x*c-p.y*s,p.x*s+p.y*c);
}

fn domain(point:vec2<f32>,edits:vec2<u32>)->vec2<f32>{
    let tau=6.28318530718;
    var p=point;
    for(var i=edits.y;i>0u;i--){
        let start=edits.x+2u*(i-1u);
        let v=styles[start+1u];
        switch u32(styles[start].x){
            case 3u:{
                let n=vec2(-sin(v.x),cos(v.x));
                p-=2.0*min(dot(n,p),0.0)*n;
            }
            case 4u:{p.y-=v.x*sin(tau*p.x/v.y+v.z);}
            case 5u:{p=rotate_point(p,-v.x*length(p));}
            case 6u:{p=rotate_point(p,-v.x*p.x);}
            case 7u:{
                p-=v.zw;
                p-=v.xy*floor(p/v.xy+0.5);
            }
            case 8u:{
                if any(p!=vec2(0.0)){
                    let sector=tau/v.x;
                    let turn=floor((atan2(p.y,p.x)-v.y)/sector+0.5);
                    p=rotate_point(p,-v.y-sector*turn);
                }
            }
            case 9u:{
                let x=p.x-v.y;
                let cell=floor(x/v.x+0.5);
                p.x=x-v.x*select(cell,max(cell,0.0),v.z>0.0);
            }
            case 10u:{p=vec2(max(abs(p.x),abs(p.y)),min(abs(p.x),abs(p.y)));}
            case 11u:{
                let cell=floor(p/v.xy+0.5);
                p=(p-cell*v.xy)*select(vec2(1.0),vec2(-1.0),abs(cell%vec2(2.0))>vec2(0.0));
            }
            case 12u:{p=rotate_point(p,-v.x);}
            default:{}
        }
    }
    return p;
}

fn distance_edits(value:f32,edits:vec2<u32>)->f32{
    var d=value;
    for(var i=0u;i<edits.y;i++){
        let start=edits.x+2u*i;
        let v=styles[start+1u];
        switch u32(styles[start].x){
            case 0u:{d-=v.x;}
            case 1u:{d=abs(d)-v.x;}
            case 2u:{d=abs(fract((d-v.z)/v.x+0.5)-0.5)*v.x-v.y;}
            default:{}
        }
    }
    return d;
}

// Pull the local derivative back through each inverse coordinate transform.
fn pullback(point:vec2<f32>,edits:vec2<u32>,value:f32,gradient:vec2<f32>)->vec2<f32>{
    var n=gradient;
    var d=value;
    for(var i=0u;i<edits.y;i++){
        let at=edits.x+2u*i;
        let v=styles[at+1u];
        let q=domain(point,vec2(at+2u,edits.y-i-1u));
        switch u32(styles[at].x){
            case 1u:{n*=sign(d);}
            case 2u:{
                let t=fract((d-v.z)/v.x+0.5)-0.5;
                n*=select(sign(t),0.0,t== -0.5);
            }
            case 3u:{
                let axis=vec2(-sin(v.x),cos(v.x));
                if dot(q,axis)<0.0 {n-=2.0*dot(n,axis)*axis;}
                else if dot(q,axis)==0.0 && dot(n,axis)!=0.0 {return vec2(0.0);}
            }
            case 4u:{let f=6.28318530718/v.y;n.x-=n.y*v.x*f*cos(f*q.x+v.z);}
            case 5u,6u:{
                let radial=u32(styles[at].x)==5u;
                let axis=select(vec2(1.0,0.0),q/max(length(q),1e-20),radial);
                n=rotate_point(n,v.x*select(q.x,length(q),radial));
                n-=v.x*axis*dot(n,vec2(-q.y,q.x));
            }
            case 7u,11u:{
                let pos=(q-v.zw)/v.xy+0.5;
                if any(fract(pos)==vec2(0.0)){return vec2(0.0);}
                if u32(styles[at].x)==11u {n*=select(vec2(1.0),vec2(-1.0),abs(floor(pos)%vec2(2.0))>vec2(0.0));}
            }
            case 9u:{
                let pos=(q.x-v.y)/v.x+0.5;
                if fract(pos)==0.0 && (v.z==0.0 || pos>0.0){return vec2(0.0);}
            }
            case 8u:{
                if all(q==vec2(0.0)){return vec2(0.0);}
                let sector=6.28318530718/v.x;
                let turn=floor((atan2(q.y,q.x)-v.y)/sector+0.5);
                n=rotate_point(n,v.y+sector*turn);
            }
            case 10u:{
                if abs(q.x)==abs(q.y) || any(q==vec2(0.0)){return vec2(0.0);}
                n=select(n,n.yx,abs(q.y)>abs(q.x))*sign(q);
            }
            case 12u:{n=rotate_point(n,v.x);}
            default:{}
        }
        d=distance_edits(d,vec2(at,1u));
    }
    return n;
}
