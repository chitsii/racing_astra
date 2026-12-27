// 泡のレース模様（継ぎ目なし）。R=網目, G=細かい気泡, B=大きなむら
@group(0) @binding(1) var dst: texture_storage_2d_array<rgba16float, write>;
fn wrap(p: vec2f, n: f32) -> vec2f { return p-n*floor(p/n); }
fn vn(p: vec2f, n: f32) -> f32 {
  let i = floor(p); let f = fract(p); let u = f*f*f*(f*(f*6.0-15.0)+10.0);
  let a = hash21(wrap(i,n)); let b = hash21(wrap(i+vec2f(1.,0.),n)); let c = hash21(wrap(i+vec2f(0.,1.),n)); let d = hash21(wrap(i+1.0,n));
  return mix(mix(a,b,u.x), mix(c,d,u.x), u.y);
}
fn fbm(uv: vec2f, n0: f32) -> f32 { var n = n0; var a = 0.5; var s = 0.0; for (var i=0;i<6;i++) { s += a*vn(uv*n, n); n *= 2.0; a *= 0.5; } return s; }
fn cell(p: vec2f, n: f32) -> vec2f {
  let i = floor(p); let f = fract(p); var a = 9.0; var b = 9.0;
  for (var y=-1;y<=1;y++) { for (var x=-1;x<=1;x++) { let o = vec2f(f32(x),f32(y));
    let r = o + hash22(bitcast<vec2u>(vec2i(wrap(i+o,n)))+77u) - f; let d = dot(r,r);
    if (d < a) { b = a; a = d; } else if (d < b) { b = d; } } }
  return sqrt(vec2f(a,b));
}
@compute @workgroup_size(8,8,1)
fn main(@builtin(global_invocation_id) id: vec3u) {
  let uv = (vec2f(id.xy)+0.5)/vec2f(textureDimensions(dst));
  let w = vec2f(fbm(uv,6.0), fbm(uv+0.37,6.0))-0.5; let w2 = vec2f(fbm(uv+0.71,24.0), fbm(uv+0.13,24.0))-0.5;
  let p = uv+w*0.16+w2*0.035;
  let a = cell(p*9.0,9.0); let b = cell(p*23.0+w2,23.0); let c = cell(uv*61.0+w2*2.0,61.0); let d = cell(uv*150.0,150.0);
  let ea = 1.0-smoothstep(0.0,0.34,a.y-a.x); let eb = 1.0-smoothstep(0.0,0.40,b.y-b.x); let ec = 1.0-smoothstep(0.0,0.5,c.y-c.x);
  let big = fbm(uv+0.5,4.0);
  let web = max(ea*0.95, eb*0.78)*0.72 + ec*0.18 + (big-0.45)*0.55;
  let fine = 0.55*(1.0-smoothstep(0.1,0.55,d.x)) + 0.45*(1.0-smoothstep(0.1,0.6,c.x));
  textureStore(dst, id.xy, 0u, vec4f(sat(web), fine, big, 1.0));
}
