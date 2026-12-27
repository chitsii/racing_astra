@group(0) @binding(0) var atlas: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;
struct V {
    @builtin(position) pos: vec4f,
    @location(0) uv:vec2f,
    @location(1) color:vec4f
}
@vertex fn vert(@location(0) xy:vec2f,@location(1) uv:vec2f,@location(2) tint:vec4f)->V{
    return V(vec4f(xy,0.,1.),uv,tint);
}
@fragment fn frag(v:V)->@location(0) vec4f{
    return vec4f(v.color.rgb,v.color.a*textureSample(atlas,smp,v.uv).r);
}
