struct Instance { model:mat4x4f, paint:vec4f, attr:vec4f, extra:vec4f }
struct Lights {
  shadows:array<mat4x4f,3>, center:vec4f, primary:vec4f, cars:array<array<vec4f,3>,9>, flashes:array<vec4f,2>, furnace:array<vec4f,12>
}
@group(0) @binding(0) var<uniform> g:Globals;
@group(0) @binding(1) var<storage,read> instances:array<Instance>;
@group(0) @binding(2) var<uniform> light:Lights;
@group(0) @binding(3) var maps:texture_2d_array<f32>;
@group(0) @binding(4) var rep:sampler;
@group(0) @binding(5) var sky:texture_2d_array<f32>;
@group(0) @binding(6) var smooth_s:sampler;
struct Input {
    @location(0) p:vec3f, @location(1) n:vec3f, @location(2) uv:vec2f,
    @location(3) color:vec4f, @location(4) mat:vec4u,
    @location(5) obj:u32
}
struct Pix {
    @builtin(position) pos:vec4f,
    @location(0) p:vec3f, @location(1) n:vec3f, @location(2) uv:vec2f,
    @location(3) color:vec4f, @location(4) @interpolate(flat) mat:vec4u,
    @location(5) @interpolate(flat) id:u32, @location(6) local:vec3f
}
// Per-car glass coordinates are measured along the screen rather than on the
// 2D image. The armature and the raindrop film use the same swept area.
fn wiper_origin(car:u32,arm:u32)->vec2f{
    if car==0u{return vec2f(-.514,.054);}
    if car==4u{return vec2f(-.387,.044);}
    return select(vec2f(-.571,.057),vec2f(.121,.051),arm==1u);
}
fn canopy(car:u32)->vec4f{
    // The four stations (cowl XY, bow XY) match tools/coachwork.py.
    if car==3u{return vec4f(1.125,.958,.305,1.523);}
    if car==4u{return vec4f(1.292,.766,.078,1.217);}
    return vec4f(.786,.928,-.035,1.38);
}
fn screen_base(car:u32,lateral:f32)->vec2f{
    let z=abs(lateral);
    if car==0u{return vec2f(1.476-.446*z*z,1.027);}
    if car>=3u{
        let span=canopy(car);
        let delta=span.xy-span.zw;
        return vec2f(span.x-.126*z*z,length(delta)/delta.x);
    }
    return select(vec2f(1.208-.142*z,1.169),vec2f(1.076-.142*z,1.108),car==2u);
}
fn screen_height(car:u32,x:f32,z0:f32)->f32{
    let z=abs(z0);
    if car==0u{return 1.15281-.20213*x-.01647*x*x-.01899*z-.06272*z*z+.01788*x*z;}
    if car==1u{return 1.55282-.39353*x-.14229*x*x-.02442*z-.13547*z*z+.03122*x*z;}
    if car>=3u{
        let span=canopy(car);
        let u=(span.x-.126*z*z-x)/(span.x-span.z-.079*z*z);
        return mix(span.y,span.w,u)+.104*u*(1.-u)-.093*z*z;
    }
    return 1.35527-.38904*x-.10126*x*x-.01332*z-.11711*z*z+.02325*x*z;
}
fn sweep_max(car:u32)->f32{return select(1.71,1.598,car==0u||car==4u);}
fn sweep_clock()->f32{return fract(g.eye.w*.789);}
fn sweep_angle(car:u32)->f32{
    let t=min(1.,sweep_clock()/.928);
    return .008+step(.7,g.road.w)*sweep_max(car)*(.5-.5*cos(t*6.283185));
}
fn blade_position(car:u32,q:vec2f)->vec3f{
    let b=screen_base(car,q.x);
    let x=b.x-q.y/b.y;
    return vec3f(x,screen_height(car,x,q.x)+.004,q.x);
}
fn basis_vertex(a:Input)->Pix {
    let model=instances[a.obj].model;
    var v:Pix;v.p=(model*vec4f(a.p,1.)).xyz;
    v.n=(model*vec4f(a.n,0.)).xyz;
    v.uv=a.uv;v.color=a.color;v.mat=a.mat;v.id=a.obj;v.local=a.p;
    if a.mat.x==38u&&(a.obj-1u)%11u==0u{
        // Interpolate between the shoulder frame and the steering-wheel
        // frame. The glove follows the rim while the elbow stays in place.
        let hub=instances[a.obj+2u].model;
        let r=mat3x3f(model[0].xyz,model[1].xyz,model[2].xyz);
        let rotation=mat3x3f(hub[0].xyz,hub[1].xyz,hub[2].xyz)*transpose(r);
        let turned=hub[3].xyz+rotation*(v.p-hub[3].xyz);
        v.p=mix(v.p,turned,a.uv.x);
        v.n=mix(v.n,rotation*v.n,a.uv.x);
    }
    if a.mat.x==36u{
        let car=a.mat.y;
        let t=sweep_angle(car);
        let radial=vec2f(cos(t),sin(t));
        let tangent=vec2f(-radial.y,radial.x);
        let slim=select(1.,.681,car==0u);
        let q=wiper_origin(car,a.mat.z)+a.p.x*radial+a.p.z*slim*tangent;
        let o=blade_position(car,q);
        let x=normalize(blade_position(car,q+radial*.01)-o);
        let z=normalize(blade_position(car,q+tangent*.01)-o);
        let y=normalize(cross(z,x));
        v.local=o+a.p.y*slim*y;
        v.p=(model*vec4f(v.local,1.)).xyz;
        v.n=(model*vec4f(x*a.n.x+y*a.n.y+z*a.n.z,0.)).xyz;
    }
    if a.mat.x==64u{
        let top=min(1.,a.uv.y*1.61);
        let arm=max(0.,a.uv.y-.62);
        let q=a.uv.x+g.eye.w*(4.1+fract(a.uv.x)*1.71);
        let bounce=.054*(sin(q)+.26*sin(2.*q));
        v.p+=vec3f(.038*sin(.78*q),bounce,.023*cos(.78*q))*top;
        v.p+=vec3f(.078*sin(q),.091*sin(q+.39),.039*cos(q))*arm;
    }
    if a.mat.x==17u {
        let wind=sin(3.2*g.eye.w+v.p.x*0.73+v.p.z*.43+v.uv.y*3.)+.39*sin(v.p.z*2.4+v.p.y*6.+g.eye.w*6.1);
        v.p.x+=.131*wind*(1.-v.uv.y);
        v.p.z+=.094*wind*(1.-v.uv.y);
    }
    if a.mat.x==14u {
        let wind=sin(v.p.x*.79+v.p.z*.412+g.eye.w*1.84)+.226*sin(v.p.x*2.3+v.p.z*1.4+g.eye.w*3.92);
        v.p.x+=wind*.053*pow(sat(1.-v.uv.y),2.)*(.6+g.wave.w*1.6);
    }
    return v;
}
fn sky_color(d:vec3f,l:f32)->vec3f{
    let ray=select(vec3f(d.x,max(.003,d.y),d.z),d,g.clock.y==11.);
    return textureSampleLevel(sky,smooth_s,sky_uv(normalize(ray)),0,l).rgb;
}
fn srgb(c:vec3f)->vec3f{return pow(max(c,vec3f(0.)),vec3f(2.2));}
fn tex(k:u32,uv:vec2f)->vec4f{return textureSample(maps,rep,uv,k);}
fn billboard(k:u32,uv:vec2f)->vec3f{
    let q=vec2f(.006+uv.x*.988,(.018+uv.y*.964+f32(k%4u))*.25);
    let base=select(select(select(82u,99u,k>=36u),109u,k>=52u),117u,k>=64u);
    return srgb(textureSample(maps,rep,q,select(base,137u,k>=76u)+k/4u).rgb);
}
fn plant(v:Pix)->vec4f{
    let idx=28u+v.mat.y;
    if v.mat.z==0u{return textureSample(maps,rep,v.uv,idx);}
    let q=vec2f(f32(v.mat.z%2u),f32(v.mat.z/2u));
    return textureSample(maps,rep,(q+v.uv*.997+.0015)*.5,idx+1u);
}
fn mesh_fence(uv:vec2f)->f32{
    let x=vec2f(uv.x+uv.y,uv.y-uv.x)*7.;
    let w=clamp(fwidth(x)*.65,vec2f(.003),vec2f(.29));
    let gaps=smoothstep(vec2f(.037)-w,vec2f(.037)+w,abs(fract(x)-.5));
    return 1.-gaps.x*gaps.y;
}
fn opacity(v:Pix)->f32{
    if v.mat.x==14u {return plant(v).a;}
    if v.mat.x==20u {return mesh_fence(v.uv);}
    return 1.;
}
fn sunlight()->vec3f{
    if g.sun.w<1.{return vec3f(.19,.35,.67)*(1.-1.39*g.wave.w);}
    let ext=exp(-vec3f(5.85,13.53,33.1)*1e-6*6900./max(g.sun.y,.047));
    return ext*(1.-smoothstep(.18,.73,g.wave.w)*.97)*g.sun.w*0.82*(1.-.83*step(.026, g.weather.y)*smoothstep(.53,.99,g.weather.y));
}
