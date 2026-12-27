//! Stunt circuits are parameterised by driving distance. A second, orthonormal
//! frame carries the track, vehicles and cameras through vertical or inverted
//! sections. The tangent plane remains regular at the very top of the loop.
use super::*;
use std::f32::consts::{PI,TAU};
pub const SKYBREAK:usize=6;
pub const WILDFIRE:usize=7;
pub const INVERSION:usize=8;
pub const ZEPHYR:usize=9;
pub const CALDERA:usize=10;
pub const QUASAR:usize=11;

// Extended stretches retain shallow curvature for the longest glides.
pub const CLOUDS:&[[i32;3]]=&[
    [0,418,0],[236,418,0],[354,426,-51],[538,446,-118],
    [767,432,-167],[979,405,-172],[1170,396,-171],
    [1362,404,-92],[1408,441,86],[1293,485,245],[1372,530,354],
    [1553,556,347],[1711,554,423],[1811,509,669],[1805,462,903],[1736,425,1131],
    [1670,415,1290],[1511,398,1410],[1417,394,1397],
    [1254,355,1267],[1112,328,1304],[950,334,1474],[713,353,1609],
    [501,356,1616],[279,378,1570],[151,405,1482],[-18,421,1283],
    [-113,402,1183],[-230,411,1229],[-229,448,1448],[-349,491,1607],
    [-502,494,1578],[-663,468,1395],[-708,460,1124],[-752,456,842],
    [-743,425,658],[-653,398,453],[-505,380,404],[-402,371,369],
    [-317,386,213],[-334,409,45],[-184,418,-6],
];
pub const FIRE:&[[i32;3]]=&[
    [0,101,0],[195,101,0],[440,100,0],[644,85,-22],[821,96,-122],
    [937,113,-76],[915,131,60],[786,159,155],[766,191,305],
    [885,202,389],[1035,203,493],[1068,207,624],[977,237,838],
    [774,268,1008],[514,275,1040],[382,270,950],[361,262,853],
    [483,237,720],[616,217,644],[573,201,527],[419,195,495],
    [266,182,563],[215,180,736],[105,147,938],[-71,126,1062],
    [-298,115,1078],[-472,115,997],[-622,123,889],[-604,146,743],
    [-477,160,702],[-242,175,787],[-113,182,715],[-138,164,523],
    [-326,131,394],[-574,98,333],[-760,71,204],[-659,74,60],
    [-583,89,-136],[-441,93,-165],[-250,101,-11],[-159,101,0],
];
// Helical trough, a split roll, an outside loop and a diving corkscrew.
pub const COSMOS:&[[i32;3]]=&[
    [0,371,0],[240,371,0],[520,371,0],[1030,371,0],[1490,371,0],[1700,371,0],
    [1880,382,-63],[2008,400,-180],[2190,454,-78],[2220,471,152],[2100,498,291],
    [1990,479,409],[2051,445,580],[2255,444,675],[2376,417,901],[2231,385,1153],
    [1988,372,1220],[1657,371,1220],[1520,371,1220],[1080,371,1220],[581,371,1220],
    [415,371,1220],[210,371,1220],[-10,392,1163],[-226,457,1160],[-405,495,1312],
    [-612,454,1283],[-729,382,1108],[-748,308,859],[-605,276,714],[-418,244,695],
    [-218,219,708],[-181,209,565],[-300,234,456],[-504,283,413],[-708,310,339],
    [-754,320,127],[-646,349,-52],[-444,375,-92],[-226,371,0],
];

