mod app;
mod model;
mod storage;
mod style;

use app::NotesApp;
use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([880.0, 580.0])
            .with_title("notes-rs — Local-First Block Notes"),
        ..Default::default()
    };

    eframe::run_native(
        "notes-rs",
        options,
        Box::new(|cc| Ok(Box::new(NotesApp::new(cc)))),
    )
}
