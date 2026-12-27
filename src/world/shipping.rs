//! Shared geometry for the harbor simulation and ocean shading.
use glam::Vec2;

/// X, Z, bearing in degrees, length relative to 286 meters, paint.
pub(super) const BERTHS:[(f32,f32,f32,f32,u32);18]=[
        (735.,0.,90.,1.,0x112849),(1252.,1924.,-90.,1.16,0x214260),
        (-91.,1180.,91.,0.849,0x07535c),(-502.,0.,-94.,1.,0x892820),
        (2095.,1041.,-90.,0.84,0x044945),(-1181.,946.,90.,0.831,0x133762),
        (265.,-115.,0.,1.29,0x9d3319),(366.,172.,180.,1.06,0x153456),
        (1861.,652.,90.,1.07,0x2a4a49),(2256.,1408.,-84.,1.38,0x285379),
        (1483.,2160.,180.,1.14,0x226778),(977.,1648.,89.,1.63,0x114554),
        (-318.,1591.,0.,1.12,0x212a34),(-1404.,449.,-126.,1.38,0x812d2d),
        (665.,-921.,9.,1.6,0x145966),(748.,-546.,-28.,0.92,0x233543),
        (1351.,-639.,18.,1.18,0x503635),(-1770.,1172.,-97.,1.23,0x126564),
];

/// Store the scaled local X direction alongside each berth center. Only
/// water close to the camera needs the turbulent contact layer.
pub(crate) fn contacts(eye:[f32;2])->[[f32;4];8]{
    let mut rank=BERTHS.map(|(x,z,degrees,k,_)|{
        let (sin,cos)=degrees.to_radians().sin_cos();
        (Vec2::from_array(eye).distance(Vec2::new(x,z))-143.*k,[x,z,cos/k,sin/k])
    });
    rank.sort_unstable_by(|a,b|a.0.total_cmp(&b.0));
    std::array::from_fn(|i|rank[i].1)
}

/// Elevated flares have a fixed source on the outboard end of each derrick.
#[derive(Clone,Copy)]
pub(crate) struct Rig{
    pub x:f32,pub z:f32,pub angle:f32,pub scale:f32,pub paint:u32,
}
impl Rig{
    pub fn axes(self)->(glam::Vec3,glam::Vec3){
        let (s,c)=self.angle.to_radians().sin_cos();
        (glam::vec3(c,0.,s)*self.scale,glam::vec3(-s,0.,c)*self.scale)
    }
    pub fn point(self,x:f32,y:f32,z:f32)->glam::Vec3{
        let (a,b)=self.axes();
        glam::vec3(self.x,self.scale*y,self.z)+a*x+b*z
    }
    pub fn tip(self)->glam::Vec3{self.point(101.,91.82,-26.)}
}
pub(crate) const RIGS:[Rig;4]=[
    Rig{x:1553.,z:8.,angle:146.,scale:1.1,paint:0xf49016},
    Rig{x:716.,z:1678.,angle:53.,scale:0.857,paint:0xcf4625},
    Rig{x:-920.,z:1404.,angle:-41.,scale:1.36,paint:0xe9ac2c},
    Rig{x:2020.,z:-596.,angle:12.,scale:1.55,paint:0xd14d27},
];

/// Lens centers and breakwater headings.
pub(crate) const LIGHTS:[(f32,f32,f32,f32);5]=[
    (-794.,72.,1941.,12.),(-1251.,66.,1742.,-129.),(-526.,52.,1417.,91.),
    (336.,64.,1616.,175.),(2091.,74.,2024.,-12.)
];
