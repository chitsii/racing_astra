// Reconstruct at pixel centers in an unjittered camera. The history keeps
// linear HDR light and the current distance in kilometres in its alpha channel.
struct Previous {
    vp:mat4x4f,
    shift:vec4f,
    settings:vec4f,
    models:array<mat4x4f,8>
}
@group(0) @binding(0) var<uniform> g:Globals;
@group(0) @binding(1) var<uniform> last:Previous;
@group(0) @binding(2) var color:texture_2d_array<f32>;
@group(0) @binding(3) var history:texture_2d_array<f32>;
@group(0) @binding(4) var geometry:texture_2d_array<f32>;
@group(0) @binding(5) var linearClamp:sampler;
@group(0) @binding(6) var resolved:texture_storage_2d_array<rgba16float,write>;

// Compress highlights and clip luma and chroma independently. A single
// specular glint must not raise the red channel of an entire neighborhood.
fn encode(c:vec3f)->vec3f{
    let y=dot(c,vec3f(.25,.5,.25));
    return vec3f(y,(c.r-c.b)*.5,c.g-y)/(1.+y);
}
fn decode(t:vec3f)->vec3f{
    let y=t.x-t.z;
    return max(vec3f(0.),vec3f(y+t.y,t.x+t.z,y-t.y)/max(.00002,1.-t.x));
}
fn priorColor(xy:vec2f,dim:vec2f)->vec3f{
    let uv=clamp(xy,vec2f(.5),dim-.5)/dim;
    return encode(textureSampleLevel(history,linearClamp,uv,0,0.).rgb);
}
// A five-fetch reconstruction of the central Catmull-Rom cross. Refiltering
// the moving image with only bilinear interpolation quickly erases lettering.
fn reconstruct(uv:vec2f,dim:vec2f)->vec4f{
    let pos=uv*dim;
    let base=floor(pos-.5)+.5;
    let t=pos-base;
    let a=t*(-.5+t*(1.-.5*t));
    let b=1.+t*t*(-2.5+1.5*t);
    let c=t*(.5+t*(2.-1.5*t));
    let d=t*t*(.5*t-.5);
    let bc=b+c;
    let mid=base+c/bc;
    let center=textureSampleLevel(history,linearClamp,mid/dim,0,0.);
    let along=priorColor(vec2f(base.x-1.,mid.y),dim)*a.x+priorColor(vec2f(base.x+2.,mid.y),dim)*d.x;
    let across=priorColor(vec2f(mid.x,base.y-1.),dim)*a.y+priorColor(vec2f(mid.x,base.y+2.),dim)*d.y;
    let sum=along*bc.y+across*bc.x+encode(center.rgb)*bc.x*bc.y;
    return vec4f(sum/(bc.x+bc.y-bc.x*bc.y),center.a);
}
@compute @workgroup_size(8,8)
fn resolve(@builtin(global_invocation_id) thread:vec3u){
    let size=vec2i(textureDimensions(color));
    let xy=vec2i(thread.xy);
    if any(xy>=size){return;}
    let src=textureLoad(color,xy,0,0);
    if last.settings.x==0.{
        textureStore(resolved,xy,0,src);
        return;
    }
    let dim=vec2f(size);
    let uv=(vec2f(xy)+.5)/dim;
    let ndc=vec2f(2.,-2.)*(uv-.5)+g.sampling.xy;
    let ray=normalize((g.ivp*vec4f(ndc,.5,1.)).xyz);
    let pos=ray*min(src.a*1000.,90000.);
    let id=textureLoad(geometry,xy,0,0).w;
    let own=id>.95;
    let car=own||(id>.52&&id<.81);
    let film=abs(id-.875)<.01;
    var prev=pos+last.shift.xyz;
    if car {
        let index=select(u32(clamp(round((id-.55)*40.),0.,7.)),u32(last.shift.w),own);
        prev=(last.models[index]*vec4f(pos,1.)).xyz;
    }
    let h=last.vp*vec4f(prev,1.);
    let oldUV=h.xy*vec2f(.5,-.5)/max(.0001,h.w)+.5;
    let margin=vec2f(.51)/dim;
    if h.w<=.001||any(oldUV<=margin)||any(oldUV>=1.-margin) {
        textureStore(resolved,xy,0,src);
        return;
    }
    let old=reconstruct(oldUV,dim);
    let expected=select(length(prev)*.001,src.a,src.a>=9000.);
    let motion=length((oldUV-uv)*dim);
    let subsample=g.sampling.xy*dim*vec2f(.5,-.5);
    var filtered=vec3f(0.);var weight=0.;
    var minValue=vec3f(10.);var maxValue=vec3f(-10.);
    var mean=vec3f(0.);var mean2=vec3f(0.);
    for(var j=-1;j<=1;j++){
        for(var i=-1;i<=1;i++){
            let c=textureLoad(color,clamp(xy+vec2i(i,j),vec2i(0),size-1),0,0).rgb;
            let u=encode(max(c,vec3f(0.)));
            let r=vec2f(f32(i),f32(j))-subsample;
            let w=sat(1.-dot(r,r)*.77);
            let tent=w*w*w;
            filtered+=tent*u;weight+=tent;
            minValue=min(minValue,u);
            maxValue=max(maxValue,u);
            mean+=u;mean2+=u*u;
        }
    }
    mean*=1./9.;
    let spread=sqrt(max(vec3f(0.),mean2*(1./9.)-mean*mean));
    let center=encode(max(vec3f(0.),src.rgb));
    let prior=old.rgb;
    let speed=smoothstep(.5,22.,motion);
    let width=mix(1.82,1.14,speed);
    let pad=vec3f(.0013,.0004,.0004);
    let lo=max(minValue,mean-width*spread)-pad;
    let hi=min(maxValue,mean+width*spread)+pad;
    let mid=(hi+lo)*.5;
    let box=max((hi-lo)*.5,pad);
    let rel=(prior-mid)/box;
    let mag=max(1.,max(abs(rel.r),max(abs(rel.g),abs(rel.b))));
    let clipped=mid+(prior-mid)/mag;
    let depthSet=textureGather(3,history,linearClamp,oldUV,0);
    let dz=abs(depthSet-expected);
    let matched=min(min(dz.x,dz.y),min(dz.z,dz.w));
    let closest=mix(matched,abs(expected-old.a),mix(.07,.42,speed));
    let disocclusion=smoothstep(.013,.065,closest/max(.003,expected));
    let reactive=smoothstep(.05,.42,length(prior-clipped));
    let bright=smoothstep(.72,.971,center.x)*smoothstep(.06,.39,abs(center.x-prior.x));
    var confidence=mix(.854,.576,speed);
    confidence*=1.-disocclusion*mix(.18,.866,speed);
    confidence*=1.-max(reactive*.82,bright*.95);
    if film{confidence*=.27;}
    let adjusted=mix(center,filtered/weight,sat(.073+speed*.258+disocclusion*.45));
    let result=min(decode(mix(adjusted,clipped,confidence)),vec3f(61000.));
    textureStore(resolved,xy,0,vec4f(result,src.a));
}
