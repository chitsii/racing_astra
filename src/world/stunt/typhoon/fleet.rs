use super::*;

/// Local frame has its zero at the midpoint of the load waterline.
/// Bow is positive X. Everything, including containers, rocks with the hull.
#[derive(Clone,Copy)]
struct Ship{
    mid:Vec3, x:Vec3, z:Vec3, k:f32, paint:u32,
}
impl Ship{
    fn p(self,x:f32,y:f32,z:f32)->Vec3{
        self.mid+(self.x*x+Vec3::Y*y+self.z*z)*self.k
    }
    fn box_(self,m:&mut Mesh,x:f32,y:f32,z:f32,w:f32,h:f32,d:f32,material:Material){
        m.obb(self.p(x,y,z),self.x*(w*0.5*self.k),Vec3::Y*(h*0.5*self.k),self.z*(d*0.5*self.k),material);
    }
    fn hull(self,m:&mut Mesh){
        let wall=enamel(self.paint);
        let oxide=iron(0xac3023);
        let waterline=enamel(0xebe7ce);
        let deck=grip(WATERLINE);
        let section=|i:usize,j:usize|{
            let u=i as f32/88.;
            let bow=smooth(0.727,1.04,u);
            let stern=1.-smooth(-0.072,0.154,u);
            let (height,stretch,rim)=[(-9.6,-21.,0.728),(-1.,-12.,0.878),(2.16,-8.,0.915),(2.62,-7.,0.935),
                (11.69,-1.,1.),(13.01,0.,1.),(13.47,0.,1.006)][j];
            let v=smooth(0.76,1.,u);
            let nose=(1.-(0.49+0.51*rim)*bow).max(0.)*(1.-v*0.91);
            let w=21.86*rim*(1.-0.32*stern)*nose;
            let x=(u-0.5)*286.+stretch*(bow-0.43*stern);
            let sheer=(6.7*bow+3.82*stern)*smooth(1.4,12.,height);
            vec3(x,height+sheer,w)
        };
        let pt=|v:Vec3,h:f32|self.p(v.x,v.y,v.z*h);
        for i in 0..88{
            let a=section(i,6);let b=section(i+1,6);
            m.face([pt(a,-1.),pt(b,-1.),pt(b,1.),pt(a,1.)],Vec3::Y,deck,1.,1.);
            for j in 0..6{
                let a=section(i,j);let b=section(i+1,j);
                let c=section(i+1,j+1);let d=section(i,j+1);
                let coat=match j{0|1=>oxide,2|5=>waterline,_=>wall};
                for side in [-1.,1.]{
                    let p=[pt(a,side),pt(b,side),pt(c,side),pt(d,side)];
                    let n=(p[1]-p[0]).cross(p[3]-p[0]).normalize_or_zero()*side;
                    m.face(p,n,coat,1.,1.);
                }
                if i==0{m.quad([pt(a,-1.),pt(a,1.),pt(d,1.),pt(d,-1.)],coat);}
                if i==87{m.quad([pt(b,-1.),pt(b,1.),pt(c,1.),pt(c,-1.)],coat);}
            }
            if i%2==0{
                for side in [-1.,1.]{
                    let v=pt(a,side);
                    let w=pt(section(i+2,6),side);
                    m.beam(v,w,0.397,0.41,iron(INK));
                    let k=Vec3::Y*(1.38*self.k);
                    m.beam(v,v+k,0.13,0.12,waterline);
                    m.beam(v+k,w+k,0.1,0.12,waterline);
                    if i%8==0{
                        m.beam(v+k,w+k,0.21,0.22,led(0xffdf8a,2));
                    }
                }
            }
        }
        for s in [-1.,1.]{
            for x in [-77.,59.]{
                let p=self.p(x,9.57,21.94*s);
                m.panel(p,self.x*self.k*9.56*s,Vec3::Y*self.k*2.41,video(74));
            }
            for i in 0..8{
                let p=self.p(112.+i as f32*0.57,3.4+i as f32*0.97,19.7*s);
                m.beam(p,p+self.x*0.92,0.2,0.141,enamel(CREAM));
            }
            for i in 0..4{
                let drum=self.p(107.+i as f32*5.6,15.+i as f32*0.71,6.2*s);
                m.cylinder(drum,drum+Vec3::Y*2.,1.46,iron(INK),12);
                m.frustum(drum+Vec3::Y*1.92,drum+Vec3::Y*2.13,1.96,0.04,iron(0x754432),12);
            }
        }
        self.box_(m,110.,15.1,0.,10.,1.5,22.,iron(WATERLINE));
        for end in [-1.,1.]{
            let mast=self.p(end*131.,16.,0.);
            m.frustum(mast,mast+Vec3::Y*14.,0.34,0.156,enamel(CREAM),10);
            m.beam(mast+Vec3::Y*9.-self.z*2.,mast+Vec3::Y*9.+self.z*2.,0.29,0.29,enamel(CREAM));
            m.cylinder(mast+Vec3::Y*14.,mast+Vec3::Y*14.82,0.286,lamp(ORANGE),8);
        }
    }
    fn load(self,m:&mut Mesh,rng:&mut Rng){
        const N:usize=14;
        const W:usize=15;
        let blocks:[[usize;W];N]=std::array::from_fn(|i|{
            let cap=if i<3{7}else if i>11{4}else{5};
            let base=cap-rng.next()as usize%3;
            std::array::from_fn(|j|{
                if i==N-1&&(j<2||j>=W-2){return 0}
                base+usize::from(rng.chance(0.41))
            })
        });
        for i in 0..N{
            let v= -77.94+(i as f32)*12.69;
            self.box_(m,v,14.01,0.,12.48,1.6,38.7,grip(0x545765));
            for (j,&count) in blocks[i].iter().enumerate(){
                for k in 0..count{
                    let p=self.p(v,16.04+k as f32*2.63,(j as f32-7.)*2.51);
                    let x=self.x*6.1*self.k;
                    let z=self.z*1.216*self.k;
                    let y=Vec3::Y*1.291*self.k;
                    let color=rng.pick(&STACKS);
                    let visible=[j==0||blocks[i][j-1]<=k,j==W-1||blocks[i][j+1]<=k];
                    let ends=[i==0||blocks[i-1][j]<=k,i==N-1||blocks[i+1][j]<=k];
                    intermodal(m,p,x,y,z,color,k+1==count,visible,ends);
                }
            }
            if i%2==0{
                for s in [-1.,1.]{
                    let post=self.p(v-6.25,13.52,s*19.67);
                    m.beam(post,post+Vec3::Y*9.6,0.43,0.37,iron(0x46576b));
                    m.beam(post+Vec3::Y*7.1,post+Vec3::Y*9.5-self.z*3.24*s,0.25,0.41,iron(CREAM));
                }
            }
        }
    }
}

