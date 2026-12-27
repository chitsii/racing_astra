//! Deployable aerofoils. Each side is a separate mirrored mechanical assembly
//! that pivots around the sill. The body transform also carries the foils
//! through a stunt, a replay seek or a close-up in photo mode.
use super::*;

impl Mesh{
    pub(crate) fn aero_pack(&mut self)->[Range<u32>;2]{
        std::array::from_fn(|idx|{
            let start=self.inds.len()as u32;
            let side=idx as f32*2.-1.;
            let p=|x:f32,y:f32,z:f32|vec3(x,y,z*side);
            let dark=mat(0x151c29,0,0,136,80);
            let silver=mat(0xc0cadb,0,0,183,70);
            let carbon=mat(0x2b3540,0,0,46,102);
            let body=mat(0x45556a,50,0,133,55);
            let light=mat(0x26eaff,51,0,48,78);
            let white=mat(0xd4f4ff,51,0,24,91);
            let amber=mat(0xff9139,51,0,36,97);
            let shade=alloy(0x333d4a);
            // Swept spar with segmented upper skins. The outboard sections
            // taper in both chord and thickness, leaving an open tip slot.
            let skin=|u:f32,v:f32,layer:f32|{
                let a=u/3.06;
                let x=0.845-a*1.74-v*(1.85-a*1.37);
                let y=a*a*0.171+v*0.039+layer*(0.074-0.042*a)+(0.112-a*0.082)*(v*3.14).sin();
                p(x,y,u)
            };
            for (j,(l,r)) in [(0.,0.361),(0.39,1.19),(1.231,2.17),(2.201,2.43),(2.471,3.06)].into_iter().enumerate(){
                for (k,(a,b)) in [(0.,0.071),(0.071,0.15),(0.15,0.32),(0.32,0.68),(0.68,0.83),(0.83,0.92),(0.92,1.)].into_iter().enumerate(){
                    let mat=match (j,k){
                        (_,0)=>silver,(_,1)=>dark,(3,_)=>silver,(0,_)=>dark,(_,5)=>carbon,(_,6)=>shade,_=>body
                    };
                    for d in [-1.,1.]{
                        let mut panel=[skin(l,a,d),skin(l,b,d),skin(r,b,d),skin(r,a,d)];
                        if side*d<0.{panel.reverse();}
                        self.quad(panel,if d>0.{mat}else{carbon});
                    }
                    for u in [l,r]{
                        self.quad([skin(u,a,-1.),skin(u,b,-1.),skin(u,b,1.),skin(u,a,1.)],dark);
                    }
                }
                for v in [0.,1.]{
                    self.quad([skin(l,v,-1.),skin(r,v,-1.),skin(r,v,1.),skin(l,v,1.)],dark);
                    if j!=0{
                        let x=Vec3::X*if v==0.{0.013}else{-0.013};
                        self.beam(skin(l,v,0.)+x,skin(r,v,0.)+x,0.034,0.044,if v==1.{light}else{white});
                    }
                }
                for blade in [l,r]{
                    self.beam(skin(blade,0.178,0.86),skin(blade,0.89,1.),0.035,0.043,carbon);
                }
            }
            for i in 0..5{
                let v=0.241+i as f32*0.073;
                self.beam(skin(0.552,v,1.11),skin(1.03,v,1.17),0.039,0.044,if i==0{white}else{dark});
            }
            for i in 0..3{
                let l=1.6+i as f32*0.138;
                self.quad([skin(l,0.195,1.13),skin(l+0.142,0.69,1.17),skin(l+0.248,0.69,1.17),skin(l+0.106,0.195,1.13)],silver);
            }
            // Articulated flap, root joint and brushed-metal turbine nacelle.
            self.beam(p(-0.236,-0.04,0.13),p(-0.821,0.123,2.47),0.106,0.113,shade);
            for i in [0.,1.,2.]{
                let x=0.39-i*0.532;
                self.cylinder(p(x-0.19,0.044,0.322),p(x+0.19,0.044,0.322),0.114,shade,14);
                self.cylinder(p(x-0.068,0.044,0.322),p(x+0.068,0.044,0.322),0.123,silver,14);
            }
            self.cube(p(-0.321,-0.033,0.112),vec3(1.688,0.205,0.28),dark);
            let engine=|x:f32|p(x,0.039,1.22);
            for (x,a,y,b,m) in [(0.466,0.002,0.25,0.118,silver),(0.25,0.118,0.148,0.134,carbon),
                (0.148,0.134,-0.428,0.185,body),(-0.428,0.187,-0.49,0.182,silver),(-0.49,0.18,-0.912,0.199,carbon),
                (-0.912,0.199,-1.064,0.174,silver),(-1.064,0.174,-1.239,0.156,body),(-1.239,0.157,-1.29,0.169,dark),
                (-1.29,0.169,-1.32,0.152,silver),(-1.32,0.152,-1.332,0.141,dark),(-1.332,0.141,-1.305,0.101,light),
                (-1.305,0.101,-1.298,0.071,carbon),(-1.298,0.071,-1.32,0.001,white)]{
                self.frustum(engine(x),engine(y),a,b,m,20);
            }
            for i in 0..8{
                let a=i as f32*0.7854;
                let r=p(0.,a.cos(),a.sin());
                self.beam(engine(-0.56)+r*0.187,engine(-0.90)+r*0.205,0.02,0.018,dark);
                self.beam(engine(-1.024)+r*0.18,engine(-1.08)+r*0.181,0.02,0.018,light);
            }
            let foot=skin(3.,0.39,0.55);
            for q in [-1.,1.]{
                let v=foot+p(0.,0.,q*0.031);
                let corner=[v+p(0.23,-0.052,0.),v+p(-0.12,0.54,0.206),v+p(-0.346,0.51,0.199),v+p(-0.27,-0.048,0.)];
                self.quad(corner,body);
                self.beam(corner[0],corner[1],0.043,0.03,light);
                self.beam(corner[1],corner[2],0.052,0.046,if side<0.{amber}else{white});
                self.beam(corner[2],corner[3],0.033,0.037,carbon);
            }
            start..self.inds.len()as u32
        })
    }
}
