@group(1) @binding(0) var shadowmap:texture_depth_2d_array;
@group(1) @binding(1) var pcf:sampler_comparison;
@group(1) @binding(2) var localenv:texture_cube<f32>;
@group(1) @binding(3) var envs:sampler;
@group(1) @binding(4) var instruments:texture_2d_array<f32>;

@vertex fn vertex(a:Input)->Pix{
    var v=basis_vertex(a);
    var pos=v.p;
    if virtual_image(a.obj){pos=flip_position(pos);}
    v.pos=g.vp*vec4f(pos-g.eye.xyz,1.);
    return v;
}
fn shade(p:vec3f,n:vec3f,idx:i32)->f32{
    let texel=array<f32,3>(.0244,.0957,.4111)[idx];
    let normalbias=texel*(.46+1.16*(1.-abs(dot(n,g.sun.xyz))));
    let h=light.shadows[idx]*vec4f(p+n*normalbias,1.);
    let uv=vec2f(h.x*.5+.5,.5-h.y*.5);
    let z=h.z-texel*.00037;
    var sum=0.;
    let s=1./2048.;
    for(var k=0;k<4;k++){
        let q=array<vec2f,4>(vec2f(-.74,-.46),vec2f(.46,-.74),vec2f(.74,.46),vec2f(-.46,.74))[k];
        sum+=textureSampleCompareLevel(shadowmap,pcf,uv+q*s,idx,z);
    }
    return sum*.25;
}
fn shadow(p:vec3f,n:vec3f,dist:f32)->f32{
    if dist>395.{return 1.;}
    let idx=select(select(2,1,dist<91.),0,dist<23.);
    let q=shade(p,n,idx);
    let blend=smoothstep(.85,1.,dist/array<f32,3>(23.,91.,395.)[idx]);
    if blend>.01 && idx<2{return mix(q,shade(p,n,idx+1),blend);}
    return mix(q,1.,select(0.,blend,idx==2));
}
fn environment(dir:vec3f,rough:f32,p:vec3f)->vec3f{
    let r=normalize(dir);
    if studio_mode(){return gallery_radiance(p,r,rough);}
    var skyCol=sky_color(r,clamp(rough*5.,.2,5.));
    let illum=sky_color(vec3f(.11,.89,.16),4.);
    let horizon=smoothstep(-.15*rough,.041+.172*rough,r.y);
    let floorCol=(vec3f(.05,.057,.062)+.074*vec3f(.5,.51,.56)*rough)*(illum+.19*sunlight());
    let mist=pow(1.-abs(r.y),7.);
    var c=mix(floorCol*(.72+.43*mist),skyCol,horizon);
    if g.clock.y==11.{c=skyCol*.84+vec3f(.029,.048,.094);}
    if g.clock.y!=11.&&r.y>.01&&rough<.62 {
        let q=r.xz/(r.y+.09);
        let noise=vnoise(q*1.32)+.42*vnoise(q*3.9)+.18*vnoise(q*8.42);
        let cloud=smoothstep(.84,1.29,noise)*(.7-rough);
        c=mix(c,illum*1.12+.097*sunlight(),cloud*horizon);
    }
    let local=textureSampleLevel(localenv,envs,r,0.);
    let fade=1.-smoothstep(28.,155.,distance(p,light.primary.xyz));
    var l=local;
    if rough>.13 && rough<.58 && fade>.01{
       let x=vec3f(-r.z,0.,r.x);let y=cross(x,r);
       let s=rough*rough*.39;
       l+=(textureSampleLevel(localenv,envs,r+x*s,0.)+textureSampleLevel(localenv,envs,r-x*s,0.)+
            textureSampleLevel(localenv,envs,r+y*s,0.)+textureSampleLevel(localenv,envs,r-y*s,0.));
       l*=.2;
    }
    let w=fade*(1.-smoothstep(.24,.72,rough));
    return c*(1.-l.a*w)+l.rgb*w;
}
fn fogged(c:vec3f,ray:vec3f,dist:f32)->vec3f{
    if g.clock.y==11.{
        let f=exp(-dist*vec3f(.00052,.00048,.00041));
        let rim=vec3f(.114,.189,.46)*(.182+.286*sat(g.sun.w*.096));
        return c*f+rim*(1.-f);
    }
    if g.clock.y==14.{
        let alt=g.eye.y+dist*ray.y;
        let floorFog=1.-smoothstep(-11.,174.,alt);
        let height=smoothstep(.03,.51,ray.y);
        let farSky=sky_color(vec3f(ray.x,max(.06,ray.y+.04),ray.z),3.);
        let sunset=1.-smoothstep(.01,.634,g.sun.y);
        let cold=mix(vec3f(.218,.443,.738),vec3f(.621,.457,.381),sunset);
        let bounce=select(cold,vec3f(.038,.057,.156),g.sun.w<1.);
        let haze=mix(farSky*.91,bounce,.66*floorFog+.313*(1.-height));
        let trans=exp(-dist*(.000645+.000847*g.wave.w+.00138*floorFog));
        return mix(haze,c,trans);
    }
    if g.clock.y==13.{
        let fog=harbor_haze(g.sun.w,g.wave.w,g.sampling.w);
        let trans=exp(-dist*(.000576+.000509*g.wave.w));
        let height=smoothstep(.0,.337,ray.y);
        let ceiling=sky_color(ray,3.)*mix(.88,.57,g.wave.w);
        return mix(mix(fog,ceiling,height),c,trans);
    }
    let haze=mix(.000535,.00143,g.wave.w*g.wave.w);
    let f=exp(-dist*haze*vec3f(.96,1.084,1.166));
    let skyRad=sky_color(vec3f(ray.x,max(.049,ray.y+.031),ray.z),3.);
    return c*f+skyRad*(1.-f)*.81;
}
fn fresnel(f0:vec3f,nDotV:f32)->vec3f{
    return f0+(1.-f0)*pow(1.-sat(nDotV),5.);
}
fn ggx(n:vec3f,l:vec3f,v:vec3f,r:f32,f0:vec3f)->vec3f{
    let h=normalize(l+v);let nl=sat(dot(n,l));let nv=max(.003,dot(n,v));
    let nh=sat(dot(n,h));let hv=sat(dot(h,v));
    let a=max(.0019,r*r);let a2=a*a;
    let q=nh*nh*(a2-1.)+1.;
    let k=a*.5;
    let d=a2/(PI*q*q);
    let vis=.25/(mix(nl,1.,k)*mix(nv,1.,k));
    return min(vec3f(33.),fresnel(f0,hv)*d*vis)*nl;
}
fn band(x:f32,r:f32)->f32{
    let a=min(.474,fwidth(x)*.68+.001);
    return 1.-smoothstep(r-a,r+a,abs(x));
}
fn rectangle(uv:vec2f,sz:vec2f)->f32{
    return band(uv.x,sz.x)*band(uv.y,sz.y);
}
fn lamp(d:vec3f,n:vec3f)->vec3f{
    let radius=max(.5,dot(d,d));return vec3f(.66,.89,1.)*min(1.,max(dot(n,normalize(d)),0.)+.08)*24./radius;
}
struct Lit { color:vec3f, ao:f32 }
fn contacts(p:vec3f,n:vec3f,wet:f32,rd:vec3f)->Lit{
    var amb=1.;var selfLight=vec3f(0.);
    for(var i=0u;i<u32(light.center.w);i++){
        let a=light.cars[i];let w=p-a[0].xyz;
        let x=dot(w,a[1].xyz);let z=dot(w,a[2].xyz);
        let night=g.sun.w<1.;
        if x< -12.||x>select(59.,94.,night)||abs(z)>22.{continue;}
        let k=abs(vec2f(x,z));
        let box=max(k-vec2f(1.59,.56),vec2f(0.));
        let y=dot(w,cross(a[2].xyz,a[1].xyz));
        let o=exp(-dot(box,box)*2.3)*exp(-abs(y)*.72);
        let tire=exp(-abs(y)*2.)*exp(-dot((k-vec2f(1.368,.875))*vec2f(2.4,3.9),(k-vec2f(1.368,.875))*vec2f(2.4,3.9)));
        amb*=1.-sat(.86*o+.48*tire)*.94;
        if x< -1.4{
            let lateral=abs(z)-.631;
            let red=exp(-.66*abs(x+2.1)-lateral*lateral*2.81-abs(y)*.72);
            selfLight+=vec3f(1.,.009,.002)*(a[0].w*7.5+.28+a[1].w*2.01)*(wet+.73)*red;
            selfLight+=vec3f(.12,.53,1.)*a[2].w*red*13.;
        }
        if x>1.85&&a[1].w>.04 {
            let l=abs(z)-.71;
            let width=1.59+x*.251;
            let reach=select(58.,93.,night);
            let shape=exp(-1.98*l*l/(width*width))*smoothstep(1.9,6.3,x)*(1.-smoothstep(reach*.5,reach,x))*(1.-smoothstep(.55,.95+.018*x,y));
            let intensity=shape*(61./(1.+.00193*x*x))*a[1].w;
            let ray=normalize(w-a[1].xyz*1.95-a[2].xyz*.761*sign(z)-cross(a[2].xyz,a[1].xyz)*.64);
            selfLight+=vec3f(.74,.90,1.)*intensity*(.12+max(0.,dot(n,-ray))*.59+
                 wet*pow(max(0.,dot(rd,-ray)),87.)*.48);
        }
    }
    return Lit(selfLight,amb);
}
fn asphalt(uv:vec2f)->vec3f{
    let rock=textureSample(maps,rep,uv/2.76,0).rgb;
    let under=textureSample(maps,rep,uv*vec2f(.159,.143),10).rgb;
    let coarse=textureSample(maps,rep,uv/23.,1).rgb;
    return vec3f(.008,.009,.01)+srgb(rock)*vec3f(1.82,2.21,2.44)+srgb(coarse)*.099+srgb(under)*.063;
}
fn lane_paint(uv:vec2f,half:f32,typeId:u32)->vec4f{
    let edge=abs(uv.x);
    let d=half-edge;
    let s=uv.y;
    let start=step(0.,s)*step(s,1.24);
    let checker=select(.029,.89,fract((floor(uv.x/.414)+floor(s/.414))*.5)<.5);
    let edgeWhite=band(d-.32,.082);
    var mark=vec4f(.91,.91,.91,edgeWhite);
    let stripes=band(d-.86,.025)*smoothstep(2.,3.,s);
    mark.a=max(mark.a,stripes*.77);
    if typeId==2u||typeId==0u||typeId==5u{
        let dashed=band(fract(s/13.5)-.5,.174);
        let mid=band(edge-half*.364,.061)*dashed;
        mark.a=max(mark.a,mid*.62);
    }else{
        mark=mix(mark,vec4f(1.,.56,.02,.91),band(edge-.091,.044));
    }
    mark=mix(mark,vec4f(vec3f(checker),.94),start);
    let approach=g.road.x-s;
    if approach>0.&&approach<49.{
        let slot=fract((approach-6.+select(0.,5.2,uv.x<0.))/10.4+.5)-.5;
        let dx=abs(edge-2.16);
        let white=max(band(dx-1.42,.046)*band(slot,.158),band(slot+.16,.006)*band(dx,1.45));
        mark.a=max(mark.a,white);
    }
    return mark;
}
fn triplanar(layer:u32,p:vec3f,n:vec3f,scale:f32)->vec3f{
    var w=pow(abs(n),vec3f(5.));w/=max(.001,w.x+w.y+w.z);
    return srgb(tex(layer,p.zy*scale).rgb*w.x+tex(layer,p.xz*scale).rgb*w.y+tex(layer,p.xy*scale).rgb*w.z);
}
fn facade(p:vec3f,n:vec3f,c:vec3f,kind:u32,rd:vec3f)->vec4f{
    let glass=kind!=2u;
    let ribbon=kind==3u;
    let gridwall=kind==4u;
    let vertical=kind==5u;
    let seed=dot(c,vec3f(49.1,13.3,73.9))+floor(dot(p,n));
    let uv=vec2f(dot(p,vec3f(n.z,0.,-n.x)),p.y);
    let size=vec2f(select(3.65,select(2.33,1.61,vertical||gridwall),glass),3.12);
    let grid=uv/size;
    let cell=floor(grid);
    let q=fract(grid)-.5;
    let room=hash21(vec2f(floor((cell.x+seed)*.348),cell.y+seed));
    let floorlight=hash21(vec2f(seed,cell.y));
    let rnd=hash21(cell+seed);
    var dimensions=vec2f(.464,.36);
    if !glass{dimensions=vec2f(.197,.29);}
    if ribbon{dimensions=vec2f(.493,.267);}
    if vertical{dimensions=vec2f(.369,.433);}
    if gridwall{dimensions=vec2f(.446,.431);}
    let frame=rectangle(q,dimensions);
    let mid=band(q.x,.012);
    let windowBar=select(mid,0.,vertical||gridwall);
    let win=frame*(1.-windowBar*.78);
    // Simulate an inset office with a recessed ceiling and partitions.
    let facing=max(.12,dot(rd,n));
    let inset=vec2f(dot(rd,vec3f(n.z,0.,-n.x)),-rd.y)/facing;
    let back=q+.42*inset;
    let inside=rectangle(back,vec2f(.46,.42));
    let ceil=band(back.y-.42,.053)*band(back.x,.29);
    let blind=select(1.,.39+.42*band(fract(q.y*24.)-.5,.34),rnd>.58&&q.y>.24-room*.75);
    let intensity=step(.59,room*.6+rnd*.1+.3*floorlight)*(.26+.59*rnd+.15*floorlight);
    let layer=.56+.29*inside+ceil*.81+.16*q.y;
    let env=sky_color(rd,2.4)*(.2+.049*rnd);
    let city=.33+.36*smoothstep(.12,.6,rd.y+.4*vnoise(rd.xz*23.));
    let glazing=(env*city+vec3f(.018,.027,.046))*(.72+.28*blind)*vec3f(.65,.79,.94);
    let solid=mix(c*(.71+.29*band(q.y,.405)),c*.43,band(abs(q.y)-dimensions.y,.022));
    let surface=mix(solid,glazing,win*.954);
    return vec4f(surface,win*intensity*blind*layer);
}
// Signed local metres are continuous across body panels and all mesh LODs.
fn vinyl(q:vec2f,cell:vec4f)->f32{
    let uv=(cell.xy+q*cell.zw)/1024.;
    return tex(107u,uv).r*rectangle(q-.5,vec2f(.49));
}
fn race_no(p:vec2f,d:u32)->f32{
    let left=d/10u;let right=d%10u;
    let a=vec4f(f32(left%5u)*200.,f32(left/5u)*320.,200.,320.);
    let b=vec4f(f32(right%5u)*200.,f32(right/5u)*320.,200.,320.);
    return max(vinyl(p,a),vinyl(p-vec2f(.85,0.),b));
}
fn panel_pattern(p:vec3f,ins:Instance)->vec4f{
    var c=ins.paint.xyz;
    let bits=u32(ins.paint.w+.5);
    let style=bits&15u;
    let model=(bits>>16u)&7u;
    let number=(bits>>9u)&127u;
    let ink=select(vec3f(.855,.89,.92),vec3f(.008,.012,.026),dot(c,vec3f(.31,.56,.13))>.54);
    if style==1u{
        let stripe=abs(abs(p.z)-.109);
        c=mix(c,ink,band(stripe,.092)*smoothstep(.21,.54,p.y));
        c=mix(c,ink,band(abs(p.z)-.24,.012));
    }
    if style==2u{
        let wrap=p.x+p.y*1.52+abs(p.z)*.62;
        c=mix(c,ink,1.-smoothstep(-.28,-.27,wrap));
        c=mix(c,vec3f(.023,.026,.039),band(wrap+.075,.124)+band(wrap-.096,.021));
        c=mix(c,vec3f(1.,.191,.016),band(wrap-.153,.022));
    }
    if style==3u{
        let wrap=p.x+p.y*1.17-abs(p.z)*.33;
        let q=fract(wrap*4.4);
        c=mix(c,ink,step(q,.46)*step(wrap,1.09)*step(-.441,wrap));
        c=mix(c,vec3f(.007,.009,.012),1.-smoothstep(-.07,-.055,wrap));
    }
    let z=abs(p.z);
    let black=vec3f(.007,.012,.022);
    let white=vec3f(.89,.922,.97);
    let red=vec3f(.998,.037,.004);
    let side=vec2f(p.x*sign(p.z),-p.y);
    if style==4u{
        let y=p.y+.162*p.x-.481;
        let belt=y+.14*smoothstep(-1.15,.63,p.x);
        let bottom=smoothstep(.18,.51,z);
        let contrast=select(vec3f(.931,.986,.087),black,ins.paint.y>.54);
        let trail=abs(p.z+.13-.059*p.x);
        c=mix(c,black,band(trail,.151));
        c=mix(c,contrast,band(trail-.135,.014)+band(trail-.17,.008));
        c=mix(c,ink,band(trail,.063));
        c=mix(c,black,bottom*(1.-smoothstep(-.03,.0,belt)));
        c=mix(c,contrast,bottom*(band(belt,.038)+band(belt-.078,.012)));
        c=mix(c,contrast,bottom*band(p.x-2.5*belt+.39,.16)*band(belt,.155));
        c=mix(c,black,bottom*band(p.x-2.5*belt+.46,.035)*band(belt,.155));
    }
    if style==5u{
        let s=p.x*.84+p.y*1.05+z*.25;
        let wash=mix(vec3f(.017,.004,.092),vec3f(.653,.008,.421),smoothstep(-1.,1.45,s));
        let v=vec2f(p.x+p.y*.38,p.y+z*.62)*13.;
        let dots=length(fract(v)-.5);
        let a=smoothstep(.91,1.5,s)+.42*(1.-smoothstep(.21,.32,dots));
        c=mix(wash,c,sat(a));
        let q=(p.x+p.y*2.08+z*.64)*1.81;
        let lines=pow(sat(.5+.5*sin(q*6.283185)),8.);
        c=mix(c,vec3f(.02,.877,.955),lines*smoothstep(.1,.64,p.y)*band(s-.1,1.2));
        c=mix(c,ink,band(s-.734,.024));
        c=mix(c,black,1.-smoothstep(.25,.266,p.y));
    }
    if style==6u{
        let s=p.x+p.y*1.84-z*.277;
        c=mix(c,black,smoothstep(-.8,-.77,s)*(1.-smoothstep(.078,.105,s)));
        c=mix(c,white,band(s-.58,.50));
        c=mix(c,red,band(s-.021,.118)+band(s-1.156,.048));
        c=mix(c,black,band(s-1.057,.061)+band(s-1.272,.051));
        c=mix(c,black,1.-smoothstep(.287,.299,p.y));
        c=mix(c,white,band(p.z,.209)*smoothstep(.78,1.11,p.x));
        c=mix(c,black,band(p.z,.163)*smoothstep(.78,1.11,p.x));
        c=mix(c,red,band(p.z,.011)*smoothstep(.78,1.11,p.x));
    }
    if style==7u{
        let u=p.x+p.y*1.41;
        let q=vec2f(p.x,p.y-z)*8.7;
        let period=vec2f(1.,1.73205);
        let a=q-period*round(q/period);let b=q-period*(round(q/period-.5)+.5);
        let h=abs(select(a,b,dot(b,b)<dot(a,a)));
        let d=max(dot(h,vec2f(.5,.866)),h.x);
        let trim=vec3f(.93,.603,.145);
        let fade=sat(.57-.34*u);
        let hex=smoothstep(.446,.492,d)*fade;
        c=mix(c,black,.75*fade);
        c=mix(c,trim,hex*.76);
        let arc=abs(p.z)+sin(p.x*1.65)*.133+.511*p.y-.851;
        c=mix(c,trim,band(arc,.026)+band(arc-.064,.011));
        c=mix(c,trim,band(u+.328,.014)+band(u+.42,.032));
    }
    if style>=4u&&z>.66{
        let rock=vinyl((side-vec2f(-.51,-.287))/vec2f(1.02,.113),vec4f(0.,776.,1024.,123.));
        c=mix(c,white,rock);
    }
    var sticker=0.;
    if number!=0u{
        // Keep the vertical badge below the belt line on all six cars.
        let cy=array<f32,6>(.621,.536,.528,.582,.471,.549)[min(model,5u)];
        let cx=array<f32,6>(.318,.078,.089,.079,.244,-.015)[min(model,5u)];
        let k=array<f32,6>(.696,1.,1.,1.,.72,.918)[min(model,5u)];
        let dr=(side-vec2f(cx*sign(p.z),-cy))/k;
        let hood=vec2f(-p.z,p.x-select(1.54,1.34,model==5u));
        let on_hood=z<.39&&p.x>.92&&p.y>.42;
        let q=select(dr,hood, on_hood);
        let bounds=select(smoothstep(.638,.83,z),1.,on_hood);
        let panel=rectangle(q,vec2f(.202,.199))*bounds;
        sticker=panel;
        let paper=rectangle(q-vec2f(0.,.032),vec2f(.194,.159))*bounds;
        let label=rectangle(q+vec2f(0.,.163),vec2f(.194,.029))*bounds;
        let brand=vinyl((q+vec2f(.157,.189))/vec2f(.314,.052),vec4f(0.,641.,1024.,128.));
        let mark=race_no((q-vec2f(-.168,-.113))/vec2f(.183,.293),number);
        c=mix(c,black,panel);
        c=mix(c,red,label);
        c=mix(c,white,label*brand);
        c=mix(c,mix(white,black,mark),paper);
    }
    return vec4f(c,sticker);
}
fn numeric(q:vec2f,digit:u32)->f32{
    let code=array<u32,10>(119,36,93,109,46,107,123,37,127,111)[min(9u,digit)];
    let k=u32(clamp(floor((q.y+.25)*2.),0.,2.));
    let hor=rectangle(vec2f(q.x-.5,q.y-f32(k)*.5),vec2f(.36,.053));
    let vert=rectangle(vec2f(abs(q.x-.5)-.35,abs(q.y-.5)-.25),vec2f(.083,.211));
    let iv=1u+u32(q.x>.5)+3u*u32(q.y>.5);
    return hor*f32((code>>(k*3u))&1u)+vert*f32((code>>iv)&1u);
}
fn dashboard(q:vec2f,obj:Instance)->vec3f{
    let rpm=sat(obj.extra.x);let spd=u32(obj.attr.z*3.6+.5);
    let bar=rectangle(q-vec2f(.5,.147),vec2f(.457,.041))*step(.087,fract(q.x*39.));
    let bandCol=select(vec3f(.022,.79,1.),vec3f(1.,.025,.006),q.x>.783);
    let rev=bar*bandCol*(.17+step(q.x,rpm)*2.3);
    let v=(q-vec2f(.287,.323))*vec2f(8.51,2.35);
    var glyph=numeric(v,spd/100u)+numeric(v-vec2f(1.,0.),(spd/10u)%10u)+numeric(v-vec2f(2.,0.),spd%10u);
    let gear=numeric((q-vec2f(.752,.26))*vec2f(7.,1.86),u32(abs(obj.extra.y)));
    let meter=rectangle(q-vec2f(.149,.763),vec2f(.112,.04))*step(q.x,.038+.219*obj.extra.z);
    return vec3f(.009,.024,.058)+rev+glyph*vec3f(1.6,2.,2.2)+gear*vec3f(2.3,.542,.118)+meter*vec3f(.14,1.3,.8);
}

