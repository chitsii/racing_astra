@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var<storage, read> profile: array<vec4f>;
@group(0) @binding(2) var<storage, read> probe: array<vec4f>;
@group(0) @binding(3) var<storage, read> rows: array<f32>;
@group(0) @binding(4) var disp: texture_2d_array<f32>;
@group(0) @binding(5) var slope: texture_2d_array<f32>;
@group(0) @binding(6) var sky: texture_2d_array<f32>;
@group(0) @binding(7) var lace: texture_2d_array<f32>;
@group(0) @binding(8) var rep: sampler;
@group(0) @binding(9) var sky_s: sampler;
@group(0) @binding(10) var vol: texture_3d<f32>;
@group(0) @binding(11) var rep3: sampler;

struct V { @builtin(position) pos: vec4f, @location(0) rel: vec3f, @location(1) q: vec2f, @location(2) h: vec2f }

@vertex fn vs(@builtin(vertex_index) i: u32) -> V {
  let cols = u32(g.grid.x); let r = i/cols; let c = i%cols;
  let rho=rows[r];
  let theta=g.forward.w+(f32(c)/(g.grid.x-1.0)*2.0-1.0)*PI;
  let s=cos(theta)*rho; let z=sin(theta)*rho;
  let gap=max(rows[min(r+1u,u32(g.grid.y)-1u)]-rho,rho*6.28/g.grid.x);
  var d = vec3f(0.0);
  for (var k = 0u; k < 4u; k++) {
    let lod = max(0.0, log2(gap*f32(N)/g.len[k]));
    d += textureSampleLevel(disp, rep, vec2f(s,z)/g.len[k]+g.off[k].xy, k, lod).xyz;
  }
  d *= gust(vec2f(s,z));
  let b = base(s, z);
  let p = b.p+b.ts*d.x+b.n*d.y+b.tz*d.z-eye_pos();
  var o: V; o.pos = g.vp*vec4f(p,1.0); o.rel = p; o.q = vec2f(s,z); o.h = vec2f(d.y, b.p.y); return o;
}

fn sky_at(d: vec3f, lod: f32) -> vec3f { return textureSampleLevel(sky, sky_s, sky_uv(d), 0, lod).rgb; }
struct Fog { t: vec3f, c: vec3f }
fn fog(rel: vec3f, y0: f32) -> Fog {
  let dist = length(rel); let d = rel/dist; let st = g.wave.w;
  let dy = rel.y; let y = max(y0, 0.0);
  var f: vec2f;
  let hs = vec2f(8000.0, mix(900.0, 1500.0, st));
  f = select((exp(-y/hs)-exp(-max(y+dy,0.0)/hs))*hs/vec2f(select(-1.0,1.0,dy>0.0)*max(abs(dy),0.01)), exp(-y/hs), abs(vec2f(dy)) < vec2f(1.0));
  let od = (vec3f(5.8,13.5,33.1)*mix(2.2e-7,2.0e-7,st)*f.x + mix(vec3f(4.0e-6), vec3f(3.4e-5), st)*f.y)*dist;
  var o: Fog; o.t = exp(-od);
  o.c = sky_at(normalize(vec3f(d.x, max(d.y,0.0)+0.03, d.z)), 3.0)*(1.0-o.t);
  return o;
}
// 太陽が巨大波に隠れると、海全体が影に入る
fn over_crest(p: vec3f, d: vec3f) -> f32 {
  if (g.grid.w < 0.5 || d.x <= 0.001) { return 1.0; }
  let r = ridge(p.z); let dx = g.wave.x+r.y*smoothstep(500.0,9000.0,g.wave.x)+g.misc.w*r.x-p.x;
  if (dx <= 0.0) { return 1.0; }
  let w = 25.0+dx*0.012;
  return smoothstep(-w, w, p.y+dx*d.y/d.x-g.wave.y*r.x);
}

