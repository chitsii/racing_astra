// 巨大波の形。水面の長さで辿るので、垂直に近い壁でも模様が伸びない。
struct Base { p: vec3f, ts: vec3f, tz: vec3f, n: vec3f, prof: vec4f }
fn prof(u: f32) -> vec4f {
  if (u <= 0.0) { return vec4f(u, 0.0, 0.0, 1e5); }
  let f = min(u/PROF_STEP, f32(PROF_COUNT)-1.01); let i = u32(f);
  return mix(profile[i], profile[i+1u], fract(f));
}
fn ridge(z0: f32) -> vec2f {
  let z = z0+g.misc.z;
  let k = 1.0+0.06*sin(z/5200.0+0.6)+0.035*sin(z/2300.0+4.0)+0.014*sin(z/870.0+2.0);
  return vec2f(k, 700.0*sin(z/9000.0+0.3)+160.0*sin(z/2700.0+1.0)-250.0);
}
fn wave_pos(s: f32, z: f32) -> vec3f {
  let r = ridge(z); let foot = g.wave.x+r.y*smoothstep(500.0, 9000.0, g.wave.x); let u = s-foot;
  let q = prof(u);
  // 地層のようにうねる大きな肉付き。上へ引き伸ばされた水のひだ
  let e = smoothstep(300.0, 2600.0, u)*(1.0-0.7*smoothstep(g.wave.z*0.86, g.wave.z, u));
  let v = vec2f(s+g.misc.y, z+g.misc.z);
  let fold = (vnoise(v/vec2f(2600.0,690.0))-0.5)*150.0+(vnoise(v/vec2f(1150.0,250.0)+7.0)-0.5)*58.0+(vnoise(v/vec2f(420.0,96.0)+3.0)-0.5)*19.0;
  return vec3f(select(s, foot+q.x*r.x-fold*e, u > 0.0), q.y*r.x+fold*e*0.25, z);
}
fn base(s: f32, z: f32) -> Base {
  if g.grid.w < 0.5 {
    return Base(vec3f(s,-(s*s+z*z)/(2.*EARTH),z),vec3f(1.,0.,0.),vec3f(0.,0.,1.),vec3f(0.,1.,0.),vec4f(0.));
  }
  var b: Base; b.p = wave_pos(s, z);
  let e = max(6.0, (abs(s)+abs(z))*0.002);
  b.ts = normalize(wave_pos(s+e,z)-wave_pos(s-e,z));
  b.tz = normalize(wave_pos(s,z+e)-wave_pos(s,z-e));
  b.n = normalize(cross(b.tz, b.ts));
  let r = ridge(z); b.prof = prof(s-g.wave.x-r.y*smoothstep(500.0, 9000.0, g.wave.x));
  b.p.y -= dot(b.p.xz,b.p.xz)/(2.0*EARTH);
  return b;
}
// 突風のむら。一様なきらめきを崩し、広さを感じさせる
fn gust(q: vec2f) -> f32 {
  let p = q+g.misc.yz;
  return 0.62+0.42*vnoise(p/vec2f(870.0,1430.0)+3.1)+0.26*vnoise(p/vec2f(210.0,330.0))+0.12*vnoise(p/61.0);
}
fn eye_pos() -> vec3f { return vec3f(0.0, probe[0].x*g.grid.w+g.eye.y, 0.0); }
