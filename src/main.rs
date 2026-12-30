use eframe::egui;
use nusty::app::NotesApp;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([880.0, 580.0])
            .with_title("Nusty"),
        ..Default::default()
    };

    eframe::run_native(
        "Nusty",
        options,
        Box::new(|cc| Ok(Box::new(NotesApp::new(cc)))),
    )
}
