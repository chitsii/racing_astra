// Architectural surfaces in the high city. UV units on cut blocks are
// meters and every block carries its own window pitch and interior layout.
struct TowerSkin{base:vec3f,light:vec3f,n:vec3f,rough:f32,metal:f32}
fn tower_skin(v:Pix,n:vec3f,c:vec3f,view:vec3f,dist:f32)->TowerSkin{
    let style=v.mat.y;
    let pitch=vec2f(1.57+.18*f32(style%5u),3.164+.451*f32((style>>3u)%5u));
    let unit=v.uv/pitch;
    let tile=floor(unit);
    let coord=fract(unit);
    let blur=min(fwidth(unit),vec2f(.45));
    let dx=select(.046,.116,(style&1u)==0u);
    let dy=select(.074,.195,(style&2u)==0u);
    let aperture=vec2f(1.)-smoothstep(vec2f(.49)-vec2f(dx,dy)-blur*.56,vec2f(.49)-vec2f(dx,dy)+blur*.57,abs(coord-.5));
    let pane=aperture.x*aperture.y;
    let seed=f32(style)+floor(v.p.y/43.)*.77;
    let box=vec2f(1.+f32((style>>6u)%4u),1.);
    let room=floor(unit/box);
    let tint=hash21(room+seed*vec2f(1.377,37.194));
    let strip=hash21(vec2f(seed,tile.y));
    let xx=normalize(vec3f(-n.z,.0001,n.x));
    let gloss=clamp(dot(n,view),.07,1.);
    let sinV=vec2f(dot(view,xx),view.y);
    let parallax=sinV/max(.13,gloss);
    let back=fract(unit/box)-.5-parallax*.124/box;
    let shade=sat(.67-back.y*1.29);
    let blind=step(coord.y,.25+tint*1.1);
    let wall=1.-smoothstep(.48,.512,max(abs(back.x),abs(back.y)));
    let slab=smoothstep(.331,.385,back.y)*(1.-smoothstep(.42,.47,back.y))*wall;
    let ceiling=slab*(.34+.66*step(.16,fract(back.x*2.1)));
    let roomshade=select(.293,.49+.51*tint,strip>.24);
    let indoor=roomshade*(.35+.4*wall*shade+.22*blind+1.26*ceiling);
    let lamp=step(.57-.26*strip,tint)*indoor;
    let night=smoothstep(.14,.98,g.weather.y);
    let color=mix(vec3f(.291,.639,1.),vec3f(.866,.955,1.),step(.44,strip));
    let warm=mix(color,vec3f(1.,.629,.271),step(.58,hash21(tile+seed)));
    let glow=warm*(lamp*(.088+night*1.714));
    // Dense bands of lights blend to the lit floor average in the distance.
    let detail=1.-smoothstep(440.,1680.,dist);
    let e=mix(vec3f(.64,.72,1.)*(.014+.28*night),glow,detail)*pane;
    let ribs=select(vec3f(.041,.056,.072),vec3f(.32,.364,.42),(style&32u)==0u);
    let base=mix(ribs,c*(.61+.43*tint+.47*indoor),pane);
    let normal=normalize(n+xx*((hash21(tile)-.5)*.035*detail));
    let reflected=reflect(-view,normal);
    let sector=vec2f(atan2(reflected.z,reflected.x)*23.5,reflected.y*15.7);
    let skyline=smoothstep(-.3,.16,4.*(hash21(vec2f(floor(sector.x),seed))- .23)-sector.y);
    let silhouette=skyline*(1.-smoothstep(.19,.61,reflected.y))*pane;
    return TowerSkin(base*(1.-.38*silhouette),e,normal,mix(.42,.134+.08*strip,pane),.31+.42*pane);
}
fn envelope(v:Pix,n:vec3f,c:vec3f,dist:f32)->TowerSkin{
    let a=abs(n);
    let plane=select(select(v.p.zy,v.p.xy,a.x<a.z),v.p.xz,a.y>.73);
    let p=plane/vec2f(4.96,3.41);
    let r=abs(fract(p)-.5);
    let bs=fwidth(p)*.64;
    let seam=smoothstep(vec2f(.491)-bs,vec2f(.493)+bs,r);
    let hair=max(seam.x,seam.y);
    let close=1.-smoothstep(51.,611.,dist);
    let panel=hash21(floor(p));
    let vertical=exp(-(1.-fract(p.y))*14.);
    let edge=abs(fract(p*.238)-.5);
    let mark=step(.423,edge.x)*step(.458,edge.y);
    let grille=mark*step(.53,fract(p.x*26.))*step(.968,panel);
    let tone=.86+.156*panel+.031*vnoise(plane*1.75)-.114*vertical;
    let w=1.-close*(.414*hair+.47*grille);
    return TowerSkin(c*tone*w,vec3f(.0),n,.349+.042*panel,.36);
}
fn traffic_grid(v:Pix,n:vec3f)->TowerSkin{
    let block=vec2f(67.)-abs(fract(v.p.xz/134.+.5)-.5)*134.;
    let across=block.x<block.y;
    let x=min(block.x,block.y);
    let z=select(v.p.x,v.p.z,across);
    let dir=sign(select(fract(v.p.z/134.)-.5,fract(v.p.x/134.)-.5,across));
    let span=1.-smoothstep(10.,15.84,x);
    let line=smoothstep(.38,.47,abs(fract(x/3.613)-.5));
    let q=vec2f(floor(x*.277),z*.0682+dir*g.eye.w*1.691);
    let beacon=smoothstep(.27,.435,abs(fract(q.y)-.5))*step(.665,hash21(floor(q)));
    let heads=select(vec3f(1.,.139,.021),vec3f(.286,.674,1.),dir>0.);
    let glow=span*(heads*beacon+.283*line*vec3f(.81,.644,.19))*(.068+.94*g.weather.y);
    return TowerSkin(mix(vec3f(.116,.153,.217),vec3f(.084,.117,.173),span),glow,n,.65,.15);
}

