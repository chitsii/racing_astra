use super::*;
mod freight;

pub(super) fn build(m:&mut Mesh,motion:&mut Vec<Motion>,rng:&mut Rng){
    let white=enamel(0xdfdcd2);
    let dock=|x:f32,z:f32,angle:f32,h:f32|Dock::new(x,z,angle,h);
    // Raised terminal decks. At sea level the black fender piles frame the
    // service roads, up on the deck the corners of the containers do.
    let start=dock(137.,0.,0.,6.32);
    for s in [-1.,1.]{
        start.pier(m,rng,0.,s*45.,460.,48.,true);
        start.yard(m,rng,-216.,s*60.8,32,4,8);
        start.yard(m,rng,-216.,s*39.8,32,3,5);
    }
    for i in 0..4{
        let x= -171.+135.*i as f32;
        let sign=if i%2==0{1.}else{-1.};
        start.bridge(m,motion,rng,x,sign,if i%2==0{0xf05b17}else{0xf17e20},62.);
    }
    let inner=dock(648.,440.,0.,7.7);
    inner.pier(m,rng,0.,0.,1242.,289.,false);
    for i in 0..9{
        inner.yard(m,rng,-589.,-109.+i as f32*26.,87,7,rng_extent(i));
    }
    for i in 0..7{
        inner.unloader(m,motion,rng,-490.+157.*i as f32,1.,if i%2==0{0x1496b0}else{0xe76819},51.);
    }
    let rear=dock(252.,-349.,0.,5.83);
    rear.pier(m,rng,0.,0.,1650.,217.,false);
    for i in 0..7{
        rear.yard(m,rng,-761.,-89.+i as f32*29.,117,7,rng_extent(i));
    }
    for i in 0..10{
        rear.unloader(m,motion,rng,-706.+148.*i as f32,1.,if i%2==0{0x126975}else{0x0e8489},68.);
    }
    // In both divided sectors the cranes only span the quick lane. A load
    // can be seen traversing the roof when viewed from the cable bridge.
    for (x,z,theta,paint,sign) in [(2021.,1044.,90.,0x12959a,1.),(-1123.,981.,-90.,0xe2561a,1.)]{
        let d=dock(x,z,theta,6.31);
        d.pier(m,rng,0.,sign*58.,533.,142.,true);
        d.pier(m,rng,0.,-32.,440.,28.,true);
        d.yard(m,rng,-197.,-42.,30,3,8);
        d.yard(m,rng,-244.,44.,37,5,7);
        d.yard(m,rng,-224.,75.,34,5,9);
        d.yard(m,rng,-238.,110.,35,7,5);
        for i in 0..4{
            d.bridge(m,motion,rng,-156.+104.*i as f32,sign,paint,55.6+6.18*(i%2)as f32);
        }
        for x in [-259.,259.]{
            d.box_(m,x,6.,95.,2.,12.,51.,white);
        }
    }
    let south=dock(237.,2028.,0.,5.78);
    south.pier(m,rng,0.,0.,837.,152.,false);
    for i in 0..5{
        south.yard(m,rng,-376.,-49.+23.*i as f32,58,5,4+i%4);
    }
    for i in 0..4{
        south.unloader(m,motion,rng,-318.+217.*i as f32,-1.,0xe63122,64.);
    }
    freight::operations(m,rng);
    for (x,z,b,n) in [(-1059.,1986.,-3.,6),(-1410.,1371.,-91.,4),(1682.,767.,89.,6),(178.,1363.,7.,4)]{
        dock(x,z,b,5.9).tankage(m,rng,n);
    }
}
fn rng_extent(i:usize)->usize{[6,4,9,5,7,2,7,4,5][i%9]}

