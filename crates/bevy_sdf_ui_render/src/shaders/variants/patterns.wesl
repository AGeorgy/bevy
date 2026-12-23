import package::shaders::gradients::styles;

// Reconstruct the nearest regular center, clamped to the finite array.
// Clamp the floating cell before conversion so negative coordinates and
// very distant samples cannot wrap to an unrelated cell.
fn folded_point(p:vec2<f32>,data:vec4<f32>,copies:vec2<u32>)->vec2<f32>{
    let first=copies.x+select(0u,2u,data.w==2.0);
    let origin=-vec2(styles[first].z,styles[first+1u].z);
    let count=copies.y-select(0u,1u,data.w>1.0);
    let last=vec2(data.z,f32(count/u32(data.z)))-1.0;
    // Subtracting a far origin can round a sample across a half-cell
    // boundary. Compare the residuals at the two bracketing centers
    // independently on each axis. Ties keep the earlier cell.
    let lo=clamp(floor((p-origin)/data.xy),vec2(0.0),last);
    let hi=min(lo+1.0,last);
    let a=p-(origin+lo*data.xy);
    let b=p-(origin+hi*data.xy);
    return select(b,a,abs(a)<=abs(b));
}

// Descriptor lanes contain (pitch, origin), finite inclusive limits,
// (kind, reflection bits, number of edits, monotone), and support/pivot.
// Mode 0 is a grid, 1 its perimeter, 2/3 unlimited/positive rows,
// 4 an unlimited grid, and 5 a radial array.
struct Search {
    lo:vec2<i32>,
    hi:vec2<i32>,
    local:vec2<f32>,
    shift:vec2<f32>,
}

fn search(base:u32,p:vec2<f32>,gradient:bool)->Search{
    let lattice=styles[base];
    let limits=styles[base+1u];
    let flags=styles[base+2u];
    let mode=u32(flags.x);
    var first=limits.xy;
    var last=limits.zw;
    var local=p-lattice.zw;
    var shift=vec2(0.0);
    if mode>=2u && mode<=4u {
        // Rebase by whole reflection periods, never by clamping to a
        // fictitious last cell. Sparse overrides retain absolute indices.
        let periodic=vec2<bool>(mode!=3u || local.x>0.0,mode==4u);
        let reduced=local%(2.0*lattice.xy);
        shift=select(shift,round((local-reduced)/lattice.xy),periodic);
        local=select(local,reduced,periodic);
        // Any potential nearest boundary point is within the source support
        // of a translated center. For each parity there is a closer copy of
        // that same point every two cells. k removed centers can hide at
        // most k of them. Include the first k+1 pairs at a one-sided end.
        let reach=ceil(styles[base+3u].xy/lattice.xy)+2.0*(flags.z+1.0);
        first=floor(local/lattice.xy)-reach;
        last=ceil(local/lattice.xy)+reach;
        if mode==3u {
            first.x=max(first.x,-shift.x);
            last.x=max(last.x,1.0+2.0*flags.z-shift.x);
        }
        if mode!=4u {first.y=0.0;last.y=0.0;}
    }
    if flags.w!=0.0 && !gradient {
        // A rounding error relative to a distant origin cannot select
        // a cell across a narrow seam. Gradients above retain every tie.
        let low=clamp(floor(local/lattice.xy),first,last);
        let high=min(low+1.0,last);
        var a=local-low*lattice.xy;
        var b=local-high*lattice.xy;
        if mode==0u {
            a=p-(lattice.zw+low*lattice.xy);
            b=p-(lattice.zw+high*lattice.xy);
        }
        first=select(high,low,abs(a)<=abs(b));
        last=first;
    }
    return Search(vec2<i32>(first),vec2<i32>(last),local,shift);
}

fn advance_cell(index:vec2<i32>,area:Search,mode:u32)->vec2<i32>{
    if index.x==area.hi.x {return vec2(area.lo.x,index.y+1i);}
    if mode==1u && index.y!=area.lo.y && index.y!=area.hi.y {
        return vec2(area.hi.x,index.y);
    }
    return index+vec2<i32>(1,0);
}

struct Placement{
    point:vec2<f32>,
    pull:mat2x2<f32>,
    scale:f32,
}
fn regular(base:u32,p:vec2<f32>,area:Search,index:vec2<i32>)->Placement{
    let lattice=styles[base];
    let flags=styles[base+2u];
    let bits=u32(flags.y);
    for(var k=0u;k<u32(flags.z);k++){
        if all(styles[base+4u+3u*k].xy==area.shift+vec2<f32>(index)){
            // Replacements remove, rather than supplement, the regular cell.
            return Placement();
        }
    }
    let odd=abs(index%vec2<i32>(2))==vec2<i32>(1);
    let signs=select(vec2(1.0),vec2(-1.0),vec2<bool>(odd.x && (bits&1u)!=0u,odd.y && (bits&2u)!=0u));
    if flags.x==5.0 {
        let angle=lattice.x+6.28318530718*(f32(index.x)/lattice.y);
        let c=cos(angle);
        let s=sin(angle);
        let forward=mat2x2<f32>(signs.x*vec2(c,s),vec2(-s,c));
        let pivot=styles[base+3u].xy;
        return Placement(pivot+transpose(forward)*(area.local-pivot),forward,1.0);
    }
    var q=area.local-lattice.xy*vec2<f32>(index);
    if flags.x<=1.0 {q=p-(lattice.zw+lattice.xy*vec2<f32>(index));}
    return Placement(signs*q,mat2x2<f32>(vec2(signs.x,0.0),vec2(0.0,signs.y)),1.0);
}

fn replacement(base:u32,p:vec2<f32>,i:u32)->Placement{
    let x=styles[base+5u+3u*i];
    let y=styles[base+6u+3u*i];
    let point=vec3(p,1.0);
    return Placement(vec2(dot(x.xyz,point),dot(y.xyz,point)),mat2x2<f32>(x.xy,y.xy),x.w);
}