@fragment fn fs(v: V) -> @location(0) vec4f {
  let dist = length(v.rel); let vd = v.rel/dist; let eye = eye_pos(); let wp = v.rel+eye;
  let b = base(v.q.x, v.q.y);
  let gx = dpdx(v.q); let gy = dpdy(v.q);
  let gu = gust(v.q);
  var m = vec2f(0.0); var va = vec2f(0.0); var foam = 0.0;
  let fw = vec4f(1.25, 1.15, 0.75, 0.12);
  for (var k = 0u; k < 4u; k++) {
    let uv = v.q/g.len[k]+g.off[k].xy; let l = g.len[k];
    let sl = textureSampleGrad(slope, rep, uv, k, gx/l, gy/l);
    let a = select(gu, gu*gu*1.15, k > 1u);
    m += sl.xy*a; va += max(sl.zw-sl.xy*sl.xy, vec2f(0.0))*a*a;
    foam += textureSampleGrad(disp, rep, uv, k, gx/l, gy/l).w*fw[k]*smoothstep(0.45, 1.0, gu);
  }
  va += 0.0016+0.00022*g.wind.x;
  // 接空間 (s, n, z)
  let nn = normalize(b.n-b.ts*m.x-b.tz*m.y);
  let V = -vd; let L = g.sun.xyz;
  let nv = max(dot(nn, V), 0.02);
  let sig = sqrt(va.x+va.y);
  let fres = 0.02+0.98*pow(1.0-nv, 5.0*exp(-2.69*sig))/(1.0+22.7*pow(sig,1.5));
  let cs = cloud(wp+L*max(900.0-wp.y,120.0)/max(L.y,0.05), false)+cloud(wp+L*max(1350.0-wp.y,300.0)/max(L.y,0.05), false);
  let shade = exp(-cs*1.1);
  let vis = over_crest(wp, L)*mix(0.12,1.0,shade);
  let sun_c = 0.8*g.sun.w*exp(-vec3f(5.8,13.5,33.1)*1e-6*8000.0*min(1.0/max(L.y,0.03),20.0))*(1.0-smoothstep(0.1,0.8,g.wave.w));
  let esky = sky_at(vec3f(-0.25,0.96,0.1), 5.0)*PI;

  // 映り込み（空と、遠くの巨大波そのもの）
  var R = reflect(-V, nn); let up = dot(R, b.n); if (up < 0.02) { R = normalize(R+b.n*(0.04-up)); }
  R = normalize(R+b.n*sig*0.35);
  let deep = select(mix(vec3f(0.0015,0.039,0.064), vec3f(0.0022,0.0125,0.0120), g.wave.w),vec3f(.002,.049,.031),g.clock.y==12.);
  var refl = sky_at(vec3f(R.x, max(R.y, 0.0), R.z), clamp(log2(1.0+sig*26.0), 0.0, 5.0));
  let clear = over_crest(wp, normalize(vec3f(R.x, R.y, R.z)));
  if (clear < 1.0) {
    let wd = max(g.wave.x+g.misc.w-wp.x, 1.0)/max(R.x, 0.05);
    let wt = exp(-wd*mix(1.0e-5, 4e-5, g.wave.w));
    let wc = deep*esky*1.3+sky_at(vec3f(-0.8,0.6,0.0),4.0)*0.05;
    refl = mix(wc*wt+sky_at(normalize(vec3f(R.x,0.05,R.z)),3.0)*(1.0-wt), refl, clear);
  }
  // 太陽のきらめき（傾きの分布から直接求める）
  let H = normalize(L+V); let hl = vec3f(dot(H,b.ts), dot(H,b.n), dot(H,b.tz));
  let ze = -hl.xz/max(hl.y, 0.02)-m; let vv = va+vec2f(0.0002);
  let pdf = exp(-0.5*dot(ze*ze, 1.0/vv))/(2.0*PI*sqrt(vv.x*vv.y));
  let fh = 0.02+0.98*pow(1.0-max(dot(H,V),0.0), 5.0);
  let spec = min(fh*pdf/(4.0*max(dot(b.n,V),0.06)*pow(max(hl.y,0.1),4.0)), 60.0)*sun_c*vis*step(0.0, dot(L,b.n)+0.15);

  // 水中の散乱: 薄い波頭ほど裏からの光が抜ける
  let hs = 0.35+0.012*g.wind.x*g.wind.x*0.8;
  let back = pow(sat(dot(L, vd)*0.5+0.5), 5.0);
  let crest = sat(v.h.x/hs*0.55+0.28)*sat(0.35+0.9*length(m));
  let sss_c = vec3f(0.006, 0.060, 0.058);
  var body = deep*(esky*0.9+sun_c*vis*max(dot(L,b.n),0.0)*1.1);
  body += sss_c*crest*(sun_c*vis*back*0.55+esky*0.20)*(0.4+0.6*nv);
  if (g.grid.w > 0.5 && b.prof.y > 0.0) {
    let th = b.prof.w*(1.0+0.35*(vnoise(v.q/vec2f(310.0,900.0))-0.5));
    let lit = exp(-th/vec3f(110.0, 1000.0, 820.0));
    let storm_l = mix(1.0, 0.085, smoothstep(0.0,0.8,g.wave.w));
    body += lit*vec3f(0.30,0.85,0.75)*g.sun.w*storm_l*0.045*(0.35+2.2*back)*smoothstep(0.0,0.3,b.prof.y/g.wave.y);
  }
  var col = mix(body, refl, fres)+spec;
  if g.clock.y==12.{
    let shade=smoothstep(.11,.67,fres);
    let stream=vec3f(.023,.231,.166)*esky;
    col=mix(col,stream+body,.39-.28*shade);
  }

  // 泡
  let l1 = textureSampleGrad(lace, rep, v.q.yx/9.0+0.012*g.eye.w*vec2f(0.1,0.3), 0, gx.yx/9.0, gy.yx/9.0);
  let l2 = textureSampleGrad(lace, rep, v.q.yx/61.0+m.yx*0.02, 0, gx.yx/61.0, gy.yx/61.0);
  let l3 = textureSampleGrad(lace, rep, v.q.yx/vec2f(620.0,5200.0), 0, gx.yx/vec2f(620.0,5200.0), gy.yx/vec2f(620.0,5200.0));
  let l4 = textureSampleGrad(lace, rep, v.q.yx/vec2f(95.0,1900.0)+0.3, 0, gx.yx/vec2f(95.0,1900.0), gy.yx/vec2f(95.0,1900.0));
  let steep = sat(b.ts.y*1.8)*g.grid.w;
  var cov = foam*(1.0-0.72*steep);
  // 壁を引き上げられる水の、長い泡の筋
  let face = sat(b.ts.y*1.6)*g.grid.w;
  let streak = smoothstep(0.50,0.80,l3.x)*0.75+smoothstep(0.55,0.86,l4.x)*0.5;
  cov = max(cov, streak*face*0.62*smoothstep(0.2,0.7,l2.z+l2.x*0.4));
  // 頂上は砕けかけの白
  if (g.grid.w > 0.5) {
    let top = smoothstep(0.90,1.0,b.prof.y/g.wave.y);
    let l5 = textureSampleGrad(lace, rep, v.q.yx/vec2f(1500.0,2300.0), 0, gx.yx/vec2f(1500.0,2300.0), gy.yx/vec2f(1500.0,2300.0));
    cov = max(cov, top*smoothstep(0.30,0.75,l5.x*0.6+l4.x*0.5));
  }
  if g.clock.y == 13. && dist < 520. {
    let world=v.rel.xz+g.eye.xz;
    var gap=128.;
    for(var j=0u;j<8u;j++){
      let ship=g.berths[j];
      let delta=world-ship.xy;
      let x=dot(ship.zw,delta);
      let z=dot(vec2f(-ship.w,ship.z),delta);
      let tail=1.-smoothstep(-143.,-100.,x);
      let bow=smoothstep(61.,140.,x);
      let half=19.4*(1.-.33*tail)*(1.-.97*bow);
      gap=min(gap,max(abs(z)-half,max(-138.-x,x-134.)));
    }
    let reach=1.-smoothstep(369.,520.,dist);
    let white=1.-smoothstep(.4,8.+6.*g.wave.w,gap+2.3*(l2.x-.56)+3.2*(l1.x-.38)+1.3*sin(g.eye.w+world.y*.54));
    let wall=1.-smoothstep(-3.,18.,gap+dot(nn.xz,vec2f(-6.,6.)));
    cov=max(cov,white*(.54+.46*l2.y+.3*g.wave.w)*reach);
    col=mix(col,mix(vec3f(.008,.046,.054)*esky,col,.274),wall*reach);
  }
  let web = 0.55*l1.x+0.45*l2.x; let wide = sat(max(length(gx),length(gy))*0.35);
  let sharp = smoothstep(0.80-cov*0.72, 1.02-cov*0.66, web+0.10*l1.y);
  let a = mix(sharp, cov*0.55, wide)*sat(cov*4.0);
  let foam_c = vec3f(0.80,0.86,0.86)*(0.55+0.45*l1.y)*(0.62+0.38*sat(web*1.5))*(esky+sun_c*vis*sat(dot(L,nn)*0.75+0.25))/PI;
  col = mix(col, foam_c, sat(a));

  let f = fog(v.rel, eye.y);
  var fogged=col*f.t+f.c;
  if g.clock.y==13.{
    let fog=harbor_haze(g.sun.w,g.wave.w,g.sampling.w);
    let fade=1.-exp(-max(.0,dist-31.)*(.000437+.000538*g.wave.w));
    fogged=mix(fogged,fog,fade);
  }
  return vec4f(fogged, min(dist*0.001, 6e4));
}

