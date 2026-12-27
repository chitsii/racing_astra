diagnostic(off, derivative_uniformity);
// 座標: X=前方, Y=上, Z=右。海面は (s,z) で表す。
struct Globals {
  vp: mat4x4f, ivp: mat4x4f,
  eye: vec4f,    // y=目の高さ, w=時刻
  sun: vec4f,    // xyz=方向, w=強さ
  wave: vec4f,   // x=波の足元までの距離, y=高さ, z=頂上までの水面長, w=嵐 0..1
  res: vec4f,    // w,h,dt,最初の枠なら1
  grid: vec4f,   // 列,行,横の広がり,行バッファの未使用
  wind: vec4f,   // 風速,吹送距離,向き,とがり
  len: vec4f,    // 4段の海面パッチの一辺
  off: array<vec4f,4>, // パッチごとの移動量
  misc: vec4f,   // 露出,世界s,世界z,未使用
  weather: vec4f,
  clock: vec4f,
  lens: vec4f,
  forward: vec4f,
  velocity: vec4f,
  road: vec4f,
  sampling: vec4f,
  berths: array<vec4f,8>,
}
const PI = 3.14159265;
const N = 512u;
const EARTH = 6371000.0;
const PROF_STEP = 2.0;
const PROF_COUNT = 8192u;

fn sat(x: f32) -> f32 { return clamp(x, 0.0, 1.0); }
// A single horizon radiance for mountains, foam, and low storm cloud.
fn harbor_haze(light:f32,storm:f32,flash:f32)->vec3f{
    let n=select(1.,.144,light<1.);
    let fog=mix(vec3f(.39,.556,.735),vec3f(.082,.121,.151),smoothstep(.25,.706,storm));
    return (fog*n+vec3f(.056,.079,.164)*flash);
}
fn hash22(p: vec2u) -> vec2f {
  var v = p * 1664525u + 1013904223u;
  v.x += v.y * 1664525u; v.y += v.x * 1664525u;
  v ^= v >> vec2u(16u);
  v.x += v.y * 1664525u; v.y += v.x * 1664525u;
  v ^= v >> vec2u(16u);
  return vec2f(v) / 4294967295.0;
}
fn hash21(p: vec2f) -> f32 { return hash22(bitcast<vec2u>(vec2i(floor(p)))).x; }
fn vnoise(p: vec2f) -> f32 {
  let i = floor(p); let f = fract(p); let u = f*f*(3.0-2.0*f);
  return mix(mix(hash21(i), hash21(i+vec2f(1.,0.)), u.x), mix(hash21(i+vec2f(0.,1.)), hash21(i+vec2f(1.,1.)), u.x), u.y);
}
fn sky_uv(d: vec3f) -> vec2f {
  let el = asin(clamp(d.y, -1.0, 1.0)) / (0.5*PI);
  return vec2f(atan2(d.z, d.x) / (2.0*PI) + 0.5, 0.5 - 0.5*sign(el)*sqrt(abs(el)));
}
