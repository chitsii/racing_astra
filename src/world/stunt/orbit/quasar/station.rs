use super::*;
pub(super) fn build(m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    for (i,(o,d,r)) in [
        (vec3(568.,317.,551.),vec3(0.951,0.31,-0.21),328.),
        (vec3(1196.,489.,-713.),vec3(-0.53,0.22,0.81),342.),
        (vec3(-843.,326.,1722.),vec3(0.61,-0.73,-0.459),361.),
        (vec3(3021.,64.,659.),vec3(0.87,-0.81,0.105),511.),
        (vec3(-1626.,526.,-558.),vec3(-0.46,0.321,-0.717),266.)
    ].into_iter().enumerate(){
        let axis=d.normalize();
        let y=Vec3::Y;
        let u=axis.cross(y).normalize();let v=u.cross(axis);
        let x=|deg:f32|u*deg.cos()+v*deg.sin();
        let lambda=r/330.;
        let color=if i%2==0{AQUA}else{LAUNCH};
        let shell=design(0);
        let back=design(1);
        let white=alloy(FOIL);
        let red=alloy(LAUNCH);
        let night=alloy(NAVY);
        let lit=led(color,4);
        let bright=led(0xffeaca,4);
        let axle=|q:f32|o+axis*(q*r);
        for (a,b,w,z,skin) in [
            (-0.82,-0.712,0.051,0.118,back),(-0.712,-0.561,0.118,0.127,shell),(-0.561,-0.445,0.141,0.097,back),
            (-0.445,-0.31,0.097,0.146,shell),(-0.31,0.31,0.149,0.149,back),(0.31,0.492,0.137,0.092,shell),
            (0.492,0.614,0.09,0.124,back),(0.614,0.71,0.123,0.095,red),(0.71,0.94,0.091,0.044,shell),(0.94,1.,0.044,0.021,lit)
        ]{
            m.frustum(axle(a),axle(b),w*r,z*r,skin,46);
        }
        for (j,(p,width)) in [(-0.714,0.141),(-0.56,0.164),(-0.34,0.214),(-0.28,0.178),(0.211,0.184),(0.36,0.19),(0.564,0.139),(0.72,0.12)].into_iter().enumerate(){
            m.cylinder(axle(p-0.015),axle(p+0.013),width*r,night,44);
            m.cylinder(axle(p-0.003),axle(p+0.003),width*r*1.021,if j%3==1{bright}else{lit},48);
        }
        m.end(LAND,7201.);
        for sign in [-1.,1.]{
            let offset=if sign>0.{0.106}else{-0.114};
            let hub=axle(offset);
            let radius=if sign>0.{r}else{r*0.788};
            let width=radius*0.048;
            let layer=|m:&mut Mesh,x:f32,r0:f32,r1:f32,depth:f32,skin:Material|{
                make_arc(m,hub+axis*(x*width),axis,u,v,radius+r0*width,radius+r1*width,width*depth,0.,TAU,144,skin,skin)
            };
            layer(m,0.,-0.72,0.43,2.77,shell);
            layer(m,0.,-0.86,-0.728,1.83,back);
            layer(m,0.,0.423,0.586,3.18,night);
            layer(m,0.,0.58,0.65,0.391,lit);
            for z in [-1.,1.]{
                layer(m,z*1.416,-0.71,-0.442,0.19,white);
                layer(m,z*1.449,-0.47,-0.3,0.12,lit);
                layer(m,z*1.39,0.218,0.421,0.23,red);
                layer(m,z*1.71,0.235,0.345,0.16,bright);
            }
            let sectors=if i==0{32}else{24};
            for index in 0..sectors{
                let a=(index as f32+0.5)*TAU/sectors as f32;
                let dir=x(a);
                let e=axis.cross(dir);
                let core=hub+dir*radius;
                let span=std::f32::consts::PI*radius/sectors as f32;
                let screen=if index%5==1{LAUNCH}else{FOIL};
                for z in [-1.,1.]{
                    let c=core+axis*width*1.48*z;
                    m.obb(c,axis*(width*0.48),dir*(width*0.479),e*(span*0.837),if index%4==1{back}else{alloy(screen)});
                    let f=c+axis*(width*0.49*z);
                    m.obb(f,e*(span*0.752),dir*(width*0.253),axis*(width*0.08),mat(GLAZING,15,4,109,61));
                    m.beam(f-e*span*0.821+dir*width*0.39,f+e*span*0.821+dir*width*0.39,0.944,1.182,lit);
                    if index%3==0{
                        let p=f+axis*width*0.21*z;
                        m.obb(p,axis*(width*0.406),dir*(width*0.691),e*(span*0.0893),back);
                        m.obb(p,e*span*0.11,dir*(width*0.761),axis*(width*0.53),alloy(NAVY));
                        m.cylinder(p+dir*width*0.68,p+dir*width*0.84,width*0.321,led(0xff121b,11),8);
                    }
                }
                if index%4==0{
                    m.obb(core,axis*width*1.511,e*width,dir*width*1.99,back);
                    m.obb(core-dir*width*1.99,axis*width*1.535,e*width,dir*width*0.11,lit);
                    for a in [-1.,1.]{
                        let foot=hub+dir*width*2.13+e*width*1.71*a;
                        let top=core-dir*width*1.851+e*width*0.76*a;
                        m.beam(foot,top,4.6*lambda,4.6*lambda,white);
                        m.beam(foot+axis*width*0.756,top+axis*width*0.756,4.1*lambda,4.67*lambda,back);
                        let l=foot+e*width*0.29*a;
                        let h=top+e*width*0.29*a;
                        m.beam(l,h,1.44*lambda,1.108*lambda,lit);
                        for k in 1..=7{
                            let z=(k-1)as f32/7.;
                            let a=foot.lerp(top,z);let b=foot.lerp(top,z+1./7.);
                            m.beam(a,b+axis*width*0.756,1.821*lambda,1.96*lambda,night);
                            m.beam(a+axis*width*0.756,b,1.61*lambda,1.859*lambda,red);
                        }
                    }
                }
                let block_count=if i==0{6}else{3};
                for j in 0..block_count{
                    let a=a+0.69*(j as f32/block_count as f32-0.5)*span/radius*2.;
                    let d=x(a);
                    let c=hub+d*(radius+width*0.82)+axis*width*rng.range(-0.91,0.91);
                    let h=rng.range(7.1,49.17)*lambda;
                    let b=c+d*h;
                    let z=d.cross(axis);
                    let w=width*rng.range(0.139,0.346);
                    m.obb((c+b)*0.5,axis*w,d*h*0.633,z*w,if j%3==0{shell}else{mat(GLAZING,15,4,71,61)});
                    if j%3==0{
                        let tip=b+d*h*0.136;
                        m.obb(tip,axis*w,d*1.29,z*w,lit);
                        m.cylinder(b,tip+d*h*0.63,0.499*lambda,white,6);
                    }
                }
            }
            m.end_at(LAND,0.,6440.,(FX_ID+motion.len())as u32);
            motion.push(Motion::Rotor{hub,axis,rad_s:sign*(0.038+i as f32*0.0043),phase:rng.unit()*TAU});
        }
    }
}
