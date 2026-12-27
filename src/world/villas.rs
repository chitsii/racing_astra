//! Low-rise architecture. All dimensions are in metres and doors, shutters,
//! balconies and eaves line up with the storey grid even on sloping sites.
use super::*;

pub(super) struct House {
    pub at:Vec3, pub w:f32, pub d:f32, pub floors:usize, pub wall:u32,
    pub tiles:u32, pub ridge:bool, pub distance:f32,
}
impl House{
    pub fn build(&self,m:&mut Mesh,rng:&mut Rng){
        let Self{at,w,d,floors,wall,tiles,ridge,distance}=*self;
        let x=Vec3::X;let z=Vec3::Z;let y=Vec3::Y;
        let h=floors as f32*3.12;
        let roof=at+y*h;
        let stucco=mat(if ridge{rng.pick(&[0xe3ded0,0xc6b699,0xc6c0b3,0xf0e8df])}else{wall},32,ridge as u8,3,182);
        let coping=mat(if ridge{0x503327}else{0xeee2c8},32,0,0,170);
        let frames=if ridge{flat(0x463128)}else{flat(rng.pick(&[0x3a4231,0xf4e4cd,0x7b6549]))};
        let shutter=if ridge{0x53311c}else{rng.pick(&[0x255f56,0x283c46,0x526244,0x355368,0x743331,0x4d6856])};
        let slats=mat(shutter,35,ridge as u8,6,146);
        let drain=mat(if ridge{0x4a413f}else{0x726457},0,0,121,130);
        let iron=alloy(if ridge{0x473329}else{0x2e3943});
        let tile=mat(if ridge{rng.pick(&[0x344050,0x42414a,0x5f5b5b])}else{tiles},33,ridge as u8,12,134);
        m.cube(at+y*(h*0.5-3.),vec3(w,h+6.,d),stucco);
        m.cube(at-y*3.,vec3(w+0.32,6.38,d+0.32),surface(2,0xb9b2a5));
        let peak=if ridge{rng.range(2.13,3.2)}else{rng.range(1.45,2.31)};
        let eave=if ridge{1.05}else{0.58};
        let cap=roof+y*peak;
        for side in [-1.,1.] {
            let edge=roof+z*side*(d*0.5+eave)-y*0.24;
            let slope=(edge-cap)*0.5;
            let normal=(slope.cross(x)*side).normalize_or_zero();
            m.obb((edge+cap)*0.5,x*(w*0.5+eave),normal*0.132,slope,tile);
            let wall_x=x*w*0.5*side;
            m.face([roof+wall_x-z*d*0.5,roof+wall_x+z*d*0.5,cap+wall_x,cap+wall_x],x*side,stucco,1.,1.);
            m.beam(edge-y*0.138-x*(w*0.5+eave),edge-y*0.138+x*(w*0.5+eave),0.175,0.132,drain);
            let corner=roof+x*side*(w*0.5-0.16)+z*side*(d*0.5+0.084);
            m.cylinder(corner-y*(h+2.),corner-y*0.27,0.063,drain,6);
            m.beam(corner-y*0.27,corner+z*eave*side-y*0.38,0.113,0.11,drain);
            if ridge {
                for idx in [-1.,1.]{
                    let end=edge+x*idx*(w*0.5+eave);
                    m.beam(end-y*0.195,cap+x*idx*(w*0.5+eave)-y*0.201,0.166,0.217,frames);
                    m.beam(end-x*idx*0.12,cap+x*idx*(w*0.5+eave-0.12),0.21,0.29,tile);
                }
                let finish=cap+x*(w*0.5+eave)*side;
                m.obb(finish+y*0.18,x*0.171,y*0.251,z*0.18,drain);
            }
        }
        m.cylinder(cap-x*(w*0.5+eave),cap+x*(w*0.5+eave),if ridge{0.229}else{0.167},tile,8);
        if !ridge&&rng.chance(0.88){
            let a=roof+x*w*rng.range(-0.39,0.39)+z*rng.range(-0.26,0.26)*d;
            m.cube(a+y*(peak*0.56+0.33),vec3(0.85,peak+1.,0.81),stucco);
            m.cube(a+y*(peak*1.06+0.79),vec3(1.09,0.185,1.09),coping);
            m.cube(a+y*(peak*1.06+0.97),vec3(0.718,0.32,0.737),flat(0x302826));
            m.cube(a+y*(peak*1.06+1.18),vec3(1.04,0.183,1.02),tile);
        }
        for i in 1..=floors{
            let floor=at+y*(i as f32*3.12-0.22);
            let span=if i==floors||ridge{0.24}else{0.129};
            m.cube(floor,vec3(w+span*1.64,span,d+span*1.64),coping);
        }
        m.end(DETAIL,1310.);
        for (axis,normal,span,depth) in [(x,z,w,d),(z,-x,d,w)]{
            let count=if ridge{(span/2.72).round()}else{(span/3.53).round()}as i32;
            let count=count.max(2);
            let pitch=span/count as f32;
            for side in [-1.,1.]{
                let n=normal*side;
                let a=axis*side;
                let center=at+n*(depth*0.5+0.037);
                let veranda=axis==x&&(ridge||rng.chance(0.435));
                let door=if ridge{0x40312a}else{shutter};
                for i in 0..=count{
                    if ridge || i==0||i==count{
                        let p=center+a*(i as f32*pitch-0.5*span);
                        m.obb(p+y*h*0.5,a*0.115,y*(h*0.5+0.18),n*0.123,coping);
                    }
                }
                for level in 0..floors{
                    let floor=center+y*(level as f32*3.12);
                    let terrace=veranda&&level!=0;
                    let half=if ridge{pitch*0.43}else{0.679};
                    for i in 0..count{
                        let p=floor+a*((i as f32+0.5)*pitch-0.5*span);
                        let entry=i==count/2&&level==0&&axis==x;
                        let tall=terrace||entry||ridge;
                        let span_y=if tall{1.125}else{0.78};
                        let c=p+y*(2.43-span_y);
                        let trim=if entry{mat(door,35,2,21,118)}else{
                            mat(if ridge{0xbba77a}else{0x445865},34,ridge as u8,55,rng.range(31.,164.)as u8)
                        };
                        m.panel(c,n.cross(y)*half,y*span_y,trim);
                        let sill=c-y*(span_y+0.063);
                        m.obb(sill+n*0.038,a*(half+0.111),y*0.064,n*0.191,coping);
                        m.obb(c+y*(span_y+0.067),a*(half+0.112),y*0.068,n*0.112,coping);
                        if !ridge&&!entry && pitch>2.89{
                            for dir in [-1.,1.]{
                                let pane=c+a*(half+0.437)*dir+n*0.052;
                                m.panel(pane,a*0.32,y*span_y,slats);
                            }
                        }
                        if entry && distance<128.{
                            m.obb(c+n*0.083,a*0.757,y*1.141,n*0.059,frames);
                            m.panel(c+n*0.159,a*0.676,y*1.074,trim);
                            m.obb(c+a*0.537+n*0.202,a*0.031,y*0.205,n*0.039,alloy(0xc38f3e));
                            let canopy=p+y*2.612+n*0.676;
                            m.obb(canopy,a*1.474,y*0.096,n*0.83+y*0.036,tile);
                            for j in [-1.,1.]{
                                let loc=p+y*1.193+a*j*1.273+n*1.314;
                                m.obb(loc,a*0.075,y*1.375,n*0.075,frames);
                            }
                        }
                    }
                    if terrace{
                        let width=span*0.464;
                        let walk=floor+n*0.641+y*0.123;
                        m.obb(walk,a*width,y*0.119,n*0.796,coping);
                        let rail=walk+n*0.721;
                        m.obb(rail+y*1.104,a*width,y*0.047,n*0.046,iron);
                        m.obb(rail+y*0.432,a*width,y*0.024,n*0.039,iron);
                        let spacing=if distance<86.{0.24}else{0.64};
                        let bars=(width*2./spacing).ceil()as i32;
                        for j in 0..=bars{
                            let pos=rail+a*((j as f32/bars as f32*2.-1.)*width);
                            m.panel(pos+y*0.614,a*0.026,y*0.481,iron);
                        }
                        for s in [-1.,1.]{
                            let corner=walk+a*(width-0.063)*s;
                            m.obb(corner+n*0.718+y*0.58,a*0.063,y*0.535,n*0.062,iron);
                            m.obb(corner+y*1.104,a*0.043,y*0.048,n*0.765,iron);
                        }
                        if !ridge&&distance<98.&&rng.chance(0.6){
                            let awning=rng.pick(&[0xa93814,0x17716f,0x2d5486,0xcf8c20]);
                            for j in 0..16{
                                let p=floor+a*width*((j as f32+0.5)/8.-1.)+n*0.913+y*2.45;
                                let paint=flat(if j%2==0{awning}else{0xffeed0});
                                m.panel(p,a*(width/16.),n*0.926-y*0.235,paint);
                                m.panel(p+n*0.926-y*0.358,a*(width/16.),y*0.123,paint);
                            }
                        }
                    }
                }
            }
        }
        m.end(DETAIL,565.);
    }
}
