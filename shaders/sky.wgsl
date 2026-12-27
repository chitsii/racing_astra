// 大気の一次散乱を全方位の表に焼く。
@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var dst: texture_storage_2d_array<rgba16float, write>;
const RAY = vec3f(5.8e-6, 13.5e-6, 33.1e-6);
const OZ = vec3f(0.65e-6, 1.88e-6, 0.085e-6);
fn hit(o: vec3f, d: vec3f, r: f32) -> f32 {
  let b = dot(o,d); let c = dot(o,o)-r*r; let h = b*b-c;
  if (h < 0.0) { return -1.0; } return -b+sqrt(h);
}
fn dens(h: f32) -> vec3f { return vec3f(exp(-h/8000.0), exp(-h/1200.0), max(0.0, 1.0-abs(h-25000.0)/15000.0)); }
// Thin curtains above the northern range. View rays cross a tapered strip of
// ionized air, with green emission below and a longer violet tail above.
fn curtains(d:vec3f)->vec3f{
  let tick=g.eye.w*.02;
  let ray=normalize(vec2f(d.x+.0001,d.z));
  var out=vec3f(0.);
  for(var i=0;i<3;i++){
    let z=f32(i);
    let u=ray*1.95+vec2f(tick*.09+z*23.,317.6+z*51.);
    let flow=vnoise(u*1.59)+.26*vnoise(5.4*u)+.044*vnoise(11.2*u);
    let band=d.y-(.005+z*.079+.24*flow);
    let ribs=pow(vnoise(u*87.+flow*15.4),2.);
    let fold=vnoise(u*13.+flow*9.);
    let strength=smoothstep(-.012,.052,band)*exp(-abs(band)*8.55);
    let profile=mix(vec3f(.013,.81,.482),vec3f(.41,.066,.918),smoothstep(.078,.251,band));
    out+=profile*strength*1.3*(.2+.47*ribs+fold*.62)*smoothstep(.17,.64,flow);
  }
  return out*(.88+.12*sin(g.eye.w*.37))*(1.-smoothstep(.64,.99,d.y));
}
fn night_at(d:vec3f)->vec3f{
  let urban=g.clock.y==2.||g.clock.y==5.;
  let covered=smoothstep(.09,.55,g.wave.w);
  let horizon=select(vec3f(.045,.081,.166),vec3f(.143,.094,.189),urban);
  let polar=g.clock.y==4.;
  let angle=1.-sat(dot(g.sun.xyz,d));
  let halo=exp(-angle*61.)*.169+exp(-angle*1432.)*.201;
  var c=mix(horizon,vec3f(.002,.009,.041),1.-exp(-d.y*6.54))+
      halo*vec3f(.39,.68,1.)*(1.-covered*.93);
  if polar{c+=curtains(d)*(1.-covered*.96);}
  return c+vec3f(.025,.032,.061)*covered;
}
@compute @workgroup_size(8,8,1)
fn main(@builtin(global_invocation_id) id: vec3u) {
  let size = vec2f(textureDimensions(dst));
  let uv = (vec2f(id.xy)+0.5)/size;
  let y = 1.0-2.0*uv.y; let el = sign(y)*y*y*0.5*PI; let az = (uv.x-0.5)*2.0*PI;
  var d = vec3f(cos(el)*cos(az), sin(el), cos(el)*sin(az));
  if g.clock.y==11.{
    textureStore(dst,id.xy,0u,vec4f(deep_sky(d),1.));return;
  }
  let below = d.y < 0.0; d.y = abs(d.y); // 水平線の下は折り返す
  if g.sun.w<1.{
    textureStore(dst,id.xy,0u,vec4f(night_at(d)*select(1.,.4,below),1.));
    return;
  }
  let o = vec3f(0.0, EARTH+30.0, 0.0);
  let mie = mix(5.0e-6, 2.0e-5, g.wave.w);
  let end = hit(o, d, EARTH+80000.0);
  var sum = vec3f(0.0); var od = vec3f(0.0); var ms = vec3f(0.0); var prev = 0.0;
  let mu = dot(d, g.sun.xyz);
  let pr = 0.0597*(1.0+mu*mu);
  let gg = 0.78; let pm = 0.1194*(1.0-gg*gg)*(1.0+mu*mu)/((2.0+gg*gg)*pow(1.0+gg*gg-2.0*gg*mu, 1.5));
  for (var i = 0; i < 40; i++) {
    let t1 = end*pow((f32(i)+1.0)/40.0, 2.0); let dt = t1-prev; let t = prev+0.5*dt; prev = t1;
    let p = o+d*t; let rho = dens(length(p)-EARTH)*dt; od += rho*0.5;
    let le = hit(p, g.sun.xyz, EARTH+80000.0); var lo = vec3f(0.0);
    for (var j = 0; j < 8; j++) { let lt = le*(f32(j)+0.5)/8.0; lo += dens(length(p+g.sun.xyz*lt)-EARTH)*le/8.0; }
    let tv = exp(-(RAY*od.x+mie*1.1*od.y+OZ*od.z));
    let tl = exp(-(RAY*lo.x+mie*1.1*lo.y+OZ*lo.z));
    sum += tv*tl*(RAY*rho.x*pr + mie*rho.y*pm);
    ms += tv*sqrt(tl)*(RAY*rho.x+mie*rho.y)*0.022;
    od += rho*0.5;
  }
  var c = (sum+ms)*g.sun.w;
  // 嵐の雲底: 暗い鉛色。太陽の方角にだけ、消えかけた金色を残す
  let gold = vec3f(1.0,0.62,0.28)*pow(sat(mu*0.5+0.5), 14.0)*exp(-d.y*7.0)*0.55*mix(1.0, smoothstep(1500.0,14000.0,g.wave.x), g.grid.w);
  let over = mix(vec3f(0.165,0.196,0.205), vec3f(0.070,0.086,0.093), smoothstep(0.0,0.45,d.y)) + gold;
  c = mix(c, over, smoothstep(0.08, 0.72, g.wave.w));
  if g.sun.y < .035 {
    let glow=pow(sat(mu*.5+.5),8.)*exp(-d.y*8.);
    let zenith=vec3f(.016,.044,.168);let city=vec3f(.151,.176,.323)+vec3f(.34,.102,.032)*glow;
    c=mix(city,zenith,smoothstep(.0,.51,d.y));
  }
  if (below) { c *= 0.75; }
  textureStore(dst, id.xy, 0u, vec4f(c, 1.0));
}
