// 変位・傾き・泡をテクスチャへ。傾きは二乗平均も持ち、遠景のきらめきの粗さに使う。
@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var<storage, read> data: array<vec4f>;
@group(0) @binding(2) var<storage, read_write> foam: array<f32>;
@group(0) @binding(3) var disp: texture_storage_2d_array<rgba16float, write>;
@group(0) @binding(4) var slope: texture_storage_2d_array<rgba16float, write>;
@compute @workgroup_size(8,8,1)
fn main(@builtin(global_invocation_id) id: vec3u) {
  let c = id.z*N*N + id.y*N + id.x;
  let p = data[c*2u]; let q = data[c*2u+1u];
  let l = g.wind.w;
  let jac = (1.0+l*q.z)*(1.0+l*q.w) - l*l*p.w*p.w;
  let s = q.xy / max(vec2f(1.0)+l*q.zw, vec2f(0.35));
  let bias = array<f32,4>(0.80, 0.76, 0.70, 0.40)[id.z]-0.16*(1.0-smoothstep(0.05,0.85,g.wave.w));
  let life = array<f32,4>(5.0, 3.6, 1.6, 0.6)[id.z];
  var f = foam[c]*exp(-g.res.z/life);
  if (g.res.w > 0.5) { f = 0.0; }
  f = max(f, sat((bias-jac)*3.0));
  foam[c] = f;
  textureStore(disp, id.xy, id.z, vec4f(l*p.x, p.z, l*p.y, f));
  textureStore(slope, id.xy, id.z, vec4f(s, s*s));
}
