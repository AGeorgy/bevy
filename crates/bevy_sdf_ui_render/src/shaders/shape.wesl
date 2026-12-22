import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import package::shaders::paint::{coverage, coats};

import package::shaders::boundary::span_distance;
import package::shaders::composition::{Sample,sample_field,combine_decorated};

import package::shaders::boxes::{corner_distance,disk_hull};
import package::shaders::radial::radial_field;
import package::shaders::curves::curve_field;

import package::shaders::gradients::{styles,ramp};
import package::shaders::lights::illuminated;
import package::shaders::effects::{softness,finish_surface,decorate,mask_at};

import package::shaders::modifiers::{domain,distance_edits};
import package::shaders::fields::inspect_field;
const STACK_DEPTH: u32 = constants::SDF_DEPTH;

struct Record {
    x: vec4<f32>,
    y: vec4<f32>,
    bounds: vec4<f32>,
    params: vec4<f32>,
    color: vec4<f32>,
    stroke: vec4<f32>,
    edges: vec4<f32>,
    info: vec4<u32>,
    style: vec4<u32>,
    edits: vec4<u32>,
    inspect: vec4<u32>,
    filter_info: vec4<u32>,
}

@group(0) @binding(0) var<storage, read> scene: array<Record>;

@if(SDF_COMPOSITE)
@group(1) @binding(0) var surfaces: texture_2d_array<f32>;
@if(SDF_COMPOSITE)
@group(1) @binding(1) var surface_sampler: sampler;

fn local_point(item: Record, pixel: vec2<f32>) -> vec2<f32> {
    let p = vec3(pixel, 1.0);
    return vec2(dot(item.x.xyz, p), dot(item.y.xyz, p));
}

fn segment_distance(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let ab = b - a;
    if all(ab == vec2(0.0)) { return length(p-a); }
    let t = clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0);
    return length(p - a - t * ab);
}

// Closest point on an ellipse in its principal frame, a >= b. Solve for
// t = lambda + b^2 to keep the interior root away from cancellation.
fn ellipse_distance(p: vec2<f32>, radii: vec2<f32>) -> f32 {
    let q = abs(p);
    let gap = (radii.x - radii.y) * (radii.x + radii.y);
    if gap == 0.0 { return length(q) - radii.x; }
    let numerator = q * radii;
    if q.y == 0.0 {
        let c = min(numerator.x / gap, 1.0);
        return length(q - radii * vec2(c, sqrt(max(1.0 - c*c, 0.0))));
    }
    var lo = numerator.y;
    var hi = length(numerator);
    for (var i = 0u; i < 32u; i++) {
        let t = (lo + hi) * 0.5;
        let unit = numerator / vec2(t + gap, t);
        if dot(unit, unit) > 1.0 { lo = t; } else { hi = t; }
    }
    return length(q - radii * numerator / vec2(hi + gap, hi));
}

fn screen_distance(leaf: Record, p: vec2<f32>, d: f32, start: u32) -> f32 {
    let det = leaf.x.x * leaf.y.y - leaf.x.y * leaf.y.x;
    let u = vec2(leaf.y.y, -leaf.y.x) / det;
    let v = vec2(-leaf.x.y, leaf.x.x) / det;
    let pixel = u * p.x + v * p.y;
    let transform = mat2x2(u, v);
    if leaf.info.x == 4u {
        var previous = transform * scene[start + leaf.info.w - 1u].bounds.xy;
        var nearest = 1e30;
        for (var i = 0u; i < leaf.info.w; i++) {
            let next = transform * scene[start+i].bounds.xy;
            nearest = min(nearest,segment_distance(pixel,previous,next));
            previous = next;
        }
        return sign(d)*nearest;
    }
    if leaf.info.x>=7u {
        let from_p = transform * leaf.bounds.xy;
        let to_p = transform * leaf.bounds.zw;
        if leaf.info.x == 9u {
            return bezier_distance(pixel,from_p,transform*leaf.params.xy,to_p);
        }
        let span = length(leaf.bounds.zw-leaf.bounds.xy);
        if leaf.info.x == 8u && span>0.0 {
            return dash_distance(pixel,from_p,to_p,leaf.params.xyz*(length(to_p-from_p)/span));
        }
        return segment_distance(pixel,from_p,to_p);
    }
    let a = u * leaf.bounds.x;
    let b = v * leaf.bounds.y;
    if leaf.info.x == 1u {
        let horizontal = min(segment_distance(pixel, -a+b, a+b), segment_distance(pixel, -a-b, a-b));
        let vertical = min(segment_distance(pixel, a-b, a+b), segment_distance(pixel, -a-b, -a+b));
        return sign(d) * min(horizontal, vertical);
    }
    // Principal axes of the transformed disk, including inherited shear.
    let xx = a.x*a.x + b.x*b.x;
    let yy = a.y*a.y + b.y*b.y;
    let xy = a.x*a.y + b.x*b.y;
    if xy == 0.0 && xx == yy { return length(pixel) - sqrt(xx); }
    let angle = 0.5 * atan2(2.0 * xy, xx - yy);
    let axis = vec2(cos(angle), sin(angle));
    let major = length(vec2(dot(axis, a), dot(axis, b)));
    let minor = abs(a.x*b.y - a.y*b.x) / major;
    let q = vec2(dot(pixel, axis), dot(pixel, vec2(-axis.y, axis.x)));
    return sign(d) * ellipse_distance(q, vec2(major, minor));
}

