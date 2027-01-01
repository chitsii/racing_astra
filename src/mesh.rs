use crate::gpu::Result;
use bytemuck::{Pod,Zeroable};
use glam::{Mat4,Vec2,Vec3,Vec4,vec2,vec3};
use std::ops::Range;

pub const DRAW_CARS:usize=9; // eight real vehicles, plus a time trial ghost
pub const PARTS:usize=11;
pub const FX_ID:usize=1+DRAW_CARS*PARTS;
pub const WING_ID:usize=FX_ID+128;
pub const MAG_ID:usize=WING_ID+DRAW_CARS*2;
pub const MAX_OBJECTS:usize=MAG_ID+DRAW_CARS*4;
mod magnet;
mod aero;

pub fn linear(c:u32)->Vec3{
    let s=vec3((c>>16&255)as f32,(c>>8&255)as f32,(c&255)as f32)/255.;
    s.powf(2.2)
}
#[repr(C)]
#[derive(Debug,Clone,Copy,Pod,Zeroable)]
pub struct Vertex {
    pub pos:Vec3,pub norm:Vec3,pub uv:Vec2,pub col:[u8;4],pub mat:[u8;4],
}
#[derive(Clone,Copy,Debug)]
pub struct Material {pub col:u32,pub mat:[u8;4]}
pub fn mat(c:u32,ty:u8,tex:u8,metal:u8,rough:u8)->Material{
    Material{col:c,mat:[ty,tex,metal,rough]}
}
pub fn flat(c:u32)->Material{mat(c,0,0,0,178)}
pub fn alloy(c:u32)->Material{mat(c,0,0,149,94)}
pub fn sign(i:u8)->Material{mat(0xffffff,21,i,12,111)}
pub fn surface(i:u8,c:u32)->Material{mat(c,13,i,0,160)}
pub fn glow(c:u32,strength:u8)->Material{mat(c,16,strength,0,100)}
impl Material{
    pub fn v(self,pos:Vec3,norm:Vec3,uv:Vec2,ao:f32)->Vertex{
        Vertex{pos,norm,uv,col:[(self.col>>16) as u8,(self.col>>8) as u8,self.col as u8,(ao*255.) as u8],mat:self.mat}
    }
}

