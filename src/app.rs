//! Главное окно, панель подсказок и шпаргалка в стиле Apple.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Button, Color32, Context, CornerRadius, Frame, Image, Layout, Margin, Pos2,
    Rangef, RichText, ScrollArea, Sense, Shadow, Stroke, TextEdit, Ui, Vec2, Window,
};

use crate::config::{self, PhraseData, Row};
use crate::data::{self, APP_NAME, APP_VERSION, APP_TITLE, FACTIONS};
use crate::dispatch::{self, DispatchState, Event};
use crate::hotkeys;
use crate::icons::{self, IconSet};
use crate::sender;

const BG: Color32 = Color32::from_rgb(30, 30, 32);
const SIDEBAR: Color32 = Color32::from_rgb(38, 38, 41);
const CARD: Color32 = Color32::from_rgb(44, 44, 47);
const TEXT: Color32 = Color32::from_rgb(245, 245, 247);
const MUTED: Color32 = Color32::from_rgb(152, 152, 158);
const SEPARATOR: Color32 = Color32::from_rgb(66, 66, 70);
const SPLASH_SECONDS: f32 = 2.4;

fn soft_shadow() -> Shadow {
    Shadow { offset: [0, 3], blur: 14, spread: 0, color: Color32::from_black_alpha(90) }
}

fn card_frame() -> Frame {
    Frame::new()
        .fill(CARD)
        .corner_radius(CornerRadius::same(12))
        .stroke(Stroke::new(1.0, SEPARATOR))
        .shadow(soft_shadow())
        .inner_margin(Margin::symmetric(12, 10))
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let c = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(c(a.r(), b.r()), c(a.g(), b.g()), c(a.b(), b.b()), 255)
}

fn tint(accent: Color32) -> Color32 {
    mix(accent, CARD, 0.78)
}

pub struct KrpApp {
    data: PhraseData,
    path: PathBuf,
    texts: BTreeMap<String, Vec<String>>,
    profiles: Vec<[String; 2]>,
    current: usize,
    tabs: Vec<usize>,
    show_hints: bool,
    overlay_alpha: f32,
    show_articles: bool,
    articles_tab: usize,
    sent_count: u64,
    status: String,
    accent: Color32,
    splash: Option<Instant>,
    send_tx: Sender<String>,
    shared: Arc<Mutex<DispatchState>>,
    overlay_pos: Arc<Mutex<Pos2>>,
    overlay_meta: Arc<BTreeMap<String, Vec<Row>>>,
    icons: Arc<IconSet>,
}

