//! Retained glyph cache, immediate triangle stream. Text and vector shapes share one draw.
use crate::gpu::Result;
use wgpu::*;
use fontdue::{Font,FontSettings,Metrics};
use std::collections::HashMap;
use glam::{vec2,Vec2};
use bytemuck::{Pod,Zeroable};
const W:u32=4096;
const H:u32=3072;
const LIMIT:usize=180_000;
const WHITE:[f32;2]=[1.5/W as f32,1.5/H as f32];
#[derive(Clone,Copy,Pod,Zeroable)]
#[repr(C)]
struct Vertex{ pos:[f32;2],uv:[f32;2],tint:[u8;4] }
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum Face{Bold,Book,Speed,Jp}
#[derive(Clone,Copy)]
struct Glyph{m:Metrics,x:u32,y:u32}
#[derive(Clone,Copy)]
pub struct Hit{pub rect:[f32;4],pub row:usize,pub adjust:bool}
pub struct Canvas{
    panel:Option<u32>,
    fonts:Vec<Font>,cache:HashMap<(Face,char,u16),Glyph>,table:Texture,pixels:Vec<u8>,dirty:(u32,u32),
    x:u32,y:u32,band:u32,buffer:Buffer,group:BindGroup,pipe:RenderPipeline,
    verts:Vec<Vertex>,pub w:f32,pub h:f32,pub px:f32,pub hits:Vec<Hit>,pub opacity:f32,
}
pub fn a(c:u32,v:f32)->u32{c&0xffffff|(((1.-v.clamp(0.,1.))*255.).round()as u32)<<24}
impl Canvas{
    pub fn new(d:&Device,out:TextureFormat)->Result<Self>{
        let fonts=["Barlow-Bold","Barlow-Medium","BarlowCondensed-BoldItalic","UIJP"].into_iter()
            .map(|name|->Result<Font>{Ok(Font::from_bytes(std::fs::read(crate::resources::path(format!("assets/{name}.ttf")))?,FontSettings{scale:72.,..Default::default()})?)})
            .collect::<Result<_>>()?;
        let module=d.create_shader_module(ShaderModuleDescriptor{
            label:Some("HUD"),source:ShaderSource::Wgsl(include_str!("../../shaders/overlay.wgsl").into())});
        let pipe=d.create_render_pipeline(&RenderPipelineDescriptor{
            label:Some("ASTRA overlay"),layout:None,
            vertex:VertexState{module:&module,entry_point:Some("vert"),compilation_options:Default::default(),
                buffers:&[VertexBufferLayout{array_stride:size_of::<Vertex>()as u64,step_mode:VertexStepMode::Vertex,
                    attributes:&vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Unorm8x4]}]},
            fragment:Some(FragmentState{module:&module,entry_point:Some("frag"),compilation_options:Default::default(),
                targets:&[Some(ColorTargetState{format:out,blend:Some(BlendState::ALPHA_BLENDING),write_mask:ColorWrites::ALL})]}),
            primitive:Default::default(),depth_stencil:None,multisample:Default::default(),multiview:None,cache:None,
        });
        let table=d.create_texture(&TextureDescriptor{
            label:Some("type atlas"),size:Extent3d{width:W,height:H,depth_or_array_layers:1},format:TextureFormat::R8Unorm,
            dimension:TextureDimension::D2,mip_level_count:1,sample_count:1,usage:TextureUsages::COPY_DST|TextureUsages::TEXTURE_BINDING,view_formats:&[],
        });
        let sampler=d.create_sampler(&SamplerDescriptor{mag_filter:FilterMode::Linear,min_filter:FilterMode::Linear,..Default::default()});
        let group=d.create_bind_group(&BindGroupDescriptor{
            label:None,layout:&pipe.get_bind_group_layout(0),entries:&[
                BindGroupEntry{binding:0,resource:BindingResource::TextureView(&table.create_view(&Default::default()))},
                BindGroupEntry{binding:1,resource:BindingResource::Sampler(&sampler)},
            ]
        });
        let buffer=d.create_buffer(&BufferDescriptor{label:Some("UI vertices"),size:(size_of::<Vertex>()*LIMIT)as u64,usage:BufferUsages::VERTEX|BufferUsages::COPY_DST,mapped_at_creation:false});
        let mut pixels=vec![0u8;(W*H)as usize];
        for y in 0..4{for x in 0..4{pixels[y*W as usize+x]=255;}}
        Ok(Self{fonts,cache:HashMap::new(),table,pixels,dirty:(0,4),x:6,y:2,band:4,buffer,group,pipe,verts:vec![],panel:None,
            w:1920.,h:1080.,px:1.,hits:vec![],opacity:1.})
    }
    pub fn begin(&mut self,w:u32,h:u32){
        self.panel=None;
        let px=(w as f32/1700.).min(h as f32/1080.).max(0.001);
        if self.y+self.band+400>H||(px-self.px).abs()>0.085{
            self.pixels[(W*4)as usize..].fill(0);self.x=6;self.y=6;self.band=0;
            self.cache.clear();self.dirty=(0,6);
        }
        self.px=px;self.w=w as f32/px;self.h=h as f32/px;self.verts.clear();self.hits.clear();self.opacity=1.;
    }
    pub fn hit(&self,x:f32,y:f32)->Option<(usize,crate::game::Nav)>{
        use crate::game::Nav;
        let x=x/self.px;let y=y/self.px;
        for region in self.hits.iter().rev(){
            let [u,v,w,h]=region.rect;
            if (u..u+w).contains(&x)&&(v..v+h).contains(&y){
                return Some((region.row,if region.adjust{if x<u+w*0.57{Nav::Left}else{Nav::Right}}else{Nav::Accept}))
            }
        }None
    }
    pub fn upload(&mut self,q:&Queue){
        let (lo,hi)=self.dirty;
        if hi>lo{
            q.write_texture(TexelCopyTextureInfo{texture:&self.table,mip_level:0,origin:Origin3d{x:0,y:lo,z:0},aspect:TextureAspect::All},
                &self.pixels[(lo*W)as usize..(hi*W)as usize],TexelCopyBufferLayout{offset:0,bytes_per_row:Some(W),rows_per_image:None},
                Extent3d{width:W,height:hi-lo,depth_or_array_layers:1});
            self.dirty=(H,0);
        }
        assert!(self.verts.len()<=LIMIT);
        if !self.verts.is_empty(){q.write_buffer(&self.buffer,0,bytemuck::cast_slice(&self.verts));}
    }
    pub(super) fn instrument_layer(&mut self,draw:impl FnOnce(&mut Self)){
        let save=(self.w,self.h,self.px,self.opacity);
        self.panel=Some(self.verts.len()as u32);
        (self.w,self.h,self.px,self.opacity)=(1536.,400.,1.,1.);
        draw(self);
        (self.w,self.h,self.px,self.opacity)=save;
    }
    pub(crate) fn paint_instruments(&self,e:&mut CommandEncoder,view:&TextureView){
        let Some(offset)=self.panel else{return};
        let mut pass=e.begin_render_pass(&RenderPassDescriptor{
            label:Some("cockpit live telemetry"),
            color_attachments:&[Some(RenderPassColorAttachment{
                view,resolve_target:None,ops:Operations{load:LoadOp::Clear(Color::BLACK),store:StoreOp::Store},depth_slice:None,
            })],..Default::default()
        });
        self.paint_slice(&mut pass,offset..self.verts.len()as u32);
    }
    pub fn paint(&self,p:&mut RenderPass<'_>){
        self.paint_slice(p,0..self.panel.unwrap_or(self.verts.len()as u32));
    }
    fn paint_slice(&self,p:&mut RenderPass<'_>,range:std::ops::Range<u32>){
        if range.is_empty(){return}
        p.set_pipeline(&self.pipe);p.set_bind_group(0,&self.group,&[]);p.set_vertex_buffer(0,self.buffer.slice(..));
        p.draw(range,0..1);
    }
    fn glyph(&mut self,face:Face,c:char,size:u16)->Glyph{
        if let Some(&g)=self.cache.get(&(face,c,size)){return g}
        let (m,pixels)=self.fonts[face as usize].rasterize(c,size as f32);
        let (w,h)=(m.width as u32,m.height as u32);
        if self.x+w+3>W{self.x=2;self.y+=self.band+4;self.band=0;}
        if self.y+h+3>H{return Glyph{m:Default::default(),x:0,y:0}}
        let g=Glyph{m,x:self.x,y:self.y};
        for r in 0..m.height{
            let i=g.x as usize+(r+g.y as usize)*W as usize;
            self.pixels[i..i+m.width].copy_from_slice(&pixels[r*m.width..(r+1)*m.width]);
        }
        self.dirty.0=self.dirty.0.min(g.y-1);self.dirty.1=self.dirty.1.max(g.y+h+2);
        self.band=self.band.max(h);self.x+=w+4;
        self.cache.insert((face,c,size),g);g
    }
    fn vert(&mut self,p:Vec2,uv:[f32;2],c:u32){
        let [b,g,r,t]=c.to_le_bytes();
        self.verts.push(Vertex{pos:[p.x*2./self.w-1.,1.-p.y*2./self.h],uv,tint:[r,g,b,((255-t)as f32*self.opacity)as u8]});
    }
    pub fn quad(&mut self,p:[Vec2;4],colors:[u32;4]){
        for i in [0,1,2,2,3,0]{self.vert(p[i],WHITE,colors[i]);}
    }
    pub fn tri(&mut self,a:Vec2,b:Vec2,c:Vec2,color:u32){
        for p in [a,b,c]{self.vert(p,WHITE,color);}
    }
    pub fn box4(&mut self,x:f32,y:f32,w:f32,h:f32,cl:[u32;4]){
        self.quad([vec2(x,y),vec2(x+w,y),vec2(x+w,y+h),vec2(x,y+h)],cl);
    }
    pub fn rect(&mut self,x:f32,y:f32,w:f32,h:f32,col:u32){self.box4(x,y,w,h,[col;4]);}
    pub fn skew(&mut self,x:f32,y:f32,w:f32,h:f32,d:f32,col:u32){
        self.quad([vec2(x+d,y),vec2(x+w+d,y),vec2(x+w-d,y+h),vec2(x-d,y+h)],[col;4]);
    }
    pub fn shade(&mut self,x:f32,y:f32,w:f32,h:f32,l:u32,r:u32){self.box4(x,y,w,h,[l,r,r,l]);}
    pub fn fade(&mut self,x:f32,y:f32,w:f32,h:f32,t:u32,b:u32){self.box4(x,y,w,h,[t,t,b,b]);}
    pub fn line(&mut self,p:Vec2,q:Vec2,w:f32,color:u32){
        let n=(p-q).normalize_or_zero().perp();
        let v=n*(w*0.5-0.30/self.px).max(0.03);
        let aa=v+n*0.97/self.px;
        self.quad([p+v,q+v,q-v,p-v],[color;4]);
        let clr=a(color,0.);
        for s in [-1.,1.]{
            self.quad([p+aa*s,q+aa*s,q+v*s,p+v*s],[clr,clr,color,color]);
        }
    }
    pub fn path(&mut self,path:&[Vec2],w:f32,col:u32){
        for v in path.windows(2){self.line(v[0],v[1],w,col);}
    }
    pub fn arc(&mut self,p:Vec2,r:f32,b:f32,e:f32,w:f32,col:u32){
        let n=((e-b).abs()*r*0.32).ceil().clamp(1.,150.)as usize;
        let mut l=p+Vec2::from_angle(b)*r;
        for i in 1..=n{let k=b+(e-b)*i as f32/n as f32;let q=p+Vec2::from_angle(k)*r;self.line(l,q,w,col);l=q;}
    }
    pub fn glow(&mut self,p:Vec2,r:f32,c:u32,out:u32){
        let n=(r*1.24).clamp(16.,64.)as usize;
        let mut q=p+Vec2::X*r;
        for i in 1..=n{
            let t=p+Vec2::from_angle(i as f32*std::f32::consts::TAU/n as f32)*r;
            self.vert(p,WHITE,c);self.vert(q,WHITE,out);self.vert(t,WHITE,out);q=t;
        }
    }
    pub fn dot(&mut self,p:Vec2,r:f32,c:u32){self.glow(p,r,c,c);}
    fn font_size(&self,sz:f32)->u16{let px=sz*self.px;if px>86.{(px/4.).round().min(55.)as u16*4}else{px.round().max(12.)as u16}}
    fn face(&self,f:Face,c:char)->Face{if c.is_ascii(){f}else{Face::Jp}}
    pub fn width(&mut self,f:Face,s:&str,sz:f32,spacing:f32)->f32{
        let size=self.font_size(sz);let scale=sz/size as f32;
        (s.chars().map(|c|self.glyph(self.face(f,c),c,size).m.advance_width*scale+spacing).sum::<f32>()-spacing).max(0.)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self,f:Face,s:&str,x:f32,y:f32,sz:f32,col:u32,align:f32,spacing:f32)->f32{
        let size=self.font_size(sz);let scale=sz/size as f32;
        let mut cur=x-if align==0.{0.}else{self.width(f,s,sz,spacing)*align};
        for c in s.chars(){
            let face=self.face(f,c);
            let g=self.glyph(face,c,size);let m=g.m;
            if m.width>0&&m.height>0{
                let baseline=y+sz*if face==Face::Jp{0.378}else{0.35};
                let x=((cur+m.xmin as f32*scale)*self.px).round()/self.px;
                let y=((baseline-(m.ymin as f32+m.height as f32)*scale)*self.px).round()/self.px;
                let br=vec2(x,y)+vec2(m.width as f32,m.height as f32)*scale;
                let uv=|u:u32,v:u32|[u as f32/W as f32,v as f32/H as f32];
                let pts=[vec2(x,y),vec2(br.x,y),br,vec2(x,br.y)];
                let right=g.x+m.width as u32;let bottom=g.y+m.height as u32;
                let tex=[uv(g.x,g.y),uv(right,g.y),uv(right,bottom),uv(g.x,bottom)];
                for i in [0,1,2,2,3,0]{self.vert(pts[i],tex[i],col);}
            }
            cur+=m.advance_width*scale+spacing;
        }
        cur-spacing
    }
}
