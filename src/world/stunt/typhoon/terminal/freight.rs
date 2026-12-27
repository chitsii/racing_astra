use super::*;

/// Roll-on freight sheds, rows of parked articulated chassis, shift lights.
pub(super) fn operations(m:&mut Mesh,rng:&mut Rng){
    for (x,z,n,yaw) in [(1397.,541.,3,90.),(-814.,665.,4,-90.),(1169.,982.,4,180.)]{
        let d=Dock::new(x,z,yaw,6.71);
        let span=n as f32*89.+103.;
        d.pier(m,rng,0.,0.,span,331.,false);
        for i in 0..n{
            let offset=(i as f32-0.5*(n-1)as f32)*89.;
            shed(d,m,offset);
            d.yard(m,rng,offset-36.,113.,6,6,6);
            for j in -2..=2{
                let p=d.pos(offset+j as f32*11.43,0.18,67.);
                m.obb(p+Vec3::Y*0.59,d.x*1.75,Vec3::Y*0.62,d.z*9.17,iron(INK));
                let c=rng.pick(&STACKS);
                intermodal(m,p+Vec3::Y*2.747,d.z*6.14,Vec3::Y*1.41,d.x*1.32,c,true,[true,true],[true,true]);
                m.obb(p+Vec3::Y*2.87+d.z*8.,d.x*1.47,Vec3::Y*1.76,d.z*1.81,enamel(CREAM));
                m.obb(p+Vec3::Y*3.24+d.z*9.816,d.x*1.42,Vec3::Y*0.89,d.z*0.16,glass(0x637992));
            }
            m.end(ROAD,1270.);
        }
    }
}
fn shed(d:Dock,m:&mut Mesh,x:f32){
    d.box_(m,x,15.,-50.,78.,30.,164.,ridges(0xaab8be));
    d.box_(m,x,2.83,-50.,78.32,5.62,165.,riprap(0xc4bfa3));
    d.box_(m,x,24.33,-50.,78.4,2.77,165.,glass(0x9ebdce));
    d.box_(m,x,29.78,-50.,81.,1.83,167.,enamel(0x3d677b));
    for i in -4..=4{
        let off=x+i as f32*8.34;
        d.box_(m,off,6.,32.,7.,11.7,1.17,ridges(0x495668));
        d.box_(m,off,15.,34.,8.18,0.709,7.,enamel(CREAM));
        d.box_(m,off,14.45,36.,5.77,0.34,0.76,lamp(CREAM));
    }
    m.end(ROAD,2420.);
}
