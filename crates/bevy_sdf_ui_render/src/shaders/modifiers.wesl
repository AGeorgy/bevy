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
