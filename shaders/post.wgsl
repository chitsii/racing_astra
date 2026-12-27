@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var hdr: texture_2d_array<f32>;
@group(0) @binding(2) var bloom: texture_2d_array<f32>;
@group(0) @binding(3) var s: sampler;
@group(0) @binding(4) var air: texture_2d_array<f32>;
@group(0) @binding(6) var rearView: texture_2d_array<f32>;
struct S { @builtin(position) pos: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> S {
  let p = vec2f(f32(i&1u)*2.0, f32(i>>1u)*2.0); var o: S; o.pos = vec4f(p.x*2.0-1.0, 1.0-p.y*2.0, 0.0, 1.0); o.uv = p; return o;
}
// AgX 近似（強い光が自然に白へ抜ける）
fn agx(c0: vec3f) -> vec3f {
  let m = mat3x3f(0.842479062253094,0.0423282422610123,0.0423756549057051, 0.0784335999999992,0.878468636469772,0.0784336, 0.0792237451477643,0.0791661274605434,0.879142973793104);
  var c = m*max(c0, vec3f(1e-6));
  c = clamp((log2(max(c,vec3f(1e-10)))+12.47393)/(4.026069+12.47393), vec3f(0.0), vec3f(1.0));
  let x2 = c*c; let x4 = x2*x2;
  c = 15.5*x4*x2-40.14*x4*c+31.96*x4-6.868*x2*c+0.4298*x2+0.1191*c-0.00232;
  let l = dot(c, vec3f(0.2126,0.7152,0.0722));
  c = l+1.22*(pow(max(c,vec3f(0.0)), vec3f(1.12))-l);
  let i = mat3x3f(1.19687900512017,-0.0528968517574562,-0.0529716355144438, -0.0980208811401368,1.15190312990417,-0.0980434501171241, -0.0990297440797205,-0.0989611768448433,1.15107367264116);
  return clamp(i*c, vec3f(0.0), vec3f(1.0));
}
@group(0) @binding(5) var gbuffer:texture_2d_array<f32>;
fn clip_uv(uv:vec2f)->vec2f{return clamp(uv,vec2f(.0003),vec2f(.9997));}
fn unproject(uv:vec2f)->vec3f {
    let ray=g.ivp*vec4f(uv.x*2.-1.,1.-uv.y*2.,.5,1.);
    return normalize(ray.xyz);
}
fn project(p:vec3f)->vec2f{
    let h=g.vp*vec4f(p,1.);
    return h.xy*vec2f(.5,-.5)/max(.01,h.w)+.5;
}
fn raw(uv:vec2f)->vec4f{return textureSampleLevel(hdr,s,clip_uv(uv),0,0.);}
fn depth(uv:vec2f)->f32{
    return textureLoad(hdr,vec2i(clip_uv(uv)*vec2f(textureDimensions(hdr))),0,0).a*1000.;
}
fn normal(v:vec2f)->vec3f{
    let q=v*2.-1.;let y=1.-abs(q.x)-abs(q.y);
    let a=select(q,(1.-abs(q.yx))*select(vec2f(-1.),vec2f(1.),q>=vec2f(0.)),y<0.);
    return normalize(vec3f(a.x,y,a.y));
}
fn screen_ao(uv:vec2f,p:vec3f,n:vec3f,dist:f32)->f32{
    let rotation=fract(dot(floor(uv*g.res.xy),vec2f(.75487767,.569840296)))*6.283185;
    let cs=cos(rotation);let sn=sin(rotation);
    var dir=vec2f(cs,sn);
    let rad=min(.8,.18+dist*.029);
    let pixels=clamp(g.res.y*rad/dist,3.,54.);
    var sum=0.;
    for(var i=0;i<8;i++){
        let k=f32(i)*.125+.075;
        let offset=dir*(k*pixels)/g.res.xy;
        let at=uv+offset;
        let delta=unproject(at)*depth(at)-p;
        let len=max(.001,length(delta));
        let a=max(0.,dot(n,delta)/len-.12-.005/len);
        sum+=a*sat(1.-len/rad);
        dir=vec2f(-dir.x*.73737-dir.y*.67549,dir.x*.67549-dir.y*.73737);
    }
    return 1.-min(.55,sum*.208)*(1.-smoothstep(30.,70.,dist));
}
fn wet_road(uv:vec2f,p:vec3f,n:vec3f,wet:f32,col:vec3f)->vec3f{
    let dir=normalize(p);
    let ray=reflect(dir,n);
    if ray.y<-.18||dot(ray,g.forward.xyz)<.14{return col;}
    let r=1.-sat(dot(-dir,n));
    var t=.24;
    var next=.0;
    var previous=.0;
    var hit=vec2f(0.);
    var valid=0.;
    for (var i=0;i<23;i++){
        t=t*1.172+.18;
        let point=p+ray*t;
        let coord=project(point);
        if any(coord<vec2f(.001))||any(coord>vec2f(.999)){break;}
        let diff=length(point)-depth(coord);
        if diff>.036&&diff<.43+t*.19{
            hit=coord;next=t;valid=1.;
            break;
        }
        previous=t;
    }
    if valid<.5{return col;}
    for (var i=0;i<4;i++){
        let at=.5*(previous+next);
        let point=p+ray*at;
        let coord=project(point);
        if length(point)<depth(coord){previous=at;}else{next=at;hit=coord;}
    }
    let gap=abs(length(p+ray*next)-depth(hit));
    let edge=min(hit,1.-hit);
    let near=smoothstep(.025,.14,min(edge.x,edge.y));
    let lod=clamp(log2(1.+next*.3)+(1.-wet)*3.-1.,0.,4.);
    let reflectance=mix(raw(hit).rgb,textureSampleLevel(bloom,s,hit,0,lod).rgb,.37+.56*(1.-wet));
    let w=near*sat(1.-gap/(.39+.116*next))*sat((wet-.31)*1.78)*(.13+.72*r*r*r);
    return mix(col,reflectance*.79+col*.19,w);
}
fn flow_blur(src:vec3f,uv:vec2f,p:vec3f,dist:f32,mask:f32)->vec3f{
    let shutter=(.0068+.003*g.lens.z)*g.lens.x;
    var delta=g.velocity.xyz*shutter;
    let rate=g.velocity.w*shutter;
    delta+=vec3f(-p.z,0.,p.x)*rate;
    let q=project(p+delta)-uv;
    let radius=min(.06,length(q));
    let flow=q*(radius/max(.0001,length(q)));
    let strength=smoothstep(.5,4.,radius*g.res.x);
    if strength<=.001||mask>.8{return src;}
    let n=select(5,9,g.weather.w>.5);
    var c=src;var mass=1.;
    for(var i=0;i<n;i++){
        let offset=(f32(i)+.5)/f32(n)-.5;
        let sample_at=clip_uv(uv+flow*offset);
        let cell=raw(sample_at);
        let dd=cell.a*1000.;
        let w=sat(1.-abs(dd-dist)/(.75+dist*.48));
        c+=min(cell.rgb,vec3f(26.))*w;mass+=w;
    }
    return mix(src,c/mass,.87*strength*select(1.,.29,mask>.5));
}
fn bokeh(src:vec3f,uv:vec2f,dist:f32)->vec3f{
    let defocus=sat(abs(1.-g.clock.w/max(.015,dist))-.105);
    let radius=defocus*g.clock.z*(g.res.y*.0147);
    if radius<.53{return src;}
    let seed=hash21(uv*g.res.xy)*6.28;
    var dir=vec2f(cos(seed),sin(seed));
    let amount=select(15,35,g.clock.z>.69);
    var col=src;var total=1.;
    for(var i=0;i<amount;i++){
        let k=(f32(i)+.5)/f32(amount);
        let cell=raw(uv+dir*(sqrt(k)*radius)/g.res.xy);
        let d=cell.a*1000.;
        let occlusion=select(.07,1.,d>=min(dist,g.clock.w)*.85);
        let highlight=1.+.35*min(length(cell.rgb),22.);
        let w=occlusion*highlight;col+=min(cell.rgb,vec3f(92.))*w;
        total+=w;
        dir=vec2f(-dir.x*.73737-dir.y*.67549,dir.x*.67549-dir.y*.73737);
    }
    return mix(src,col/total,smoothstep(.4,2.8,radius));
}
fn glow(uv:vec2f)->vec3f{
    var b=vec3f(0.);
    let levels=select(4,7,g.weather.w>.5);
    for (var i=1;i<=levels;i++){
        let spacing=.78/vec2f(textureDimensions(bloom,i));
        var layer=vec3f(0.);
        for (var j=0;j<4;j++){
            let shift=vec2f(f32(j&1),f32(j>>1))*2.-1.;
            layer+=textureSampleLevel(bloom,s,clip_uv(uv+shift*spacing),0,f32(i)).rgb;
        }
        b+=layer*.25;
    }
    return b/f32(levels);
}
fn glare(uv:vec2f)->vec3f{
    if dot(g.sun.xyz,g.forward.xyz)<.27||g.wave.w>.5||g.sun.w<1.{return vec3f(0.);}
    let pos=project(g.sun.xyz);
    if any(pos<vec2f(0.))||any(pos>vec2f(1.)){return vec3f(0.);}
    let size=vec2f(g.res.x/g.res.y,1.);
    var k=0.;
    for(var j=0;j<8;j++){
        let angle=f32(j)*.7854;
        let at=pos+vec2f(cos(angle),sin(angle))*.003/size;
        k+=smoothstep(4500.,19000.,depth(at))*.125;
    }
    if k<.01{return vec3f(0.);}
    let cl=textureSampleLevel(air,s,pos,0,0.).a;
    let p=(uv-pos)*size;
    let radial=(pos-.5)*size;
    let halo=exp(-length(p)*6.)*.33+exp(-length(p)*45.)*.83;
    let edge=exp(-abs(p.y)*176.)*exp(-abs(p.x)*6.2)*.27;
    let ghost=length(p+radial*1.69);
    let secondary=length(p+radial*.77);
    let iris=sat(.5-abs(ghost-.118)*55.)+sat(.07-ghost*.38);
    let b=vec3f(1.,.647,.32)*(halo+edge)+vec3f(.11,.42,.43)*iris+vec3f(.9,.41,.11)*sat(.23-secondary*3.8);
    return b*(k*cl*.59);
}
fn droplets(at:vec2f,freq:f32)->vec3f{
    let speed=g.weather.z;
    let t=g.eye.w*.6;
    let q=vec2f(at.x,at.y-.066*t)*freq;
    let cell=vec2i(floor(q));
    let n=hash22(bitcast<vec2u>(cell));
    let seed=fract(n.y*173.);
    let phase=fract(t*(1.1+.6*seed)+n.x*27.);
    let gate=smoothstep(.05,.15,phase)*(1.-smoothstep(.66,1.,phase))*step(.882,seed);
    let rad=.046+.114*n.x;
    var p=(fract(q)-mix(vec2f(.25),vec2f(.75),n))/rad;
    p.y*=.72;
    let r=length(p);
    let droplet=(1.-smoothstep(.65,1.,r))*gate;
    let rim=(1.-smoothstep(.0,.27,abs(r-.79)))*gate;
    return vec3f(p*droplet,.5*rim+.34*droplet);
}
// A few fast, lens-fixed streaks leave the central driving area and cockpit clear.
fn velocity_rays(uv:vec2f,strength:f32)->vec3f{
    let q=(uv-vec2f(.5,.444))*vec2f(g.res.x/g.res.y,1.);
    let radius=length(q);
    let fade=smoothstep(.48,.96,radius);
    if fade<=.001{return vec3f(0.);}
    let angle=(atan2(q.y,q.x)+3.14159265)*40.743665;
    let rnd=hash22(vec2u(u32(angle),171u));
    let dist=abs(fract(angle)-(.08+.84*rnd.x));
    let stroke=1.-smoothstep(.005,.067,dist);
    let head=fract(g.eye.w*(1.17+1.56*rnd.x)+rnd.y)*1.42+.24;
    let d=radius-head;
    let envelope=smoothstep(-.38,.0,d)*(1.-smoothstep(.0,.061,d));
    let color=mix(vec3f(.39,.77,1.),vec3f(1.,.81,.61),step(.71,rnd.y));
    let scale=(.24+1.12*rnd.y)*sat((rnd.x-.22)*4.);
    let glare=vec3f(.006,.019,.041)*fade;
    return (glare+color*(scale*stroke*envelope))*fade*strength;
}
@fragment fn fs(v:S)->@location(0) vec4f{
    let dim=vec2f(textureDimensions(hdr));
    var uv=v.uv;
    var drop=vec3f(0.);
    let wet_lens=max(step(.7,g.weather.x),g.sampling.z);
    if wet_lens>.025&&g.clock.z<=.001{
        if g.lens.w==2.&&g.weather.x>.7{
            let film=textureLoad(gbuffer,vec2i(uv*dim),0,0);
            if abs(film.w-.875)<.01{drop=vec3f((film.xy-.5)*1.66,film.z);}
        }else{
            let local=(uv-.5)*vec2f(g.res.x/g.res.y,1.);
            if g.clock.y!=4.{drop=(droplets(local,17.)+droplets(local,42.))*(.45+.55*smoothstep(.13,.48,length(local)));}
        }
        drop*=wet_lens;
        uv=clip_uv(uv-drop.xy*.022);
    }
    let pt=vec2i(uv*dim);
    let center=textureLoad(hdr,pt,0,0);
    let dist=max(.01,center.a*1000.);
    var mask=textureLoad(gbuffer,pt,0,0);
    if abs(mask.w-.875)<.01{mask=vec4f(.5,.5,0.,0.);}
    let n=normal(mask.xy);
    let p=unproject(uv)*dist;
    var c=center.rgb;
    if dim.x>g.res.x*1.9{
        let o=vec2i(uv*g.res.xy)*2;
        var sum=vec3f(0.);var w=0.;
        for(var y=0;y<2;y++){for(var x=0;x<2;x++){
            let t=min(textureLoad(hdr,o+vec2i(x,y),0,0).rgb,vec3f(410.));
            let k=1./(1.+g.misc.x*max(t.x,max(t.y,t.z)));
            sum+=t*k;w+=k;
        }}
        c=sum/w;
    }else if dim.x<g.res.x-.5{c=raw(uv).rgb;}
    if any(g.sampling.xy!=vec2f(0.)){
        let px=1./dim;
        let n=raw(uv+vec2f(0.,px.y)).rgb;
        let d=raw(uv-vec2f(0.,px.y)).rgb;
        let e=raw(uv+vec2f(px.x,0.)).rgb;
        let w=raw(uv-vec2f(px.x,0.)).rgb;
        let sharp=c-(n+d+e+w)*.25;
        let limit=.39*c+vec3f(.009);
        c=max(vec3f(.0),c+clamp(sharp*.349,-limit,limit));
    }
    if g.clock.y<0.&&abs(mask.w-.31)<.01{
        let px=(1.+mask.z*g.res.y*.012)/g.res.xy;
        var sum=vec3f(0.);
        for(var j=0;j<14;j++){
            let a=f32(j)*2.4;
            sum+=raw(uv+vec2f(cos(a),sin(a))*sqrt(f32(j)/14.)*px).rgb;
        }
        c=mix(c,sum/14.,.84);
    }else if g.weather.w>.5&&dist<70.&&mask.w>.1{
        let ao=screen_ao(uv,p,n,dist);
        c*=ao;
        if mask.z>.31&&n.y>.72{c=wet_road(uv,p,n,mask.z,c);}
    }
    if g.clock.z>0.{c=bokeh(c,uv,dist);}
    else if g.lens.x>.001&&g.weather.z>8.&&dist<450.&&mask.w<.85{
        c=flow_blur(c,uv,p,dist,mask.w);
    }
    var cl=textureLoad(air,vec2i(uv*g.res.xy),0,0);
    if dist>1800.&&cl.a<.998{
        let t=vec2f(.94)/g.res.xy;
        cl=cl*.32+.17*(
            textureSampleLevel(air,s,clip_uv(uv+t),0,0.)+textureSampleLevel(air,s,clip_uv(uv-t),0,0.)
           +textureSampleLevel(air,s,clip_uv(uv+t*vec2f(-1.,1.)),0,0.)+textureSampleLevel(air,s,clip_uv(uv+t*vec2f(1.,-1.)),0,0.));
    }
    c=c*cl.a+cl.rgb;
    let b=glow(uv)*cl.a+cl.rgb;
    c=(mix(c,b,.048)+max(b-.92,vec3f(0.))*.112)*g.misc.x;
    if g.clock.y>=0.{c+=glare(uv);}
    let q=uv-.5;c*=1.-.58*dot(q,q);
    c+=drop.z*vec3f(.12,.156,.236);
    if g.lens.x>0.&&g.lens.z>.006&&g.weather.z>24.&&g.clock.z<=.001&&g.lens.w>=0.&&g.lens.w!=2.{
        let speed=smoothstep(24.,82.,g.weather.z);
        let strength=g.lens.x*g.lens.z*speed*select(.29,.67,g.clock.y>=6.);
        c+=velocity_rays(uv,strength);
    }
    var out=agx(c);
    out=mix(out,out*out*(3.-2.*out),.112);
    out+=vec3f(-.008,.002,.013)*sat(1.-dot(out,vec3f(.28,.57,.15))*2.);
    if g.lens.y>.5{
        let scale=min(g.res.x/1700.,g.res.y/1080.);
        let d=(v.pos.xy-vec2f(g.res.x*.5,0.))/scale-vec2f(0.,89.);
        let b=abs(d)-vec2f(244.,52.)+vec2f(9.);
        let border=length(max(b,vec2f(0.)))+min(0.,max(b.x,b.y))-9.;
        if border<9.{
            let uv2=clamp(d/vec2f(-488.,104.)+.5,vec2f(.002),vec2f(.998));
            let scene=textureSampleLevel(rearView,s,uv2,0,0.);
            let vignette=1.-.34*dot(uv2-.5,uv2-.5);
            var rear=agx(max(vec3f(.0),scene.rgb*g.misc.x*1.12))*vignette;
            rear=mix(rear,vec3f(.135,.201,.24),.061);
            let rim=mix(vec3f(.011,.014,.017),vec3f(.14,.16,.17),smoothstep(3.5,5.,border));
            out=mix(mix(rear,rim,smoothstep(-1.,.77,border)),out,smoothstep(5.,7.,border));
        }
    }
    out+=(hash22(vec2u(v.pos.xy)+vec2u(u32(g.eye.w*60.)*131u)).x-.5)*.007;
    return vec4f(out,1.);
}