pub const SKY:&[[i32;3]]=&[
    [0,108,0],[200,108,0],[390,118,0],[630,118,0],[870,118,0],
    [1040,136,24],[1172,168,123],[1190,178,334],[1190,178,600],
    [1190,178,816],[1178,159,1023],[1081,138,1161],[917,122,1170],
    [711,122,1170],[506,122,1170],[276,122,1170],[104,111,1140],
    [-43,94,973],[-232,79,1041],[-376,71,906],[-389,71,708],
    [-389,71,487],[-389,71,311],[-342,85,106],[-191,108,0],
];
pub const DIRT:&[[i32;3]]=&[
    [0,51,0],[191,51,0],[418,53,0],[569,48,12],[715,36,107],
    [783,23,274],[678,21,396],[506,33,400],[418,40,264],[311,46,226],
    [189,50,298],[175,49,438],[281,35,541],[445,24,579],[602,17,586],
    [745,16,659],[742,19,786],[611,31,870],[395,45,891],[160,60,891],
    [-31,72,893],[-228,82,792],[-326,88,662],[-285,76,539],
    [-185,58,459],[-201,37,320],[-346,34,254],[-411,28,146],[-346,40,17],[-188,51,0],
];
pub const LOOP:&[[i32;3]]=&[
    [0,208,0],[260,208,0],[445,208,0],[913,208,0],[1494,208,0],
    [1735,208,0],[1915,210,-75],[2096,236,-31],[2248,273,138],
    [2257,284,391],[2078,264,520],[2177,235,736],[2038,215,900],
    [1810,208,920],[1470,208,920],[925,208,920],[465,208,920],[145,208,920],
    [-44,183,921],[-246,146,860],[-388,124,723],[-349,137,535],
    [-194,161,482],[-120,187,334],[-248,194,247],[-297,208,99],[-185,208,0],
];

