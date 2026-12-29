pub mod app;
pub mod catalogs;
pub mod colors;
pub mod engine;
pub mod presets;
pub mod state;
pub mod text_raster;
pub mod theme;
pub mod ui;

use std::path::PathBuf;

use winit::event_loop::{ControlFlow, EventLoop};

pub fn run_with_event_loop(event_loop: EventLoop<()>, storage_dir: PathBuf, export_dir: PathBuf) {
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = app::MicromundosApp::new(storage_dir, export_dir);
    let _ = event_loop.run_app(&mut app);
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(android_app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("Micromundos"),
    );

    let storage_dir = android_app
        .internal_data_path()
        .unwrap_or_else(|| PathBuf::from("/data/local/tmp/micromundos"));
    let pictures = PathBuf::from("/storage/emulated/0/Pictures/Micromundos");
    let export_dir = if std::fs::create_dir_all(&pictures).is_ok() {
        pictures
    } else {
        android_app
            .external_data_path()
            .unwrap_or_else(|| storage_dir.clone())
            .join("exports")
    };

    let event_loop = EventLoop::builder()
        .with_android_app(android_app)
        .build()
        .expect("failed to build Android EventLoop");
    run_with_event_loop(event_loop, storage_dir, export_dir);
}

#[cfg(test)]
mod tests {
    use crate::catalogs::{BLOOM_WGSL, COMPOSITE_WGSL, FONTS, SHADERS, TEXT_BLUR_WGSL};
    use crate::colors::{generate_harmony_palette, hex_to_vec3, rotate_colors, HarmonyMode};
    use crate::state::{AppState, HistoryManager};
    use crate::text_raster::TextRasterizer;

    #[test]
    fn all_wgsl_shaders_parse_and_validate() {
        let mut validator = wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::all(),
        );
        for sh in SHADERS {
            let module = wgpu::naga::front::wgsl::parse_str(sh.wgsl)
                .unwrap_or_else(|e| panic!("WGSL parse failed for {}: {}", sh.id, e.emit_to_string(sh.wgsl)));
            validator
                .validate(&module)
                .unwrap_or_else(|e| panic!("WGSL validate failed for {}: {e:?}", sh.id));
        }
        for (name, src) in [
            ("bloom", BLOOM_WGSL),
            ("text_blur", TEXT_BLUR_WGSL),
            ("composite", COMPOSITE_WGSL),
        ] {
            let module = wgpu::naga::front::wgsl::parse_str(src)
                .unwrap_or_else(|e| panic!("WGSL parse failed for {name}: {}", e.emit_to_string(src)));
            validator
                .validate(&module)
                .unwrap_or_else(|e| panic!("WGSL validate failed for {name}: {e:?}"));
        }
    }

    #[test]
    fn all_embedded_fonts_and_rasterizer_work() {
        let mut raster = TextRasterizer::new();
        let mut state = AppState::default();
        for f in FONTS {
            state.text.font = f.name.to_string();
            raster.rasterize(&mut state.text, 320, 180);
            assert!(
                raster.pixels.iter().skip(3).step_by(4).any(|&a| a > 0),
                "Font {} produced empty bitmap",
                f.name
            );
        }
    }

    #[test]
    fn history_and_color_utilities_work() {
        let mut state = AppState::default();
        let mut hist = HistoryManager::default();
        hist.seed(&state);
        state.shader_id = "nebula".to_string();
        hist.commit(&state);
        assert!(hist.can_undo());
        assert!(hist.undo(&mut state));
        assert_eq!(state.shader_id, "caustics");
        assert!(hist.redo(&mut state));
        assert_eq!(state.shader_id, "nebula");

        let pal = generate_harmony_palette(HarmonyMode::Triadic, 160.0);
        let rot = rotate_colors(&pal);
        assert_eq!(rot.c1, pal.c2);
        let v = hex_to_vec3("#2AF5C5");
        assert!(v[1] > 0.9);
    }
}
