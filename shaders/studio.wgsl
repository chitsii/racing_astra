// Cylindrical light stage. The primary, virtual and specular rays use the
// same room geometry so long luminous strips track the curvature of the paint.
const WIDTH=18.4;
const HEIGHT=8.64;
fn studio_mode()->bool{return g.clock.y<0.;}
fn virtual_image(id:u32)->bool{return studio_mode() && ((id>11u && id<=22u) || id>=230u);}
fn porcelain()->bool{return g.clock.y== -2.;}
fn violet()->bool{return g.clock.y== -3.;}
fn stage_frame()->mat3x3f{
    let x=light.cars[0][1].xyz;
    let z=light.cars[0][2].xyz;
    return mat3x3f(x,cross(z,x),z);
}
fn stage_center()->vec3f{
    let lift=select(0.,g.clock.x,g.clock.y== -4.);
    return light.cars[0][0].xyz-stage_frame()[1]*lift;
}
fn stand_coord(pos:vec3f)->vec3f{return transpose(stage_frame())*(pos-stage_center());}
fn flip_position(pos:vec3f)->vec3f{
    let u=stage_frame()[1];
    return pos-2.*u*dot(pos-stage_center(),u);
}
fn view_origin(id:u32)->vec3f{
    if virtual_image(id){return flip_position(g.eye.xyz);}
    return g.eye.xyz;
}
fn accent_color()->vec3f{
    if g.clock.y== -4.{return vec3f(.063,.87,.692);}
    if violet(){return vec3f(.053,.45,1.);}
    if porcelain(){return vec3f(.127,.481,.92);}
    return vec3f(1.,.119,.012);
}
fn cool_box()->vec3f{
    return select(vec3f(.86,.932,1.),vec3f(.117,.69,1.29),violet());
}
fn warm_box()->vec3f{
    return select(vec3f(1.,.95,.838),vec3f(1.23,.076,.417),violet());
}
fn perimeter(o:vec3f,d:vec3f)->f32{
    let p=dot(o.xz,d.xz);
    let k=max(.00001,dot(d.xz,d.xz));
    return (sqrt(max(0.,p*p+k*(WIDTH*WIDTH-dot(o.xz,o.xz))))-p)/k;
}
fn stripe(dist:f32,w:f32,blur:f32)->f32{
    return (1.-smoothstep(w-blur,w+blur,abs(dist)))*sat(1.38*w/blur);
}
fn badge(x:f32,y:f32)->f32{
    let p=vec2f(x*.135+.5,.5-y*.54);
    if any(p<vec2f(0.))||any(p>vec2f(1.)){return 0.;}
    return textureSampleLevel(maps,rep,p*vec2f(.996,.249)+vec2f(.002,.0005),82,0.).r;
}
fn wall_color(p:vec3f,blur:f32,detail:bool)->vec3f{
    let u=atan2(p.z,p.x)/6.2831853;
    let dx=(fract(u*4.+.5)-.5)*28.902;
    let x=abs(dx);
    let y=p.y;
    let b=blur+.009;
    let key=select(warm_box(),cool_box(),sin(u*6.2831853-.85)<0.);
    let strip=accent_color();
    let cloud=exp(-abs(y-3.4)*.46);
    let panels=fract(u*56.+.5);
    let plank=1.-.106*panels;
    var c=vec3f(.055,.071,.093)*(.38+cloud)*plank;
    if porcelain(){c=vec3f(.83,.927,1.016)*(.55+cloud*.81)*plank;}
    if violet(){c=key*vec3f(.092,.077,.16)*(.52+cloud);}
    let recess=stripe(y-3.62,2.198,b);
    let border=stripe(x-9.87,4.036,b);
    let bay=recess*border;
    c*=1.-.77*bay;
    let softbox=stripe(x-9.87,3.69,b)*stripe(y-3.82,1.66,b);
    let divider=1.-stripe(fract((x-6.18)/1.845+.5)-.5,.012,b*.39);
    let panel=softbox*divider;
    c+=key*panel*select(3.27,7.91,porcelain())*(.84+.16*cloud);
    c+=key*.182*exp(-.62*abs(x-9.89)-.83*abs(y-3.9));
    let rails=stripe(y-.51,.047,b)+.37*stripe(y-.698,.017,b)+.83*stripe(y-6.873,.071,b);
    c+=strip*(rails*6.47+.41*exp(-abs(y-.52)*5.2));
    c+=key*stripe(y-8.18,.14,b)*6.;
    if detail{
        let mark=badge(dx,y-3.23);
        let fade=1.-smoothstep(.04,.42,b);
        c=mix(c,select(key*1.74,vec3f(.022,.032,.061),porcelain()),smoothstep(.16,.94,mark)*fade);
        let seam=stripe(panels-.5,.003,b*.45)*(1.-softbox);
        let lower=stripe(y-1.138,.014,b);
        c*=1.-.525*max(seam,lower);
        let vent=fract(u*748.);
        let fins=step(6.99,y)*step(y,7.95);
        c*=1.-fins*(.56+.35*stripe(vent-.5,.101,b*4.6));
        c+=vec3f(.124)*stripe(y-6.16,.011,b);
    }
    return c;
}
fn canopy_color(p:vec3f,b:f32)->vec3f{
    let radius=length(p.xz);
    let d=abs(p.z);
    let x=abs(p.x);
    let key=select(warm_box(),cool_box(),p.z>0.);
    let soft=stripe(d-2.5,.574,b)*stripe(x,5.6,b)
        +stripe(d-4.4,.18,b)*stripe(x,4.76,b)
        +stripe(x-6.13,.22,b)*stripe(d,4.55,b);
    let rim=stripe(radius-8.47,.248,b)+.75*stripe(radius-9.22,.078,b);
    let halo=stripe(radius-12.22,1.55,b);
    let base=select(vec3f(.061,.074,.099),vec3f(1.42,1.51,1.61),porcelain());
    return base+key*(soft*12.45+rim*9.27+halo*2.3+.88*exp(-.19*abs(radius-3.55)));
}
fn room_ray(o:vec3f,d:vec3f,rough:f32,detail:bool)->vec3f{
    let wall=perimeter(o,d);
    let top=(HEIGHT-o.y)/max(.0001,d.y);
    let t=min(wall,top);
    let p=o+d*t;
    let blur=.009+t*rough*rough*.452;
    if top<wall{return canopy_color(p,blur);}
    let c=wall_color(p,blur,detail);
    return c*(1.-smoothstep(.1,1.6,-p.y));
}
fn gallery_radiance(world:vec3f,dir:vec3f,rough:f32)->vec3f{
    let o=stand_coord(world);
    let d=transpose(stage_frame())*dir;
    var c=room_ray(o,d,rough,false);
    let floor_color=select(vec3f(.067,.082,.094),vec3f(.68,.721,.79),porcelain());
    c=mix(c,floor_color,smoothstep(.04,.097+rough*.26,-d.y));
    let hemi=mix(floor_color,vec3f(1.18,1.212,1.245),sat(.57+.71*d.y));
    return mix(c,hemi,smoothstep(.169,.686,rough));
}
fn display_irradiance(pos:vec3f,n:vec3f)->vec3f{
    let p=stand_coord(pos);
    let q=transpose(stage_frame())*n;
    let fill=select(.217,.588,porcelain());
    let key=sat(dot(q,vec3f(.384,.755,.537)));
    let edge=sat(dot(q,vec3f(-.284,.49,-.824)));
    let strip=mix(cool_box(),warm_box(),.5);
    var e=vec3f(fill)+cool_box()*key*1.19+warm_box()*edge*1.29;
    e+=strip*(.376*abs(q.x)+.23*abs(q.z)+.31*sat(q.y));
    let k=exp(-.83*max(0.,p.y)*4.2);
    e*=1.-.61*k;
    e+=vec3f(1.,.157,.016)*g.clock.x*62.*exp(-6.1*abs(p.x+2.32)-5.*abs(p.y-.267));
    return e;
}
fn floor_finish(p:vec3f,d:vec3f,b:f32)->vec4f{
    let radius=length(p.xz);
    let angle=atan2(p.x,p.z)/6.2831853;
    let noise=textureSampleLevel(maps,rep,p.xz*.0927,1,1.).rgb;
    let fleck=textureSampleLevel(maps,rep,p.xz*.93,0,1.).x;
    let apron=1.-smoothstep(4.19,4.215,radius);
    let spot=exp(-.032*radius*radius);
    let lightbox=mix(warm_box(),cool_box(),smoothstep(-3.5,3.5,p.z));
    var c=select(vec3f(.05,.067,.086),vec3f(.71,.74,.79),porcelain());
    c*=.618+apron*.16+spot*.406+dot(noise,vec3f(.108))+fleck*.107;
    let rim=stripe(radius-4.068,.026,b);
    let notches=stripe(fract(angle*160.+.5)-.5,.053,b*5.)*stripe(radius-3.906,.068,b);
    let edge=stripe(radius-4.227,.052,b)+stripe(radius-4.71,.022,b);
    let light_band=stripe(radius-5.04,.069,b);
    let moat=exp(-abs(radius-5.04)*2.99);
    c*=1.-.81*edge;
    c+=accent_color()*(rim*1.62+notches*.37+light_band*3.4+moat*.291);
    c+=lightbox*exp(-abs(radius-12.)*1.63)*.118;
    let segments=stripe(fract(angle*32.-.5)-.5,.00213,b*.39)*step(4.21,radius);
    c*=1.-.47*segments;
    let under=(abs(p.xz)-vec2f(1.71,.661))/vec2f(.772,.533);
    let core=length(max(vec2f(0.),under));
    let drop=exp(-core*core);
    var occlusion=1.-drop*.944;
    if radius<3.3{
        for(var k=4u;k<8u;k++){
            let wheel=stand_coord(instances[k].model[3].xyz);
            let span=(abs(p.xz-wheel.xz)-vec2f(.151,.116))/vec2f(.26,.188);
            let edge=length(max(span,vec2f(.0)));
            occlusion*=1.-.94*exp(-edge*edge);
        }
    }
    let height=select(0.,g.clock.x,g.clock.y== -4.);
    occlusion=mix(occlusion,1.-drop*.31,smoothstep(.0,1.42,height));
    let burn=select(g.clock.x,0.,g.clock.y== -4.)*23.*exp(-3.4*abs(p.x+2.49)-2.83*abs(abs(p.z)-.568));
    c+=vec3f(1.,.182,.032)*burn;
    let gloss=(.18+.24*pow(1.-sat(-d.y),4.))*(.95+.06*noise.x);
    let spec=gloss*mix(.388,1.,apron)*mix(.363,1.,occlusion);
    return vec4f(c*occlusion,spec);
}
fn ground_image(pos:vec3f)->vec4f{
    let o=stand_coord(g.eye.xyz);
    let d=normalize(stand_coord(pos)-o);
    return floor_finish(o+d*(o.y/max(.0001,-d.y)),d,.012);
}
struct RoomRay{
    @builtin(position) pos:vec4f,
    @location(0) direction:vec3f,
}
@vertex fn room_vs(@builtin(vertex_index) i:u32)->RoomRay{
    let q=vec2f(f32((i<<1u)&2u),f32(i&2u))*2.-1.;
    let direction=(g.ivp*vec4f(q,.5,1.)).xyz;
    return RoomRay(vec4f(q,.000001,1.),direction);
}
@fragment fn room(v:RoomRay)->MaterialPixel{
    let o=stand_coord(g.eye.xyz);
    let d=transpose(stage_frame())*normalize(v.direction);
    let floor_t=o.y/max(.00001,-d.y);
    let wall=perimeter(o,d);
    if floor_t<wall{
        let p=o+d*floor_t;
        let b=clamp(floor_t*floor_t/(max(.18,o.y)*g.res.y)*.27,.004,.22);
        let layer=floor_finish(p,d,b);
        let bounced=room_ray(p,vec3f(d.x,-d.y,d.z),.17,true);
        return MaterialPixel(vec4f(layer.xyz+bounced*layer.w,floor_t*.001),vec4f(.5,.5,0.,0.));
    }
    return MaterialPixel(vec4f(room_ray(o,d,0.,true),wall*.001),vec4f(.5,.5,0.,0.));
}