#[derive(Clone,Copy)]
struct Dock{p:Vec3,x:Vec3,z:Vec3}
impl Dock{
    fn new(x:f32,z:f32,angle:f32,height:f32)->Self{
        let xaxis=lift(Vec2::from_angle(angle*(TAU/360.)),0.);
        Self{p:vec3(x,height,z),x:xaxis,z:xaxis.cross(Vec3::Y)}
    }
    fn pos(self,x:f32,y:f32,z:f32)->Vec3{self.p+self.x*x+Vec3::Y*y+self.z*z}
    fn box_(self,m:&mut Mesh,x:f32,y:f32,z:f32,w:f32,h:f32,d:f32,mat:Material){
        m.obb(self.pos(x,y,z),self.x*w*0.5,Vec3::Y*h*0.5,self.z*d*0.5,mat);
    }
    fn pier(self,m:&mut Mesh,rng:&mut Rng,x:f32,z:f32,w:f32,d:f32,near:bool){
        let black=iron(INK);
        let panel=riprap(0xd7d9d7);
        let fascia=enamel(SIGNAL);
        let cells=(w/60.).round().max(1.)as usize;
        let step=w/cells as f32;
        for i in 0..cells{
            let x=x-w*0.5+step*(i as f32+0.5);
            self.box_(m,x,-10.,z,step,18.01,d,panel);
            self.box_(m,x,-0.517,z,step,1.16,d+1.28,grip(0xb5b2a2));
            for sign in [-1.,1.]{
                let side=z+d*0.5*sign;
                self.box_(m,x,-0.83,side,step,0.47,1.83,black);
                self.box_(m,x,0.06,side-sign*0.48,step,0.116,0.27,fascia);
                for j in 0..5{
                    let offset=x+step*((j as f32+0.5)/5.-0.5);
                    let p=self.pos(offset,-7.,side+sign*0.52);
                    m.cylinder(p,p+Vec3::Y*7.5,0.634,black,10);
                    m.frustum(p+Vec3::Y*7.46,p+Vec3::Y*7.61,0.64,0.011,fascia,10);
                    if j%2==0{
                        self.box_(m,offset,-2.71,side+sign*0.93,2.71,4.36,0.94,black);
                        for s in [-1.,1.]{
                            self.box_(m,offset+0.69*s,-2.8,side+sign*1.424,0.41,3.48,0.095,fascia);
                        }
                    }
                }
                if !near&&rng.chance(0.663){
                    let foot=self.pos(x,0.,side-sign*3.);
                    let high=foot+Vec3::Y*rng.range(27.,48.);
                    m.frustum(foot,high,0.51,0.275,black,8);
                    for s in [-1.,1.]{
                        m.obb(high+self.z*s*2.611,self.z*2.7,Vec3::Y*0.49,self.x*0.633,black);
                        for q in 0..4{
                            m.obb(high+self.z*s*(q as f32+1.)-Vec3::Y*0.53,self.z*0.39,Vec3::Y*0.166,self.x*0.587,lamp(CREAM));
                        }
                    }
                }
            }
            m.end(ROAD,2290.);
        }
    }
    fn yard(self,m:&mut Mesh,rng:&mut Rng,start:f32,z:f32,n:usize,w:usize,height:usize){
        let pile:Vec<Vec<usize>>=(0..n).map(|_|{
            let cap=height.saturating_sub(rng.next()as usize%4);
            (0..w).map(|_|cap+usize::from(rng.chance(0.37))).collect()
        }).collect();
        for (i,row) in pile.iter().enumerate(){
            let x=start+6.33+i as f32*12.83;
            for (j,&h) in row.iter().enumerate(){
                let z=z+(j as f32-0.5*(w-1)as f32)*2.53;
                for k in 0..h{
                    let p=self.pos(x,1.379+k as f32*2.627,z);
                    let side=[j==0||row[j-1]<=k,j+1==w||row[j+1]<=k];
                    let ends=[i==0||pile[i-1][j]<=k,i+1==n||pile[i+1][j]<=k];
                    intermodal(m,p,self.x*6.35,Vec3::Y*1.302,self.z*1.249,rng.pick(&STACKS),k+1==h,side,ends);
                }
            }
            if i%12==11{m.end(ROAD,1830.);}
        }
        m.end(ROAD,1830.);
    }
    fn bridge(self,m:&mut Mesh,motion:&mut Vec<Motion>,rng:&mut Rng,x:f32,sign:f32,paint:u32,h:f32){
        let frame=Dock{p:self.pos(x,0.,0.),x:self.x*sign,z:self.z*sign};
        frame.crane(m,motion,rng,paint,h,true);
    }
    fn unloader(self,m:&mut Mesh,motion:&mut Vec<Motion>,rng:&mut Rng,x:f32,sign:f32,paint:u32,h:f32){
        let frame=Dock{p:self.pos(x,0.,33.*sign),x:self.x*sign,z:self.z*sign};
        frame.crane(m,motion,rng,paint,h,false);
    }
}