// The sphere is an enormous 384 x 192 panel display. Map features are
// evaluated in 3D direction space to keep the longitude seam invisible.
fn atlas_display(v:Pix,n:vec3f,view:vec3f,dist:f32)->vec3f{
    let q=vec2f(v.uv.x*384.,v.uv.y*192.);
    let s=floor(q);
    let a=(s.x+.5)*.016362462;
    let h=(s.y-95.5)*.016362462;
    let dir=vec3f(cos(a)*cos(h),sin(h),sin(a)*cos(h));
    let px=fract(q)-.5;
    let coverage=(1.-smoothstep(.27,.517,length(px)));
    let grid=mix(coverage,.69,smoothstep(207.,592.,dist));
    let uv=dir.xy*4.7+dir.z*vec2f(1.216,4.13)+vec2f(22.,59.);
    let r=vnoise(uv)*.467+vnoise(uv*2.51)*.215+vnoise(dir.yz*3.28)*.228+vnoise(uv*5.852)*.09;
    let low=vec3f(.004,.11,.69);
    let water=mix(low,vec3f(.011,.52,.98),pow(r,3.)*4.);
    let land=mix(vec3f(.057,1.48,1.96),vec3f(.047,.689,.888),smoothstep(.541,.66,r));
    let ports=smoothstep(.825,.969,hash21(s))*smoothstep(.542,.566,r);
    let stripe=smoothstep(vec2f(.471),vec2f(.496),abs(fract(q/16.+.5)-.5));
    let meridian=sin((h+.36)*9.41+g.eye.w*1.34);
    let glow=mix(water,land,smoothstep(.535,.543,r))*grid;
    let outline=(1.-smoothstep(.007,.018,abs(r-.541)))*.687;
    let limb=pow(1.-sat(dot(n,view)),2.79);
    let light=glow+vec3f(.035,.17,.31)*max(stripe.x,stripe.y)+vec3f(1.,.357,.084)*ports*2.07;
    return (light+vec3f(.145,.87,1.)*(outline+limb*2.37+.4*smoothstep(.979,1.,meridian)))*(1.66-.759*g.weather.y);
}
