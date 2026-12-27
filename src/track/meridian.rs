//! The Crown climbs 450 degrees around the central arcology. Its two
//! crossings share map coordinates at different heights. All stunts and
//! checkpoints on that turn are anchored in three-space.
use super::*;
use super::stunt::{Pad,Zone,ZoneType};
use std::f32::consts::{PI,TAU};

pub const MERIDIAN:usize=14;
pub(super) const METRO:&[[i32;3]]=&[
    [0,126,0],[240,126,0],[515,126,0],[884,128,0],[1214,131,0],[1390,133,0],
    [1596,140,0],[1815,161,91],[1906,190,310],[1815,219,529],[1596,248,620],
    [1377,278,529],[1286,308,310],[1377,338,91],[1596,368,0],[1815,398,91],
    [1906,426,310],[1906,446,576],[1954,435,797],[2179,374,918],[2361,319,1041],
    [2395,252,1258],[2338,234,1519],[2189,223,1699],[1986,219,1760],
    [1716,219,1760],[1376,231,1760],[1014,237,1760],[647,235,1760],[415,224,1760],
    [242,194,1706],[150,143,1520],[189,111,1338],[85,88,1190],[-114,77,1192],
    [-380,67,1277],[-481,68,1473],[-471,88,1649],[-567,114,1788],[-772,155,1907],
    [-984,183,2059],[-1218,203,2026],[-1371,234,1878],[-1440,258,1641],
    [-1440,247,1411],[-1440,174,1085],[-1440,87,791],[-1440,58,462],
    [-1412,56,249],[-1233,68,108],[-1066,86,180],[-926,102,375],
    [-701,113,403],[-553,117,257],[-487,124,89],[-369,126,0],[-213,126,0],
];

fn at(t:&Track,q:[f32;3])->f32{
    let target=Vec3::from_array(q);
    let (i,_)=t.points.iter().enumerate().min_by(|(_,a),(_,b)|{
        a.p.distance_squared(target).total_cmp(&b.p.distance_squared(target))
    }).unwrap();
    t.step*i as f32
}

pub(super) fn layout(t:&Track,zones:&mut Vec<Zone>,pads:&mut Vec<Pad>){
    for (x,y) in [
        ([1418.,134.,0.],[2114.,402.,876.]),
        ([2231.,349.,948.],[2027.,220.,1749.]),
        ([474.,226.,1760.],[-563.,114.,1789.]),
        ([-1251.,205.,2009.],[-1299.,66.,162.]),
    ]{
        let a=at(t,x);let b=at(t,y);
        zones.push(Zone{a:a.min(b),b:a.max(b),kind:ZoneType::Magnetic});
    }
    for (q,offset) in [
        ([1582.,139.,14.],0.),([1876.,201.,377.],4.),([1537.,255.,580.],-4.5),
        ([1332.,294.,386.],1.5),([1518.,357.,55.],-6.),([1884.,420.,263.],3.2),
        ([2011.,412.,828.],-2.1),([2371.,278.,1179.],4.7),([2290.,224.,1556.],-3.2),
        ([2104.,220.,1728.],0.),([496.,226.,1754.],2.1),([162.,131.,1532.],-4.726),
        ([19.,84.,1214.],4.),([-462.,78.,1611.],-5.1),([-844.,162.,1950.],2.),
        ([-1354.,232.,1866.],2.),([-1436.,249.,1464.],0.),([-1440.,188.,1160.],-5.2),
        ([-1440.,116.,855.],4.8),([-1440.,62.,533.],0.),([-1182.,71.,126.],-3.1),
        ([-682.,114.,371.],4.3),([-327.,126.,5.],0.),
    ]{
        let lane=if t.reverse{-offset}else{offset};
        pads.push(Pad{at:at(t,q),lane,half:if lane==0.{7.2}else{3.9},long:21.});
    }
}

fn ramp(x:f32,start:f32,end:f32)->f32{
    let p=((x-start)/(end-start)).clamp(0.,1.);
    p*p*(3.-2.*p)
}
pub(super) fn roll(mid:Vec3,v:f32)->f32{
    if mid.x< -1000.{
        // Downhill barrel over the rail yards, then an inverted section.
        TAU*(-ramp(v,0.021,0.319)+0.5*ramp(v,0.356,0.571)+0.5*ramp(v,0.767,1.))
    }else if mid.x<720.{
        // A sequence of opposite walls on the switchbacks.
        PI*0.5*(-ramp(v,0.011,0.155)+2.*ramp(v,0.298,0.58)-ramp(v,0.801,0.993))
    }else if mid.x>2040.{
        -PI*0.5*(ramp(v,0.018,0.287)-ramp(v,0.656,0.988))
    }else{
        // Follow the wall of the Crown, then escape across the upper rim.
        -PI*(0.5*ramp(v,0.01,0.145)+0.5*ramp(v,0.394,0.557)-ramp(v,0.764,0.991))
    }
}

/// Roll only the raised route about its own centerline. The chassis, road
/// edges, telemetry, sparks and cameras all see the same frame. The path
/// coordinate used for guidance is continuous during the wall transition.
pub(super) fn twist(t:&Track,f:&routes::Fork,s:f32,lane:f32,mut r:Road)->Road{
    if lane*f.high<=0.{return r;}
    let ratio=(s-f.a)/f.len();
    let v=if t.reverse{1.-ratio}else{ratio};
    let theta=if t.at(f.a).p.z<900.{
        PI*0.5*(ramp(v,0.064,0.299)-ramp(v,0.688,0.939))
    }else{
        PI*(ramp(v,0.069,0.377)+ramp(v,0.623,0.938))
    }*f.high;
    let pivot=f.high*t.wall*0.5;
    let old=r.r;
    r.r=old*theta.cos()+r.u*theta.sin();
    r.u=r.r.cross(r.f);
    r.p+=(old-r.r)*pivot;
    r
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn optional_wall_and_ceiling_are_real_alternatives(){
        for rev in [false,true]{
            let t=Track::new(MERIDIAN,rev);
            let mut wall=0.;let mut ceiling=0.;
            for i in 0..t.points.len(){
                let s=t.step*i as f32;
                if i%200==0{
                    let p=t.frame(s);
                    println!("district {rev} {s:0.0} {:0.1?} sky {:0.2}",p.p,p.u.y);
                }
                let Some(f)=t.fork_at(s)else{continue};
                let hi=t.frame_at(s,f.high);
                let lo=t.frame_at(s,-f.high);
                assert!(lo.u.y>0.925);
                let pivot=f.high*t.wall*0.5;
                assert!(hi.pos(pivot,0.).distance(t.road(s,f.high).pos(pivot,0.))<0.008);
                if hi.u.y.abs()<0.28{wall+=t.step}
                if hi.u.y< -0.92{ceiling+=t.step}
                if hi.u.y<0.923{assert!(t.induction(s)>0.96);}
                if !rev&&i%80==0{
                    println!("rack {:0.0} {:?} top {:0.2}",s,hi.pos(pivot,0.),hi.u.y);
                }
            }
            assert!(wall>420.&&ceiling>260.);
        }
    }
}