fn box_distance(q: vec2<f32>) -> f32 {
    return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0);
}

fn polygon_distance(p: vec2<f32>, start: u32, count: u32) -> f32 {
    var a = scene[start + count - 1u].bounds.xy;
    var d = 1e30;
    var inside = false;
    for (var i = 0u; i < count; i++) {
        let b = scene[start + i].bounds.xy;
        d = min(d, segment_distance(p, a, b));
        if (a.y > p.y) != (b.y > p.y) {
            if p.x < a.x + (b.x-a.x)*(p.y-a.y)/(b.y-a.y) { inside = !inside; }
        }
        a = b;
    }
    return select(d, -d, inside);
}

fn sweep_distance(p: vec2<f32>, data: vec4<f32>, rounded: bool) -> f32 {
    let a = vec2(cos(data.z), sin(data.z));
    let b = vec2(cos(data.z+data.w), sin(data.z+data.w));
    let r = data.x;
    let inner = r - data.y;
    let tau = 6.28318530718;
    let theta = atan2(p.y,p.x) - data.z;
    let inside = theta - tau * floor(theta/tau) <= data.w;
    let radial = length(p);
    if rounded {
        let ends = min(length(p-r*a), length(p-r*b));
        return select(ends, abs(radial-r), inside) - 0.5*data.y;
    }
    var d = radial-r;
    if inner > 0.0 { d = max(d, inner-radial); }
    if data.w < tau {
        let ends = min(segment_distance(p, a*inner, a*r), segment_distance(p, b*inner, b*r));
        if !inside {return ends;}
        if d < 0.0 {d = max(d,-ends);}
    }
    return d;
}

fn dash_distance(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, style: vec3<f32>) -> f32 {
    let len = length(b-a);
    if len == 0.0 {return length(p-a);}
    let axis = (b-a)/len;
    let x = clamp(dot(p-a,axis),0.0,len);
    let period = style.x + style.y;
    let base = style.z + floor((x-style.z)/period)*period;
    var d = 1e30;
    for (var i=0u; i<2u; i++) {
        let start = base + f32(i)*period;
        let end = min(start+style.x,len);
        if end >= max(start,0.0) {
            d = min(d,segment_distance(p,a+axis*max(start,0.0),a+axis*end));
        }
    }
    return d;
}

fn cubic_value(c: vec4<f32>, t: f32) -> f32 {
    return ((c.x*t + c.y)*t + c.z)*t + c.w;
}

fn bezier_distance(p: vec2<f32>, a: vec2<f32>, control: vec2<f32>, b: vec2<f32>) -> f32 {
    let u = a - 2.0*control + b;
    let v = control-a;
    let w = a-p;
    let c = vec4(dot(u,u),3.0*dot(u,v),dot(u,w)+2.0*dot(v,v),dot(v,w));
    if c.x == 0.0 {return segment_distance(p,a,b);}
    let root = sqrt(max(c.y*c.y - 3.0*c.x*c.z,0.0));
    let stops = clamp(vec3((-c.y-root)/(3.0*c.x),(-c.y+root)/(3.0*c.x),1.0),vec3(0.0),vec3(1.0));
    var from_t = 0.0;
    var d = min(length(w),length(p-b));
    for (var i=0u; i<3u; i++) {
        let to_t = stops[i];
        if to_t>from_t && cubic_value(c,from_t)<=0.0 && cubic_value(c,to_t)>=0.0 {
            var lo = from_t;
            var hi = to_t;
            for (var j=0u; j<32u; j++) {
                let t = (lo+hi)*0.5;
                if cubic_value(c,t)<0.0 {lo=t;} else {hi=t;}
            }
            d = min(d,length(w+hi*(2.0*v+hi*u)));
        }
        from_t = to_t;
    }
    return d;
}

