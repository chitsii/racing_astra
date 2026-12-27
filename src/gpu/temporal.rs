//! HDR temporal reconstruction. History belongs to the surface, never the
//! simulation. A screenshot and the subsequent present share one sample.
use super::*;
use crate::{camera,car::GRID,game::{Game,View}};
use glam::{Vec3,Mat4,Vec4};
use std::cell::{Cell,OnceCell};
use bytemuck::{Pod,Zeroable};

#[derive(Clone,Copy)]
struct Snapshot{
    eye:Vec3,forward:Vec3,vp:Mat4,models:[Mat4;GRID],focus:usize,
    lens:f32,clock:f32,reset:bool,pass:usize,
}
struct Surfaces{images:[Mips;2],uniform:Buffer}
#[derive(Default)]
pub(super) struct Temporal{
    history:OnceCell<Surfaces>,
    previous:Cell<Option<Snapshot>>,
    current:Cell<Option<Snapshot>>,
    phase:Cell<usize>,
    pending:Cell<bool>,
}
#[repr(C)]
#[derive(Clone,Copy,Pod,Zeroable)]
struct Reprojection{
    vp:Mat4,shift:Vec4,settings:Vec4,models:[Mat4;GRID],
}

// Halton bases 2 and 3, recentered for an eight-sample cycle.
const HALTON:[[f32;2];8]=[
    [0.0546875,-0.16666667],[-0.1953125,0.16666667],[0.3046875,-0.38888889],[-0.3203125,-0.05555556],
    [0.1796875,0.27777778],[-0.0703125,-0.27777778],[0.4296875,0.05555556],[-0.3828125,0.38888889],
];
impl Frame{
    pub fn stage(&self,g:&Game,view:&mut View,dt:f32){
        let t=&self.temporal;
        let [width,height,_]=self.hdr.size;
        let enabled=match g.profile.antialias{0=>g.profile.quality>0,1=>true,_=>false};
        if !enabled||width>self.w||height>self.h{
            t.current.set(None);t.previous.set(None);t.pending.set(false);return
        }
        let mut models=[Mat4::IDENTITY;GRID];
        let eye=camera::eye(&view.p);
        for (i,c) in view.cars.iter().enumerate().take(view.n){
            let mut body=camera::transforms(&g.track,c).1;
            body.w_axis-=eye.extend(0.);
            models[i]=body;
        }
        let p=&mut view.p;
        let (vp,forward)=p.projection(self.w as f32/self.h as f32);
        let old=t.previous.get();
        let reset=g.snap||dt>0.12||old.is_none_or(|s|s.focus!=view.focus||s.lens!=p.lens[3]
            ||s.eye.distance_squared(eye)>110.||s.forward.dot(forward)<0.954||(p.time-s.clock).abs()>0.18);
        let phase=if reset{0}else{t.phase.get()%HALTON.len()};
        let [x,y]=HALTON[phase];
        p.jitter=[2.*x/width as f32,2.*y/height as f32];
        t.current.set(Some(Snapshot{
            eye,forward,vp,models,focus:view.focus,clock:p.time,lens:p.lens[3],reset,pass:old.map_or(0,|s|s.pass^1),
        }));
        t.pending.set(true);
    }
}
impl Temporal{
    pub(super) fn resolve<'a>(&'a self,gpu:&Gpu,f:&'a Frame,e:&mut CommandEncoder)->&'a TextureView{
        let Some(now)=self.current.get()else{return &f.hdr.all};
        let [w,h,_]=f.hdr.size;
        let hist=self.history.get_or_init(||Surfaces{
            images:std::array::from_fn(|_|mips(&gpu.device,w,h,1,1,TextureUsages::STORAGE_BINDING)),
            uniform:gpu.device.create_buffer(&BufferDescriptor{
                label:Some("Temporal projection history"),size:size_of::<Reprojection>()as u64,
                usage:BufferUsages::UNIFORM|BufferUsages::COPY_DST,mapped_at_creation:false,
            }),
        });
        let output=&hist.images[now.pass].all;
        if self.pending.replace(false){
            let prev=self.previous.get().unwrap_or(now);
            let params=Reprojection{vp:prev.vp,shift:(now.eye-prev.eye).extend(now.focus as f32),
                settings:Vec4::new(if now.reset{0.}else{1.},0.,0.,0.),
                models:std::array::from_fn(|i|prev.models[i]*now.models[i].inverse())};
            gpu.queue.write_buffer(&hist.uniform,0,bytemuck::bytes_of(&params));
            let group=gpu.group(&gpu.layouts.temporal,&[
                (0,B::Uni(&gpu.globals)),(1,B::Uni(&hist.uniform)),(2,B::Tex(&f.hdr.all)),
                (3,B::Tex(&hist.images[now.pass^1].all)),
                (4,B::Tex(&f.surface_data)),(5,B::Samp(&gpu.clamp)),(6,B::Store(output)),
            ]);
            gpu.run(e,&gpu.pipes.temporal,&group,[w.div_ceil(8),h.div_ceil(8),1]);
            self.previous.set(Some(now));self.phase.set(if now.reset{1}else{self.phase.get().wrapping_add(1)});
        }
        output
    }
}