#[derive(Default,Clone)]
pub struct Layout{
    pub jumps:Vec<Jump>, pub pads:Vec<Pad>, pub zones:Vec<Zone>,
    ribbon:Vec<Road>,
}
#[derive(Clone,Copy,Debug)]
pub struct Jump{
    pub at:f32,pub span:f32,pub climb:f32,pub incline:f32,pub side:f32,
    pub across:bool,
}
#[derive(Clone,Copy,Debug)]
pub struct Hoop{
    pub distance:f32,pub side:f32,pub height:f32,pub kind:HoopType,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum HoopType{Entry,Power,Dive,Landing}
impl Jump{
    pub fn glide_length(self)->f32{self.span+61.}
    /// Size the wing jets for the whole crossing, including up to 88 m of
    /// flare. Even the outside lane (1.12 × centre arc) stays within the
    /// 13 s flight window when launching right after a standing reset.
    pub fn glide_floor(self)->f32{(self.glide_length()+88.)*1.12/12.61}
    pub fn glide_path(self,dist:f32)->(f32,f32){
        let extent=self.glide_length();
        let peak=11.5+self.span*0.027;
        let p=dist/extent;
        (peak*4.*p*(1.-p),peak*4.*(1.-2.*p)/extent)
    }
    pub fn hoops(self)->[Hoop;4]{
        use HoopType::*;
        let ring=|a:f32,k:f32,h:f32,kind|{
            let dist=self.span*a;
            Hoop{distance:dist,side:self.side*k,height:self.glide_path(dist).0+h,kind}
        };
        [ring(0.237,0.83,4.,Entry),ring(0.51,-1.,8.,Power),ring(0.51,0.83,-9.,Dive),ring(0.79,-0.25,3.,Landing)]
    }
    pub fn guidance(self,dist:f32,lower:bool)->Option<Hoop>{
        let list=self.hoops();
        list.into_iter().find(|h|h.distance>dist&&if lower{h.kind!=HoopType::Power}else{h.kind!=HoopType::Dive})
    }
    pub fn exit(self)->f32{self.at+self.span}
    pub fn ring(self)->f32{self.at+self.span*0.586}
    pub fn duration(self)->f32{
        if self.across{self.span/64.+0.669}else{self.span/41.+0.393}
    }
    pub fn gravity(self)->f32{if self.across{14.15}else{16.4}}
    pub fn altitude(self)->f32{
        // Ideal racing line at the apex, measured above the virtual ribbon.
        let t=(self.span*0.586)/67.;
        0.5*self.gravity()*t*(self.duration()-t)
    }
    fn elevation(self,s:f32)->f32{
        let d=(self.at-s).max(s-self.exit());
        let ramp=self.climb*(1.-d/self.incline).clamp(0.,1.).powi(2);
        if !self.across&&d<0.{ramp-1.72*((s-self.at)/self.span*PI).sin().powi(2)}else{ramp}
    }
}
#[derive(Clone,Copy,Debug)]
pub struct Pad{
    pub at:f32,pub lane:f32,pub half:f32,pub long:f32,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ZoneType{Water,Magnetic,Loop}
#[derive(Clone,Copy,Debug)]
pub struct Zone{pub a:f32,pub b:f32,pub kind:ZoneType}

fn smooth(p:f32)->f32{let v=p.clamp(0.,1.);v*v*(3.-2.*v)}
fn rotate(r:Vec3,u:Vec3,a:f32)->Vec3{r*a.cos()+u*a.sin()}
impl Track{
    pub fn extreme(&self)->bool{self.id>=ROAD_COUNT}
    pub fn gravel(&self)->bool{matches!(self.id,WILDFIRE|CALDERA)}
    pub fn magnetic(&self)->bool{matches!(self.id,INVERSION|QUASAR|MERIDIAN)}
    /// The same deployment curve drives the magnetic contact envelope, the
    /// camera, the wheel gimbals and the light trails in either direction.
    pub fn induction(&self,s:f32)->f32{
        if !self.magnetic(){return 0.;}
        let d=s.rem_euclid(self.len);
        self.features.zones.iter().map(|z|smooth(1.+(d-z.a).min(z.b-d)/47.)).fold(0.,f32::max)
    }
    pub fn aerial(&self)->bool{matches!(self.id,SKYBREAK|ZEPHYR|super::CASCADE|super::TYPHOON)}
    pub fn wings(&self)->bool{matches!(self.id,ZEPHYR|super::TYPHOON)}
    pub fn nearest(&self,p:Vec2)->f32{
        let (i,_)=self.points.iter().enumerate().min_by(|(_,a),(_,b)|a.p.xz().distance_squared(p).total_cmp(&b.p.xz().distance_squared(p))).unwrap();
        self.step*i as f32
    }
    pub fn jump(&self,s:f32)->Option<Jump>{
        let d=s.rem_euclid(self.len);
        self.features.jumps.iter().copied().find(|j|d>=j.at&&d<j.exit())
    }
    pub fn elevation(&self,s:f32)->f32{
        if self.features.jumps.is_empty(){return 0.;}
        let d=s.rem_euclid(self.len);
        self.features.jumps.iter().map(|j|j.elevation(d)).sum()
    }
    pub fn water(&self,s:f32)->f32{
        if !self.gravel(){return 0.;}
        let d=s.rem_euclid(self.len);
        self.features.zones.iter().map(|z|smooth((d-z.a).min(z.b-d)/8.)).fold(0.,f32::max)
    }
    pub fn zone(&self,s:f32)->Option<ZoneType>{
        let d=s.rem_euclid(self.len);
        self.features.zones.iter().find(|z|(z.a..z.b).contains(&d)).map(|z|z.kind)
    }
    pub fn frame(&self,s:f32)->Road{
        if !self.extreme(){return self.at(s)}
        let base=&self.features.ribbon;let q=s.rem_euclid(self.len)/self.step;
        let i=q as usize%base.len();
        let (a,b,v)=(base[i],base[(i+1)%base.len()],q.fract());
        let f=a.f.lerp(b.f,v).normalize();
        let u=a.r.lerp(b.r,v).cross(f).normalize();
        Road{p:a.p.lerp(b.p,v),f,r:f.cross(u),u,curve:a.curve+(b.curve-a.curve)*v,
            line:a.line+(b.line-a.line)*v,pace:a.pace+(b.pace-a.pace)*v}
    }
    pub(super) fn build_features(&mut self){
        let sign=if self.reverse{-1.}else{1.};
        let mut zones=vec![];
        let mut jumps=vec![];
        let mut pads=vec![];
        if self.aerial()||self.gravel(){
            let list:&[[f32;4]]=if self.id==super::TYPHOON{&[
                [735.,0.,558.,6.1],[1252.,1924.,670.,-6.2],[-91.,1180.,399.,6.3],[-502.,0.,387.,-5.9],
            ]}else if self.wings(){&[
                [640.,-137.,426.,-5.3],[1771.,861.,510.,5.4],[612.,1581.,387.,6.2],[-722.,950.,547.,-5.7],
            ]}else if self.id==super::CASCADE{&[
                [1036.,1910.,173.,4.2],[-478.,0.,161.,-4.7],
            ]}else if self.id==CALDERA{&[
                [385.,-3.,48.,0.],[838.,347.,32.,0.],[666.,1027.,69.,0.],[472.,505.,37.,0.],
                [44.,970.,43.,0.],[-272.,777.,38.,0.],[-440.,367.,62.,0.],
            ]}else if self.aerial(){&[
                [522.,0.,139.,-3.8],[1190.,534.,161.,4.3],[579.,1170.,181.,-5.2],[-389.,595.,118.,3.4],
            ]}else{&[[330.,0.,43.,0.],[249.,511.,29.,0.],[272.,891.,57.,0.],[-261.,746.,31.,0.],[-319.,256.,47.,0.]]};
            for &[x,z,span,lane] in list{
                let center=self.nearest(vec2(x,z));
                let at=center-span*0.5;
                let (climb,incline)=if self.wings(){(8.17,68.)}else if self.aerial(){(5.87,55.)}else{(2.22,32.)};
                jumps.push(Jump{at,span,climb,incline,side:lane*sign,across:self.aerial()});
                let rail=if self.aerial(){0.}else{5.1*sign};
                pads.push(Pad{at:at-incline-37.,lane:rail,half:if self.aerial(){6.8}else{3.3},long:18.});
            }
        }
        if self.gravel(){
            let pools=if self.id==WILDFIRE{[(751.,274.,77.),(595.,603.,112.),(-209.,376.,58.)]}
                else{[(856.,78.,83.),(-394.,1044.,146.),(-669.,78.,88.)]};
            for (x,z,size) in pools{
                let p=self.nearest(vec2(x,z));zones.push(Zone{a:p-size*0.5,b:p+size*0.5,kind:ZoneType::Water});
            }
        }
        if self.id==MERIDIAN{
            meridian::layout(self,&mut zones,&mut pads);
        }else if self.magnetic(){
            let far=if self.id==QUASAR{1220.}else{920.};
            for z in [0.,far]{
                let c=self.nearest(vec2(883.,z));
                zones.push(Zone{a:c-296.,b:c+296.,kind:ZoneType::Loop});
                for (dist,lane) in [(-392.,0.),(-121.,-4.2),(121.,4.2),(366.,0.)]{
                    pads.push(Pad{at:c+dist,lane,half:if lane==0.{8.}else{3.6},long:29.});
                }
            }
            let a=self.nearest(vec2(1345.,0.));
            let b=self.nearest(vec2(1345.,far));
            let c=self.nearest(vec2(-42.,far));
            let d=self.nearest(if self.id==QUASAR{vec2(-660.,266.)}else{vec2(-169.,187.)});
            zones.extend([Zone{a:a.min(b),b:a.max(b),kind:ZoneType::Magnetic},Zone{a:c.min(d),b:c.max(d),kind:ZoneType::Magnetic}]);
        }
        let extra:&[[f32;3]]=match self.id{
            MERIDIAN=>&[[95.,0.,0.]],
            super::TYPHOON=>&[[119.,0.,0.],[1240.,-3.,-3.],[1571.,-207.,4.],[1921.,88.,-3.],[2028.,311.,0.],[2011.,1822.,2.],[635.,1898.,4.],[587.,1492.,2.],[-655.,1267.,-3.],[-711.,1480.,4.],[-999.,1760.,-2.],[-1135.,283.,0.]],
            super::CASCADE=>&[[91.,0.,0.],[1471.,68.,-3.],[1489.,1616.,4.],[516.,1862.,-2.],[307.,1391.,3.],[-281.,1878.,-4.],[-793.,1760.,3.]],
            ZEPHYR=>&[[163.,-1.,0.],[1148.,-145.,-3.3],[1308.,207.,-3.],[1173.,1316.,4.],[-67.,1256.,-4.],[-336.,188.,3.]],
            CALDERA=>&[[115.,0.,1.],[822.,55.,-1.],[1060.,643.,4.],[497.,722.,-5.],[226.,696.,4.],[-285.,1063.,-2.],[-165.,633.,4.],[-693.,152.,2.]],
            QUASAR=>&[[91.,0.,0.],[1650.,0.,-4.],[1978.,-135.,-4.],[2134.,296.,0.],[2248.,714.,5.],[2070.,1203.,-6.],[1566.,1220.,5.],[241.,1212.,0.],[-523.,1220.,-7.],[-559.,713.,0.],[-228.,603.,5.],[-717.,258.,3.]],
            SKYBREAK=>&[[136.,0.,0.],[983.,30.,5.],[1166.,965.,-4.],[218.,1155.,4.],[-357.,152.,-4.]],
            WILDFIRE=>&[[86.,0.,-1.5],[688.,382.,3.],[299.,250.,-4.],[651.,617.,-6.],[-199.,392.,6.]],
            _=>&[[108.,0.,0.],[1840.,-52.,3.],[2200.,301.,-4.],[-34.,903.,2.],[-295.,521.,-3.]],
        };
        for &[x,z,lane] in extra{
            pads.push(Pad{at:self.nearest(vec2(x,z)),lane:lane*sign,half:if lane==0.{6.3}else{3.64},long:20.});
        }
        jumps.sort_by(|a,b|a.at.total_cmp(&b.at));
        pads.sort_by(|a,b|a.at.total_cmp(&b.at));
        zones.sort_by(|a,b|a.a.total_cmp(&b.a));
        self.features=Layout{jumps,pads,zones,ribbon:Vec::new()};
        self.make_ribbon();
    }
    fn make_ribbon(&mut self){
        let count=self.points.len();
        let direction=if self.reverse{-1.}else{1.};
        let mut road=self.points.clone();
        let mut spin=vec![0.;count];
        // Integrate heading to keep each metre of arc length during a loop.
        // The same displacement on the far straight is traversed in reverse.
        const SAMPLES:usize=2048;
        let mut arc=vec![Vec3::ZERO;SAMPLES+1];
        if self.magnetic(){
            for i in 0..SAMPLES{
                let z=(i as f32+0.5)/SAMPLES as f32;
                let a=z*TAU;
                let pitch=a-0.815*a.sin();
                let transverse=if self.id==QUASAR{-91.}else{67.}*(z*(1.-z)*6.)/592.;
                let scale=(1.-transverse*transverse).sqrt();
                let ds=vec3(pitch.cos()*scale,pitch.sin()*scale,transverse)*(592./SAMPLES as f32);
                arc[i+1]=arc[i]+ds;
            }
        }
        for (i,r) in road.iter_mut().enumerate(){
            let s=i as f32*self.step;
            let p=&mut r.p;
            p.y+=self.elevation(s);
            if self.gravel(){
                let q=self.fraction(s)*self.len;
                let amplitude=smooth((self.delta(s,0.).abs()-95.)/120.)*(1.-self.water(s)*0.99);
                p.y+=amplitude*(0.319*(q*0.083).sin()+0.127*(q*0.197).sin()+0.043*(q*0.419).sin()+0.016*(q*1.033).sin());
                spin[i]=amplitude*direction*(0.028*(q*0.059).sin()+0.016*(q*0.16).sin());
            }
            if self.magnetic(){
                let x=p.x;
                if x>587.&&self.id!=MERIDIAN{
                    let sample=((x-587.)/592.).min(1.)*SAMPLES as f32;
                    let frac=sample.fract();
                    let entry=sample as usize;
                    let mut v=arc[entry].lerp(arc[(entry+1).min(SAMPLES)],frac);
                    v.y*=if self.id==QUASAR{if p.z<440.{-1.08}else{1.28}}else if p.z<440.{1.}else{1.22};
                    *p+=v-Vec3::X*(x-587.).min(592.);
                }
                for z in &self.features.zones{
                    if z.kind==ZoneType::Magnetic&&(z.a..z.b).contains(&s){
                        let x=(s-z.a)/(z.b-z.a);
                        let x=if self.reverse{1.-x}else{x};
                        let a=if self.id==MERIDIAN{meridian::roll(self.at((z.a+z.b)*0.5).p,x)}else if self.id==QUASAR{
                            if self.at((z.a+z.b)*0.5).p.x>900.{
                                TAU*(smooth((x-0.013)/0.28)-smooth((x-0.32)/0.29)-smooth((x-0.65)/0.35))
                            }else{
                                PI*(-smooth(x/0.18)+smooth((x-0.315)/0.264)+2.*smooth((x-0.702)/0.291))
                            }
                        }else if z.b-z.a>1520.{
                            // Drive sideways, then inverted across the central curve.
                            PI*0.5*(smooth(x/0.216)+smooth((x-0.272)/0.134)
                                 +smooth((x-0.571)/0.145)+smooth((x-0.804)/0.196))
                        }else{-TAU*smooth(x)};
                        spin[i]=a*direction;
                    }
                }
            }
        }
        for i in 0..count{
            let j=(i+count-1)%count;let k=(i+1)%count;
            let f=(road[k].p-road[j].p).normalize();
            let base=self.points[i];
            let r0=base.r-f*base.r.dot(f);
            let r=rotate(r0.normalize(),r0.cross(f).normalize(),spin[i]);
            let u=r.cross(f).normalize();
            road[i].f=f;road[i].u=u;road[i].r=f.cross(u);
        }
        if self.magnetic(){
            for (r,guide) in road.iter_mut().zip(&mut self.points){
                let top=r.r.dot(guide.r).clamp(-1.,1.);
                guide.line*=top;
                r.line=guide.line;
            }
        }
        self.features.ribbon=road;
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn continuous_surface(){
        for id in ROAD_COUNT..TRACK_COUNT{
            let f=Track::new(id,false);let r=Track::new(id,true);
            let mut error=0f32;
            let mut roll=0f32;
            let mut stride=(2f32,0f32);
            let mut inverted=0f32;
            for i in 0..f.points.len(){
                let s=i as f32*f.step;
                let a=f.frame(s);let b=f.frame(s+f.step);
                let back=r.frame(r.len-s);
                assert!(a.p.is_finite()&&a.u.is_finite()&&a.f.is_finite());
                assert!((a.f.cross(a.u)-a.r).length()<0.001);
                error=error.max((a.p-back.p).length());
                assert!(a.u.dot(back.u)>0.991 && a.r.dot(back.r)< -0.991, "reversal {id} {s} {a:?} {back:?}");
                roll=roll.max((a.r-b.r).length());
                let sp=(a.p-b.p).length()/f.step;
                stride=(stride.0.min(sp),stride.1.max(sp));
                if a.u.y< -0.66{inverted+=f.step;}
            }
            println!("COURSE {} {:0.1} m stride={:?} twist={:0.3} reverse position error={:0.3} inverted={:0.0}",COURSES[id],f.len,stride,roll,error,inverted);
            println!("  jumps {:?} zones {:?}",f.features.jumps,f.features.zones);
            assert!(stride.0>0.97&&stride.1<1.34&&roll<0.18&&error<1.5);
            if id==INVERSION{assert!(inverted>528.);}
        }
    }
}
