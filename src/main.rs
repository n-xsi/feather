#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod art;
mod clock;
mod config;
mod history;
#[cfg(windows)]
mod instance;
mod lineup;
mod local;
mod model;
#[cfg(target_os = "linux")]
mod mpris;
#[cfg(target_os = "macos")]
mod now_playing;
mod soloist;
mod spotify;
#[cfg(windows)]
mod trim;
mod ui;
mod update;

use eframe::{NativeOptions, egui, egui_wgpu, wgpu};
#[cfg(windows)]
use instance::claim_single_instance;
#[cfg(target_os = "linux")]
use mpris::claim_single_instance;
use std::{fs, sync::Arc};

fn main() -> eframe::Result {
    update::remember_exe();
    // after an update the old one may still be closing
    update::wait_for_previous(&std::env::args().collect::<Vec<_>>());
    // before anything is written, the log and Soloist's folder belong to the running one
    #[cfg(any(windows, target_os = "linux"))]
    if !config::is_preview() && !claim_single_instance() {
        return Ok(());
    }
    start_log();
    let options = NativeOptions {
        viewport: window(),
        wgpu_options: graphics(),
        // we have our own, see ui::theme::fonts
        system_font_fallback: false,
        ..Default::default()
    };
    eframe::run_native("Feather", options, Box::new(|cc| Ok(Box::new(ui::App::new(cc)))))
}

/// The Windows release build has no console. The last run's log is kept too.
fn start_log() {
    let dir = config::cache_root();
    let _ = fs::create_dir_all(&dir);
    let name = if config::is_preview() { "feather-preview" } else { "feather" };
    let file = dir.join(format!("{name}.log"));
    let _ = fs::rename(&file, dir.join(format!("{name}.previous.log")));
    let mut log = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn,feather=info"));
    if let Ok(f) = fs::File::create(file) {
        log.target(env_logger::Target::Pipe(Box::new(f)));
    }
    log.init();
}

fn window() -> egui::ViewportBuilder {
    // tiling window managers make windows any size, see ui::layout
    let least = if cfg!(windows) { [1180.0, 720.0] } else { [480.0, 480.0] };
    let window = egui::ViewportBuilder::default()
        .with_title("Feather")
        // same as feather-player.desktop, for the icon
        .with_app_id(config::APP_ID)
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size(least)
        .with_icon(icon());
    if cfg!(target_os = "macos") {
        // keep the system's frame for its corners and shadow, and draw over all of it
        window
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
            .with_titlebar_buttons_shown(false)
    } else {
        window.with_decorations(false)
    }
}

fn icon() -> egui::IconData {
    // the bundle has its own
    #[cfg(target_os = "macos")]
    if update::in_app_bundle() {
        return egui::IconData::default();
    }
    let img = image::load_from_memory(include_bytes!("../assets/icon128.png"))
        .map(|i| i.to_rgba8())
        .unwrap_or_else(|_| image::RgbaImage::new(1, 1));
    let (width, height) = img.dimensions();
    egui::IconData { rgba: img.into_raw(), width, height }
}

fn graphics() -> egui_wgpu::WgpuConfiguration {
    let mut options = egui_wgpu::WgpuConfiguration::default();
    if let egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_setup {
        setup.instance_descriptor.backends = graphics_api();
        // small memory blocks, there isn't much to draw
        let base = setup.device_descriptor.clone();
        setup.device_descriptor = Arc::new(move |adapter| wgpu::DeviceDescriptor {
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            ..base(adapter)
        });
    }
    options
}

/// Every loaded driver costs memory, so it only loads one. Vulkan needs the least. `WGPU_BACKEND`
/// overrides it.
fn graphics_api() -> wgpu::Backends {
    if let Some(chosen) = wgpu::Backends::from_env() {
        return chosen;
    }
    if cfg!(target_os = "macos") {
        return wgpu::Backends::METAL;
    }
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapters = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::VULKAN));
    let vulkan = adapters.iter().any(|a| a.get_info().device_type != wgpu::DeviceType::Cpu);
    log::info!("graphics: {}", if vulkan { "Vulkan" } else { "no Vulkan driver, using the fallback" });
    if vulkan {
        wgpu::Backends::VULKAN
    } else if cfg!(windows) {
        wgpu::Backends::DX12 | wgpu::Backends::GL
    } else {
        // still works without a GPU driver, through Mesa
        wgpu::Backends::GL | wgpu::Backends::VULKAN
    }
}
