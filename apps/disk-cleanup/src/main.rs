#![windows_subsystem = "windows"]

mod app;
mod ops;
mod scanner;
mod theme;
mod tree;

fn main() -> eframe::Result {
    // Optional: a path to scan right away, e.g. `disk_cleanup D:\`.
    let initial = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Disk Cleanup")
            .with_decorations(false)
            .with_inner_size([1300.0, 800.0])
            .with_min_inner_size([700.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Disk Cleanup",
        options,
        Box::new(move |cc| Ok(Box::new(app::DiskApp::new(cc, initial)))),
    )
}
