use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

use crate::engine::MicromundosEngine;
use crate::presets::{create_preset_record, export_presets_file, load_presets, save_presets, SavedPreset};
use crate::state::{AppState, HistoryManager};
use crate::theme::{apply_theme, install_fonts};
use crate::ui::{draw_studio_ui, UiScratch};

struct GpuContext {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface_config: wgpu::SurfaceConfiguration,
    engine: MicromundosEngine,
    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    egui_renderer: egui_wgpu::Renderer,
    preview_tex_id: Option<egui::TextureId>,
}

pub struct MicromundosApp {
    gpu: Option<GpuContext>,
    state: AppState,
    history: HistoryManager,
    presets: Vec<SavedPreset>,
    scratch: UiScratch,
    storage_dir: PathBuf,
    export_dir: PathBuf,
    start_time: Instant,
    last_frame: Instant,
    fps_accum: f32,
    fps_frames: u32,
}

impl MicromundosApp {
    pub fn new(storage_dir: PathBuf, export_dir: PathBuf) -> Self {
        let mut state = AppState::default();
        let presets = load_presets(&storage_dir);
        let mut history = HistoryManager::default();
        history.seed(&state);
        state.text_dirty = true;
        state.frame_dirty = true;
        let now = Instant::now();
        Self {
            gpu: None,
            state,
            history,
            presets,
            scratch: UiScratch::default(),
            storage_dir,
            export_dir,
            start_time: now,
            last_frame: now,
            fps_accum: 0.0,
            fps_frames: 0,
        }
    }

    fn init_gpu(&mut self, window: Arc<Window>) {
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);

        let mut instance_desc = wgpu::InstanceDescriptor::new_with_display_handle(Box::new(window.clone()));
        instance_desc.backends = if cfg!(target_os = "android") {
            wgpu::Backends::VULKAN | wgpu::Backends::GL
        } else {
            wgpu::Backends::PRIMARY | wgpu::Backends::GL
        };
        let instance = wgpu::Instance::new(instance_desc);

