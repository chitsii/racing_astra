//! Diverging roads share timing gates but do not share geometry. The sign of
//! the lateral offset picks the pavement once the splitter is reached. This
//! keeps checkpoints, the replay stream and rollback on one lap coordinate.
use super::*;
use super::stunt::Pad;

pub const CASCADE:usize=12;
pub const TYPHOON:usize=13;
pub(super) const HARBOR:&[[i32;3]]=&[
    [0,23,0],[236,23,0],[453,23,0],[831,23,0],[1167,23,0],[1299,26,-17],
    [1418,39,-151],[1590,53,-214],[1754,49,-104],[1826,37,23],[1991,28,144],
    [2040,26,353],[2040,26,649],[2040,26,1066],[2040,27,1476],[2040,32,1688],
    [1999,41,1848],[1854,44,1924],[1636,41,1924],[1281,31,1924],
    [945,23,1924],[710,18,1924],[539,18,1873],[438,17,1726],[476,16,1596],
    [602,17,1479],[602,18,1322],[459,19,1195],[272,19,1180],[64,19,1180],[-299,21,1180],
    [-511,23,1180],[-672,26,1272],[-716,29,1552],[-826,31,1720],[-1010,29,1767],
    [-1142,25,1611],[-1142,23,1384],[-1142,23,991],[-1142,23,646],[-1142,23,361],
    [-1112,25,173],[-981,24,21],[-794,23,0],[-540,23,0],[-235,23,0],
];
pub(super) const BASIN:&[[i32;3]]=&[
    [0,48,0],[191,48,0],[648,48,0],[1160,48,0],[1360,45,0],
    [1515,33,57],[1618,26,203],[1680,32,364],[1680,51,658],[1680,64,1025],
    [1680,89,1412],[1680,91,1580],[1651,96,1705],[1460,101,1776],[1350,103,1910],
    [1173,103,1910],[940,103,1910],[715,103,1910],
    [534,88,1886],[401,58,1797],[406,34,1607],[494,36,1506],
    [434,32,1370],[296,40,1337],[167,47,1439],[67,58,1681],[-68,72,1753],
    [-203,102,1725],[-332,106,1883],[-504,93,1906],[-738,78,1836],
    [-994,72,1771],[-1060,74,1595],[-1060,75,1300],[-1060,75,843],
    [-1060,74,476],[-1060,64,305],[-913,51,244],[-842,48,128],
    [-830,48,0],[-645,48,0],[-384,48,0],[-191,48,0],
];

