use super::*;
pub(super) fn make(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>)->Result<()>{
    let ground=land::Ground::make(t,m,rng);
    surface(t,m);
    rocks::build(t,&ground,m,rng)?;
    rails(t,m,rng,&ground);
    festival(t,m,rng,motion,&ground);
    if t.id==CALDERA{caldera::build(t,&ground,m,rng,motion);}
    Ok(())
}
fn surface(t:&Track,m:&mut Mesh){
    let skin=mat(0x855234,44,0,0,160);
    let count=t.points.len();
    for start in (0..count).step_by(64){
        let end=(start+64).min(count);
        for i in start..end{
            let a=t.frame(i as f32*t.step);
            let b=t.frame((i+1)as f32*t.step);
            let v=|r:Road,x:f32,idx:usize|{
                let s=idx as f32*t.step;
                let mut vertex=skin.v(r.pos(x,0.),r.u,vec2(x,s),1.);
                vertex.col[0]=((0.5+0.5*r.line/t.half)*255.)as u8;
                vertex.col[1]=(t.water(s)*255.)as u8;
                vertex
            };
            for j in 0..8{
                let l=(j as f32*0.25-1.)*(t.wall+1.);
                let r=l+(t.wall+1.)*0.25;
                m.four([v(a,l,i),v(a,r,i),v(b,r,i+1),v(b,l,i+1)]);
            }
        }
        m.end(ROAD,1850.);
    }
}

fn rails(t:&Track,m:&mut Mesh,rng:&mut Rng,g:&land::Ground){
    let dark=alloy(0x202123);
    let dirt=mat(0xbd7d3d,44,0,0,180);
    let n=t.points.len();
    let edge=t.wall;
    let track_color=if t.id==CALDERA{0x19c5c9}else{0xff4e0b};
    for side in [-1.,1.]{
        for start in (0..n).step_by(57){
            let end=(start+57).min(n);
            for i in start..end{
                let s=i as f32*t.step;
                let (a,b)=(t.frame(s),t.frame(s+t.step));
                let point=|r:Road,d:f32,s:f32|{
                    let mut p=r.pos(d*side,0.);
                    let k=smooth(edge+0.91,edge+6.,d);
                    p.y=mix(p.y,g.height(p.xz())-0.064+0.17*noise(p.xz()*1.16),k);
                    let mut v=dirt.v(p,r.u,vec2(d*side,s),1.-k*0.28);
                    v.col[0]=125;v.col[1]=(t.water(s)*255.)as u8;v
                };
                let width=if t.water(s)>0.17{15.}else{6.4};
                m.four([point(a,edge+0.978,s),point(a,edge+width,s),point(b,edge+width,s+t.step),point(b,edge+0.978,s+t.step)]);
                // Wire, not heavy concrete, leaves the cliff side visible.
                let guard=if t.water(s)>0.025||t.delta(s,0.).abs()<116.{2}else if a.curve*side< -0.00345||on_ramp(t,s){1}else{0};
                let post=(t.wall+0.09)*side;
                let x=post-0.013*side;
                if i%4==0{
                    block(m,a,post,0.21,0.,0.17,1.53,0.19,if guard==0{flat(0x6b4c37)}else{dark});
                    block(m,a,post,0.83,0.,0.185,0.25,0.194,if i%8==0{led(0xff6704,2)}else{led(0xfff0c3,2)});
                }
                if guard>0{
                    let accent=if guard==2{if i%8<4{YELLOW}else{0x14181b}}else if i%12<6{WHITE}else{track_color};
                    let (bottom,top)=if guard==2{(-0.45,0.69)}else{(-0.13,0.72)};
                    m.quad([a.pos(x,bottom),a.pos(x,top),b.pos(x,top),b.pos(x,bottom)],flat(accent));
                    m.quad([a.pos(x,top),a.pos(x+0.42*side,top),b.pos(x+0.42*side,top),b.pos(x,top)],dark);
                    let l=post-0.04*side;
                    m.quad([a.pos(l,0.28),a.pos(l,0.39),b.pos(l,0.39),b.pos(l,0.28)],dark);
                }else{
                    let v=if i%4==0{0.61}else{0.47};
                    let u=if (i+1)%4==0{0.61}else{0.47};
                    m.quad([a.pos(x,v),a.pos(x,v+0.155),b.pos(x,u+0.155),b.pos(x,u)],flat(if i%2==0{YELLOW}else{0x161312}));
                }
            }
            m.end(ROAD,821.);
        }
        for i in (0..n).step_by(12){
            let s=i as f32*t.step;
            let a=t.frame(s);
            let corner=(t.at(s-14.).f-t.at(s+14.).f).dot(a.r)*side>0.157;
            let ramp=on_ramp(t,s);
            if corner||ramp||t.water(s)>0.13||i%72==0||t.delta(s,0.).abs()<115.{
                let q=side*(edge+0.788);
                let color=if ramp{track_color}else{YELLOW};
                let h=if ramp||t.water(s)>0.13{5.9}else{4.38};
                let foot=a.pos(q,0.);
                let up=a.u;
                m.cylinder(foot-up,foot+up*h,0.052,dark,6);
                let tail=a.r*side*0.66-a.f*0.68;
                m.panel(foot+up*(h-1.28)+tail*0.265,up*1.21,tail*0.305,mat(0xffffff,17,if ramp{17}else{46},0,166));
                block(m,a,q,h+0.163,0.,0.21,0.32,0.27,led(color,5));
                if corner||i%24==0&&!ramp{
                    let id=if corner{16}else if t.water(s)>0.03{43}else if t.id==CALDERA{rng.pick(&[53,53,61,57,17,41,9])}else{rng.pick(&[40,46,9,1,50,5,7,8])};
                    let width=if corner{2.42}else{3.44};
                    let angle=if corner{0.48}else{0.106};
                    let axis=a.f-angle*a.r*side;
                    let r=a.pos(side*(edge+2.23),1.84);
                    for dx in [-0.84,0.84]{m.beam(r+axis*(width*dx)-up*2.96,r+axis*(width*dx),0.116,0.154,dark);}
                    m.panel(r,axis*width,up*(width*0.25),video(id));
                }
            }
        }
        m.end(DETAIL,510.);
    }
}