fn primitive_distance(leaf: Record, p: vec2<f32>, start: u32) -> f32 {
    let b = leaf.bounds;
    switch leaf.info.x {
        case 0u: { return length(p)-b.x; }
        case 1u: { return box_distance(abs(p)-b.xy); }
        case 2u: {
            if min(b.x,b.y)==0.0 {return 1e30;}
            let flip = b.y > b.x;
            let d = ellipse_distance(select(p,p.yx,flip), select(b.xy,b.yx,flip));
            return select(d,-d,length(p/b.xy)<1.0);
        }
        case 3u: {
            let signs = array(vec2(-1.0,-1.0),vec2(1.0,-1.0),vec2(1.0,1.0),vec2(-1.0,1.0));
            var d = box_distance(abs(p)-b.xy);
            for (var i=0u; i<4u; i++) {
                let radius = leaf.params[i];
                d = max(d,corner_distance(signs[i]*p-b.xy,radius,u32(leaf.edges.w)));
            }
            return d;
        }
        case 4u: {return polygon_distance(p,start,leaf.info.w);}
        case 5u,6u: {return sweep_distance(p,b,leaf.info.x==6u);}
        case 7u: {return segment_distance(p,b.xy,b.zw)-leaf.edges.w;}
        case 8u: {return dash_distance(p,b.xy,b.zw,leaf.params.xyz)-leaf.edges.w;}
        case 9u: {return bezier_distance(p,b.xy,leaf.params.xy,b.zw)-leaf.edges.w;}
        case 15u: {return disk_hull(p,b,leaf.params.xy);}
        case 16u,17u,18u,19u: {return radial_field(leaf.info.x,p,b,leaf.params);}
        case 26u:{
            let q=abs(p)/b.x;
            let t=vec2(abs(q.x-q.y),1.0-q.x-q.y)*0.707106781;
            let tip=clamp(0.5/b.y-0.707106781,0.0,0.707106781);
            let d=b.x*bezier_distance(t,vec2(0.0,b.y),vec2(0.5*tip,b.y),vec2(tip,b.y*(1.0-2.0*tip*tip)));
            return select(d,-d,t.x<tip && t.y>b.y*(1.0-2.0*t.x*t.x));
        }
        case 28u:{
            let q=abs(p)/b.x;
            let d=b.x*bezier_distance(q,vec2(1.0,0.0),vec2(1.0),vec2(0.0,1.0));
            return select(d,-d,0.5*(q.x-q.y)*(q.x-q.y)+q.x+q.y<1.5);
        }
        case 34u:{
            var d=1e30;
            for(var i=1u;i<leaf.info.w;i++){
                d=min(d,segment_distance(p,scene[start+i-1u].bounds.xy,scene[start+i].bounds.xy));
            }
            return d-leaf.edges.w;
        }
        default:{return curve_field(leaf.info.x,p,b);}
    }
}

fn field(leaf:Record,p:vec2<f32>,start:u32)->f32{
    var displacement=vec3(0.0);
    if leaf.edits.w!=0u{
        displacement=(2.0*mask_at(leaf.edits.w,p).rgb-1.0)*styles[leaf.edits.w+1u].xyz;
    }
    let q=domain(p-displacement.xy,leaf.edits.xy);
    var d=1e30;
    if leaf.inspect.w==0u {
        d=primitive_distance(leaf,q,start);
    }else{
        for(var i=0u;i<leaf.inspect.w;i++){
            let base=leaf.inspect.z+i*2u;
            let x=styles[base];
            let y=styles[base+1u];
            let point=vec3(q,1.0);
            let local=vec2(dot(x.xyz,point),dot(y.xyz,point));
            d=min(d,x.w*primitive_distance(leaf,local,start));
        }
    }
    return distance_edits(d,leaf.edits.xy)-displacement.z;
}