// 空
struct S { @builtin(position) pos: vec4f, @location(0) ndc: vec2f }
@vertex fn sky_vs(@builtin(vertex_index) i: u32) -> S {
  let p = vec2f(f32(i&1u)*4.0-1.0, f32(i>>1u)*4.0-1.0); var o: S; o.pos = vec4f(p, 0.0, 1.0); o.ndc = p; return o;
}
fn fbm2(p0: vec2f) -> f32 { var p = p0; var a = 0.5; var s = 0.0; for (var i=0;i<6;i++) { s += a*vnoise(p); p = mat2x2f(1.6,1.2,-1.2,1.6)*p; a *= 0.5; } return s; }
fn stars(d:vec3f)->vec3f {
  let u=d.xz/(.68+d.y)*104.;
  let id=floor(u);
  let size=hash21(id+3.);
  let jitter=hash22(bitcast<vec2u>(vec2i(id)));
  let r=length(fract(u)-.2-.6*jitter)*12.;
  let shine=exp(-r*r*1.71)*smoothstep(.869,.999,size);
  let tint=mix(vec3f(.35,.63,1.),vec3f(1.,.85,.61),hash21(id-8.));
  return tint*shine*(.91+sin(g.eye.w*1.6+jitter.x*6.283)*.16)*1.92;
}
fn moon(d:vec3f)->vec3f{
  let axis=g.sun.xyz;
  let right=normalize(cross(axis,vec3f(0.,1.,0.)));
  let up=cross(right,axis);
  let uv=vec2f(dot(right,d),dot(up,d))*55.;
  let r=length(uv);
  if r>1.12||dot(d,axis)<0.{return vec3f(0.);}
  let shade=fbm2(uv*3.+15.)*.63+vnoise(uv*14.)*.37;
  let surface=normalize(vec3f(uv,sqrt(sat(1.-r*r))));
  let sun=vec3f(.47,.279,.831);
  let brightness=pow(sat(dot(surface,sun)),.38)*(.71+.72*shade);
  return vec3f(.73,.876,1.)*(.163+4.8*brightness)*(1.-smoothstep(.926,1.,r));
}
// INVERSION looks out over the terminator of a ringed planet. Intersect a
// sphere and tilted annulus so rings pass behind the far limb, cast a shadow
// and remain perspective-correct in the mirror and in vertical sections.
fn orbit_sky(ray:vec3f,background:vec3f,clear:f32)->vec3f{
    let centre=normalize(vec3f(.94,.225,.375))*4.49;
    let pole=normalize(vec3f(.113,.875,-.436));
    let star=normalize(vec3f(-.38,.68,-.75));
    let viewDepth=dot(ray,centre);
    let tangent=centre-ray*viewDepth;
    let rho=length(tangent);
    let night=g.sun.w<1.;
    let depth=1.-rho*rho;
    var c=background;
    let high=smoothstep(.0,.67,ray.y);
    if night{
        let dust=fbm2(ray.xz*3.16+ray.y*1.3);
        c+=mix(vec3f(.053,.018,.202),vec3f(.016,.157,.353),dust)*dust*dust*high;
        c+=stars(normalize(ray+vec3f(.273,0.,.171)))*.34*high;
    }
    if viewDepth<.3{return c;}
    let transmission=smoothstep(.01,.164,ray.y)*(.21+.79*clear);
    let power=select(2.5,.92,night);
    let vel=g.eye.w*.004;
    let azure=vec3f(.073,.431,.89);
    var reach=9.;
    var surface=c;
    if depth>=0.{
        reach=viewDepth-sqrt(depth);
        let normal=ray*reach-centre;
        let latitude=dot(normal,pole);
        let longitude=vec2f(normal.z+normal.x*.8+vel,latitude*2.);
        let swirls=fbm2(longitude*7.+fbm2(longitude*3.5)*1.74);
        let strands=vec2f(normal.x-vel,latitude*12.+.45*swirls+.24*sin(normal.x*8.));
        let layers=fbm2(strands*vec2f(1.71,1.28));
        let ridges=fbm2(strands*vec2f(10.,6.4));
        let skin=mix(azure,vec3f(.962,.323,.422),smoothstep(.23,.74,layers));
        let tone=mix(skin,vec3f(1.,.814,.692),smoothstep(.43,.72,ridges)*.753);
        let day=pow(sat(dot(star,normal)),.61);
        let nightSide=vec3f(.011,.041,.119)+background*.27;
        let edge=pow(1.-sat(dot(normal,-ray)),2.51);
        let ringDistance=length(normal-star*latitude/dot(star,pole));
        let ringShadow=1.-.57*step(latitude,0.)*smoothstep(1.12,1.23,ringDistance)*(1.-smoothstep(1.58,2.,ringDistance));
        surface=(day*tone*ringShadow*(.76+.62*swirls)+edge*azure*1.56)*power+nightSide;
    }else{
        surface+=azure*exp(-abs(rho-1.)*39.)*.68*power;
    }
    let plane=dot(centre,pole)/dot(ray,pole);
    let hit=ray*plane-centre;
    let radius=length(hit);
    if plane>0.&&plane<reach&&radius>1.124&&radius<2.17{
        let dark=1.-smoothstep(.86,1.07,length(hit-star*dot(hit,star)))*.01;
        let shadow=select(1.,smoothstep(.89,1.06,length(hit-star*dot(hit,star))),dot(hit,star)<0.);
        let grain=vnoise(vec2f(radius*92.,0.))*.54+vnoise(vec2f(radius*21.,0.))*.46;
        let gap=1.-smoothstep(.017,.023,abs(radius-1.67));
        let sector=smoothstep(1.124,1.46,radius)*(1.-smoothstep(1.93,2.17,radius));
        let line=1.-smoothstep(.004,.01,abs(radius-2.037));
        let glow=.18+shadow*.87;
        let dust=mix(vec3f(.31,.395,.783),vec3f(1.,.637,.478),grain);
        surface=mix(surface,dust*glow*power*dark,sat(grain*sector+.64*line-.75*gap));
    }
    return mix(c,surface,transmission*select(.67,.981,night));
}
@fragment fn sky_fs(v: S) -> @location(0) vec4f {
  let h = g.ivp*vec4f(v.ndc, 0.5, 1.0); let d = normalize(h.xyz/h.w);
  if g.clock.y==11.{
      var space=sky_at(d,0.);
      let theta=length(d-g.sun.xyz);
      let power=select(.0,1.,g.sun.w>=1.);
      let core=1.-smoothstep(.011,.014,theta);
      let corona=.028/(.002+.76*theta*theta);
      let star=vec3f(1.,.751,.464)*(core*473.+corona);
      space+=power*star;
      return vec4f(space,6e4);
  }
  var c = sky_at(vec3f(d.x, max(d.y,0.0), d.z), 0.0);
  if g.clock.y==13.{
    let q=d.xz/max(.125,d.y+.131);
    let shear=fbm2(q*.967+vec2f(g.eye.w*.008,7.));
    let mass=fbm2(q*1.27+shear*1.43-vec2f(g.eye.w*.0037,0.));
    let base=smoothstep(.186,.663,mass+.31*shear);
    let tone=mix(vec3f(.622,.74,.855),vec3f(.319,.38,.456),base);
    c=mix(c,c*tone,sat(g.wave.w*1.016)*smoothstep(.011,.34,d.y));
    c+=vec3f(.143,.231,.473)*(.34+.66*shear)*g.sampling.w;
    let fog=harbor_haze(g.sun.w,g.wave.w,g.sampling.w);
    c=mix(fog,c,smoothstep(.0,.214,d.y*(.81+.42*mass)));
  }
  let clear = 1.0-smoothstep(0.1,0.8,g.wave.w);
  let mu = dot(d, g.sun.xyz);
  let sc = g.sun.w*exp(-vec3f(5.8,13.5,33.1)*1e-6*8000.0/max(g.sun.y,0.03));
  if g.sun.w<1.{
    if d.y>.007{
      c+=(stars(d)*smoothstep(.03,.26,d.y)+moon(d))*clear;
    }
    if g.clock.y==8.{c=orbit_sky(d,c,clear);}
    return vec4f(c,6e4);
  }
  // 高い薄雲と、嵐の雲底
  if (d.y > 0.0) {
    let q = d.xz/(d.y+0.06);
    let ci = smoothstep(0.42,0.95,fbm2(q*vec2f(0.7,2.1)+vec2f(g.eye.w*0.0006,3.0)))*smoothstep(0.02,0.25,d.y);
    c = mix(c, (sky_at(vec3f(0.,1.,0.),5.0)*1.4+sc*0.05*(1.0+5.0*pow(sat(mu),24.0))), ci*0.55*clear);
    let w = q*1.1+vec2f(g.eye.w*0.004,0.0); let n = fbm2(w+1.8*vec2f(fbm2(w*0.8+4.0),fbm2(w*0.8+9.0)));
    c *= mix(1.0, 0.42+1.25*n, (1.0-clear)*smoothstep(0.0,0.12,d.y));
  }
  c += sc*clear*clear*clear*smoothstep(0.999958,0.99998,mu)*900.0;
  if g.clock.y==8.{c=orbit_sky(d,c,clear);}
  return vec4f(c, 6e4);
}

