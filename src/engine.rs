use std::collections::HashMap;
use std::time::Instant;

use bytemuck::{Pod, Zeroable};

use crate::catalogs::{find_shader, BLOOM_WGSL, COMPOSITE_WGSL, SHADERS, TEXT_BLUR_WGSL};
use crate::colors::hex_to_vec3;
use crate::state::AppState;
use crate::text_raster::TextRasterizer;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct BgUniforms {
    time_res_seed: [f32; 4],
    params: [f32; 4],
    mouse: [f32; 4],
    bg: [f32; 4],
    c1: [f32; 4],
    c2: [f32; 4],
    c3: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct BlurUniforms {
    dir_extract: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct CompUniforms {
    time_res: [f32; 4],
    post: [f32; 4],
    grade: [f32; 4],
    text_flags: [f32; 4],
    text_color: [f32; 4],
    text_accent: [f32; 4],
    shadow_color: [f32; 4],
    shadow_params: [f32; 4],
    text_bounds: [f32; 4],
    glass_params: [f32; 4],
}

struct Target {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    width: u32,
    height: u32,
}

impl Target {
    fn new(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
        extra_usage: wgpu::TextureUsages,
        label: &str,
    ) -> Self {
        let width = width.max(1);
        let height = height.max(1);
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | extra_usage,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Self {
            texture,
            view,
            width,
            height,
        }
    }
}

struct RenderTargets {
    scene: Target,
    bloom_a: Target,
    bloom_b: Target,
    bloom_c: Target,
    bloom_d: Target,
    bg_blur_a: Target,
    bg_blur_b: Target,
    bevel_a: Target,
    bevel_b: Target,
    shadow_a: Target,
    shadow_b: Target,
    text: wgpu::Texture,
    text_view: wgpu::TextureView,
    output: Target,
    width: u32,
    height: u32,
}

impl RenderTargets {
    fn create(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        hdr_format: wgpu::TextureFormat,
        output_extra: wgpu::TextureUsages,
    ) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let hw = (w >> 1).max(1);
        let hh = (h >> 1).max(1);
        let qw = (w >> 2).max(1);
        let qh = (h >> 2).max(1);
        let none = wgpu::TextureUsages::empty();

        let text = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("text-source"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let text_view = text.create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            scene: Target::new(device, w, h, hdr_format, none, "rt-scene"),
            bloom_a: Target::new(device, hw, hh, hdr_format, none, "rt-bloom-a"),
            bloom_b: Target::new(device, hw, hh, hdr_format, none, "rt-bloom-b"),
            bloom_c: Target::new(device, qw, qh, hdr_format, none, "rt-bloom-c"),
            bloom_d: Target::new(device, qw, qh, hdr_format, none, "rt-bloom-d"),
            bg_blur_a: Target::new(device, qw, qh, hdr_format, none, "rt-bgblur-a"),
            bg_blur_b: Target::new(device, qw, qh, hdr_format, none, "rt-bgblur-b"),
            bevel_a: Target::new(device, hw, hh, wgpu::TextureFormat::Rgba8Unorm, none, "rt-bevel-a"),
            bevel_b: Target::new(device, hw, hh, wgpu::TextureFormat::Rgba8Unorm, none, "rt-bevel-b"),
            shadow_a: Target::new(device, hw, hh, wgpu::TextureFormat::Rgba8Unorm, none, "rt-shadow-a"),
            shadow_b: Target::new(device, hw, hh, wgpu::TextureFormat::Rgba8Unorm, none, "rt-shadow-b"),
            text,
            text_view,
            output: Target::new(device, w, h, wgpu::TextureFormat::Rgba8Unorm, output_extra, "rt-output"),
            width: w,
            height: h,
        }
    }
}

struct BlurBindSet {
    bloom_h: wgpu::BindGroup,
    bloom_v: wgpu::BindGroup,
    bloom_wide_h: wgpu::BindGroup,
    bloom_wide_v: wgpu::BindGroup,
    bg_blur_h: wgpu::BindGroup,
    bg_blur_v: wgpu::BindGroup,
    bevel_h: wgpu::BindGroup,
    bevel_v: wgpu::BindGroup,
    shadow_h: wgpu::BindGroup,
    shadow_v: wgpu::BindGroup,
    composite: wgpu::BindGroup,
}

fn make_uniform_buffer(device: &wgpu::Device, size: u64, label: &str) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn make_fullscreen_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    module: &wgpu::ShaderModule,
    format: wgpu::TextureFormat,
    label: &str,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            ..Default::default()
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

fn run_pass(
    encoder: &mut wgpu::CommandEncoder,
    target_view: &wgpu::TextureView,
    pipeline: &wgpu::RenderPipeline,
    bind_group: &wgpu::BindGroup,
    clear: bool,
    label: &str,
) {
    let load = if clear {
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT)
    } else {
        wgpu::LoadOp::Load
    };
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target_view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        occlusion_query_set: None,
        timestamp_writes: None,
        multiview_mask: None,
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, bind_group, &[]);
    pass.draw(0..3, 0..1);
}

