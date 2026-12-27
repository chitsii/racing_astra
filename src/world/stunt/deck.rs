use super::*;

pub(super) fn surface(t:&Track,m:&mut Mesh){
    let sky=t.aerial();
    let paint=if t.id==crate::track::MERIDIAN{0xff571d}else if t.wings(){0xfcb51f}else if t.id==QUASAR{0x89f6fe}else if sky{ORANGE}else{PINK};
    let casing=alloy(if sky{0xc7d4e0}else{0x352f56});
    let body=alloy(0x46526d);
    let joint=alloy(GRAPHITE);
    let white=alloy(WHITE);
    let n=t.points.len();
    let edge=t.wall;
    let glow=if t.id==crate::track::MERIDIAN{0x2bffcb}else if t.wings(){0x09edbf}else if t.id==QUASAR{0xfc603a}else if sky{0x28eaff}else{0x009cff};
    let mt=mat(0xffffff,45,if sky{0}else{1},0,0);
    for begin in (0..n).step_by(64){
        let end=(begin+64).min(n);
        for i in begin..end{
            let s=i as f32*t.step;
            if surface_cut(t,s+0.5*t.step){continue}
            let next=s+t.step;
            let fork=t.fork_at(s+0.5*t.step);
            let paths=if fork.is_some(){&[-1.,1.][..]}else{&[0.][..]};
            for &branch in paths{
            let (a,b)=(t.frame_at(s,branch),t.frame_at(next,branch));
            let humidity=if t.id==crate::track::CASCADE{
                [cascade::mist(a.p),cascade::mist(b.p)]
            }else{[0.,0.]};
            let slab=|r:Road,x:f32,v:f32|{
                let mut vertex=mt.v(r.pos(x,0.),r.u,vec2(x,v),1.);
                vertex.col[0]=((0.5+0.5*r.line/t.half)*255.)as u8;
                vertex.col[1]=(t.elevation(v)/5.87*255.)as u8;
                vertex.col[2]=(r.curve.abs()*r.pace.powi(2)*17.)as u8;
                vertex.col[3]=(255.-humidity[usize::from(v==next)]*59.)as u8;
                vertex
            };
            for j in if branch==0.{0..6}else if branch<0.{0..3}else{3..6}{
                let x=(j as f32/3.-1.)*edge;
                let y=(j as f32/3.-0.6666667)*edge;
                m.four([slab(a,x,s),slab(a,y,s),slab(b,y,next),slab(b,x,next)]);
            }
            let rail=|m:&mut Mesh,l0:f32,y0:f32,l1:f32,y1:f32,material:Material|{
                let va=a.pos(l0,y0);let vb=b.pos(l0,y0);
                let next_a=a.pos(l1,y1);let next_b=b.pos(l1,y1);
                let tangent=(next_a-va).normalize();
                let n=tangent.cross(a.f).normalize();
                let k=(next_b-vb).normalize().cross(b.f).normalize();
                m.four([material.v(va,n,vec2(0.,s),1.),material.v(next_a,n,vec2(1.,s),1.),
                    material.v(next_b,k,vec2(1.,next),1.),material.v(vb,k,vec2(0.,next),1.)]);
            };
            if let Some(f)=fork{
                let high=f.high==branch;
                let lume=if high{0x03eafa}else{0xfeab1a};
                let h=f.divider(s+0.5*t.step).max(0.003);
                let inner=if (s-f.a)<41.||(f.b-s)<41.{if i%5<3{led(lume,3)}else{joint}}else{body};
                rail(m,0.,-1.16,branch*(edge-2.5),-1.16,joint);
                rail(m,0.,0.,branch*0.15*h,0.38*h,inner);
                rail(m,branch*0.15*h,0.38*h,branch*0.134*h,0.79*h,body);
                rail(m,branch*0.134*h,0.79*h,branch*0.176*h,0.91*h,led(lume,4));
                rail(m,branch*0.176*h,0.91*h,-branch*0.26*h,0.877*h,casing);
                rail(m,-branch*0.26*h,0.877*h,-branch*0.29*h,-0.81,body);
                rail(m,-branch*0.29*h,-0.81,0.,-1.16,joint);
            }else{rail(m,-edge+2.5,-1.16,edge-2.5,-1.16,joint);}
            for z in [-1.,1.]{
                if branch*z<0.{continue;}
                let mut at=(edge*z,0.);
                let mut lip=|x:f32,y:f32,skin:Material|{
                    let l=(edge+x)*z;
                    rail(m,at.0,at.1,l,y,skin);at=(l,y);
                };
                let lit=if i%16<13{led(glow,4)}else{joint};
                lip(-0.12,0.37,joint);
                lip(-0.051,0.46,lit);
                lip(0.032,0.79,if i%24<4{flat(paint)}else{casing});
                lip(0.092,0.883,led(if i%24<4{paint}else{0xb5f2ff},2));
                lip(0.57,0.802,body);
                lip(0.89,0.44,casing);
                lip(1.1,-0.089,joint);
                lip(1.01,-0.25,led(if i%32<5{paint}else{glow},4));
                lip(0.73,-0.69,body);
                lip(-2.5,-1.16,joint);
                }
            }
        }
        m.end(ROAD,3100.);
    }
    for i in (0..n).step_by(6){
        let s=i as f32*t.step;
        if surface_cut(t,s){continue}
        let r=t.frame(s);
        let cycle=i/6;
        for side in [1.,-1.]{
            let r=if t.forks.is_empty(){r}else{t.frame_at(s,side)};
            let q=(edge+0.31)*side;
            block(m,r,q,0.44,0.,0.877,0.951,0.42,body);
            block(m,r,q,0.935,0.,0.733,0.045,0.4,white);
            block(m,r,q,-0.23,0.,1.29,0.72,0.642,casing);
            if cycle%3==0 {
                let p=r.pos((edge+0.56)*side,0.77);
                let beam=r.u*1.18+r.r*side*0.194-r.f*0.43;
                m.beam(p,p+beam,0.138,0.166,joint);
                m.beam(p+beam*0.45,p+beam,0.187,0.185,led(if r.curve*side< -0.0019{paint}else{glow},6));
            }
            if cycle%4==0&&!on_ramp(t,s){
                let end=r.pos((edge+1.45)*side,-0.37);
                m.beam(end,r.pos((edge-3.66)*side,-2.8),0.93,0.59,casing);
                block(m,r,(edge-3.93)*side,-2.48,0.,1.7,0.86,1.72,alloy(0x445069));
                block(m,r,(edge-3.94)*side,-2.91,0.,1.54,0.13,1.77,led(glow,4));
            }
        }
        if cycle%4==0&&t.fork_at(s).is_none(){block(m,r,0.,-1.31,0.,edge*1.64,0.406,1.31,body);}
        if cycle%16==0{
            m.end(DETAIL,617.);
        }
    }
    m.end(DETAIL,617.);
    let mut next=0.;
    let mut order=0;
    for i in (0..n).step_by(9){
        let s=i as f32*t.step;
        let r=t.frame(s);
        let before=t.frame(s-20.).f;
        let after=t.frame(s+20.).f;
        let bend=(after-before).dot(r.r);
        if on_ramp(t,s)||s<45.||s>t.len-62.||s<next{continue}
        let outside=if bend>0.0{-1.}else{1.};
        let corner=bend.abs()>0.143;
        let mut billboard=|z:f32,boost:bool|{
            let r=if t.forks.is_empty(){r}else{t.frame_at(s,z)};
            let p=r.pos((edge+1.46)*z,2.32);
            let long=if corner{r.f}else{r.f*z};
            let width=if corner{3.31}else if boost{5.6}else{4.72};
            let h=if corner{0.814}else{1.152};
            let id=if corner{16}else if boost&&t.id>=crate::track::CASCADE{67+(t.id-crate::track::CASCADE)as u8}else if boost&&t.id>=ZEPHYR{55+(t.id-ZEPHYR)as u8}else if boost{39+(t.id-SKYBREAK)as u8}else{[45,4,48,9,49,51,1,7][order%8]};
            m.obb(p,long*(width+0.128),r.u*(h+0.124),r.r*0.26,joint);
            for dx in [-0.81,0.81]{
                block(m,r,z*(edge+1.48),0.682,dx*width,0.264,2.34,0.231,casing);
            }
            m.panel(p-r.r*z*0.279,long*width,r.u*h,video(id));
            m.obb(p+r.u*(h+0.153),long*(width+0.12),r.u*0.031,r.r*0.214,led(if corner{YELLOW}else{glow},4));
            m.end(DETAIL,960.);
        };
        billboard(outside,order%4==0);
        if order%5==0&&!corner{billboard(-outside,false);}
        next=s+if corner{19.7}else{76.};
        order+=1;
    }
}