struct MaterialPixel{
    @location(0) hdr:vec4f,
    @location(1) surface_info:vec4f,
}
fn packed_normal(n:vec3f)->vec2f{
    let p=n.xz/(abs(n.x)+abs(n.y)+abs(n.z));
    let fold=(1.-abs(p.yx))*select(vec2f(-1.),vec2f(1.),p>=vec2f(0.));
    return select(fold,p,n.y>=0.)*.5+.5;
}
@fragment fn opaque(v:Pix)->MaterialPixel{
    let delta=v.p-view_origin(v.id);let dist=length(delta);let V=-delta/dist;
    let kind=v.mat.x;let k=v.mat.y;
    let ins=instances[v.id];
    // Raised chase cameras can cross a lamp head or gantry during a
    // counter. Fade only nearby static props between the lens and the
    // driver. Roads, moving cars, mirrors and the photography pass stay intact.
    if v.id==0u && dist<10. && g.lens.w<2. && g.clock.y>=0. && g.clock.z==0. &&
       (kind==0u || kind==14u || kind==16u || kind==20u || kind==21u || kind==26u) {
        let boom=light.primary.xyz-g.eye.xyz;
        let along=dot(delta,boom)/max(1.,dot(boom,boom));
        if along<.88 {
            let radius=length(delta-boom*max(0.,along));
            let edge=max(smoothstep(.71,.88,along),smoothstep(7.,10.,dist));
            let cover=min(smoothstep(1.35,3.9,dist),smoothstep(1.5,2.48,radius));
            if max(edge,cover)<hash21(floor(v.pos.xy))+.00001 {discard;}
        }
    }
    if kind==31u && g.lens.w==2. && (v.id-1u)/11u==u32(light.primary.w){discard;}
    if kind==37u&&g.lens.w==2.&&(v.id-1u)/11u==u32(light.primary.w){
        let q=v.uv-.5;
        let side=select(-1.,1.,k==1u);
        let ray=normalize(-ins.model[0].xyz+ins.model[2].xyz*(side*.215+q.x*.913)-ins.model[1].xyz*(q.y*.458+.059));
        let image=environment(ray,.058,v.p)*vec3f(.74,.865,.923);
        let border=smoothstep(.434,.5,length(q));
        let mirror=mix(image+.024,image*.21,border);
        return MaterialPixel(vec4f(mirror,dist*.001),vec4f(.5,.5,0.,1.));
    }
    if kind==25u{
        var display=dashboard(v.uv,ins);
        if g.lens.w==2.&&(v.id-1u)/11u==u32(light.primary.w){
            let size=vec2f(select(1088.,448.,k==1u),400.);
            let base=vec2f(select(0.,1088.,k==1u),0.);
            let uv=(base+v.uv*(size-2.)+1.)/vec2f(1536.,400.);
            let c=textureSampleLevel(instruments,envs,uv,0,0.).rgb;
            display=srgb(c)*vec3f(2.78,3.45,3.61)*mix(1.,.54,g.weather.y)+vec3f(.008,.014,.029);
        }
        return MaterialPixel(vec4f(display,dist*.001),vec4f(.5,.5,0.,1.));
    }
    let wing=v.id>=228u;
    let car=v.id>0u&&v.id<=99u||wing;
    var n=normalize(v.n+vec3f(1e-8));
    if dot(V,n)<0. {n=-n;}
    let original=n;
    let L=g.sun.xyz;
    var rough=f32(v.mat.w)/255.;var metal=f32(v.mat.z)/255.;
    var c=srgb(v.color.xyz);
    var emission=vec3f(0.);var ao=v.color.a;
    var coat=0.;var wet=0.;var grass=0.;
    let rain=g.weather.x;
    var shelter=0.;
    let textureCoord=v.uv;
    if kind==1u{
        let body=panel_pattern(v.local,ins);
        c=body.rgb;
        coat=1.;
        let finish=(u32(ins.paint.w+.5)>>4u)&3u;
        if finish==1u{rough=.462;metal=.145;coat=.0;}
        if finish==2u{rough=.081;metal=.938;c=sqrt(c)*1.09;}
        if finish==3u{
            let f=1.-sat(dot(n,V));
            let shift=vec3f(.53)+.47*cos(vec3f(.3,2.37,4.49)+f*6.19+ins.paint.b*2.63);
            c=mix(c,shift,smoothstep(.078,.79,f)*.882);metal=.63;rough=.186;
        }
        c=mix(c,body.rgb,body.w);
        metal=mix(metal,.047,body.w);
        rough=mix(rough,.267,body.w);
        let flake=hash21(v.local.xy*983.+v.local.z*387.);
        c*=.94+.12*flake;
        let soft=smoothstep(.08,1.,v.local.y);
        ao*=.69+.31*soft;
    }else if kind==41u{
        let rim=(u32(ins.paint.w+.5)>>6u)&7u;
        if rim!=0u{
            c=array<vec3f,6>(c,vec3f(.014,.018,.022),vec3f(.729,.377,.116),vec3f(.923,.946,.993),vec3f(.32,.376,.439),ins.paint.rgb)[min(rim,5u)];
            rough=select(.224,.345,rim==1u);
            metal=select(.68,.17,rim==3u);
        }
    }else if kind==4u{
        c=vec3f(.41,.001,.003);
        emission=vec3f(1.,.003,.0015)*(.92+19.1*ins.attr.x+1.8*ins.attr.y);
        emission*=.79+.21*step(.32,fract(v.local.z*104.));
    }else if kind==5u || kind==8u{
        emission=c*(3.3+21.*ins.attr.y);
    }else if kind==6u{
        c=select(vec3f(.015,.018,.026),ins.paint.xyz,ins.paint.y<.44);
    }else if kind==7u{
        var q=v.local.xz+v.local.y*vec2f(.413,.943);
        let t=step(.48,fract(q.x*327.))*step(.48,fract(q.y*243.));
        c*=1.+t*.65;
    }else if kind==9u{
        c=billboard(k,v.uv);emission=c*(.103+.41*g.weather.y);
        if k==7u{c=vec3f(smoothstep(.31,.83,c.g));emission=c*.38;}
    }else if kind==10u{
        let width=f32(v.mat.z)*.1; let d=width-abs(v.uv.x);
        shelter=select(0.,1.,v.mat.w==1u);
        let uv=v.uv;let s=uv.y;
        let bump=tex(14u,uv/2.76);
        let micro=bump.rg*2.-1.;
        let patches=tex(15u,uv/21.).r;
        let cloud=vnoise(uv*.068)*.7+vnoise(uv*.195)*.3;
        let cx=(v.color.r*2.-1.)*g.road.y;
        let lateral=uv.x-cx;
        let pair=abs(lateral)-.826;
        let smear=exp(-pair*pair*1.02);
        let tireLoad=sat(v.color.g+v.color.b*.8);
        let puddle=smoothstep(.38,.68,cloud+.23*(patches-.48));
        wet=rain*(.35+.65*puddle)*(1.-shelter)*(1.-.224*smear);
        n=normalize(n+(vec3f(micro.x,0.,micro.y)+vec3f(patches-.5,0.,patches-.5)*.21)*(.74-.71*wet));
        c=asphalt(uv);
        let groove=tex(1u,vec2f(lateral*.365,s*.011)).r;
        let streaks=tex(0u,vec2f(lateral*1.27,s*.042)).r;
        let aggregatePatch=tex(10u,vec2f(lateral*.143,s*.078)).r;
        let variation=sat(.56+(groove-.42)*2.04+(streaks-.167)*2.1);
        let runner=abs(lateral+sin(s*.116)*.095+sin(s*.037)*.189)-.827;
        let locked=band(runner,.134)*sat(v.color.g*1.12+.17)*sat(variation+.1);
        let residue=smear*(.105+.18*tireLoad+.17*variation)+locked*.26;
        let shoulder=1.-smoothstep(.41,1.68,d);
        let seam=band(uv.x-sign(uv.x)*width*.56+(aggregatePatch-.4)*.124,.019)*(1.-smoothstep(14.,41.,dist));
        let repair=smoothstep(.431,.473,aggregatePatch+.23*patches-.025);
        c*=clamp(.75+.45*cloud-.045*repair+.37*(groove-.41)+.53*(streaks-.16),.68,1.44);
        let paint=lane_paint(uv,width,k);
        let wear=sat(1.01-micro.x*.79-(.5-groove)*.78);
        c=mix(c,paint.rgb,paint.w*wear*.89);
        c*=1.-min(.74,residue+seam*.29+shoulder*.09);
        rough=mix(.675+.23*(bump.b-.5)-.24*residue-.054*paint.w-.092*seam-.044*repair,.113,wet);
        c*=1.-.51*wet;
        if k==4u&&shelter<.5{
            let packed=tex(97u,uv/4.15);
            let cover=1.-smoothstep(.38,2.,d+.51-groove*1.84+micro.x);
            let frost=sat(.065+.78*cover)*sat(1.-.36*smear-.72*paint.w);
            c=mix(c,srgb(packed.rgb)*vec3f(2.34,2.93,3.63),frost);
            wet*=1.-.81*cover;
            rough=mix(rough,.82,frost);
        }
        if k==3u{
            let dusty=srgb(tex(91u,uv/5.).rgb)*vec3f(1.45,.87,.68);
            c=mix(c,dusty,(1.-smoothstep(.0,1.9,d+.52-cloud))*sat(.61-paint.w));
        }
        ao*=.68+.32*smoothstep(-1.22,1.15,d);
    }else if kind==44u||kind==45u{
        var lay:RoadSurface;
        if kind==44u{lay=earth(v,n,dist,rain);}else{lay=speedway(v,n,dist,rain);}
        c=lay.base;emission=lay.light;metal=lay.metal;
        n=lay.n;rough=lay.r;wet=lay.w;
    }else if kind==46u{
        let tile=charge_plate(v);
        c=tile.rgb;emission=c*tile.a;
        wet=.34+.4*rain;rough=.24;metal=.31;
    }else if kind==52u{
        let vcoord=v.uv.y;
        let ucoord=v.uv.x;
        let t=g.eye.w*.28;
        let n1=vnoise(vec2f(ucoord*13.74,vcoord*8.-t*9.));
        let n2=vnoise(vec2f(ucoord*36.71,vcoord*12.24-t*11.1));
        let streak=vnoise(vec2f(ucoord*86.,vcoord*23.3-t*19.1));
        let cover=1.-smoothstep(.61,1.17,abs(ucoord)+n1*.39);
        let mist=smoothstep(.45,1.03,vcoord);
        if cover*(1.-mist)<hash21(floor(v.pos.xy))*.87{discard;}
        let foam=sat(.18*n1+.28*n2+.33*streak+.68*vcoord);
        c=mix(vec3f(.021,.344,.443),vec3f(.74,.934,.991),foam);
        emission=vec3f(.019,.177,.278)*(.41+foam*.62);
        rough=.32+n1*.37;
    }else if kind==50u{
        c=mix(c,ins.paint.xyz,.62);
        let uv=v.local.xz*vec2f(35.,48.);
        let weave=step(.5,fract(floor(uv.x)*.5+floor(uv.y)*.5));
        c*=.87+weave*.11;rough=.23;metal=.59;
    }else if kind==53u{
        let normal=abs((vec4f(n,0.)*ins.model).xyz);
        let plane=select(select(v.local.yz,v.local.xy,normal.z>normal.x),v.local.xz,normal.y>.69);
        let cells=plane*.36;
        let grid=floor(cells);
        let local=fract(cells)-.5;
        let tile=hash21(grid+17.);
        let patina=tex(11u,cells*.137).r;
        let scales=tex(2u,cells*.931).g;
        let line=max(abs(local.x),abs(local.y));
        let socket=1.-smoothstep(.339,.415,line);
        let color=select(select(vec3f(.625,.681,.736),vec3f(.054,.069,.11),k==1u),vec3f(.75,.097,.0026),k==2u);
        let strip=band(abs(local.y)-.391,.048);
        let slot=step(.68,tile)*band(local.x,.36)*band(local.y,.251);
        let seam=band(line-.486,.014);
        c=color*(.71+.26*patina+.15*scales)*(.281+.776*socket+.14*tile);
        c*=1.-.77*seam;
        c*=1.-.811*slot;
        let ledge=band(local.x,.312)*strip;
        let beacon=(.214+.776*step(.38,tile))*ledge;
        let peak=select(.498,1.,k==1u);
        let light=mix(vec3f(.113,.694,.961),vec3f(.961,.373,.077),step(.6,tile));
        emission+=light*(slot*step(.769,tile)*.71+beacon)*peak;
        rough=.27+.156*patina+.111*tile;
    }else if kind==54u{
        let a=atan2(v.local.y,v.local.x);
        let level=ins.extra.x;
        let cycle=sin(a*4.-ins.extra.y*g.eye.w*18.);
        let coilPower=level*(1.45+1.09*cycle+1.9*ins.extra.w);
        let hot=vec3f(1.,.321,.051);
        let pulse=mix(c,hot,smoothstep(.61,.89,ins.extra.w)*.66);
        emission=pulse*coilPower*(1.+f32(k==1u)*.63);
        rough=.22;
    }else if kind==51u{
        emission=c*(1.16+ins.extra.w*3.58);rough=.21;
    }else if kind==49u{
        let radius=distance(v.p,light.primary.xyz);
        let fade=smoothstep(1.74,4.62,radius)*smoothstep(1.71,4.98,dist);
        if fade<hash21(floor(v.pos.xy)){discard;}
        let scan=.84+.16*sin(v.p.y*44.+g.eye.w*8.16);
        emission=c*(.41+f32(k)*(1.68-.79*g.weather.y))*scan;
        rough=.28;
    }else if kind==66u{
        emission=atlas_display(v,n,V,dist);metal=.65;rough=.236;
    }else if kind==65u{
        let axis=select(select(v.p.x,v.p.z,k==1u),v.p.y,k==2u);
        let sc=select(1.,-1.,k==1u)*g.road.z;
        let w=fract(g.eye.w*.625-sc*axis/73.);
        let falloff=exp(-w*9.72)*smoothstep(.0,.043,w);
        emission=c*(.487+falloff*6.82)*(1.61-.594*g.weather.y);
        rough=.29;
    }else if kind==64u{
        emission=c*select(.037+.097*g.weather.y,2.69+3.*g.weather.y,k==1u);
    }else if kind>=61u&&kind<=63u{
        var lot:TowerSkin;
        if kind==61u{lot=tower_skin(v,n,c,V,dist);}
        else if kind==62u{lot=envelope(v,n,c,dist);}
        else{lot=traffic_grid(v,n);}
        c=lot.base;emission=lot.light;metal=lot.metal;rough=lot.rough;n=lot.n;
    }else if kind==58u{
        // Marine coatings. Scale from undeformed local coordinates so the
        // welds and tide marks stay attached to the moving ships.
        let p=v.local;
        let vert=select(p.xy,p.zy,abs(n.x)>abs(n.z));
        let uv=select(vert,p.xz,abs(n.y)>.63);
        let oxide=tex(145u,uv*.183).rgb;
        let pigment=tex(144u,uv*.126).rgb;
        let detail_uv=uv*.29;
        let detail=tex(150u+k,detail_uv).xyz;
        let seep=vnoise(vert*vec2f(.63,.073));
        let salt=1.-smoothstep(.32,4.91,p.y-1.33*seep);
        let harsh=select(.07,.34,k==1u);
        let seams=abs(fract(uv*vec2f(.147,.381))-.5);
        let weld=max(band(seams.x,.007),band(seams.y,.008));
        let drips=smoothstep(.53,.821,seep*.31+.43*oxide.r+harsh+salt*.31);
        let flake=clamp(.81+pigment.r*.61-oxide.r*.38+.31*seep-.25*weld,.42,1.28);
        c=mix(c*flake,srgb(oxide)*vec3f(.658,.627,.526),sat(drips+.21*weld));
        if k==2u{
            let groove=abs(fract(uv.x*2.71)-.5);
            c*=.67+.43*smoothstep(.15,.243,groove);
        }
        if k==3u{c*=tex(147u,uv*.117).rgb*1.74;}
        if k==4u{c*=tex(148u,uv*.125).rgb*2.15;}
        if k==5u{c*=tex(149u,uv*.397).rrr*1.72;}
        let bias=vec3f(detail.x-.5,detail.y-.5,.5-detail.x);
        n=normalize(n+.68*(bias-n*dot(bias,n)));
        wet=sat(.14+salt*.73+rain*.65);
        rough=clamp(rough+.31*drips-.22*wet,.145,.93);
        metal*=1.-.78*drips;
    }else if kind==59u{
        let door=k==1u;
        let span=select(12.2,2.44,door);
        let y=v.uv.y;
        let panel=abs(v.uv-.5)*2.;
        let local=vec2f(span,2.59)*v.uv;
        let velour=tex(146u,local*.174).rgb;
        let stain=tex(145u,v.local.xz*.17+v.local.y*vec2f(.214,.051)).rgb;
        let chip=tex(144u,local*.416).rgb;
        let a=abs(fract(local.x*3.402)-.5);
        let fine=1.-smoothstep(48.,191.,dist);
        let ridged=mix(1.,.632+.445*smoothstep(.01,.226,a)+.13*band(a-.34,.067),fine);
        c=c*(.761+.48*velour.r-.21*velour.b+.336*(chip.x-.31))*ridged;
        let rim=max(step(.946,panel.y),step(.5-.133/span,panel.x*.5));
        let tag=rectangle(local-vec2f(.583,1.841),vec2f(.213,.347));
        let code=rectangle(local-vec2f(span-.739,1.928),vec2f(.422,.22));
        c=mix(c,c*.41+.136*vec3f(.827,.884,1.),rim);
        c=mix(c,srgb(stain)*.614,.19*smoothstep(.53,.69,stain.r)+.144*rim);
        c=mix(c,vec3f(1.,.61,.053),tag);
        c=mix(c,vec3f(.86),band(fract(local.y*9.)-.5,.241)*code);
        if door{
            let lock=band(abs(panel.x-.505)-.25,.031);
            c=mix(c,vec3f(.46,.504,.609),lock);
            c*=1.-.81*band(v.uv.x-.5,.012);
            metal+=.33*lock;
        }else{
            let bank=rectangle(local-vec2f(4.31,1.43),vec2f(1.341,.51));
            let logo=band(fract(local.x-.48*local.y)-.5,.245);
            c=mix(c,vec3f(.82,.763,.669),bank*logo*.763);
        }
        ao*=.49+.51*smoothstep(.0,.841,y);
        wet=.14+.69*rain;
        rough=.44+.22*velour.y-.27*rain;
    }else if kind==60u{
        let glare=pow(sat(1.-dot(V,n)),3.);
        c=mix(c*.203,vec3f(.481,.748,.84),glare);
        emission=c*(.184+.46*g.weather.y);
        wet=.591;
        rough=.164;
    }else if kind==57u{
        let p=v.p;
        let d=select(p.xy,p.zy,abs(n.x)>abs(n.z));
        let rock=triplanar(2u,p,n,.29);
        let organic=triplanar(139u,p,n,.18);
        let erosion=triplanar(136u,p,n,.239);
        let drip=vnoise(d*vec2f(.612,.021));
        let creep=smoothstep(.31,.99,drip-.013*p.y+.39+organic.g*.23);
        let tile=fract(d/vec2f(2.98,2.162));
        let gap=min(abs(tile-.5).x,abs(tile-.5).y);
        let shade=(.34+.61*smoothstep(.002,.014,gap)+.116*drip);
        c=mix(rock*vec3f(.84,.87,.883),organic*.37+erosion*.31,creep)*shade;
        rough=.844;wet=rain*.76;
    }else if kind==55u{
        // The mesh records the age of the stream at each cross section.
        // Advect the noise in seconds, so that streaks lengthen as they fall.
        let q=v.uv;
        let t=g.eye.w;
        let age=q.y-t;
        let seed=f32(k)*29.383;
        let depth=v.color.x;
        let banks=abs(v.color.y*2.-1.);
        let cords=vnoise(vec2f(q.x*.216+seed,age*.61))*.59+.41*vnoise(vec2f(q.x*.69,age*.81+seed));
        let threads=vnoise(vec2f(q.x*1.76+seed+cords*.59,age*2.37));
        let lateral=vnoise(vec2f(q.x*.081+seed,v.color.x*2.8));
        let plume=vnoise(vec2f(q.x*.289+2.*cords,age*3.02));
        let chaos=vnoise(vec2f(q.x*5.+seed+plume*1.7,age*13.));
        let scatter=vnoise(vec2f(q.x*.94+plume,age*7.81));
        let sheet=.37*threads+.38*cords+.22*v.color.b+.126*plume+.12*chaos;
        let holes=.193+smoothstep(.82,1.,banks)*.351+.261*smoothstep(.36,1.,depth)-.123*lateral;
        if sheet+scatter*.081<holes{discard;}
        let volume=smoothstep(.23,.92,sheet+.091*scatter+depth*.021);
        let foam=smoothstep(.073,.43,depth+volume*.29+plume*.164-.31*lateral);
        let spray=smoothstep(.59,.92,depth+plume*.09);
        let bubble=(.37+.46*chaos+.28*scatter)*spray;
        let color=mix(vec3f(.057,.298,.334),vec3f(.576,.87,.96),.22+.83*volume);
        c=mix(color,vec3f(.886,.977,1.06),sat(foam*.61+bubble))*(.61+.65*volume);
        n=normalize(n+vec3f((plume-.5)*.32,(scatter-.49)*.27+.24*foam,(threads-.5)*.26));
        rough=.253+.46*foam;wet=.69-.55*foam;
        emission=c*(.069+volume*.11+g.weather.y*.091);
    }else if kind==56u{
        let t=g.eye.w;
        let p=v.p.xz;
        let rad=length(v.uv);
        let stir=vec2f(vnoise(p*.136-t*.4),vnoise(p*.216+t*.5));
        let mist=vnoise(p*.74+stir*1.71+t*.221);
        let surf=vnoise(p*1.761+stir*1.2+t*.43);
        let edge=rad+(mist-.5)*.41+.27*(stir.y-.5);
        if edge>1.11+surf*.19{discard;}
        let white=sat(1.54-edge*1.3+(surf-.5)*1.31);
        c=mix(vec3f(.041,.331,.273),vec3f(.854,.942,1.),white)*(.69+.4*mist);
        n=normalize(n+vec3f(stir.x-.5,.31,stir.y-.5));rough=.47;
    }else if kind==48u{
        let along=v.p.xz;
        let tide=g.eye.w;
        let grain=vnoise(along*1.47+tide*.23);
        let chop=vnoise(along*.84+vec2f(.685*tide,-tide*.15));
        let spray=vnoise(along*.26+vec2f(.38*tide,tide*.25));
        let breaker=v.uv.x+grain*.19+.267*chop-.18*spray;
        if breaker>.55+.18*spray+.157*sin(.066*along.x+spray*1.12+tide*1.39){discard;}
        c=mix(vec3f(.014,.218,.28),vec3f(.488,.854,.922),smoothstep(.34,.67,grain*.51+chop*.49-v.uv.x*.079));
        rough=.42;
    }else if kind==47u{
        let intensity=f32(k)*(1.63-.71*g.weather.y);
        emission=c*intensity;metal=.26;
    }else if kind==11u{
        let t=tex(2u,v.uv*4.);
        let edge=tex(0u,v.uv*vec2f(7.2,1.3));
        let wear=smoothstep(.16,.37,edge.r)*.65;
        c=mix(c,vec3f(.095,.105,.128),wear)*(.38+1.75*t.r);
        wet=rain*.76;rough=.51-.34*wet;
    }else if kind==12u{
        let steep=1.-n.y;
        let altitude=v.p.y;
        if k==3u||k==7u||k==6u&&g.clock.y==3.{
            let scale=select(1.,.31,k==6u);
            let p=v.p*scale;
            let base=triplanar(98u,p,n,.071);
            let grain=triplanar(93u,p,n,.279);
            let w=vnoise(p.xz*.017);
            let stratum=p.y*.419+w*1.4+vnoise(p.xz*.051)*.46;
            let layer=.76+.12*sin(stratum)+.18*abs(sin(stratum*2.62))+.22*w;
            let stone=(base*.67+grain*.28)*layer;
            let soil=mix(srgb(tex(91u,p.xz*.119).rgb),srgb(tex(92u,p.xz*.064).rgb),w);
            let cliffs=smoothstep(.077,.42,steep+(w-.5)*.12);
            c=mix(soil*vec3f(2.47,1.69,1.16),stone*vec3f(1.43,.685,.491),select(cliffs,1.,k!=3u));
            c*=1.-.24*rain;
            let blend=tex(101u,select(p.xy,p.zy,abs(n.x)>abs(n.z))*.273).xy-.5;
            let bias=vec3f(blend.x,blend.y,-blend.x);
            n=normalize(n+(.83-.45*cliffs)*(bias-n*dot(bias,n)));
            rough=.841;
        }else if k==4u||k==8u||k==6u&&g.clock.y==4.{
            let scale=select(1.,.21,k==6u);
            let p=v.p*scale;
            let weathered=triplanar(3u,p,n,.091)*vec3f(.51,.57,.68);
            let q=tex(96u,p.xz*.022).rgb;
            let crystals=tex(95u,p.xz*.269).rgb;
            let bank=vec3f(.71,.83,.975)*clamp(.61+.51*q.r+.19*crystals.g,.41,1.15);
            let bias=(q.r-.53)*.68+(vnoise(p.xz*.089)-.5)*.128;
            let cover=1.-smoothstep(.18,.49,steep-bias);
            c=mix(weathered*1.39,bank,cover);
            let bumps=tex(103u,p.xz*.261).xy-.5;
            n=normalize(n+vec3f(bumps.x,0.,bumps.y)*(.25+.31*cover));
            rough=.72+.21*cover;
        }else if k==14u&&g.clock.y==11.{
            let localNormal=(vec4f(n,0.)*ins.model).xyz;
            let rock=triplanar(126u,v.local,localNormal,.0573);
            let scars=triplanar(128u,v.local,localNormal,.131);
            let strata=triplanar(125u,v.local,localNormal,.37);
            let dust=tex(132u,v.local.xz*.131);
            let q=(ins.model*vec4f(dust.r-.5,.5-dust.g,dust.g-.5,0.)).xyz;
            n=normalize(n+(q-n*dot(q,n))*.75);
            c=(rock*2.51+strata*1.6)*vec3f(.841,1.,1.381)+scars*vec3f(.062,.074,.078);
            let crack=1.-smoothstep(.13,.393,scars.r);
            let hot=smoothstep(.434,.746,vnoise(v.local.zy*.049+v.local.x*.055));
            c*=1.-.52*crack;
            emission+=vec3f(1.021,.31,.023)*hot*pow(crack,6.)*vnoise(v.local.xy*.3);
            rough=.83;
        }else if g.clock.y==10.{
            let flank=k==12u;
            let ground=k==10u;
            let p=v.p*select(1.,.18,k==6u);
            let outcrop=k==11u;
            let sc=select(select(.57,.183,flank),1.24,outcrop);
            let w=vnoise(p.xz*.041+vec2f(p.y*.023,p.y*.009));
            let fold=vnoise(p.xz*.013);
            let noise=vnoise(p.xz*.36-p.y*.226);
            let rock=triplanar(126u,p,n,.0793*sc);
            let charred=triplanar(125u,p,n,.344*sc);
            let cover=srgb(tex(127u,p.xz*.1217).rgb);
            let biased=vec2f(p.x,p.z)+p.y*vec2f(.4,-.26);
            let uv=select(select(p.yz,p.xy,abs(n.z)>abs(n.x)),p.xz,abs(n.y)>.71)*.213*sc;
            let grain=tex(130u,uv);
            let lines=triplanar(128u,p,n,.0366*sc);
            let mineral=vec3f(.88,.99,1.42)*rock*(.91+.31*noise)+charred*vec3f(.66,.91,1.16);
            let mottled=(rock+charred)*vec3f(1.39,1.51,1.79);
            let soot=mix(mineral,mottled,lines.r);
            let obsidian=mix(soot,soot*vec3f(1.74,1.17,.93),smoothstep(.47,.78,w));
            let soil=mix(cover*vec3f(.41,1.,1.97),rock*1.58,smoothstep(.1,.84,.51*w+.54*fold));
            let crag=smoothstep(.032,.39,steep+.19*(w-.4));
            c=mix(soil,obsidian,select(1.,crag,ground))*(.711+.391*fold);
            c*=1.-rain*.37;
            let detail=vec3f(grain.g-.5,grain.r-.5,.5-grain.g);
            n=normalize(n+(detail-n*dot(detail,n))*mix(.324,.681,w));
            wet=rain*.48;
            rough=.46+.47*grain.b-.22*wet;
            let hot=select(0.,v.uv.y,ground||flank||k==13u);
            if hot>.017{
                let tm=g.eye.w;
                let stream=(biased+vec2f(.49,-.31)*tm-p.y*vec2f(.62,.11))*.197*sc;
                let drift=vnoise(stream*.69+vec2f(tm*-.18,tm*.075));
                let slag=tex(125u,(stream+drift*.38)*1.113).r;
                let eddy=vnoise((stream+vec2f(.62,.91)*drift)*3.83);
                let mash=drift*.38+eddy*.234+clamp(slag*4.2,0.,1.)*.39;
                let mask=hot+(noise-.5)*.56+(w-.48)*.21;
                let pool=smoothstep(.482,.808,mask);
                let core=smoothstep(.46,.736,mash);
                let flame=vec3f(.744,.036,.002)+vec3f(5.46,.512,.005)*core+
                    vec3f(9.43,2.68,.108)*core*core*core;
                let temp=hot*pool*(.021+.98*smoothstep(.43,.618,mash));
                let edge=vec3f(.86,.053,.004)*hot*hot*(.485+.26*w);
                c*=1.-.63*pool;
                emission=(flame*temp+edge)*mix(1.14,.73,g.weather.y);
                emission+=vec3f(1.,.044,.001)*mask*(1.-smoothstep(.003,.034,abs(lines.r-.33)))*pool;
                rough=mix(rough,.36,pool);
            }
        }else if k==10u||k==11u||k==6u&&g.clock.y==7.{
            let p=v.p;
            let fine=triplanar(93u,p,n,.169);
            let boulder=k==11u;
            let dist_scale=select(.039,.0046,k==6u);
            let ridge=triplanar(98u,p,n,dist_scale);
            let grain=tex(121u,select(p.yz,p.xy,abs(n.z)>abs(n.x))*.31);
            let noise=vnoise(p.xz*.044+p.y*.01);
            let cover=vnoise(p.xz*.014);
            let layer=.76+.23*sin(p.y*.38+cover*2.44+.82*noise);
            let lava=(ridge*.62+fine*.32)*vec3f(.55,.446,.391)*(.55+.69*layer);
            let blister=srgb(tex(92u,p.xz*.068).rgb);
            let soil=srgb(tex(113u,p.xz*.124).rgb);
            let scrub=srgb(tex(5u,p.xz*.026).rgb)*vec3f(1.8,1.17,.62);
            let verge=1.-smoothstep(14.6,31.,v.uv.x);
            let sand=mix(blister*vec3f(2.52,1.82,1.),soil*vec3f(1.48,1.26,1.26),sat(.37+verge*.48));
            let yellow=mix(sand,scrub,smoothstep(.34,.78,noise+.14*cover)*(.96-.58*verge));
            let rock=smoothstep(.051,.41,steep+.26*(noise-.41));
            let bluff=mix(yellow,lava,select(rock,1.,boulder));
            c=bluff*(.79+.37*cover)*(1.-.34*rain);
            rough=.72+.16*grain.b;
            let detail=vec3f(grain.y-.5,grain.x-.5,grain.y-.5);
            n=normalize(n+(detail-n*dot(detail,n))*.51);
        }else if k==15u&&g.clock.y==12.{
            let p=v.p;
            let age=vnoise(p.xz*.029+p.y*.0009);
            let vines=vnoise(p.xz*.181+p.y*.089);
            let fractures=triplanar(137u,p,n,.021);
            let bedrock=triplanar(136u,p,n,.081);
            let mossRock=triplanar(138u,p,n,.171);
            let moss=triplanar(139u,p,n,.082);
            let grain=tex(140u,select(p.xy,p.zy,abs(n.x)>abs(n.z))*.197).xy-.5;
            let bedding=p.y*.91+vines*.64+age*3.9;
            let strata=.82+.17*sin(bedding*.57)+.16*sin(bedding*1.409)+.37*age;
            let face=(fractures*vec3f(.155,.225,.251)+bedrock*vec3f(.53,.7,.817))*strata;
            let damp=1.-smoothstep(2.,15.,altitude+age*12.);
            let hanging=smoothstep(.515,.891,vines*.43+age*.61+clamp(n.y,-.13,.81)*.66+(.26-mossRock.x)*.59);
            let lichen=mix(moss*vec3f(.41,1.22,1.8),mossRock*vec3f(.47,1.47,.637),.37+.31*age);
            c=mix(face,lichen,hanging)*(.78-.23*damp);
            let bias=vec3f(grain.x,grain.y,-grain.x);
            n=normalize(n+(.85-.32*hanging)*(bias-n*dot(n,bias)));
            wet=.42*rain+.36*damp+.17*(1.-hanging);
            rough=.82-.51*wet;
        }else if k==9u{
            let p=v.p;
            let cover=vnoise(p.xz*.041+p.y*.009);
            let moss=vnoise(p.xz*.13+p.y*.023);
            let tint=vnoise(p.xz*.016+p.y*.012);
            let bend=vec3f(cover+moss*.25,tint,cover-.35)*9.;
            let blocks=triplanar(98u,p+bend,n,.016);
            let eroded=triplanar(3u,p+bend*.376,n,.056);
            let defile=smoothstep(.16,.51,altitude*.005+moss*.47);
            let stone=eroded*1.12+blocks*.51;
            let grit=(.47+.85*cover+.22*moss)*mix(vec3f(.78,.79,.83),vec3f(1.22,1.14,1.08),tint);
            let growth=sat(.13+n.y*.78+cover*.34+moss*.31-.65);
            let vines=smoothstep(.116,.43,growth)*(1.-smoothstep(.46,.87,steep)*.65);
            let forest=vec3f(.058,.143,.053)*(.31+.88*cover+.47*moss);
            c=mix(stone*grit,forest,vines);
            c=mix(c*vec3f(.243,.34,.373),c,smoothstep(.69,3.4,altitude+cover));
            c*=.76+.24*defile;
            rough=.84;
        }else if k==6u{
            if g.clock.y==13.&&g.wave.w>.425{discard;}
            let ridge=smoothstep(90.,1040.,altitude);
            let biome=smoothstep(.33,.57,steep);
            let snow=smoothstep(760.,1348.,altitude+320.*vnoise(v.p.xz*.007)-steep*427.);
            let rock=triplanar(3u,v.p,n,.0085)*.29;
            c=mix(vec3f(.026,.048,.031),rock,biome*.7+ridge*.25);
            c=mix(c,vec3f(.71,.78,.84),snow);
            rough=.91;
        }else{
            let uv=v.p.xz;
            let q=tex(6u,uv/85.);
            let largeScale=srgb(q.rgb);
            let stone=triplanar(3u,v.p,n,.069);
            let hillside=srgb(tex(4u,uv/3.5).rgb)*vec3f(.75,1.42,.81);
            let tint=mix(vec3f(.43,.78,.26),vec3f(1.13,1.18,.68),vnoise(uv*.019));
            let lawn=mix(hillside,largeScale*vec3f(.85,1.2,.85),.55)*tint;
            let cliffs=smoothstep(.16,.484,steep+.42*(q.g-.27));
            c=mix(lawn,stone*vec3f(1.19,1.28,1.39),cliffs);
            if k==2u||k==5u{c=srgb(tex(2u,uv/6.).rgb)*.69;}
            if k==0u && altitude<6.{
                c=mix(c,srgb(tex(12u,uv*.105).rgb)*1.56,(1.-cliffs)*(1.-smoothstep(.75,6.,altitude)));
            }
            let local=tex(18u,uv/4.).xy;
            n=normalize(n+vec3f(local.x-.5,0.,local.y-.5)*.63);
            rough=.868;
            c*=1.-.33*rain;
        }
    }else if kind==13u{
        c*=srgb(tex(k,v.uv).rgb)*1.45;rough=.74-.312*rain;
    }else if kind==14u{
        let leaf=plant(v);
        if leaf.a<.39{discard;}
        let nn=tex(30u+k,v.uv);
        let localN=nn.xy*2.-1.;
        n=normalize(original*.43+vec3f(0.,localN.y+.49,0.)+cross(v.n,vec3f(0.,1.,0.))*localN.x);
        let foliage=srgb(leaf.rgb);
        if c.b<.04&&g.clock.y==1.{
            let ochre=vec3f(1.,.32,.018);
            let maple=vec3f(1.,.076,.018);
            let amount=(.96-.41*smoothstep(.58,.95,v.uv.y))*smoothstep(-.09,-.003,leaf.g-leaf.r);
            let branch=foliage*vec3f(.83,.82,.76);
            c=mix(branch,mix(maple,ochre,step(.29,c.g))*(foliage.g*2.55+.029),amount);
        }else if g.clock.y==4.{
            let powder=smoothstep(.44,.74,.356*localN.y+leaf.g*.69+leaf.r*.32+.21*(1.-v.uv.y));
            c=mix(foliage*vec3f(.31,.55,.76),vec3f(.51,.66,.79)*(.42+leaf.g),powder);
        }else if g.clock.y==3.{
            c=mix(c*foliage*vec3f(2.,1.67,.82),vec3f(.32,.195,.056),.22);
        }else{c*=foliage*vec3f(.91,1.17,.93);}
        ao=mix(.64,1.,1.-v.uv.y);
        grass=1.;metal=0.;rough=.8;
        if dot(n,V)<0.{n=normalize(n+V*.55);}
    }else if kind==40u{
        let flame=.55+.32*sin(g.clock.x*3.4+v.p.z*.117)+.1*sin(g.clock.x*1.32);
        emission=c*(.316+g.weather.y*(.98+flame));
    }else if kind==15u{
        if abs(n.y)<.68{
            let val=facade(v.p,n,c,k,reflect(-V,n));
            c=val.rgb;
            let rnd=hash21(vec2f(floor(dot(v.p,n)),floor(v.p.y/6.24)));
            emission=mix(vec3f(1.,.57,.21),vec3f(.44,.76,1.),rnd)*val.w*(.76+rnd*.87)*pow(g.weather.y,2.);
            rough=select(.63,.284,k!=2u);metal=select(.05,.42,k!=2u);
        }
    }else if kind==16u{
        emission=c*(.037+f32(k)*g.weather.y);
    }else if kind==17u||kind==21u{
        let rightWay=k==16u||dot(v.n,V)<0.;
        c=billboard(k,select(vec2f(1.-v.uv.x,v.uv.y),v.uv,rightWay));
        if v.mat.z==31u{
            emission=c*(.33+g.weather.y*1.24)*(.81+.19*band(fract(v.uv.y*92.)-.5,.32));
        }
        if k==16u{emission=c*(.19+.66*g.weather.y);}
        if kind==17u{grass=.62;}
    }else if kind==20u{
        if mesh_fence(v.uv)<.45{discard;}
    }else if kind==24u{
        // Sidewall relief, moulded shoulders and four water channels.
        let p=v.local;
        let r=length(p.xy);
        let handed=select(-1.,1.,((v.id-1u)%11u)%2u==0u);
        let phi=atan2(p.y,p.x);
        let u=phi/6.283185;
        let side=smoothstep(.107,.128,abs(p.z));
        let still=1.-smoothstep(5.,24.,ins.attr.z);
        let close=1.-smoothstep(8.,24.,dist);
        let detail=still*close;
        let arc=fract(u*2.+.5);
        let channel=abs(abs(abs(p.z)-.061)-.025);
        let voids=1.-smoothstep(.0027,.005,channel);
        let sipes=band(fract(u*68.+abs(p.z)*4.9)-.5,.073)*smoothstep(.074,.126,abs(p.z));
        let mould=band(fract(u*217.)-.5,.25);
        let wear=textureSampleLevel(maps,rep,p.xy*12.+p.z*3.4,0,1.1).r;
        c*=.66+wear*.92+.23*side;
        c*=1.-(1.-side)*(.69*voids+.51*detail*sipes);
        let outside=r>.278&&r<.349;
        if outside&&side>.05{
            let radius=select(.309,.342,((u32(ins.paint.w+.5)>>16u)&7u)==0u&&abs(p.z)<.129&&r>.324);
            let uv=vec2f((.5-arc)*2.52*handed+.5,.5-(r-radius)*25.);
            let label=textureSampleLevel(maps,rep,clamp(uv,vec2f(.001),vec2f(.999))*vec2f(1.,.25),82,1.).r;
            let mark=smoothstep(.14,.72,label)*step(abs(uv.x-.5),.5)*step(abs(uv.y-.5),.5);
            c+=vec3f(.28,.29,.293)*mark*mix(.23,1.,still)*close;
            c*=1.+.25*detail*mould;
        }
        rough=.713-.147*wear-.085*side;
        ao*=.79+.21*side;
    }else if kind==42u{
        let k=(u32(ins.paint.w+.5)>>20u)&7u;
        c=array<vec3f,6>(vec3f(.78,.025,.005),vec3f(.008,.18,.863),vec3f(.36,.935,.012),vec3f(1.,.475,.009),vec3f(.018),vec3f(.812,.473,.129))[min(k,5u)];
        metal=.28;rough=.233;coat=.68;
    }else if kind==43u{
        let p=v.local.xy;
        let radius=length(p);
        let phase=atan2(p.y,p.x)/6.283185;
        let holes=vec2f(fract(phase*30.+floor(radius*34.)*.47)-.5,fract(radius*34.)-.5);
        let d=length(holes*vec2f(1.,.793));
        let hole=(1.-smoothstep(.091,.166,d))*step(.128,radius);
        let machining=sin(radius*1422.);
        let micro=1.-smoothstep(6.,21.,dist);
        let track=smoothstep(.101,.128,radius);
        c*=mix(.58,1.,track)*(.93+machining*.082*micro)*(1.-.94*hole*micro);
        let heat=ins.extra.w;
        emission=vec3f(1.,.064+.11*heat,.004)*smoothstep(.341,.955,heat)*track*2.12*(1.-hole*.96);
        rough=.35+.06*machining*micro;
    }else if kind==26u{
        let enabledLight=step(-3.2+f32(k)*.55,g.clock.x);
        let green=step(0.,g.clock.x);
        if length(v.uv-.5)>.49{discard;}
        c=vec3f(.018);
        emission=mix(vec3f(1.,.012,.002),vec3f(.02,1.,.22),green)*(enabledLight*12.)*(1.-smoothstep(1.,1.8,g.clock.x));
    }else if kind==27u{
        let q=v.local.zy*91.;
        let a=fract(q+vec2f(.5*floor(q.y),0.));
        c*=.02+1.22*step(.39,length(a-.5));ao=.65;
    }else if kind==28u{
        let r=triplanar(2u,v.p,n,.16);
        let weathering=vnoise(v.p.xz*.88+v.p.y*.106);
        let joins=band(fract(v.p.y/4.67)-.5,.0041)*(1.-smoothstep(29.,151.,dist));
        c*=mix(vec3f(.68),r*2.02,.73)*(.74+.36*weathering-.24*joins);
        rough=.83-.37*rain;
    }else if kind==29u{
        let rib=vec2f(v.p.x+v.p.z,v.p.y);
        let phase=rib.x*20.;
        let face=1.-abs(n.y);
        let fade=face*(1.-smoothstep(30.,178.,dist));
        n=normalize(n+vec3f(n.z,0.,n.x)*cos(phase)*.31*fade);
        c*=.82+.18*sin(phase)*fade+.115*vnoise(rib*5.);
    }else if kind==32u{
        let u=vec2f(dot(v.p,vec3f(n.z,0.,-n.x)),v.p.y);
        let speckle=tex(2u,u*.29).rgb;
        let run=vnoise(u*vec2f(1.43,.125));
        c*=mix(.85,1.075,run)*(.76+.37*speckle);
        rough=.83-.17*rain;
    }else if kind==33u{
        let uv=v.p.xz*vec2f(4.83,3.4);
        let patina=tex(11u,v.p.xz*.27).r;
        let tile=floor(uv);
        let amount=1.-smoothstep(72.,217.,dist);
        let relief=cos(uv.x*6.283);
        let rows=band(fract(uv.y)-.48,.38);
        n=normalize(n+amount*vec3f(.274*sin(uv.x*6.283),0.,.06*(rows-.18)));
        c*=.89+amount*(.095*relief-.20*(1.-rows)+.241*(hash21(tile)-.5))+.23*patina;
        rough=.672-.24*rain;
    }else if kind==34u{
        // Outside reflection and inside blind are evaluated at different depths.
        let q=v.uv-.5;
        let frame=rectangle(q,vec2f(.438,.453));
        let glass=frame*(1.-max(band(q.x,.022),band(q.y+.097,.016)));
        let seed=f32(v.mat.w)/255.;
        let rr=reflect(-V,n);
        let inside=q+vec2f(dot(rr,vec3f(n.z,0.,-n.x)),-rr.y)*.28/max(.15,dot(V,n));
        let blind=band(fract(inside.y*24.)-.5,.46)*step(q.y,seed-.51);
        let lattice=(1.-band(fract(q.x*6.)-.5,.446))+(1.-band(fract(q.y*8.)-.5,.42));
        let pane=select(glass,glass*sat(1.-lattice*.94),k==1u);
        let darkness=select(.6,1.,k==1u);
        let wash=(sky_color(rr,3.)*.049+.038*blind)*(.6+.53*seed);
        let day=select(vec3f(.02,.047,.068)+wash,vec3f(.399,.362,.274)+wash,k==1u);
        c=mix(vec3f(.064,.05,.041),day,pane);
        emission=vec3f(1.,.59,.24)*pane*pow(g.weather.y,2.)*darkness*(.26+.6*blind+seed)*step(.24,seed);
        metal=.21*pane;rough=.56-.32*pane;
    }else if kind==35u{
        let q=v.uv-.5;
        let grooves=band(fract(select(q.y*34.,q.x*13.,k>0u))-.5,.39);
        let inset=rectangle(q,vec2f(.407,.431))*(1.-band(q.y,.045));
        c*=.93-inset*(.58-.36*grooves);
        rough=.586;
    }else if kind==38u||kind==39u{
        let q=v.local.xz+vec2f(.83,.32)*v.local.y;
        let grain=tex(0u,q*8.7);
        let warp=sin(dot(v.local,vec3f(1542.,1255.,794.)));
        let close=1.-smoothstep(.46,1.67,dist);
        c*=.903+grain.r*.75+warp*.061*close;
        n=normalize(n+(grain.rgb-.2)*.185*close);
        rough=.796;ao*=.93;
    }
    let VdotN=max(.001,dot(V,n));
    let R=reflect(-V,n);
    var sh=0.;
    if !studio_mode(){sh=shadow(v.p,original,dist);}
    let sun=sunlight()*sh*(1.-shelter);
    let skyTop=sky_color(vec3f(.13,.946,-.16),5.);
    let hemi=(.48+.58*n.y);
    var amb=mix(vec3f(.37,.37,.38)*(skyTop+sunlight()*.019),skyTop*1.37,sat(hemi));
    amb+=vec3f(.098,.116,.154)+g.weather.y*vec3f(.133,.152,.26);
    if g.sun.w<1.{amb=amb*vec3f(.21,.26,.35)+skyTop*.29;}
    amb*=.88+.12*sh;
    if g.clock.y==12.{
        amb+=(1.-sh)*vec3f(.83,.79,.61)*sat(g.sun.w*.17)*(.61+.29*n.y);
    }
    if g.clock.y==14.{
        // A city full of luminous roofs provides a lower hemisphere of light
        // even with no direct illumination on the underside of the track.
        let indirect=sat(.52-.67*n.y)*(.41+.59*sat(g.sun.w*.23));
        amb+=(1.-sh)*vec3f(.49,.482,.44)*sat(g.sun.w*.17)*(.72+.19*n.y);
        amb+=indirect*vec3f(.34,.49,.61);
    }
    amb+=g.sampling.w*vec3f(.62,.94,1.76)*(.413+.81*hemi);
    amb*=1.-shelter*.49;
    var local=vec3f(0.);
    if kind==10u||kind==11u||kind==13u||(kind>=44u&&kind<=46u)||(g.sun.w<1.&&dist<99.&&(kind==12u||kind==21u||kind==0u)){
        let extra=contacts(v.p,n,wet,R);ao*=extra.ao;local=extra.color;
        if kind==10u{
            let offset=fract((v.uv.y-11.)/32.+.5)-.5;
            let z=abs(v.uv.x)-6.7;
            let d=vec2f(z,offset*32.)/vec2f(5.7,9.1);
            let glow=exp(-dot(d,d));
            let city=f32(g.clock.y==2.||g.clock.y==5.);
            let hue=mix(vec3f(1.,.478,.22),vec3f(.31,.57,1.),city*step(.0,sin(floor((v.uv.y-11.)/32.+.5)*.7)));
            let intensity=select(0.,g.weather.y,v.mat.w==2u);
            local+=hue*glow*intensity*(6.+city*7.5);
            let sheen=pow(sat(1.-abs(z)/7.),3.);
            emission+=hue*sheen*(glow*.68+.31)*intensity*(.012+.42*wet);
            local+=vec3f(1.1,.91,.73)*shelter*(5.614+2.8*sin(v.uv.y*.84));
        }
    }
    if car {
        let roadlight=abs(sin((v.p.x+v.p.z)*.0982));
        let available=select(1.,.44,g.sun.w<1.);
        amb+=vec3f(.66,.54,.46)*g.weather.y*(.37+roadlight*.77)*sat(n.y*.66+.57)*available;
        amb+=(vec3f(.05,.05,.05)+vec3f(.22,.29,.37)*g.weather.y)*available;
    }
    if g.clock.y==11.{amb=vec3f(.082,.118,.231)+.21*skyTop+vec3f(.153,.266,.499)*(.49-.44*n.y);}
    if studio_mode(){amb=display_irradiance(v.p,n);}
    let f0=mix(vec3f(mix(.037,.028,wet)),c,metal);
    let fres=fresnel(f0,VdotN);
    var sparkLight=vec3f(0.);
    if g.clock.y==10. && dist<112. {
        let fade=1.-smoothstep(57.,112.,dist);
        let speed=vec3f(1.,.164,.011)*mix(1.,.716,g.weather.y)*fade;
        var warmth=0.;var glaze=0.;
        for(var i=0u;i<12u;i++){
            let source=light.furnace[i];
            let dv=source.xyz-v.p;
            let d2=dot(dv,dv);
            if source.w<.018||d2>2610.{continue;}
            let l=dv*inverseSqrt(max(.1,d2));
            let k=source.w*(1.-smoothstep(851.,2610.,d2))/(79.+d2);
            warmth+=k*(.16+.84*sat(dot(l,n)+.22));
            let mirror=pow(sat(dot(R,l)),mix(23.,4.,rough));
            glaze+=mirror*k;
        }
        local+=speed*warmth*2970.;
        sparkLight+=speed*glaze*(21.+69.*metal+240.*coat+170.*wet);
    }
    if light.flashes[0].w>0. && dist<96. {
        for(var i=0u;i<2u;i++){
            let spark=light.flashes[i];
            let delta=spark.xyz-v.p;
            let d2=dot(delta,delta);
            if spark.w<=0.||d2>49.{continue;}
            let toSpark=delta*inverseSqrt(max(.005,d2));
            let intensity=vec3f(1.,.274,.045)*spark.w*(1.-smoothstep(10.,49.,d2))/(.64+d2);
            let scatter=.13+.87*sat(dot(n,toSpark));
            local+=intensity*32.*scatter;
            let glint=pow(sat(dot(R,toSpark)),mix(88.,7.,rough));
            sparkLight+=intensity*glint*(.55+3.6*wet+2.1*coat+1.67*metal);
        }
    }
    let lit=max(0.,dot(n,L))*(1.-.4*grass)+grass*(.19+.38*sat(dot(V,-L)));
    var col=(c*(1.-metal)*(1.-fres))*(amb*ao+(sun*lit+local)*ao/PI);
    col+=ggx(n,L,V,rough,f0)*sun*ao;
    if car || rough<.58||kind==10u||kind==45u||kind==44u{
        let env=environment(R,rough,v.p);
        let specFade=(1.-.93*rough*rough)*select(.41+.56*wet,1.,car);
        let f=mix(f0,vec3f(max(.04,1.-rough)),pow(1.-VdotN,5.));
        col+=env*f*ao*specFade*(1.-shelter*.91);
        if coat>0.{
            let coatF=.043+.957*pow(1.-VdotN,4.8);
            col=col*(1.-coatF*.86)+coatF*environment(R,.095,v.p)*ao*.94;
            col+=sun*ggx(n,L,V,.107,vec3f(.04))*ao;
        }
    }
    if grass>.01{col+=c*grass*(skyTop*.17+sun*.033)*ao;}
    col+=emission+sparkLight;
    if studio_mode(){
        if virtual_image(v.id){
            let pos=flip_position(v.p);
            let ground=ground_image(pos);
            let y=dot(v.p-light.cars[0][0].xyz,stage_frame()[1]);
            return MaterialPixel(vec4f(ground.rgb+max(col,vec3f(0.))*ground.w,dist*.001),vec4f(.5,.5,sat(y/1.5),.31));
        }
        return MaterialPixel(vec4f(max(col,vec3f(0.)),dist*.001),vec4f(packed_normal(n),0.,1.));
    }
    let gearId=select((v.id-228u)/2u,(v.id-246u)/4u,v.id>=246u);
    let carId=select((v.id-1u)/11u,gearId,wing);
    let mask=select(.25,select(.55+.025*f32(carId),1.,carId==u32(light.primary.w)),car);
    return MaterialPixel(vec4f(fogged(max(col,vec3f(.0)),-V,dist),min(dist*.001,6e4)),vec4f(packed_normal(n),wet,mask));
}
@fragment fn window(v:Pix)->@location(0) vec4f{
    let ins=instances[v.id];
    let dir=normalize(v.p-view_origin(v.id));
    let n=faceForward(normalize(v.n),dir,normalize(v.n));
    let R=reflect(dir,n);let env=environment(R,.085,v.p);
    let f=.047+.91*pow(1.-abs(dot(dir,n)),4.3);
    let cockpit=g.lens.w==2.&&distance(v.p,g.eye.xyz)<2.9;
    var alpha=select(.61+f*.35,.051+f*.094,cockpit);
    var c=vec3f(.005,.009,.015)+env*(.102+f);
    if !studio_mode(){
        c+=sunlight()*ggx(n,g.sun.xyz,-dir,.117,vec3f(.049))*shadow(v.p,n,distance(v.p,g.eye.xyz));
    }else if virtual_image(v.id){
        let ground=ground_image(flip_position(v.p));
        c=ground.rgb+c*ground.w;
    }
    if ins.attr.w>=6. {
        let edge=pow(1.-sat(abs(dot(n,dir))),3.6);
        let onboard=ins.attr.w>=8.;
        let coverage=ins.attr.w-select(6.,8.,onboard);
        let d=smoothstep(0.55,3.1,distance(v.p,g.eye.xyz));
        let stripe=.66+.34*step(.42,fract(v.local.y*23.-g.eye.w*2.));
        c=(vec3f(1.57,.37,.041)*(.45+edge*1.37)+env*.056)*stripe;
        alpha=(.016+.136*edge+coverage*coverage*.19)*d*select(1.,smoothstep(0.,.71,coverage),onboard);
    }else if ins.attr.w>=4. {
        let edge=pow(1.-sat(abs(dot(n,dir))),2.6);
        let stripe=.67+.33*step(.43,fract(v.local.y*32.+g.eye.w*2.7));
        c=(vec3f(2.34,.111,.021)*(.54+edge)+env*.18)*stripe;
        alpha=(.086+.129*edge)*(ins.attr.w-4.);
    }else if ins.attr.w>=2. {
        let edge=pow(1.-sat(abs(dot(n,dir))),3.1);
        let stripes=.85+.15*sin(v.p.y*147.);
        c=(vec3f(.063,.62,.855)*(.5+1.23*edge)+env*.13)*stripes;
        if v.mat.x==4u {c=vec3f(.20,1.68,2.75)*(1.+3.7*ins.attr.x);}
        let transmission=(ins.attr.w-2.)*smoothstep(1.4,5.7,distance(v.p,g.eye.xyz));
        alpha=(.063+.062*edge)*transmission;
    }else if ins.attr.w>.5 {
        c=vec3f(.056,.54,.764)*(.55+f*2.)+env*.23;
        alpha=.212;
        if (u32(v.pos.x)+u32(v.pos.y))%2u==0u {discard;}
    }
    return vec4f(c,alpha);
}

