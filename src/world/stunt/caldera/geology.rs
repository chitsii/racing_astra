//! Columnar basalt, clinker beds and fractured lava tubes. The inner arch is
//! parameterised in road coordinates so it follows banking and vertical grade.
use super::*;

fn direction(t:&Track)->f32{if t.reverse{-1.}else{1.}}
pub(super) fn scarp(t:&Track,g:&Ground,m:&mut Mesh,rng:&mut Rng){
    let dir=direction(t);
    for (s,len) in [(1258.,69.),(2100.,132.),(4812.,47.),(5972.,86.)]{
        if t.features.jumps.iter().any(|j|t.delta(j.at+j.span*0.5,s*dir).abs()<len*0.5+j.span*0.5+56.){continue}
        cave(t,m,rng,s*dir,len);
    }
    // Each sill rises at a slightly different angle. Narrower columns near
    // road level break up into terrace steps on the outside of the bends.
    for (i,(s,side,len,h)) in [
        (260.,1.,68.,15.),(541.,-1.,87.,16.),(951.,-1.,79.,29.),(1242.,1.,116.,22.),
        (1318.,-1.,93.,26.),(1506.,1.,65.,15.),(1692.,-1.,132.,51.),(2104.,1.,194.,39.),
        (2117.,-1.,203.,24.),(2433.,-1.,80.,10.),(2666.,-1.,129.,23.),(3225.,1.,97.,46.),
        (3320.,1.,64.,31.),(3551.,-1.,77.,20.),(3897.,1.,96.,47.),(4092.,1.,96.,43.),
        (4791.,-1.,94.,24.),(4800.,1.,144.,39.),(5286.,-1.,105.,34.),(5484.,1.,87.,13.),
        (5662.,1.,96.,21.),(5974.,-1.,121.,26.),(6000.,1.,161.,30.),(6636.,1.,136.,11.),
        (6793.,-1.,71.,36.)
    ].into_iter().enumerate(){
        let step=rng.range(1.57,2.42);
        let count=(len/step)as usize;
        let phase=rng.range(-6.,6.);
        for row in 0..3{
            let w=(row+1)as f32/3.;
            let mut level=rng.unit();
            let a=(i as f32*11.68).sin();
            for j in 0..count{
                let u=(j as f32+0.56*(row%2)as f32)/count as f32;
                let s=s*dir+(u-0.5)*len;
                let r=t.frame(s);
                let y=side*dir;
                let k=step*(1.19*row as f32)+rng.range(-0.64,0.64);
                let p=r.pos(y*(t.wall+3.62+k),0.);
                let height=g.height(p.xz());
                if height>p.y+h*1.3{continue}
                level=mix(level,rng.unit(),0.46);
                let gain=(1.-(u*2.-1.).powi(2)).max(0.);
                let arch=h*(0.36+0.34*(phase+u*9.).sin()+0.683*level+0.19*rng.unit());
                let roof=p.y+gain*arch*w.powi(2);
                let top=mix(roof,roof.max(height+0.64),0.49);
                let base=p.y.min(height)-7.;
                if top<height-0.4||top<base+0.74{continue}
                let shift=Vec3::Y+(r.r*y)*(0.079+0.099*a)+r.f*(0.058*(phase+u*3.13).cos());
                let v=lift(p.xz(),p.y);
                let b=v+Vec3::Y*(base-p.y);
                let r=step*rng.range(0.58,0.92);
                let tip=v+shift*(top-p.y);
                column(m,b,tip,r,rng.unit()*0.41+phase,level,rng.chance(0.036)&&top>p.y+5.);
            }
        }
        m.end(LAND,1005.);
    }
}

fn column(m:&mut Mesh,base:Vec3,cap:Vec3,r:f32,angle:f32,tone:f32,hot:bool){
    let rock=mat(0xfeffff,12,11,0,187);
    let crust=mat(0xfff4ff,12,13,0,168);
    let h=(cap-base).length();
    let f=(cap-base)/h;
    let seam=cap-f*h*(0.18+0.421*tone);
    let cut=|i:usize|{
        let a=angle+i as f32*(TAU/6.);
        let (x,z)=a.sin_cos();
        vec3(x,x*0.07+z*0.11,z)*r
    };
    for i in 0..6{
        let (a,b)=(cut(i),cut((i+1)%6));
        let normal=(a+b).normalize();
        let light=0.64+tone*0.32;
        let quads=|m:&mut Mesh,p:Vec3,q:Vec3,w:f32,y:f32,s:f32,t:f32|{
            let at=|p,ao|rock.v(p,normal,Vec2::ZERO,ao);
            m.four([at(p+a*w,s),at(p+b*w,s),at(q+b*y,t),at(q+a*y,t)]);
        };
        quads(m,base,seam,1.29,1.,0.42,light);
        if hot{
            let edge=seam+f*(0.06*r);
            let burn=|p|crust.v(p,normal,vec2(0.,1.),1.);
            m.four([burn(seam+a),burn(seam+b),burn(edge+b*0.989),burn(edge+a*0.989)]);
        }
        quads(m,seam+f*if hot{0.06*r}else{0.},cap-f*0.173,0.989,0.943,light*0.68,light);
        quads(m,cap-f*0.173,cap,0.943,0.762,light,0.96);
    }
    let top=|i|rock.v(cap+cut(i)*0.762,Vec3::Y,Vec2::ZERO,0.968);
    m.four([top(0),top(1),top(2),top(3)]);
    m.four([top(3),top(4),top(5),top(0)]);
}

