@group(0) @binding(1) var<storage, read_write> data: array<vec4f>;
var<workgroup> a: array<vec4f, 512>;
var<workgroup> b: array<vec4f, 512>;
fn cm(v: vec4f, t: vec2f) -> vec4f {
  return vec4f(v.x*t.x-v.y*t.y, v.x*t.y+v.y*t.x, v.z*t.x-v.w*t.y, v.z*t.y+v.w*t.x);
}
fn at(line: u32, layer: u32, e: u32, row: bool) -> u32 {
  return (layer*N*N + select(e*N+line, line*N+e, row))*2u;
}
@compute @workgroup_size(256)
fn rows(@builtin(workgroup_id) w: vec3u, @builtin(local_invocation_index) i: u32) {
  for (var q = 0u; q < 2u; q++) { let e = i+q*256u; let s = at(w.y, w.z, reverseBits(e)>>23u, true); a[e] = data[s]; b[e] = data[s+1u]; }
  workgroupBarrier();
  for (var st = 0u; st < 9u; st++) {
    let half = 1u<<st; let j = i&(half-1u); let p = ((i>>st)<<(st+1u))+j; let r = p+half;
    let an = PI*f32(j)/f32(half); let t = vec2f(cos(an), sin(an));
    let x = cm(a[r], t); let y = cm(b[r], t); let u = a[p]; let v = b[p];
    a[p] = u+x; a[r] = u-x; b[p] = v+y; b[r] = v-y;
    workgroupBarrier();
  }
  for (var q = 0u; q < 2u; q++) { let e = i+q*256u; let s = at(w.y, w.z, e, true); data[s] = a[e]; data[s+1u] = b[e]; }
}
@compute @workgroup_size(256)
fn cols(@builtin(workgroup_id) w: vec3u, @builtin(local_invocation_index) i: u32) {
  for (var q = 0u; q < 2u; q++) { let e = i+q*256u; let s = at(w.y, w.z, reverseBits(e)>>23u, false); a[e] = data[s]; b[e] = data[s+1u]; }
  workgroupBarrier();
  for (var st = 0u; st < 9u; st++) {
    let half = 1u<<st; let j = i&(half-1u); let p = ((i>>st)<<(st+1u))+j; let r = p+half;
    let an = PI*f32(j)/f32(half); let t = vec2f(cos(an), sin(an));
    let x = cm(a[r], t); let y = cm(b[r], t); let u = a[p]; let v = b[p];
    a[p] = u+x; a[r] = u-x; b[p] = v+y; b[r] = v-y;
    workgroupBarrier();
  }
  for (var q = 0u; q < 2u; q++) { let e = i+q*256u; let s = at(w.y, w.z, e, false); data[s] = a[e]; data[s+1u] = b[e]; }
}
