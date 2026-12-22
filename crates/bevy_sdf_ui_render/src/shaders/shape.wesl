import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import package::shaders::paint::{coverage, coats};

import package::shaders::boundary::span_distance;
import package::shaders::composition::{Sample,sample_field,combine};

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
}

@group(0) @binding(0) var<storage, read> scene: array<Record>;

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

fn field(leaf: Record, p: vec2<f32>, start: u32) -> f32 {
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
                d = max(d,box_distance(signs[i]*p-b.xy+radius)-radius);
            }
            return d;
        }
        case 4u: {return polygon_distance(p,start,leaf.info.w);}
        case 5u,6u: {return sweep_distance(p,b,leaf.info.x==6u);}
        case 7u: {return segment_distance(p,b.xy,b.zw)-leaf.edges.w;}
        case 8u: {return dash_distance(p,b.xy,b.zw,leaf.params.xyz)-leaf.edges.w;}
        default: {return bezier_distance(p,b.xy,leaf.params.xy,b.zw)-leaf.edges.w;}
    }
}

@fragment
fn fs_main(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    var result = vec4(0.0);
    var stack: array<Sample,STACK_DEPTH>;
    var depth = 0u;
    var layers: array<vec4<f32>,STACK_DEPTH>;
    var layer_depth=0u;
    var index = 0u;
    while index < arrayLength(&scene) {
        let leaf = scene[index];
        let p = local_point(leaf, in.position.xy);
        let kind = leaf.info.x;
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
            stack[depth-1u]=combine(stack[depth-1u],stack[depth],leaf.params);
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
            if leaf.info.z==2u {
                stack[depth-1u].color=sample_field(d,fill).color*leaf.y.w;
                index+=1u;
                continue;
            }
            depth-=1u;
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
        let slope = max(length(vec2(dpdx(d), dpdy(d))), 0.000001);
        var distance = d;
        var spread = slope * leaf.edges.z;
        var visible = kind>=4u || all(leaf.bounds.xy > vec2(0.0));
        if kind==5u || kind==6u {
            visible = leaf.bounds.y>0.0 && (kind==6u || leaf.bounds.w>0.0);
        }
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
        if visible && kind<10u && leaf.info.z == 1u {
            if kind<=2u || kind==4u || (kind>=7u && leaf.edges.w==0.0) {distance = screen_distance(leaf, p, d, index+1u);}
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
            if kind>=7u && kind<10u && leaf.edges.w==0.0 {
                inner = 0.0;
                let half_width = 0.5*(leaf.edges.y-leaf.edges.x);
                outer = select(0.0, coverage(distance-half_width,spread), half_width>0.0);
            }
            let paint = coats(fill, leaf.stroke, coverage(distance, spread), inner, outer)*leaf.y.w;
            result = paint + result * (1.0 - paint.a);
        }
    }
    return result;
}