#[repr(C)]
#[derive(Clone,Copy,Pod,Zeroable)]
pub struct Object{
    pub model:Mat4,
    pub paint:Vec4, // linear RGB + livery
    pub attrs:Vec4, // brake, lights, velocity, ghost
    pub misc:Vec4,  // RPM, gear, throttle, boost
}
impl Default for Object{
    fn default()->Self{Self{model:Mat4::IDENTITY,paint:Vec4::ONE,attrs:Vec4::ZERO,misc:Vec4::ZERO}}
}
#[derive(Default,Clone)]
pub struct Part{pub levels:[Range<u32>;4],pub pivot:Vec3}
pub type Model=[Part;PARTS];
pub struct Batch{pub range:Range<u32>,pub center:Vec3,pub radius:f32,pub near:f32,pub far:f32,pub kind:u8,pub object:u32}
#[derive(Default)]
pub struct Mesh {
    pub verts:Vec<Vertex>,
    pub inds:Vec<u32>,
    pub batches:Vec<Batch>,
    pub(crate) first:u32,pub(crate) base:usize,
}
pub const LAND:u8=0;
pub const DETAIL:u8=1;
pub const FLORA:u8=2;
pub const ROAD:u8=3;
pub const SMALL:u8=4;
pub const SKYLINE:u8=5;
pub const CUTOUT:u8=6;
impl Mesh{
    pub fn end(&mut self,kind:u8,far:f32){self.end_at(kind,0.,far,0)}
    pub fn end_at(&mut self,kind:u8,near:f32,far:f32,object:u32){
        let end=self.inds.len() as u32;
        if end>self.first{
            let mut lo=Vec3::splat(f32::MAX);
            let mut hi=-lo;
            for v in &self.verts[self.base..]{lo=lo.min(v.pos);hi=hi.max(v.pos)}
            self.batches.push(Batch{range:self.first..end,center:(lo+hi)*0.5,radius:lo.distance(hi)*0.5,near,far,kind,object});
        }
        self.first=end;self.base=self.verts.len();
    }
    pub fn vertex(&mut self,v:Vertex)->u32{let n=self.verts.len() as u32;self.verts.push(v);n}
    pub fn four(&mut self,vertices:[Vertex;4]){
        let i=self.verts.len() as u32;self.verts.extend(vertices);
        self.inds.extend([i,i+1,i+2,i,i+2,i+3]);
    }
    pub fn face(&mut self,p:[Vec3;4],n:Vec3,m:Material,w:f32,h:f32){
        self.four([
            m.v(p[0],n,Vec2::ZERO,1.),m.v(p[1],n,vec2(w,0.),1.),
            m.v(p[2],n,vec2(w,h),1.),m.v(p[3],n,vec2(0.,h),1.)
        ])
    }
    pub fn quad(&mut self,p:[Vec3;4],m:Material){
        let n=(p[1]-p[0]).cross(p[3]-p[0]).normalize_or_zero();
        self.face(p,n,m,1.,1.);
    }
    pub fn panel(&mut self,p:Vec3,x:Vec3,y:Vec3,m:Material){
        self.quad([p-x+y,p+x+y,p+x-y,p-x-y],m)
    }
    pub fn obb(&mut self,p:Vec3,x:Vec3,y:Vec3,z:Vec3,m:Material){
        let axes=[x,y,z];
        for j in 0..3 {
            let axis=axes[j];let n=axis.normalize_or_zero();
            let a=axes[(j+1)%3];let b=axes[(j+2)%3];
            let (w,h)=if m.mat[0]==13{(a.length()*0.8,b.length()*0.8)}else{(1.,1.)};
            for s in [-1.,1.]{
                let c=p+axis*s;
                let a=a*s;
                self.face([c-a-b,c+a-b,c+a+b,c-a+b],n*s,m,w,h)
            }
        }
    }
    pub fn cube(&mut self,p:Vec3,size:Vec3,m:Material){
        self.obb(p,Vec3::X*size.x*0.5,Vec3::Y*size.y*0.5,Vec3::Z*size.z*0.5,m)
    }
    pub fn beam(&mut self,a:Vec3,b:Vec3,w:f32,h:f32,m:Material){
        let f=(b-a)*0.5;
        let r=f.cross(if f.y.abs()>f.length()*0.95{Vec3::X}else{Vec3::Y}).normalize_or_zero();
        let u=r.cross(f).normalize_or_zero();
        self.obb((a+b)*0.5,f,u*(h*0.5),r*(w*0.5),m)
    }
    pub fn frustum(&mut self,a:Vec3,b:Vec3,ra:f32,rb:f32,m:Material,segments:u32){
        let axis=(b-a).normalize_or_zero();
        let u=axis.cross(if axis.y.abs()>0.95{Vec3::X}else{Vec3::Y}).normalize_or_zero();
        let v=axis.cross(u);
        let mut i=self.verts.len() as u32;
        for k in 0..=segments{
            let t=k as f32/segments as f32;
            let (s,c)=(t*std::f32::consts::TAU).sin_cos();
            let n=s*u+c*v;
            self.vertex(m.v(a+n*ra,n,vec2(t,0.),0.82));
            self.vertex(m.v(b+n*rb,n,vec2(t,1.),1.));
            if k!=0{self.inds.extend([i-2,i-1,i,i,i-1,i+1]);}
            i+=2;
        }
    }
    pub fn cylinder(&mut self,a:Vec3,b:Vec3,r:f32,m:Material,segments:u32){
        self.frustum(a,b,r,r,m,segments);
    }
    /// Circular elbow tangent to the entering and departing pipe runs.
    pub fn elbow(&mut self,start:Vec3,forward:Vec3,turn:Vec3,bend:f32,radius:f32,m:Material)->Vec3{
        let axis=forward.cross(turn);
        let end=start+(forward+turn)*bend;
        let base=self.verts.len()as u32;
        const SEG:u32=16;
        for k in 0..=7{
            let (s,c)=(k as f32*(std::f32::consts::FRAC_PI_2/7.)).sin_cos();
            let outer=s*forward-c*turn;
            let p=start+(turn+outer)*bend;
            for i in 0..=SEG{
                let (a,b)=(i as f32*(std::f32::consts::TAU/SEG as f32)).sin_cos();
                let n=outer*b+axis*a;
                let j=self.verts.len()as u32;
                self.vertex(m.v(p+n*radius,n,vec2(i as f32/SEG as f32,k as f32/7.),0.94));
                if i>0&&k>0{
                    let prev=j-SEG-1;
                    self.inds.extend([prev-1,j-1,j,j,prev,prev-1]);
                }
            }
        }
        debug_assert_eq!(self.verts.len()as u32-base,8*(SEG+1));
        end
    }
    pub fn load_vehicle(&mut self,name:&str)->Result<Model>{
        let body_id=if name=="wheels"{0}else{crate::car::FILES.iter().position(|&k|k==name).ok_or("unknown vehicle")? as u8};
        let file=std::fs::read(crate::resources::path(format!("assets/{name}.car")))?;
        let buf=miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&file,64*1024*1024).map_err(|_|"bad car")?;
        let lod_file=std::fs::read(crate::resources::path(format!("assets/{name}.lod")))?;
        let lod=miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&lod_file,16*1024*1024).map_err(|_|"bad LODs")?;
        let mut extra=0;
        let mut offset=0;
        let mut model=Model::default();
        for (part_id,part) in model.iter_mut().enumerate(){
            let head:&[u32]=bytemuck::try_cast_slice(buf.get(offset..offset+20).ok_or("short car header")?).map_err(|_|"invalid car header")?;
            part.pivot=vec3(f32::from_bits(head[0]),f32::from_bits(head[1]),f32::from_bits(head[2]));
            let n=head[3] as usize;let k=head[4] as usize;
            offset+=20;
            let base=self.verts.len() as u32;
            self.verts.extend_from_slice(bytemuck::try_cast_slice(buf.get(offset..offset+n*size_of::<Vertex>()).ok_or("short vertex data")?).map_err(|_|"invalid vertices")?);
            offset+=n*size_of::<Vertex>();
            // Only the driver's upper body may use steering-wheel skinning.
            if self.verts[base as usize..].iter().any(|v|(v.mat[0]==38&&part_id!=0)||(v.mat[0]==41&&name!="wheels"&&!(3..=6).contains(&part_id))){
                return Err(format!("{name}: car material on the wrong moving part ({part_id})").into())
            }
            if name!="wheels"&&part_id==1{for v in &mut self.verts[base as usize..]{v.mat[1]=body_id;}}
            for (level,range) in part.levels.iter_mut().enumerate(){
                let bytes=if level==0{
                    let block=buf.get(offset..offset+4*k).ok_or("short index list")?;offset+=4*k;block
                }else{
                    let header=lod.get(extra..extra+4).ok_or("short detail header")?;
                    let size=u32::from_le_bytes(header.try_into().unwrap())as usize*4;extra+=4;
                    let block=lod.get(extra..extra+size).ok_or("short detail list")?;extra+=size;block
                };
                let indices:&[u32]=bytemuck::try_cast_slice(bytes).map_err(|_|"misaligned indices")?;
                if !indices.len().is_multiple_of(3)||indices.iter().any(|&i|i as usize>=n){return Err("invalid car geometry".into())}
                let first=self.inds.len() as u32;
                self.inds.extend(indices.iter().map(|j|*j+base));
                if name!="wheels"&&part_id==0&&level==0{self.wipers(body_id);}
                *range=first..self.inds.len() as u32;
            }
        }
        if extra!=lod.len()||offset!=buf.len(){return Err("mismatched car pack".into())}
        Ok(model)
    }
}

