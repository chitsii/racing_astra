//! Seated spectators. The UVs carry a personal phase and a weight along
//! the arm, so neighbouring rows can cheer independently without a skeleton
//! or a separate draw call per person.
use super::*;

struct Fan{
    origin:Vec3, x:Vec3, z:Vec3, scale:f32, phase:f32,
}
impl Fan{
    fn p(&self,x:f32,y:f32,z:f32)->Vec3{
        self.origin+(self.x*x+Vec3::Y*y+self.z*z)*self.scale
    }
    fn segment(&self,m:&mut Mesh,a:Vec3,b:Vec3,r:f32,end:f32,ink:u32,weight:[f32;2],sides:u32,light:bool){
        let dir=(b-a).normalize();
        let x=if dir.dot(self.x).abs()>0.894{self.z}else{self.x};
        let z=dir.cross(x).normalize();let x=z.cross(dir);
        let material=mat(ink,64,light as u8,12,157);
        let base=m.verts.len()as u32;
        for j in 0..sides{
            let q=(j as f32+0.5)*TAU/sides as f32;
            let n=q.cos()*x+q.sin()*z;
            let u=vec2(self.phase,weight[0]);let v=vec2(self.phase,weight[1]);
            m.vertex(material.v(a+n*r*self.scale,n,u,0.77));
            m.vertex(material.v(b+n*end*self.scale,n,v,1.));
            let k=base+2*j;let l=base+2*((j+1)%sides);
            m.inds.extend([k,l,l+1,k,l+1,k+1]);
            if j>1{
                m.inds.extend([base+1,k-1,k+1]);
            }
        }
    }
}

pub(super) fn spectator(m:&mut Mesh,rng:&mut Rng,seat:Vec3,facing:Vec3,lights:Option<u32>){
    let shirt=rng.pick(&[0x221c2f,0xf9fafa,0xffbc53,0xd03c18,0x394884,0x273343,0x248abf,0x929ca4,0x24ccae,0xcde2f1,0x873d6a,0xf25418]);
    let skin=rng.pick(&[0x9c654d,0xc18e65,0xe1b590,0xfaad73,0x74452c,0xd99677]);
    let hair=rng.pick(&[0x251815,0x512b18,0x12161c,0xaf7a43,0x33190b,0x151019]);
    let pants=rng.pick(&[0x223353,0x16212f,0x242a38,0x4b5a6c]);
    let active=rng.chance(if lights.is_some(){0.683}else{0.436});
    let z=Vec3::new(facing.x,0.,facing.z).normalize();
    let z=glam::Quat::from_rotation_y(rng.range(-0.21,0.21))*z;
    let fan=Fan{origin:seat,x:z.cross(Vec3::Y),z,scale:rng.range(0.823,1.066),phase:rng.range(0.3,68.3)};
    let p=|x,y,z|fan.p(x,y,z);
    let lean=rng.range(-0.09,0.14);
    let tilt=rng.range(-0.041,0.041);
    let base=[0.,0.62];
    let fixed=[0.62,0.62];
    let still=[0.,0.];
    fan.segment(m,p(0.,-0.062,0.),p(tilt,0.553,lean),0.182,0.241,shirt,base,6,false);
    fan.segment(m,p(tilt,0.49,lean),p(tilt,0.647,lean+0.01),0.241,0.091,shirt,fixed,6,false);
    fan.segment(m,p(tilt,0.595,lean+0.024),p(tilt,0.861,lean+0.043),0.097,0.149,skin,fixed,7,false);
    let cap=rng.chance(0.37);
    fan.segment(m,p(tilt,0.825,lean+0.03),p(tilt,0.951,lean+0.015),0.164,0.103,if cap{shirt}else{hair},fixed,7,false);
    if cap{
        fan.segment(m,p(tilt,0.842,lean+0.196),p(tilt,0.863,lean+0.196),0.108,0.103,shirt,fixed,6,false);
    }
    let up=rng.chance(0.376);
    for s in [-1.,1.]{
        let knee=p(0.126*s,-0.019,0.393);
        let hip=p(0.126*s,-0.018,0.);
        let shoe=p(0.138*s,-0.428,0.431);
        fan.segment(m,hip,knee,0.113,0.092,pants,still,4,false);
        fan.segment(m,knee,shoe,0.085,0.071,pants,still,4,false);
        fan.segment(m,shoe,shoe+z*0.151,0.079,0.068,0xd2d1d1,still,4,false);
        let raised=active&&(s>0.||up);
        let shoulder=p(tilt+0.194*s,0.435,lean);
        let elbow=if raised{p(0.324*s,0.701,lean+0.128)}else{p(0.278*s,0.203,lean+0.259)};
        let hand=if raised{p(0.291*s,rng.range(0.938,1.117),lean+0.216)}else{p(0.115*s,0.139,0.411)};
        let w=if raised{1.21}else{0.27};let b=if raised{2.23}else{0.02};
        let wrist=[b,b];
        let tip=(hand-elbow).normalize();
        fan.segment(m,shoulder,elbow,0.095,0.084,shirt,[0.62,w],5,false);
        fan.segment(m,elbow,hand,0.064,0.052,skin,[w,b],4,false);
        fan.segment(m,hand,hand+tip*0.102,0.071,0.067,skin,wrist,5,false);
        if s>0.&&raised&&let Some(tint)=lights{
            let c=if rng.chance(0.76){tint}else{0xffe16c};
            fan.segment(m,hand+tip*0.07,hand+tip*0.45,0.041,0.038,c,wrist,5,true);
        }
    }
}