impl Dock{
    fn crane(self,m:&mut Mesh,motion:&mut Vec<Motion>,rng:&mut Rng,color:u32,h:f32,primary:bool){
        let main=enamel(color);
        let deep=iron(0x232735);
        let cream=enamel(0xffe7c1);
        let yellow=enamel(SIGNAL);
        let deck=grip(0x78838b);
        let hot=lamp(SIGNAL);
        let tube=iron(0x53566a);
        let y=Vec3::Y;
        let long=if primary{106.}else{158.};
        let back=if primary{-49.}else{-74.};
        let wide=if primary{29.}else{36.};
        let travel=(long-back)*0.5;
        let mid=(long+back)*0.5;
        for face in [-1.,1.]{
            let x=face*6.24;
            for side in [-1.,1.]{
                let p=self.pos(face*12.,1.,wide*side);
                let wheel=self.pos(face*9.1,6.2,wide*side);
                let knee=self.pos(face*8.,h*0.61,wide*side);
                let cap=self.pos(x,h,wide*side);
                self.box_(m,face*10.32,4.62,wide*side,14.31,3.06,4.06,main);
                for j in -2..=2{
                    let axis=p+self.x*(j as f32*2.42);
                    m.cylinder(axis-self.z*1.91,axis+self.z*1.91,1.41,deep,9);
                    for q in [-1.,1.]{
                        let hub=axis+self.z*q*1.93;
                        m.frustum(hub,hub+self.z*q*0.164,0.794,0.052,tube,9);
                    }
                }
                m.beam(wheel,knee,3.91,3.82,main);
                m.beam(knee,cap,3.91,3.82,main);
                m.beam(wheel,cap-self.z*side*3.,1.43,1.52,main);
                m.beam(knee,cap-self.z*side*17.,2.01,2.17,main);
                m.beam(knee,cap-self.x*face*12.,1.09,1.24,main);
                m.beam(wheel+self.x*face*2.,knee+self.x*face*1.77,0.43,0.48,cream);
                for j in 1..=4{
                    let a=wheel.lerp(knee,j as f32*0.21);
                    m.obb(a,self.x*2.16,self.z*2.13,y*0.56,if j==4{yellow}else{deep});
                }
                let mast=self.pos(x,h+47.,wide*0.83);
                m.beam(cap,mast,2.57,2.61,main);
                m.beam(cap,mast-y*14.,0.925,0.91,main);
                if side>0.{
                    for d in [back, -9.,long*0.58,long*0.97]{
                        let tip=self.pos(x,h+4.26,d);
                        m.cylinder(mast,tip,0.173,tube,7);
                        m.cylinder(mast-y*5.43,tip-self.z*4.1,0.138,deep,7);
                    }
                    m.frustum(mast,mast+y*3.1,0.284,0.16,deep,7);
                    m.beam(mast+y*3.1,mast+y*4.02,0.325,0.349,lamp(0xff2706));
                }
            }
            self.box_(m,x,h,mid,2.58,4.79,travel*2.,main);
            self.box_(m,x,h-2.32,mid,2.93,0.48,travel*2.+0.57,deep);
            self.box_(m,x,h+2.38,mid,3.2,0.41,travel*2.,deck);
            self.box_(m,x+face*1.29,h+1.51,mid,0.17,0.439,travel*2.,cream);
            self.box_(m,x,h-2.63,mid,0.36,0.325,travel*2.,lamp(0xffe4a7));
            let a=self.pos(x+face*1.41,h+2.58,back);
            let b=self.pos(x+face*1.41,h+2.58,long);
            if primary{
                rail(m,a,b,1.41,3.8,yellow);
                for j in 0..11{
                    let p=a.lerp(b,(j as f32+0.5)/11.);
                    m.obb(p-y*2.7,self.x*0.25,self.z*0.51,y*0.43,hot);
                }
            }
            let sign=self.pos(x+face*1.69,h-0.24,0.);
            m.obb(sign,self.x*0.24,y*2.22,self.z*9.66,deep);
            m.panel(sign+self.x*face*0.25,-self.z*face*9.46,y*2.11,video(if primary{74}else{68}));
        }
        for side in [-1.,1.]{
            self.box_(m,0.,h*0.58,side*wide,19.2,2.02,3.15,main);
            self.box_(m,0.,h-1.3,side*wide,17.82,2.91,3.53,main);
        }
        self.box_(m,0.,h+47.,wide*0.83,15.,2.,3.7,main);
        self.box_(m,0.,h+48.26,wide*0.83,16.,0.575,4.33,cream);
        self.box_(m,0.,h+8.,back+15.,18.,11.13,22.,ridges(0xe7eded));
        self.box_(m,0.,h+13.72,back+15.,19.21,1.,23.12,main);
        for i in -2..=2{
            self.box_(m,3.67*i as f32,h+9.,back+26.11,3.21,3.28,0.361,glass(0x6192a8));
        }
        let n=if primary{18}else{23};
        for i in 0..=n{
            let q=back+i as f32*(long-back)/n as f32;
            self.box_(m,0.,h+1.31,q,13.,1.,1.153,main);
            if i%2==0{
                self.box_(m,0.,h+0.616,q,4.,0.561,1.26,led(CREAM,4));
            }
        }
        self.box_(m,0.,h,long,15.,4.81,1.79,main);
        self.box_(m,0.,h,back,15.,4.81,1.79,main);
        m.end(ROAD,2740.);

        let d=if primary{35.8}else{44.};
        let travel=self.z*d;
        let hook_z=if primary{13.8}else{43.};
        let drop=if primary{19.3}else{23.7};
        let span=if primary{8.91}else{12.81};
        let period=rng.range(17.1,27.2);
        let phase=TAU*rng.unit();
        let high=h-3.76;
        let low=high-span;
        let pivot=self.pos(0.,low,hook_z);
        let animate=|motion:&mut Vec<Motion>,wire,m:&mut Mesh|{
            m.end_at(ROAD,0.,1700.,(FX_ID+motion.len())as u32);
            motion.push(Motion::Crane{slew:travel,drop,period,phase,wire});
        };
        self.box_(m,0.,h-3.43,hook_z,15.68,1.39,6.417,yellow);
        self.box_(m,6.34,h-5.391,hook_z,3.882,3.51,5.142,cream);
        self.box_(m,6.39,h-5.51,hook_z,3.991,2.19,5.14,glass(0x669aae));
        animate(motion,None,m);
        // The carriage translates without dropping. The sheaves below it
        // stay connected to the spreader at both ends of its stroke.
        if let Some(Motion::Crane{drop,..})=motion.last_mut(){*drop=0.;}
        for side in [-1.,1.]{
            for end in [-1.,1.]{
                let point=pivot+self.x*4.71*side+self.z*1.482*end;
                m.beam(point,point+y*span,0.141,0.141,deep);
            }
        }
        animate(motion,Some((self.p.y+high,span)),m);
        self.box_(m,0.,low,hook_z,12.73,1.19,3.13,yellow);
        self.box_(m,0.,low-0.52,hook_z,12.95,0.284,3.32,deep);
        let load=rng.pick(&STACKS);
        intermodal(m,pivot-y*1.964,self.x*6.09,y*1.308,self.z*1.236,load,true,[true,true],[true,true]);
        self.box_(m,0.,low-3.294,hook_z,12.16,0.096,2.47,iron(0x2e2929));
        for sign in [-1.,1.]{self.box_(m,sign*6.41,low,hook_z,0.21,0.75,2.83,hot);}
        animate(motion,None,m);
    }
}

