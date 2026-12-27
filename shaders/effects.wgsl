// One premultiplied HDR layer. Emissive particles leave target alpha (depth) intact.
@group(0) @binding(0) var<uniform> g:Globals;
struct Vary{
    @builtin(position) clip:vec4f,
    @location(0) tint:vec4f,@location(1) local:vec2f,
    @location(2) @interpolate(flat) kind:u32,
    @location(3) delta:vec3f,
}
@vertex fn vs(@location(0) pos:vec3f,@location(1) tint:vec4f,@location(2) local:vec2f,@location(3) kind:u32)->Vary{
    var v:Vary;
    v.clip=g.vp*vec4f(pos-g.eye.xyz,1.);
    v.tint=tint;v.local=local;v.kind=kind;v.delta=pos-g.eye.xyz;
    return v;
}
// Project a column into its vertical plane, then integrate the swirling
// density along the actual view ray. The optical depth and visible side of
// the funnel change continuously as the camera rounds it.
fn spout(v:Vary)->vec4f{
    let h=v.tint.w;
    let q=(v.delta+g.eye.xyz-v.tint.xyz)/h;
    let view=normalize(v.delta);
    let range=length(v.delta);
    let falloff=1.-smoothstep(1870.,4390.,range);
    let sun=g.sun.xyz;
    let seed=v.tint.x*.0137+v.tint.z*.027;
    let t=g.eye.w*.53+seed;
    let y=sat(q.y);
    let skirt=exp(-y*19.);
    let rim=.023+.122*y*y+skirt*.064;
    let wind=vec2f(.096*y+.026*sin(y*8.+t*.135),.041*sin(y*8.+seed+t*.18))*(.32+.63*y);
    let offset=q.xz-wind;
    let near=dot(offset,view.xz)/max(.015,dot(view.xz,view.xz));
    let lateral=length(offset-near*view.xz);
    if lateral>rim*1.87{return vec4f(0.);}
    var coverage=.0;
    var light=.0;
    let count=select(7,13,g.weather.w>.5);
    let noise=hash21(floor(v.clip.xy))-.5;
    for(var i=0;i<count;i++){
        let pos=(f32(i)+.5+noise*.45)/f32(count);
        let u=q+view*((pos-.5)*rim*3.21-near);
        let r=u.xz-wind;
        let radius=length(r)/rim;
        let unit=r/max(length(r),.001);
        let trail=atan2(unit.y,unit.x)+t*1.47-u.y*17.1+radius*.69;
        let f=vec2f(sin(trail),cos(trail));
        let billow=vnoise(f*2.13+vec2f(u.y*11.-t*.613,u.y*5.5)+seed);
        let curl=vnoise(f*6.21+vec2f(radius*2.74+billow,u.y*21.-t)*1.4+seed);
        let vorticity=.566*billow+.434*curl;
        let band=.968+.94*(vorticity-.5);
        let wet=1.-smoothstep(.18,1.64,radius/band);
        let radial=smoothstep(.03,.73,abs(radius));
        let extinction=wet*(.29+.91*vorticity);
        let opacity=1.-exp(-extinction*7.96/f32(count));
        let facing=dot(unit,sun.xz)*.44+.5;
        let diffuse=.17+.91*radial*facing+.33*(curl-.52);
        let transmit=(1.-coverage)*opacity;
        light+=transmit*diffuse;
        coverage+=transmit;
    }
    let fade=smoothstep(.0,.031,y+.01)*(1.-smoothstep(.613,1.,y))*(1.-smoothstep(.71,1.,abs(v.local.x)));
    let overcast=mix(vec3f(.004,.013,.029),vec3f(.036,.061,.077),select(.0,1.,g.sun.w>1.));
    let scatter=mix(vec3f(.027,.048,.079),vec3f(.18,.244,.286),select(.0,1.,g.sun.w>1.));
    let color=overcast*coverage+scatter*(light+.37*coverage*skirt)+vec3f(.034,.058,.13)*g.sampling.w*coverage;
    return vec4f(color,coverage)*falloff*fade;
}

