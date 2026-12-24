//! Tabard: a studio for flags, coats of arms, seals and badges.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod anatomy;
mod app;
mod canvas;
mod carry;
mod commands;
mod controls;
#[cfg(not(target_arch = "wasm32"))]
mod crash;
mod errand;
mod finder;
mod fingerprint;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod frames;
mod gestures;
mod help;
mod history;
mod icons;
mod inks;
mod library;
mod merge;
mod mockups;
mod panels;
mod pen;
mod platform;
mod preview;
mod recent;
mod session;
mod settings;
mod several;
#[cfg(not(target_arch = "wasm32"))]
mod store;
mod studio;
mod styles;
#[cfg(any(test, target_arch = "wasm32"))]
mod tabs;
mod task;
mod theme;
mod vision;
mod wave;
mod widgets;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    if crash::guard(run) { std::process::ExitCode::SUCCESS } else { std::process::ExitCode::FAILURE }
}

#[cfg(not(target_arch = "wasm32"))]
fn run() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../../packaging/icon-256.png")).expect("our own icon");
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Tabard")
            .with_app_id("tabard")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([720.0, 480.0])
            .with_icon(icon),
        ..Default::default()
    };
    let news = store::prepare();
    let start = move |cc: &eframe::CreationContext<'_>| {
        let mut app = app::App::new(cc);
        if let Some(text) = news {
            app.complain(&cc.egui_ctx, text);
        }
        crash::started();
        app
    };
    eframe::run_native("Tabard", options, Box::new(|cc| Ok(Box::new(start(cc)))))
}

#[cfg(target_arch = "wasm32")]
fn main() {
    web::start();
}

// Used by both versions, although only the browser needs its text format.
#[path = "web/clip.rs"]
mod clip;