impl KrpApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = eframe::egui::Visuals::dark();
        visuals.widgets.noninteractive.bg_fill = CARD;
        visuals.widgets.inactive.bg_fill = CARD;
        visuals.widgets.hovered.bg_fill = mix(CARD, Color32::WHITE, 0.08);
        visuals.widgets.active.bg_fill = mix(CARD, Color32::WHITE, 0.12);
        visuals.selection.bg_fill = FACTIONS[0].accent;
        cc.egui_ctx.set_visuals(visuals);
        let icons = Arc::new(icons::load_all(&cc.egui_ctx));

        let path = config::config_path();
        let data = config::load(&path);
        let texts: BTreeMap<String, Vec<String>> = data.sections.iter()
            .map(|(key, rows)| (key.clone(), rows.iter().map(|r| r[2].clone()).collect()))
            .collect();
        let profiles: Vec<[String; 2]> = FACTIONS.iter()
            .map(|f| data.profiles.get(f.id).cloned().unwrap_or_else(||
                [f.rank_default.to_owned(), f.name_default.to_owned()]))
            .collect();
        let overlay_meta = Arc::new(data.sections.clone());
        // Один канал событий: хоткеи из rdev и подтверждения отправки.
        // Диспетчер живёт в своём потоке и не зависит от отрисовки окна.
        let (event_tx, event_rx) = std::sync::mpsc::channel();
        hotkeys::spawn(event_tx.clone());
        let (send_tx, sent_rx) = sender::spawn();
        let ack_tx = event_tx.clone();
        std::thread::spawn(move || {
            while let Ok(()) = sent_rx.recv() {
                let _ = ack_tx.send(Event::Sent);
            }
        });

        let mut state = DispatchState::default();
        state.current = 0;
        state.texts = texts.clone();
        state.profiles = profiles.clone();
        state.megaphones = data.megaphones.clone();
        state.show_hints = true;
        state.overlay_alpha = 0.75;
        let shared = Arc::new(Mutex::new(state));
        dispatch::spawn(shared.clone(), event_rx, send_tx.clone());

        let mut app = Self {
            data, path, texts, profiles,
            current: 0,
            tabs: vec![0; FACTIONS.len()],
            show_hints: true,
            overlay_alpha: 0.75,
            show_articles: false,
            articles_tab: 0,
            sent_count: 0,
            status: String::new(),
            accent: FACTIONS[0].accent,
            splash: Some(Instant::now()),
            send_tx, shared,
            overlay_pos: Arc::new(Mutex::new(Pos2::new(12.0, 12.0))),
            overlay_meta,
            icons,
        };
        app.rebuild_hotkeys();
        app.refresh_status();
        app
    }

    fn faction(&self) -> &'static data::Faction { &FACTIONS[self.current] }

    fn img(&self, key: &str, size: Vec2, tint: Color32) -> Image<'static> {
        let texture = self.icons.get(key).unwrap_or_else(|| panic!("иконка {key} не загружена"));
        Image::from_texture(texture).fit_to_exact_size(size).tint(tint)
    }

    fn rebuild_hotkeys(&mut self) {
        let mut map = HashMap::new();
        for (si, key) in self.faction().sections.iter().enumerate() {
            if let Some(rows) = self.data.sections.get(*key) {
                for (ri, row) in rows.iter().enumerate() {
                    if let Some(combo) = hotkeys::parse(&row[1]) {
                        map.insert(combo, (si, ri));
                    }
                }
            }
        }
        if let Ok(mut state) = self.shared.lock() {
            state.current = self.current;
            state.hotkey_map = map;
        }
    }

    fn save_state(&mut self) {
        for (key, rows) in &mut self.data.sections {
            if let Some(texts) = self.texts.get(key) {
                for (row, text) in rows.iter_mut().zip(texts) {
                    row[2] = text.clone();
                }
            }
        }
        for (f, pair) in FACTIONS.iter().zip(&self.profiles) {
            self.data.profiles.insert(f.id.to_owned(), pair.clone());
        }
        let _ = config::save(&self.data, &self.path);
        if let Ok(mut state) = self.shared.lock() {
            state.current = self.current;
            state.texts = self.texts.clone();
            state.profiles = self.profiles.clone();
            state.show_hints = self.show_hints;
        }
    }

    fn dispatch_text(&mut self, raw: &str) {
        self.save_state();
        let profile = &self.profiles[self.current];
        let text = raw.replace("{rank}", &profile[0]).replace("{name}", &profile[1]);
        if self.send_tx.send(text).is_ok() {
            self.status = "Фраза отправлена в чат".to_owned();
        }
    }

    fn dispatch_row(&mut self, si: usize, ri: usize) {
        let Some(key) = self.faction().sections.get(si).copied() else { return; };
        let Some(text) = self.texts.get(key).and_then(|v| v.get(ri)).cloned() else { return; };
        self.dispatch_text(&text);
    }

    fn refresh_status(&mut self) {
        let f = self.faction();
        self.status = format!(
            "{}: F1–F8 · Alt+1–0 · Ctrl+1–0 · Ctrl+⇧+1–0 · Ctrl+⌥+1–0 · Ctrl+F1–F2 · Ctrl+; мегафон · Ctrl+` подсказки",
            f.title
        );
    }

    fn switch_faction(&mut self, idx: usize) {
        if idx == self.current { return; }
        self.save_state();
        self.current = idx;
        self.accent = self.faction().accent;
        self.rebuild_hotkeys();
        self.refresh_status();
    }

    /// Диспетчер обновляет счётчик и видимость подсказок в своём потоке;
    /// здесь только подтягиваем значения для отрисовки.
    fn sync_from_dispatcher(&mut self) {
        if let Ok(state) = self.shared.lock() {
            self.show_hints = state.show_hints;
            self.sent_count = state.sent_count;
        }
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        egui::Panel::left("krp_sidebar")
            .size_range(Rangef::new(224.0, 224.0))
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(SIDEBAR).inner_margin(Margin::symmetric(14, 18)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let logo = self.img("app", Vec2::splat(30.0), Color32::WHITE)
                        .corner_radius(CornerRadius::same(8));
                    ui.add(logo);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(APP_NAME).strong().size(15.0).color(TEXT));
                        ui.label(RichText::new("RP helper").size(10.5).color(MUTED));
                    });
                });
                ui.add_space(26.0);
                ui.label(RichText::new("ФРАКЦИИ").size(10.0).strong().color(MUTED));
                ui.add_space(6.0);

                for (idx, f) in FACTIONS.iter().enumerate() {
                    let selected = idx == self.current;
                    let fill = if selected { self.accent } else { Color32::TRANSPARENT };
                    let text_color = if selected { Color32::WHITE } else { TEXT };
                    let icon_tint = if selected { Color32::WHITE } else { self.accent };
                    let btn = Button::image_and_text(
                        self.img(f.id, Vec2::splat(18.0), icon_tint),
                        RichText::new(f.title).size(13.5).color(text_color),
                    ).fill(fill).min_size(Vec2::new(190.0, 36.0));
                    if ui.add(btn).clicked() { self.switch_faction(idx); }
                    ui.add_space(3.0);
                }

                ui.add_space(20.0);
                ui.label(RichText::new("ГОРЯЧИЕ КЛАВИШИ").size(10.0).strong().color(MUTED));
                ui.add_space(6.0);
                for line in [
                    "⌃ F1–F8 — фразы",
                    "⌥ 1–0 — фразы",
                    "⌃ 1–0 — фразы",
                    "⌃ ⇧ 1–0 — фразы",
                    "⌃ ⌥ 1–0 — фразы",
                    "⌃ ; — мегафон",
                    "⌃ ` — подсказки",
                ] {
                    ui.label(RichText::new(line).size(10.5).color(MUTED));
                }
                ui.add_space(20.0);
                ui.label(RichText::new(format!("v{}", APP_VERSION)).size(10.0).color(MUTED));
            });
    }

    fn main_panel(&mut self, ui: &mut Ui) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(22, 16)))
            .show(ui, |ui| {
                // ── Заголовок ──────────────────────────────────────────────
                ui.horizontal(|ui| {
                    let header_logo = self.img("app", Vec2::splat(36.0), Color32::WHITE)
                        .corner_radius(CornerRadius::same(9));
                    ui.add(header_logo);
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(APP_TITLE).size(23.0).strong().color(TEXT));
                        ui.label(RichText::new(format!("{} · {}", self.faction().title, self.faction().subtitle))
                            .size(12.0).color(MUTED));
                    });
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        let btn = Button::image_and_text(
                            self.img("book", Vec2::splat(16.0), Color32::WHITE),
                            RichText::new("Шпаргалка").size(12.5).strong().color(Color32::WHITE),
                        ).fill(self.accent).corner_radius(CornerRadius::same(9))
                            .image_tint_follows_text_color(true);
                        if ui.add(btn).clicked() { self.show_articles = true; }
                    });
                });
                ui.add_space(12.0);

                // ── Профиль и настройки ───────────────────────────────────
                let (rank_label, name_label) = (self.faction().rank_label, self.faction().name_label);
                let f_idx = self.current;
                card_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(rank_label).size(12.0).strong().color(TEXT));
                        ui.add_sized([160.0, 28.0], TextEdit::singleline(&mut self.profiles[f_idx][0]));
                        ui.add_space(10.0);
                        ui.label(RichText::new(name_label).size(12.0).strong().color(TEXT));
                        ui.add_sized([160.0, 28.0], TextEdit::singleline(&mut self.profiles[f_idx][1]));
                        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("{}%", (self.overlay_alpha * 100.0).round() as i32))
                                .size(11.0).color(MUTED));
                            ui.add_sized([180.0, 20.0], egui::Slider::new(&mut self.overlay_alpha, 0.3..=1.0)
                                .show_value(false));
                            let eye = self.img("eye", Vec2::splat(15.0), self.accent);
                            ui.add(eye);
                            let before = self.show_hints;
                            ui.toggle_value(&mut self.show_hints, "Подсказки");
                            if before != self.show_hints {
                                if let Ok(mut state) = self.shared.lock() {
                                    state.show_hints = self.show_hints;
                                }
                            }
                        });
                    });
                });
                ui.add_space(14.0);

                // ── Вкладки разделов ───────────────────────────────────────
                ui.horizontal_wrapped(|ui| {
                    for (i, key) in self.faction().sections.iter().enumerate() {
                        let title = data::section(key).map(|s| s.tab).unwrap_or(*key);
                        let selected = self.tabs[self.current] == i;
                        let btn = Button::new(RichText::new(title).size(12.5).strong())
                            .fill(if selected { self.accent } else { CARD })
                            .corner_radius(CornerRadius::same(8))
                            .stroke(Stroke::new(1.0, if selected { self.accent } else { SEPARATOR }));
                        if ui.add(btn).clicked() { self.tabs[self.current] = i; }
                    }
                });
                ui.add_space(10.0);

                // ── Фразы ──────────────────────────────────────────────────
                let section_idx = self.tabs[self.current];
                let Some(section_key) = self.faction().sections.get(section_idx).copied() else { return; };
                let labels: Vec<String> = self.data.sections.get(section_key)
                    .map(|rows| rows.iter().map(|r| r[0].clone()).collect())
                    .unwrap_or_default();
                let hotkeys: Vec<String> = self.data.sections.get(section_key)
                    .map(|rows| rows.iter().map(|r| r[1].clone()).collect())
                    .unwrap_or_default();
                let accent = self.accent;
                let mut pending_send = None;

                {
                    let texts = self.texts.entry(section_key.to_owned()).or_default();
                    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        for (i, label) in labels.iter().enumerate() {
                            card_frame().show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    Frame::new()
                                        .fill(tint(accent))
                                        .corner_radius(CornerRadius::same(8))
                                        .inner_margin(Margin::symmetric(8, 6))
                                        .show(ui, |ui| {
                                            ui.label(RichText::new(data::pretty_key(&hotkeys[i]))
                                                .monospace().size(12.0).strong().color(accent));
                                        });
                                    ui.vertical(|ui| {
                                        ui.set_min_width(160.0);
                                        ui.label(RichText::new(label).size(12.5).strong().color(TEXT));
                                        ui.add_sized([ui.available_width(), 28.0],
                                            TextEdit::singleline(&mut texts[i]).id_salt((section_key, i)));
                                    });
                                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                        let btn = Button::image_and_text(
                                            Image::from_texture(&self.icons["send"])
                                                .fit_to_exact_size(Vec2::splat(14.0))
                                                .tint(Color32::WHITE),
                                            RichText::new("Отправить").size(12.0).strong().color(Color32::WHITE),
                                        ).fill(accent).corner_radius(CornerRadius::same(8))
                                            .image_tint_follows_text_color(true);
                                        if ui.add(btn).clicked() { pending_send = Some((section_idx, i)); }
                                    });
                                });
                            });
                            ui.add_space(4.0);
                        }
                    });
                }
                if let Some((si, ri)) = pending_send { self.dispatch_row(si, ri); }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&self.status).size(10.5).color(MUTED));
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        Frame::new().fill(tint(self.accent)).corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(10, 4)).show(ui, |ui| {
                                ui.label(RichText::new(format!("Отправлено: {}", self.sent_count))
                                    .size(11.0).strong().color(self.accent));
                            });
                    });
                });
            });
    }

    /// Отдельное нативное окно-оверлей: не ограничено размерами главного окна,
    /// всегда поверх других (включая полноэкранные приложения) и двигается свободно.
    fn overlay_viewport(&mut self, ctx: &Context) {
        if !self.show_hints { return; }
        let id = egui::ViewportId::from_hash_of("krp_hints");
        let shared = self.shared.clone();
        let icons = self.icons.clone();
        let meta = self.overlay_meta.clone();
        let pos = self.overlay_pos.clone();
        let current = *pos.lock().unwrap();

        let builder = egui::ViewportBuilder::default()
            .with_title("Подсказки")
            .with_inner_size([340.0, 470.0])
            .with_position(current)
            .with_decorations(false)
            .with_resizable(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_taskbar(false);

        ctx.show_viewport_deferred(id, builder, move |ui, class| {
            if class == egui::ViewportClass::EmbeddedWindow {
                ui.label("Оверлей доступен только в отдельном окне");
                return;
            }
            if ui.input(|i| i.viewport().close_requested()) {
                if let Ok(mut state) = shared.lock() { state.show_hints = false; }
            }
            let handle = ui.allocate_response(
                Vec2::new(ui.available_width(), 24.0), Sense::drag(),
            );
            if handle.dragged() {
                let delta = handle.drag_delta();
                if let Ok(mut guard) = pos.lock() {
                    *guard += delta;
                    let new_pos = *guard;
                    ui.ctx().send_viewport_cmd_to(id, egui::ViewportCommand::OuterPosition(new_pos));
                }
            }
            Self::draw_hint_ui(ui, &shared, &icons, &meta);
        });
    }

    fn draw_hint_ui(
        ui: &mut Ui,
        shared: &Arc<Mutex<DispatchState>>,
        icons: &IconSet,
        meta: &BTreeMap<String, Vec<Row>>,
    ) {
        let Ok(state) = shared.lock() else { return; };
        let faction = &FACTIONS[state.current];
        let accent = faction.accent;
        let count = state.sent_count;
        let alpha = (state.overlay_alpha.clamp(0.0, 1.0) * 255.0).round() as u8;

        card_frame()
            .fill(Color32::from_rgba_premultiplied(36, 36, 39, alpha))
            .show(ui, |ui| {
                ui.set_max_width(320.0);
                ui.horizontal(|ui| {
                    let drag = Image::from_texture(&icons["drag"])
                        .fit_to_exact_size(Vec2::splat(14.0)).tint(MUTED);
                    ui.add(drag);
                    ui.label(RichText::new("Быстрые фразы").size(12.0).strong().color(TEXT));
                });
                ui.label(RichText::new("Ctrl+` — скрыть · перетащите")
                    .size(9.0).color(MUTED));
                ui.separator();
                ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                    for key in faction.sections {
                        let Some(section) = data::section(key) else { continue; };
                        ui.label(RichText::new(format!("{}  ·  {}",
                            section.tab.to_uppercase(), section.group))
                            .size(9.5).strong().color(accent));
                        if let Some(rows) = meta.get(*key) {
                            for row in rows {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(data::pretty_key(&row[1]))
                                        .monospace().size(9.0).color(MUTED));
                                    ui.label(RichText::new(&row[0]).size(9.5).color(TEXT));
                                });
                            }
                        }
                        ui.add_space(5.0);
                    }
                });
                if faction.megaphone.is_some() {
                    ui.horizontal(|ui| {
                        let mega = Image::from_texture(&icons["megaphone"])
                            .fit_to_exact_size(Vec2::splat(14.0)).tint(accent);
                        ui.add(mega);
                        ui.label(RichText::new("МЕГАФОН: Ctrl+;").size(10.0).strong().color(accent));
                    });
                }
                ui.separator();
                ui.label(RichText::new(format!("СЧЁТЧИК: {}", count))
                    .size(10.0).strong().color(accent));
            });
    }

    fn articles(&mut self, ctx: &Context) {
        let mut open = self.show_articles;
        let accent = self.accent;
        let tab = self.articles_tab;
        let mut new_tab = tab;
        Window::new("Шпаргалка — статьи")
            .open(&mut open)
            .default_size(Vec2::new(720.0, 560.0))
            .min_size(Vec2::new(520.0, 380.0))
            .resizable(true)
            .frame(card_frame().fill(BG))
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (i, (title, _)) in data::ARTICLE_TABS.iter().enumerate() {
                        let selected = tab == i;
                        let btn = Button::new(RichText::new(*title).size(11.5).strong())
                            .fill(if selected { accent } else { CARD })
                            .corner_radius(CornerRadius::same(8));
                        if ui.add(btn).clicked() { new_tab = i; }
                    }
                });
                ui.add_space(8.0);
                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let (_, articles) = data::ARTICLE_TABS[tab];
                    for (code, desc) in articles {
                        card_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(*code).monospace().size(12.5).strong().color(accent));
                                ui.label(RichText::new(*desc).size(12.0).color(TEXT));
                            });
                        });
                        ui.add_space(3.0);
                    }
                });
            });
        self.articles_tab = new_tab;
        self.show_articles = open;
    }

    fn splash(&mut self, ctx: &Context) {
        let Some(start) = self.splash else { return; };
        let t = start.elapsed().as_secs_f32();
        if t >= SPLASH_SECONDS {
            self.splash = None;
            return;
        }
        let alpha = if t < 0.35 { t / 0.35 } else if t > SPLASH_SECONDS - 0.45 {
            (SPLASH_SECONDS - t) / 0.45
        } else { 1.0 };
        let accent = self.accent;
        let splash_icon = self.img("app", Vec2::splat(64.0), Color32::WHITE)
            .corner_radius(CornerRadius::same(14));
        let mut open = true;
        Window::new("splash")
            .open(&mut open)
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .frame(Frame::NONE)
            .show(ctx, |ui| {
                ui.set_opacity(alpha);
                Frame::new().fill(CARD).corner_radius(CornerRadius::same(20))
                    .stroke(Stroke::new(1.0, SEPARATOR)).shadow(soft_shadow())
                    .inner_margin(Margin::symmetric(46, 30)).show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add(splash_icon);
                            ui.add_space(6.0);
                            ui.label(RichText::new(APP_NAME).size(21.0).strong().color(TEXT));
                            ui.label(RichText::new(format!("v{} · к вашим услугам", APP_VERSION))
                                .size(11.0).color(MUTED));
                            ui.add_space(12.0);
                            let progress = (t / SPLASH_SECONDS).min(1.0);
                            ui.add(egui::ProgressBar::new(progress).desired_width(240.0).fill(accent));
                        });
                    });
            });
        ctx.request_repaint_after(Duration::from_millis(20));
    }
}

impl eframe::App for KrpApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.sync_from_dispatcher();

        // Плавный, критически демпфированный переход акцента между фракциями.
        let dt = ctx.input(|i| i.stable_dt);
        let target = self.faction().accent;
        if self.accent != target {
            self.accent = mix(self.accent, target, (dt / 0.28).min(1.0));
            ctx.request_repaint();
        }

        self.sidebar(ui);
        self.main_panel(ui);

        self.overlay_viewport(&ctx);
        if self.show_articles { self.articles(&ctx); }
        self.splash(&ctx);

        // Публикуем актуальные тексты/профили, чтобы хоткеи работали с последними правками.
        if let Ok(mut state) = self.shared.lock() {
            state.texts = self.texts.clone();
            state.profiles = self.profiles.clone();
            state.current = self.current;
            state.overlay_alpha = self.overlay_alpha;
        }
    }

    fn clear_color(&self, _visuals: &eframe::egui::Visuals) -> [f32; 4] {
        eframe::egui::Color32::TRANSPARENT.to_normalized_gamma_f32()
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_state();
    }
}
