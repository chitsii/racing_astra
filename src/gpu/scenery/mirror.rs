//! A separate perspective camera with its own depth buffer. Reuse the main
//! light, shadow, car and terrain buffers. Do not submit the player's chassis.
use super::*;
const WIDTH:u32=768;
const HEIGHT:u32=164;
const FOV:f32=21.8;

pub(super) struct Mirror{
    enabled:bool, view:Buffer, bindings:BindGroup, color:Mips, geometry:TextureView, depth:TextureView,
    pub(super) solid:Vec<Draw>, pub(super) glass:Vec<Draw>,
    origin:Vec3, forward:Vec3, up:Vec3, side:Vec3,
}
impl Mirror{
    pub(super) fn new(g:&Gpu,layout:&BindGroupLayout,objects:&Buffer,light:&Buffer,atlas:&TextureView)->Self{
        let d=&g.device;
        let view=d.create_buffer(&BufferDescriptor{label:Some("rear camera"),size:size_of::<Globals>()as u64,
            usage:BufferUsages::UNIFORM|BufferUsages::COPY_DST,mapped_at_creation:false});
        let bindings=g.group(layout,&[(0,B::Uni(&view)),(1,B::Read(objects)),(2,B::Uni(light)),(3,B::Tex(atlas)),
            (4,B::Samp(&g.rep)),(5,B::Tex(&g.sky.all)),(6,B::Samp(&g.clamp))]);
        let color=mips(d,WIDTH,HEIGHT,1,1,TextureUsages::RENDER_ATTACHMENT);
        let surface=|format|d.create_texture(&TextureDescriptor{
            label:Some("rear camera buffers"),size:color.tex.size(),mip_level_count:1,sample_count:1,dimension:TextureDimension::D2,
            format,usage:TextureUsages::RENDER_ATTACHMENT,view_formats:&[]
        }).create_view(&Default::default());
        let geometry=surface(TextureFormat::Rgba8Unorm);
        let depth=surface(TextureFormat::Depth32Float);
        Self{enabled:false,view,bindings,color,geometry,depth,solid:vec![],glass:vec![],
            origin:Vec3::ZERO,forward:Vec3::ZERO,up:Vec3::ZERO,side:Vec3::ZERO}
    }
    pub(super) fn prepare(&mut self,q:&Queue,p:&Params,t:&Track,c:&Car){
        self.solid.clear();self.glass.clear();
        self.enabled=p.lens[1]>0.5;
        if !self.enabled{return}
        let (pos,f,u,r)=crate::camera::driver_basis(t,c);
        self.origin=pos-f*0.93+u*1.344;
        self.forward=(-f-u*0.057).normalize();
        self.side=r;
        self.up=u;
        let mut p=p.clone();
        crate::camera::aim_up(&mut p,self.origin,self.origin+self.forward,u,FOV,0.);
        p.lens=[0.;4];
        let globals=p.globals(WIDTH,HEIGHT,0.,false,[0.;2]);
        q.write_buffer(&self.view,0,bytemuck::bytes_of(&globals));
    }
    pub(super) fn visible(&self,p:Vec3,r:f32)->bool{
        if !self.enabled{return false}
        let v=p-self.origin;
        let z=v.dot(self.forward);
        z> -r && z<344.+r && v.dot(self.side).abs()<z*0.962+r*1.55 && v.dot(self.up).abs()<z*0.283+r*1.31
    }
}

impl Scenery{
    pub(in crate::gpu) fn rear_image(&self)->&TextureView{&self.rear.color.all}
    pub(in crate::gpu) fn rear(&self,g:&Gpu,enc:&mut CommandEncoder){
        let mirror=&self.rear;
        if !mirror.enabled{return}
        let sea=g.sea_bindings(&mirror.view);
        for first in [true,false]{
            let color=[Some(RenderPassColorAttachment{
                view:&mirror.color.level[0],resolve_target:None,depth_slice:None,
                ops:Operations{load:if first{LoadOp::Clear(Color::BLACK)}else{LoadOp::Load},store:StoreOp::Store}
            }),Some(RenderPassColorAttachment{
                view:&mirror.geometry,resolve_target:None,depth_slice:None,
                ops:Operations{load:LoadOp::Clear(Color::TRANSPARENT),store:StoreOp::Discard}
            })];
            let mut r=enc.begin_render_pass(&RenderPassDescriptor{
                label:Some("rear-view mirror"),color_attachments:&color[..if first{2}else{1}],
                depth_stencil_attachment:Some(RenderPassDepthStencilAttachment{
                    view:&mirror.depth,stencil_ops:None,
                    depth_ops:Some(Operations{load:if first{LoadOp::Clear(0.)}else{LoadOp::Load},store:StoreOp::Store}),
                }),..Default::default()
            });
            if !first{
                r.set_bind_group(0,&sea,&[]);r.set_pipeline(&g.pipes.back);r.draw(0..3,0..1);
            }
            r.set_vertex_buffer(0,self.vertex.slice(..));r.set_vertex_buffer(1,self.slots.slice(..));
            r.set_index_buffer(self.index.slice(..),IndexFormat::Uint32);
            r.set_bind_group(0,&mirror.bindings,&[]);r.set_bind_group(1,&self.main,&[]);
            r.set_pipeline(if first{&self.opaque}else{&self.windows});
            let list=if first{&mirror.solid}else{&mirror.glass};
            for cmd in list{r.draw_indexed(cmd.range.clone(),0,cmd.obj..cmd.obj+1);}
        }
    }
}