@fragment fn fs(v:Vary)->@location(0) vec4f{
    let p=v.local;
    let d=dot(p,p);
    let c=v.tint;
    // Each physical panel has a bevelled steel surround and two raised
    // chevrons. Emissive strips stay legible in a tunnel or direct sunlight.
    if v.kind==19u{
        let q=abs(p);
        let side=1.-smoothstep(.922,.986,q.x);
        let seam=1.-smoothstep(.825,.94,q.y);
        let edge=smoothstep(.67,.75,q.y)*(1.-smoothstep(.81,.84,q.y));
        let plate=vec3f(.012,.021,.037)+vec3f(.051,.044,.053)*sat(p.y+.6);
        let hatch=step(.54,fract(p.x*4.65+p.y*1.07))*smoothstep(.44,.52,q.x);
        let arrow=abs(abs(p.y+q.x*1.28-.18)-.37);
        let light=(1.-smoothstep(.101,.171,arrow))*(1.-smoothstep(.38,.49,q.x));
        let hot=vec3f(3.2,2.77,1.88)*light;
        let core=c.rgb*(.141+.38*hatch+p.y*.028)+hot;
        let rgb=mix(plate,core,side*seam)+edge*side*c.rgb*.39;
        return vec4f(rgb*c.a,c.a);
    }
    if v.kind==20u||v.kind==21u{
        let box=abs(p);
        let outline=max(max(box.x,box.y),.658*(box.x+box.y));
        let border=1.-smoothstep(.046,.074,abs(outline-.83));
        let shape=1.-smoothstep(.915,.96,outline);
        let blade=abs(abs(p.y+box.x*.797-.172)-.235);
        let arrow=(1.-smoothstep(.079,.129,blade))*(1.-smoothstep(.43,.523,box.x));
        let dash=step(.1,abs(p.x))*step(abs(p.y),.47)*step(abs(p.x),.31);
        let ink=select(dash,arrow,v.kind==20u);
        let rgb=vec3f(.009,.012,.026)+c.rgb*(border*.81+ink)+vec3f(.79*ink);
        let alpha=c.a*shape;
        return vec4f(rgb*alpha,alpha);
    }
    if v.kind==16u{
        let r=sqrt(d);
        let ring=1.-smoothstep(.014,.051,abs(r-.842));
        let cut=smoothstep(.035,.157,abs(p.x))*smoothstep(.031,.112,abs(p.y));
        let edge=abs(p.x)+abs(p.y)*.257;
        let blade=smoothstep(.81,.846,edge)*(1.-smoothstep(.87,.904,edge))*(1.-smoothstep(.24,.41,abs(p.y)));
        let alpha=(1.-smoothstep(.25,.87,r))*.77*c.a;
        let k=(ring*cut*.67+blade+exp(-abs(r-.821)*14.)*.107)*c.a;
        return vec4f(c.rgb*k,alpha);
    }
    if v.kind==17u{
        let glow=1.-smoothstep(.53,1.,abs(p.y));
        let edge=1.-smoothstep(.76,1.,abs(p.x));
        return vec4f(c.rgb*glow*edge*c.a,.92*glow*edge*c.a);
    }
    if v.kind==18u{
        let r=sqrt(d);
        let arc=clamp((.97-r)*22.,0.,1.)*smoothstep(.64,.954,r);
        let outer=1.-smoothstep(.007,.032,abs(r-.931));
        let inner=1.-smoothstep(.011,.052,abs(r-.661));
        let slice=.79+.21*sin(p.x*31.+p.y*49.);
        return vec4f(c.rgb*c.a*slice*(outer+inner*.225+arc*.423),0.);
    }
    if v.kind==13u{return spout(v);}
    if v.kind==15u{
        let t=p.x*.5+.5;
        let mask=exp(-4.*p.y*p.y)*(1.-smoothstep(.01,.965,t));
        let k=mix(.58,1.,vnoise(v.delta.xz*.032+g.eye.w*.137));
        return vec4f(c.rgb*(k*mask*c.a),0.);
    }
    if v.kind==14u{
        let t=c.x;
        let q=p*vec2f(4.3,5.81)-vec2f(0.,t*7.6);
        let noise=.64*vnoise(q)+.26*vnoise(q*2.2+vec2f(t*1.9,0.))+.1*vnoise(q*4.21);
        let y=(p.y+.811)*.576;
        let wobble=(vnoise(vec2f(p.y*2.73-t*3.2,t*1.7))-.5)*.84*y;
        let wall=1.-smoothstep(.22,.69,abs(p.x+wobble)+.21*y);
        let hot=wall*smoothstep(-.14,.15,y)*(1.31-y)+noise*.76-.53;
        let w=smoothstep(.073,.447,hot)*(1.-smoothstep(.79,.97,abs(p.x)))*(1.-smoothstep(.77,1.,y));
        let tint=mix(vec3f(1.,.092,.004),vec3f(1.,.912,.31),smoothstep(.13,1.08,hot));
        return vec4f(tint*(w*c.a),0.);
    }
    if v.kind==0u {
        let mask=exp(-p.y*p.y*7.)*sat((1.+p.x)*1.1)*(1.-smoothstep(.81,1.,p.x));
        return vec4f(c.rgb*(mask*c.a),0.);
    }
    if v.kind==1u {
        let k=max(0.,1.-d);
        return vec4f(c.rgb*(k*k*k*c.a),0.);
    }
    if v.kind==2u {
        let n=vnoise((p+vec2f(4.1,2.5))*4.7)+vnoise(p*13.4)*.38;
        let k=sat(1.-d*1.18+(.5-n)*.37);
        let alpha=k*k*c.a*(.53+.53*n);
        return vec4f(c.rgb*alpha,alpha);
    }
    if v.kind==3u {
        let edge=1.-smoothstep(.62,1.,abs(p.x));
        let line=abs(p.y+.71*abs(p.x)-.21);
        let arrow=1.-smoothstep(.155,.215,line);
        let alpha=c.a*edge*(arrow*.81+.19);
        return vec4f(c.rgb*alpha,alpha);
    }
    if v.kind==4u {
        let t=c.a*(1.-smoothstep(.74,1.,abs(p.x)))*(.68+vnoise(p*vec2f(18.,1.))*.39);
        return vec4f(c.rgb*t,t);
    }
    if v.kind==6u{
        let alpha=(1.-smoothstep(.17,1.,d))*c.a;
        return vec4f(c.rgb*alpha,alpha*.86);
    }
    if v.kind==7u{
        let q=floor(vec2f(p.x*19.,p.y*1.5+.5));
        let pat=step(.5,fract(.5*(q.x+q.y)));
        let rgb=mix(vec3f(.009,.012,.017),c.rgb*.64,pat);
        return vec4f(rgb*c.a,c.a);
    }
    if v.kind==8u{
        let a=c.a*(1.-smoothstep(.226,.316,abs(p.x+1.1*abs(p.y)-.51)));
        return vec4f(c.rgb*a,a);
    }
    if v.kind==9u {
        return vec4f(c.rgb*(c.a*exp(-p.y*p.y*5.)),0.);
    }
    if v.kind==10u {
        let u=p.x*.5+.5;
        let ripples=vnoise(vec2f(p.x*7.+22.*g.eye.w,p.y*5.));
        let radius=abs(p.y+.24*(ripples-.5)*(1.-u));
        let lobe=.48+.47*cos(31.*u+g.eye.w*3.1);
        let shape=sat((1.03-u*.55)*u*2.43);
        let column=exp(-radius*radius*(5.+4.*lobe));
        let gain=column*shape*(.35+u*.65+.53*lobe)*(.49+1.05*ripples);
        let white=exp(-radius*radius*17.)*pow(u,2.)*1.84;
        return vec4f((c.rgb*gain+vec3f(white*3.1))*c.a,0.);
    }
    if v.kind==11u {
        let band=1.-smoothstep(.0,.13,abs(d-.82));
        return vec4f(c.rgb*(band*c.a),0.);
    }
    // Rotating power-cell beacon. Keep its silhouette dark against the sky.
    if v.kind==12u{
        let h=max(abs(p.y),dot(abs(p),vec2f(.866,.5)));
        let band=(1.-smoothstep(.032,.061,abs(h-.81)));
        let inner=(1.-smoothstep(.015,.034,abs(h-.67)));
        let stroke=step(.0,p.y)*step(abs(p.x-p.y*.68+.12),.165+.095*p.y)*step(p.y,.49)
            +step(p.y,.0)*step(abs(p.x-p.y*.68-.065),.15+.173*p.y)*step(-.56,p.y);
        let lightning=max(stroke,step(abs(p.x-p.y*.6),.32)*step(abs(p.y),.098));
        let shape=1.-smoothstep(.89,.932,h);
        let present=sat(band+inner*.41+lightning);
        let rgb=mix(vec3f(.005,.012,.031),c.rgb,present)+vec3f(lightning)*1.2;
        let alpha=c.a*shape*(.88+.12*present);
        return vec4f(rgb*alpha,alpha);
    }
    return vec4f(c.rgb*c.a,c.a);
}
