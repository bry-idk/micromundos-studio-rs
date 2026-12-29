use std::path::PathBuf;

use winit::event_loop::EventLoop;

#[cfg(not(target_os = "android"))]
fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let storage_dir = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("micromundos-studio-rs");
    let export_dir = dirs::picture_dir()
        .unwrap_or_else(|| PathBuf::from("./exports"))
        .join("Micromundos");

    let event_loop = EventLoop::new().expect("failed to create event loop");
    micromundos_studio_rs::run_with_event_loop(event_loop, storage_dir, export_dir);
}

#[cfg(target_os = "android")]
fn main() {}
