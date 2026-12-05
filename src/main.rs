mod app;
mod config;
mod data;
mod hotkeys;
mod sender;

use app::KrpApp;
use data::APP_TITLE;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(APP_TITLE)
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([1000.0, 650.0]),
        ..Default::default()
    };

    eframe::run_native(
        APP_TITLE,
        options,
        Box::new(|cc| Ok(Box::new(KrpApp::new(cc)) as Box<dyn eframe::App>)),
    )
}