impl Dock{
    fn tankage(self,m:&mut Mesh,rng:&mut Rng,n:usize){
        let ivory=enamel(0xdbdbce);let ribs=iron(0x797d79);let dark=iron(INK);
        let white=led(0xffd678,3);
        let len=n as f32*64.;
        self.pier(m,rng,0.,0.,len+31.7,168.,false);
        for k in 0..n{
            let x=(k as f32+0.5)*64.-len*0.5;
            for side in [-1.,1.]{
                let o=self.pos(x,0.,side*39.8);
                let u=Vec3::Y;
                let h=rng.range(28.,47.);
                let paint=if k%2==0{RUST}else{0x0b8586};
                m.cylinder(o,o+u*h,24.,ivory,24);
                m.cylinder(o,o+u*4.81,24.1,dark,24);
                m.cylinder(o+u*(h-11.94),o+u*(h-5.67),24.12,enamel(paint),24);
                m.frustum(o+u*h,o+u*(h+3.41),24.,4.,ridges(0xb5afa4),24);
                let p=o+u*(h+3.32);
                m.frustum(p,p+u*2.15,4.2,3.1,ivory,12);
                m.frustum(p+u*2.15,p+u*3.14,3.1,0.01,ribs,12);
                for y in [5.1,h*0.5,h-0.21]{
                    m.cylinder(o+u*y,o+u*(y+0.54),24.34,ribs,24);
                }
                for j in 0..24{
                    let point=|j:i32|o+u*h+lift(Vec2::from_angle(j as f32*TAU/24.)*23.91,0.);
                    let a=point(j);
                    let b=point(j+1);
                    rail(m,a,b,1.59,4.,dark);
                    if j%3==0{m.beam(a,b,0.73,0.48,white);}
                    if j%6==0{
                        let b=a+u*3.71;
                        m.beam(a,b,0.216,0.3,dark);
                        m.cylinder(b,b+u*0.692,0.4,lamp(0xff3f15),6);
                    }
                }
                for dx in [-1.,1.]{
                    let a=self.pos(x+dx*2.,4.,side*8.);
                    let dir=self.z*side;
                    let b=m.elbow(a,dir,u,2.,0.91,dark);
                    let c=b+u*(h-1.);
                    m.cylinder(b,c,0.91,dark,10);
                    let d=m.elbow(c,u,dir,2.,0.91,dark);
                    let e=d+dir*27.;
                    m.cylinder(d,e,0.91,ribs,10);
                    m.cylinder(e,e-u*2.92,0.91,dark,10);
                }
                let end=self.pos(x,5.36,side*10.);
                m.beam(o+u*(h+2.),end,0.484,0.39,iron(SIGNAL));
            }
            m.end(ROAD,2160.);
        }
        for j in -2..=2{
            let pos=self.pos(0.,4.,j as f32*2.844);
            m.cylinder(pos-self.x*(len*0.51),pos+self.x*(len*0.51),1.21,iron(if j==0{RUST}else{0x505866}),12);
        }
        for j in 0..=n*3{
            let x=(j as f32*0.33333-n as f32*0.5)*64.;
            self.box_(m,x,1.62,0.,1.22,3.,17.,ribs);
        }
        m.end(ROAD,1720.);
    }
}

