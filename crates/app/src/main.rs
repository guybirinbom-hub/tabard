//! Tabard: a studio for flags, coats of arms, seals and badges.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod canvas;
mod commands;
mod finder;
mod help;
mod history;
mod icons;
mod panels;
mod platform;
mod preview;
mod session;
mod settings;
mod studio;
mod theme;
mod widgets;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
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
    eframe::run_native("Tabard", options, Box::new(|cc| Ok(Box::new(app::App::new(cc)))))
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast;
    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window().and_then(|w| w.document()).expect("runs in a page");
        let canvas = document.get_element_by_id("tabard").expect("page has a #tabard canvas");
        let canvas = canvas.dyn_into::<web_sys::HtmlCanvasElement>().expect("#tabard is a canvas");
        eframe::WebRunner::new()
            .start(canvas, eframe::WebOptions::default(), Box::new(|cc| Ok(Box::new(app::App::new(cc)))))
            .await
            .expect("could not start");
    });
}
