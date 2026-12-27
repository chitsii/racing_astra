// JONSWAP スペクトルから、時刻 t の海面を周波数領域で作る。
@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var<storage, read_write> data: array<vec4f>;

fn band(layer: u32) -> vec2f {
  let two = 2.0*PI*4.0;
  var lo = 0.0; var hi = 1e6;
  if (layer > 0u) { lo = two / g.len[layer]; }
  if (layer < 3u) { hi = two / g.len[layer+1u]; }
  return vec2f(lo, hi);
}
fn spectrum(k: vec2f, w: f32) -> f32 {
  let kl = length(k);
  let grav = 9.81;
  let u = g.wind.x; let f = g.wind.y;
  let alpha = 0.076 * pow(u*u/(f*grav), 0.22);
  let wp = 22.0 * pow(grav*grav/(u*f), 1.0/3.0);
  let sig = select(0.09, 0.07, w <= wp);
  let r = exp(-(w-wp)*(w-wp)/(2.0*sig*sig*wp*wp));
  let s = alpha*grav*grav/pow(w,5.0) * exp(-1.25*pow(wp/w,4.0)) * pow(3.3, r);
  let dir = vec2f(cos(g.wind.z), sin(g.wind.z));
  let c = dot(k/kl, dir);
  // 波長が短いほど向きが散る
  let ratio = w/wp;
  let spread = clamp(9.0*pow(ratio, -1.6), 0.6, 9.0);
  let d = pow(max(0.5+0.5*c, 0.0), spread);
  let norm = sqrt(spread+0.6)/(2.0*sqrt(PI)) ;
  let fade = exp(-kl*kl*0.00006);
  return s * d * norm * fade * (0.5*sqrt(grav/kl)) / kl;
}
fn gauss(n: vec2u, layer: u32) -> vec2f {
  let h = hash22(n + vec2u(layer*7919u+17u, layer*104729u+3u));
  let r = sqrt(-2.0*log(max(h.x, 1e-7)));
  return r*vec2f(cos(2.0*PI*h.y), sin(2.0*PI*h.y));
}
fn h0(n: vec2u, layer: u32, dk: f32) -> vec2f {
  let i = vec2i(n) - select(vec2i(0), vec2i(i32(N)), n >= vec2u(N/2u));
  let k = vec2f(i)*dk; let kl = length(k);
  let b = band(layer);
  if (kl < max(b.x, dk*0.5) || kl >= b.y || any(n == vec2u(N/2u))) { return vec2f(0.0); }
  return (0.96+0.53*g.wave.w) * gauss(n, layer) * 0.5 * sqrt(spectrum(k, sqrt(9.81*kl))) * dk;
}
fn mul(a: vec2f, b: vec2f) -> vec2f { return vec2f(a.x*b.x-a.y*b.y, a.x*b.y+a.y*b.x); }

@compute @workgroup_size(8,8,1)
fn main(@builtin(global_invocation_id) id: vec3u) {
  let dk = 2.0*PI/g.len[id.z];
  let n = id.xy; let m = (vec2u(N)-n) % vec2u(N);
  let i = vec2i(n) - select(vec2i(0), vec2i(i32(N)), n >= vec2u(N/2u));
  let k = vec2f(i)*dk; let kl = max(length(k), 1e-6);
  let ph = sqrt(9.81*kl)*g.eye.w;
  // 波は k の向きへ進む
  let e = vec2f(cos(ph), -sin(ph));
  let a = h0(n, id.z, dk); let b = h0(m, id.z, dk);
  let h = mul(a, e) + mul(vec2f(b.x, -b.y), vec2f(e.x, -e.y));
  let ih = vec2f(-h.y, h.x);
  let dx = ih*k.x/kl; let dz = ih*k.y/kl;
  let sx = ih*k.x; let sz = ih*k.y;
  let xx = -h*k.x*k.x/kl; let zz = -h*k.y*k.y/kl; let xz = -h*k.x*k.y/kl;
  let j = (id.z*N*N + n.y*N + n.x)*2u;
  // 実数の場を2つずつ、1つの複素数に詰める
  data[j] = vec4f(dx + vec2f(-dz.y, dz.x), h + vec2f(-xz.y, xz.x));
  data[j+1u] = vec4f(sx + vec2f(-sz.y, sz.x), xx + vec2f(-zz.y, zz.x));
}
