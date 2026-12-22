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

fn combine_decorated(a:Sample,b:Sample,style:vec4<f32>,detail:vec4<f32>)->Sample{
    var value=combine(a,b,style);
    if a.empty || b.empty || detail.x==0.0 {return value;}
    let kind=u32(detail.x);
    let r=detail.y;
    let c=0.70710678118;
    switch kind{
        case 6u:{value.d=length(vec2(a.d,b.d))-r;}
        case 7u:{value.d=max(a.d,(a.d-abs(b.d)+r)*c);}
        case 8u:{value.d=max(a.d,min(a.d+detail.z,r-abs(b.d)));}
        case 9u:{value.d=min(a.d,max(a.d-detail.z,abs(b.d)-r));}
        default:{
            if style.x==3.0{return value;}
            let flip=select(1.0,-1.0,style.x!=0.0);
            let x=a.d*flip;
            let y=select(b.d,-b.d,style.x==1.0);
            var d=min(x,y);
            if r>0.0 {
                switch kind {
                    case 1u:{d=max(r,d)-length(max(vec2(0.0),r-vec2(x,y)));}
                    case 2u:{d=min(d,(x+y-r)*c);}
                    case 3u:{
                        let half_span=r*c;
                        let radius=half_span/detail.w;
                        let u=(x-y)*c;
                        let v=(x+y)*c-half_span;
                        let i=clamp(floor((u+half_span)/(2.0*radius)),0.0,detail.w-1.0);
                        d=min(min(d,v),length(vec2(u+half_span-(2.0*i+1.0)*radius,v))-radius);
                    }
                    case 4u:{
                        let h=r/detail.w;
                        let wave=fract((y-r-x+h)/(2.0*h))*2.0*h-h;
                        d=min(d,(x+y-r+abs(wave))*0.5);
                    }
                    default:{
                        let h=max(r-abs(x-y),0.0);
                        d-=h*h/(4.0*r);
                    }
                }
            }
            value.d=d*flip;
        }
    }
    return value;
}