// Re-evaluate the ordered expression for an offset sample. Only the finished
// shape is filtered. Sampling the framebuffer here would also blur its backdrop.
fn compound_sample(start:u32,finish:u32,pixel:vec2<f32>,normal:vec2<f32>)->Sample{
    var operands:array<Sample,STACK_DEPTH>;
    var depth=0u;
    var cursor=start;
    while cursor<finish {
        let item=scene[cursor];
        let k=item.info.x;
        if k==11u {
            depth-=1u;
            operands[depth-1u]=combine_decorated(operands[depth-1u],operands[depth],item.params,item.bounds);
        } else if k==12u {
            var value=operands[depth-1u];
            if item.params.x!=0.0 {
                var color=item.color;
                if item.style.x!=0u {color=ramp(item.style.x,local_point(item,pixel),value.d/item.x.w,normal);}
                value.color=sample_field(value.d,color).color;
            }
            value.color*=item.y.w;
            operands[depth-1u]=value;
        } else if k<11u || k>14u {
            var empty=k==10u || (k<4u && any(item.bounds.xy<=vec2(0.0)));
            if k==5u || k==6u {empty=item.bounds.y<=0.0 || (k==5u && item.bounds.w<=0.0);}
            let point=local_point(item,pixel);
            var d=0.0;
            if !empty {d=field(item,point,cursor+1u);}
            var color=item.color;
            if item.style.x!=0u {color=ramp(item.style.x,point,d,normal);}
            var value=sample_field(d*item.x.w,color);
            value.color*=item.y.w;
            value.empty=empty || item.edits.z!=0u;
            operands[depth]=value;
            depth+=1u;
        }
        cursor+=1u+item.info.w+item.info.y;
    }
    return operands[0];
}

fn screen_vector(item:Record,v:vec2<f32>)->vec2<f32>{
    let det=item.x.x*item.y.y-item.x.y*item.y.x;
    return vec2(item.y.y*v.x-item.x.y*v.y,item.x.x*v.y-item.y.x*v.x)/det;
}

// Gaussian kernel with a user-controlled local support radius. Integrate
// premultiplied samples before applying the layer opacity and parent clip.
fn filter_surface(leaf:Record,first:u32,start:u32,pixel:vec2<f32>,normal:vec2<f32>,
                  radius:f32,edge_spread:f32,open:bool)->vec4<f32>{
    // Each tap represents the area around it, including when a large
    // filter radius separates adjacent taps by several render pixels.
    let units=select(1.0,leaf.x.w,leaf.info.x==12u || leaf.info.z==1u);
    let spacing=radius/8.5;
    let spread=max(edge_spread,spacing*1.5*units);
    var result=vec4(0.0);
    var total=0.0;
    for(var tap=0u;tap<289u;tap++){
        let cell=vec2(f32(tap%17u),f32(tap/17u))-8.0;
        let delta=cell*spacing;
        let weight=exp(-0.0625*dot(cell,cell));
        total+=weight;
        let at=pixel+screen_vector(leaf,delta);
        @if(SDF_COMPOSITE) {
            let size=vec2<f32>(textureDimensions(surfaces));
            if all(at>=vec2(0.5)) && all(at<=size-0.5) {
                let sample_color=textureSampleLevel(surfaces,surface_sampler,at/size,i32(leaf.filter_info.x)-1,0.0);
                result+=sample_color*weight;
                continue;
            }
        }
        // Keep off-target samples analytic so a blur crossing the viewport
        // does not clamp its values to the nearest visible pixel.
        let p=local_point(leaf,at);
        var fill=leaf.color;
        var stroke=leaf.stroke;
        var d=0.0;
        var local_d=0.0;
        if leaf.info.x==12u {
            let group=compound_sample(start,first-1u,at,normal);
            if group.empty {continue;}
            d=group.d;
            if leaf.params.y==1.0 {
                var nearest=1e30;
                for (var i=0u;i<leaf.info.w;i++){
                    let edge=scene[first+i];
                    nearest=min(nearest,span_distance(at,edge.bounds,edge.params.x));
                }
                d=select(nearest,-nearest,d<=0.0);
            }
            local_d=d/leaf.x.w;
            if leaf.params.x==0.0 {
                fill=vec4(0.0);
                if group.color.a>0.0 {fill=vec4(group.color.rgb/group.color.a,group.color.a);}
            }
        }else{
            local_d=field(leaf,p,first);
            d=local_d;
            if leaf.info.z==1u {d/=max(length(normal),0.000001);}
        }
        if leaf.style.x!=0u && !open {fill=ramp(leaf.style.x,p,local_d,normal);}
        if leaf.style.y!=0u {stroke=ramp(leaf.style.y,p,local_d,normal);}
        var inner=coverage(d-leaf.edges.x,spread);
        var outer=coverage(d-leaf.edges.y,spread);
        if open {
            inner=0.0;
            let half_width=0.5*(leaf.edges.y-leaf.edges.x);
            outer=coverage(d-half_width,spread)-coverage(d+half_width,spread);
        }
        let source=coats(fill,stroke,coverage(d,spread),inner,outer);
        var rgb=source.rgb;
        if leaf.style.z!=0u {rgb=illuminated(leaf.style.z,p,rgb);}
        result+=vec4(rgb,source.a)*weight;
    }
    return result/total;
}

