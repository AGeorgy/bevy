import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import package::shaders::variants::bounds::outside_support;
import package::shaders::variants::empty::empty_tile;
import package::shaders::variants::lod::{silhouette,over_sample};
import package::shaders::variants::tiled::{draw_range,quad_step};
import package::shaders::variants::lists::{list_word,list_range,list_seek};
import package::shaders::variants::patterns::{folded_point,search,regular,replacement,advance_cell,Placement};
import package::shaders::variants::grid::{tile_row,tile_contains};
import package::shaders::paint::{coverage, coats, stroke_ramps};

import package::shaders::boundary::{span_distance,span_normal,span_point,interval_bounds};
import package::shaders::composition::{Sample,sample_field,combine_decorated,combine_gradient};

import package::shaders::boxes::{corner_distance,disk_hull};
import package::shaders::radial::radial_field;
import package::shaders::curves::curve_field;

import package::shaders::gradients::{styles,ramp};
import package::shaders::lights::illuminated;
import package::shaders::effects::{softness,finish_surface,decorate,mask_at};

import package::shaders::modifiers::{domain,distance_edits,pullback};
import package::shaders::fields::{inspect_field,show_projection,unit,nearer,trace_gradient,cross_gradient,ellipse_gradient,parabola_gradient};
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
    let q=p-a;
    let along=dot(q,ab);
    if along<=0.0 {return length(q);}
    if along>=dot(ab,ab){return length(p-b);}
    return abs(q.x*ab.y-q.y*ab.x)/length(ab);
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

fn bezier_nearest(p: vec2<f32>, a: vec2<f32>, control: vec2<f32>, b: vec2<f32>) -> vec4<f32> {
    let u = a - 2.0*control + b;
    let v = control-a;
    let w = a-p;
    let c = vec4(dot(u,u),3.0*dot(u,v),dot(u,w)+2.0*dot(v,v),dot(v,w));
    if c.x == 0.0 {
        let axis=b-a;
        let delta=p-a-axis*clamp(dot(p-a,axis)/max(1e-30,dot(axis,axis)),0.0,1.0);
        return vec4(length(delta),unit(delta),0.0);
    }
    let root = sqrt(max(c.y*c.y - 3.0*c.x*c.z,0.0));
    let stops = clamp(vec3((-c.y-root)/(3.0*c.x),(-c.y+root)/(3.0*c.x),1.0),vec3(0.0),vec3(1.0));
    var from_t = 0.0;
    var d=nearer(vec4(length(w),unit(-w),0.0),p-b,vec2(0.0));
    for (var i=0u; i<3u; i++) {
        let to_t = stops[i];
        if to_t>from_t && cubic_value(c,from_t)<=0.0 && cubic_value(c,to_t)>=0.0 {
            var lo = from_t;
            var hi = to_t;
            for (var j=0u; j<32u; j++) {
                let t = (lo+hi)*0.5;
                if cubic_value(c,t)<0.0 {lo=t;} else {hi=t;}
            }
            d=nearer(d,-w-hi*(2.0*v+hi*u),vec2(0.0));
        }
        from_t = to_t;
    }
    return d;
}