        let surface = instance
            .create_surface(window.clone())
            .expect("failed to create wgpu surface");

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .expect("no compatible GPU adapter found");

        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("micromundos-device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
        }))
        .expect("failed to request GPU device");

        let caps = surface.get_capabilities(&adapter);
        let surface_format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .unwrap_or(caps.formats[0]);

        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width,
            height,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps.alpha_modes[0],
            color_space: wgpu::SurfaceColorSpace::default(),
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &surface_config);

        let (pw, ph) = compute_preview_size(self.state.ratio, width, height);
        let engine = MicromundosEngine::new(&device, &adapter, pw, ph);
        self.state.backend_label = engine.label.clone();
        self.state.is_hdr = engine.is_hdr;

        let egui_ctx = egui::Context::default();
        install_fonts(&egui_ctx);
        apply_theme(&egui_ctx, self.state.dark_theme);

        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &*window,
            Some(window.scale_factor() as f32),
            window.theme(),
            Some(device.limits().max_texture_dimension_2d as usize),
        );

        let mut egui_renderer = egui_wgpu::Renderer::new(
            &device,
            surface_format,
            egui_wgpu::RendererOptions {
                depth_stencil_format: None,
                msaa_samples: 1,
                dithering: false,
                predictable_texture_filtering: false,
            },
        );
        let preview_tex_id = Some(egui_renderer.register_native_texture(
            &device,
            engine.output_view(),
            wgpu::FilterMode::Linear,
        ));

        self.gpu = Some(GpuContext {
            window,
            surface,
            device,
            queue,
            surface_config,
            engine,
            egui_ctx,
            egui_state,
            egui_renderer,
            preview_tex_id,
        });
    }

    fn save_png(&mut self, mode: &str, now_sec: f64) {
        let Some(gpu) = self.gpu.as_mut() else {
            return;
        };
        let (ew, eh) = self.state.ratio.export_dims(self.state.export_res_mode);
        let res = gpu
            .engine
            .render_png_bytes(&gpu.device, &gpu.queue, &self.state, ew, eh, mode);
        match res {
            Ok(bytes) => {
                if let Err(e) = std::fs::create_dir_all(&self.export_dir) {
                    self.state.show_toast(format!("Error dir: {e}"), now_sec);
                    return;
                }
                let ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let suffix = match mode {
                    "alpha" => "text-alpha",
                    "bg" => "bg-only",
                    _ => self.state.shader_id.as_str(),
                };
                let filename = format!(
                    "micromundos-{}-{}-{suffix}-{ts}.png",
                    self.state.export_res_mode.slug(),
                    self.state.ratio.file_slug()
                );
                let path = self.export_dir.join(&filename);
                match std::fs::write(&path, bytes) {
                    Ok(()) => {
                        log::info!("PNG exported to {}", path.display());
                        self.state.show_toast(format!("Guardado: {filename}"), now_sec);
                    }
                    Err(e) => self.state.show_toast(format!("Error write: {e}"), now_sec),
                }
            }
            Err(e) => self.state.show_toast(format!("Error PNG: {e}"), now_sec),
        }
    }

    fn render_frame(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().clamp(0.0, 0.1);
        self.last_frame = now;
        let now_sec = (now - self.start_time).as_secs_f64();

        self.fps_accum += dt;
        self.fps_frames += 1;
        if self.fps_accum >= 0.5 {
            self.state.last_fps = self.fps_frames as f32 / self.fps_accum;
            self.fps_accum = 0.0;
            self.fps_frames = 0;
        }

        if self.state.playing {
            self.state.time += dt * self.state.speed;
            self.state.frame_dirty = true;
        }

        // Smooth mouse/touch ripple
        let dx = self.state.mouse_tx - self.state.mouse_x;
        let dy = self.state.mouse_ty - self.state.mouse_y;
        if dx.abs() > 0.0005 || dy.abs() > 0.0005 {
            self.state.mouse_x += dx * 0.12;
            self.state.mouse_y += dy * 0.12;
            if self.state.mouse_enabled {
                self.state.frame_dirty = true;
            }
        }

        let Some(gpu) = self.gpu.as_mut() else {
            return;
        };

        let surf_w = gpu.surface_config.width.max(1);
        let surf_h = gpu.surface_config.height.max(1);
        let (pw, ph) = compute_preview_size(self.state.ratio, surf_w, surf_h);

        let resized = gpu.engine.render_preview(&gpu.device, &gpu.queue, &mut self.state, pw, ph);
        if resized {
            if let Some(old_id) = gpu.preview_tex_id.take() {
                gpu.egui_renderer.free_texture(&old_id);
            }
            gpu.preview_tex_id = Some(gpu.egui_renderer.register_native_texture(
                &gpu.device,
                gpu.engine.output_view(),
                wgpu::FilterMode::Linear,
            ));
        }

        let raw_input = gpu.egui_state.take_egui_input(&gpu.window);
        let preview_tex = gpu.preview_tex_id;
        let mut actions = Default::default();
        let full_output = gpu.egui_ctx.run_ui(raw_input, |ui| {
            actions = draw_studio_ui(
                ui,
                &mut self.state,
                &mut self.history,
                &self.presets,
                &mut self.scratch,
                preview_tex,
                now_sec,
            );
        });
        if actions.theme_changed {
            apply_theme(&gpu.egui_ctx, self.state.dark_theme);
        }

        gpu.egui_state
            .handle_platform_output(&gpu.window, full_output.platform_output);

        let tris = gpu
            .egui_ctx
            .tessellate(full_output.shapes, full_output.pixels_per_point);
        for (id, deltas) in &full_output.textures_delta.set {
            for delta in deltas {
                gpu.egui_renderer
                    .update_texture(&gpu.device, &gpu.queue, *id, delta);
            }
        }

        let screen_desc = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [surf_w, surf_h],
            pixels_per_point: full_output.pixels_per_point,
        };

        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("egui-encoder"),
            });
        gpu.egui_renderer
            .update_buffers(&gpu.device, &gpu.queue, &mut encoder, &tris, &screen_desc);

        let surface_tex = match gpu.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                gpu.surface.configure(&gpu.device, &gpu.surface_config);
                return;
            }
            _ => return,
        };
        let view = surface_tex
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });
            let mut pass_static = pass.forget_lifetime();
            gpu.egui_renderer
                .render(&mut pass_static, &tris, &screen_desc);
        }

        gpu.queue.submit(std::iter::once(encoder.finish()));
        gpu.queue.present(surface_tex);

        for id in &full_output.textures_delta.free {
            gpu.egui_renderer.free_texture(id);
        }

        // Handle UI actions after surface present
        if let Some(name) = actions.save_preset_name {
            let rec = create_preset_record(&name, self.state.snapshot());
            self.presets.insert(0, rec);
            let _ = save_presets(&self.storage_dir, &self.presets);
            self.state.show_toast("Estilo guardado", now_sec);
        }
        if let Some(id) = actions.delete_preset_id {
            self.presets.retain(|p| p.id != id);
            let _ = save_presets(&self.storage_dir, &self.presets);
            self.state.show_toast("Estilo eliminado", now_sec);
        }
        if actions.export_presets_json {
            match export_presets_file(&self.export_dir, &self.presets) {
                Ok(p) => self.state.show_toast(format!("JSON: {}", p.file_name().unwrap_or_default().to_string_lossy()), now_sec),
                Err(e) => self.state.show_toast(format!("Error JSON: {e}"), now_sec),
            }
        }
        if let Some(mode) = actions.export_png {
            self.save_png(mode, now_sec);
        }

        self.state.frame_dirty = false;
    }
}

