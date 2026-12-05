//! Загрузка PNG-иконок в GPU-текстуры egui (без egui_extras).

use std::collections::BTreeMap;

use eframe::egui::{self, Context, TextureHandle, TextureOptions};

pub type IconSet = BTreeMap<&'static str, TextureHandle>;

/// Декодирует PNG один раз и создаёт текстуру. Вызывать только при старте.
pub fn load(ctx: &Context, name: &'static str, bytes: &[u8]) -> TextureHandle {
    let decoded = image::load_from_memory(bytes)
        .unwrap_or_else(|e| panic!("не удалось декодировать иконку {name}: {e}"))
        .to_rgba8();
    let image = egui::ColorImage::from_rgba_unmultiplied(
        [decoded.width() as usize, decoded.height() as usize],
        decoded.as_raw(),
    );
    ctx.load_texture(name, image, TextureOptions::LINEAR)
}

/// Все иконки проекта, загруженные в одну карту.
pub fn load_all(ctx: &Context) -> IconSet {
    [
        ("app", &include_bytes!("../assets/app_icon.png")[..]),
        ("dps", &include_bytes!("../assets/faction_dps.png")[..]),
        ("pps", &include_bytes!("../assets/faction_pps.png")[..]),
        ("opg", &include_bytes!("../assets/faction_opg.png")[..]),
        ("fsb", &include_bytes!("../assets/faction_fsb.png")[..]),
        ("sk", &include_bytes!("../assets/faction_sk.png")[..]),
        ("usbm", &include_bytes!("../assets/faction_usbm.png")[..]),
        ("usbf", &include_bytes!("../assets/faction_usbf.png")[..]),
        ("book", &include_bytes!("../assets/ic_book.png")[..]),
        ("send", &include_bytes!("../assets/ic_send.png")[..]),
        ("eye", &include_bytes!("../assets/ic_eye.png")[..]),
        ("megaphone", &include_bytes!("../assets/ic_megaphone.png")[..]),
        ("drag", &include_bytes!("../assets/ic_drag.png")[..]),
        ("check", &include_bytes!("../assets/ic_check.png")[..]),
    ]
    .into_iter()
    .map(|(name, bytes)| (name, load(ctx, name, bytes)))
    .collect()
}
