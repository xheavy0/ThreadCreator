//! Native GPU 3D renderer & Rune `Compositor` for ThreadCreator.
//! Renders the 3D flat-shaded terrain (with contour lines & fog), all roads & 60+ 3D items,
//! and 2-pass depth-tested 3D grid/axis/border lines into offscreen `Rgba8Unorm` + `Depth32Float`
//! targets, then composites them directly into Rune's UI pass for the main viewport, Quad View,
//! and Camera Viewfinder PIP — plus on-demand GPU texture readback for PNG export & MCP screenshots.

use crate::catalog::world_mood;
use crate::mesh3d::{CameraFrame, CameraPose, LineInst, Scene3D, TriVert};
use bytemuck::{Pod, Zeroable};
use rune::compose::{Compositor, DeviceKey, Frame};
use std::collections::HashMap;
use std::sync::mpsc;

pub const SLOT_MAIN: u32 = 1;
pub const SLOT_QUAD_0: u32 = 2;
pub const SLOT_QUAD_1: u32 = 3;
pub const SLOT_QUAD_2: u32 = 4;
pub const SLOT_QUAD_3: u32 = 5;
pub const SLOT_VIEWFINDER: u32 = 6;

const TRI_WGSL: &str = r#"
struct Uniforms {
    m: mat4x4<f32>,
    eye: vec4<f32>,
    sky_fog: vec4<f32>,     // xyz = sky, w = fog_dist
    sun_dir_land: vec4<f32>,// xyz = sunDir, w = land_flag
    light: vec4<f32>,       // x = amb, y = sun, z = rim, w = fog_start
}
@group(0) @binding(0) var<uniform> u: Uniforms;

struct VsIn {
    @location(0) a: vec4<f32>,
}
struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) q: vec3<f32>,
    @location(1) col: vec3<f32>,
}

