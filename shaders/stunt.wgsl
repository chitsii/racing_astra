// The local road axes are recovered from the derivatives of the swept
// surface. The same tangent-space detail holds across the crown of a loop.
struct RoadSurface { base:vec3f, light:vec3f, n:vec3f, r:f32, w:f32, metal:f32 }
fn tracks(v:Pix,n:vec3f,micro:vec2f)->vec3f{
    let px=dpdx(v.p);let py=dpdy(v.p);
    let ax=dpdx(v.uv);let ay=dpdy(v.uv);
    let t=px*ay.y-py*ax.y;
    let u=py*ax.x-px*ay.x;
    let inv=inverseSqrt(max(1e-14,max(dot(t,t),dot(u,u))));
    return normalize(n+(micro.x*t-micro.y*u)*inv*sign(ax.x*ay.y-ax.y*ay.x));
}
fn charge_plate(v:Pix)->vec4f{
    let q=v.uv;
    let h=abs(q.x);
    let countdown=g.eye.w;
    let type_id=v.mat.y;
    let end=abs(q.y-.5)*2.;
    let edge=max(h,end);
    let symbol=fract(q.y*3.96+.79*h+.07)-.5;
    let speed=1.-smoothstep(.0,.33,abs(fract(q.y-countdown*1.22)-.5));
    let hue=select(vec3f(.008,.81,1.),vec3f(1.,.39,.006),type_id==1u);
    let rim=mix(hue,vec3f(.085,.13,1.),select(.61,.0,type_id==1u));
    let block=rectangle(vec2f(q.x,q.y-.5),vec2f(.881,.452));
    var c=mix(vec3f(.016,.029,.084),rim,.48*block);
    let hatch=band(fract(43.*q.y)-.5,.04);
    c*=.73+.23*speed-.34*hatch;
    let arrow=band(symbol,.197);
    let core=band(symbol+.112,.019);
    let inside=block*band(h,.807)*max(arrow,core);
    c=mix(c,mix(hue,vec3f(1.),.39*(1.-h)+.46*core),inside);
    let rail=max(band(edge-.95,.028),band(h-.819,.016));
    c=mix(c,hue,rail);
    return vec4f(c,(1.9-.72*g.weather.y)*(.26+inside*(1.29+2.*speed)+rail*2.89));
}

