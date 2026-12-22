import package::shaders::gradients::styles;
import package::shaders::paint::coverage;

fn softness(position:u32,p:vec2<f32>)->f32{
    let config=styles[position];
    let lens=styles[position+1u];
    let d=distance(p,lens.xy)-lens.z;
    return config.y*coverage(d,lens.w);
}

fn halo(position:u32,d:f32,source:vec3<f32>)->vec4<f32>{
    let params=styles[position];
    let color=styles[position+1u];
    if params.x==0.0 || params.y==0.0{return vec4(0.0);}
    let t=max(0.0,1.0-max(0.0,d)/params.x);
    let energy=color.a*params.y*t*t;
    return vec4(source*color.rgb*energy,min(energy,1.0));
}

fn finish_surface(position:u32,paint:vec4<f32>,d:f32,shadow_d:f32,emission:vec3<f32>)->vec4<f32>{
    let shadow=styles[position+2u];
    let tint=styles[position+3u];
    let alpha=tint.a*coverage(shadow_d,2.0*shadow.z);
    let back=vec4(tint.rgb*alpha,alpha);
    let glow=halo(position+4u,d,vec3(1.0));
    let surface=paint+glow*(1.0-paint.a);
    return surface+back*(1.0-surface.a)+vec4(emission,0.0);
}

fn mask_at(index:u32,p:vec2<f32>)->vec4<f32>{
    let info=styles[index];
    let uv=clamp(p/max(info.zw,vec2(0.000001))+0.5,vec2(0.0),vec2(1.0));
    let coord=vec2<u32>(min(floor(uv*info.xy),info.xy-1.0));
    return styles[index+2u+coord.y*u32(info.x)+coord.x];
}

fn decorate(index:u32,p:vec2<f32>,surface:vec4<f32>)->vec4<f32>{
    var rgb=surface.rgb;
    let width=styles[index].z;
    if width>0.0{
        let grid=styles[index+8u];
        let tint=styles[index+9u];
        let cell=abs(fract((p-grid.zw)/grid.xy+0.5)-0.5)*grid.xy;
        let edge=min(cell.x,cell.y)-width*0.5;
        rgb=mix(rgb,tint.rgb*surface.a,coverage(edge,1.0)*tint.a);
    }
    let fog=styles[index+10u];
    if fog.z>0.0{
        let tint=styles[index+11u];
        let d=distance(p,fog.xy)/fog.z;
        var clarity=max(0.0,1.0-d);
        if fog.w==1.0{clarity*=clarity;}
        if fog.w==2.0{clarity=1.0/(1.0+d);}
        rgb=mix(rgb,tint.rgb*surface.a,(1.0-clarity)*tint.a);
    }
    return vec4(rgb,surface.a);
}