fn cave(t:&Track,m:&mut Mesh,rng:&mut Rng,location:f32,len:f32){
    let rock=mat(0xffffff,12,13,0,149);
    let rows=(len/1.74)as usize;
    let count=49usize;
    let phase=rng.unit()*TAU;
    let point=|k:usize,j:usize,out:bool|{
        let u=k as f32/rows as f32;
        let a=j as f32/(count-1)as f32*TAU*0.5;
        let s=(u-0.5)*len+location;
        let end=1.-smooth(0.,0.18,u.min(1.-u));
        let dent=noise(vec2(a*3.17,s*0.18));
        let fault=fbm(vec2(s*0.061,a*2.71+phase));
        let gap=(s*0.133+phase+fault*1.8+a*0.67).sin().abs();
        let activity=(1.-smooth(0.017,0.167,gap))*smooth(0.22,0.58,fault);
        let r=t.frame(s+end*(3.6*fault+1.01*dent+2.08*a.sin()));
        let (x,y)=if out{
            let w=18.+(9.+6.*phase.sin())*smooth(0.1,0.93,fault);
            (t.wall+10.+w*0.45+5.*dent,17.+w*1.19+7.*dent-end*7.)
        }else{
            (t.wall+2.83+2.1*dent+3.*fault,10.1+4.3*fault+3.1*dent)
        };
        let lane=x*a.cos();
        let h=y*a.sin()-(1.-smooth(0.016,0.14,a.sin()))*19.;
        let p=r.pos(lane,h);
        (p,activity*(0.27+0.86*dent))
    };
    let shell=|m:&mut Mesh,q:[(Vec3,f32);4]|{
        let [a,b,c,d]=q.map(|s|s.0);
        let n0=(a-c).cross(b-d).normalize_or_zero();
        m.four(q.map(|(p,k)|rock.v(p,n0,vec2(0.,k),0.726)));
    };
    for out in [false,true]{
        let mut grid=vec![];
        for i in 0..=rows{
            for j in 0..count{grid.push(point(i,j,out));}
        }
        for i in 0..rows{
            for j in 0..count-1{
                let idx=i*count+j;
                shell(m,[grid[idx],grid[idx+1],grid[idx+count+1],grid[idx+count]]);
            }
        }
    }
    // Wedge-shaped shoulders join the tube to the surrounding ridge.
    // Expose a different shape of fractured basalt on both portals.
    for k in [0,rows]{
        let r=t.frame(location+if k==0{-len*0.5}else{len*0.5});
        let outward=r.f*if k==0{-1.}else{1.};
        let rim=|j:usize,i:usize|{
            let (a,x)=point(k,j,false);let (b,y)=point(k,j,true);
            let u=i as f32/13.;
            let q=vec2(j as f32*0.234,i as f32*0.301)+phase;
            let vein=fbm(q);
            let p=a.lerp(b,u)+outward*(u*(1.-u)*4.*(6.+7.*vein+1.66*noise(q*4.91)));
            (p,mix(x,y,u).max(smooth(0.69,0.9,vein)))
        };
        for j in 0..count-1{
            for i in 0..13{
                shell(m,[rim(j,i),rim(j+1,i),rim(j+1,i+1),rim(j,i+1)]);
            }
            if j>7&&j<count-8{
                let p=point(k,j,false).0;
                let base=p+outward*1.2+r.u*2.;
                let tip=p+outward*0.042-r.u*rng.range(0.016,2.31);
                m.frustum(base,tip,rng.range(0.36,1.61),0.06,mat(0xffffff,12,11,1,170),6);
            }
        }
        for side in [-1.,1.]{
            for _ in 0..18{
                let x=side*(t.wall+6.97+rng.range(0.,28.));
                let p=r.pos(x,0.)+outward*rng.range(-7.,16.);
                let q=lift(p.xz(),r.p.y);
                let h=rng.range(16.,44.)-(x.abs()-15.)*0.366;
                column(m,q-Vec3::Y*42.,q+r.u*h+outward*3.5+r.r*side*2.,rng.range(2.1,5.77),rng.unit(),rng.unit(),true);
            }
        }
    }
    m.end(LAND,1930.);
    for i in 0..=rows{
        let s=location-len*0.5+len*i as f32/rows as f32;
        let a=t.frame(s);
        for side in [-1.,1.]{
            let x=(t.wall+0.364)*side;
            if i%4==0{
                block(m,a,x,1.81,0.,0.35,4.21,0.354,alloy(GRAPHITE));
                block(m,a,x,2.914,0.,0.39,1.63,0.41,led(CYAN,5));
            }
            if i<rows{
                let b=t.frame(s+len/rows as f32);
                let x=(t.wall-0.029)*side;
                m.quad([a.pos(x,0.856),a.pos(x,0.919),b.pos(x,0.919),b.pos(x,0.856)],led(CYAN,6));
            }
        }
    }
    m.end(ROAD,659.);
}
