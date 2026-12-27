use super::*;
use glam::Vec3Swizzles;
use crate::world::storm::Strike;

impl Effects{
    fn beacon_lights(&mut self,view:&View){
        let light=if view.p.sun_el<0.{1.}else{0.053+view.p.storm*0.31};
        let warm=vec3(1.093,0.862,0.569);
        for (x,h,z,phase) in crate::world::shipping::LIGHTS{
            let p=vec3(x,h,z);
            let delta=p-self.eye;
            let distance=delta.length();
            if distance>2190.||delta.dot(self.forward)< -800.{continue}
            let a=self.time*0.458+phase;
            let dir=vec3(a.cos(),-0.047,a.sin()).normalize();
            let facing=dir.dot(-delta.normalize()).abs();
            let shine=facing.powf(141.);
            let fade=light*(1.-(distance/2320.).powf(1.37));
            self.ball(p,26.+14.*shine,warm.extend(fade*(0.17+0.87*shine)));
            for dir in [dir,vec3(-dir.x,dir.y,-dir.z)]{
                let side=dir.cross(delta).normalize_or_zero();
                let end=p+dir*(552.+114.*view.p.storm);
                let a=side*5.7;let b=side*72.7;
                self.quad([p-a,end-b,end+b,p+a],warm.extend(fade*(0.21+shine*0.21)),15);
            }
        }
    }

    fn flares(&mut self,view:&View){
        for rig in crate::world::shipping::RIGS{
            let p=rig.tip();
            let delta=p-self.eye;
            let d=delta.length();
            if d>2450.||self.forward.dot(delta)< -87.{continue}
            let t=self.time+rig.angle*1.745;
            let night=view.p.sun_el<0.;
            let chart=if night{0.292}else{1.};
            let wind=vec3(-0.42-view.p.storm*0.44,1.,0.18);
            let k=rig.scale;
            let fire=vec3(1.42,0.34,0.028);
            let lum=chart*(0.836+0.065*(t*6.755).sin()+0.045*(t*15.514).sin())*(1.-(d/2450.).powf(1.53));
            let height=wind*k*(10.76+(t*3.7).sin());
            let side=height.cross(delta).normalize_or_zero();
            for i in (0..35).rev(){
                let u=(i as f32/35.+t*0.1387).rem_euclid(1.);
                let q=p+wind*(15.+u*146.)*k+Vec3::X*(-54.*u*u*k)+side*(u*(t*1.2+u*13.).sin()*7.);
                let tone=vec3(0.112,0.117,0.127)*chart;
                let alpha=0.323*(1.-u)*lum;
                let radius=rig.scale*(5.+u*31.);
                self.sprite(q,self.right*radius,self.up*(radius*1.46),tone.extend(alpha),2);
            }
            self.sprite(p+height*0.93,side*9.49*k,height*1.12,vec4(t,0.,0.,lum*13.),14);
            self.ball(p+height*0.413,k*11.,fire.extend(lum*1.37));
            self.ball(p+height*0.89,k*51.,fire.extend(lum*0.197));
        }
    }
    pub(super) fn squall(&mut self,view:&View){
        self.flares(view);
        self.beacon_lights(view);
        if view.p.weather[0]<0.76{return;}
        let time=self.time;
        let day=if view.p.sun_el>=0.{1.}else{0.076};
        // Draw distant columns before the sea mist. The volume integrates
        // along the eye ray in the fragment shader, with a real world axis.
        let mut cells=[
            vec3(1483.,811.,-664.),vec3(-268.,992.,2882.),vec3(2750.,1037.,1334.),
            vec3(-2111.,1067.,898.),vec3(-1446.,824.,-413.),vec3(128.,737.,614.),
        ];
        let eye=self.eye;
        cells.sort_by(|a,b|b.xz().distance_squared(eye.xz()).total_cmp(&a.xz().distance_squared(eye.xz())));
        let bolt=Strike::latest(view.p.clock[0]);
        if view.p.lightning>0.003&&bolt.number>=0{
            self.bolt(bolt,view.p.lightning);
        }
        for (index,middle) in cells.into_iter().enumerate(){
            let seed=middle.x*0.0171+middle.z*0.0081;
            let base=vec3(middle.x+(time*0.057+seed).sin()*59.,0.17,middle.z+(time*0.038+seed).cos()*65.);
            let delta=base-self.eye;
            let distance=delta.length();
            let h=middle.y;
            let width=h*0.273;
            if distance>4210.||delta.dot(self.forward)< -width-h*0.65{continue}
            let right=delta.cross(Vec3::Y).normalize_or_zero();
            let fade=(1.-((distance-1290.)/3000.).clamp(0.,1.))*0.987;
            self.sprite(base+Vec3::Y*(h*0.5),right*width,Vec3::Y*(h*0.5),base.extend(h),13);
            if distance>2670.{continue}
            for i in 0..41{
                let tag=seed*43.3+i as f32;
                let side=(tag*771.88).sin();
                let period=4.19+side*0.46;
                let f=(time/period+tag*0.317).rem_euclid(1.);
                let radius=h*(0.042+side*0.009+f*0.035);
                let a=tag*1.61+time*(1.04+0.21*side);
                let p=base+vec3(radius*a.cos(),f*f*h*0.099,radius*a.sin());
                let r=h*(0.019+f*0.057);
                let tint=vec3(0.624,0.841,1.154)*day;
                let alpha=fade*(1.-f)*0.263;
                self.sprite(p,right*r*(1.45+0.33*side),Vec3::Y*r,tint.extend(alpha),2);
            }
            if index==cells.len()-1&&distance<1100.{
                self.ball(base+Vec3::Y*8.,h*0.113,vec4(0.222,0.296,0.377,day*0.22));
            }
        }
    }

    fn bolt(&mut self,bolt:Strike,strength:f32){
        let target=bolt.base;
        if (target-self.eye).dot(self.forward)< -176.{return}
        let mut state=(bolt.number as u32+137).wrapping_mul(0x7531b245);
        let mut next=||{
            state^=state<<13;state^=state>>17;state^=state<<5;
            state as i32 as f32/2147483648.
        };
        let light=vec3(0.49,0.744,1.26)*strength;
        self.ball(target+Vec3::Y*9.,55.,light.extend(0.937));
        let mut a=target;
        let mut heading=vec3(0.,1.,0.);
        for i in 0..49{
            let height=15.2+next()*7.71;
            heading.x=heading.x*0.61+next()*0.84;
            heading.z=heading.z*0.61+next()*0.84;
            let b=a+heading*height;
            let fade=1.-(i as f32/49.).powi(6);
            let d=(b-a).normalize();
            let x=d.cross(self.eye-a).normalize_or_zero();
            let from=a-d*1.71;
            let to=b+d*1.71;
            let width=x*(1.28+i as f32*0.011);
            self.quad([from-width,to-width,to+width,from+width],light.extend(fade*14.9),9);
            self.streak(a,b,11.,light.extend(fade*0.892));
            if i%6==0{
                let mut end=a;
                let dir=vec3(next(),-0.24+next()*0.21,next());
                for j in 0..11{
                    let to=end+(dir+vec3(next(),next(),next())*0.57)*16.;
                    let x=(to-end).cross(self.eye-end).normalize_or_zero()*0.826;
                    self.quad([end-x,to-x,to+x,end+x],light.extend((1.-j as f32/11.)*3.729*fade),9);
                    self.streak(end,to,4.14,light.extend(0.58*fade));
                    end=to;
                }
            }
            a=b;
        }
        self.ball(a-Vec3::Y*137.,627.,light.extend(0.917));
    }
}
