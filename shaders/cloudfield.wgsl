const LOW = 620.0;
const TOP = 2300.0;
fn noise(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(vol, rep3, p, lod); }
fn cover() -> f32 { return mix(0.27, 0.385, smoothstep(0.1,0.8,g.wave.w)); }
fn cloud(p: vec3f, detail: bool) -> f32 {
  let h = (p.y-LOW)/(TOP-LOW); if (h <= 0.0 || h >= 1.0) { return 0.0; }
  let st = g.wave.w; let drift = vec3f(-g.eye.w*mix(4.0,16.0,st)+g.misc.y, 0.0, g.eye.w*3.0+g.misc.z);
  let q = p+drift;
  let map = noise(vec3f(q.x/21000.0, 0.37, q.z/27000.0), 0.0).z*0.6+noise(vec3f(q.x/7800.0, 0.71, q.z/9500.0), 0.0).x*0.55-0.12;
  // 晴天では、巨大波の前だけに薄い雲がたなびく（霧と誤解させる）
  let near = mix(smoothstep(-9000.0, -1500.0, p.x-g.wave.x-1200.0), mix(1.0, mix(0.42, 1.0, smoothstep(-5200.0,-1800.0,p.x-g.wave.x-1200.0)), g.grid.w), smoothstep(0.15,0.6,st));
  let c = select(0.329+st*0.16,cover()*near,g.grid.w>0.5); let top = mix(0.45, 1.0, map);
  let shape = smoothstep(0.0,0.10,h)*(1.0-smoothstep(top*0.45,top,h));
  let n = noise(q/vec3f(3300.0,2300.0,3300.0), 0.0).x*0.72+map*0.40;
  var d = (n*shape-(1.0-c)*0.86);
  if (d <= 0.0) { return 0.0; }
  if (detail) { d -= (1.0-noise(q/620.0+vec3f(0.0,-g.eye.w*0.004,0.0), 0.0).y)*0.12*(1.0-h*0.4); }
  return max(d, 0.0)*mix(3.0, 5.5, st);
}
