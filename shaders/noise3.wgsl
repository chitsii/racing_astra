// 雲と飛沫に使う継ぎ目なしの立体ノイズ。R=もくもく, G=細かい崩れ
@group(0) @binding(1) var dst: texture_storage_3d<rgba16float, write>;
fn h3(p0: vec3f, n: f32) -> vec3f {
  let p = vec3u(p0-n*floor(p0/n)); let a = hash22(p.xy+vec2u(p.z*7919u, p.z*3001u)); let b = hash22(p.yz+vec2u(p.x*5323u+9u, 811u)); return vec3f(a, b.x);
}
fn worley(p: vec3f, n: f32) -> f32 {
  let i = floor(p); let f = fract(p); var m = 1.0;
  for (var x=-1;x<=1;x++) { for (var y=-1;y<=1;y++) { for (var z=-1;z<=1;z++) {
    let o = vec3f(f32(x),f32(y),f32(z)); let d = o+h3(i+o,n)-f; m = min(m, dot(d,d)); } } }
  return 1.0-sqrt(m);
}
fn grad(p: vec3f, n: f32) -> f32 {
  let i = floor(p); let f = fract(p); let u = f*f*f*(f*(f*6.0-15.0)+10.0); var s = 0.0;
  for (var k=0u;k<8u;k++) { let o = vec3f(f32(k&1u), f32((k>>1u)&1u), f32(k>>2u));
    let w = mix(1.0-u, u, o); s += w.x*w.y*w.z*dot(h3(i+o,n)*2.0-1.0, f-o); }
  return s;
}
@compute @workgroup_size(4,4,4)
fn main(@builtin(global_invocation_id) id: vec3u) {
  let p = (vec3f(id)+0.5)/128.0;
  let per = 0.5+0.62*(grad(p*4.,4.)+0.5*grad(p*8.,8.)+0.25*grad(p*16.,16.)+0.12*grad(p*32.,32.));
  let w1 = worley(p*4.,4.)*0.625+worley(p*8.,8.)*0.25+worley(p*16.,16.)*0.125;
  let w2 = worley(p*10.,10.)*0.6+worley(p*20.,20.)*0.27+worley(p*40.,40.)*0.13;
  textureStore(dst, id, vec4f(sat(mix(per, 1.0, 0.0)*0.55+w1*0.62-0.08), w2, per, 1.0));
}
