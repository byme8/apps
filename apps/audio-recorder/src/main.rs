#![windows_subsystem = "windows"]

mod app;
mod audio;
mod devices;
mod edit;
mod encode;
mod flac;
mod mix;
mod playback;
mod project;
mod recorder;
mod theme;
mod ui_bar;
mod ui_mods;
mod ui_nav;
mod ui_record;
mod ui_side;
mod ui_tools;
mod ui_wave;

fn main() -> eframe::Result {
    let open = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Audio")
            .with_decorations(false)
            .with_inner_size([1300.0, 800.0])
            .with_min_inner_size([900.0, 500.0]),
        ..Default::default()
    };
    eframe::run_native("Audio", options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, open)))))
}
