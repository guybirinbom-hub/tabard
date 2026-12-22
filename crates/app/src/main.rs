//! Tabard: a studio for flags, coats of arms, seals and badges.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod anatomy;
mod app;
mod canvas;
mod carry;
mod controls;
mod errand;
mod history;
mod icons;
mod inks;
mod mockups;
mod panels;
mod platform;
mod preview;
mod recent;
mod several;
mod studio;
mod styles;
mod task;
mod theme;
mod vision;
mod wave;
mod widgets;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Tabard")
            .with_app_id("tabard")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([980.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native("Tabard", options, Box::new(|cc| Ok(Box::new(app::App::new(cc)))))
}

#[cfg(target_arch = "wasm32")]
fn main() {
    web::start();
}

// Its text format is plain logic, tested like the rest.
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "web/clip.rs"]
mod clip;