@vertex
fn vs(in: VsIn) -> VsOut {
    let q = in.a.xyz - u.eye.xyz;
    let k = in.a.w;
    let r = (k % 256.0) / 255.0;
    let g = (floor(k / 256.0) % 256.0) / 255.0;
    let b = floor(k / 65536.0) / 255.0;
    var out: VsOut;
    out.q = q;
    out.col = vec3<f32>(r, g, b);
    out.pos = u.m * vec4<f32>(q, 1.0);
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4<f32> {
    var n = cross(dpdx(in.q), dpdy(in.q));
    let nl = length(n);
    if (nl > 1e-6) {
        n = n / nl;
    } else {
        n = vec3<f32>(0.0, 0.0, 1.0);
    }
    if (dot(n, in.q) > 0.0) {
        n = -n;
    }
    let sun = max(dot(n, normalize(u.sun_dir_land.xyz)), 0.0);
    let rim = max(dot(n, normalize(vec3<f32>(0.55, 0.45, 0.35))), 0.0);
    let l = u.light.x + u.light.y * sun + u.light.z * rim + 0.08 * n.z;
    var k = in.col * l;
    if (u.sun_dir_land.w > 0.5) {
        let h = (in.q.z + u.eye.z) / 10.0;
        let w = fwidth(h);
        let d = abs(fract(h - 0.5) - 0.5);
        let line = (1.0 - smoothstep(0.0, 1.5 * w, d)) * (1.0 - smoothstep(0.15, 0.5, w));
        k = mix(k, k * 1.32 + vec3<f32>(0.025), line);
    }
    let fog_t = smoothstep(u.light.w, 1.0, length(in.q) / max(u.sky_fog.w, 1.0));
    k = mix(k, u.sky_fog.xyz, fog_t);
    return vec4<f32>(clamp(k, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
"#;

const LINE_WGSL: &str = r#"
struct LineUniforms {
    m: mat4x4<f32>,
    eye: vec4<f32>,
    res_near_alpha: vec4<f32>, // xy = half_res, z = near_clip, w = alpha_mul
}
@group(0) @binding(0) var<uniform> u: LineUniforms;

struct VsIn {
    @location(0) a: vec3<f32>,
    @location(1) b: vec3<f32>,
    @location(2) col: vec4<f32>,
    @location(3) wide: f32,
}
struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) col: vec4<f32>,
}

@vertex
fn vs(@builtin(vertex_index) vid: u32, in: VsIn) -> VsOut {
    var p = u.m * vec4<f32>((in.a - u.eye.xyz) * 0.997, 1.0);
    var q = u.m * vec4<f32>((in.b - u.eye.xyz) * 0.997, 1.0);
    var out: VsOut;
    out.col = in.col;
    let near_n = u.res_near_alpha.z;
    if (p.w < near_n && q.w < near_n) {
        out.pos = vec4<f32>(2.0, 2.0, 2.0, 1.0);
        return out;
    }
    let p0 = p;
    if (p.w < near_n) {
        p = mix(p, q, (near_n - p.w) / max(q.w - p.w, 1e-6));
    }
    if (q.w < near_n) {
        q = mix(q, p0, (near_n - q.w) / max(p0.w - q.w, 1e-6));
    }
    let res = max(u.res_near_alpha.xy, vec2<f32>(1.0, 1.0));
    var d = (q.xy / q.w - p.xy / p.w) * res;
    if (length(d) > 1e-4) {
        d = normalize(d);
    } else {
        d = vec2<f32>(1.0, 0.0);
    }
    var o = select(q, p, vid < 2u);
    let side = select(-0.5, 0.5, (vid % 2u) == 0u);
    let off = vec2<f32>(-d.y, d.x) * side * in.wide / res * o.w;
    o.x = o.x + off.x;
    o.y = o.y + off.y;
    out.pos = o;
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4<f32> {
    let a = in.col.a * u.res_near_alpha.w;
    return vec4<f32>(in.col.rgb * a, a);
}
"#;

const BLIT_WGSL: &str = r#"
struct Place {
    rect: vec4<f32>,
    viewport: vec2<f32>,
    encoded: f32,
    pad: f32,
}
var<immediate> place: Place;
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var filtering: sampler;

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs(@builtin(vertex_index) i: u32) -> Out {
    let corner = vec2<f32>(f32(i & 1u), f32(i >> 1u));
    let at = (place.rect.xy + corner * place.rect.zw) / place.viewport * 2.0 - 1.0;
    return Out(vec4<f32>(at.x, -at.y, 0.0, 1.0), corner);
}

@fragment
fn fs(in: Out) -> @location(0) vec4<f32> {
    let c = textureSample(image, filtering, in.uv).rgb;
    return vec4<f32>(select(pow(c, vec3<f32>(2.2)), c, place.encoded > 0.5), 1.0);
}
"#;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct TriUniforms {
    m: [f32; 16],
    eye: [f32; 4],
    sky_fog: [f32; 4],
    sun_dir_land: [f32; 4],
    light: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LineUniforms {
    m: [f32; 16],
    eye: [f32; 4],
    res_near_alpha: [f32; 4],
}

#[derive(Debug, Clone)]
pub struct SlotViewSpec {
    pub slot: u32,
    pub key: &'static str,
    pub pose: CameraPose,
    pub show_grid: bool,
    pub clean: bool,
    pub hide_cam_id: Option<u64>,
}

pub struct SnapshotJob {
    pub pose: CameraPose,
    pub width: u32,
    pub height: u32,
    pub clean: bool,
    pub hide_cam_id: Option<u64>,
    pub reply: mpsc::Sender<Result<Vec<u8>, String>>,
}

/// Interface implemented by the application state so `SceneCompositor` stays decoupled from UI layout.
pub trait Render3DState {
    fn sync_scene_for_gpu(&mut self);
    fn scene_3d(&self) -> &Scene3D;
    fn scene_box_3d(&self) -> ([f64; 3], [f64; 3]);
    fn mood_name(&self) -> &str;
    fn active_3d_slots(&self) -> Vec<SlotViewSpec>;
    fn is_animating_3d(&self) -> bool;
    fn take_snapshot_job(&mut self) -> Option<SnapshotJob>;
    fn record_viewport_rect(&mut self, slot: u32, rect: [f32; 4]);
}

struct OffscreenTarget {
    width: u32,
    height: u32,
    color_tex: rune_gpu::Texture,
    color_view: rune_gpu::TextureView,
    depth_view: rune_gpu::TextureView,
    blit_bg: rune_gpu::BindGroup,
    tri_land_ub: rune_gpu::Buffer,
    tri_body_ub: rune_gpu::Buffer,
    tri_land_bg: rune_gpu::BindGroup,
    tri_body_bg: rune_gpu::BindGroup,
    line_faint_ub: rune_gpu::Buffer,
    line_crisp_ub: rune_gpu::Buffer,
    line_faint_bg: rune_gpu::BindGroup,
    line_crisp_bg: rune_gpu::BindGroup,
}

impl OffscreenTarget {
    fn new(
        device: &rune_gpu::Device,
        ub_bgl: &rune_gpu::BindGroupLayout,
        blit_bgl: &rune_gpu::BindGroupLayout,
        sampler: &rune_gpu::Sampler,
        width: u32,
        height: u32,
    ) -> Self {
        use rune_gpu::{
            BindGroupDescriptor, BindGroupEntry, BufferDescriptor, BufferUsages,
            TextureUsages as TU,
        };
        let width = width.clamp(16, 4096);
        let height = height.clamp(16, 4096);
        let color_tex = device.create_texture(&rune_gpu::TextureDescriptor {
            label: Some("tc_color"),
            size: rune_gpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: rune_gpu::TextureDimension::D2,
            format: rune_gpu::TextureFormat::Rgba8Unorm,
            usage: TU::RENDER_ATTACHMENT | TU::TEXTURE_BINDING | TU::COPY_SRC,
            view_formats: &[],
        });
        let color_view = color_tex.create_view(&Default::default());
        let depth_tex = device.create_texture(&rune_gpu::TextureDescriptor {
            label: Some("tc_depth"),
            size: rune_gpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: rune_gpu::TextureDimension::D2,
            format: rune_gpu::TextureFormat::Depth32Float,
            usage: TU::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let depth_view = depth_tex.create_view(&Default::default());
        let blit_bg = device.create_bind_group(&BindGroupDescriptor {
            label: Some("tc_blit_bg"),
            layout: blit_bgl,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: rune_gpu::BindingResource::TextureView(&color_view),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: rune_gpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        let mk_ub = |label: &str, size: u64| {
            device.create_buffer(&BufferDescriptor {
                label: Some(label),
                size,
                usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let mk_bg = |buf: &rune_gpu::Buffer| {
            device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: ub_bgl,
                entries: &[BindGroupEntry { binding: 0, resource: buf.as_entire_binding() }],
            })
        };
        let tri_land_ub = mk_ub("tc_tri_land_ub", std::mem::size_of::<TriUniforms>() as u64);
        let tri_body_ub = mk_ub("tc_tri_body_ub", std::mem::size_of::<TriUniforms>() as u64);
        let tri_land_bg = mk_bg(&tri_land_ub);
        let tri_body_bg = mk_bg(&tri_body_ub);
        let line_faint_ub = mk_ub("tc_line_faint_ub", std::mem::size_of::<LineUniforms>() as u64);
        let line_crisp_ub = mk_ub("tc_line_crisp_ub", std::mem::size_of::<LineUniforms>() as u64);
        let line_faint_bg = mk_bg(&line_faint_ub);
        let line_crisp_bg = mk_bg(&line_crisp_ub);
        Self {
            width,
            height,
            color_tex,
            color_view,
            depth_view,
            blit_bg,
            tri_land_ub,
            tri_body_ub,
            tri_land_bg,
            tri_body_bg,
            line_faint_ub,
            line_crisp_ub,
            line_faint_bg,
            line_crisp_bg,
        }
    }
}

struct GpuBuf {
    buf: rune_gpu::Buffer,
    cap_bytes: u64,
    count: u32,
}

impl GpuBuf {
    fn new(device: &rune_gpu::Device, label: &str, min_bytes: u64) -> Self {
        let cap = min_bytes.max(256);
        let buf = device.create_buffer(&rune_gpu::BufferDescriptor {
            label: Some(label),
            size: cap,
            usage: rune_gpu::BufferUsages::VERTEX | rune_gpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self { buf, cap_bytes: cap, count: 0 }
    }

    fn upload<T: Pod>(&mut self, device: &rune_gpu::Device, queue: &rune_gpu::Queue, label: &str, data: &[T]) {
        self.count = data.len() as u32;
        if data.is_empty() {
            return;
        }
        let bytes: &[u8] = bytemuck::cast_slice(data);
        let needed = bytes.len() as u64;
        let should_shrink = self.cap_bytes > 512 * 1024 && needed * 4 < self.cap_bytes;
        if needed > self.cap_bytes || should_shrink {
            let new_cap = needed.next_power_of_two().max(4096);
            self.buf = device.create_buffer(&rune_gpu::BufferDescriptor {
                label: Some(label),
                size: new_cap,
                usage: rune_gpu::BufferUsages::VERTEX | rune_gpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.cap_bytes = new_cap;
        }
        queue.write_buffer(&self.buf, 0, bytes);
    }
}

struct GpuEngine {
    tri_pipe: rune_gpu::RenderPipeline,
    line_greater_pipe: rune_gpu::RenderPipeline,
    line_lequal_pipe: rune_gpu::RenderPipeline,
    ub_bgl: rune_gpu::BindGroupLayout,
    blit_module: rune_gpu::ShaderModule,
    blit_bgl: rune_gpu::BindGroupLayout,
    blit_sampler: rune_gpu::Sampler,
    blit_pipes: HashMap<rune_gpu::TextureFormat, rune_gpu::RenderPipeline>,
    land_buf: GpuBuf,
    body_buf: GpuBuf,
    grid_buf: GpuBuf,
    edge_buf: GpuBuf,
    land_ver: u64,
    body_ver: u64,
    lines_ver: u64,
    targets: HashMap<u32, OffscreenTarget>,
}

impl GpuEngine {
    fn new(device: &rune_gpu::Device) -> Self {
        use rune_gpu::{
            BindGroupLayoutDescriptor, BindGroupLayoutEntry,
            BindingType, BlendState, BufferBindingType,
            ColorTargetState, ColorWrites, CompareFunction, DepthBiasState, DepthStencilState,
            FragmentState, MultisampleState, PipelineLayoutDescriptor, PrimitiveState,
            PrimitiveTopology, RenderPipelineDescriptor, SamplerBindingType, SamplerDescriptor,
            ShaderModuleDescriptor, ShaderSource, ShaderStages, StencilState, TextureFormat,
            TextureSampleType, TextureViewDimension, VertexAttribute, VertexBufferLayout,
            VertexFormat, VertexState, VertexStepMode,
        };
        rune::gpu::register_wgsl_compiler();

        let tri_mod = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("tc_tri"),
            source: ShaderSource::Wgsl(TRI_WGSL.into()),
        });
        let line_mod = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("tc_line"),
            source: ShaderSource::Wgsl(LINE_WGSL.into()),
        });
        let blit_module = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("tc_blit"),
            source: ShaderSource::Wgsl(BLIT_WGSL.into()),
        });

        let ub_bgl = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("tc_ub_bgl"),
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX | ShaderStages::FRAGMENT,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let tri_pl = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("tc_tri_pl"),
            bind_group_layouts: &[Some(&ub_bgl)],
            immediate_size: 0,
        });
        let tri_attrs = [VertexAttribute {
            format: VertexFormat::Float32x4,
            offset: 0,
            shader_location: 0,
        }];
        let tri_pipe = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("tc_tri_pipe"),
            layout: Some(&tri_pl),
            vertex: VertexState {
                module: &tri_mod,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: std::mem::size_of::<TriVert>() as u64,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &tri_attrs,
                })],
            },
            fragment: Some(FragmentState {
                module: &tri_mod,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format: TextureFormat::Rgba8Unorm,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
            }),
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Less),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let line_attrs = [
            VertexAttribute { format: VertexFormat::Float32x3, offset: 0, shader_location: 0 },
            VertexAttribute { format: VertexFormat::Float32x3, offset: 12, shader_location: 1 },
            VertexAttribute { format: VertexFormat::Float32x4, offset: 24, shader_location: 2 },
            VertexAttribute { format: VertexFormat::Float32, offset: 40, shader_location: 3 },
        ];
        let make_line_pipe = |label: &str, cmp: CompareFunction| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&tri_pl),
                vertex: VertexState {
                    module: &line_mod,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[Some(VertexBufferLayout {
                        array_stride: std::mem::size_of::<LineInst>() as u64,
                        step_mode: VertexStepMode::Instance,
                        attributes: &line_attrs,
                    })],
                },
                fragment: Some(FragmentState {
                    module: &line_mod,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState {
                        format: TextureFormat::Rgba8Unorm,
                        blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                primitive: PrimitiveState {
                    topology: PrimitiveTopology::TriangleStrip,
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(DepthStencilState {
                    format: TextureFormat::Depth32Float,
                    depth_write_enabled: Some(false),
                    depth_compare: Some(cmp),
                    stencil: StencilState::default(),
                    bias: DepthBiasState::default(),
                }),
                multisample: MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let line_greater_pipe = make_line_pipe("tc_line_gt", CompareFunction::Greater);
        let line_lequal_pipe = make_line_pipe("tc_line_le", CompareFunction::LessEqual);

        let blit_bgl = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("tc_blit_bgl"),
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let blit_sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: rune_gpu::FilterMode::Linear,
            min_filter: rune_gpu::FilterMode::Linear,
            ..Default::default()
        });

        let mut engine = Self {
            tri_pipe,
            line_greater_pipe,
            line_lequal_pipe,
            ub_bgl,
            blit_module,
            blit_bgl,
            blit_sampler,
            blit_pipes: HashMap::new(),
            land_buf: GpuBuf::new(device, "tc_land", 4096),
            body_buf: GpuBuf::new(device, "tc_body", 4096),
            grid_buf: GpuBuf::new(device, "tc_grid", 2048),
            edge_buf: GpuBuf::new(device, "tc_edge", 1024),
            land_ver: 0,
            body_ver: 0,
            lines_ver: 0,
            targets: HashMap::new(),
        };
        for fmt in [
            TextureFormat::Bgra8Unorm,
            TextureFormat::Bgra8UnormSrgb,
            TextureFormat::Rgba8Unorm,
            TextureFormat::Rgba8UnormSrgb,
        ] {
            engine.blit_pipe_for(device, fmt);
        }
        engine
    }

    fn blit_pipe_for(
        &mut self,
        device: &rune_gpu::Device,
        format: rune_gpu::TextureFormat,
    ) -> &rune_gpu::RenderPipeline {
        let module = &self.blit_module;
        let bgl = &self.blit_bgl;
        self.blit_pipes.entry(format).or_insert_with(|| {
            let layout = device.create_pipeline_layout(&rune_gpu::PipelineLayoutDescriptor {
                label: Some("tc_blit_pl"),
                bind_group_layouts: &[Some(bgl)],
                immediate_size: 32,
            });
            device.create_render_pipeline(&rune_gpu::RenderPipelineDescriptor {
                label: Some("tc_blit_pipe"),
                layout: Some(&layout),
                vertex: rune_gpu::VertexState {
                    module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(rune_gpu::FragmentState {
                    module,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(format.into())],
                }),
                primitive: rune_gpu::PrimitiveState {
                    topology: rune_gpu::PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        })
    }

    fn sync_buffers(&mut self, device: &rune_gpu::Device, queue: &rune_gpu::Queue, scene: &Scene3D) {
        if self.land_ver != scene.land_version {
            self.land_buf.upload(device, queue, "tc_land", &scene.land_verts);
            self.land_ver = scene.land_version;
        }
        if self.body_ver != scene.body_version {
            self.body_buf.upload(device, queue, "tc_body", &scene.body_verts);
            self.body_ver = scene.body_version;
        }
        if self.lines_ver != scene.lines_version {
            self.grid_buf.upload(device, queue, "tc_grid", &scene.grid_lines);
            self.edge_buf.upload(device, queue, "tc_edge", &scene.edge_lines);
            self.lines_ver = scene.lines_version;
        }
    }

    fn render_into_target(
        &self,
        queue: &rune_gpu::Queue,
        encoder: &mut rune_gpu::CommandEncoder,
        target: &OffscreenTarget,
        logical_w: f64,
        logical_h: f64,
        scene: &Scene3D,
        scene_box: ([f64; 3], [f64; 3]),
        mood_name: &str,
        pose: CameraPose,
        show_grid: bool,
        clean: bool,
        hide_cam_id: Option<u64>,
    ) {
        let vw = logical_w.max(16.0);
        let vh = logical_h.max(16.0);
        let cam = CameraFrame::build(
            pose,
            vw,
            vh,
            scene_box,
            scene.land.as_ref(),
        );
        let md = world_mood(mood_name);
        let mat = cam.matrix_col_major();
        let eye = [cam.e[0] as f32, cam.e[1] as f32, cam.e[2] as f32, 0.0];
        let sky_fog = [md.sky[0], md.sky[1], md.sky[2], cam.fog as f32];
        let light = [md.amb, md.sun, md.rim, md.fog_start];

        let u_land = TriUniforms {
            m: mat,
            eye,
            sky_fog,
            sun_dir_land: [md.sun_dir[0], md.sun_dir[1], md.sun_dir[2], 1.0],
            light,
        };
        let u_body = TriUniforms {
            m: mat,
            eye,
            sky_fog,
            sun_dir_land: [md.sun_dir[0], md.sun_dir[1], md.sun_dir[2], 0.0],
            light,
        };
        queue.write_buffer(&target.tri_land_ub, 0, bytemuck::bytes_of(&u_land));
        queue.write_buffer(&target.tri_body_ub, 0, bytemuck::bytes_of(&u_body));

        let lu_faint = LineUniforms {
            m: mat,
            eye,
            res_near_alpha: [
                vw as f32 * 0.5,
                vh as f32 * 0.5,
                (cam.near * 1.01) as f32,
                0.3,
            ],
        };
        let lu_crisp = LineUniforms {
            m: mat,
            eye,
            res_near_alpha: [
                vw as f32 * 0.5,
                vh as f32 * 0.5,
                (cam.near * 1.01) as f32,
                1.0,
            ],
        };
        queue.write_buffer(&target.line_faint_ub, 0, bytemuck::bytes_of(&lu_faint));
        queue.write_buffer(&target.line_crisp_ub, 0, bytemuck::bytes_of(&lu_crisp));

        let land_runs = cam.seen_runs(&scene.land_chunks, None);
        let body_runs = cam.seen_runs(&scene.body_chunks, hide_cam_id);

        let mut pass = encoder.begin_render_pass(&rune_gpu::RenderPassDescriptor {
            label: Some("tc_3d_pass"),
            color_attachments: &[Some(rune_gpu::RenderPassColorAttachment {
                view: &target.color_view,
                depth_slice: None,
                resolve_target: None,
                ops: rune_gpu::Operations {
                    load: rune_gpu::LoadOp::Clear(rune_gpu::Color {
                        r: md.sky[0] as f64,
                        g: md.sky[1] as f64,
                        b: md.sky[2] as f64,
                        a: 1.0,
                    }),
                    store: rune_gpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(rune_gpu::RenderPassDepthStencilAttachment {
                view: &target.depth_view,
                depth_ops: Some(rune_gpu::Operations {
                    load: rune_gpu::LoadOp::Clear(1.0),
                    store: rune_gpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        // 1. Terrain triangles
        pass.set_pipeline(&self.tri_pipe);
        if self.land_buf.count > 0 && !land_runs.is_empty() {
            pass.set_bind_group(0, &target.tri_land_bg, &[]);
            pass.set_vertex_buffer(0, self.land_buf.buf.slice(..));
            for (first, count) in land_runs {
                pass.draw(first..first + count, 0..1);
            }
        }
        // 2. Road, arena, & item triangles
        if self.body_buf.count > 0 && !body_runs.is_empty() {
            pass.set_bind_group(0, &target.tri_body_bg, &[]);
            pass.set_vertex_buffer(0, self.body_buf.buf.slice(..));
            for (first, count) in body_runs {
                pass.draw(first..first + count, 0..1);
            }
        }
        // 3. 2-pass depth-tested 3D scene lines (grid + map border)
        let draw_lines_buf = |pass: &mut rune_gpu::RenderPass<'_>, buf: &GpuBuf| {
            if buf.count == 0 {
                return;
            }
            pass.set_vertex_buffer(0, buf.buf.slice(..));
            pass.set_pipeline(&self.line_greater_pipe);
            pass.set_bind_group(0, &target.line_faint_bg, &[]);
            pass.draw(0..4, 0..buf.count);
            pass.set_pipeline(&self.line_lequal_pipe);
            pass.set_bind_group(0, &target.line_crisp_bg, &[]);
            pass.draw(0..4, 0..buf.count);
        };
        if !clean && show_grid {
            draw_lines_buf(&mut pass, &self.grid_buf);
        }
        draw_lines_buf(&mut pass, &self.edge_buf);
    }

    fn capture_png(
        &self,
        device: &rune_gpu::Device,
        queue: &rune_gpu::Queue,
        scene: &Scene3D,
        scene_box: ([f64; 3], [f64; 3]),
        mood_name: &str,
        job: &SnapshotJob,
    ) -> Result<Vec<u8>, String> {
        let w = job.width.clamp(64, 3840);
        let h = job.height.clamp(64, 2160);
        let target = OffscreenTarget::new(device, &self.ub_bgl, &self.blit_bgl, &self.blit_sampler, w, h);
        let mut enc = device.create_command_encoder(&rune_gpu::CommandEncoderDescriptor {
            label: Some("tc_snap_enc"),
        });
        self.render_into_target(
            queue,
            &mut enc,
            &target,
            w as f64,
            h as f64,
            scene,
            scene_box,
            mood_name,
            job.pose,
            !job.clean,
            job.clean,
            job.hide_cam_id,
        );
        let row_bytes = w * 4;
        let padded_row = ((row_bytes + 255) / 256) * 256;
        let buf_size = (padded_row as u64) * (h as u64);
        let read_buf = device.create_buffer(&rune_gpu::BufferDescriptor {
            label: Some("tc_snap_readback"),
            size: buf_size,
            usage: rune_gpu::BufferUsages::COPY_DST | rune_gpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        enc.copy_texture_to_buffer(
            rune_gpu::TexelCopyTextureInfo {
                texture: &target.color_tex,
                mip_level: 0,
                origin: rune_gpu::Origin3d::ZERO,
                aspect: rune_gpu::TextureAspect::All,
            },
            rune_gpu::TexelCopyBufferInfo {
                buffer: &read_buf,
                layout: rune_gpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: Some(h),
                },
            },
            rune_gpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        queue.submit(std::iter::once(enc.finish()));
        let slice = read_buf.slice(..);
        let (tx, rx) = mpsc::channel();
        slice.map_async(rune_gpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        let _ = device.poll(rune_gpu::PollType::wait_indefinitely());
        rx.recv()
            .map_err(|_| "GPU readback channel closed".to_string())?
            .map_err(|e| format!("GPU buffer map failed: {e}"))?;
        let mapped = slice
            .get_mapped_range()
            .map_err(|e| format!("GPU map range failed: {e}"))?;
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for row in 0..h as usize {
            let start = row * padded_row as usize;
            rgba.extend_from_slice(&mapped[start..start + row_bytes as usize]);
        }
        drop(mapped);
        read_buf.unmap();
        rune::encode_png_rgba8(w, h, &rgba).map_err(|e| format!("PNG encode failed: {e}"))
    }
}

/// Top-level Rune `Compositor` rendering all active 3D viewports alongside Rune's native UI.
#[derive(Default)]
pub struct SceneCompositor {
    key: Option<DeviceKey>,
    engine: Option<GpuEngine>,
    animating: bool,
}

impl SceneCompositor {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<S: Render3DState + 'static> Compositor<S> for SceneCompositor {
    fn features(&self) -> rune_gpu::Features {
        rune_gpu::Features::IMMEDIATES
    }

    fn render(&mut self, f: &mut Frame<'_, S>) {
        if self.key != Some(f.device_key()) {
            self.key = Some(f.device_key());
            self.engine = Some(GpuEngine::new(f.device));
        }

        // Prepare UI first so `f.rt.presented(key)` has exact laid-out pixel rects for every 3D slot!
        f.rt.state.sync_scene_for_gpu();
        self.animating = f.rt.state.is_animating_3d();
        f.prepare_ui();

        let slots = f.rt.state.active_3d_slots();
        let mut slot_rects: Vec<(SlotViewSpec, f64, f64, u32, u32)> = Vec::new();
        for sp in slots {
            if let Some((r, scale)) = f.rt.presented(sp.key) {
                f.rt.state.record_viewport_rect(sp.slot, r);
                let lw = (r[2] as f64).max(16.0);
                let lh = (r[3] as f64).max(16.0);
                let pw = ((r[2] * scale).round() as u32).clamp(16, 4096);
                let ph = ((r[3] * scale).round() as u32).clamp(16, 4096);
                slot_rects.push((sp, lw, lh, pw, ph));
            }
        }

        let Some(engine) = self.engine.as_mut() else {
            return f.draw_ui();
        };

        let scene_box = f.rt.state.scene_box_3d();
        let mood = f.rt.state.mood_name().to_string();
        engine.sync_buffers(f.device, f.queue, f.rt.state.scene_3d());

        // Handle any pending offscreen PNG screenshot request
        while let Some(job) = f.rt.state.take_snapshot_job() {
            let res = engine.capture_png(f.device, f.queue, f.rt.state.scene_3d(), scene_box, &mood, &job);
            let _ = job.reply.send(res);
        }

        // Immediately release GPU textures/buffers for inactive slots (e.g. leaving Quad View,
        // deselecting a Camera Viewfinder PIP, or switching to 2D mode) so VRAM/RAM stays lean.
        engine
            .targets
            .retain(|slot, _| slot_rects.iter().any(|(sp, _, _, _, _)| sp.slot == *slot));

        // Ensure offscreen render targets exist at exact HiDPI pixel sizes and render 3D passes
        for (sp, lw, lh, pw, ph) in &slot_rects {
            let needs_new = engine
                .targets
                .get(&sp.slot)
                .is_none_or(|t| t.width != *pw || t.height != *ph);
            if needs_new {
                let t = OffscreenTarget::new(f.device, &engine.ub_bgl, &engine.blit_bgl, &engine.blit_sampler, *pw, *ph);
                engine.targets.insert(sp.slot, t);
            }
            if let Some(target) = engine.targets.get(&sp.slot) {
                engine.render_into_target(
                    f.queue,
                    f.encoder,
                    target,
                    *lw,
                    *lh,
                    f.rt.state.scene_3d(),
                    scene_box,
                    &mood,
                    sp.pose,
                    sp.show_grid,
                    sp.clean,
                    sp.hide_cam_id,
                );
            }
        }

        // Composite every rendered 3D target into its Rune UI effect slot!
        let (device, clear) = (f.device, f.rt.clear_color());
        f.ui.draw_with(f.encoder, f.target, clear, &mut |pass, site| {
            let has_target = engine.targets.contains_key(&site.mark);
            if !has_target {
                return;
            }
            let [x, y, w, h] = site.instance.rect;
            let place = [
                x - site.origin[0],
                y - site.origin[1],
                w,
                h,
                site.size[0] as f32,
                site.size[1] as f32,
                if site.srgb_blend { 1.0 } else { 0.0 },
                0.0,
            ];
            let pipe = engine.blit_pipe_for(device, site.format);
            pass.set_pipeline(pipe);
            if let Some(t) = engine.targets.get(&site.mark) {
                pass.set_bind_group(0, &t.blit_bg, &[]);
                pass.set_immediates(0, bytemuck::cast_slice(&place));
                pass.draw(0..4, 0..1);
            }
        });
    }

    fn release_gpu(&mut self) {
        self.engine = None;
        self.key = None;
    }

    fn animating(&self) -> bool {
        self.animating
    }
}
