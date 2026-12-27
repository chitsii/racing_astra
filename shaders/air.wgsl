// 雲と、頂上から吹き流される飛沫。rgb=光, a=透過
@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var<storage, read> profile: array<vec4f>;
@group(0) @binding(2) var<storage, read> probe: array<vec4f>;
@group(0) @binding(3) var hdr: texture_2d_array<f32>;
@group(0) @binding(4) var sky: texture_2d_array<f32>;
@group(0) @binding(5) var vol: texture_3d<f32>;
@group(0) @binding(6) var rep3: sampler;
@group(0) @binding(7) var sky_s: sampler;
@group(0) @binding(8) var dst: texture_storage_2d_array<rgba16float, write>;

// 頂上の飛沫。前へ吹かれ、終端速度でゆっくり落ちる
fn spray(p: vec3f) -> f32 {
  if (g.grid.w < 0.5) { return 0.0; }
  let r = ridge(p.z); let foot = g.wave.x+r.y*smoothstep(500.0,9000.0,g.wave.x);
  let top = g.wave.y*r.x; let cx = foot+g.misc.w*r.x;
  let dn = top-p.y; if (dn > 1500.0 || dn < -520.0) { return 0.0; }
  let k = g.wave.y/3000.0; let q = vec3f(p.x+g.misc.y, p.y, p.z+g.misc.z);
  let patchy = smoothstep(0.42,0.72,noise(vec3f(0.3, g.eye.w*0.0011, q.z/5200.0),0.0).z+0.10*g.wave.w);
  if (dn < 0.0) { // 上へ舞う霧
    let w = (p.x-cx+dn*0.9)/(170.0*k+0.6*abs(dn)); let n = noise(vec3f(q.x+g.eye.w*34.0, q.y-g.eye.w*9.0, q.z)/vec3f(900.0,520.0,760.0),0.0);
    return exp(-w*w*2.0)*exp(dn/(170.0*k))*max(n.x*0.7+n.y*0.5-0.52,0.0)*(0.35+patchy)*1.7;
  }
  let face = cx-260.0*k*sat(dn/(200.0*k))-0.44*dn;
  let w = (p.x-face+35.0)/(38.0*k+0.10*dn);
  let fall = noise(vec3f(q.x/900.0, (q.y+g.eye.w*46.0)/2600.0, q.z/330.0),0.0); let fine = noise(vec3f(q.x/300.0,(q.y+g.eye.w*46.0)/760.0,q.z/110.0),0.0);
  return exp(-w*w)*exp(-dn/(430.0*k))*max(fall.x*0.8+fine.y*0.5-0.66,0.0)*patchy*3.6;
}
fn sky_at(d: vec3f, lod: f32) -> vec3f { return textureSampleLevel(sky, sky_s, sky_uv(d), 0, lod).rgb; }
fn hg(m: f32, k: f32) -> f32 { return 0.0796*(1.0-k*k)/pow(1.0+k*k-2.0*k*m, 1.5); }

// A second cloud layer rolls under the racetrack. Evaluate in world space
// to retain parallax even in an inverted camera or a high-speed valley dive.
// Ash plumes advect upwards in world space. The smooth bulges are individual
// buoyant packets that expand on their way from the vent to the cloud layer.
fn ash(p:vec3f,t:f32,seed:f32)->vec2f{
    let z=max(p.y,0.);
    let phase=z*16.-t*.68+seed;
    let radius=.117+z*(.338+.088*sin(phase))+smoothstep(.57,1.77,z)*.09;
    let drift=vec2f(.057*z-.14*z*z,.135*z+.048*sin(phase*.53)*z);
    let radial=length(p.xz-drift);
    if radial>radius*1.31 || p.y< -.098||p.y>1.95{return vec2f(0.);}
    let q=vec3f(p.x-drift.x,z-t*.048,p.z-drift.y)+seed;
    let billow=noise(q*.399,0.);
    let turbulence=noise(q*1.041+vec3f(-.0058*t,.02,.21),0.);
    let detail=noise(q*3.31+billow.rgb*.064,0.);
    let lobe=1.-radial/radius;
    let f=.63*billow.x+.335*turbulence.y+.174*detail.x-.623;
    let d=smoothstep(-.041,.345,lobe*.656+f);
    let density=d*smoothstep(-.097,.027,p.y)*(1.-smoothstep(.98,1.95,z));
    let hot=exp(-z*6.27)*(.56+1.6*billow.y)*(.86+.14*sin(t*3.+phase*4.));
    return vec2f(density,hot);
}
fn eruption(vent:vec4f,rd:vec3f,far:f32,seed:f32,idx:vec2u)->vec4f{
    let origin=(g.eye.xyz-vent.xyz)/vent.w;
    let rcp=vec3f(1.)/select(rd,vec3f(.00001),abs(rd)<vec3f(.00001));
    let a=(vec3f(-1.63,-.098,-1.08)-origin)*rcp;
    let b=(vec3f(1.,1.95,1.59)-origin)*rcp;
    let near=min(a,b);let end=max(a,b);
    let low=max(max(near.x,near.z),max(near.y,0.));
    let high=min(min(end.x,end.z),min(end.y,far/vent.w));
    if high<low||low>16.{return vec4f(0.,0.,0.,1.);}
    let t=g.eye.w;
    let sun=normalize(g.sun.xyz+vec3f(.04,.28,.072));
    let day=smoothstep(.05,1.4,g.sun.w);
    let noon=vec3f(.68,.56,.55)*min(g.sun.w*.23,1.4)+vec3f(.015,.026,.042);
    let dark=mix(vec3f(.009,.01,.026),vec3f(.095,.106,.127),day);
    let count=select(18.,38.,g.weather.w>.5);
    let step=(high-low)/count;
    let jitter=hash22(idx+vec2u(17u,115u)).x;
    var trans=1.;
    var result=vec3f(0.);
    let burst=pow(.5+.5*sin(seed+t*.68),8.);
    for (var i=0.;i<count;i+=1.){
        let p=origin+rd*(low+(i+jitter)*step);
        let h=ash(p,t,seed);
        if h.x<.001{continue;}
        let shadow=ash(p+sun*.082,t,seed).x+ash(p+sun*.289,t,seed).x;
        let scattering=dark+noon*(.54+.26*dot(rd,sun))*exp(-shadow*1.681);
        let fire=vec3f(3.689,.414,.027)*h.y*(1.+1.4*burst)*(.27+.73*shadow);
        let glow=fire*mix(.43,1.,day)+scattering;
        let fade=exp(-step*h.x*19.74);
        result+=glow*trans*(1.-fade);trans*=fade;
        if trans<.013{break;}
    }
    let haze=exp(-low*vent.w*.000584);
    return vec4f(mix(dark*1.7*(1.-trans),result,haze),trans);
}