impl Ship{
    fn wheelhouse(self,m:&mut Mesh){
        let ivory=enamel(CREAM);let dark=iron(INK);let red=enamel(RUST);
        let deck=grip(0x778589);
        self.box_(m,-101.,16.,0.,29.1,5.41,32.84,iron(0xb19985));
        // The first four levels step back towards the bridge.
        for j in 0..5{
            let y=19.87+3.42*j as f32;
            let cap=j==4;
            let w=if cap{37.}else{32.4-j as f32*1.93};
            let length=if cap{14.25}else{21.77-j as f32*1.13};
            self.box_(m,-98.,y,0.,length,3.39,w,ivory);
            self.box_(m,-98.,y+1.72,0.,length+1.37,0.38,w+2.,deck);
            for s in [-1.,1.]{
                let pane=if cap{glass(0x6badbd)}else{glass(0x1e3e4b)};
                let h=if cap{1.96}else{1.21};
                let dx=if cap{4}else{3};
                let z=w*0.5*s;
                for i in -dx..=dx{
                    self.box_(m,-98.+i as f32*length/(dx as f32*2.+1.),y+0.31,z,length/10.4,h,0.095,pane);
                }
                let dz=if cap{8}else{6};
                for i in -dz..=dz{
                    let win=if !cap&&(i*4+j*9)%11==1{led(0xffb354,2)}else{pane};
                    self.box_(m,-98.+length*0.5*s,y+0.36,i as f32*w/(dz as f32*2.+1.),0.08,h,w/20.,win);
                }
                if cap||j==1{
                    let corner=self.p(-98.+length*0.5+0.37,y+1.89,z);
                    rail(m,corner,corner-self.x*self.k*length,1.11,2.76,ivory);
                }
            }
        }
        for s in [-1.,1.]{
            self.box_(m,-98.2,32.92,19.21*s,4.1,1.18,1.49,ivory);
            self.box_(m,-98.,33.14,19.98*s,1.8,0.64,0.17,lamp(if s>0.{0x21fb82}else{0xff1b12}));
            let boat=self.p(-110.,23.,s*17.);
            m.cylinder(boat-self.x*3.8,boat+self.x*3.8,1.71,red,12);
            for d in [-1.,1.]{
                m.frustum(boat+self.x*3.8*d,boat+self.x*5.6*d,1.72,0.07,enamel(0xef7916),12);
                m.beam(boat+self.x*3.6*d,self.p(-110.+3.6*d,27.,s*13.),0.283,0.26,ivory);
            }
        }
        self.box_(m,-116.,25.,0.,8.,24.,12.,dark);
        self.box_(m,-116.,32.,0.,8.13,6.8,12.1,enamel(SIGNAL));
        for side in [-1.,1.]{
            let funnel=self.p(-116.,37.,side*2.78);
            m.cylinder(funnel,funnel+Vec3::Y*2.65,1.87,dark,12);
            m.cylinder(funnel+Vec3::Y*2.57,funnel+Vec3::Y*2.78,2.055,ivory,12);
        }
        let mast=self.p(-98.,35.19,0.);
        m.frustum(mast,mast+Vec3::Y*18.25,0.75,0.164,ivory,12);
        for j in 1..6{
            let p=mast+Vec3::Y*j as f32*2.91;
            let width=7.9-j as f32;
            m.beam(p-self.z*width,p+self.z*width,0.26,0.22,ivory);
            for sign in [-1.,1.]{
                let a=p+self.z*sign*(width-0.193);
                m.beam(a,a+Vec3::Y*1.395,0.082,0.09,dark);
                if j==2||j==5{m.beam(a+Vec3::Y*1.38,a+Vec3::Y*1.81,0.211,0.221,lamp(ORANGE));}
            }
        }
        m.cylinder(mast+Vec3::Y*18.,mast+Vec3::Y*18.94,0.264,lamp(0xff5d1b),11);
    }
}

pub(super) fn populate(m:&mut Mesh,motion:&mut Vec<Motion>,rng:&mut Rng){
    for (x,z,degrees,scale,color) in crate::world::shipping::BERTHS{
        let axis=lift(Vec2::from_angle(degrees*TAU/360.),0.);
        let ship=Ship{mid:vec3(x,0.,z),x:axis,z:axis.cross(Vec3::Y),k:scale,paint:color};
        let id=(FX_ID+motion.len())as u32;
        ship.hull(m);ship.wheelhouse(m);
        m.end_at(ROAD,0.,3100.,id);
        ship.load(m,rng);
        m.end_at(ROAD,0.,2850.,id);
        motion.push(Motion::Mooring{center:ship.mid,axis,period:rng.range(8.87,14.71),phase:TAU*rng.unit(),heave:rng.range(0.56,1.23)});
    }
}
