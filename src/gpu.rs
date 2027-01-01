use crate::params::{COLS, Globals, Params, ROWS};
use crate::wave;
use std::path::PathBuf;
use wgpu::{util::DeviceExt, *};
mod scenery;
mod effects;
#[cfg(test)]
mod metal_tests;
mod temporal;
pub use effects::Effects;
pub use scenery::Scenery;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn backends(args:&[String])->Result<Backends>{
    let available = if cfg!(target_os="macos"){Backends::METAL}
        else if cfg!(windows){Backends::VULKAN|Backends::DX12}
        else{Backends::VULKAN};
    let mut requested=Backends::empty();
    for (flag,api) in [("--dx12",Backends::DX12),("--vulkan",Backends::VULKAN),("--metal",Backends::METAL)]{
        if args.iter().any(|s|s==flag){requested|=api;}
    }
    if requested.is_empty(){return Ok(available)}
    if requested.bits().count_ones()>1{return Err("指定できる描画方式は１つだけです。".into())}
    if !available.contains(requested){return Err("この OS では指定された描画方式を使用できません。".into())}
    Ok(requested)
}

const HDR: TextureFormat = TextureFormat::Rgba16Float;
const N: u32 = 512;

#[derive(Clone, Copy)]
enum B<'a> {
    Uni(&'a Buffer),
    Read(&'a Buffer),
    Write(&'a Buffer),
    Tex(&'a TextureView),
    Store(&'a TextureView),
    Samp(&'a Sampler),
}

struct Mips {
    tex: Texture,
    all: TextureView,
    level: Vec<TextureView>,
    size: [u32; 3],
}

struct Pipes {
    temporal: ComputePipeline,
    evolve: ComputePipeline,
    fft_rows: ComputePipeline,
    fft_cols: ComputePipeline,
    assemble: ComputePipeline,
    mip: ComputePipeline,
    sky: ComputePipeline,
    lace: ComputePipeline,
    probe: ComputePipeline,
    noise: ComputePipeline,
    air: ComputePipeline,
    sea: RenderPipeline,
    back: RenderPipeline,
    post: RenderPipeline,
}

struct Layouts {
    temporal: BindGroupLayout,
    evolve: BindGroupLayout,
    fft: BindGroupLayout,
    assemble: BindGroupLayout,
    mip: BindGroupLayout,
    sky: BindGroupLayout,
    lace: BindGroupLayout,
    probe: BindGroupLayout,
    noise: BindGroupLayout,
    air: BindGroupLayout,
    sea: BindGroupLayout,
    post: BindGroupLayout,
}

pub struct Gpu {
    pub fx:Option<Effects>,
    pub hud:Option<crate::ui::Canvas>,
    pub scene: Option<Scenery>,
    pub device: Device,
    pub queue: Queue,
    layouts: Layouts,
    pipes: Pipes,
    out: TextureFormat,
    globals: Buffer,
    data: Buffer,
    foam: Buffer,
    profile: Buffer,
    probe: Buffer,
    rows: Buffer,
    index: Buffer,
    index_count: u32,
    disp: Mips,
    slope: Mips,
    sky: Mips,
    lace: Mips,
    vol: TextureView,
    rep3: Sampler,
    rep: Sampler,
    clamp: Sampler,
    crest: [f32; 2],
    height: f32,
    laced: bool,
    ocean:bool,
    atmosphere:Option<[u32;5]>,
    cosmos:Option<Mips>,
}

pub struct Frame {
    temporal: temporal::Temporal,
    hdr: Mips,
    geo:TextureView,
    surface_data:TextureView,
    depth: TextureView,
    bloom: Mips,
    air: Mips,
    pub w: u32,
    pub h: u32,
}

fn shader_dir() -> PathBuf {
    crate::resources::path("shaders")
}

fn shader_source(files: &[&str]) -> Result<String> {
    let mut code = String::new();
    for f in std::iter::once(&"common").chain(files) {
        code += &std::fs::read_to_string(shader_dir().join(format!("{f}.wgsl")))?;
        code.push('\n');
    }
    Ok(code)
}

fn module(device: &Device, files: &[&str]) -> Result<ShaderModule> {
    let code = shader_source(files)?;
    Ok(device.create_shader_module(ShaderModuleDescriptor {
        label: files.last().copied(),
        source: ShaderSource::Wgsl(code.into()),
    }))
}

fn layout(device: &Device, vis: ShaderStages, at: &[(u32, char)]) -> BindGroupLayout {
    let buffer = |ty| BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None };
    let entries: Vec<_> = at
        .iter()
        .map(|&(binding, kind)| BindGroupLayoutEntry {
            binding,
            visibility: vis,
            count: None,
            ty: match kind {
                'u' => buffer(BufferBindingType::Uniform),
                'r' => buffer(BufferBindingType::Storage { read_only: true }),
                'w' => buffer(BufferBindingType::Storage { read_only: false }),
                't' => BindingType::Texture {
                    sample_type: TextureSampleType::Float { filterable: true },
                    view_dimension: TextureViewDimension::D2Array,
                    multisampled: false,
                },
                'x' => BindingType::Texture {
                    sample_type: TextureSampleType::Depth,
                    view_dimension: TextureViewDimension::D2Array,
                    multisampled: false,
                },
                'c' => BindingType::Texture {
                    sample_type: TextureSampleType::Float {filterable:true},
                    view_dimension: TextureViewDimension::Cube,
                    multisampled:false,
                },
                'p' => BindingType::Sampler(SamplerBindingType::Comparison),
                '3' => BindingType::Texture {
                    sample_type: TextureSampleType::Float { filterable: true },
                    view_dimension: TextureViewDimension::D3,
                    multisampled: false,
                },
                'v' => BindingType::StorageTexture {
                    access: StorageTextureAccess::WriteOnly,
                    format: HDR,
                    view_dimension: TextureViewDimension::D3,
                },
                'o' => BindingType::StorageTexture {
                    access: StorageTextureAccess::WriteOnly,
                    format: HDR,
                    view_dimension: TextureViewDimension::D2Array,
                },
                _ => BindingType::Sampler(SamplerBindingType::Filtering),
            },
        })
        .collect();
    device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &entries })
}

fn layouts(d: &Device) -> Layouts {
    let c = ShaderStages::COMPUTE;
    let r = ShaderStages::VERTEX_FRAGMENT;
    Layouts {
        temporal:layout(d,c,&[(0,'u'),(1,'u'),(2,'t'),(3,'t'),(4,'t'),(5,'s'),(6,'o')]),
        evolve: layout(d, c, &[(0, 'u'), (1, 'w')]),
        fft: layout(d, c, &[(1, 'w')]),
        assemble: layout(d, c, &[(0, 'u'), (1, 'r'), (2, 'w'), (3, 'o'), (4, 'o')]),
        mip: layout(d, c, &[(0, 't'), (1, 'o')]),
        sky: layout(d, c, &[(0, 'u'), (1, 'o')]),
        lace: layout(d, c, &[(1, 'o')]),
        probe: layout(d, c, &[(0, 'u'), (1, 'r'), (2, 'w'), (3, 't'), (4, 's')]),
        sea: layout(d, r, &[
            (0, 'u'), (1, 'r'), (2, 'r'), (3, 'r'), (4, 't'), (5, 't'), (6, 't'), (7, 't'), (8, 's'), (9, 's'), (10, '3'), (11, 's'),
        ]),
        post: layout(d, r, &[(0, 'u'), (1, 't'), (2, 't'), (3, 's'), (4, 't'),(5,'t'),(6,'t')]),
        noise: layout(d, c, &[(1, 'v')]),
        air: layout(d, c, &[(0, 'u'), (1, 'r'), (2, 'r'), (3, 't'), (4, 't'), (5, '3'), (6, 's'), (7, 's'), (8, 'o')]),
    }
}

fn pipes(d: &Device, l: &Layouts, out: TextureFormat) -> Result<Pipes> {
    let plan = |b: &BindGroupLayout| {
        d.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[b],
            push_constant_ranges: &[],
        })
    };
    let compute = |m: &ShaderModule, b: &BindGroupLayout, entry: &str| {
        d.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some(entry),
            layout: Some(&plan(b)),
            module: m,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            cache: None,
        })
    };
    let render = |m: &ShaderModule, b: &BindGroupLayout, vs: &str, fs: &str, format, depth: Option<(bool, CompareFunction)>| {
        d.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(fs),
            layout: Some(&plan(b)),
            vertex: VertexState { module: m, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: depth.map(|(write, cmp)| DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: write,
                depth_compare: cmp,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: m,
                entry_point: Some(fs),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL })],
            }),
            multiview: None,
            cache: None,
        })
    };
    d.push_error_scope(ErrorFilter::Validation);
    let fft = module(d, &["fft"])?;
    let sea = module(d, &["surface", "cloudfield", "sea"])?;
    let p = Pipes {
        temporal:compute(&module(d,&["temporal"])?,&l.temporal,"resolve"),
        evolve: compute(&module(d, &["evolve"])?, &l.evolve, "main"),
        fft_rows: compute(&fft, &l.fft, "rows"),
        fft_cols: compute(&fft, &l.fft, "cols"),
        assemble: compute(&module(d, &["assemble"])?, &l.assemble, "main"),
        mip: compute(&module(d, &["mip"])?, &l.mip, "main"),
        sky: compute(&module(d, &["observatory","sky"])? , &l.sky, "main"),
        lace: compute(&module(d, &["foamtex"])?, &l.lace, "main"),
        probe: compute(&module(d, &["surface", "probe"])?, &l.probe, "main"),
        noise: compute(&module(d, &["noise3"])?, &l.noise, "main"),
        air: compute(&module(d, &["surface", "cloudfield", "air"])?, &l.air, "main"),
        sea: render(&sea, &l.sea, "vs", "fs", HDR, Some((true, CompareFunction::Greater))),
        back: render(&sea, &l.sea, "sky_vs", "sky_fs", HDR, Some((false, CompareFunction::GreaterEqual))),
        post: render(&module(d, &["post"])?, &l.post, "vs", "fs", out, None),
    };
    match pollster::block_on(d.pop_error_scope()) {
        Some(e) => Err(e.to_string().into()),
        None => Ok(p),
    }
}

