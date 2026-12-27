use super::*;
use super::land::Ground;
use crate::track::lift;

pub(super) fn build(t:&Track,g:&Ground,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    let center=(t.lo+t.hi)*0.5;
    let travel=if t.reverse{-1.}else{1.};
    // A weathered sandstone bridge at the exit of the back straight.
    arch(t,t.len*0.828*travel,m);
    // Flat-topped mesas, deeply fluted fins and pinnacles in pairs on the horizon.
    let mut used:Vec<(Vec2,f32)>=Vec::new();
    for _ in 0..295{
        let a=rng.range(0.,TAU);
        let pos=center+vec2(a.cos(),a.sin())*vec2(1.47,1.)*rng.range(95.,645.);
        let r=rng.range(47.,146.);
        let d=g.distance(pos);
        if d<r*1.41+32.||used.iter().any(|(p,w)|p.distance(pos)<(r+w)*1.01){continue;}
        let h=rng.range(0.83,2.26)*r+22.;
        let o=lift(pos,g.height(pos).min(81.)-33.);
        butte(m,o,vec3(r,h,r*rng.range(0.57,0.99)),rng);
        used.push((pos,r));
        if rng.chance(0.6){
            let p=pos+vec2(1.,rng.range(-0.87,0.87))*r;
            if g.distance(p)>r*0.68+30.{
                butte(m,lift(p,g.height(p).min(67.)-28.),vec3(r*0.44,h*0.78,r*0.48),rng);
            }
        }
    }
    for i in 0..(t.len/50.)as i32{
        for _ in 0..13{
            let s=i as f32*50.+rng.range(0.,50.);
            if t.bridge(s)||t.delta(s,0.).abs()<141.{continue}
            let d=rng.pick(&[-1.,1.])*rng.range(t.wall+4.,t.wall+46.);
            let p=t.at(s).pos(d,0.).xz();
            if g.distance(p)<t.wall+4.||noise(p*0.061)<0.34{continue}
            let y=g.height(p);
            if (g.height(p+Vec2::X*2.)-y).abs()>1.62{continue}
            let h=rng.range(0.9,5.91);
            cactus(m,lift(p,y-0.49),h,rng);
        }
        m.end(DETAIL,275.);
    }
    for &(s,d,h,palette) in &[
        (0.177,-44.,79.,0),(0.183,69.,62.,2),(0.183,-152.,108.,3),(0.162,264.,113.,1),
        (0.367,50.,117.,1),(0.382,116.,98.,0),(0.49,-258.,186.,2),
        (0.77,30.,123.,3),(0.73,154.,96.,1),(0.801,-136.,127.,0),(0.812,-40.,88.,2),
        (0.005,-235.,179.,1),(0.01,-81.,179.,0),
    ]{
        let r=t.at(t.len*s*travel);
        let mut p=r.pos(d*travel,0.);
        p.y=(g.height(p.xz())+58.).max(r.p.y+h);
        if used.iter().any(|(q,w)|q.distance(p.xz())<w*0.86){p.y+=78.;}
        balloon(m,p,rng.range(0.68,1.29),palette);
        m.end_at(DETAIL,0.,2380.,(FX_ID+motion.len())as u32);
        motion.push(Motion::Balloon(rng.range(0.,TAU)));
    }
}
fn stone()->Material{mat(0xffffff,12,7,0,183)}
fn butte(m:&mut Mesh,base:Vec3,size:Vec3,rng:&mut Rng){
    // Terrace aprons, eroded benches, a vertical cliff and a hard cap rock.
    let shape=[(-0.28,1.17),(0.,1.21),(0.11,1.08),(0.253,0.86),(0.276,0.82),(0.285,0.738),
        (0.322,0.711),(0.34,0.746),(0.41,0.706),(0.52,0.592),(0.535,0.547),(0.553,0.588),
        (0.563,0.599),(0.71,0.532),(0.769,0.515),(0.776,0.502),(0.793,0.51),
        (0.85,0.485),(0.873,0.473),(0.882,0.452),(0.901,0.469),(0.929,0.463),
        (0.937,0.441),(0.943,0.477),(0.963,0.482),(0.981,0.47),(0.989,0.436),
        (1.,0.362),(1.007,0.18),(1.,0.)];
    let seed=rng.range(0.,812.);
    let slope=rng.range(-0.07,0.06);
    const STEPS:usize=93;
    let at=|i:usize,j:usize|{
        let a=(i%STEPS)as f32/STEPS as f32*TAU;
        let dir=vec2(a.cos(),a.sin());
        let (v,r)=shape[j];
        let w=dir*2.83+seed;
        let wall=(noise(w*2.45)-0.5)*0.211+(noise(w*6.95)-0.5)*0.092+(noise(w*16.38)-0.5)*0.049;
        let irregular=(noise(w*0.63)-0.5)*0.73+wall+(noise(w*3.8+v*0.92)-0.5)*0.076;
        let extent=r*(1.+irregular)*(1.22-dir.x.abs().max(dir.y.abs())*0.19);
        let y=v+extent*(slope*dir.x+(noise(w*1.7)-0.5)*0.046)+0.017*(noise(w*4.6+v*0.5)-0.5)*r;
        base+vec3(dir.x*extent,y,dir.y*extent)*size
    };
    let start=m.verts.len()as u32;
    for j in 0..shape.len(){
        for i in 0..STEPS{
            let pos=at(i,j);
            let dx=at(i+1,j)-at(i+STEPS-1,j);
            let dy=at(i,(j+1).min(shape.len()-1))-at(i,j.saturating_sub(1));
            let n=dy.cross(dx).try_normalize().unwrap_or(Vec3::Y);
            let shade=0.8+n.y*0.17+0.07*hash(i as i32,j as i32);
            m.vertex(stone().v(pos,n,Vec2::ZERO,shade));
        }
    }
    for j in 1..shape.len(){for i in 0..STEPS{
        let k=start+((j-1)*STEPS+i)as u32;
        let next=start+((j-1)*STEPS+(i+1)%STEPS)as u32;
        let n=STEPS as u32;
        m.inds.extend([k,k+n,next,next,k+n,next+n]);
    }}
    m.end(LAND,2130.);
}
fn arch(t:&Track,s:f32,m:&mut Mesh){
    let r=t.at(s);
    let right=r.r.with_y(0.).normalize();
    let f=r.f.with_y(0.).normalize();let up=Vec3::Y;
    let at=|i:f32,j:f32|{
        let a=(i/96.*3.8416)-0.35;
        let b=j/28.*TAU;
        let radial=right*a.cos()+up*a.sin();
        let thick=1.26-0.62*a.sin()+0.163*(a*5.).sin()+0.067*(a*13.).cos();
        let center=r.p+right*(a.cos()*31.5)+up*(a.sin()*31.7-2.)+f*((a*3.4).cos()*4.81);
        let rough=fbm(vec2(a*3.7+b.sin(),b.cos()*2.4+87.))-0.52;
        let sz=(thick+0.7*rough).max(0.31);
        center+radial*(sz*9.12*b.cos())+f*(sz*11.21*b.sin())
    };
    let start=m.verts.len()as u32;
    for i in 0..97{
        for j in 0..28{
            let u=i as f32;let v=j as f32;
            let p=at(u,v);
            let x=at(u+0.36,v)-at(u-0.36,v);
            let y=at(u,v+0.59)-at(u,v-0.59);
            let n=x.cross(y).normalize_or_zero();
            m.vertex(stone().v(p,n,Vec2::ZERO,0.86+n.y*0.13));
        }
    }
    for i in 0..96{for j in 0..28{
        let a=start+i*28+j;
        let b=start+i*28+(j+1)%28;
        m.inds.extend([a,a+28,b,b,a+28,b+28]);
    }}
    m.end(DETAIL,1730.);
}
fn cactus(m:&mut Mesh,p:Vec3,h:f32,rng:&mut Rng){
    let a=rng.range(0.,TAU);
    let y=Vec3::Y;
    let sk=flat(rng.pick(&[0x5c753a,0x537551,0x3a6531,0x618053]));
    let w=0.029*h;
    let cap=|m:&mut Mesh,p:Vec3,w:f32|{
        m.frustum(p,p+y*w*0.67,w,w*0.74,sk,7);
        m.frustum(p+y*w*0.67,p+y*w,w*0.74,w*0.08,sk,7);
    };
    m.frustum(p,p+y*h,w*1.22,w,sk,8);
    cap(m,p+y*h,w);
    if h<2.3{return}
    for k in 0..rng.pick(&[1,2,2,3]){
        let d=a+k as f32*2.681;
        let x=vec3(d.cos(),0.,d.sin());
        let root=p+y*(h*rng.range(0.34,0.596));
        let elbow=root+x*h*rng.range(0.104,0.152);
        let wrist=elbow+x*w*1.62+y*w*1.62;
        let tip=wrist+y*h*rng.range(0.093,0.333);
        for (a,b) in [(root,elbow),(elbow,wrist),(wrist,tip)]{m.cylinder(a,b,w*0.81,sk,6)}
        cap(m,tip,w*0.81);
    }
}
fn balloon(m:&mut Mesh,at:Vec3,scale:f32,k:usize){
    let cols=[[0xed2b19,0xf88e1e,0xffdb44,0xb8121d],[0x227398,0x2fbfbd,0xfcf6be,0xf53022],
              [0x152444,0xf4f0d9,0x2a5da5,0xff6b1b],[0xe53750,0x9e214e,0x542350,0xff813f]][k];
    let outline=[(-0.14,0.18),(0.17,0.25),(0.38,0.4),(0.62,0.62),(0.91,0.86),(1.14,0.96),(1.4,1.),
        (1.67,0.96),(1.94,0.835),(2.11,0.67),(2.21,0.481),(2.27,0.26),(2.3,0.0)];
    let extent=scale*11.;
    let project=|u:usize,j:usize|{
        let a=u as f32/72.*TAU;
        let (y,r)=outline[j];
        let r=r*if u%3==0{0.978}else{1.007};
        at+extent*vec3(a.cos()*r,y,a.sin()*r)
    };
    for i in 0..72{
        let idx=i/3;
        for j in 0..outline.len()-1{
            let color=if j==0{0x301f28}
                else if j==3||j==8{cols[3]}
                else if j==5||j==6{cols[(idx/2+j)%2+1]}
                else{cols[(idx+k)%3]};
            let p=[project(i,j),project(i,j+1),project(i+1,j+1),project(i+1,j)];
            let mt=mat(color,40,0,0,191);
            m.quad(p,mt);
        }
    }
    let y=Vec3::Y;
    let basket=at-y*4.9*scale;
    m.cube(basket,vec3(2.22,1.84,2.22)*scale,flat(0x945427));
    m.cube(basket+y*0.76*scale,vec3(2.31,0.21,2.31)*scale,flat(0x533820));
    m.frustum(basket+y*1.43*scale,basket+y*3.91*scale,0.31,0.076,glow(0xff8524,15),7);
    for j in 0..8{
        let d=vec3((j as f32*TAU/8.).cos(),0.,(j as f32*TAU/8.).sin());
        m.cylinder(basket+d*scale,project(j*9,0),0.052,flat(0x393235),5);
    }
}