fn festival(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>,g:&land::Ground){
    let y=Vec3::Y;
    let pole=alloy(0xbebfc4);
    let dark=alloy(0x282529);
    for j in -8..=10{
        let r=t.frame(j as f32*10.);
        for z in [-1.,1.]{
            let base=r.pos((t.wall+6.6)*z,0.);
            let accents=[0xffc400,0xfd380d,0x171621,0x384262,WHITE];
            let color=if z<0.{rng.pick(&accents[..2])}else{rng.pick(&accents[2..])};
            let top=base+y*(4.39+if z>0.{0.818}else{0.});
            let roof=top+y*2.08;
            let apron=flat(color);
            m.obb(base-y*1.16,r.f*4.98,y*1.247,r.r*5.02,crate::mesh::surface(2,0xa58561));
            let f=r.f*4.65;let right=r.r*4.65;
            let p=[top+f+right,top-f+right,top-f-right,top+f-right];
            for k in 0..4{
                let a=p[k];let b=p[(k+1)%4];
                m.cylinder(a,a-y*6.39,0.069,pole,7);
                m.quad([a,b,b.lerp(roof,0.997),a.lerp(roof,0.997)],apron);
                m.quad([a,b,b-y*0.66,a-y*0.66],apron);
                m.beam(a,b,0.14,0.14,dark);
            }
            m.obb(base+y*1.37,r.f*3.96,y*1.89,r.r*1.81,dark);
            m.panel(base+y*1.87-r.r*(1.83*z),r.f*3.62*z,y*0.87,video(rng.pick(&[40,46,9,1,5,50])));
            if j%2==0{
                let mast=base+r.f*4.6;
                let high=12.+rng.unit()*4.;
                m.cylinder(mast,mast+y*high,0.11,pole,7);
                m.panel(mast-y*0.46+y*(high-0.46)+r.f*2.34,r.f*2.31,y*0.912,mat(0xffffff,17,rng.pick(&[46,1,9,40,50]),0,128));
            }
            m.end(DETAIL,875.);
            for k in -6..=6{
                if rng.chance(0.14){continue}
                let p=base+r.f*(k as f32*0.69)-r.r*((4.97+rng.range(-0.52,0.39))*z);
                let color=flat(rng.pick(&[0x160e0a,0xd82712,0xff6a26,0x15243a,0x1246b8,0xffcf4b,WHITE]));
                let skin=flat(rng.pick(&[0xffbc8a,0x8c502f,0xbf7b44]));
                let h=rng.range(1.53,1.91);
                let body=p+y*(h*0.48);
                m.frustum(body-y*0.15,p+y*(h-0.32),0.18,0.238,color,6);
                m.cylinder(p+y*(h-0.34),p+y*h,0.135,skin,7);
                m.frustum(p+y*(h-0.14),p+y*(h+0.04),0.167,0.11,dark,8);
                for s in [-1.,1.]{
                    let offset=r.f*s*0.124;
                    m.beam(body+offset,p+offset*1.41,0.162,0.168,flat(0x202131));
                    let shoulder=p+offset*1.74+y*(h-0.42);
                    let elbow=shoulder-r.r*z*0.204+offset*0.5+y*rng.range(-0.31,0.18);
                    m.beam(shoulder,elbow,0.13,0.131,color);
                    m.beam(elbow,elbow-r.r*z*0.21+y*rng.range(-0.2,0.44),0.105,0.096,skin);
                }
            }
            m.end(DETAIL,216.);
        }
    }
    for zone in &t.features.zones{
        let at=zone.a-24.;
        let r=t.frame(at);
        for z in [-1.,1.]{
            let x=z*(t.wall+1.51);
            block(m,r,x,2.4,0.,1.7,7.39,1.95,flat(YELLOW));
            for j in 0..5{
                block(m,r,x,j as f32*1.21+0.516,0.,1.75,0.29,2.,dark);
            }
            block(m,r,x,4.39,0.,1.95,0.16,2.2,led(ORANGE,6));
        }
        block(m,r,0.,6.91,0.,t.wall*2.+5.2,2.54,2.,dark);
        block(m,r,0.,5.61,0.,t.wall*2.+5.2,0.17,2.04,led(YELLOW,4));
        m.panel(r.pos(0.,6.92)-r.f*1.022,r.r*5.1,r.u*1.19,video(43));
        for side in [-1.,1.]{
            m.panel(r.pos((t.wall-4.)*side,6.91)-r.f*1.022,r.r*5.4,r.u*1.18,sign(46));
        }
        m.end(ROAD,1270.);
    }
    if t.id==CALDERA{return}
    // A wind farm traces the high outer ridge. The generators are positioned
    // from terrain elevation so there is no separate reverse-course art.
    for i in 0..19{
        let a=TAU*i as f32/19.;
        let dir=vec2(a.cos(),a.sin());
        let p=(t.lo+t.hi)*0.5+dir*vec2(800.,582.);
        if g.distance(p)<69.{continue}
        let pos=crate::track::lift(p,g.height(p)-7.);
        let hub=pos+y*rng.range(93.,158.);
        let o=hub+Vec3::X*7.;
        m.frustum(pos,hub,4.74,2.51,alloy(0xe2d9c7),12);
        m.cube(hub,vec3(9.65,4.42,4.1),alloy(WHITE));
        m.cylinder(hub,o,2.47,alloy(WHITE),12);
        m.cylinder(hub+y*1.9,hub+y*2.522,0.484,led(ORANGE,6),7);
        m.end(ROAD,2800.);
        for j in 0..3{
            let a=TAU*j as f32/3.;
            let u=vec3(0.,a.cos(),a.sin());let q=Vec3::X.cross(u);
            let mt=alloy(0xf7f0eb);
            m.frustum(o,o+u*7.2,1.06,0.828,mt,7);
            let middle=o+u*10.7;
            let tip=o+u*51.+q*4.2;
            m.quad([o-q*0.86,middle-q*2.47,middle+q*1.75,o+q*0.86],mt);
            m.quad([middle-q*2.47,tip-q*0.64,tip+q*0.64,middle+q*1.75],mt);
            m.quad([tip-q*0.66,tip+q*0.66,tip+u*4.8+q*0.37,tip+u*4.8-q*0.37],flat(ORANGE));
        }
        m.end_at(LAND,0.,2880.,(FX_ID+motion.len())as u32);
        motion.push(Motion::Turbine(o,rng.unit()*TAU));
    }
}