fn mips(d: &Device, w: u32, h: u32, layers: u32, levels: u32, extra: TextureUsages) -> Mips {
    let tex = d.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d { width: w, height: h, depth_or_array_layers: layers },
        mip_level_count: levels,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: HDR,
        usage: TextureUsages::TEXTURE_BINDING | extra,
        view_formats: &[],
    });
    let view = |base, count| {
        tex.create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2Array),
            base_mip_level: base,
            mip_level_count: count,
            ..Default::default()
        })
    };
    let level = (0..levels).map(|i| view(i, Some(1))).collect();
    let all = view(0, None);
    Mips { all, level, size: [w, h, layers], tex }
}

impl Gpu {
    /// Link DXC into the executable so Windows can start without loading
    /// compiler DLLs from the game directory or the process search path.
    pub fn instance(backends:Backends)->Result<Instance>{
        let mut desc=InstanceDescriptor{backends,..Default::default()};
        if backends.contains(Backends::DX12) {
            desc.backend_options.dx12.shader_compiler=Dx12Compiler::StaticDxc;
        }
        Ok(Instance::new(&desc))
    }
    pub fn new(instance: &Instance, surface: Option<&Surface<'_>>) -> Result<(Self, Adapter)> {
        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            compatible_surface: surface,
            ..Default::default()
        }))?;
        let info = adapter.get_info();
        println!("{} {:?}", info.name, info.backend);
        if !adapter.features().contains(Features::TEXTURE_COMPRESSION_BC){
            return Err("BC7 圧縮テクスチャに対応した GPU が必要です。".into());
        }
        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor {
            required_features: Features::TEXTURE_COMPRESSION_BC,
            required_limits: adapter.limits(),
            ..Default::default()
        }))?;
        let out = match surface {
            Some(s) => s
                .get_capabilities(&adapter)
                .formats
                .into_iter()
                .find(|f| matches!(f, TextureFormat::Rgba8Unorm | TextureFormat::Bgra8Unorm))
                .ok_or("8bit unorm surface required")?,
            None => TextureFormat::Rgba8Unorm,
        };
        let layouts = layouts(&device);
        let pipes = pipes(&device, &layouts, out)?;
        let buffer = |size: u64, usage| {
            device.create_buffer(&BufferDescriptor { label: None, size, usage, mapped_at_creation: false })
        };
        let st = BufferUsages::STORAGE | BufferUsages::COPY_DST;
        let texels = u64::from(N * N * 4);
        let mut idx = Vec::with_capacity(((COLS - 1) * (ROWS - 1) * 6) as usize);
        for r in 0..ROWS - 1 {
            for c in 0..COLS - 1 {
                let i = r * COLS + c;
                idx.extend([i, i + 1, i + COLS, i + 1, i + COLS + 1, i + COLS]);
            }
        }
        let index = device.create_buffer_init(&util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&idx),
            usage: BufferUsages::INDEX,
        });
        let sampler = |u, v, aniso| {
            device.create_sampler(&SamplerDescriptor {
                address_mode_u: u,
                address_mode_v: v,
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                mipmap_filter: FilterMode::Linear,
                anisotropy_clamp: aniso,
                ..Default::default()
            })
        };
        let s = TextureUsages::STORAGE_BINDING;
        let vol = device
            .create_texture(&TextureDescriptor {
                label: None,
                size: Extent3d { width: 128, height: 128, depth_or_array_layers: 128 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D3,
                format: HDR,
                usage: s | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let rep3 = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            address_mode_w: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let gpu = Self {
            fx:None,
            hud:None,
            scene: None,
            globals: buffer(size_of::<Globals>() as u64, BufferUsages::UNIFORM | BufferUsages::COPY_DST),
            data: buffer(texels * 32, st),
            foam: buffer(texels * 4, st),
            profile: buffer(wave::COUNT as u64 * 16, st),
            probe: buffer(16, st),
            rows: buffer(u64::from(ROWS) * 4, st),
            index_count: idx.len() as u32,
            index,
            disp: mips(&device, N, N, 4, 10, s),
            slope: mips(&device, N, N, 4, 10, s),
            sky: mips(&device, 512, 256, 1, 8, s),
            cosmos:None,
            lace: mips(&device, 2048, 2048, 1, 11, s),
            rep: sampler(AddressMode::Repeat, AddressMode::Repeat, 16),
            clamp: sampler(AddressMode::Repeat, AddressMode::ClampToEdge, 1),
            vol,
            rep3,
            crest: [0.; 2],
            height: 0.,
            laced: false,
            ocean:true,
            atmosphere:None,
            layouts,
            pipes,
            out,
            device,
            queue,
        };
        Ok((gpu, adapter))
    }

    pub fn out(&self) -> TextureFormat {
        self.out
    }

    pub fn frame(&self, w: u32, h: u32, ss: u32) -> Frame {
        self.scaled(w,h,ss as f32)
    }
    pub fn scaled(&self, w:u32,h:u32,scale:f32)->Frame{
        let (rw,rh)=((w as f32*scale).round().max(2.) as u32,(h as f32*scale).round().max(2.)as u32);
        let hdr = mips(&self.device, rw,rh, 1, 1, TextureUsages::RENDER_ATTACHMENT);
        let depth = self
            .device
            .create_texture(&TextureDescriptor {
                label: None,
                size: hdr.tex.size(),
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Depth32Float,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let bloom = mips(&self.device, (rw/2).max(128), (rh/2).max(1), 1, 8, TextureUsages::STORAGE_BINDING);
        let air = mips(&self.device, w, h, 1, 1, TextureUsages::STORAGE_BINDING);
        let data=self.device.create_texture(&TextureDescriptor{
            label:Some("G-buffer"),size:hdr.tex.size(),mip_level_count:1,sample_count:1,
            dimension:TextureDimension::D2,format:TextureFormat::Rgba8Unorm,
            usage:TextureUsages::RENDER_ATTACHMENT|TextureUsages::TEXTURE_BINDING,view_formats:&[]
        });
        let geo=data.create_view(&Default::default());
        let surface_data=data.create_view(&TextureViewDescriptor{dimension:Some(TextureViewDimension::D2Array),..Default::default()});
        Frame { temporal:Default::default(),hdr, geo,surface_data,depth, bloom, air, w, h }
    }

    fn group(&self, l: &BindGroupLayout, at: &[(u32, B)]) -> BindGroup {
        let entries: Vec<_> = at
            .iter()
            .map(|(binding, b)| BindGroupEntry {
                binding: *binding,
                resource: match b {
                    B::Uni(x) | B::Read(x) | B::Write(x) => x.as_entire_binding(),
                    B::Tex(v) | B::Store(v) => BindingResource::TextureView(v),
                    B::Samp(s) => BindingResource::Sampler(s),
                },
            })
            .collect();
        self.device.create_bind_group(&BindGroupDescriptor { label: None, layout: l, entries: &entries })
    }

    fn run(&self, e: &mut CommandEncoder, p: &ComputePipeline, g: &BindGroup, n: [u32; 3]) {
        let mut pass = e.begin_compute_pass(&Default::default());
        pass.set_pipeline(p);
        pass.set_bind_group(0, g, &[]);
        pass.dispatch_workgroups(n[0], n[1], n[2]);
    }

    fn downsample(&self, e: &mut CommandEncoder, m: &Mips) {
        for i in 1..m.level.len() {
            let g = self.group(&self.layouts.mip, &[(0, B::Tex(&m.level[i - 1])), (1, B::Store(&m.level[i]))]);
            let size = |v: u32| (v >> i).max(1).div_ceil(8);
            self.run(e, &self.pipes.mip, &g, [size(m.size[0]), size(m.size[1]), m.size[2]]);
        }
    }

    /// 海を dt だけ進める。
    pub fn simulate(&mut self, p: &Params, w: u32, h: u32, dt: f32, first: bool) {
        if self.height != p.height {
            let wave = wave::profile(p.height);
            self.queue.write_buffer(&self.profile, 0, bytemuck::cast_slice(&wave.table));
            self.crest = wave.crest;
            self.height = p.height;
        }
        self.queue.write_buffer(&self.globals, 0, bytemuck::bytes_of(&p.globals(w, h, dt, first, self.crest)));
        self.queue.write_buffer(&self.rows, 0, bytemuck::cast_slice(&p.rows(self.crest)));
        let l = &self.layouts;
        let mut e = self.device.create_command_encoder(&Default::default());
        if !self.laced {
            let g = self.group(&l.lace, &[(1, B::Store(&self.lace.level[0]))]);
            self.run(&mut e, &self.pipes.lace, &g, [256, 256, 1]);
            self.downsample(&mut e, &self.lace);
            let g = self.group(&l.noise, &[(1, B::Store(&self.vol))]);
            self.run(&mut e, &self.pipes.noise, &g, [32, 32, 32]);
        }
        // Only the coastal courses need the four ocean cascades. Their
        // spectral coefficients are time based so no intervening steps are needed.
        self.ocean=p.clock[1]>=0.&&matches!(p.clock[1] as usize,0|2|6|8|12|13);
        if self.ocean{
        let g = self.group(&l.evolve, &[(0, B::Uni(&self.globals)), (1, B::Write(&self.data))]);
        self.run(&mut e, &self.pipes.evolve, &g, [N / 8, N / 8, 4]);
        let g = self.group(&l.fft, &[(1, B::Write(&self.data))]);
        self.run(&mut e, &self.pipes.fft_rows, &g, [1, N, 4]);
        self.run(&mut e, &self.pipes.fft_cols, &g, [1, N, 4]);
        let g = self.group(&l.assemble, &[
            (0, B::Uni(&self.globals)),
            (1, B::Read(&self.data)),
            (2, B::Write(&self.foam)),
            (3, B::Store(&self.disp.level[0])),
            (4, B::Store(&self.slope.level[0])),
        ]);
        self.run(&mut e, &self.pipes.assemble, &g, [N / 8, N / 8, 4]);
        self.downsample(&mut e, &self.disp);
        self.downsample(&mut e, &self.slope);
        }
        // Clear daytime scattering depends on weather and sun only. The
        // northern lights are animated, but can be sampled at a lower rate.
        let aurora=if p.sun_el<0.&&p.clock[1]==4.{(p.time*30.).floor()}else if p.clock[1]==11.{p.weather[3]}else{0.};
        let key=[p.sun_el,p.sun_az,p.storm,p.clock[1],aurora].map(f32::to_bits);
        if self.atmosphere!=Some(key){
        self.atmosphere=Some(key);
        let g = self.group(&l.sky, &[(0, B::Uni(&self.globals)), (1, B::Store(&self.sky.level[0]))]);
        self.run(&mut e, &self.pipes.sky, &g, [64, 32, 1]);
        self.downsample(&mut e, &self.sky);
        // Use the small irradiance map for reflections. At orbital altitude
        // individual clusters and clouds need a higher resolution background.
        if p.clock[1]==crate::track::QUASAR as f32{
            let width=if p.weather[3]<0.5{2048}else{4096};
            if self.cosmos.as_ref().is_none_or(|m|m.size[0]!=width){
                self.cosmos=Some(mips(&self.device,width,width/2,1,1,TextureUsages::STORAGE_BINDING));
            }
            if let Some(space)=&self.cosmos{
                let g=self.group(&l.sky,&[(0,B::Uni(&self.globals)),(1,B::Store(&space.level[0]))]);
                self.run(&mut e,&self.pipes.sky,&g,[width/8,width/16,1]);
            }
        }else{self.cosmos=None;}
        }
        if self.ocean{
        let g = self.group(&l.probe, &[
            (0, B::Uni(&self.globals)),
            (1, B::Read(&self.profile)),
            (2, B::Write(&self.probe)),
            (3, B::Tex(&self.disp.all)),
            (4, B::Samp(&self.rep)),
        ]);
        self.run(&mut e, &self.pipes.probe, &g, [1, 1, 1]);
        }
        self.queue.submit([e.finish()]);
        self.laced = true;
    }

    fn sea_bindings(&self, globals:&Buffer) -> BindGroup {
        let l = &self.layouts;
        self.group(&l.sea, &[
            (0, B::Uni(globals)),
            (1, B::Read(&self.profile)),
            (2, B::Read(&self.probe)),
            (3, B::Read(&self.rows)),
            (4, B::Tex(&self.disp.all)),
            (5, B::Tex(&self.slope.all)),
            (6, B::Tex(self.cosmos.as_ref().map_or(&self.sky.all,|space|&space.all))),
            (7, B::Tex(&self.lace.all)),
            (8, B::Samp(&self.rep)),
            (9, B::Samp(&self.clamp)),
            (10, B::Tex(&self.vol)),
            (11, B::Samp(&self.rep3)),
        ])
    }
    pub fn draw(&self, f: &Frame, target: &TextureView) {
        let l=&self.layouts;
        let mut e=self.device.create_command_encoder(&Default::default());
        let sea=self.sea_bindings(&self.globals);
        if let (Some(hud),Some(scene))=(&self.hud,&self.scene){hud.paint_instruments(&mut e,&scene.instruments);}
        if let Some(world)=&self.scene {world.prepass(&mut e);world.rear(self,&mut e);}
        let ops = Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Store };
        {
            let mut pass = e.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &f.hdr.level[0], resolve_target: None, ops, depth_slice: None,
                }),Some(RenderPassColorAttachment{
                    view:&f.geo,resolve_target:None,
                    ops:Operations{load:LoadOp::Clear(Color::TRANSPARENT),store:StoreOp::Store},depth_slice:None,
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &f.depth,
                    depth_ops: Some(Operations { load: LoadOp::Clear(0.), store: StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            if let Some(world)=&self.scene {world.opaque(&mut pass);}
        }
        {
            let mut pass=e.begin_render_pass(&RenderPassDescriptor{
                color_attachments:&[Some(RenderPassColorAttachment{
                    view:&f.hdr.level[0],resolve_target:None,depth_slice:None,
                    ops:Operations{load:LoadOp::Load,store:StoreOp::Store},
                })],
                depth_stencil_attachment:Some(RenderPassDepthStencilAttachment{
                    view:&f.depth,depth_ops:Some(Operations{load:LoadOp::Load,store:StoreOp::Store}),stencil_ops:None
                }),
                ..Default::default()
            });
            pass.set_bind_group(0, &sea, &[]);
            if self.ocean{
                pass.set_pipeline(&self.pipes.sea);
                pass.set_index_buffer(self.index.slice(..), IndexFormat::Uint32);
                pass.draw_indexed(0..self.index_count, 0, 0..1);
            }
            pass.set_pipeline(&self.pipes.back);
            pass.draw(0..3, 0..1);
            if let Some(world)=&self.scene {world.glass(&mut pass);}
            if let Some(fx)=&self.fx{fx.paint(&mut pass);}
        }
        if let Some(scene)=&self.scene{scene.windshield(&mut e,f);}
        let hdr=f.temporal.resolve(self,f,&mut e);
        let g = self.group(&l.air, &[
            (0, B::Uni(&self.globals)),
            (1, B::Read(&self.profile)),
            (2, B::Read(&self.probe)),
            (3, B::Tex(hdr)),
            (4, B::Tex(&self.sky.all)),
            (5, B::Tex(&self.vol)),
            (6, B::Samp(&self.rep3)),
            (7, B::Samp(&self.clamp)),
            (8, B::Store(&f.air.level[0])),
        ]);
        self.run(&mut e, &self.pipes.air, &g, [f.w.div_ceil(8), f.h.div_ceil(8), 1]);
        let g = self.group(&l.mip, &[(0, B::Tex(hdr)), (1, B::Store(&f.bloom.level[0]))]);
        self.run(&mut e, &self.pipes.mip, &g, [f.bloom.size[0].div_ceil(8), f.bloom.size[1].div_ceil(8), 1]);
        self.downsample(&mut e, &f.bloom);
        let post = self.group(&l.post, &[
            (0, B::Uni(&self.globals)),
            (1, B::Tex(hdr)),
            (2, B::Tex(&f.bloom.all)),
            (3, B::Samp(&self.clamp)),
            (4, B::Tex(&f.air.all)),
            (5, B::Tex(&f.surface_data)),
            (6, B::Tex(self.scene.as_ref().map_or(&f.hdr.all,|v|v.rear_image()))),
        ]);
        {
            let mut pass = e.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: target, resolve_target: None, ops, depth_slice: None,
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipes.post);
            pass.set_bind_group(0, &post, &[]);
            pass.draw(0..3, 0..1);
            if let Some(hud)=&self.hud{hud.paint(&mut pass);}
        }
        self.queue.submit([e.finish()]);
    }

    pub fn loading_screen(&self, target:&TextureView){
        let mut e=self.device.create_command_encoder(&Default::default());
        {
            let mut p=e.begin_render_pass(&RenderPassDescriptor{
                color_attachments:&[Some(RenderPassColorAttachment{view:target,resolve_target:None,depth_slice:None,
                    ops:Operations{load:LoadOp::Clear(Color::BLACK),store:StoreOp::Store}})],..Default::default()
            });
            if let Some(hud)=&self.hud{hud.paint(&mut p);}
        }
        self.queue.submit([e.finish()]);
    }

    pub fn wait(&self) -> Result<()> {

        self.device.poll(PollType::wait_indefinitely())?;
        Ok(())
    }

    /// 計測用に、画面へ出さず1枚描く。
    pub fn save_nothing(&self, f: &Frame) {
        let tex = self.device.create_texture(&TextureDescriptor {
            label: None, size: Extent3d { width: f.w, height: f.h, depth_or_array_layers: 1 },
            mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2,
            format: self.out, usage: TextureUsages::RENDER_ATTACHMENT, view_formats: &[],
        });
        self.draw(f, &tex.create_view(&Default::default()));
    }

    pub fn pixels(&self, f: &Frame) -> Result<Vec<u8>> {
        let size = Extent3d { width: f.w, height: f.h, depth_or_array_layers: 1 };
        let tex = self.device.create_texture(&TextureDescriptor {
            label: None, size, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2,
            format: self.out, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC, view_formats: &[],
        });
        self.draw(f, &tex.create_view(&Default::default()));
        let stride = (f.w * 4).next_multiple_of(256);
        let buf = self.device.create_buffer(&BufferDescriptor {
            label: None, size: u64::from(stride * f.h),
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false,
        });
        let mut e = self.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(
            tex.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &buf,
                layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(stride), rows_per_image: None },
            },
            size,
        );
        self.queue.submit([e.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        buf.slice(..).map_async(MapMode::Read, move |r| drop(tx.send(r)));
        self.wait()?;
        rx.recv()??;
        let data = buf.slice(..).get_mapped_range();
        let mut px = Vec::with_capacity((f.w * f.h * 3) as usize);
        for row in data.chunks_exact(stride as usize) {
            for p in row[..(f.w * 4) as usize].chunks_exact(4) {
                if self.out==TextureFormat::Bgra8Unorm{px.extend_from_slice(&[p[2],p[1],p[0]]);}
                else{px.extend_from_slice(&p[..3]);}
            }
        }
        Ok(px)
    }

    pub fn save(&self, f: &Frame, path: &str) -> Result<()> {
        let px = self.pixels(f)?;
        let file = std::io::BufWriter::new(std::fs::File::create(path)?);
        let mut enc = png::Encoder::new(file, f.w, f.h);
        enc.set_color(png::ColorType::Rgb);
        enc.set_compression(png::Compression::Fast);
        enc.write_header()?.write_image_data(&px)?;
        Ok(())
    }
}
