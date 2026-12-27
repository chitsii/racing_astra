@group(0) @binding(0) var src: texture_2d_array<f32>;
@group(0) @binding(1) var dst: texture_storage_2d_array<rgba16float, write>;
@compute @workgroup_size(8,8,1)
fn main(@builtin(global_invocation_id) id: vec3u) {
  let d = textureDimensions(dst); if (any(id.xy >= d)) { return; }
  let m = textureDimensions(src)-1u; let p = id.xy*2u; let l = id.z;
  let v = textureLoad(src, min(p, m), l, 0) + textureLoad(src, min(p+vec2u(1u,0u), m), l, 0)
        + textureLoad(src, min(p+vec2u(0u,1u), m), l, 0) + textureLoad(src, min(p+1u, m), l, 0);
  textureStore(dst, id.xy, l, v*0.25);
}