@fragment
fn fs_main(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    var result = vec4(0.0);
    var stack: array<Sample,STACK_DEPTH>;
    var depth = 0u;
    var layers: array<vec4<f32>,STACK_DEPTH>;
    var layer_depth=0u;
    var group_start=0u;
    var index = 0u;
    while index < arrayLength(&scene) {
        let leaf = scene[index];
        let first = index+1u;
        let p = local_point(leaf, in.position.xy);
        let kind = leaf.info.x;
        if depth==0u {group_start=index;}
        if kind==13u {
            layers[layer_depth]=result;
            layer_depth+=1u;
            result=vec4(0.0);
            index+=1u;
            continue;
        }
        if kind==14u {
            layer_depth-=1u;
            let group=result*leaf.params.x;
            result=group+layers[layer_depth]*(1.0-group.a);
            index+=1u;
            continue;
        }
        if kind==10u {
            stack[depth]=Sample(0.0,vec4(0.0),true);
            depth+=1u;
            index+=1u;
            continue;
        }
        if kind==11u {
            depth-=1u;
            stack[depth-1u]=combine_decorated(stack[depth-1u],stack[depth],leaf.params,leaf.bounds);
            index+=1u;
            continue;
        }
        var d=0.0;
        var fill=leaf.color;
        var empty=false;
        if kind==12u {
            let finished=stack[depth-1u];
            d=finished.d;
            empty=finished.empty;
            if leaf.params.x==0.0 {
                fill=vec4(0.0);
                if finished.color.a>0.0 {fill=vec4(finished.color.rgb/finished.color.a,finished.color.a);}
            }
            if leaf.info.z!=2u {depth-=1u;}
            if leaf.params.y>0.0 {
                empty = leaf.info.w==0u;
                var nearest=1e30;
                for (var i=0u; i<leaf.info.w; i++) {
                    let span=scene[index+1u+i];
                    nearest=min(nearest,span_distance(in.position.xy,span.bounds,span.params.x));
                }
                if leaf.params.y==1.0 || d>=0.0 {d=select(nearest,-nearest,d<=0.0);}
            }
        } else {
            d=field(leaf,p,index+1u);
        }
        let normal=vec2(dpdx(d),dpdy(d));
        let slope=max(length(normal),0.000001);
        let local_d=select(d,d/leaf.x.w,kind==12u);
        let open=(kind>=7u && kind<10u && leaf.edges.w==0.0) || (kind==34u && leaf.edges.w==0.0) || kind==25u || kind==29u || kind==31u;
        if leaf.style.x!=0u && !open {fill=ramp(leaf.style.x,p,local_d,normal);}
        if kind==12u && leaf.info.z==2u {
            stack[depth-1u].color=sample_field(d,fill).color*leaf.y.w;
            index+=1u;
            continue;
        }
        var distance = d;
        var spread = slope * leaf.edges.z;
        var visible = kind>=4u || all(leaf.bounds.xy > vec2(0.0));
        if kind==5u || kind==6u {
            visible = leaf.bounds.y>0.0 && (kind==6u || leaf.bounds.w>0.0);
        }
        visible=visible && leaf.edits.z==0u;
        if leaf.info.z==2u {
            var operand=sample_field(d*leaf.x.w,fill);
            operand.empty=!visible;
            operand.color*=leaf.y.w;
            stack[depth]=operand;
            depth+=1u;
            index+=1u+leaf.info.w;
            continue;
        }
        visible = visible && !empty;
        if visible && (kind<10u || kind>=15u) && leaf.info.z == 1u {
            if leaf.inspect.w==0u && leaf.edits.y==0u && leaf.edits.w==0u && (kind<=2u || kind==4u || (kind>=7u && kind<10u && leaf.edges.w==0.0)) {distance = screen_distance(leaf, p, d, index+1u);}
            else {distance = d/slope;}
            spread = leaf.edges.z;
        }
        index += 1u + leaf.info.w;
        for (var j = 0u; j < leaf.info.y; j += 1u) {
            let clip = scene[index];
            let c = local_point(clip, in.position.xy);
            if any(c < clip.bounds.xy) || any(c > clip.bounds.zw) { visible = false; }
            index += 1u;
        }
        if visible {
            var inner = coverage(distance - leaf.edges.x, spread);
            var outer = coverage(distance - leaf.edges.y, spread);
            if open {
                inner = 0.0;
                let half_width = 0.5*(leaf.edges.y-leaf.edges.x);
                outer = select(0.0, coverage(distance-half_width,spread), half_width>0.0);
            }
            var stroke=leaf.stroke;
            if leaf.style.y!=0u {stroke=ramp(leaf.style.y,p,local_d,normal);}

            var body_spread=spread;
            if leaf.style.w!=0u {
                let units=select(1.0,leaf.x.w,kind==12u || leaf.info.z==1u);
                body_spread+=2.0*units*softness(leaf.style.w,p);
            }
            let surface=coats(fill,stroke,coverage(distance,body_spread),inner,outer);
            var paint=surface;
            if leaf.style.z!=0u {
                paint=vec4(illuminated(leaf.style.z,p,surface.rgb),surface.a);
            }
            @if(SDF_SOURCE) {
                if leaf.filter_info.x>0u {return paint;}
            }
            if leaf.style.w!=0u {
                let blur=styles[leaf.style.w].x;
                if blur>0.0 {paint=filter_surface(leaf,first,group_start,in.position.xy,normal,blur,spread,open);}
                paint=decorate(leaf.style.w,p,paint);
                let shadow=styles[leaf.style.w+2u];
                var shadow_d=local_d;
                if shadow.w>0.0 {
                    if kind==12u {
                        let shift=screen_vector(leaf,shadow.xy);
                        shadow_d=compound_sample(group_start,first-1u,in.position.xy-shift,normal).d/leaf.x.w;
                    }else{
                        shadow_d=field(leaf,p-shadow.xy,first);
                    }
                    if open {shadow_d-=0.5*(leaf.edges.y-leaf.edges.x);}
                }
                let bloom=styles[leaf.style.w+6u];
                var emission=vec3(0.0);
                if bloom.x>0.0 && bloom.y>0.0 {
                    let light=filter_surface(leaf,first,group_start,in.position.xy,normal,bloom.x,spread,open);
                    emission=light.rgb*styles[leaf.style.w+7u].rgb*styles[leaf.style.w+7u].a*bloom.y;
                }
                paint=finish_surface(leaf.style.w,paint,local_d,shadow_d,emission);
            }
            if leaf.edits.w!=0u {
                let tint=mix(vec4(1.0),mask_at(leaf.edits.w,p),styles[leaf.edits.w+1u].w);
                paint=vec4(paint.rgb*tint.rgb,paint.a)*tint.a;
            }
            if leaf.inspect.x!=0u && all(abs(p)<=styles[leaf.inspect.y].xy) {
                var gradient=normal;
                if (leaf.inspect.x==3u || leaf.inspect.x==4u) && kind!=12u {
                    let h=0.001;
                    let dx=vec2(h,0.0);
                    let dy=vec2(0.0,h);
                    let pos=vec2(field(leaf,p+dx,first),field(leaf,p+dy,first));
                    let neg=vec2(field(leaf,p-dx,first),field(leaf,p-dy,first));
                    gradient=(pos-neg)/(2.0*h);
                    if any(abs(pos+neg-2.0*d)>vec2(0.1*h)){gradient=vec2(0.0);}
                }
                paint=inspect_field(leaf.inspect.x,leaf.inspect.y,in.position.xy,local_d,gradient,paint);
            }
            paint*=leaf.y.w;
            result = paint + result * (1.0 - paint.a);
        }
    }
    return result;
}
