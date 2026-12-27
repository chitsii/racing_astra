// A spherical sky preintegrated at each change of lighting. Tangent-plane
// coordinates on the visible hemisphere avoid seams when the camera rolls.
fn turbulence_at(q:vec2f)->f32{
    var p=q;
    var a=.508;
    var f=0.;
    for(var i=0;i<8;i++){
        f+=a*vnoise(p);
        p=mat2x2f(1.45,1.414,-1.414,1.45)*p+vec2f(15.17,-1.39);
        a*=.491;
    }
    return f;
}
fn spark_field(v:vec3f,threshold:f32,shine:f32)->vec3f{
    let box=floor(v);
    let q=box.xy+box.z*vec2f(1987.,37.);
    let offset=hash22(bitcast<vec2u>(vec2i(q+18.)));
    let strength=hash21(q+.6);
    let radius=mix(.087,.251,pow(strength,52.));
    let delta=(fract(v)-.246-.508*vec3f(offset,hash21(q-5.)))/radius;
    let intensity=exp(-dot(delta,delta)*1.57)*smoothstep(threshold,1.,strength);
    let color=mix(vec3f(.269,.515,1.),vec3f(1.,.85,.647),hash21(q-3.));
    return color*(shine*intensity);
}
fn nebulae(d:vec3f)->vec3f{
    let up=normalize(vec3f(.29,.861,-.326));
    let u=normalize(cross(up,vec3f(1.,0.,0.)));
    let v=cross(up,u);
    let spin=vec2f(dot(v,d),dot(u,d));
    let distance=dot(d,up);
    let arm=spin*vec2f(3.74,5.881)+distance*4.02;
    let lumps=turbulence_at(arm+8.4);
    let filament=turbulence_at(arm*3.87+vec2f(1.68*lumps,.6));
    let knot=turbulence_at(arm*19.65+filament*3.516);
    let rifts=abs(distance+(lumps-.51)*.281+(filament-.5)*.152);
    let band=exp(-rifts*rifts*6.53);
    let bright=exp(-rifts*11.)*band*(.31+1.86*lumps);
    let dusk=vec3f(.004,.007,.026)+band*vec3f(.016,.028,.059);
    let hue=mix(vec3f(.351,.066,.269),vec3f(.041,.188,.541),sat(.32+.66*spin.y+filament*.57));
    let veins=hue*pow(max(.0,knot*.41+.61*filament),3.22);
    let dust=smoothstep(.28,.57,knot*.395+filament*.605);
    let bright_core=vec3f(.511,.366,.247)*sat(knot*filament*2.4)*bright;
    let grit=1.+(vnoise(arm*196.)-.5)*.787;
    var sky=dusk+veins*band*(.66+1.1*bright)+bright_core*grit*dust*.48;
    // Three-dimensional cells preserve round stars even at the poles.
    sky+=spark_field(d*57.36,.921,5.41);
    sky+=spark_field(d*143.2+23.419,.816,3.115);
    sky+=spark_field(d*327.61+17.17,.626,.61+1.53*bright);
    return sky;
}
fn blue_world(n:vec3f,ray:vec3f,sun:vec3f)->vec3f{
    let uv=vec2f(n.x*.971-n.y*.195,n.z*.816-n.y*.572)*9.117+18.875;
    let shift=turbulence_at(uv*1.32);
    let base=turbulence_at(uv*3.412+vec2f(.72,-.92)*shift);
    let hill=turbulence_at(uv*31.1);
    let detail=vnoise(uv*131.);
    let h=base*.514+shift*.441+hill*.103+.024*(detail-.5);
    let map=smoothstep(.552,.561,h);
    let shore=smoothstep(.477,.552,h);
    let arid=smoothstep(.445,.58,shift+hill*.12);
    let dry=mix(vec3f(.063,.174,.079),vec3f(.488,.214,.074),arid);
    let ice=vec3f(.65,.804,.913);
    let rock=mix(dry*(.43+hill),ice,smoothstep(.681,.752,h));
    let atoll=vec3f(.036,.27,.321)*shore;
    let ocean=mix(vec3f(.008,.041,.076),vec3f(.019,.178,.46),base)+atoll;
    let land=mix(ocean,rock,map);
    let storm=uv*vec2f(4.,6.21)+vec2f(base,.753*hill)*.541;
    let swirl=turbulence_at(storm*.41);
    let w=storm+vec2f(2.13*swirl,1.58*swirl);
    let cover=turbulence_at(w)+.58*(swirl-.5);
    let veil=turbulence_at(w*5.3+.671*cover);
    let high=smoothstep(.464,.673,cover+(veil-.5)*.25);
    let near=smoothstep(.49,.65,cover+.11*hill);
    let cirrus=vec3f(.771,.847,.949)*(.612+veil*.61);
    let clouds=mix(land*(1.-.461*near),cirrus,high*.923);
    let mu=dot(n,sun);
    let light=smoothstep(-.12,.113,mu)*pow(max(.024,mu),.54);
    let phase=pow(1.-sat(dot(-ray,n)),3.07);
    let back=pow(sat(dot(ray,sun)),16.);
    let glint=pow(sat(dot(sun,reflect(ray,n))),94.)*(1.-high)*2.54;
    let daylight=clouds*(light*1.71+.136)+vec3f(.82,.883,1.)*glint*(1.-map);
    let light_grid=vnoise(uv*52.);
    let clusters=pow(.61*vnoise(uv*24.)+.39*light_grid,6.);
    let sites=pow(sat((detail-.016)*1.01),8.1);
    let populated=clusters*shore*(1.-near*.92)*(1.-smoothstep(.615,.72,h));
    let road=1.-smoothstep(.002,.029,abs(light_grid-.5));
    let cities=vec3f(1.91,.863,.219)*populated*(sites*23.15+.711+1.577*road)*(1.-sat(mu*4.+.18));
    let edge=mix(vec3f(.063,.246,.641),vec3f(1.,.28,.116),back);
    let blue=vec3f(.014,.067,.149)*(.31+.73*light);
    return mix(daylight+cities+blue,edge*(.217+2.06*light+.94*back),phase);
}
fn companion(ray:vec3f,sun:vec3f,behind:vec3f)->vec3f{
    let centre=normalize(vec3f(-1.,.162,.37))*5.87;
    let t=dot(ray,centre);
    if t<0.{return behind;}
    let point=ray*t-centre;
    let len=length(point);
    let glow=vec3f(.22,.41,.83);
    if len>=1.{return behind+glow*exp(-abs(len-1.)*32.)*.411;}
    let n=point-sqrt(sat(1.-len*len))*ray;
    let coast=turbulence_at(n.zy*4.2+n.x*.81);
    let fine=turbulence_at(n.zy*35.);
    let crag=turbulence_at(n.zy*115.);
    let soil=mix(vec3f(.16,.222,.294),vec3f(.853,.656,.487),smoothstep(.31,.64,coast));
    let diffuse=clamp(dot(n,sun),0.,1.);
    return soil*(.018+1.364*diffuse)*(.21+fine*.93+crag*.5)+glow*(.026+.49*pow(len,17.));
}
// An accretion disk seen edge-on. The lower and upper images of the far
// side bend around the photon ring. Keep this separate from the trail shader.
fn nucleus(d:vec3f,behind:vec3f)->vec3f{
    let axis=normalize(vec3f(1.,.184,.276));
    let u=normalize(cross(axis,vec3f(.18,1.,-.184)));
    let v=cross(u,axis);
    let z=dot(d,axis);
    if z<.37{return behind;}
    let q=vec2f(dot(u,d),dot(v,d))*7.36/z;
    let r=length(q);
    let p=q/max(.001,r);
    let phi=atan2(p.y,p.x);
    let x=q.x;
    let y=q.y;
    let edge=abs(r-1.);
    let shift=pow(.5-.5*p.x,4.);
    let halo=exp(-edge*4.5)*(.41+1.13*shift);
    let radiance=exp(-edge*67.)*1.87+halo;
    let warp=sqrt(sat(1.334-x*x));
    let outer=abs(y)-(.95*warp+.079);
    let bending=.86*exp(-abs(outer)*9.86)*smoothstep(-.04,.22,abs(y))*(.84+.33*sin(phi*83.+x));
    let core=y+.019+.143/(.69+x*x);
    let heat=exp(-abs(core)*19.2)*exp(-abs(x)*.384);
    let strata=vnoise(vec2f(x*.98,core*106.+turbulence_at(q*1.23)*9.4));
    let disc=(.39+.76*strata)*exp(-abs(core)*5.13)*exp(-abs(x)*.621);
    let light=(heat*4.981+disc*1.99)*(.694+strata*.92)*(1.-smoothstep(4.,7.,abs(x)));
    let tint=mix(vec3f(1.,.286,.029),vec3f(1.,.789,.39),sat(heat+.441*halo));
    let gold=vec3f(1.,.387,.103)*(radiance+1.16*bending);
    let hole=vec3f(.0006,.0011,.003)+gold*.257*exp(-edge*19.);
    return mix(hole,behind+gold,smoothstep(.969,1.,r))+tint*light;
}
fn deep_sky(ray:vec3f)->vec3f{
    let axis=normalize(vec3f(-.228,-1.,-.726));
    let centre=axis*1.037;
    let sun=select(normalize(vec3f(.451,-.37,-.087)),normalize(g.sun.xyz-axis*.357),g.sun.w>=1.);
    let intercept=dot(centre,ray);
    let rho2=dot(centre,centre)-intercept*intercept;
    let tangent=ray*intercept-centre;
    let edge=sqrt(max(.0,rho2))-1.;
    let twilight=smoothstep(-.16,.233,dot(tangent,sun));
    let blue=vec3f(.127,.59,1.153);
    let star=sat(dot(sun,ray));
    let haze=mix(blue,vec3f(1.03,.438,.198),pow(star,7.))*(.096+1.41*twilight+.612*star);
    let visible=intercept>0.&&edge<0.;
    if visible{
        let n=tangent-sqrt(sat(1.-rho2))*ray;
        let terrain=blue_world(n,ray,sun);
        return terrain+haze*exp(-abs(edge)*343.)*.896;
    }
    var sky=nebulae(ray);
    sky=companion(ray,sun,sky);
    sky=nucleus(ray,sky);
    if intercept>0.{sky+=haze*(.72*exp(-edge*278.)+.272*exp(-edge*63.))*smoothstep(.02,.193,intercept);}
    return sky;
}
