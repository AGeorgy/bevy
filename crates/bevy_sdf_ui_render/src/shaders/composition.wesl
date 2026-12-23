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
    // Only CPU-proven identical geometry can carry this cancellation tag.
    if detail.x<0.0 {return Sample(0.0,vec4(0.0),true);}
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

// Differentiate the geometry, independently of paint selection. Components
// are (field, dx, dy). An undefined direction travels as a zero vector.
fn union_dual(a:vec3<f32>,b:vec3<f32>,style:vec4<f32>)->vec3<f32>{
    let k=style.z;
    let profile=u32(style.y);
    let r=0.70710678118;
    let h0=1.0-r;
    if k==0.0 || (profile==8u && min(a.x,b.x)>=k/h0) {
        if a.x==b.x && any(a.yz!=b.yz) {return vec3(a.x,0.0,0.0);}
        return select(a,b,b.x<a.x);
    }
    let d=smooth_union(a.x,b.x,style).x;
    let t=abs(a.x-b.x)/k;
    let h=max(1.0-t*h0,0.0);
    var w=0.0;
    switch profile {
        case 0u:{w=0.5*max(1.0-t/4.0,0.0);}
        case 1u:{let u=max(1.0-t/6.0,0.0);w=0.5*u*u;}
        case 2u:{let u=max(1.0-t*0.1875,0.0);w=0.25*u*u*(3.0-u);}
        case 3u:{let e=exp2(-t);w=e/(1.0+e);}
        case 4u:{w=0.5*(1.0-t/length(vec2(t,2.0)));}
        case 5u:{
            if t<0.01 {w=0.5-t/6.0;}
            else {let e=exp(-t);w=e*(t-1.0+e)/((1.0-e)*(1.0-e));}
        }
        case 6u:{w=0.5*(1.0-(1.0-h)/sqrt(1.0+2.0*h-h*h));}
        case 7u:{w=2.0*h*(3.25-4.0*r)+(0.75-r)*4.0*h*h*(h-3.0);}
        default:{}
    }
    var weights=select(vec2(1.0-w,w),vec2(w,1.0-w),b.x<a.x);
    if profile==8u {weights=normalize(max(k/h0-vec2(a.x,b.x),vec2(0.0)));}
    if (weights.x!=0.0 && all(a.yz==vec2(0.0))) || (weights.y!=0.0 && all(b.yz==vec2(0.0))){
        return vec3(d,0.0,0.0);
    }
    return vec3(d,weights.x*a.yz+weights.y*b.yz);
}

fn combine_gradient(a:Sample,b:Sample,da:vec2<f32>,db:vec2<f32>,style:vec4<f32>)->vec2<f32>{
    if a.empty || b.empty {return select(da,db,a.empty);}
    let x=vec3(a.d,da);
    let y=vec3(b.d,db);
    switch u32(style.x) {
        case 1u:{return -union_dual(-x,-y,style).yz;}
        case 2u:{return -union_dual(y,-x,style).yz;}
        case 3u:{return union_dual(-union_dual(y,-x,style),-union_dual(x,-y,style),style).yz;}
        default:{return union_dual(x,y,style).yz;}
    }
}
