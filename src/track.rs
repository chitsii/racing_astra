//! The road is a C2 closed spline, resampled at uniform horizontal arc length.
//! Physics, geometry, timing and the pace notes use the same coordinate system.
use glam::{vec2,vec3,Vec2,Vec3,Vec3Swizzles};

mod corners;
pub mod routes;
mod meridian;
pub use meridian::MERIDIAN;
pub mod stunt;
pub use routes::{CASCADE,TYPHOON};
pub use stunt::{SKYBREAK,WILDFIRE,INVERSION,ZEPHYR,CALDERA,QUASAR};
pub const ROAD_COUNT:usize=6;
pub const TRACK_COUNT:usize=15;
// Bind indexed tuning data to the same count as the playable track list.
pub const fn per_course<T>(values:[T;TRACK_COUNT])->[T;TRACK_COUNT]{values}
pub const COURSES: [&str;TRACK_COUNT]=["Azzurra","Kirisame","Port Lumia","Red Mesa","Nordlys","Mirai","Skybreak","Wildfire","Inversion","Zephyr","Caldera","Quasar","Cascade","Typhoon","Meridian"];
pub const LOCATIONS: [&str;TRACK_COUNT]=["アズーラ海岸","霧雨峠","ルミア港","レッドメサ峡谷","ノールリス雪原","みらい環状線","スカイブレイク空中回廊","ワイルドファイア荒野","インバージョン重力環","ゼファー浮遊群島","カルデラ火山帯","クエーサー軌道都市","カスケード渓谷","タイフーン海洋基地","メリディアン天空都市"];
pub const SECTORS: [[&str;3];TRACK_COUNT]=[
    ["Azure Strait","Belvedere","Lighthouse Point"],
    ["Torii Pass","Cedar Ridge","The Descent"],
    ["Grand Avenue","Docklands","North Viaduct"],
    ["Raven Canyon","Monument Bend","Sunset Arch"],
    ["Glacier View","Polar Summit","Birch Valley"],
    ["Central Loop","East Terminal","Bayshore Route"],
    ["Launch Pier","Stratos Ridge","Cloud Gate"],
    ["Rattle Road","Flash Flood","Black Rock"],
    ["Magnetic Rise","Zero Axis","Orbital Arc"],
    ["The Aerie","Wind Harps","Sunken Palace"],
    ["Cinder Cone","Ashen Summit","Lava Fields"],
    ["Launch Grid","Photon Ring","Periapsis"],
    ["Twin Falls","Rio Verde","Cathedral Gorge"],
    ["Shipbreaker","Storm Surge","Reactor Row"],
    ["Crown Spire","Zenith","Terminal Dive"],
];
// (east, altitude, south), metres. First and last handles form the start straight.
const COAST:&[[i32;3]]=&[
    [0,16,0],[210,16,0],[420,16,0],[605,13,16],[735,9,92],
    [790,10,208],[743,15,297],[640,20,314],[566,28,415],
    [547,33,566],[468,35,636],[340,31,620],[258,32,528],
    [194,34,467],[80,37,482],[-57,40,583],[-198,32,648],
    [-345,23,604],[-456,19,471],[-452,12,390],[-330,10,339],
    [-242,9,305],[-200,9,255],[-267,10,186],[-392,12,148],
    [-414,13,59],[-347,16,0],[-210,16,0],
];
const RIDGE:&[[i32;3]]=&[
    [0,32,0],[172,32,0],[372,36,0],[515,47,-68],[657,62,-129],
    [770,71,-61],[773,78,37],[624,91,114],[467,103,120],
    [385,106,191],[442,107,259],[600,101,235],[714,97,220],
    [841,85,327],[842,82,468],[764,86,539],[561,105,505],
    [446,118,453],[292,127,489],[181,133,632],[103,137,711],
    [-14,134,689],[-85,126,569],[-158,119,543],[-273,111,618],
    [-377,104,639],[-489,88,548],[-533,75,359],[-434,69,287],
    [-305,62,329],[-173,51,422],[-81,50,394],[-103,44,304],
    [-282,39,241],[-452,33,196],[-500,31,79],[-436,32,0],[-190,32,0],
];
const HARBOR:&[[i32;3]]=&[
    [0,11,0],[220,11,0],[514,11,0],[687,11,0],[812,13,25],
    [856,14,147],[931,19,221],[1107,24,235],[1180,24,335],
    [1121,22,465],[988,19,480],[815,14,480],[737,11,501],
    [733,11,607],[732,11,731],[678,11,785],[542,11,780],
    [247,11,780],[85,13,746],[38,14,636],[132,13,550],
    [292,11,541],[408,11,534],[469,11,469],[440,11,390],
    [340,11,360],[197,11,360],[25,13,409],[-124,19,495],
    [-307,25,522],[-473,27,471],[-553,22,349],[-537,18,211],
    [-458,15,61],[-355,11,0],[-214,11,0],
];

