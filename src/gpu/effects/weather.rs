use super::*;
impl Effects{
    pub(super) fn lamps(&mut self,t:&Track,view:&View){
        let c=&view.cars[view.focus];
        let amount=view.p.weather[1];
        if amount<0.29||t.covered(c.s,c.lane){return}
        let limit=(t.len/32.)as i32;
        let j=(c.s.rem_euclid(t.len)/32.)as i32;
        for i in (j-9)..=(j+9){
            let id=i.rem_euclid(limit);
            let s=id as f32*32.+11.;
            if !t.lamps(s){continue}
            if t.extreme(){break}
            let a=t.frame(s);
            let color=if t.urban()&&(id as f32*0.7).sin()>=0.{vec3(0.46,0.73,1.)}else{vec3(1.,0.61,0.275)};
            for sign in [-1.,1.]{
                let p=a.pos(sign*(t.wall+0.87),0.)-a.r*sign*1.85+Vec3::Y*8.99;
                let d=p-self.eye;
                if d.dot(self.forward)<1.{continue}
                let light=amount*amount*(1.-d.length()/319.).clamp(0.,1.);
                let k=p-d.normalize()*0.21;
                self.ball(k,1.52,color.extend(0.37*light));
                self.ball(k,0.612,color.extend(2.6*light));
                self.sprite(k,self.right*2.46,self.up*0.124,color.extend(0.99*light),1);
                self.sprite(k-Vec3::Y*3.9,self.right*4.7,self.up*5.65,color.extend((0.013+0.031*view.p.weather[0])*light),1);
            }
        }
    }
    pub(super) fn glints(&mut self,c:&Car,t:&Track,focus:bool,view:&View){
        let (p,f,u,z)=camera::driver_basis(t,c);
        let d=self.eye-p;
        if d.length_squared()>26000.{return}
        let amount=if t.covered(c.s,c.lane){1.}else{view.p.weather[1]};
        let dir=d.normalize_or_zero();
        let back=-dir.dot(f);
        if back>0.43&&!(focus&&view.p.lens[3]>=2.){
            let v=(0.09+0.41*amount+c.brake*0.75)*((back-0.36)*1.7).min(1.);
            let (height,depth)=[(0.674,2.14),(0.718,2.23),(0.655,2.27),(0.746,2.09),(0.574,2.48),(0.598,2.31)][c.model];
            for s in [-1.,1.]{
                let pt=p-f*depth+z*s*0.641+u*height+dir*0.119;
                self.ball(pt,0.216,vec4(1.42,0.005,0.001,v*0.52));
                self.sprite(pt,self.right*0.882,self.up*0.151,vec4(1.5,0.003,0.001,v*0.32),1);
            }
        }else if back< -0.56&&amount>0.05{
            let v=amount*amount*((-back-0.48)*2.).min(1.);
            for s in [-1.,1.]{
                let (height,depth)=[(0.556,2.11),(0.498,2.18),(0.486,2.21),(0.628,2.01),(0.376,2.43),(0.542,2.38)][c.model];
                let pt=p+f*depth+z*s*0.69+u*height+dir*0.18;
                self.ball(pt,0.98,vec4(0.187,0.32,0.53,v));
                self.ball(pt,0.33,vec4(2.1,3.,5.,v));
                self.sprite(pt,self.right*1.45,self.up*0.086,vec4(1.,1.5,2.25,v),1);
            }
        }
    }
    pub(super) fn rain(&mut self,view:&View){
        if view.p.weather[0]<0.56{return}
        let high=view.p.weather[3]>0.5;
        let cockpit=view.p.lens[3]==2.;
        let snow=self.track==4;
        let n=if snow{if high{4700}else{2170}}else if high{1350}else{716};
        let mut seed=728943u32;
        let mut random=||{
            seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;(seed>>8)as f32/16777216.
        };
        let size=if snow{vec3(54.,22.,54.)}else{vec3(41.,17.,41.)};
        for _ in 0..n{
            let mut p=vec3(random(),random(),random())*size;
            let fall=if snow{vec3(1.1,-1.21-random()*2.72,0.79)}else{vec3(2.8,-14.5-random()*6.,1.36)};
            p+=fall*view.p.time;
            let jitter=random();
            if snow{
                let phase=jitter*89.7+view.p.time*1.71;
                p+=vec3(phase.cos(),0.1*phase.sin(),phase.sin())*0.45;
            }
            let d=(p-self.eye+size*0.5).rem_euclid(size)-size*0.5;
            let along=d.dot(self.forward);
            if along<1.35||d.y< -3.||along*1.43<d.dot(self.right).abs(){continue;}
            let a=0.21+0.71*jitter;
            let pos=self.eye+d;
            if snow{
                let scale=0.017+0.032*a+along*0.00085;
                let len=(fall-self.velocity)*0.00167;
                let tail=len.project_onto(self.right)+len.project_onto(self.up);
                let axis=tail.try_normalize().unwrap_or(self.up);
                let width=axis.cross(self.forward);
                let color=vec4(0.86,1.15,1.44,a*if cockpit{0.57}else{0.81});
                self.sprite(pos,width*scale,axis*scale+tail,color,6);
                continue
            }
            let strength=if cockpit{0.24}else{0.41};
            let width=(along*0.0013).max(0.005);
            self.streak(pos-(fall-self.velocity)*(0.003+0.007*a),pos,width,vec4(0.51,0.64,0.81,a*strength));
        }
    }
}
