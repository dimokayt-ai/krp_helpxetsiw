//! Главное окно, панель подсказок и шпаргалка в стиле Apple.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Button, Color32, Context, CornerRadius, Frame, Image, Layout, Margin, Rangef,
    RichText, ScrollArea, Sense, Shadow, Stroke, TextEdit, Ui, Vec2, Window, pos2,
};

use crate::config::{self, PhraseData};
use crate::data::{self, APP_NAME, APP_VERSION, APP_TITLE, FACTIONS};
use crate::hotkeys::{self, Combo};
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
    hotkey_rx: Receiver<Combo>,
    send_tx: Sender<String>,
    sent_rx: Receiver<()>,
    hotkey_map: HashMap<Combo, (usize, usize)>,
    overlay_pos: Option<Vec2>,
    icons: IconSet,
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
        let icons = icons::load_all(&cc.egui_ctx);

        let path = config::config_path();
        let data = config::load(&path);
        let texts = data.sections.iter()
            .map(|(key, rows)| (key.clone(), rows.iter().map(|r| r[2].clone()).collect()))
            .collect();
        let profiles = FACTIONS.iter()
            .map(|f| data.profiles.get(f.id).cloned().unwrap_or_else(||
                [f.rank_default.to_owned(), f.name_default.to_owned()]))
            .collect();
        let (hotkey_tx, hotkey_rx) = std::sync::mpsc::channel();
        hotkeys::spawn(hotkey_tx);
        let (send_tx, sent_rx) = sender::spawn();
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
            hotkey_rx, send_tx, sent_rx,
            hotkey_map: HashMap::new(),
            overlay_pos: None,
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
        self.hotkey_map.clear();
        for (si, key) in self.faction().sections.iter().enumerate() {
            if let Some(rows) = self.data.sections.get(*key) {
                for (ri, row) in rows.iter().enumerate() {
                    if let Some(combo) = hotkeys::parse(&row[1]) {
                        self.hotkey_map.insert(combo, (si, ri));
                    }
                }
            }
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

    fn handle_hotkeys(&mut self) {
        while let Ok(combo) = self.hotkey_rx.try_recv() {
            if hotkeys::is_ctrl_hints(combo) {
                self.show_hints = !self.show_hints;
            } else if hotkeys::is_ctrl_megaphone(combo) {
                if let Some(key) = self.faction().megaphone {
                    if let Some(text) = self.data.megaphones.get(key).cloned() {
                        self.dispatch_text(&text);
                    }
                }
            } else if let Some(&(si, ri)) = self.hotkey_map.get(&combo) {
                self.dispatch_row(si, ri);
            }
        }
        while self.sent_rx.try_recv().is_ok() {
            self.sent_count += 1;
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
                            ui.toggle_value(&mut self.show_hints, "Подсказки");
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

    fn overlay(&mut self, ctx: &Context) {
        let screen = ctx.viewport_rect();
        let pos = *self.overlay_pos.get_or_insert(Vec2::new(12.0, screen.max.y - 470.0));
        let accent = self.accent;
        let alpha = self.overlay_alpha;
        let count = self.sent_count;
        let keys: Vec<&'static str> = self.faction().sections.to_vec();
        let rows: Vec<Vec<(String, String)>> = keys.iter().map(|key|
            self.data.sections.get(*key).map(|rs| rs.iter()
                .map(|r| (r[0].clone(), r[1].clone())).collect()).unwrap_or_default()
        ).collect();
        let section_titles: Vec<&str> = keys.iter().map(|k|
            data::section(k).map(|s| s.tab).unwrap_or(*k)).collect();
        let section_groups: Vec<&str> = keys.iter().map(|k|
            data::section(k).map(|s| s.group).unwrap_or("")).collect();
        let drag_icon = self.img("drag", Vec2::splat(14.0), MUTED);
        let megaphone_icon = self.img("megaphone", Vec2::splat(14.0), accent);
        let has_megaphone = self.faction().megaphone.is_some();

        let mut open = true;
        Window::new("overlay")
            .open(&mut open)
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .movable(true)
            .drag_area(egui::WindowDrag::Anywhere)
            .fixed_pos(pos2(pos.x, pos.y))
            .fade_out(false)
            .frame(Frame::NONE)
            .show(ctx, |ui| {
                ui.set_opacity(alpha);
                ui.add(drag_icon);
                let drag = ui.add(
                    egui::Label::new(RichText::new("Быстрые фразы").size(12.0).strong().color(TEXT))
                        .sense(Sense::drag())
                );
                if drag.dragged() {
                    *self.overlay_pos.get_or_insert(pos) += drag.drag_delta();
                }
                ui.label(RichText::new("Ctrl+` — скрыть · перетащите за заголовок")
                    .size(9.0).color(MUTED));

                card_frame().show(ui, |ui| {
                    ui.set_max_width(330.0);
                    ScrollArea::vertical().max_height(330.0).show(ui, |ui| {
                        for (idx, _) in keys.iter().enumerate() {
                            ui.label(RichText::new(format!("{}  ·  {}",
                                section_titles[idx].to_uppercase(), section_groups[idx]))
                                .size(9.5).strong().color(accent));
                            for (label, hotkey) in &rows[idx] {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(data::pretty_key(hotkey))
                                        .monospace().size(9.0).color(MUTED));
                                    ui.label(RichText::new(label).size(9.5).color(TEXT));
                                });
                            }
                            ui.add_space(5.0);
                        }
                    });
                    if has_megaphone {
                        ui.horizontal(|ui| {
                            ui.add(megaphone_icon);
                            ui.label(RichText::new("МЕГАФОН: Ctrl+;").size(10.0).strong().color(accent));
                        });
                    }
                    ui.separator();
                    ui.label(RichText::new(format!("СЧЁТЧИК: {}", count))
                        .size(10.0).strong().color(accent));
                });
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
        self.handle_hotkeys();

        // Плавный, критически демпфированный переход акцента между фракциями.
        let dt = ctx.input(|i| i.stable_dt);
        let target = self.faction().accent;
        if self.accent != target {
            self.accent = mix(self.accent, target, (dt / 0.28).min(1.0));
            ctx.request_repaint();
        }

        self.sidebar(ui);
        self.main_panel(ui);

        if self.show_hints { self.overlay(&ctx); }
        if self.show_articles { self.articles(&ctx); }
        self.splash(&ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_state();
    }
}
