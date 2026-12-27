struct AuxView{vp:mat4x4f, eye:vec4f}
@group(1) @binding(0) var<uniform> camera:AuxView;
@vertex fn aux_vertex(a:Input)->Pix{
    var v=basis_vertex(a);
    v.pos=camera.vp*vec4f(v.p,1.);
    return v;
}
@fragment fn masked(v:Pix){
    if opacity(v)<.418{discard;}
}
@fragment fn capture(v:Pix)->@location(0) vec4f{
    let kind=v.mat.x;let k=v.mat.y;
    var col=srgb(v.color.rgb);
    if kind==1u{col=instances[v.id].paint.rgb;}
    if kind==3u{col=vec3f(.016,.027,.041);}
    if kind==10u||kind==45u {col=vec3f(.053);}
    if kind==44u {col=vec3f(.194,.08,.034);}
    if kind==12u {
        col=vec3f(.09,.128,.061);
        if g.clock.y==3.{col=vec3f(.301,.129,.048);}
        if g.clock.y==4.{col=vec3f(.58,.67,.81);}
        if g.clock.y==5.{col=vec3f(.065,.072,.08);}
    }
    if kind==14u{
        let leaf=plant(v);if leaf.a<.42{discard;}
        col*=srgb(leaf.rgb);
        if g.clock.y==4.{col=mix(col,vec3f(.51,.65,.8),leaf.g*.45);}
    }
    if kind==55u||kind==56u{col=vec3f(.51,.85,.95);}
    if kind==13u{col*=.17;}
    if kind==20u && mesh_fence(v.uv)<.48{discard;}
    if kind==17u||kind==21u{col=billboard(k,v.uv);}
    let n=normalize(v.n);
    let ndl=mix(max(.0,dot(n,g.sun.xyz)),abs(dot(n,g.sun.xyz)),.24);
    var lit=col*(sky_color(vec3f(-.1,1.,.4),4.)*(.38+.43*n.y)+sunlight()*(.073+.19*ndl));
    if kind==4u{lit+=vec3f(1.,.001,.002)*(.5+instances[v.id].attr.x*6.);}
    if kind==5u||kind==8u{lit+=col*(1.+instances[v.id].attr.y*11.);}
    if kind==47u||kind==49u{lit+=col*f32(k)*1.03;}
    if kind==46u{lit+=vec3f(.01,1.39,2.23);}
    if kind==65u||(kind==64u&&k==1u){lit+=col*2.41;}
    if kind==66u{lit+=vec3f(.014,.79,1.13);}
    if kind==16u{lit+=col*f32(k)*(.12+.72*g.weather.y);}
    if kind==15u||kind==61u{
        let uv=vec2f(dot(v.p,vec3f(n.z,0.,-n.x)),v.p.y)/vec2f(2.33,3.12);
        let cell=hash21(floor(uv));
        let lamps=step(.665,cell)*g.weather.y*step(.24,fract(uv.y));
        lit=mix(lit,vec3f(.045,.067,.091),.53)+mix(vec3f(.5,.32,.18),vec3f(.39,.58,.95),cell)*lamps;
    }
    return vec4f(lit,1.);
}
