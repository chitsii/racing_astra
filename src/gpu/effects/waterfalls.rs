use super::*;
use crate::track::lift;
impl Effects{
    /// Billows are evaluated analytically in world time. Rewinding, jumping
    /// through a replay and driving back past the falls all give the same
    /// positions, including the fine spray drifting out over the water.
    pub(super) fn waterfalls(&mut self,sun:f32){
        let k=((sun+9.)*0.042).clamp(0.,1.);
        let shade=vec3(0.093,0.139,0.18).lerp(vec3(0.96,1.23,1.37),k);
        for (j,f) in crate::world::FALLS.into_iter().enumerate(){
            let outward=lift(f.heading(),0.);
            let along=outward.cross(Vec3::Y);
            let center=lift(f.foot(),0.53);
            let d=center-self.eye;
            let dist=d.length();
            if d.dot(self.forward)< -f.span||dist>1150.+f.span{continue}
            let fade=((1150.+f.span-dist)*0.0034).min(1.);
            let count=((f.span/6.)as usize).clamp(7,44);
            let rnd=|i:usize|{let a=(i+j*253) as u32;let b=(a^734527).wrapping_mul(2693244923);(b^(b>>13)).wrapping_mul(332925941)as f32/u32::MAX as f32};
            for i in 0..count{
                let q=(i as f32+0.36+0.37*rnd(i))/count as f32-0.5;
                let base=center+along*(f.span*q)+outward*((rnd(i*17)-0.56)*17.);
                for l in 0..3{
                    let a=i*61+51*l;
                    let seed=rnd(a);
                    let speed=0.167+0.11*rnd(a+2);
                    let phase=(self.time*speed+seed).fract();
                    let opacity=(phase*std::f32::consts::PI).sin()*fade;
                    let up=1.-(1.-phase).powi(2);
                    let p=base+outward*(phase*17.2)+along*((seed-0.5)*24.*phase)+Vec3::Y*(up*(8.+27.*rnd(a+1)));
                    let size=(7.6+phase*(16.+12.*rnd(a+5)))*(0.73+0.41*seed);
                    self.sprite(p,self.right*size,self.up*(1.13*size),(shade*(0.76+0.37*seed)).extend(0.48*opacity),2);
                }
                let phase=(self.time*0.379+rnd(i*161)).fract();
                let y=f.height*(1.-phase*phase);
                let trace=base-outward*((1.-phase)*f.throw_())+Vec3::Y*y;
                let flare=8.+11.*phase;
                self.sprite(trace,self.right*flare,self.up*(flare*1.83),shade.extend(0.16*fade*phase),2);
                if dist<298.{
                    let size=(1.4+rnd(i+29))*phase+1.4;
                    let p=base+outward*(14.*phase)+Vec3::Y*(17.*4.*phase*(1.-phase)*(0.6+0.5*rnd(i+83)));
                    self.sprite(p,self.right*size,self.up*size,shade.extend(0.46*fade),2);
                }
            }
            let size=(f.span*0.47).clamp(33.,109.);
            for i in 0..5{
                let flow=(self.time*0.035+rnd(i+39)).fract();
                let p=center+Vec3::Y*(24.+flow*23.)+along*((i as f32-2.)*f.span*0.217)+outward*(41.*flow+6.);
                let weight=(flow*std::f32::consts::PI).sin()*fade;
                self.sprite(p,self.right*size,self.up*size*0.833,shade.extend(0.246*weight),2);
            }
        }
    }
}
