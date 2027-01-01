//! Raster scene passes layered onto the ocean renderer. All cars share geometry.
use super::*;
mod mirror;
use crate::{car::Car,mesh::*,track::Track,world::World};
use bytemuck::{Pod,Zeroable};
use glam::{Vec3,Mat4,Vec4,vec3,vec4};
use std::ops::Range;
const SHADOW:u32=2048;
const REFLECT:u32=256;
const VIEWS:usize=9;

#[repr(C)]
#[derive(Clone,Copy,Pod,Zeroable)]
struct ViewInfo{vp:Mat4,eye:Vec4}
#[repr(C)]
#[derive(Clone,Copy,Pod,Zeroable)]
struct Lighting{
    shadow:[Mat4;3], center:Vec4, primary:Vec4,
    cars:[[Vec4;3];DRAW_CARS],flashes:[Vec4;2],furnace:[Vec4;12],
}

struct Draw{range:Range<u32>,obj:u32}

pub struct Scenery{
    vertex:Buffer,index:Buffer,slots:Buffer,objects:Buffer,light:Buffer,
    aux:[Buffer;VIEWS],
    shadow:[TextureView;3],capture:[TextureView;6],cube_depth:TextureView,
    magnet:Range<u32>,wings:[Range<u32>;2],wheels:Model,heat:[f32;DRAW_CARS],prior:f32,models:[Model;crate::car::CAR_COUNT],motion:Vec<crate::world::Motion>, batches:Vec<Batch>,
    base:BindGroup, main:BindGroup, second:[BindGroup;VIEWS],
    studio:bool,room:RenderPipeline,opaque:RenderPipeline,windows:RenderPipeline,depth:RenderPipeline,
    silhouette:RenderPipeline,reflect:RenderPipeline,
    visible:[Vec<Draw>;VIEWS+2],
    enabled:[bool;VIEWS],
    pub triangles:u32,
    rear:mirror::Mirror,
    film:RenderPipeline,wet_pane:Option<Draw>,
    pub(super) instruments:TextureView,
}
fn upload(d:&Device,name:&str,usage:BufferUsages,data:&[u8])->Buffer{
    d.create_buffer_init(&util::BufferInitDescriptor{label:Some(name),contents:data,usage})
}
fn bc_array(d:&Device,q:&Queue)->Result<TextureView>{
    const LAYERS:usize=160;
    let mut bytes=Vec::with_capacity(LAYERS*1398096);
    for path in ["assets/land.bin","assets/grove.bin","assets/graphics.bin","assets/region.bin","assets/decals.bin","assets/skyline.bin","assets/rally.bin","assets/events.bin","assets/basalt.bin","assets/junctions.bin","assets/river.bin","assets/harbor.bin","assets/transit.bin"]{
        use std::io::Read;
        std::fs::File::open(crate::resources::path(path))?.read_to_end(&mut bytes)?;
    }
    let extent=Extent3d{width:1024,height:1024,depth_or_array_layers:LAYERS as u32};
    if bytes.len()!=LAYERS*1398096{return Err(format!("Texture pack is incomplete ({} bytes)",bytes.len()).into())}
    let tex=d.create_texture_with_data(q,&TextureDescriptor{
        label:Some("PBR surfaces, canopy layers, circuit art"),size:extent,mip_level_count:9,sample_count:1,
        dimension:TextureDimension::D2,format:TextureFormat::Bc7RgbaUnorm,usage:TextureUsages::TEXTURE_BINDING,view_formats:&[],
    },util::TextureDataOrder::LayerMajor,&bytes);
    Ok(tex.create_view(&Default::default()))
}
fn target(d:&Device,fmt:TextureFormat,size:u32,layers:u32)->Texture{
    d.create_texture(&TextureDescriptor{label:None,size:Extent3d{width:size,height:size,depth_or_array_layers:layers},
        mip_level_count:1,sample_count:1,dimension:TextureDimension::D2,format:fmt,
        usage:TextureUsages::RENDER_ATTACHMENT|TextureUsages::TEXTURE_BINDING,view_formats:&[]})
}
fn layer(t:&Texture,i:usize)->TextureView{
    t.create_view(&TextureViewDescriptor{dimension:Some(TextureViewDimension::D2),base_array_layer:i as u32,
        array_layer_count:Some(1),..Default::default()})
}
impl Scenery{
    pub fn new(g:&Gpu,world:World)->Result<Self>{
        let d=&g.device;
        let r=ShaderStages::VERTEX_FRAGMENT;
        let globals=layout(d,r,&[(0,'u'),(1,'r'),(2,'u'),(3,'t'),(4,'s'),(5,'t'),(6,'s')]);
        let illumination=layout(d,r,&[(0,'x'),(1,'p'),(2,'c'),(3,'s'),(4,'t')]);
        let cluster=d.create_texture(&TextureDescriptor{
            label:Some("instrument panel"),size:Extent3d{width:1536,height:400,depth_or_array_layers:1},
            mip_level_count:1,sample_count:1,dimension:TextureDimension::D2,format:g.out(),
            usage:TextureUsages::RENDER_ATTACHMENT|TextureUsages::TEXTURE_BINDING,view_formats:&[],
        });
        let instruments=cluster.create_view(&Default::default());
        let cluster_tex=cluster.create_view(&TextureViewDescriptor{dimension:Some(TextureViewDimension::D2Array),..Default::default()});
        let secondary=layout(d,r,&[(0,'u')]);
        let camera=|second:&BindGroupLayout|d.create_pipeline_layout(&PipelineLayoutDescriptor{
            label:None,bind_group_layouts:&[&globals,second],push_constant_ranges:&[]});
        let plan=camera(&illumination);let fast=camera(&secondary);
        let sm=target(d,TextureFormat::Depth32Float,SHADOW,3);
        let cube=target(d,HDR,REFLECT,6);
        let cube_depth=target(d,TextureFormat::Depth32Float,REFLECT,1).create_view(&Default::default());
        let shadow=std::array::from_fn(|i|layer(&sm,i));
        let capture=std::array::from_fn(|i|layer(&cube,i));
        let sh_view=sm.create_view(&Default::default());
        let env=cube.create_view(&TextureViewDescriptor{dimension:Some(TextureViewDimension::Cube),..Default::default()});
        let pcf=d.create_sampler(&SamplerDescriptor{compare:Some(CompareFunction::LessEqual),
            mag_filter:FilterMode::Linear,min_filter:FilterMode::Linear,..Default::default()});
        let atlas=bc_array(d,&g.queue)?;
        let allocate=|size,usage|d.create_buffer(&BufferDescriptor{label:None,size,usage:usage|BufferUsages::COPY_DST,mapped_at_creation:false});
        // Feed the object slot as an instance attribute. D3D12 can return a local
        // SV_InstanceID for one-instance indexed draws with a nonzero base.
        let slots=upload(d,"Instance object indices",BufferUsages::VERTEX,
            bytemuck::cast_slice(&(0..MAX_OBJECTS as u32).collect::<Vec<_>>()));
        let objects=allocate((MAX_OBJECTS*size_of::<Object>())as u64,BufferUsages::STORAGE);
        let light=allocate(size_of::<Lighting>()as u64,BufferUsages::UNIFORM);
        let aux=std::array::from_fn(|_|allocate(size_of::<ViewInfo>()as u64,BufferUsages::UNIFORM));
        let base=g.group(&globals,&[(0,B::Uni(&g.globals)),(1,B::Read(&objects)),(2,B::Uni(&light)),(3,B::Tex(&atlas)),(4,B::Samp(&g.rep)),(5,B::Tex(&g.sky.all)),(6,B::Samp(&g.clamp))]);
        let rear=mirror::Mirror::new(g,&globals,&objects,&light,&atlas);
        let main=g.group(&illumination,&[(0,B::Tex(&sh_view)),(1,B::Samp(&pcf)),(2,B::Tex(&env)),(3,B::Samp(&g.clamp)),(4,B::Tex(&cluster_tex))]);
        let second=std::array::from_fn(|i|g.group(&secondary,&[(0,B::Uni(&aux[i]))]));
        d.push_error_scope(ErrorFilter::Validation);
        let shader=module(d,&["scene","studio","stunt","meridian","lit"])?;
        let depths=module(d,&["scene","capture"])?;
        let pipeline=|pl:&PipelineLayout,m:&ShaderModule,vs:&str,fs:Option<&str>,depth_only:bool,glass:bool|{
            let vbuf=VertexBufferLayout{array_stride:size_of::<Vertex>()as u64,step_mode:VertexStepMode::Vertex,
                attributes:&vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x2,3=>Unorm8x4,4=>Uint8x4]};
            let streams=[vbuf,VertexBufferLayout{array_stride:4,step_mode:VertexStepMode::Instance,
                attributes:&vertex_attr_array![5=>Uint32]}];
            let colors=[Some(ColorTargetState{format:HDR,blend:glass.then_some(BlendState{
                color:BlendComponent{operation:BlendOperation::Add,src_factor:BlendFactor::SrcAlpha,dst_factor:BlendFactor::OneMinusSrcAlpha},
                alpha:BlendComponent{operation:BlendOperation::Add,src_factor:BlendFactor::Zero,dst_factor:BlendFactor::One}
            }),write_mask:ColorWrites::ALL}), Some(ColorTargetState{format:TextureFormat::Rgba8Unorm,blend:None,write_mask:ColorWrites::ALL})];
            d.create_render_pipeline(&RenderPipelineDescriptor{
                label:Some(fs.unwrap_or("Shadow solids")),layout:Some(pl),
                vertex:VertexState{module:m,entry_point:Some(vs),buffers:if vs=="room_vs"{&[]}else{&streams},compilation_options:Default::default()},
                primitive:PrimitiveState::default(),
                depth_stencil:Some(DepthStencilState{format:TextureFormat::Depth32Float,depth_write_enabled:!glass,
                    depth_compare:if depth_only{CompareFunction::Less}else{CompareFunction::Greater},
                    stencil:Default::default(),
                    bias:if depth_only{DepthBiasState{constant:2,slope_scale:2.,clamp:0.}}else{Default::default()}}),
                multisample:Default::default(),fragment:fs.map(|f| FragmentState{module:m,entry_point:Some(f),
                    targets:if depth_only{&[]}else if f=="opaque"||f=="room"{&colors}else if f=="film"{&colors[1..]}else{&colors[..1]},compilation_options:Default::default()}),
                multiview:None,cache:None,
            })
        };
        let room=pipeline(&plan,&shader,"room_vs",Some("room"),false,false);
        let opaque=pipeline(&plan,&shader,"vertex",Some("opaque"),false,false);
        let windows=pipeline(&plan,&shader,"vertex",Some("window"),false,true);
        let film=pipeline(&plan,&shader,"vertex",Some("film"),false,true);
        let depth=pipeline(&fast,&depths,"aux_vertex",None,true,false);
        let silhouette=pipeline(&fast,&depths,"aux_vertex",Some("masked"),true,false);
        let reflect=pipeline(&fast,&depths,"aux_vertex",Some("capture"),false,false);
        if let Some(e)=pollster::block_on(d.pop_error_scope()){return Err(e.to_string().into())}
        let World{mesh,wheels,models,motion,wings,magnet}=world;
        let vertex=upload(d,"Circuit vertices",BufferUsages::VERTEX,bytemuck::cast_slice(&mesh.verts));
        let index=upload(d,"Circuit triangles",BufferUsages::INDEX,bytemuck::cast_slice(&mesh.inds));
        Ok(Self{vertex,index,slots,objects,light,rear,shadow,capture,cube_depth,aux,instruments,wheels,wings,magnet,heat:[0.;DRAW_CARS],prior:-1.,models,motion,batches:mesh.batches,
            base,main,second,room,studio:false,opaque,windows,film,wet_pane:None,depth,silhouette,reflect,visible:std::array::from_fn(|_|Vec::new()),enabled:[true;VIEWS],triangles:0})
    }
    pub fn replace(&mut self,d:&Device,world:World){
        let World{mesh,wheels,models,motion,wings,magnet}=world;
        self.vertex=upload(d,"Circuit vertices",BufferUsages::VERTEX,bytemuck::cast_slice(&mesh.verts));
        self.index=upload(d,"Circuit triangles",BufferUsages::INDEX,bytemuck::cast_slice(&mesh.inds));
        self.models=models;self.wings=wings;self.magnet=magnet;self.wheels=wheels;self.heat=[0.;DRAW_CARS];self.motion=motion;self.batches=mesh.batches;
    }
    pub fn prepare(&mut self,q:&Queue,p:&Params,aspect:f32,t:&Track,cars:&[Car],focus:usize,ghost:Option<&Car>){
        let mut objects=[Object::default();MAX_OBJECTS];
        for (i,animation) in self.motion.iter().enumerate(){
            objects[FX_ID+i].model=animation.transform(p.time);
        }
        let mut lights=Lighting::zeroed();
        let eye=vec3(p.travel[0],p.eye,p.travel[1]);
        let (forward,up,plane)=p.axes();
        let fov=(p.fov.to_radians()*0.5).tan();
        let visible=|d:Vec3,r:f32|{
            let z=d.dot(forward);
            z> -r&&d.dot(plane).abs()<z*fov*aspect+r*(1.35+fov*aspect*0.68)&&d.dot(up).abs()<z*fov+r*(1.35+fov*0.44)
        };
        let (se,ce)=p.sun_el.abs().to_radians().sin_cos();let (sa,ca)=p.sun_az.to_radians().sin_cos();
        let sun=vec3(ce*ca,se,ce*sa);
        let primary=&cars[focus];
        self.studio=p.clock[1]<0.;
        self.enabled.fill(!self.studio);
        self.rear.prepare(q,p,t,primary);
        self.wet_pane=None;
        let origin=t.frame_at(primary.s,primary.lane).pos(primary.lane,1.03+primary.road_height(t));
        lights.primary=origin.extend(focus as f32);
        if t.id==crate::track::CALDERA&&!self.studio{
            lights.furnace=crate::world::heat_lights(t,primary.s,p.time);
        }
        // Closest two unique contacts illuminate the asphalt and car paint.
        let mut near=[f32::MAX;2];
        for (i,c) in cars.iter().enumerate(){
            if c.scrape<=0.01||!c.rail&&cars[..i].iter().any(|o|o.touch==c.touch&&o.scrape>0.01){continue}
            let (s,lane)=t.project_from(c.touch,c.s,c.lane);
            if (s-c.s).abs()>22.{continue}
            let point=t.frame_at(s,c.lane).pos(lane,0.47+c.road_height(t));
            let d=point.distance_squared(eye);
            if d>6400.||d>=near[1]{continue}
            let flash=(0.86+0.14*(p.time*118.).sin())*c.scrape*(0.51+0.95*c.impact);
            let j=usize::from(d>=near[0]);
            if j==0{near[1]=near[0];lights.flashes[1]=lights.flashes[0];}
            near[j]=d;
            lights.flashes[j]=point.extend(flash);
        }
        let (view_center,xr,yr)=(eye,Vec3::Y.cross(sun).normalize(),sun.cross(Vec3::Y.cross(sun)).normalize());
        lights.center=view_center.extend(0.);let mut solid_count=0;
        const RADII:[f32;3]=[25.,98.,421.];
        let mut anchors=[Vec3::ZERO;3];
        let mut infos=[ViewInfo::zeroed();VIEWS];
        for i in 0..3{
            let r=RADII[i];let unit=2.*r/SHADOW as f32;
            let snap=|v:Vec3|(v.dot(view_center)/unit).round()*unit;
            let c=snap(xr)*xr+snap(yr)*yr+snap(sun)*sun;
            anchors[i]=c;
            let l=c+sun*700.;
            let matrix=Mat4::orthographic_rh(-r,r,-r,r,1.,1500.)*Mat4::look_at_rh(l,c,Vec3::Y);
            lights.shadow[i]=matrix;
            infos[i]=ViewInfo{vp:matrix,eye:l.extend(i as f32)};
        }
        let axis=[Vec3::X,Vec3::NEG_X,Vec3::Y,Vec3::NEG_Y,Vec3::Z,Vec3::NEG_Z];
        for (i,d) in axis.iter().enumerate(){
            let u=if i==2{Vec3::NEG_Z}else if i==3{Vec3::Z}else{Vec3::Y};
            let proj=Mat4::from_scale(vec3(-1.,1.,1.))*Mat4::perspective_infinite_reverse_rh(std::f32::consts::FRAC_PI_2,1.,0.16);
            infos[3+i]=ViewInfo{vp:proj*Mat4::look_to_rh(origin,*d,u),eye:origin.extend(3.+i as f32)};
        }
        for (i,v) in infos.iter().enumerate(){q.write_buffer(&self.aux[i],0,bytemuck::bytes_of(v));}
        for v in &mut self.visible{v.clear()}
        let low=p.weather[3]<0.5;
        for batch in &self.batches{
            if self.studio{break;}
            let center=if batch.object==0{batch.center}else{objects[batch.object as usize].model.transform_point3(batch.center)};let r=batch.radius;
            let d=center-eye;let dist=d.length();
            let masked=batch.kind==FLORA||batch.kind==SMALL||batch.kind==CUTOUT;
            let near=batch.near;
            let far=if batch.kind==FLORA&&batch.near>0.||batch.kind==SMALL||batch.kind==DETAIL{batch.far*if low{0.73}else{1.}}else{batch.far};
            if dist<near||dist>far+r.min(if batch.kind==FLORA||batch.kind==LAND{0.}else{96.}){continue;}
            if visible(d,r){
                add(&mut self.visible[9],batch, false)
            }
            if batch.kind==SKYLINE{continue;}
            if self.rear.visible(center,r)&&batch.kind!=SMALL{add(&mut self.rear.solid,batch,false)}
            for i in 0..3{
                if (i==2&&batch.kind==SMALL)||(low && i>0 && batch.kind==FLORA){continue;}
                let u=center-anchors[i];let lim=RADII[i]+r;
                if u.dot(xr).abs()>lim||u.dot(yr).abs()>lim||u.dot(sun)< -lim{continue;}
                add(&mut self.visible[i],batch,masked)
            }
            if (center-origin).length()>r+if low{88.}else{232.}||batch.kind==SMALL{continue;}
            let h=center-origin;
            let ext=h.abs().max_element();
            for (i,dir) in axis.iter().enumerate(){
                let along=h.dot(*dir);
                if along> -r && along+r*1.42>=ext {add(&mut self.visible[i+3],batch,false)}
            }
        }
        let dt=p.time-self.prior;
        self.prior=p.time;
        if !(0.0..=0.25).contains(&dt)||p.clock[0]<0.||self.studio{self.heat.fill(0.);}
        for (id,car) in cars.iter().chain(ghost).enumerate(){
            // Disc thermal glow is visual only, excluded from rollback state.
            let air=car.speed()/68.;
            let heat=&mut self.heat[id];
            *heat=(*heat+dt.clamp(0.,0.1)*(car.brake*air*0.343-(0.104+air*0.132)* *heat)).clamp(0.,1.);
            let is_ghost=id>=cars.len();
            let retiring=id!=focus&&car.out_tick>0;
            let fade_out=(p.clock[0]-car.out_tick as f32*crate::car::DT)/0.948;
            if retiring&&fade_out>=1.{continue}
            // Keep the physical cabin aligned with its fixed camera through
            // a hit. Spectators and exterior cameras see the whole rotation.
            let mut actor=*car;
            if id==focus&&p.lens[3]>=2.{actor.act.spin=0;}
            let (chassis,body)=crate::camera::transforms(t,&actor);
            let pos=chassis.w_axis.truncate();
            let d=pos-eye;
            let distance=d.length();
            let f=chassis.x_axis.truncate();let side=chassis.z_axis.truncate();
            let model=&self.models[car.model];let color=linear(crate::car::PAINTS[car.paint].0);
            let lamps=if self.studio{0.42}else if t.covered(car.s,car.lane){1.}else{p.weather[1].max(p.weather[0])};
            if !is_ghost&&!retiring{
                let (base,front,right)=if p.clock[1]==-4.{
                    let (base,front,_,right)=crate::camera::basis(t,car);(base,front,right)
                }else{(pos,f,side)};
                lights.cars[solid_count]=[base.extend(car.brake),front.extend(lamps),right.extend(car.nitro())];
                solid_count+=1;lights.center.w=solid_count as f32;
            }
            let detail=distance*(if low{1.65}else{1.})*(fov/0.56).clamp(0.54,1.31);
            let level=if id==focus||detail<12.{0}else if detail<36.{1}else if detail<92.{2}else{3};
            let occlusion=if !self.studio&&id!=focus&&!is_ghost{
                crate::camera::occlusion(t,primary,car,eye,p.lens[3])
            }else{0.};
            let projection=occlusion>0.048;
            let transparent=projection||is_ghost||retiring||car.invuln>0.&&car.recovery>0.;
            let transparency=if is_ghost{
                let along=t.delta(car.s,primary.s);
                let across=car.lane-primary.lane;
                let fade=((along.hypot(across*1.6)-2.1)/4.8).clamp(0.,1.);
                // Fade as the pursuer passes through our car or the boom camera.
                if fade<0.01||distance<1.9{continue}
                2.+fade*fade*(3.-2.*fade)
            }else if retiring{4.+(1.-fade_out).clamp(0.,1.)}else if projection{(if p.lens[3]>=2.{8.}else{6.})+(1.-occlusion)}else if transparent{1.}else{0.};
            let wing=if p.clock[1]== -4.{if car.arc.trick==0{car.arc.phase}else{0.}}else{car.wing_open(t)};
            if wing>0.016&&distance<278.{
                for (j,range) in self.wings.iter().enumerate(){
                    let obj=WING_ID+id*2+j;
                    let sign=if j==0{-1.}else{1.};
                    let motion=crate::camera::wing_mount(sign,wing);
                    objects[obj]=Object{
                        model:body*motion,paint:color.extend(0.),
                        attrs:vec4(car.brake,lamps,car.speed(),transparency),
                        misc:vec4(wing,sign,car.gas,car.nitro())
                    };
                    let draw=||Draw{range:range.clone(),obj:obj as u32};
                    if visible(d,5.3){
                        self.visible[if transparent{10}else{9}].push(draw());
                        if self.studio{
                            objects[obj+2]=objects[obj];
                            self.visible[9].push(Draw{range:range.clone(),obj:(obj+2)as u32});
                        }
                    }
                    if !transparent{
                        if id!=focus&&self.rear.visible(pos,5.3){self.rear.solid.push(draw());}
                        for layer in 0..2{
                            if (pos-anchors[layer]).length()<RADII[layer]+6.{self.visible[layer].push(draw());}
                        }
                    }
                }
            }
            let induction=t.induction(car.s);
            for (part,stock) in model.iter().enumerate(){
                let custom=part>=3&&car.mods.wheel()!=0;
                let v=if custom{&self.wheels[if part<7{car.mods.wheel()-1}else{10}]}else{stock};
                if v.levels[0].is_empty()||distance>460.{continue}
                let obj=1+id*PARTS+part;
                let mut transform=if part>=3{chassis}else{body}*Mat4::from_translation(stock.pivot);
                if part==2{transform*=Mat4::from_rotation_x(car.steer*4.9)}
                if part>=3{
                    let steer=if (part-3)%4<2 {car.steer}else{0.};
                    transform=chassis*crate::camera::wheel_mount(stock.pivot,steer,induction);
                    if induction>0.039&&part<7&&distance<116.{
                        let coil=MAG_ID+id*4+part-3;
                        let side=stock.pivot.z.signum();
                        let size=(0.69+0.31*induction)*stock.pivot.y/0.352;
                        let radius=vec3(size,size,size*side);
                        objects[coil]=Object{
                            model:transform*Mat4::from_scale(radius),paint:color.extend(0.),
                            attrs:vec4(car.brake,lamps,car.speed(),transparency),
                            misc:vec4(induction,side,car.gas,car.nitro())
                        };
                        let draw=||Draw{range:self.magnet.clone(),obj:coil as u32};
                        if visible(d,3.6){self.visible[if transparent{10}else{9}].push(draw());}
                        if !transparent{
                            if !self.studio&&id!=focus&&self.rear.visible(pos,3.6){self.rear.solid.push(draw());}
                            if (pos-anchors[0]).length()<RADII[0]+3.{self.visible[0].push(draw());}
                        }
                    }
                    if part<7{transform*=Mat4::from_rotation_z(-car.axle);}
                    if custom{
                        let radius=stock.pivot.y/0.352;
                        transform*=Mat4::from_scale(vec3(radius,radius,stock.pivot.z.signum()*if car.model==0{0.929}else{1.}));
                    }
                }
                objects[obj]=Object{model:transform,paint:color.extend(car.mods.material(car.livery,car.model)),
                    attrs:vec4(car.brake,lamps,car.speed(),transparency),
                    misc:vec4(car.rpm/car.spec().redline,car.gear as f32,car.gas,if (3..7).contains(&part){*heat*if part<5{1.}else{0.81}}else{car.nitro()})};
                if visible(d,3.6){
                    if id==focus&&part==1&&p.weather[0]>0.7&&p.lens[3]==2.{
                        self.wet_pane=Some(Draw{range:v.levels[0].clone(),obj:obj as u32});
                    }
                    let list=if part==1||transparent{10}else{9};
                    self.visible[list].push(Draw{range:v.levels[level].clone(),obj:obj as u32});
                    if self.studio{
                        // Render the same vehicle into the polished floor via its virtual image.
                        objects[obj+PARTS]=objects[obj];
                        self.visible[list].push(Draw{range:v.levels[level].clone(),obj:(obj+PARTS) as u32});
                    }
                }
                if id!=focus&&!transparent&&self.rear.visible(pos,3.6){
                    let list=if part==1{&mut self.rear.glass}else{&mut self.rear.solid};
                    list.push(Draw{range:v.levels[level.max(if distance<21.{1}else{2})].clone(),obj:obj as u32});
                }
                if !low&&id!=focus&&!transparent&&distance<46.{
                    let h=pos-origin;
                    let ext=h.abs().max_element();
                    for (j,dir) in axis.iter().enumerate(){
                        let along=h.dot(*dir);
                        if along> -2.98 && along+3.16>=ext{
                            self.visible[j+3].push(Draw{range:v.levels[3].clone(),obj:obj as u32});
                        }
                    }
                }
                if !transparent&&part!=1{
                    for i in 0..3{
                        let u=pos-anchors[i];let lim=RADII[i]+3.;
                        if u.dot(xr).abs()<lim&&u.dot(yr).abs()<lim&&(i==0||part==0){
                            self.visible[i].push(Draw{range:v.levels[level.max((i+1).min(3))].clone(),obj:obj as u32});
                        }
                    }
                }
            }
        }
        self.triangles=self.visible[9].iter().map(|v|(v.range.end-v.range.start)/3).sum();
        q.write_buffer(&self.light,0,bytemuck::bytes_of(&lights));
        q.write_buffer(&self.objects,0,bytemuck::cast_slice(&objects));
    }
    fn bind(&self,r:&mut RenderPass<'_>){
        r.set_vertex_buffer(0,self.vertex.slice(..));r.set_vertex_buffer(1,self.slots.slice(..));
        r.set_index_buffer(self.index.slice(..),IndexFormat::Uint32);
        r.set_bind_group(0,&self.base,&[]);
    }
    pub(super) fn prepass(&self,encoder:&mut CommandEncoder){
        for i in 0..VIEWS{
            if !self.enabled[i]{continue;}
            let map=i<3;
            let color=[Some(RenderPassColorAttachment{
                view:&self.capture[i.saturating_sub(3)],resolve_target:None,
                ops:Operations{load:LoadOp::Clear(Color::TRANSPARENT),store:StoreOp::Store},depth_slice:None,
            })];
            let mut pass=encoder.begin_render_pass(&RenderPassDescriptor{
                color_attachments:if map{&[]}else{&color},
                depth_stencil_attachment:Some(RenderPassDepthStencilAttachment{
                    view:if map{&self.shadow[i]}else{&self.cube_depth},
                    depth_ops:Some(Operations{load:LoadOp::Clear(if map{1.}else{0.}),store:if map{StoreOp::Store}else{StoreOp::Discard}}),
                    stencil_ops:None
                }),..Default::default()
            });
            self.bind(&mut pass);
            pass.set_bind_group(1,&self.second[i],&[]);
            pass.set_pipeline(if map{&self.depth}else{&self.reflect});
            let mut mask=false;
            for draw in &self.visible[i]{
                let test=draw.obj&0x8000_0000!=0;
                if mask!=test{
                    mask=test;pass.set_pipeline(if test{&self.silhouette}else{&self.depth});
                }
                let obj=draw.obj&0x7fff_ffff;
                pass.draw_indexed(draw.range.clone(),0,obj..obj+1);
            }
        }
    }
    fn render(&self,r:&mut RenderPass<'_>,i:usize,pipe:&RenderPipeline){
        self.bind(r);r.set_pipeline(pipe);r.set_bind_group(1,&self.main,&[]);
        for cmd in &self.visible[i]{r.draw_indexed(cmd.range.clone(),0,cmd.obj..cmd.obj+1);}
    }
    pub(super) fn opaque(&self,r:&mut RenderPass<'_>){
        self.render(r,9,&self.opaque);
        if self.studio{r.set_pipeline(&self.room);r.draw(0..3,0..1);}
    }
    pub(super) fn glass(&self,r:&mut RenderPass<'_>){self.render(r,10,&self.windows)}
    /// Stamp refraction vectors only at visible drops. Other pixels retain
    /// their normal and surface classification for lighting and wet-road SSR.
    pub(super) fn windshield(&self,enc:&mut CommandEncoder,f:&Frame){
        let Some(glass)=&self.wet_pane else{return};
        let mut pass=enc.begin_render_pass(&RenderPassDescriptor{
            label:Some("water film on cockpit glass"),
            color_attachments:&[Some(RenderPassColorAttachment{
                view:&f.geo,depth_slice:None,resolve_target:None,
                ops:Operations{load:LoadOp::Load,store:StoreOp::Store},
            })],
            depth_stencil_attachment:Some(RenderPassDepthStencilAttachment{
                view:&f.depth,depth_ops:Some(Operations{load:LoadOp::Load,store:StoreOp::Store}),stencil_ops:None,
            }),..Default::default()
        });
        self.bind(&mut pass);pass.set_pipeline(&self.film);pass.set_bind_group(1,&self.main,&[]);
        pass.draw_indexed(glass.range.clone(),0,glass.obj..glass.obj+1);
    }
}
fn add(list:&mut Vec<Draw>,batch:&Batch,mask:bool){
    let obj=batch.object|if mask{0x8000_0000}else{0};
    if let Some(last)=list.last_mut()&&last.obj==obj&&last.range.end==batch.range.start{
        last.range.end=batch.range.end;
    }else{list.push(Draw{range:batch.range.clone(),obj});}
}