impl Mesh{
    /// X is the radius along the arm, Y the normal distance to glass and Z
    /// the transverse offset. The scene vertex shader puts these on the curved pane.
    fn wipers(&mut self,body:u8){
        for arm in 0..if matches!(body,0|4){1}else{2}{
            let trim=mat(0x252a31,36,body,arm,104);
            let rubber=mat(0x13171c,36,body,arm,197);
            let (min,max)=if body==0{(0.296,1.203)}else if body==4{(0.153,0.842)}else if arm==0{(0.189,0.816)}else{(0.14,0.62)};
            let attach=(min+max)*0.5;
            let y=Vec3::Y;
            self.cylinder(vec3(0.,-0.04,0.),y*0.056,0.032,rubber,12);
            self.cylinder(y*0.054,y*0.06,0.02,trim,10);
            self.beam(vec3(0.,0.042,0.),vec3(0.12,0.048,-0.023),0.036,0.027,trim);
            self.beam(vec3(0.12,0.048,-0.023),vec3(attach-0.064,0.036,-0.024),0.016,0.012,trim);
            self.beam(vec3(attach-0.064,0.036,-0.024),vec3(attach,0.033,0.),0.013,0.012,trim);
            self.cube(vec3(attach,0.026,0.),vec3(0.058,0.033,0.026),trim);
            for segment in 0..17{
                let r=(segment as f32+0.5)/17.;
                let p=vec3(min+r*(max-min),0.008,0.);
                let width=(max-min)/17.+0.0001;
                let shape=1.-(2.*r-1.).abs();
                self.cube(p,vec3(width,0.011,0.0086),rubber);
                self.cube(p+y*(0.009+0.002*shape),vec3(width,0.009+0.004*shape,0.016),trim);
            }
        }
    }
}