// Arc-local last passage of the rubber lip. Motion slows at both end stops.
fn water_age(q:vec2f,car:u32,arm:u32)->vec2f{
    let v=q-wiper_origin(car,arm);
    let r=length(v);
    var limits=select(select(vec2f(.189,.816),vec2f(.14,.62),arm==1u),vec2f(.296,1.203),car==0u);
    if car==4u{limits=vec2f(.153,.842);}
    let theta=atan2(v.y,v.x)-.008;
    let u=theta/sweep_max(car);
    if r<limits.x||r>limits.y||u<0.||u>1.{return vec2f(1.,0.);}
    let first=.928*acos(1.-u*2.)/6.283185;
    let t=sweep_clock();
    let since=min(fract(t-first),fract(t-(.928-first)));
    let trace=(.52+.48*sin(266.*r+sin(831.*r)))*exp(-since*10.);
    return vec2f(since,trace);
}
fn beads(q:vec2f,freq:f32,density:f32)->vec3f{
    let s=q*freq;
    let key=hash22(bitcast<vec2u>(vec2i(floor(s))));
    let u=fract(key.x*53.61);
    if u>density{return vec3f(0.);}
    let rad=.058+.133*key.x;
    var p=(fract(s)-mix(vec2f(.25),vec2f(.75),key))/rad;
    let age=fract(key.y*23.+g.eye.w*(.8+key.x));
    let gate=smoothstep(0.,.13,age)*(1.-smoothstep(.76,1.,age))*smoothstep(0.,.056,density-u);
    p.y*=.674;
    let w=dot(p,p);
    let body=1.-smoothstep(.37,1.18,w);
    let rim=1.-smoothstep(.04,.43,abs(w-.713));
    return vec3f(p*body,body*.26+rim*(.33+.19*p.y))*gate;
}
@fragment fn film(v:Pix)->@location(0) vec4f{
    let car=v.mat.y;
    let side=abs(v.n.z)>.61;
    let b=screen_base(car,v.local.z);
    let frontal=vec2f(v.local.z,(b.x-v.local.x)*b.y);
    let q=select(frontal,vec2f(-v.local.x,v.local.y),side);
    var clear=vec2f(1.,0.);
    if !side&&v.local.x>0.{
        clear=water_age(q,car,0u);
        if car>0u&&car!=4u{
            let alt=water_age(q,car,1u);
            if alt.x<clear.x{clear=alt;}
        }
    }
    let rate=sat(g.weather.z/64.);
    let wind=select(vec2f(.0014,.015),vec2f(.035,-.003),side);
    let scatter=q-wind*g.eye.w;
    let density=(.166+.22*rate)*smoothstep(.021,.67,clear.x);
    let small=beads(q,58.,density*.93);
    let large=beads(scatter,26.,density*.72);
    let run=beads(q-vec2f(0.,.063*g.eye.w),34.,density*.34);
    let ripple=.044*clear.y;
    let lensing=large+small*.73+run*.86+vec3f(0.,ripple*.6,ripple);
    if lensing.z<.031{discard;}
    return vec4f(.5+.5*lensing.x,.5-.5*lensing.y,lensing.z,.875);
}