pub struct MicromundosEngine {
    pub is_hdr: bool,
    pub label: String,
    hdr_format: wgpu::TextureFormat,
    linear_sampler: wgpu::Sampler,

    bg_pl: wgpu::PipelineLayout,
    bg_pipelines: HashMap<&'static str, wgpu::RenderPipeline>,
    bg_ubuf: wgpu::Buffer,
    bg_bg: wgpu::BindGroup,

    blur_bgl: wgpu::BindGroupLayout,
    bloom_pipeline: wgpu::RenderPipeline,
    text_blur_pipeline: wgpu::RenderPipeline,

    bloom_h_u: wgpu::Buffer,
    bloom_v_u: wgpu::Buffer,
    bloom_wh_u: wgpu::Buffer,
    bloom_wv_u: wgpu::Buffer,
    bg_blur_h_u: wgpu::Buffer,
    bg_blur_v_u: wgpu::Buffer,
    bevel_h_u: wgpu::Buffer,
    bevel_v_u: wgpu::Buffer,
    shadow_h_u: wgpu::Buffer,
    shadow_v_u: wgpu::Buffer,

    comp_bgl: wgpu::BindGroupLayout,
    comp_pipeline: wgpu::RenderPipeline,
    comp_u: wgpu::Buffer,

    targets: RenderTargets,
    binds: BlurBindSet,
    text_raster: TextRasterizer,
}

impl MicromundosEngine {
    pub fn new(device: &wgpu::Device, adapter: &wgpu::Adapter, width: u32, height: u32) -> Self {
        let info = adapter.get_info();
        let hdr_features = adapter.get_texture_format_features(wgpu::TextureFormat::Rgba16Float);
        let is_hdr = hdr_features
            .allowed_usages
            .contains(wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING)
            && hdr_features
                .flags
                .contains(wgpu::TextureFormatFeatureFlags::FILTERABLE);
        let hdr_format = if is_hdr {
            wgpu::TextureFormat::Rgba16Float
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        };
        let backend_name = format!("{:?}", info.backend).to_uppercase();
        let label = format!(
            "{backend_name} · {}",
            if is_hdr { "HDR16F" } else { "LDR8" }
        );

        let linear_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("mm-linear"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });

