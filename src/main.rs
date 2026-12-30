use eframe::egui;
use nusty::app::NotesApp;
use nusty::settings::{GlobalMenuMode, Settings};

fn main() -> eframe::Result {
    // KDE's Global Menu applet finds menus by X11 window id. A native Wayland
    // window has no X11 id, so when the user wants the panel menu, start
    // through XWayland instead. Keep the in-window menu if there is no X
    // display at all.
    let settings = Settings::load();
    let on_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    let has_x11 = std::env::var_os("DISPLAY").is_some();
    if settings.global_menu == GlobalMenuMode::SystemPanel
        && on_wayland
        && has_x11
        && std::env::var_os("NUSTY_X11").is_none()
    {
        // SAFETY: this runs before any thread or window exists.
        unsafe {
            std::env::remove_var("WAYLAND_DISPLAY");
            std::env::set_var("NUSTY_X11", "1");
        }
    }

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