fn speedway(v:Pix,n:vec3f,dist:f32,rain:f32)->RoadSurface{
    let uv=v.uv;
    let sky=v.mat.y==0u;
    let x=abs(uv.x);
    let s=uv.y;
    let edge=g.road.y-x;
    let cx=(v.color.r*2.-1.)*g.road.y;
    let line=uv.x-cx+.086*sin(s*.097);
    let contact=abs(line)-.851;
    let groove=exp(-contact*contact*1.9);
    let bump=tex(14u,uv/2.26).rgb;
    let weathering=tex(2u,uv/5.).r;
    let dirt=tex(15u,uv/24.).r;
    let detail=1.-smoothstep(30.,116.,dist);
    let matting=tex(0u,uv/2.26).r;
    let moisture=sat((1.-v.color.a)*4.32);
    let flow=.7*vnoise(uv*.069)+.3*dirt;
    let damp=sat(rain+moisture);
    let water=damp*(.48+.52*smoothstep(.36,.61,flow))*(1.-.24*groove);
    let coarse=tex(24u,uv/7.35).rgb;
    let ripples=tex(1u,vec2f(uv.x*.345,s*.0234)).r;
    let rubber=tex(0u,vec2f(uv.x*1.3+.117*ripples,s*.0421)).r;
    let pits=tex(10u,uv*vec2f(.235,.157)).r;
    let grain=(bump.rg*2.-1.)*.974+(coarse.rg*2.-1.)*.643;
    let surface=tracks(v,n,grain*(1.-.87*water));
    let dash=fract((s+.19*x)/6.37);
    let banding=fract((s+.052*x)/2.19);
    let brace=band(dash-.5,.013);
    let dashline=band(fract(s/11.25)-.5,.164);
    let outer=1.-smoothstep(-.37,.013,edge);
    let seam_x=band(fract((uv.x+.01)/3.72)-.5,.004);
    let seam_y=band(banding-.5,.007);
    let seam=max(seam_x,seam_y);
    let slot=step(.447,abs(fract(s/1.94)-.5))*(1.-smoothstep(10.,31.,dist));
    let grip=mix(.45,.78,outer);
    let clean=vec3f(.39,.48,.57)*(.88+.33*weathering);
    let chips=clamp(.877+(matting-.161)*3.62+(pits-.36)*.477+.36*(rubber-.14)+.195*weathering,.56,1.62);
    let panel=vec3f(.052,.066,.089)*chips*(.73+.64*dirt);
    var c=mix(panel,clean,select(.12,.72,sky)*outer);
    let stripes=band(edge-.1,.136);
    let inside=band(edge-1.133,.031);
    let broken=band(edge-1.433,.059)*dashline;
    let runner=band(x-3.7,.051)*dashline;
    let grid=lane_paint(uv,g.road.y,5u);
    c=mix(c,grid.rgb,grid.a*(1.-smoothstep(1.18,1.24,min(s,g.road.x-s-46.)))*
        max(step(s,1.24),step(g.road.x-49.,s)));
    let track_edge=band(edge+.64,.456);
    let cycle=fract((s+.73*edge)*.178);
    let zebra=band(cycle-.5,.269);
    let orbital=g.clock.y==11.;
    var accent=select(select(vec3f(.914,.006,.114),vec3f(1.,.072,.006),sky),vec3f(.998,.231,.026),orbital);
    var blue=select(select(vec3f(.007,.532,1.),vec3f(.011,.759,.961),sky),vec3f(.124,.961,.81),orbital);
    if g.clock.y==14.{
        accent=vec3f(1.,.154,.012);blue=vec3f(.009,1.,.72);
        c*=vec3f(.88,1.06,1.19);
    }
    c=mix(c,mix(vec3f(.052,.068,.092),accent,zebra),track_edge);
    c=mix(c,vec3f(.72,.8,.86),sat(stripes+inside+broken+.47*runner));
    let ramp=smoothstep(.003,.15,v.color.g);
    let arrow=band(fract((s+.5*x)/6.)-.5,.073);
    let rampMark=arrow*band(edge-3.12,1.34)*ramp;
    c=mix(c,accent,rampMark);
    let trans=band(edge-.717,.139);
    let sides=band(edge-.72,.043);
    c=mix(c,vec3f(.009,.026,.051),trans);
    let pulse=1.-smoothstep(.08,.33,abs(fract(s*.022-g.eye.w*.83)-.5));
    var glow=blue*sides*(.61+2.61*pulse);
    glow+=blue*band(edge-2.61,.036)*band(dash-.5,.086)*1.74;
    glow+=blue*exp(-abs(edge-.72)*.68)*.059*g.weather.y;
    glow+=accent*(rampMark*(1.3+pulse*2.42)+track_edge*zebra*.21);
    if orbital{
        let z=fract((s+.71*abs(edge-2.56))/7.2);
        let chevron=band(z-.5,.044)*band(edge-3.02,1.27);
        let k=fract(s/24.);
        let outer_line=band(edge-4.64,.052)+band(edge-4.439,.037);
        let wave=exp(-pow(abs(fract(s*.0081-g.eye.w*.788)-.5)*8.,2.));
        let arrow=chevron*smoothstep(.78,.833,abs(k-.5)*2.);
        let grille=band(abs(edge-1.52),.649)*band(fract(s/1.19)-.5,.32);
        let steel=vec3f(.245,.273,.307);
        c=mix(c,vec3f(.055,.071,.093)*(.74+weathering*.49),.56*grille);
        c=mix(c,steel,sat(outer_line+band(k-.18,.005)*band(edge-3.,1.47)));
        c=mix(c,steel*.419,sat(.33*band(edge-2.06,1.74)));
        glow+=vec3f(.066,.431,.79)*(.12+wave*2.1)*outer_line;
        glow+=blue*chevron*(.191+wave*2.71)+accent*arrow*.66;
        glow+=blue*band(edge-.17,.06)*1.18;
    }
    let hook=band(abs(edge-1.88),.36)*band(dash-.51,.067);
    c*=1.-sat(.32*seam*detail+.32*slot*outer+.2*brace*outer+.27*hook);
    // Cambered racing lines get a pair of staggered braking traces. Deck
    // joints stay square while traffic meanders over them and the paint.
    let tire=tex(1u,vec2f(line*.34,s*.027)).r;
    let load=sat(.18+.86*v.color.b+.4*v.color.g);
    let trace=smoothstep(.19,.78,ripples-.43*(pits-.39)+.24*vnoise(uv*.23));
    let delam=sat(.81+.92*(ripples-.5)+.64*(rubber-.13)+.27*(flow-.5));
    let zed=sin(.018*s)*.86+.29*sin(.16*s)+.107*cos(.363*s);
    let marks=abs(line+zed)-.787;
    let mark=band(marks,.137)*delam*(.19+.81*trace);
    let shoulder=1.-smoothstep(.25,2.4,edge);
    let grime=sat(smoothstep(.53,.67,pits+.36*ripples-.1*rubber)+.31*flow);
    let striping=.56*(ripples-.45)+1.21*(rubber-.173);
    let wear=sat(shoulder*grime*.74+mark*.85*load);
    let panel_id=floor(uv/vec2f(3.72,6.37));
    let tarmac=clamp(1.02+striping+(.16-.093*outer)*(hash21(panel_id)-.5),.54,1.62);
    let plates=1.-sat(shoulder*.21+seam*.167*detail+.55*wear);
    c*=plates*tarmac;
    c*=1.-groove*(.18+.16*v.color.b+.28*tire);
    c*=.83+.32*(weathering-.4)+.32*dirt;
    let rough=mix(clamp(.545+.23*(bump.b-.53)+.22*(pits-.381)-.16*outer-.126*groove-.074*wear+.076*striping,.202,.87),.117,water);
    let gloss=sat(water+.09*grip+.15*outer+select(.17,0.,sky));
    return RoadSurface(c*(1.-.52*water),glow,surface,rough,gloss,.08+.36*outer);
}