#[derive(Clone)]
pub struct Fork {
    pub a:f32, pub b:f32, pub high:f32,
    pub distance:[f32;2],
    legs:[Vec<Sample>;2],
}
#[derive(Clone, Copy)]
struct Sample{road:Road, metric:f32}
impl Fork{
    pub fn lanes(&self)->[f32;2]{[-self.high,self.high]}
    pub fn len(&self)->f32{self.b-self.a}
    pub fn divider(&self,s:f32)->f32{
        let v=((s-self.a).min(self.b-s)/23.).clamp(0.,1.);
        v*v*(3.-2.*v)
    }
    fn sample(&self,s:f32,lane:f32)->Sample{
        let leg=&self.legs[usize::from(lane>=0.)];
        let t=((s-self.a)/self.len()).clamp(0.,1.)*(leg.len()-1) as f32;
        let i=(t as usize).min(leg.len()-2);
        let (a,b,v)=(leg[i],leg[i+1],t-i as f32);
        let (l,h)=(a.road,b.road);
        let f=l.f.lerp(h.f,v).normalize();
        let u=l.r.lerp(h.r,v).cross(f).normalize();
        let road=Road{p:l.p.lerp(h.p,v),f,r:f.cross(u),u,curve:l.curve+(h.curve-l.curve)*v,
            line:l.line+(h.line-l.line)*v,pace:l.pace+(h.pace-l.pace)*v};
        Sample{road,metric:a.metric+(b.metric-a.metric)*v}
    }
}
impl Track{
    pub fn district(&self,id:usize)->Option<&Fork>{
        let index=if self.reverse{self.forks.len().checked_sub(id+1)?}else{id};
        self.forks.get(index)
    }
    pub fn covered(&self,s:f32,lane:f32)->bool{
        if self.id==CASCADE{
            if let Some(f)=self.district(0){
                return lane*f.high<0.&&self.delta(s,(f.a+f.b)*0.5).abs()<144.;
            }
        }
        self.tunnel(s)
    }
    pub fn fork_at(&self,s:f32)->Option<&Fork>{
        if self.forks.is_empty(){return None;}
        let d=s.rem_euclid(self.len);
        self.forks.iter().find(|v|v.a<=d&&d<v.b)
    }
    /// Signed metres to the next splitter, negative inside.
    pub fn fork_cue(&self,s:f32,range:f32)->Option<(&Fork,f32)>{
        if self.forks.is_empty(){return None;}
        self.forks.iter().find_map(|v|{
            let d=self.delta(v.a,s);
            (d> -v.len()&&d<range).then_some((v,d))
        })
    }
    pub fn divider(&self,s:f32)->f32{
        self.fork_at(s).map_or(0.,|v|v.divider(s.rem_euclid(self.len)))
    }
    pub fn apart(&self,a:f32,l:f32,b:f32,r:f32)->bool{
        !self.forks.is_empty()&&l*r<0.&&self.divider(a)>0.39&&self.divider(b)>0.39
    }
    pub(crate) fn branch_scale(&self,s:f32,lane:f32)->f32{
        self.fork_at(s).map_or(1.,|b|b.sample(s.rem_euclid(self.len),lane).metric)
    }
    #[inline] pub fn road(&self,s:f32,lane:f32)->Road{
        if let Some(v)=self.fork_at(s){v.sample(s.rem_euclid(self.len),lane).road}else{self.at(s)}
    }
    pub fn frame_at(&self,s:f32,lane:f32)->Road{
        if let Some(v)=self.fork_at(s){
            let s=s.rem_euclid(self.len);
            let base=v.sample(s,lane).road;
            if self.id==MERIDIAN{meridian::twist(self,v,s,lane,base)}else{base}
        }else{self.frame(s)}
    }
    /// Project a short physical motion onto the current branch. On leaving
    /// the divider the sign is free to change again. Use true horizontal arc
    /// length, so that detouring costs time even across a straight sector.
    pub fn project_from(&self,world:Vec2,near:f32,lane:f32)->(f32,f32){
        let Some(split)=self.fork_at(near)else{return self.project(world,near)};
        let centre=near-near.rem_euclid(self.len);
        let mut s=near;
        for _ in 0..3 {
            let Sample{road:b,metric}=if s-centre<split.a||s-centre>=split.b{
                Sample{road:self.at(s),metric:1.}
            }else{split.sample(s-centre,lane)};
            let off=world-b.p.xz();
            let side=b.dir().perp();
            let d=off.dot(side)/b.r.xz().dot(side);
            let den=metric*(1.-d*b.curve).clamp(0.56,1.47);
            s+=(off-b.r.xz()*d).dot(b.dir())/den;
        }
        let r=self.road(s,lane);let side=r.dir().perp();
        let mut d=(world-r.p.xz()).dot(side)/r.r.xz().dot(side);
        if s-centre>=split.a&&s-centre<split.b {
            d=if lane>=0.{d.max(0.0001)}else{d.min(-0.0001)};
        }
        (s,d)
    }
    pub(super) fn build_branches(&mut self){
        // (east, south, span, side × horizontal throw, rise above valley).
        let list:&[[f32;5]]=match self.id{
            MERIDIAN=>&[[775.,0.,1080.,113.,79.],[1232.,1760.,1136.,-128.,81.]],
            TYPHOON=>&[[2040.,1027.,1016.,-101.,67.],[-1142.,951.,966.,-92.,59.]],
            CASCADE=>&[[724.,0.,948.,-79.,48.],[1680.,989.,928.,76.,43.],[-1060.,990.,971.,-87.,57.]],
            _=>&[],
        };
        for &[x,z,len,offset,rise] in list{
            let mid=self.nearest(vec2(x,z));
            let high=offset.signum()*if self.reverse{-1.}else{1.};
            let n=(len/self.step/2.).round()as usize*2;
            let at=|i:i32|mid+self.step*(i-n as i32/2)as f32;
            let (a,b)=(at(0),at(n as i32));
            let mut distance=[0.;2];
            let legs=std::array::from_fn(|idx|{
                let sign=if idx==0{-1.}else{1.};
                let outer=sign==high;
                let (dx,dy)=if outer{(offset.abs(),rise)}else{(12.,-9.7)};
                let position=|i:i32|{
                    let t=(i as f32/n as f32).clamp(0.,1.);
                    let q=t*std::f32::consts::PI;
                    let radial=1.031*q.sin().powi(2)-0.031*(3.*q).sin().powi(2);
                    let base=self.at(at(i));
                    let tangent=self.at(at(i+24)).p-self.at(at(i-24)).p;
                    let side=tangent.cross(Vec3::Y).normalize();
                    base.p+(side*(dx*sign)+Vec3::Y*dy)*radial
                };
                let mut leg=Vec::with_capacity(n+1);
                let mut prev=position(0);
                for k in 0..=n{
                    let i=k as i32;let s=at(i);
                    let base=self.at(s);
                    let p=position(i);
                    distance[idx]+=p.distance(prev);
                    prev=p;
                    let behind=position(i-5);let ahead=position(i+5);
                    let derivative=(ahead-behind)/ (self.step*10.);
                    let metric=derivative.xz().length();
                    let d=derivative.normalize();
                    let curvature=(p-position(i-18)).xz().angle_to((position(i+18)-p).xz())/(self.step*18.*metric);
                    let blend=(((s-a).min(b-s))/18.).clamp(0.,1.);
                    let f=base.f.lerp(d,blend).normalize();
                    let bank=(-(curvature*121.).clamp(-0.224,0.224)-base.r.y)*blend+base.r.y;
                    let r0=f.cross(Vec3::Y).normalize();
                    let r=(r0+r0.cross(f)*bank).normalize();
                    let u=r.cross(f);
                    let line=self.wall*0.44*sign+(curvature*343.).clamp(-1.9,1.9);
                    let lat=if outer{17.75}else{13.35};
                    let pace=((lat-bank*curvature.signum()*9.81)/curvature.abs().max(0.001)).sqrt().clamp(19.,119.);
                    let road=Road{p,f,r,u,curve:curvature,line,pace};
                    leg.push(Sample{road,metric});
                }
                let mut cap=self.at(b).pace;
                for v in leg.iter_mut().rev(){
                    cap=(cap*cap+2.*(10.16+v.road.f.y*9.8)*self.step*v.metric).sqrt().min(v.road.pace);
                    v.road.pace=cap;
                }
                leg
            });
            for frac in [0.092,0.362,0.706]{
                self.features.pads.push(Pad{at:a+(b-a)*frac,lane:high*self.wall*0.445,half:3.62,long:23.});
            }
            if self.id==MERIDIAN{
                self.features.zones.push(stunt::Zone{a:a+33.,b:b-33.,kind:stunt::ZoneType::Magnetic});
            }
            self.forks.push(Fork{a,b,high,legs,distance});
        }
        self.features.zones.sort_by(|a,b|a.a.total_cmp(&b.a));
        self.forks.sort_by(|a,b|a.a.total_cmp(&b.a));
        self.features.pads.sort_by(|a,b|a.at.total_cmp(&b.at));
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::car::{Car,Assist,DT,CAR_COUNT};
    #[test]
    fn fork_projection(){
        for id in CASCADE..TRACK_COUNT{
            let a=Track::new(id,false);let b=Track::new(id,true);
            for (i,f) in a.forks.iter().enumerate(){
                println!("fork {id} {i} {:0.1}..{:0.1}m high {} roads {:?}",f.a,f.b,f.high,f.distance);
                assert!(f.a>80.&&f.b<a.len-80.);
                for s in (0..=(f.len()*2.)as usize).map(|k|f.a+k as f32*0.5){
                    assert!(a.jump(s).is_none());
                    for l in f.lanes(){
                        let lane=l*9.18;
                        let p=a.road(s,lane);
                        let m=p.pos(lane,0.);
                        let back=b.frame_at(b.len-s,-lane);
                        let vehicle=a.frame_at(s,lane);
                        assert!(vehicle.u.dot(back.u)>0.994&&vehicle.r.dot(back.r)< -0.994);
                        assert!(back.pos(-lane,0.).distance(vehicle.pos(lane,0.))<0.87,"{id} at {s}m {:?} vs {:?}",back.p,p.p);
                        let (at,d)=a.project_from(m.xz(),(s-1.77).max(f.a),lane);
                        assert!((s-at).abs()<0.018&&(lane-d).abs()<0.018,"{id} {s} vs {at} lane {lane} vs {d}");
                        assert!(p.u.y>0.942&&p.curve.abs()<0.0147);
                    }
                }
            }
        }
    }
    #[test]#[ignore]
    fn route_report(){
        for id in CASCADE..TRACK_COUNT{for rev in [false,true]{
            let t=Track::new(id,rev);
            for rain in [0.,1.]{for model in 0..CAR_COUNT{
                let mut c=Car::new(model,0);c.set_pose(&t,0.,0.,0.);
                let mut info=String::new();
                let mut stamp=0.;
                for i in 0..28000{
                    let was=c.s;
                    let hits=c.hits;
                    let input=c.driver(&t,&[],0,0.968,rain,i as f32*DT);
                    c.tick(&t,input,Assist::default(),rain);
                    if c.hits!=hits{info+=&format!(" HIT {:0.0}m l{:0.1} v{:0.0} target{:0.0}",c.s,c.lane,c.speed(),c.safe(&t,rain));}
                    for f in &t.forks{
                        if was<f.a&&c.s>=f.a{
                            stamp=i as f32*DT; info+=&format!(" |{}{} @ {:0.0} l{:0.1}",if c.lane*f.high>0.{"H"}else{"L"},if c.lane<0.{"<"}else{">"},c.speed(),c.lane);
                        }
                        if was<f.b&&c.s>=f.b{info+=&format!(" {:0.2}s v{:0.0}",i as f32*DT-stamp,c.speed());}
                    }
                    if c.s>=t.len{println!("runs {id} {rev} w{rain} #{model} {:0.2}s {info}",i as f32*DT);break}
                }
            }}
            for (i,f) in t.forks.iter().enumerate(){for v in [52.,79.,99.]{
                for sign in f.lanes(){
                    let mut c=Car::new(2,2);c.set_pose(&t,f.a-26.,sign*5.5,v);c.energy=0.36;
                    let mut choice=false;
                    for k in 0..5600{
                        let input=c.driver(&t,&[],0,0.976,0.,3.+k as f32*DT);
                        if c.s<f.a+0.55{choice=c.lane*sign>0.}
                        c.tick(&t,input,Assist::default(),0.);
                        if c.s>=f.b+55.{
                            println!("split {id} {rev} {i} v{v} {} {:0.2}s energy {:0.2} exit {:0.0} hits {} pads {} intent {choice}",if sign==f.high{"H"}else{"L"},k as f32*DT,c.energy,c.speed(),c.hits,c.arc.pads);
                            break
                        }
                    }
                }
            }}
        }}
    }
}
impl Track{
    pub(crate) fn preview_lane(&self,s:f32,reference:f32)->f32{
        for fork in &self.forks{
            let before=self.delta(fork.a,s);
            let after= -before-fork.len();
            if before>76.||after>71.{continue}
            if before<=0.&&after<=0.{return self.road(s,fork.high).line}
            let at=if before>0.{fork.a+0.015}else{fork.b-0.015};
            let w=(1.-before.max(after)/76.).clamp(0.,1.);
            return reference+(self.road(at,fork.high).line-reference)*w*w*(3.-2.*w)
        }
        reference
    }
}
