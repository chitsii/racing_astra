// カメラ位置の水面の高さ。GPUの中だけで完結させる。
@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var<storage, read> profile: array<vec4f>;
@group(0) @binding(2) var<storage, read_write> probe: array<vec4f>;
@group(0) @binding(3) var disp: texture_2d_array<f32>;
@group(0) @binding(4) var samp: sampler;
fn d(q: vec2f) -> vec3f {
  var o = vec3f(0.0);
  for (var i = 0u; i < 3u; i++) { o += textureSampleLevel(disp, samp, q/g.len[i]+g.off[i].xy, i, select(0.0, 4.0, i == 2u)).xyz; }
  return o*gust(q);
}
fn height(p: vec2f) -> f32 { var q = p; for (var i = 0; i < 4; i++) { q = p-d(q).xz; } return d(q).y; }
@compute @workgroup_size(1)
fn main() {
  let b = base(0.0, 0.0);
  let v = vec4f(b.p.y+height(vec2f(0.0)), height(vec2f(1.6,0.0))-height(vec2f(-0.6,0.0)), height(vec2f(0.6,0.5))-height(vec2f(0.6,-0.5)), 0.0);
  let a = select(1.0-exp(-g.res.z*7.0), 1.0, g.res.w > 0.5);
  probe[0] = mix(probe[0], v, a);
}