const MESA:&[[i32;3]]=&[
    [0,72,0],[166,72,0],[327,66,-22],[465,52,-94],[606,40,-69],
    [708,31,58],[715,27,191],[610,24,288],[506,24,310],[439,28,229],
    [366,36,155],[221,45,176],[197,52,297],[244,61,387],[158,73,490],
    [26,78,469],[-76,79,384],[-225,75,321],[-344,62,208],
    [-376,58,64],[-297,66,-18],[-166,72,0],
];
const ARCTIC:&[[i32;3]]=&[
    [0,53,0],[191,53,0],[404,64,26],[588,79,8],[690,83,-75],
    [681,91,-166],[573,101,-180],[442,117,-111],[315,126,-145],
    [305,130,-231],[405,142,-289],[616,145,-303],[720,143,-404],
    [753,151,-550],[681,168,-664],[547,184,-766],[402,194,-779],
    [328,192,-709],[329,182,-580],[223,179,-523],[131,166,-643],
    [90,156,-803],[-35,144,-873],[-199,130,-809],[-257,124,-663],
    [-372,117,-550],[-521,106,-536],[-586,93,-426],[-520,90,-327],
    [-388,87,-358],[-276,80,-490],[-167,74,-480],[-147,69,-381],
    [-244,63,-305],[-402,58,-204],[-455,48,-74],[-365,49,0],[-191,53,0],
];
const EXPRESS:&[[i32;3]]=&[
    [0,28,0],[300,28,0],[622,28,0],[928,28,0],[1135,26,42],
    [1223,19,175],[1216,23,347],[1166,35,545],[1215,44,735],
    [1108,45,853],[917,41,870],[766,37,790],[713,32,602],[561,26,482],
    [406,24,524],[343,21,704],[217,20,787],[-52,21,793],
    [-322,26,793],[-545,32,770],[-648,39,664],[-650,43,501],
    [-496,46,386],[-233,41,384],[51,30,404],[253,22,379],
    [298,20,290],[248,24,208],[91,29,202],[-133,35,253],
    [-361,40,241],[-471,38,151],[-465,30,50],[-300,28,0],
];

#[derive(Clone, Copy, Debug,Default)]
pub struct Road {
    pub p: Vec3,
    pub f: Vec3,
    pub r: Vec3,
    pub u: Vec3,
    pub curve: f32,
    pub line: f32,
    pub pace: f32,
}
impl Road {
    pub fn pos(&self,d:f32,h:f32)->Vec3 { self.p+self.r*d+self.u*h }
    pub fn heading(&self)->f32 {self.f.z.atan2(self.f.x)}
    pub fn dir(&self)->Vec2 {self.f.xz().normalize()}
}
#[derive(Clone)]
pub struct Track {
    pub id:usize,
    pub len:f32,
    pub step:f32,
    pub half:f32,
    pub wall:f32,
    pub points:Vec<Road>,
    corners:Vec<[f32;2]>,
    pub features:stunt::Layout,
    pub forks:Vec<routes::Fork>,
    pub lo:Vec2,
    pub hi:Vec2,
    pub reverse:bool,
}
pub fn angle_wrap(x:f32)->f32{x.sin().atan2(x.cos())}
pub fn heading(yaw:f32)->Vec2 {let (s,c)=yaw.sin_cos();vec2(c,s)}
pub fn lift(p:Vec2,y:f32)->Vec3 { vec3(p.x,y,p.y) }

