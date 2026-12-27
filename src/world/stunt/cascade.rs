//! Cascade. Each waterfall has a sculpted rock amphitheatre, a parabolic
//! path for the water, a pool in the DEM, and a wind-driven mist field.
use super::*;
mod basin;
mod falls;
mod bridge;
mod station;

#[derive(Copy,Clone)]
pub(crate) struct Fall{
    pub p:Vec2, pub angle:f32, pub span:f32, pub height:f32, pub velocity:f32,
}
impl Fall{
    const fn at(x:f32,z:f32,angle:f32,span:f32,height:f32,velocity:f32)->Self{
        Self{p:Vec2::new(x,z),angle,span,height,velocity}
    }
    pub fn heading(self)->Vec2{Vec2::from_angle(self.angle.to_radians())}
    pub fn throw_(self)->f32{self.velocity*(self.height*0.204).sqrt()}
    pub fn foot(self)->Vec2{self.p+self.heading()*self.throw_()}
}
pub(crate) const FALLS:[Fall;18]=[
    Fall::at(284.,-199.,116.,120.,142.,8.4),
    Fall::at(587.,-249.,103.,304.,239.,9.6),
    Fall::at(753.,-36.,180.,16.,144.,5.3),
    Fall::at(962.,-264.,86.,196.,169.,10.9),
    Fall::at(1194.,231.,-131.,209.,127.,8.5),
    Fall::at(1592.,-209.,143.,270.,281.,10.4),
    Fall::at(1892.,509.,-156.,263.,149.,9.2),
    Fall::at(1844.,886.,188.,221.,175.,6.4),
    Fall::at(1344.,1211.,-24.,351.,278.,12.4),
    Fall::at(1650.,2101.,-106.,343.,232.,11.1),
    Fall::at(902.,1512.,50.,333.,255.,12.9),
    Fall::at(654.,2139.,-56.,214.,152.,11.9),
    Fall::at(134.,1033.,64.,335.,223.,14.2),
    Fall::at(-447.,1503.,57.,275.,286.,13.2),
    Fall::at(-1199.,1968.,-58.,340.,235.,11.),
    Fall::at(-1340.,856.,32.,314.,279.,8.4),
    Fall::at(-824.,609.,159.,220.,184.,11.9),
    Fall::at(-173.,232.,-123.,191.,136.,9.1),
];
pub(super) fn make(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>)->Result<()>{
    land::mountains(t,m,rng);
    let floor=basin::Basin::new(t);
    floor.build(m,rng);
    bridge::build(t,m);
    station::build(t,m,rng,motion);
    for (i,&fall) in FALLS.iter().enumerate(){
        falls::sculpt(m,&floor,fall,i,rng);
    }
    for &j in &t.features.jumps{sky::launch(t,m,j);}
    Ok(())
}

impl Fall{
    /// Closest sample on the airborne sheet and the distance to its plume.
    /// Span is measured across the stream, and throw increases with √drop.
    pub(crate) fn spray_origin(self,at:Vec3)->Vec3{
        let along=self.heading().perp();
        let q=(at.xz()-self.p).dot(along).clamp(-self.span*0.52,self.span*0.52);
        let h=at.y.clamp(1.,self.height);
        let z=self.velocity*((self.height-h)*0.204).sqrt();
        crate::track::lift(self.p+along*q+self.heading()*z,h)
    }
    fn moisture(self,at:Vec3)->f32{
        if at.xz().distance_squared(self.p)>(self.span*0.52+274.).powi(2){return 0.}
        let to=self.spray_origin(at)-at;
        let radius=94.+self.span.min(268.)*0.263;
        let reach=1.-smooth(15.,radius,to.length());
        reach*(0.65+0.28*(1.-at.y/self.height).clamp(0.,1.))
    }
}

pub(crate) fn mist(at:Vec3)->f32{
    FALLS.into_iter().map(|f|f.moisture(at)).fold(0.,f32::max)
}