// サーフボード。前が +X
struct W { @builtin(position) pos: vec4f, @location(0) rel: vec3f, @location(1) n: vec3f, @location(2) uv: vec2f }
fn board_at(u: f32, a: f32) -> vec3f {
  let x = mix(-0.75, 2.20, u); let w = 0.275*pow(max(1.0-pow(abs(u*1.55-0.55), 2.6), 0.0), 0.55);
  let e = cos(a); let k = sin(a);
  let rock = 0.17*pow(sat((u-0.52)/0.48), 2.3);
  return vec3f(x, 0.055+rock+k*select(0.03,0.026,k>0.0)*sqrt(max(w/0.275,0.0)), e*w);
}
@vertex fn board_vs(@builtin(vertex_index) i: u32) -> W {
  let q = i/6u; let c = array<vec2u,6>(vec2u(0,0),vec2u(1,0),vec2u(0,1),vec2u(1,0),vec2u(1,1),vec2u(0,1))[i%6u];
  let u = f32(q/40u+c.x)/64.0; let a = f32(q%40u+c.y)/40.0*2.0*PI;
  let p = board_at(u,a);
  let t1 = board_at(min(u+0.004,1.0),a)-board_at(max(u-0.004,0.0),a); let t2 = board_at(u,a+0.05)-board_at(u,a-0.05);
  var n = cross(t2,t1); if (dot(n, vec3f(0.0,sin(a),cos(a)*0.3)) < 0.0) { n = -n; }
  let sx = clamp(probe[0].y/2.2,-0.6,0.6)*0.7; let sz = clamp(probe[0].z,-0.6,0.6)*0.6;
  let f = normalize(vec3f(1.0,sx,0.0)); let r = normalize(vec3f(0.0,sz,1.0)); let y = normalize(cross(r,f));
  let b = base(0.0,0.0); let tf = normalize(b.ts*f.x+b.n*f.y); let ty = normalize(b.ts*y.x+b.n*y.y+b.tz*y.z);
  var o: W; o.rel = tf*p.x+ty*p.y+r*p.z-vec3f(0.0,g.eye.y,0.0); o.n = normalize(tf*n.x+ty*n.y+r*n.z); o.uv = vec2f(p.x,p.z);
  o.pos = g.vp*vec4f(o.rel,1.0); return o;
}
@fragment fn board_fs(v: W) -> @location(0) vec4f {
  let n = normalize(v.n); let V = -normalize(v.rel); let L = g.sun.xyz;
  let edge = abs(v.uv.y); var al = vec3f(0.74,0.735,0.70);
  al = mix(al, vec3f(0.83,0.13,0.045), (1.0-smoothstep(0.041,0.0435,edge)));
  al = mix(al, vec3f(0.70,0.62,0.5), (1.0-smoothstep(0.0015,0.0028,edge)));
  al *= 0.90+0.14*vnoise(v.uv*vec2f(9.0,26.0));
  let wet = smoothstep(0.42,0.60,vnoise(v.uv*vec2f(11.0,19.0))+0.25*vnoise(v.uv*70.0));
  let vis = over_crest(vec3f(0.0,2.0,0.0),L)*(1.0-smoothstep(0.1,0.8,g.wave.w))*0.8*g.sun.w;
  let amb = sky_at(normalize(n+vec3f(0.0,0.35,0.0)),5.0);
  var c = al*mix(1.0,0.72,wet)*(amb+vis*max(dot(n,L),0.0)/PI*vec3f(1.0,0.93,0.82));
  let bump = normalize(n+vec3f(vnoise(v.uv*140.0)-0.5,0.0,vnoise(v.uv*140.0+9.0)-0.5)*0.22*wet);
  let R = reflect(-V,bump); let fr = 0.04+0.96*pow(1.0-max(dot(bump,V),0.0),5.0);
  c += sky_at(vec3f(R.x,abs(R.y),R.z), mix(4.0,1.0,wet))*fr+vis*pow(max(dot(R,L),0.0),mix(40.0,900.0,wet))*mix(0.05,2.5,wet)*fr*6.0;
  return vec4f(c, length(v.rel)*0.001);
}