impl Track {
    pub fn new(id:usize,reverse:bool)->Self{
        let handles=per_course([COAST,RIDGE,HARBOR,MESA,ARCTIC,EXPRESS,stunt::SKY,stunt::DIRT,stunt::LOOP,stunt::CLOUDS,stunt::FIRE,stunt::COSMOS,routes::BASIN,routes::HARBOR,meridian::METRO])[id];
        let n=handles.len();
        let control=|i:usize| {
            let j=if reverse{(n-i%n)%n}else{i%n};
            Vec3::from_array(handles[j].map(|x|x as f32))
        };
        let spline=|i:usize,t:f32| {
            let t2=t*t;let t3=t2*t;
            (control(i+n-1)*(1.-t).powi(3)+control(i)*(4.-6.*t2+3.*t3)
                +control(i+1)*(1.+3.*t+3.*t2-3.*t3)+control(i+2)*t3)/6.
        };
        let mut dense=Vec::new();
        let mut len=0.;
        let mut prev=spline(0,0.);
        for j in 0..=n*256 {
            let p=spline(j/256,(j%256) as f32/256.);
            len+=p.xz().distance(prev.xz());
            dense.push((len,p));prev=p;
        }
        let count=(len/1.25).ceil() as usize;
        let step=len/count as f32;
        let mut k=1;
        let mut lo=Vec2::splat(f32::MAX);let mut hi=-lo;
        let road:Vec<_>=(0..count).map(|i|{
            let s=i as f32*step;
            while dense[k].0<s{k+=1}
            let (l,a)=dense[k-1]; let (r,b)=dense[k];
            let p=a.lerp(b,(s-l)/(r-l));
            lo=lo.min(p.xz());hi=hi.max(p.xz());p
        }).collect();
        let half=per_course([7.2,6.35,7.8,7.65,6.65,8.1,10.1,11.6,10.7,10.35,10.7,12.8,12.3,12.6,13.64])[id];
        let mut points:Vec<_>=(0..count).map(|i|{
            let p=road[i];
            let ahead=road[(i+3)%count];let behind=road[(i+count-3)%count];
            let f=(ahead-behind).normalize();
            let curve=(p-behind).xz().angle_to((ahead-p).xz())/(step*3.);
            let bank=if id==3{-(curve*11.8).clamp(-0.157,0.157)}else{-(curve*5.2).clamp(-0.093,0.093)};
            let r0=f.cross(Vec3::Y).normalize();
            let r=(r0+r0.cross(f)*bank).normalize();
            let u=r.cross(f);
            Road{p,f,r,u,curve,line:0.,pace:0.}
        }).collect();
        // Minimise squared changes in curvature on a coarser guide, with a hard edge margin.
        let m=(len/8.).round() as usize;
        let mut path:Vec<f32>=vec![0.;m];
        let base:Vec<_>=(0..m).map(|j|points[(j*count+m/2)/m]).collect();
        for _ in 0..320 {
            for i in 0..m {
                let at=|k:usize|{let j=(i+m+k-2)%m;base[j].pos(path[j],0.)};
                let error=(at(1)+at(3))*4.-at(0)-at(4)-at(2)*6.;
                path[i]=(path[i]+0.118*error.dot(base[i].r)).clamp(-half+2.12,half-2.12);
            }
        }
        let guide:Vec<Vec2>=points.iter_mut().enumerate().map(|(i,p)|{
            let v=i as f32*m as f32/count as f32;let t=v.fract();let b=v.floor() as usize;
            p.line=(0..4).map(|j|{
                let w=[(1.-t).powi(3),4.-6.*t*t+3.*t*t*t,1.+3.*t+3.*t*t-3.*t*t*t,t*t*t][j]/6.;
                w*path[(b+m+j-1)%m]
            }).sum();
            p.pos(p.line,0.).xz()
        }).collect();
        for i in 0..count {
            let before=guide[(i+count-9)%count]; let after=guide[(i+9)%count];
            let c=(guide[i]-before).angle_to(after-guide[i])/((after-before).length()*0.5);
            let (lat,cap)=match id{SKYBREAK|ZEPHYR|CASCADE|TYPHOON=>(13.5,119.),WILDFIRE|CALDERA=>(9.14,92.),INVERSION|QUASAR|MERIDIAN=>(15.67,132.),_=>(11.95,89.)};
            points[i].pace=((lat-points[i].r.y*9.81*c.signum())/c.abs().max(0.00085)).sqrt().clamp(15.,cap);
        }
        // Braking envelope. It wraps over the timing line.
        for j in (0..2*count).rev(){
            let i=j%count;
            let brakes=match id{SKYBREAK|ZEPHYR|CASCADE|TYPHOON=>9.7,WILDFIRE|CALDERA=>7.5,INVERSION|QUASAR|MERIDIAN=>11.85,_=>10.7};
            let lim=(points[(i+1)%count].pace.powi(2)+2.*(brakes+9.8*points[i].f.y)*step).sqrt();
            points[i].pace=points[i].pace.min(lim);
        }
        let mut t=Self{id,len,step,points,corners:vec![],lo,hi,half,wall:half+per_course([2.25,1.94,2.0,2.4,2.16,1.79,1.5,3.2,1.5,1.75,3.84,1.85,1.52,1.57,1.66])[id],reverse,features:Default::default(),forks:Vec::new()};
        if t.extreme(){t.build_features();}
        if id>=CASCADE{t.build_branches();}
        t.build_corners();
        if !t.extreme(){t.circuit_strips();}
        t
    }
    pub fn at(&self,s:f32)->Road{
        let n=self.points.len();
        let t=s.rem_euclid(self.len)/self.step;
        let i=t as usize%n;
        let (a,b,w)=(self.points[i],self.points[(i+1)%n],t.fract());
        Road{p:a.p.lerp(b.p,w),f:a.f.lerp(b.f,w),r:a.r.lerp(b.r,w),u:a.u.lerp(b.u,w),
            curve:a.curve+(b.curve-a.curve)*w,line:a.line+(b.line-a.line)*w,pace:a.pace+(b.pace-a.pace)*w}
    }
    pub fn project(&self,world:Vec2,near:f32)->(f32,f32){
        let mut s=near;
        for _ in 0..3 {
            let b=self.at(s);
            let off=world-b.p.xz();
            let d=off.dot(b.dir().perp())/b.r.xz().dot(b.dir().perp());
            let den=(1.-d*b.curve).clamp(0.6,1.4);
            s+=(off-b.r.xz()*d).dot(b.dir())/den;
        }
        let r=self.at(s);
        let d=(world-r.p.xz()).dot(r.dir().perp())/r.r.xz().dot(r.dir().perp());
        (s,d)
    }
    pub fn delta(&self,s:f32,origin:f32)->f32{(s-origin+self.len*0.5).rem_euclid(self.len)-self.len*0.5}
    pub fn fraction(&self,s:f32)->f32{(if self.reverse{-s}else{s}).rem_euclid(self.len)/self.len}
    pub fn bridge(&self,s:f32)->bool {
        let f=self.fraction(s);
        match self.id{
            0=> (0.028..0.172).contains(&f),
            1=>(0.37..0.455).contains(&f),
            2=>(0.153..0.286).contains(&f)||(0.791..0.944).contains(&f),
            3=>(0.636..0.744).contains(&f),
            4=>(0.273..0.350).contains(&f)||(0.626..0.680).contains(&f),
            WILDFIRE|CALDERA=>false,
            _=>!self.tunnel(s)&&self.delta(s,0.).abs()>155.,
        }
    }
    pub(crate) fn tunnel_spans(&self)->&'static [(f32,f32)]{
        match self.id{
            1=>&[(0.525,0.584)],
            2=>&[(0.60,0.656)],
            4=>&[(0.388,0.430),(0.835,0.877)],
            5=>&[(0.235,0.304),(0.652,0.740)],
            _=>&[],
        }
    }
    pub fn tunnel(&self,s:f32)->bool{
        let v=self.fraction(s);
        self.tunnel_spans().iter().any(|&(a,b)|a<=v&&v<b)
    }
    pub fn lamps(&self,s:f32)->bool{
        !self.tunnel(s)&&(self.urban()||self.bridge(s)||self.delta(s,0.).abs()<170.||self.id==0&&self.fraction(s)>0.88)
    }
    pub fn urban(&self)->bool{matches!(self.id,2|5)}
    pub fn sector(&self,s:f32)->usize{
        ((s/self.len).rem_euclid(1.)*3.).floor().min(2.) as usize
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn geometry(){
        for id in 0..TRACK_COUNT {for rev in [false,true]{
            let t=Track::new(id,rev);
            let mut max_c:f32=0.;
            let mut min_p:f32=999.;
            let mut d:f32=0.;
            for (i,p) in t.points.iter().enumerate(){
                assert!(p.f.is_finite()&&p.u.y>0.93);
                max_c=max_c.max(p.curve.abs());min_p=min_p.min(p.pace);
                let s=i as f32*t.step;
                let (s1,d1)=t.project(p.pos(6.1,0.).xz(),s-2.0);
                d=d.max((s1-s).abs()).max((d1-6.1).abs());
            }
            println!("{} {rev}: {:.2} km tightest {:.1}m / {:.1} km/h / projection {d}",COURSES[id],t.len/1000.,max_c.recip(),min_p*3.6);
            assert!(d<0.025 && max_c<0.041);
            assert!(t.at(t.len).p.distance(t.at(0.).p)<0.005);
        }}
    }
}