fn lower_cloud(p:vec3f)->f32{
    let wind=vec3f(-g.eye.w*5.2,0.,g.eye.w*1.2);
    let q=(p+wind)/vec3f(1190.,851.,1150.);
    let l=noise(q,0.);
    let mid=noise(q*2.822+vec3f(.23,.421,.6),0.);
    let small=noise(q*10.733+vec3f(.12,g.eye.w*.0012,.4),0.);
    let h=(p.y-120.)*.0047;
    let base=.68*l.x+.27*mid.x+.093*small.y;
    let d=base-.335-.38*h+.06*g.wave.w;
    return (1.-smoothstep(197.,322.,p.y))*smoothstep(.0,.335,d);
}
@compute @workgroup_size(8,8,1)
fn main(@builtin(global_invocation_id) id: vec3u) {
  let size = vec2f(textureDimensions(dst)); if (any(vec2f(id.xy) >= size)) { return; }
  if g.clock.y==11.{textureStore(dst,id.xy,0u,vec4f(0.,0.,0.,1.));return;}
  let uv = (vec2f(id.xy)+0.5)/size; let hp = g.ivp*vec4f(uv.x*2.0-1.0, 1.0-uv.y*2.0, 0.5, 1.0); let d = normalize(hp.xyz/hp.w);
  let far = textureLoad(hdr, vec2i(uv*vec2f(textureDimensions(hdr))), 0, 0).a*1000.0;
  let o = eye_pos();
  // 雲の層と頂上付近だけを進む
  var t0 = 0.0; var t1 = min(far, 60000.0); let ceil = max(TOP, g.wave.y*1.12+520.0*g.grid.w);
  if (o.y < LOW) { if (d.y <= 0.0) { t1 = 0.0; } else { t0 = (LOW-o.y)/d.y; } }
  if (d.y > 0.0) { t1 = min(t1, (ceil-o.y)/d.y); } else if (o.y > ceil && d.y < 0.0) { t0 = (ceil-o.y)/d.y; }
  var col = vec3f(0.0); var tr = 1.0; var mean = 0.0; var wsum = 0.0;
  let L = g.sun.xyz; let mu = dot(d, L); let st = smoothstep(0.1,0.8,g.wave.w);
  if g.clock.y==10.&&d.y>-.046{
    let vents=array<vec4f,5>(vec4f(362.,396.,236.,198.),vec4f(-314.,288.,202.,155.),
        vec4f(1691.,722.,187.,554.),vec4f(-1112.,546.,615.,452.),vec4f(761.,567.,1649.,527.));
    for(var i=0u;i<5u;i+=1u){
      let plume=eruption(vents[i],d,far,f32(i)*.673,id.xy);
      col+=plume.rgb*tr;tr*=plume.a;
    }
  }
  if g.clock.y==9.&&d.y < -.009{
    let begin=max((322.-g.eye.y)/d.y,.05);
    let end=min(min((25.-g.eye.y)/d.y,far),6930.);
    let count=select(18.,32.,g.weather.w>.5);
    let span=(end-begin)/count;
    if span>0.{
      let day=smoothstep(.0,1.4,g.sun.w);
      let sun=normalize(vec3f(L.x,max(.24,L.y),L.z));
      let gold=vec3f(1.,.89,.69)*mix(1.,.66,st);
      let tint=mix(vec3f(.051,.106,.246),gold*3.54,day);
      let blue=mix(vec3f(.009,.021,.052),vec3f(.465,.757,1.28),day);
      let z=hash22(id.xy+vec2u(49u,311u)).y;
      for(var i=0.;i<count;i+=1.){
        let t=begin+(i+z)*span;
        let p=g.eye.xyz+d*t;
        let density=lower_cloud(p)*.058;
        if density<.0006{continue;}
        let cover=lower_cloud(p+sun*24.)*.96+lower_cloud(p+sun*67.)*1.33+lower_cloud(p+sun*149.)*1.78;
        let shaft=(.83+hg(mu,.58)*1.24)*exp(-cover);
        let light=(tint*shaft+blue*(.71+.22*shaft))*mix(.65,1.,smoothstep(36.,255.,p.y));
        let e=exp(-density*span);let w=tr*(1.-e);
        col+=w*light;tr*=e;mean+=t*w;wsum+=w;
        if tr<.025{break;}
      }
      let haze=smoothstep(800.,6200.,begin);
      tr=mix(tr,1.,haze);col*=1.-haze;wsum*=1.-haze;mean*=1.-haze;
    }
  }
  if (t1 > t0) {
    let steps = select(32.0,70.0,g.weather.w>0.5); let jit = hash22(id.xy+vec2u(u32(g.res.w)*0u)).x;
    let sunc = g.sun.w*exp(-vec3f(5.8,13.5,33.1)*1e-6*6000.0/max(L.y,0.05))*mix(1.0,0.045,st);
    let amb_t = sky_at(vec3f(-0.2,0.95,0.0),5.0); let amb_b = sky_at(vec3f(-0.9,0.12,0.2),5.0)*0.55;
    let ph = mix(hg(mu,0.72), hg(mu,-0.15), 0.45)+0.03;
    let a = max(t0, 1.0); let span = t1-a; let curve = 1.35;
    for (var i = 0.0; i < steps; i += 1.0) {
      let k0 = i/steps; let k1 = (i+1.0)/steps; let ta = a+span*pow(k0,curve); let dt = a+span*pow(k1,curve)-ta;
      let t = ta+dt*jit; let p = o+d*t;
      let c = cloud(p, true);
      let transparency=select(1.,mix(.047,.83,st),g.sun.w<1.);
      let den = c*0.0042*transparency;
      if (den > 0.00001) {
        var ol = 0.0;
        for (var j = 0; j < 5; j++) { let ls = 60.0*pow(2.0,f32(j)); ol += cloud(p+L*ls*1.4, false)*ls*0.0042; }
        let shade = exp(-ol)*0.75+exp(-ol*0.22)*0.25;
        let h = sat((p.y-LOW)/(TOP-LOW));
        let lit = sunc*shade*ph*2.6*(1.0-0.55*exp(-den*220.0)) + mix(amb_b, amb_t, h)*(0.55+0.45*exp(-c*1.4))*0.92;
        let e = exp(-den*dt); let w = tr*(1.0-e); col += lit*w; mean += t*w; wsum += w; tr *= e;
        if (tr < 0.01) { tr = 0.0; break; }
      }
    }
  }
  // 頂上付近は薄いので、専用に細かく刻む
  if (g.grid.w > 0.5 && d.x > 0.02) {
    let cx = g.wave.x+g.misc.w-o.x; let a = max((cx-1500.0)/d.x, 1.0); let b = min((cx+1300.0)/d.x, far);
    if (b > a) {
      let dt = (b-a)/72.0; let jit = hash22(id.xy+91u).x; var od = 0.0; var m = 0.0;
      for (var i = 0.0; i < 72.0; i += 1.0) { let t = a+dt*(i+jit); let den = spray(o+d*t)*0.0075; od += den*dt; m += t*den*dt; }
      if (od > 0.0001) {
        let e = 1.0-exp(-od); let sunv = g.sun.w*mix(1.0,0.05,st);
        let li = vec3f(1.0,0.97,0.92)*sunv*(hg(mu,0.55)*1.1+0.035)+sky_at(vec3f(-0.3,0.9,0.0),5.0)*1.1;
        let w = tr*e; col += li*w; mean += m/od*w; wsum += w; tr *= 1.0-e;
      }
    }
  }
  if (wsum > 0.0) { // 雲にも空気遠近をかける
    let m = mean/wsum; let ext = mix(vec3f(5.8,13.5,33.1)*4e-7+4e-6, vec3f(2.6e-5), st); let ft = exp(-ext*m*exp(-0.5*max(d.y,0.0)*m/3000.0));
    col = col*ft+sky_at(normalize(vec3f(d.x,max(d.y,0.0)+0.03,d.z)),3.0)*(1.0-ft)*wsum;
  }
  if g.clock.y==13.{
    // Near-tangent rays can travel for tens of kilometres through cloud.
    // Resolve the same extinction to zero at the marine horizon.
    let visibility=smoothstep(.006,.176+.092*st,d.y);
    col*=visibility;
    tr=mix(1.,tr,visibility);
  }
  textureStore(dst, id.xy, 0u, vec4f(col, tr));
}
