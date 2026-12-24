#![cfg_attr(windows, windows_subsystem = "windows")]

mod crypto;
mod db;
mod generator;
mod platform;
mod single;
mod ui;

use directories::ProjectDirs;
use eframe::egui;
use std::path::PathBuf;

fn vault_path() -> PathBuf {
    let dir = ProjectDirs::from("", "", "monodrive-key")
        .map(|d| d.data_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    let _ = std::fs::create_dir_all(&dir);
    dir.join("vault.db")
}

fn icon() -> egui::IconData {
    let img = image::load_from_memory(ui::LOGO_PNG).expect("logo").to_rgba8();
    egui::IconData {
        width: img.width(),
        height: img.height(),
        rgba: img.into_raw(),
    }
}

fn main() -> eframe::Result {
    platform::prepare_env();

    let ipc = match single::acquire() {
        single::Instance::Secondary => return Ok(()),
        single::Instance::Primary(rx) => rx,
    };

    let path = vault_path();
    let vault = match db::Vault::open(&path) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("could not open {}: {e}", path.display());
            std::process::exit(1);
        }
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("monodrive key")
            .with_app_id("monodrive-key")
            .with_inner_size(ui::WINDOW_SIZE)
            .with_resizable(false)
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_taskbar(false)
            .with_visible(false)
            .with_icon(icon()),
        centered: false,
        ..Default::default()
    };

    eframe::run_native(
        "monodrive-key",
        options,
        Box::new(|cc| Ok(Box::new(ui::App::new(cc, vault, ipc)))),
    )
}
