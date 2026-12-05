mod app;
mod config;
mod data;
mod dispatch;
mod hotkeys;
mod icons;
mod sender;

use app::KrpApp;
use data::APP_TITLE;

fn main() -> eframe::Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/app_icon.png"))
        .expect("не удалось загрузить иконку приложения");

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(APP_TITLE)
            .with_icon(icon)
            .with_transparent(true)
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