fn bezier_distance(p:vec2<f32>,a:vec2<f32>,control:vec2<f32>,b:vec2<f32>)->f32{
    return bezier_nearest(p,a,control,b).x;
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
    }else if leaf.inspect.w==0xffffffffu{
        d=compact_field(leaf,q,start,false).x;
    }else{
        var begin=0u;
        var end=leaf.inspect.w;
        @if(SDF_PATTERNS) {
            if (leaf.info.x<=1u || leaf.info.x==7u) && leaf.params.w>0.0 {
                d=primitive_distance(leaf,folded_point(q,leaf.params,leaf.inspect.zw),start);
                // One exceptional endpoint may be the nearest contour even
                // when its center is several cells away. Always test it.
                if leaf.params.w==1.0 {return d;}
                if leaf.params.w==2.0 {end=1u;}
                else {begin=end-1u;}
            }
        }
        for(var i=begin;i<end;i++){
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

fn local_gradient(leaf:Record,p:vec2<f32>,d:f32,start:u32)->vec2<f32>{
    let b=leaf.bounds;
    switch leaf.info.x{
        case 0u:{return unit(p);}
        case 2u:{return ellipse_gradient(p,b.xy);}
        case 7u:{
            let axis=b.zw-b.xy;
            return unit(p-b.xy-axis*clamp(dot(p-b.xy,axis)/max(1e-30,dot(axis,axis)),0.0,1.0));
        }
        case 9u:{
            let hit=bezier_nearest(p,b.xy,leaf.params.xy,b.zw);
            return select(hit.yz,vec2(0.0),hit.w!=0.0);
        }
        case 23u:{return cross_gradient(p,b.xy);}
        case 25u:{return parabola_gradient(p,b.x);}
        default:{
            let n=trace_gradient(leaf.inspect.y,p,d);
            if d!=0.0 {return n;}
            // Orient the tangent normal at a regular zero for either winding.
            let step=n*max(1.0,length(p))*0.00001;
            let a=primitive_distance(leaf,p+step,start);
            let z=primitive_distance(leaf,p-step,start);
            return select(vec2(0.0),n*sign(a),a*z<0.0);
        }
    }
}

// Iterate the same domain for distance, derivative and inspection.
// The common monotone distance path visits one regular cell. Unproven
// finite shapes visit every placement in row order without a table.
fn compact_field(leaf:Record,p:vec2<f32>,start:u32,gradient:bool)->vec3<f32>{
    let base=leaf.inspect.z;
    let flags=styles[base+2u];
    let area=search(base,p,gradient);
    var index=area.lo;
    var k=0u;
    var best=vec3(1e30,0.0,0.0);
    loop {
        var placement:Placement;
        if index.y>area.hi.y{
            if k>=u32(flags.z){break;}
            placement=replacement(base,p,k);
            k+=1u;
        }else{
            placement=regular(base,p,area,index);
            index=advance_cell(index,area,u32(flags.x));
        }
        if placement.scale==0.0 {continue;}
        let local=primitive_distance(leaf,placement.point,start);
        let d=placement.scale*local;
        if d<=best.x{
            var n=vec2(0.0);
            if gradient {n=placement.scale*(placement.pull*local_gradient(leaf,placement.point,local,start));}
            if d<best.x {best=vec3(d,n);}
            else if any(n!=best.yz){best=vec3(d,0.0,0.0);}
        }
    }
    return best;
}

fn analytic(leaf:Record,p:vec2<f32>,start:u32)->vec2<f32>{
    if leaf.edits.w!=0u && any(styles[leaf.edits.w+1u].xyz!=vec3(0.0)){return vec2(0.0);}
    let q=domain(p,leaf.edits.xy);
    var d=1e30;
    var n=vec2(0.0);
    if leaf.inspect.w==0u {
        d=primitive_distance(leaf,q,start);
        n=local_gradient(leaf,q,d,start);
    }else if leaf.inspect.w==0xffffffffu{
        let result=compact_field(leaf,q,start,true);
        d=result.x;
        n=result.yz;
    }else{
        for(var i=0u;i<leaf.inspect.w;i++){
            let base=leaf.inspect.z+i*2u;
            let x=styles[base];
            let y=styles[base+1u];
            let u=vec2(dot(x.xyz,vec3(q,1.0)),dot(y.xyz,vec3(q,1.0)));
            let value=primitive_distance(leaf,u,start);
            let g=local_gradient(leaf,u,value,start);
            let candidate=x.w*(x.xy*g.x+y.xy*g.y);
            if x.w*value<d {d=x.w*value;n=candidate;}
            else if x.w*value==d && any(n!=candidate) {n=vec2(0.0);}
        }
    }
    return pullback(p,leaf.edits.xy,d,n);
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

// Keep the original screen field for fill and effects. Local outlines
// have their own exposed spans appended after the screen spans.
fn screen_spans(leaf:Record)->u32{
    var count=leaf.info.w;
    @if(SDF_LOCAL_BANDS) {count-=u32(max(leaf.edges.w-1.0,0.0));}
    return count;
}

@if(SDF_LOCAL_BANDS)
fn local_stroke(leaf:Record,first:u32,pixel:vec2<f32>,d:f32,spread:f32)->vec2<f32>{
    if leaf.info.x!=12u || leaf.info.z==1u || leaf.edges.w<=0.0 || (leaf.params.y==2.0 && d<0.0){return vec2(d,spread);}
    let p=local_point(leaf,pixel);
    var nearest=1e30;
    var slope=1.0;
    for(var i=screen_spans(leaf);i<leaf.info.w;i++){
        let edge=scene[first+i];
        let value=span_distance(p,edge.bounds,edge.params.x);
        if value<nearest{
            nearest=value;
            // Pull the closest span's local unit normal back to pixels.
            let n=span_normal(p,edge.bounds,edge.params.x);
            slope=max(0.000001,leaf.x.w*length(n.x*leaf.x.xy+n.y*leaf.y.xy));
        }
    }
    return vec2(select(nearest,-nearest,d<=0.0)*leaf.x.w,leaf.edges.z*slope);
}

fn lens_spread(leaf:Record,p:vec2<f32>)->f32{
    if leaf.style.w==0u {return 0.0;}
    let units=select(1.0,leaf.x.w,leaf.info.x==12u || leaf.info.z==1u);
    return 2.0*units*softness(leaf.style.w,p);
}

fn band_radius(leaf:Record,p:vec2<f32>)->f32{
    var reach=leaf.edges.z;
    @if(SDF_LOCAL_BANDS)
    if leaf.edges.w<0.0{
        reach*=leaf.x.w*sqrt(dot(leaf.x.xy,leaf.x.xy)+dot(leaf.y.xy,leaf.y.xy));
    }
    return max(abs(leaf.edges.x),abs(leaf.edges.y))+reach+0.5*lens_spread(leaf,p)+1.0;
}

// The implicit solver only accepts hard, undecorated expressions. It
// needs the signed scalar and empty identities, never a material replay.
@if(SDF_IMPLICIT)
fn hard_field(start:u32,finish:u32,pixel:vec2<f32>)->f32{
    var values:array<f32,STACK_DEPTH>;
    var empty:array<bool,STACK_DEPTH>;
    var depth=0u;
    var cursor=start;
    while cursor<finish {
        let item=scene[cursor];
        let k=item.info.x;
        if k==11u {
            depth-=1u;
            let i=depth-1u;
            let op=u32(item.params.x);
            let a=values[i];
            let b=values[depth];
            if item.bounds.x<0.0 {
                empty[i]=true;
            }else if empty[i] || empty[depth] {
                if op==1u {empty[i]=true;}
                else if op!=2u && empty[i] {
                    empty[i]=empty[depth];
                    values[i]=b;
                }
            }else{
                switch op{
                    case 1u:{values[i]=max(a,b);}
                    case 2u:{values[i]=max(a,-b);}
                    case 3u:{values[i]=min(max(a,-b),max(b,-a));}
                    default:{values[i]=min(a,b);}
                }
            }
        }else if k<11u || k>14u{
            var absent=k==10u || item.edits.z!=0u || (k<4u && any(item.bounds.xy<=vec2(0.0)));
            if k==5u || k==6u {absent=absent || item.bounds.y<=0.0 || (k==5u && item.bounds.w<=0.0);}
            empty[depth]=absent;
            if !absent {values[depth]=field(item,local_point(item,pixel),cursor+1u)*item.x.w;}
            depth+=1u;
        }
        cursor+=1u+item.info.w+item.info.y;
    }
    return values[0];
}

// Nearest exposed zero of a continuous hard expression in the stroke band.
// A strict sign change witnesses a crossing, a tangent zero alone does not.
// Return the raw field and an unresolved flag on exhaustion.
@if(SDF_IMPLICIT)
fn refine_band(start:u32,finish:u32,p:vec2<f32>,d:f32,radius:f32,query:bool)->vec4<f32>{
    let group=scene[finish];
    var metric=mat2x2<f32>(vec2(1.0,0.0),vec2(0.0,1.0));
    if select(group.edges.w<0.0,(group.inspect.z&32u)!=0u,query) {
        metric=mat2x2<f32>(screen_vector(group,vec2(1.0,0.0))/group.x.w,
                           screen_vector(group,vec2(0.0,1.0))/group.x.w);
    }
    var variation=1.0;
    var cursor=start;
    while cursor<finish {
        let item=scene[cursor];
        let k=item.info.x;
        if k<10u || k>14u {
            // Frobenius norm bounds the inverse transform's spectral norm.
            let x=item.x.xy*metric;
            let y=item.y.xy*metric;
            let norm=sqrt(dot(x,x)+dot(y,y));
            var reach=length(local_point(item,p))+1.414214*radius*norm;
            var bound=norm*item.x.w;
            for(var i=item.edits.y;i>0u;i--){
                let j=item.edits.x+2u*(i-1u);
                let op=u32(styles[j].x);
                let v=styles[j+1u];
                if op==4u {bound*=1.0+abs(v.x)*6.283186/v.y;reach+=abs(v.x);}
                if op==5u || op==6u {bound*=1.0+abs(v.x)*reach;}
            }
            variation=max(variation,bound);
        }
        cursor+=1u+item.info.w+item.info.y;
    }
    if abs(d)>variation*(radius+0.0001){return vec4(d,select(0.0,2.0,query),0.0,0.0);}
    var cells:array<vec3<f32>,52>;
    cells[0]=vec3(0.0,0.0,radius);
    var count=1u;
    var best=radius;
    var witness=vec2(0.0);
    var uncertain=radius;
    // The operator norm is at most the sum of column lengths. Budget
    // under .01 physical pixel including the final crossing bracket.
    let tolerance=select(0.015625,0.008/max(1.0,length(metric[0])+length(metric[1])),query);
    let budget=select(select(2048u,4096u,query),1u,query && (group.inspect.z&8u)!=0u);
    @if(SDF_PROJECTION)
    if query && d==0.0 && budget>1u {
        // A tangent intersection also has a zero. Only report an exposed
        // contour if opposite strict signs bracket it inside the error disk.
        var interior=false;
        var exterior=false;
        for(var i=0u;i<9u;i++){
            let dir=vec2<f32>(vec2(i%3u,i/3u))-1.0;
            let nearby=hard_field(start,finish,p+metric*dir*(0.5*tolerance));
            interior=interior || nearby<0.0;
            exterior=exterior || nearby>0.0;
        }
        return vec4(0.0,select(2.0,0.0,interior && exterior),0.0,0.0);
    }
    let side=select(1.0,-1.0,d<=0.0);
    for(var step=0u;step<budget && count>0u;step++){
        count-=1u;
        let cell=cells[count];
        let bounds=interval_bounds(cell,variation);
        if bounds.x>=best-tolerance {continue;}
        let value=hard_field(start,finish,p+metric*cell.xy);
        if abs(value)>bounds.y {continue;}
        if value*side<0.0 && length(cell.xy)<best {
            var a=vec2(0.0);
            var b=cell.xy;
            for(var j=0u;j<24u && length(b-a)>tolerance*0.25;j++){
                let mid=0.5*(a+b);
                if hard_field(start,finish,p+metric*mid)*side<0.0 {b=mid;}
                else {a=mid;}
            }
            best=length(b);
            witness=metric*b;
        }
        if bounds.x>=best-tolerance {continue;}
        let h=0.5*cell.z;
        if h<tolerance/16.0 || count+4u>52u {
            uncertain=min(uncertain,bounds.x);
            continue;
        }
        let dir=select(vec2(-h),vec2(h),cell.xy>=vec2(0.0));
        cells[count]=vec3(cell.xy+dir,h);
        cells[count+1u]=vec3(cell.xy+vec2(dir.x,-dir.y),h);
        cells[count+2u]=vec3(cell.xy+vec2(-dir.x,dir.y),h);
        cells[count+3u]=vec3(cell.xy-dir,h);
        count+=4u;
    }
    // Clearing a stroke band only proves there is no closer edge within
    // that band. Distance and Probe additionally require a crossing.
    if count!=0u || uncertain<best-tolerance || (query && best>=radius) {return vec4(d,2.0,0.0,0.0);}
    return vec4(side*best,0.0,witness);
}

fn refined_slope(leaf:Record,delta:vec2<f32>)->f32{
    @if(SDF_LOCAL_BANDS)
    if leaf.edges.w<0.0 && any(delta!=vec2(0.0)){
        let n=unit(vec2(dot(leaf.x.xy,delta),dot(leaf.y.xy,delta)));
        return leaf.x.w*length(leaf.x.xy*n.x+leaf.y.xy*n.y);
    }
    return 1.0;
}

fn screen_vector(item:Record,v:vec2<f32>)->vec2<f32>{
    let det=item.x.x*item.y.y-item.x.y*item.y.x;
    return vec2(item.y.y*v.x-item.x.y*v.y,item.x.x*v.y-item.y.x*v.x)/det;
}

// Independent of the painted stroke band. Query at the selected probe
// position or at the current pixel, using the same ordered expression.
@if(SDF_PROJECTION)
fn projection(leaf:Record,start:u32,first:u32,pixel:vec2<f32>,raw:f32,probe:vec4<f32>)->vec4<f32>{
    let flags=leaf.inspect.z;
    let local=(flags&32u)!=0u;
    var pos=pixel;
    var d=raw;
    if leaf.inspect.x==7u && probe.z>0.0 {
        pos=probe.xy;
        d=compound_sample(start,first-1u,pos,vec2(0.0)).d;
    }
    if (flags&2u)!=0u && d<0.0 {return vec4(d/leaf.x.w,1.0,0.0,0.0);}
    if (flags&16u)!=0u {return vec4(0.0,3.0,0.0,0.0);}
    if select(leaf.params.y>0.0,leaf.edges.w>0.0,local){
        let q=select(pos,local_point(leaf,pos),local);
        let begin=select(0u,screen_spans(leaf),local);
        let end=select(screen_spans(leaf),leaf.info.w,local);
        var best=1e30;
        var closest=q;
        for(var i=begin;i<end;i++){
            let edge=scene[first+i];
            let hit=span_point(q,edge.bounds,edge.params.x);
            let r=distance(hit,q);
            if r<best {best=r;closest=hit;}
        }
        if begin==end{return vec4(0.0,2.0,0.0,0.0);}
        let witness=select(closest,pos+screen_vector(leaf,closest-q),local);
        return vec4(select(best,-best,d<=0.0)/select(leaf.x.w,1.0,local),0.0,witness);
    }
    var result=vec4(0.0,2.0,0.0,0.0);
    @if(SDF_IMPLICIT) {
        let radius=max(8.0*leaf.x.w,2.0*abs(d)+1.0);
        let hit=refine_band(start,first-1u,pos,d,radius,true);
        result=vec4(hit.x/leaf.x.w,hit.y,pos+hit.zw);
    }
    return result;
}

// Gaussian kernel with a user-controlled local support radius. Integrate
// premultiplied samples before applying the layer opacity and parent clip.
@if(SDF_COMPOSITE)
fn filter_surface(leaf:Record,first:u32,start:u32,pixel:vec2<f32>,normal:vec2<f32>,
                  radius:f32,edge_spread:f32,open:bool)->vec4<f32>{
    // Each tap represents the area around it, including when a large
    // filter radius separates adjacent taps by several render pixels.
    @if(PANEL_COMPOSITE) {
        // At fixed quarter-texel spacing the 17 linear samples per
        // axis touch only five texels. Integrate their weights exactly.
        if leaf.bounds.w==1.0 {
            let weights=array(leaf.bounds.x,leaf.bounds.y,leaf.bounds.z,leaf.bounds.y,leaf.bounds.x);
            let center=vec2<i32>(pixel-leaf.params.zw);
            var total_color=vec4(0.0);
            for(var j=0u;j<5u;j++){
                for(var i=0u;i<5u;i++){
                    let coord=center+vec2<i32>(i32(i)-2,i32(j)-2);
                    total_color+=textureLoad(surfaces,coord,i32(leaf.filter_info.x)-1,0)*weights[i]*weights[j];
                }
            }
            return total_color;
        }
    }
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
            var sample_at=at;
            @if(PANEL_COMPOSITE) {sample_at-=leaf.params.zw;}
            if all(sample_at>=vec2(0.5)) && all(sample_at<=size-0.5) {
                let sample_color=textureSampleLevel(surfaces,surface_sampler,sample_at/size,i32(leaf.filter_info.x)-1,0.0);
                result+=sample_color*weight;
                continue;
            }
        }
        // Keep off-target samples analytic so a blur crossing the viewport
        // does not clamp its values to the nearest visible pixel.
        let p=local_point(leaf,at);
        var fill=leaf.color;
        var unresolved=leaf.filter_info.y==2u;
        var stroke=leaf.stroke;
        var d=0.0;
        var local_d=0.0;
        if leaf.info.x==12u {
            let group=compound_sample(start,first-1u,at,normal);
            if group.empty {continue;}
            d=group.d;
            if leaf.params.y==1.0 {
                var nearest=1e30;
                for (var i=0u;i<screen_spans(leaf);i++){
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
        var band=vec2(d,spread);
        @if(SDF_LOCAL_BANDS){band=local_stroke(leaf,first,at,d,spread);}
        @if(SDF_IMPLICIT)
        if leaf.info.x==12u && leaf.filter_info.y==1u && (d>=0.0 || leaf.filter_info.z==0u) {
            let hit=refine_band(start,first-1u,at,d,band_radius(leaf,p),false);
            if hit.y==0.0 {band=vec2(hit.x,refined_slope(leaf,hit.zw)*spread);}
        }
        let feather=lens_spread(leaf,p);
        let ramps=stroke_ramps(band.x,leaf.edges.xy,band.y+feather,open,true);
        let source=coats(fill,stroke,coverage(d,spread+feather),ramps.x,ramps.y);
        var rgb=source.rgb;
        if leaf.style.z!=0u {rgb=illuminated(leaf.style.z,p,rgb);}
        result+=vec4(rgb,source.a)*weight;
    }
    return result/total;
}

@if(SDF_CANDIDATES)
fn neighbor_distance(leaf:Record,first:u32,start:u32,pixel:vec2<f32>)->f32{
    if leaf.info.x!=12u {return field(leaf,local_point(leaf,pixel),first);}
    var d=compound_sample(start,first-1u,pixel,vec2(0.0)).d;
    if leaf.params.y>0.0 && (leaf.params.y==1.0 || d>=0.0) {
        var nearest=1e30;
        for(var i=0u;i<screen_spans(leaf);i++){
            let span=scene[first+i];
            nearest=min(nearest,span_distance(pixel,span.bounds,span.params.x));
        }
        d=select(nearest,-nearest,d<=0.0);
    }
    return d;
}

@fragment
fn fs_main(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    var screen_pixel=in.position.xy;
    @if(PANEL_SOURCE) {
        screen_pixel+=scene[arrayLength(&scene)-1u].params.zw;
    }
    var candidates=vec2(0u);
    @if(SDF_LISTS) {candidates=list_range(screen_pixel);}
    var row=0u;
    @if(SDF_TILED) {row=tile_row(screen_pixel);}
    var base=0u;
    var limit=arrayLength(&scene);
    @if(SDF_CANDIDATES) {
        let offsets=list_range(screen_pixel);
        @if(SDF_EMPTY) {
            // Transparent premultiplied source preserves the current backdrop.
            if empty_tile(offsets) {return vec4(0.0);}
        }
        limit-=1u;
        base=scene[limit].info.x;
        candidates=draw_range(offsets,base,limit);
    }
    var result = vec4(0.0);
    var stack: array<Sample,STACK_DEPTH>;
    var derivatives:array<vec2<f32>,STACK_DEPTH>;
    var depth = 0u;
    var layers: array<vec4<f32>,STACK_DEPTH>;
    var layer_depth=0u;
    var group_start=0u;
    var index = 0u;
    while index < limit {
        @if(SDF_CANDIDATES) {
            if candidates.x>=candidates.y {break;}
            index=list_word(candidates.x)-base;
            candidates.x+=1u;
        }
        let leaf = scene[index];
        let first = index+1u;
        let p = local_point(leaf, screen_pixel);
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
            derivatives[depth]=vec2(0.0);
            stack[depth]=Sample(0.0,vec4(0.0),true);
            depth+=1u;
            index+=1u;
            continue;
        }
        if kind==11u {
            depth-=1u;
            derivatives[depth-1u]=select(combine_gradient(stack[depth-1u],stack[depth],derivatives[depth-1u],derivatives[depth],leaf.params),vec2(0.0),leaf.bounds.x!=0.0);
            stack[depth-1u]=combine_decorated(stack[depth-1u],stack[depth],leaf.params,leaf.bounds);
            index+=1u;
            continue;
        }
        var excluded=false;
        var skip_field=false;
        @if(SDF_BOUNDS) {
            if kind!=12u && leaf.filter_info.z!=0u {
                @if(SDF_LISTS) {
                    let entry=leaf.filter_info.y-3u;
                    if candidates.x<candidates.y && list_word(candidates.x)<entry {
                        candidates.x=list_seek(candidates.x,candidates.y,entry);
                    }
                    excluded=candidates.x>=candidates.y || list_word(candidates.x)!=entry;
                    if !excluded {candidates.x+=1u;}
                    skip_field=excluded;
                }
                @if(SDF_TILED) {
                    excluded=!tile_contains(row,leaf.filter_info.y-3u);
                    skip_field=excluded;
                }
                if !excluded {
                    let support=styles[leaf.filter_info.z];
                    excluded=outside_support(screen_pixel,support);
                    // Evaluate the helper lanes next to the last painted pixel.
                    // A zero substitute in that quad would inflate dpdx or dpdy.
                    skip_field=outside_support(screen_pixel,support+vec4(-1.0,-1.0,1.0,1.0));
                }
            }
        }
        var simple=false;
        @if(SDF_LOD) {
            // The curve lies inside its chord capsule. Refine every
            // potentially covered sample with the unchanged nearest solver.
            if kind==9u && leaf.params.z>0.0 && segment_distance(p,leaf.bounds.xy,leaf.bounds.zw)>leaf.params.z {
                index+=1u+leaf.info.y+leaf.info.w;
                continue;
            }
            if kind<=1u && leaf.params.w>0.0 {
                let tag=u32(leaf.params.w);
                // Only skip the second coat if its partner was in this draw.
                if tag==5u || excluded || (tag==4u && index>0u) {
                    index+=1u;
                    continue;
                }
                if tag>=2u {
                    let amount=silhouette(primitive_distance(leaf,p,first),leaf.x.w,leaf.edges.z);
                    result=over_sample(result,leaf.color,leaf.y.w,amount);
                    if tag==3u && first<limit {
                        let top=scene[first];
                        result=over_sample(result,top.color,top.y.w,amount);
                    }
                    index+=1u;
                    continue;
                }
                simple=true;
            }
        }
        var d=0.0;
        var fill=leaf.color;
        var unresolved=leaf.filter_info.y==2u;
        var empty=false;
        var raw_field=0.0;
        if kind==12u {
            let finished=stack[depth-1u];
            d=finished.d;
            raw_field=d;
            empty=finished.empty;
            if leaf.params.x==0.0 {
                fill=vec4(0.0);
                if finished.color.a>0.0 {fill=vec4(finished.color.rgb/finished.color.a,finished.color.a);}
            }
            if leaf.info.z!=2u {depth-=1u;}
            if leaf.params.y>0.0 {
                empty = empty || screen_spans(leaf)==0u;
                var nearest=1e30;
                for (var i=0u; i<screen_spans(leaf); i++) {
                    let span=scene[index+1u+i];
                    nearest=min(nearest,span_distance(screen_pixel,span.bounds,span.params.x));
                }
                if leaf.params.y==1.0 || d>=0.0 {d=select(nearest,-nearest,d<=0.0);}
            }
        } else if simple {
            d=primitive_distance(leaf,p,first);
        } else if !skip_field {
            d=field(leaf,p,index+1u);
        }
        // Screen footprint remains in physical pixels. Direction ramps and
        // inspection use the same local derivative, even at subpixel scales.
        var footprint=vec2(0.0);
        @if(SDF_STANDARD) {footprint=vec2(dpdx(d),dpdy(d));}
        @if(SDF_CANDIDATES) {
            if !simple && !excluded && leaf.info.z!=2u {
                let step=quad_step(screen_pixel);
                let dx=neighbor_distance(leaf,first,group_start,screen_pixel+vec2(step.x,0.0));
                let dy=neighbor_distance(leaf,first,group_start,screen_pixel+vec2(0.0,step.y));
                footprint=(vec2(dx,dy)-d)*step;
            }
        }
        var slope=max(length(footprint),0.000001);
        // An unwarped Euclidean field under a similarity has a known
        // physical pixel size. Neighboring lanes can straddle the medial
        // axis and report the slopes of two different sides of a border.
        if kind<=3u && leaf.filter_info.w==0u && leaf.inspect.w==0u {
            let xx=dot(leaf.x.xy,leaf.x.xy);
            let yy=dot(leaf.y.xy,leaf.y.xy);
            let tolerance=0.000001*max(xx,yy);
            if abs(xx-yy)<=tolerance && abs(dot(leaf.x.xy,leaf.y.xy))<=tolerance {
                slope=1.0/leaf.x.w;
            }
        }
        var normal=footprint;
        if kind==12u {
            normal=derivatives[depth-select(0u,1u,leaf.info.z==2u)];
        }else if leaf.info.z==2u || leaf.inspect.x==3u || leaf.inspect.x==4u ||
            (leaf.inspect.x==0u && leaf.inspect.y!=0u) {
            normal=analytic(leaf,p,first);
        }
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
        visible=visible && !excluded && leaf.edits.z==0u;
        if leaf.info.z==2u {
            var operand=sample_field(d*leaf.x.w,fill);
            operand.empty=!visible;
            operand.color*=leaf.y.w;
            derivatives[depth]=leaf.x.w*(leaf.x.xy*normal.x+leaf.y.xy*normal.y);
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
        let paint_distance=distance;
        let paint_spread=spread;
        index += 1u + leaf.info.w;
        for (var j = 0u; j < leaf.info.y; j += 1u) {
            let clip = scene[index];
            let c = local_point(clip, screen_pixel);
            if any(c < clip.bounds.xy) || any(c > clip.bounds.zw) { visible = false; }
            index += 1u;
        }
        if visible {
            @if(SDF_PROJECTION)
            if kind==12u && (leaf.inspect.z&1u)!=0u && leaf.inspect.x!=0u && all(abs(p)<=styles[leaf.inspect.y].xy) {
                let probe=styles[leaf.inspect.y+3u];
                let hit=projection(leaf,group_start,first,screen_pixel,raw_field,probe);
                let paint=show_projection(leaf.inspect.x,(leaf.inspect.z&4u)!=0u,hit,screen_pixel,probe)*leaf.y.w;
                result=paint+result*(1.0-paint.a);
                continue;
            }
            // Refinement replays the full expression. A fragment outside
            // the inherited clip cannot consume its stroke or a witness.
            @if(SDF_IMPLICIT)
            if leaf.filter_info.y==1u && (d>=0.0 || leaf.filter_info.z==0u) {
                let radius=band_radius(leaf,p);
                let refined=refine_band(group_start,first-1u,screen_pixel,d,radius,false);
                distance=refined.x;
                unresolved=refined.y!=0.0;
                if !unresolved {spread=leaf.edges.z*refined_slope(leaf,refined.zw);}
            }
            var band=vec2(distance,spread);
            @if(SDF_LOCAL_BANDS){band=local_stroke(leaf,first,screen_pixel,distance,spread);}
            let feather=lens_spread(leaf,p);
            let ramps=stroke_ramps(band.x,leaf.edges.xy,band.y+feather,open,false);
            var stroke=leaf.stroke;
            if leaf.style.y!=0u {stroke=ramp(leaf.style.y,p,local_d,normal);}

            let surface_spread=select(spread,paint_spread,kind==12u);
            let body=coverage(select(distance,paint_distance,kind==12u),surface_spread+feather);
            let surface=coats(fill,stroke,body,ramps.x,ramps.y);
            var paint=surface;
            if leaf.style.z!=0u {
                paint=vec4(illuminated(leaf.style.z,p,surface.rgb),surface.a);
            }
            @if(SDF_SOURCE) {
                if leaf.filter_info.x>0u {return paint;}
            }
            if leaf.style.w!=0u {
                // Filtered entries always have an isolated source. Their
                // kernel and off-target replay belong only to composition.
                @if(SDF_COMPOSITE) {
                    let blur=styles[leaf.style.w].x;
                    if blur>0.0 {paint=filter_surface(leaf,first,group_start,screen_pixel,normal,blur,surface_spread,open);}
                }
                paint=decorate(leaf.style.w,p,paint);
                let shadow=styles[leaf.style.w+2u];
                var shadow_d=local_d;
                if shadow.w>0.0 {
                    if kind==12u {
                        let shift=screen_vector(leaf,shadow.xy);
                        shadow_d=compound_sample(group_start,first-1u,screen_pixel-shift,normal).d/leaf.x.w;
                    }else{
                        shadow_d=field(leaf,p-shadow.xy,first);
                    }
                    if open {shadow_d-=0.5*(leaf.edges.y-leaf.edges.x);}
                }
                var emission=vec3(0.0);
                @if(SDF_COMPOSITE) {
                    let bloom=styles[leaf.style.w+6u];
                    if bloom.x>0.0 && bloom.y>0.0 {
                        let light=filter_surface(leaf,first,group_start,screen_pixel,normal,bloom.x,surface_spread,open);
                        emission=light.rgb*styles[leaf.style.w+7u].rgb*styles[leaf.style.w+7u].a*bloom.y;
                    }
                }
                paint=finish_surface(leaf.style.w,paint,local_d,shadow_d,emission);
            }
            if leaf.edits.w!=0u {
                let tint=mix(vec4(1.0),mask_at(leaf.edits.w,p),styles[leaf.edits.w+1u].w);
                paint=vec4(paint.rgb*tint.rgb,paint.a)*tint.a;
            }
            if leaf.inspect.x!=0u && all(abs(p)<=styles[leaf.inspect.y].xy) {
                paint=inspect_field(leaf.inspect.x,leaf.inspect.y,screen_pixel,local_d,normal,paint);
                if (kind==12u && (leaf.inspect.z&16u)!=0u) || (unresolved && leaf.inspect.x==7u) {
                    paint=vec4(1.0,0.7,0.0,1.0);
                }
            }
            paint*=leaf.y.w;
            result = paint + result * (1.0 - paint.a);
        }
    }
    return result;
}
