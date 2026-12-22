// Fields are in a common view. Color is linear and premultiplied.
struct Sample {
    d: f32,
    color: vec4<f32>,
    empty: bool,
}

fn sample_field(d: f32, color: vec4<f32>) -> Sample {
    return Sample(d, vec4(color.rgb*color.a,color.a), false);
}

// Return the field and the second input's paint weight.
fn smooth_union(a: f32,b: f32,style: vec4<f32>) -> vec2<f32> {
    let k = style.z;
    let m = min(a,b);
    let hard = select(0.0,1.0,b<a);
    if k==0.0 {return vec2(m,hard);}
    let r = 0.7071067811865476;
    let c = 1.0-r;
    let t = abs(a-b)/k;
    let profile = u32(style.y);
    var amount = 0.0;
    if profile==8u {
        let radius = k/c;
        let xy = max(vec2(radius)-vec2(a,b),vec2(0.0));
        var weight = select(hard,0.5,a==b);
        if xy.x+xy.y>0.0 {weight=xy.y/(xy.x+xy.y);}
        return vec2(max(radius,m)-length(xy),select(weight,hard,style.w>0.0));
    }
    if a==b {return vec2(m-k,select(0.5,hard,style.w>0.0));}
    switch profile {
        case 0u: {let h=max(0.0,1.0-t/4.0); amount=h*h;}
        case 1u: {let h=max(0.0,1.0-t/6.0); amount=h*h*h;}
        case 2u: {let h=max(0.0,1.0-3.0*t/16.0); amount=h*h*h*(4.0-h)/3.0;}
        case 3u: {let x=exp2(-t); amount=select(log2(1.0+x),1.442695*x,x<0.0001);}
        case 4u: {amount=2.0/(length(vec2(t,2.0))+t);}
        case 5u: {
            if t<0.01 {amount=1.0-t*0.5+t*t/12.0;}
            else {let e=exp(-t); amount=t*e/(1.0-e);}
        }
        case 6u: {let h=max(0.0,1.0-t*c); amount=h*h/(c*(1.0+h+sqrt(1.0+2.0*h-h*h)));}
        default: {let h=max(0.0,1.0-t*c); amount=h*h*(3.25-4.0*r+(0.75-r)*h*(h-4.0))/c;}
    }
    let weight=select(0.5*amount,1.0-0.5*amount,b<a);
    return vec2(m-k*amount,select(weight,hard,style.w>0.0));
}

// The accumulator is the base for subtraction. The next child is the cutter.
fn combine(a: Sample,b: Sample,style: vec4<f32>) -> Sample {
    let op=u32(style.x);
    if a.empty || b.empty {
        if op==1u {return Sample(0.0,vec4(0.0),true);}
        if op==2u || b.empty {return a;}
        return b;
    }
    if op==1u {return Sample(-smooth_union(-a.d,-b.d,style).x,a.color,false);}
    if op==2u {return Sample(-smooth_union(b.d,-a.d,style).x,a.color,false);}
    var x=a.d;
    var y=b.d;
    if op==3u {
        x = -smooth_union(b.d,-a.d,style).x;
        y = -smooth_union(a.d,-b.d,style).x;
    }
    let blend=smooth_union(x,y,style);
    return Sample(blend.x,mix(a.color,b.color,blend.y),false);
}