        // Background bind group layout: binding 0 uniform
        let bg_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bg-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bg_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("bg-pl"),
            bind_group_layouts: &[Some(&bg_bgl)],
            immediate_size: 0,
        });
        let bg_ubuf = make_uniform_buffer(device, std::mem::size_of::<BgUniforms>() as u64, "bg-u");
        let bg_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("bg-bg"),
            layout: &bg_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: bg_ubuf.as_entire_binding(),
            }],
        });

        // Blur bind group layout: 0 uniform, 1 tex, 2 sampler
        let blur_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("blur-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let blur_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("blur-pl"),
            bind_group_layouts: &[Some(&blur_bgl)],
            immediate_size: 0,
        });
        let bloom_mod = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("bloom-wgsl"),
            source: wgpu::ShaderSource::Wgsl(BLOOM_WGSL.into()),
        });
        let text_blur_mod = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("text-blur-wgsl"),
            source: wgpu::ShaderSource::Wgsl(TEXT_BLUR_WGSL.into()),
        });
        let bloom_pipeline = make_fullscreen_pipeline(device, &blur_pl, &bloom_mod, hdr_format, "bloom-pl");
        let text_blur_pipeline = make_fullscreen_pipeline(
            device,
            &blur_pl,
            &text_blur_mod,
            wgpu::TextureFormat::Rgba8Unorm,
            "text-blur-pl",
        );

        let comp_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("comp-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, ty: tex_entry(), count: None },
                wgpu::BindGroupLayoutEntry { binding: 2, visibility: wgpu::ShaderStages::FRAGMENT, ty: tex_entry(), count: None },
                wgpu::BindGroupLayoutEntry { binding: 3, visibility: wgpu::ShaderStages::FRAGMENT, ty: tex_entry(), count: None },
                wgpu::BindGroupLayoutEntry { binding: 4, visibility: wgpu::ShaderStages::FRAGMENT, ty: tex_entry(), count: None },
                wgpu::BindGroupLayoutEntry { binding: 5, visibility: wgpu::ShaderStages::FRAGMENT, ty: tex_entry(), count: None },
                wgpu::BindGroupLayoutEntry { binding: 6, visibility: wgpu::ShaderStages::FRAGMENT, ty: tex_entry(), count: None },
                wgpu::BindGroupLayoutEntry { binding: 7, visibility: wgpu::ShaderStages::FRAGMENT, ty: tex_entry(), count: None },
                wgpu::BindGroupLayoutEntry {
                    binding: 8,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let comp_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("comp-pl"),
            bind_group_layouts: &[Some(&comp_bgl)],
            immediate_size: 0,
        });
        let comp_mod = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("composite-wgsl"),
            source: wgpu::ShaderSource::Wgsl(COMPOSITE_WGSL.into()),
        });
        let comp_pipeline = make_fullscreen_pipeline(
            device,
            &comp_pl,
            &comp_mod,
            wgpu::TextureFormat::Rgba8Unorm,
            "comp-pl",
        );

        let u_sz = std::mem::size_of::<BlurUniforms>() as u64;
        let bloom_h_u = make_uniform_buffer(device, u_sz, "bloom-h-u");
        let bloom_v_u = make_uniform_buffer(device, u_sz, "bloom-v-u");
        let bloom_wh_u = make_uniform_buffer(device, u_sz, "bloom-wh-u");
        let bloom_wv_u = make_uniform_buffer(device, u_sz, "bloom-wv-u");
        let bg_blur_h_u = make_uniform_buffer(device, u_sz, "bgblur-h-u");
        let bg_blur_v_u = make_uniform_buffer(device, u_sz, "bgblur-v-u");
        let bevel_h_u = make_uniform_buffer(device, u_sz, "bevel-h-u");
        let bevel_v_u = make_uniform_buffer(device, u_sz, "bevel-v-u");
        let shadow_h_u = make_uniform_buffer(device, u_sz, "shadow-h-u");
        let shadow_v_u = make_uniform_buffer(device, u_sz, "shadow-v-u");
        let comp_u = make_uniform_buffer(device, std::mem::size_of::<CompUniforms>() as u64, "comp-u");

        let targets = RenderTargets::create(device, width, height, hdr_format, wgpu::TextureUsages::empty());
        let binds = Self::create_binds(
            device,
            &blur_bgl,
            &comp_bgl,
            &linear_sampler,
            &targets,
            &bloom_h_u,
            &bloom_v_u,
            &bloom_wh_u,
            &bloom_wv_u,
            &bg_blur_h_u,
            &bg_blur_v_u,
            &bevel_h_u,
            &bevel_v_u,
            &shadow_h_u,
            &shadow_v_u,
            &comp_u,
        );

        Self {
            is_hdr,
            label,
            hdr_format,
            linear_sampler,
            bg_pl,
            bg_pipelines: HashMap::new(),
            bg_ubuf,
            bg_bg,
            blur_bgl,
            bloom_pipeline,
            text_blur_pipeline,
            bloom_h_u,
            bloom_v_u,
            bloom_wh_u,
            bloom_wv_u,
            bg_blur_h_u,
            bg_blur_v_u,
            bevel_h_u,
            bevel_v_u,
            shadow_h_u,
            shadow_v_u,
            comp_bgl,
            comp_pipeline,
            comp_u,
            targets,
            binds,
            text_raster: TextRasterizer::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn create_binds(
        device: &wgpu::Device,
        blur_bgl: &wgpu::BindGroupLayout,
        comp_bgl: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        t: &RenderTargets,
        bloom_h_u: &wgpu::Buffer,
        bloom_v_u: &wgpu::Buffer,
        bloom_wh_u: &wgpu::Buffer,
        bloom_wv_u: &wgpu::Buffer,
        bg_blur_h_u: &wgpu::Buffer,
        bg_blur_v_u: &wgpu::Buffer,
        bevel_h_u: &wgpu::Buffer,
        bevel_v_u: &wgpu::Buffer,
        shadow_h_u: &wgpu::Buffer,
        shadow_v_u: &wgpu::Buffer,
        comp_u: &wgpu::Buffer,
    ) -> BlurBindSet {
        let mk_blur = |label: &str, u: &wgpu::Buffer, view: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: blur_bgl,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: u.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(view) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(sampler) },
                ],
            })
        };
        let composite = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("comp-bg"),
            layout: comp_bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: comp_u.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&t.scene.view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&t.bloom_b.view) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&t.bloom_d.view) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&t.bg_blur_b.view) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(&t.text_view) },
                wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::TextureView(&t.bevel_b.view) },
                wgpu::BindGroupEntry { binding: 7, resource: wgpu::BindingResource::TextureView(&t.shadow_b.view) },
                wgpu::BindGroupEntry { binding: 8, resource: wgpu::BindingResource::Sampler(sampler) },
            ],
        });
        BlurBindSet {
            bloom_h: mk_blur("bloom-h-bg", bloom_h_u, &t.scene.view),
            bloom_v: mk_blur("bloom-v-bg", bloom_v_u, &t.bloom_a.view),
            bloom_wide_h: mk_blur("bloom-wh-bg", bloom_wh_u, &t.bloom_b.view),
            bloom_wide_v: mk_blur("bloom-wv-bg", bloom_wv_u, &t.bloom_c.view),
            bg_blur_h: mk_blur("bgblur-h-bg", bg_blur_h_u, &t.scene.view),
            bg_blur_v: mk_blur("bgblur-v-bg", bg_blur_v_u, &t.bg_blur_a.view),
            bevel_h: mk_blur("bevel-h-bg", bevel_h_u, &t.text_view),
            bevel_v: mk_blur("bevel-v-bg", bevel_v_u, &t.bevel_a.view),
            shadow_h: mk_blur("shadow-h-bg", shadow_h_u, &t.text_view),
            shadow_v: mk_blur("shadow-v-bg", shadow_v_u, &t.shadow_a.view),
            composite,
        }
    }

    pub fn output_view(&self) -> &wgpu::TextureView {
        &self.targets.output.view
    }

    pub fn output_size(&self) -> (u32, u32) {
        (self.targets.width, self.targets.height)
    }

    fn ensure_bg_pipeline(&mut self, device: &wgpu::Device, shader_id: &str) -> (u32, &'static str) {
        let meta = find_shader(shader_id);
        if self.bg_pipelines.contains_key(meta.id) {
            return (0, meta.id);
        }
        let t0 = Instant::now();
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(meta.id),
            source: wgpu::ShaderSource::Wgsl(meta.wgsl.into()),
        });
        let pl = make_fullscreen_pipeline(device, &self.bg_pl, &module, self.hdr_format, meta.id);
        self.bg_pipelines.insert(meta.id, pl);
        let ms = t0.elapsed().as_millis().max(1) as u32;
        (ms, meta.id)
    }

    pub fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) -> bool {
        let w = width.max(1);
        let h = height.max(1);
        if w == self.targets.width && h == self.targets.height {
            return false;
        }
        self.targets = RenderTargets::create(device, w, h, self.hdr_format, wgpu::TextureUsages::empty());
        self.binds = Self::create_binds(
            device,
            &self.blur_bgl,
            &self.comp_bgl,
            &self.linear_sampler,
            &self.targets,
            &self.bloom_h_u,
            &self.bloom_v_u,
            &self.bloom_wh_u,
            &self.bloom_wv_u,
            &self.bg_blur_h_u,
            &self.bg_blur_v_u,
            &self.bevel_h_u,
            &self.bevel_v_u,
            &self.shadow_h_u,
            &self.shadow_v_u,
            &self.comp_u,
        );
        true
    }

    fn write_text_texture(queue: &wgpu::Queue, tex: &wgpu::Texture, w: u32, h: u32, pixels: &[u8]) {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * w),
                rows_per_image: Some(h),
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
    }

    pub fn render_preview(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        state: &mut AppState,
        width: u32,
        height: u32,
    ) -> bool {
        let resized = self.resize(device, width, height);
        if resized {
            state.text_dirty = true;
        }
        let (compile_ms, key) = self.ensure_bg_pipeline(device, &state.shader_id);
        if compile_ms > 0 {
            state.last_compile_ms = compile_ms;
        }

        let w = self.targets.width;
        let h = self.targets.height;

        if state.text_dirty {
            self.text_raster.rasterize(&mut state.text, w, h);
            Self::write_text_texture(queue, &self.targets.text, w, h, &self.text_raster.pixels);
        }

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("mm-frame"),
        });
        self.encode_passes(queue, &mut encoder, state, key, &self.targets, &self.binds, state.text_only_transparent, true);
        queue.submit(std::iter::once(encoder.finish()));

        if state.text_dirty {
            state.text_dirty = false;
        }
        resized
    }

    /// Renders a PNG export offscreen at arbitrary resolution (1080p / 2K / 4K).
    /// Mode: "full", "alpha" (text only transparent), or "bg".
    pub fn render_png_bytes(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        state: &AppState,
        width: u32,
        height: u32,
        mode: &str,
    ) -> Result<Vec<u8>, String> {
        let w = width.clamp(64, 4096);
        let h = height.clamp(64, 4096);
        let mut export_state = state.clone();
        let trans_only = mode == "alpha";
        export_state.text_only_transparent = trans_only;
        if mode == "bg" {
            export_state.text.enabled = false;
        } else if trans_only {
            export_state.text.enabled = true;
        }

        let (_, key) = self.ensure_bg_pipeline(device, &export_state.shader_id);
        let targets = RenderTargets::create(device, w, h, self.hdr_format, wgpu::TextureUsages::COPY_SRC);
        let binds = Self::create_binds(
            device,
            &self.blur_bgl,
            &self.comp_bgl,
            &self.linear_sampler,
            &targets,
            &self.bloom_h_u,
            &self.bloom_v_u,
            &self.bloom_wh_u,
            &self.bloom_wv_u,
            &self.bg_blur_h_u,
            &self.bg_blur_v_u,
            &self.bevel_h_u,
            &self.bevel_v_u,
            &self.shadow_h_u,
            &self.shadow_v_u,
            &self.comp_u,
        );

        let mut raster = TextRasterizer::new();
        raster.rasterize(&mut export_state.text, w, h);
        Self::write_text_texture(queue, &targets.text, w, h, &raster.pixels);

        let unpadded_bpr = 4 * w;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_bpr = unpadded_bpr.div_ceil(align) * align;
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("png-readback"),
            size: (padded_bpr as u64) * (h as u64),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("mm-export"),
        });
        self.encode_passes(queue, &mut encoder, &export_state, key, &targets, &binds, trans_only, true);
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &targets.output.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_bpr),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(std::iter::once(encoder.finish()));

        let slice = readback.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        rx.recv()
            .map_err(|e| format!("readback recv: {e}"))?
            .map_err(|e| format!("buffer map: {e}"))?;

        let data = slice
            .get_mapped_range()
            .map_err(|e| format!("map range: {e}"))?;
        let mut rgba = Vec::with_capacity((unpadded_bpr as usize) * (h as usize));
        for row in 0..h {
            let start = (row as usize) * (padded_bpr as usize);
            rgba.extend_from_slice(&data[start..start + (unpadded_bpr as usize)]);
        }
        drop(data);
        readback.unmap();

        let img = image::RgbaImage::from_raw(w, h, rgba)
            .ok_or_else(|| "invalid image buffer".to_string())?;
        let mut png_bytes = Vec::new();
        let mut cursor = std::io::Cursor::new(&mut png_bytes);
        img.write_to(&mut cursor, image::ImageFormat::Png)
            .map_err(|e| format!("png encode: {e}"))?;
        Ok(png_bytes)
    }

    #[allow(clippy::too_many_arguments)]
    fn encode_passes(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        state: &AppState,
        bg_key: &'static str,
        t: &RenderTargets,
        b: &BlurBindSet,
        trans_only: bool,
        do_text_blur: bool,
    ) {
        let w = t.width as f32;
        let h = t.height as f32;
        let hw = t.bloom_a.width as f32;
        let hh = t.bloom_a.height as f32;
        let qw = t.bloom_c.width as f32;
        let qh = t.bloom_c.height as f32;

        let bg = hex_to_vec3(&state.colors.bg);
        let c1 = hex_to_vec3(&state.colors.c1);
        let c2 = hex_to_vec3(&state.colors.c2);
        let c3 = hex_to_vec3(&state.colors.c3);
        let tc = hex_to_vec3(&state.text.color);
        let ta = hex_to_vec3(&state.text.accent);
        let sc = hex_to_vec3(&state.text.shadow_color);

        let meta = find_shader(bg_key);
        let smart_protect = if meta.high_freq {
            (state.text.protect_amount * 1.18 + 0.10).min(1.0)
        } else {
            state.text.protect_amount
        };

        let show_text = state.text.enabled;
        let need_bg_blur = show_text && state.text.protect_mode == 2 && !trans_only;
        let ang_rad = state.text.shadow_angle.to_radians();
        let aspect = w / h;
        let sh_off_x = ang_rad.cos() * state.text.shadow_dist / aspect;
        let sh_off_y = ang_rad.sin() * state.text.shadow_dist;

        let bg_u = BgUniforms {
            time_res_seed: [state.time, w, h, state.seed],
            params: [state.scale, state.warp, state.detail, state.brightness],
            mouse: [
                state.mouse_x,
                state.mouse_y,
                if state.mouse_enabled { 1.0 } else { 0.0 },
                if state.linear_blend { 1.0 } else { 0.0 },
            ],
            bg: [bg[0], bg[1], bg[2], 1.0],
            c1: [c1[0], c1[1], c1[2], 1.0],
            c2: [c2[0], c2[1], c2[2], 1.0],
            c3: [c3[0], c3[1], c3[2], 1.0],
        };
        queue.write_buffer(&self.bg_ubuf, 0, bytemuck::bytes_of(&bg_u));

        if !trans_only {
            queue.write_buffer(&self.bloom_h_u, 0, bytemuck::bytes_of(&BlurUniforms { dir_extract: [1.0 / hw, 0.0, 1.0, 1.0] }));
            queue.write_buffer(&self.bloom_v_u, 0, bytemuck::bytes_of(&BlurUniforms { dir_extract: [0.0, 1.0 / hh, 0.0, 1.0] }));
            queue.write_buffer(&self.bloom_wh_u, 0, bytemuck::bytes_of(&BlurUniforms { dir_extract: [1.0 / qw, 0.0, 0.0, 1.45] }));
            queue.write_buffer(&self.bloom_wv_u, 0, bytemuck::bytes_of(&BlurUniforms { dir_extract: [0.0, 1.0 / qh, 0.0, 1.45] }));
        }
        if need_bg_blur {
            queue.write_buffer(&self.bg_blur_h_u, 0, bytemuck::bytes_of(&BlurUniforms { dir_extract: [1.0 / qw, 0.0, 0.0, 1.7] }));
            queue.write_buffer(&self.bg_blur_v_u, 0, bytemuck::bytes_of(&BlurUniforms { dir_extract: [0.0, 1.0 / qh, 0.0, 1.7] }));
        }
        if show_text && do_text_blur {
            let bevel_step = (hw.min(hh) * 0.0022).max(1.0);
            let sh_step = (hw.min(hh) * 0.0095 * state.text.shadow_blur).max(1.2);
            queue.write_buffer(&self.bevel_h_u, 0, bytemuck::bytes_of(&BlurUniforms { dir_extract: [bevel_step / hw, 0.0, 0.0, 0.0] }));
            queue.write_buffer(&self.bevel_v_u, 0, bytemuck::bytes_of(&BlurUniforms { dir_extract: [0.0, bevel_step / hh, 0.0, 0.0] }));
            queue.write_buffer(&self.shadow_h_u, 0, bytemuck::bytes_of(&BlurUniforms { dir_extract: [sh_step / hw, 0.0, 0.0, 0.0] }));
            queue.write_buffer(&self.shadow_v_u, 0, bytemuck::bytes_of(&BlurUniforms { dir_extract: [0.0, sh_step / hh, 0.0, 0.0] }));
        }

        let comp_u = CompUniforms {
            time_res: [state.time, w, h, state.time * state.text.anim_speed],
            post: [state.brightness, state.bloom, state.sharpen, state.aberration],
            grade: [state.contrast, state.saturation, state.vignette, state.grain],
            text_flags: [
                if show_text { 1.0 } else { 0.0 },
                state.text.intensity,
                state.text.shadow_mode as f32,
                state.text.protect_mode as f32,
            ],
            text_color: [tc[0], tc[1], tc[2], 1.0],
            text_accent: [ta[0], ta[1], ta[2], 1.0],
            shadow_color: [sc[0], sc[1], sc[2], state.text.shadow_opacity],
            shadow_params: [sh_off_x, sh_off_y, smart_protect, if trans_only { 1.0 } else { 0.0 }],
            text_bounds: state.text.bounds,
            glass_params: [
                state.text.glass_radius,
                state.text.glass_opacity,
                state.text.rotation.to_radians(),
                state.text.shader as f32,
            ],
        };
        queue.write_buffer(&self.comp_u, 0, bytemuck::bytes_of(&comp_u));

        let bg_pipe = &self.bg_pipelines[bg_key];
        if !trans_only {
            run_pass(encoder, &t.scene.view, bg_pipe, &self.bg_bg, true, "bg-pass");
            run_pass(encoder, &t.bloom_a.view, &self.bloom_pipeline, &b.bloom_h, false, "bloom-h");
            run_pass(encoder, &t.bloom_b.view, &self.bloom_pipeline, &b.bloom_v, false, "bloom-v");
            run_pass(encoder, &t.bloom_c.view, &self.bloom_pipeline, &b.bloom_wide_h, false, "bloom-wh");
            run_pass(encoder, &t.bloom_d.view, &self.bloom_pipeline, &b.bloom_wide_v, false, "bloom-wv");
        }
        if need_bg_blur {
            run_pass(encoder, &t.bg_blur_a.view, &self.bloom_pipeline, &b.bg_blur_h, false, "bgblur-h");
            run_pass(encoder, &t.bg_blur_b.view, &self.bloom_pipeline, &b.bg_blur_v, false, "bgblur-v");
        }
        if show_text && do_text_blur {
            run_pass(encoder, &t.bevel_a.view, &self.text_blur_pipeline, &b.bevel_h, false, "bevel-h");
            run_pass(encoder, &t.bevel_b.view, &self.text_blur_pipeline, &b.bevel_v, false, "bevel-v");
            run_pass(encoder, &t.shadow_a.view, &self.text_blur_pipeline, &b.shadow_h, false, "shadow-h");
            run_pass(encoder, &t.shadow_b.view, &self.text_blur_pipeline, &b.shadow_v, false, "shadow-v");
        }
        run_pass(encoder, &t.output.view, &self.comp_pipeline, &b.composite, true, "composite");
    }

    pub fn shader_count(&self) -> usize {
        SHADERS.len()
    }
}

fn tex_entry() -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}