fn earth(v:Pix,n:vec3f,dist:f32,rain:f32)->RoadSurface{
    let x=v.uv.x;let s=v.uv.y;
    let guide=(v.color.r*2.-1.)*g.road.y;
    let lane=x-guide*.84;
    let tyre=abs(lane+sin(s*.05)*.14+sin(s*.152)*.09)-.844;
    let ruts=exp(-tyre*tyre*3.53);
    let edge=smoothstep(.53,1.,abs(x)/g.road.y);
    let stones=tex(115u,v.uv/2.68).rgb;
    let dirt=tex(113u,v.uv/5.81).rgb;
    let coarse=tex(114u,v.uv/4.2).rgb;
    let uv=vec2f(lane*.254,s*.17);
    let squish=tex(112u,uv).rgb;
    let tire_r=tex(117u,uv);
    let bump=tex(118u,v.uv/5.81);
    let grit=tex(119u,v.uv/4.2);
    let stain=vnoise(v.uv*.23);
    let blob=vnoise(v.uv*.052);
    let broad=smoothstep(.3,.86,blob*.61+stain*.39);
    let water=v.color.g;
    let rut=sat((1.-edge)*(.13+.45*ruts+.23*stain)+water*.17);
    let rough1=mix(srgb(coarse),srgb(dirt),.16+.73*broad);
    let rough2=mix(rough1,srgb(stones),sat(edge*.61+.21*stain));
    var c=mix(rough2,srgb(squish)*1.63,rut);
    let chalk=abs(x+sin(s*.45)*.039);
    let shoulder=band(chalk-g.road.y-.35,.075)*.62;
    let finish=step(s,1.25);
    let grid=lane_paint(v.uv,g.road.y,5u);
    c*=vec3f(1.37,1.23,1.13)*(.65+.23*broad+.43*stain);
    c*=1.-.27*ruts;
    if g.clock.y==10.{
        let fine=tex(127u,v.uv/3.427).rgb;
        let block=tex(126u,v.uv/5.276).rgb;
        let rim=smoothstep(.54,.95,edge);
        let black=mix(srgb(fine)*vec3f(.53,1.04,2.12),srgb(block)*vec3f(1.42,1.66,2.11),.44+rim*.3);
        let grade=dot(c,vec3f(.31,.62,.07));
        let cinder=grade*vec3f(.82,.745,.736)*(.67+.21*stain);
        c=mix(black*1.69,cinder,.47+.36*rut-.31*rim);
        c*=1.08-.266*ruts;
    }
    c=mix(c,grid.rgb,sat(shoulder+grid.a*finish)*.71);
    let pebble=srgb(tex(116u,v.uv/2.92).rgb);
    let cover=smoothstep(.07,.42,water+stain*.2);
    let current=g.eye.w;
    let wave=tex(120u,v.uv*.18+vec2f(current*.197,current*.05)).rg;
    let waves=tex(121u,v.uv*.104+vec2f(current*.086,-current*.047)).rg;
    c=mix(c,pebble*vec3f(.5,.64,.69)+vec3f(.029,.058,.057),cover);
    if g.clock.y==10.{
        c=mix(c,vec3f(.018,.134,.121)+pebble*vec3f(.31,.62,.641),cover*.716);
    }
    let damp=sat(.116+.87*rain+.21*stain+.11*ruts);
    let wet=sat(damp*sat(rain*.88+.14*stain+.12*ruts)+cover*1.52);
    let micro=mix(mix(mix(grit.rg,bump.rg,broad),tire_r.rg,rut),mix(wave,waves,.51),cover);
    let surface=tracks(v,n,(micro*2.-1.)*mix(.963,.226,cover));
    let rough=mix(.702+.17*bump.b-.27*wet,.086,cover);
    return RoadSurface(c*(1.-wet*.49),vec3f(0.),surface,rough,wet,0.);
}
