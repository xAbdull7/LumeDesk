#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod crop;
mod dedup;
mod fonts;
mod mock_data;
mod models;
mod scanner;
mod schedule;
mod theme;
mod ui;
mod win32;

use app::LumeDeskApp;
use eframe::egui;
use std::sync::Arc;

pub const STUDIO_SIZE: [f32; 2] = [1120.0, 740.0];
pub const STUDIO_MIN_SIZE: [f32; 2] = [840.0, 600.0];
pub const COMPACT_SIZE: [f32; 2] = [430.0, 640.0];
pub const COMPACT_MIN_SIZE: [f32; 2] = [380.0, 560.0];

fn load_window_icon() -> Arc<egui::IconData> {
    const ICON_RGBA: &[u8] = include_bytes!("../assets/icon/lumedesk-64.rgba");
    Arc::new(egui::IconData {
        rgba: ICON_RGBA.to_vec(),
        width: 64,
        height: 64,
    })
}

fn main() -> eframe::Result {
    let start_hidden = std::env::args().any(|a| a == "--tray");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("LumeDesk")
            .with_inner_size(STUDIO_SIZE)
            .with_min_inner_size(STUDIO_MIN_SIZE)
            .with_decorations(true)
            .with_transparent(false)
            .with_resizable(true)
            .with_visible(!start_hidden)
            .with_icon(load_window_icon()),
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "LumeDesk",
        options,
        Box::new(move |cc| Ok(Box::new(LumeDeskApp::new(cc, start_hidden)))),
    )
}
