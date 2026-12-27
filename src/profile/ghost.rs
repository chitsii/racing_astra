//! Time-stamped samples. Crossing the line can occur between two 120 Hz steps,
//! and independently of the 30 Hz recording cadence.
use super::*;
#[repr(C)]
#[derive(Clone,Copy,Pod,Zeroable)]
struct Sample{at:f32,furthest:f32,pose:Pose,hop:f32,thrust:f32,fuel:f32}

#[derive(Default)]
pub struct Ghost{
    samples:Vec<Sample>,vehicle:Choice,pub length:f32,
}
impl Ghost{
    pub fn capture(&mut self,c:&Car,elapsed:f32,offset:f32,choice:Choice){
        if self.samples.len()>=30*900+2||elapsed<0.{return}
        let mut pose=Pose::new(c);pose.s-=offset;
        let frame=Sample{at:elapsed,furthest:0.,pose,hop:f32::from(c.act.hop),thrust:f32::from(c.act.thrust),fuel:c.energy};
        if self.samples.is_empty(){
            let mut start=pose;start.s=0.;
            self.samples.push(Sample{at:0.,pose:start,..frame});
        }
        self.vehicle=choice;
        let last=self.samples.last().unwrap();
        if elapsed<=last.at{return}
        let furthest=last.furthest.max(pose.s);
        self.samples.push(Sample{furthest,..frame});
        self.length=elapsed;
    }
    pub fn show(&self,time:f32)->Option<Car>{
        if self.samples.len()<2||time>self.length||time<0.{return None}
        let i=self.samples.partition_point(|p|p.at<time).clamp(1,self.samples.len()-1);
        let (a,b)=(self.samples[i-1],self.samples[i]);
        let f=((time-a.at)/(b.at-a.at)).clamp(0.,1.);
        let mut c=Car::new(self.vehicle.model,self.vehicle.paint);c.livery=self.vehicle.livery;c.mods=self.vehicle.mods;
        a.pose.interpolate(&b.pose,f,&mut c,b.at-a.at);
        let current=if f<0.5{a}else{b};
        c.act.hop=current.hop>0.5;c.act.thrust=current.thrust>0.5;
        c.energy=a.fuel+(b.fuel-a.fuel)*f;
        Some(c)
    }
    pub fn delta(&self,time:f32,dist:f32)->Option<f32>{
        if self.samples.len()<2||time<0.||dist<0.{return None}
        // Monotone furthest distances permit a binary search even if a driver reverses.
        let i=self.samples.partition_point(|p|p.furthest<dist).clamp(1,self.samples.len()-1);
        let (a,b)=(self.samples[i-1],self.samples[i]);
        let f=((dist-a.pose.s)/(b.pose.s-a.pose.s).max(0.0001)).clamp(0.,1.);
        Some(time-(a.at+(b.at-a.at)*f))
    }
    fn path(key:usize)->PathBuf{folder().join(format!("ghost_{key:02}.agt"))}
    fn encode(&self,key:usize)->Vec<u8>{
        let mut data=Vec::from(*b"AGT5");
        data.extend([self.vehicle.model as u8,self.vehicle.paint as u8,self.vehicle.livery as u8,key as u8]);
        data.extend(self.length.to_le_bytes());
        let m=self.vehicle.mods;
        data.extend([m.finish,m.rim,m.number,0]);
        data.extend_from_slice(bytemuck::cast_slice(&self.samples));
        data
    }
    pub fn save(&self,key:usize)->io::Result<()>{atomic_save(&Self::path(key),&self.encode(key))}
    pub fn load(key:usize)->Option<Self>{
        let p=Self::path(key);
        if fs::metadata(&p).ok()?.len()>5_000_000{return None}
        Self::decode(key,&fs::read(p).ok()?)
    }
    fn decode(key:usize,data:&[u8])->Option<Self>{
        if data.len()<12||data.len()>5_000_000||data[7]as usize!=key{return None}
        let mut vehicle=Choice{model:data[4] as usize,paint:data[5] as usize,livery:data[6] as usize,..Default::default()};
        let length=f32::from_le_bytes(data[8..12].try_into().ok()?);
        if !vehicle.valid()||!(1.0..=901.).contains(&length){return None}
        let format=&data[..4];
        let offset=if matches!(format,b"AGT5"|b"AGT4"|b"AGT3"){
            let m=&mut vehicle.mods;
            m.finish=*data.get(12)?;m.rim=*data.get(13)?;m.number=*data.get(14)?;
            if !m.valid(){return None}
            16
        }else{12};
        let body=data.get(offset..)?;
        let stride=match format{
            b"AGT5"=>size_of::<Sample>(),
            b"AGT4"=>size_of::<Pose>()+8,
            b"AGT3"|b"AGT2"=>24*4,
            b"AGT1"=>22*4,
            _=>return None
        };
        let count=body.len()/stride;
        if !(2..=27002).contains(&count)||!body.len().is_multiple_of(stride){return None}
        let mut samples=Vec::with_capacity(count);
        for (i,chunk) in body.chunks_exact(stride).enumerate(){
            let mut sample=Sample::zeroed();
            if format==b"AGT1"{
                sample.at=i as f32/(count-1)as f32*length;
                bytemuck::bytes_of_mut(&mut sample.pose)[..stride].copy_from_slice(chunk);
            }else{
                bytemuck::bytes_of_mut(&mut sample)[..stride].copy_from_slice(chunk);
            }
            samples.push(sample);
        }
        if samples.len()<2||samples[0].at!=0.||(samples.last()?.at-length).abs()>0.002{return None}
        if bytemuck::cast_slice::<Sample,f32>(&samples).iter().any(|&x|!x.is_finite()||x.abs()>1e6){return None}
        let mut at=-1.;let mut peak:f32=0.;
        for s in &mut samples{
            if ![s.hop,s.thrust,s.fuel].iter().all(|v|(0. ..=1.0001).contains(v))||s.hop>0.&&s.pose.air<=0.{return None}
            if s.at<=at||!s.pose.valid_air()||s.pose.lane.abs()>18.||s.pose.gear.abs()>7.||s.pose.s.abs()>16_000.{return None}
            peak=peak.max(s.pose.s);
            s.furthest=peak;at=s.at;
        }
        Some(Self{samples,vehicle,length})
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn fractional_line_and_reverse(){
        let mut ghost=Ghost::default();
        let mut c=Car::new(0,0);
        for (s,at) in [(0.14,0.007),(1.,0.05),(5.,0.25),(4.51,0.32),(8.4,0.55),(20.,1.147)]{
            c.s=s+2000.;ghost.capture(&c,at,2000.,Choice::default());
        }
        let data=ghost.encode(13);
        assert!(Ghost::decode(5,&data).is_none());
        assert!(Ghost::decode(13,&data[0..data.len()-3]).is_none());
        let g=Ghost::decode(13,&data).unwrap();
        assert_eq!(g.show(0.).unwrap().s,0.);
        assert!((g.show(0.016).unwrap().s-0.32).abs()<0.0002);
        assert!(g.delta(0.25,5.).unwrap().abs()<0.0001);
        assert!((g.delta(1.247,20.).unwrap()-0.1).abs()<0.0001);
        assert_eq!(g.show(g.length).unwrap().s,20.);
        assert!(g.show(g.length+0.001).is_none());
    }
}

#[cfg(test)]
#[test]
fn acrobatics_and_older_lap_files(){
    use std::f32::consts::TAU;
    let mut ghost=Ghost::default();
    let mut c=Car::new(1,2);
    let mut vehicle=Choice{model:1,paint:2,..Default::default()};
    vehicle.mods.number=48;
    c.s=435.;
    ghost.capture(&c,0.,0.,vehicle);
    c.s=526.;
    c.arc.airborne=0.62;c.arc.height=15.22;c.arc.vz=13.;
    c.arc.angles=[-TAU+0.06,0.,0.];c.arc.trick=-1;
    c.arc.pad=0.4;
    ghost.capture(&c,1.21,0.,vehicle);
    c.s=528.;
    c.arc.airborne+=0.03;c.arc.height=15.58;c.arc.vz=12.;
    c.arc.angles=[0.;3];c.arc.trick=0;c.arc.turns=1;
    c.arc.pad=0.37;
    ghost.capture(&c,1.24,0.,vehicle);
    let data=ghost.encode(78);
    let car=Ghost::decode(78,&data).unwrap().show(1.225).unwrap();
    assert!(car.flying()&&(car.s-527.).abs()<0.001&&(car.arc.height-15.4).abs()<0.001);
    assert!((car.arc.angles[0]+TAU-0.03).abs()<0.001);
    assert_eq!(car.mods.number,48);
    assert!((car.nitro()-0.693).abs()<0.001);
    for version in 1..=3{
        let mut old=data[..if version==3{16}else{12}].to_vec();old[3]=b'0'+version;
        for block in data[16..].chunks_exact(size_of::<Sample>()){
            old.extend_from_slice(&block[if version==1{8}else{0}..96]);
        }
        let car=Ghost::decode(78,&old).unwrap().show(1.24).unwrap();
        assert_eq!(car.mods.number,if version==3{48}else{0});
        assert_eq!(car.s,528.);
        assert_eq!(car.arc.height,0.);assert!(!car.flying());
    }
    let mut broken=data;
    broken[16+4*25..16+4*26].copy_from_slice(&9999f32.to_le_bytes());
    assert!(Ghost::decode(78,&broken).is_none());
}

#[test]
fn jump_ghost_matches_local_height_in_a_loop(){
    let t=crate::track::Track::new(8,false);
    let mut c=Car::new(0,0);
    let s=t.features.zones.iter().find(|z|matches!(z.kind,crate::track::stunt::ZoneType::Loop)).unwrap().a;
    c.set_pose(&t,s,0.,60.);
    let mut ghost=Ghost::default();
    let mut apex=0.;
    for i in 0..=150{
        if i%2==0{ghost.capture(&c,i as f32*DT,0.,Choice::default());}
        if i==60{apex=c.road_height(&t);}
        let v=crate::car::Input{gas:1.,slide:i==0,..Default::default()};
        c.tick(&t,v,Default::default(),0.);
    }
    let data=ghost.encode(42);
    let decoded=Ghost::decode(42,&data).unwrap();
    let at=decoded.show(0.5).unwrap();
    assert!(at.act.hop&&at.act.thrust&&apex>2.9&&(at.road_height(&t)-apex).abs()<0.001);
    assert!(!decoded.show(1.21).unwrap().act.hop);
    assert!(Ghost::decode(41,&data).is_none());
    let mut broken=data.clone();
    let pos=16+8+size_of::<Pose>();
    broken[pos..pos+4].copy_from_slice(&3f32.to_le_bytes());
    assert!(Ghost::decode(42,&broken).is_none());
    let mut old=data[..16].to_vec();old[3]=b'4';
    for sample in data[16..].chunks_exact(size_of::<Sample>()){old.extend_from_slice(&sample[..size_of::<Pose>()+8]);}
    assert!(Ghost::decode(42,&old).is_some());
}


