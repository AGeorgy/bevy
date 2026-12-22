import package::shaders::gradients::styles;

fn illuminated(position:u32,p:vec2<f32>,surface:vec3<f32>)->vec3<f32>{
    let header=styles[position];
    let blockers=bitcast<u32>(header.z);
    let count=bitcast<u32>(header.x);
    let groups=bitcast<u32>(styles[position+1u].x);
    let base=position+2u+2u*count;
    var total=vec3(0.0);
    var sum=vec3(0.0);
    var end=0u;
    var batch=0u;
    for(var i=0u;i<count;i++){
        if i==end {
            end+=count/groups+select(0u,1u,batch<count%groups);
            batch+=1u;
        }
        let geometry=styles[position+2u+2u*i];
        let energy=styles[position+3u+2u*i];
        var factor=1.0;
        if geometry.w>0.0{
            let d=max(0.0,distance(geometry.xy,p)-geometry.z)/geometry.w;
            factor=max(1.0-d,0.0);
            if energy.w==1.0{factor*=factor;}
            if energy.w==2.0{factor=1.0/(1.0+d);}
        }
        var visibility=1.0;
        for(var j=0u;j<blockers;j++){
            let obstacle=styles[base+1u+j];
            let delta=obstacle.xy-p;
            if geometry.w==0.0 {
                let ambient=styles[base];
                if ambient.x>0.0 {
                    let proximity=clamp(1.0-(length(delta)-obstacle.z)/ambient.x,0.0,1.0);
                    visibility=min(visibility,1.0-ambient.y*proximity);
                }
            }else{
                let ray=geometry.xy-p;
                let size=length(ray);
                if size<=geometry.z {continue;}
                let axis=ray/size;
                let t=clamp(dot(delta,axis),0.0,size-geometry.z);
                let gap=length(delta-axis*t)-obstacle.z;
                let penumbra=header.w*t/size;
                if penumbra>0.0 {visibility=min(visibility,smoothstep(-penumbra,penumbra,gap));}
                else if gap<0.0 {visibility=0.0;}
            }
        }
        let contribution=energy.rgb*(factor*visibility);
        if header.y==0.0{sum+=contribution;}
        else{sum=max(sum,contribution);}
        if i+1u==end {
            if header.y==0.0 {total+=sum*surface;}
            else {total=max(total,sum*surface);}
            sum=vec3(0.0);
        }
    }
    return total;
}
