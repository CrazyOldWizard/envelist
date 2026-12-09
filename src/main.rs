#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod components;
mod model;
mod reports;
mod route;
mod screens;
mod text;
mod theme;
mod time_fmt;

use crate::theme::{APP_H, APP_W};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Envelist")
            .with_inner_size([APP_W, APP_H])
            .with_min_inner_size([APP_W, APP_H])
            .with_max_inner_size([APP_W, APP_H])
            .with_resizable(false)
            .with_maximize_button(false),
        ..Default::default()
    };

    eframe::run_native(
        "Envelist",
        options,
        Box::new(|cc| Ok(Box::new(app::EnvelistApp::new(cc)))),
    )
}
