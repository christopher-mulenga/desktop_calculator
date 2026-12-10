// In release builds on Windows, don't open a black console window behind the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Each `mod` line tells Rust to include another file from src/.
mod app; // the application state + how actions change it
mod calculator; // pure maths: parse and evaluate expressions (no GUI code)
mod input; // the `Action` enum and keyboard handling
mod ui; // drawing the display and buttons

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Calculator")
            .with_inner_size([360.0, 560.0])
            .with_min_inner_size([260.0, 380.0]),
        ..Default::default()
    };

    // run_native opens the window and calls `App::update` every frame.
    eframe::run_native(
        "Calculator",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(app::CalculatorApp::default()))
        }),
    )
}