fn compute_preview_size(ratio: crate::catalogs::RatioKey, surf_w: u32, surf_h: u32) -> (u32, u32) {
    let aspect = ratio.spec().aspect;
    let max_edge = (surf_w.max(surf_h) as f32).clamp(640.0, 1280.0);
    if aspect >= 1.0 {
        let w = max_edge.round() as u32;
        let h = (max_edge / aspect).round().max(64.0) as u32;
        (w, h)
    } else {
        let h = max_edge.round() as u32;
        let w = (max_edge * aspect).round().max(64.0) as u32;
        (w, h)
    }
}

impl ApplicationHandler for MicromundosApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_none() {
            let attrs = Window::default_attributes()
                .with_title("Micromundos Studio v3 (Rust + wgpu)")
                .with_inner_size(winit::dpi::LogicalSize::new(1200.0, 760.0));
            let window = Arc::new(event_loop.create_window(attrs).expect("create_window failed"));
            self.init_gpu(window);
        } else if let Some(gpu) = self.gpu.as_mut() {
            gpu.surface.configure(&gpu.device, &gpu.surface_config);
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        // Keep state intact; surface will be reconfigured on resume.
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        let Some(gpu) = self.gpu.as_mut() else {
            return;
        };
        let resp = gpu.egui_state.on_window_event(&gpu.window, &event);
        if resp.repaint {
            self.state.frame_dirty = true;
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(new_size) => {
                if new_size.width > 0 && new_size.height > 0 {
                    gpu.surface_config.width = new_size.width;
                    gpu.surface_config.height = new_size.height;
                    gpu.surface.configure(&gpu.device, &gpu.surface_config);
                    self.state.frame_dirty = true;
                }
            }
            WindowEvent::RedrawRequested => {
                self.render_frame();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(gpu) = &self.gpu {
            if self.state.playing || self.state.frame_dirty || self.state.toast.is_some() {
                gpu.window.request_redraw();
            }
        }
    }
}
