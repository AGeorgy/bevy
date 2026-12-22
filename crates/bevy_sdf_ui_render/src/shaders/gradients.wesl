import bevy_render::color_operations::{
    srgb_to_linear, oklab_to_linear_rgb, oklch_to_linear_rgb, hsl_to_linear_rgb,
    hsv_to_linear_rgb, okhsl_to_linear_rgb, mix_oklch, mix_oklch_long,
    mix_hsl, mix_hsl_long, mix_hsv, mix_hsv_long, mix_okhsl, mix_okhsl_long
};

@group(0) @binding(1) var<storage, read> styles: array<vec4<f32>>;

fn interpolate(space:u32,a:vec3<f32>,b:vec3<f32>,t:f32)->vec3<f32>{
    switch space {
        case 1u:{return srgb_to_linear(mix(a,b,t));}
        case 2u:{return oklab_to_linear_rgb(mix(a,b,t));}
        case 3u:{return oklch_to_linear_rgb(mix_oklch(a,b,t));}
        case 4u:{return oklch_to_linear_rgb(mix_oklch_long(a,b,t));}
        case 5u:{return hsl_to_linear_rgb(mix_hsl(a,b,t));}
        case 6u:{return hsl_to_linear_rgb(mix_hsl_long(a,b,t));}
        case 7u:{return hsv_to_linear_rgb(mix_hsv(a,b,t));}
        case 8u:{return hsv_to_linear_rgb(mix_hsv_long(a,b,t));}
        case 9u:{return okhsl_to_linear_rgb(mix_okhsl(a,b,t));}
        case 10u:{return okhsl_to_linear_rgb(mix_okhsl_long(a,b,t));}
        default:{return mix(a,b,t);}
    }
}

fn ramp(position:u32,p:vec2<f32>,d:f32,normal:vec2<f32>)->vec4<f32>{
    let header=styles[position];
    let axis=styles[position+1u];
    let tau=6.28318530718;
    var x=0.0;
    switch u32(header.x){
        case 1u:{x=0.5+dot(p,axis.xy);}
        case 2u:{x=length((p-axis.xy)/max(axis.zw,vec2(0.000001)));}
        case 3u:{
            let v=p-axis.xy;
            // Preserve the quarter turns on Metal when negating an exact
            // zero would otherwise reverse the horizontal center row.
            if v.y==0.0 && v.x!=0.0 {
                x=fract(select(0.75,0.25,v.x>0.0)-axis.z/tau);
            }else if v.y!=0.0 {
                x=fract((atan2(v.x,-v.y)-axis.z)/tau);
            }
        }
        case 4u:{x=(d-axis.x)/(axis.y-axis.x);}
        default:{if any(normal!=vec2(0.0)){x=fract(atan2(normal.y,normal.x)/tau);}}
    }
    let count=bitcast<u32>(header.z);
    let space=u32(header.y);
    var previous=styles[position+2u];
    var left=styles[position+3u];
    if x>=previous.x {
        for(var i=1u;i<count;i++){
            let next=styles[position+2u+i*2u];
            let right=styles[position+3u+i*2u];
            if x<next.x {
                let fraction=(x-previous.x)/(next.x-previous.x);
                let hint=previous.y;
                var t=0.0;
                if fraction<hint {t=0.5*fraction/hint;}
                else {t=0.5+0.5*(fraction-hint)/(1.0-hint);}
                return vec4(interpolate(space,left.rgb,right.rgb,t),mix(left.a,right.a,t));
            }
            previous=next;
            left=right;
        }
    }
    return vec4(interpolate(space,left.rgb,left.rgb,0.0),left.a);
}
