//! Обработка глобальных хоткеев в отдельном потоке — работает, даже когда
//! главное окно скрыто, свёрнуто или поверх него полноэкранное приложение (F11).
//! GUI только публикует своё состояние в `DispatchState` и читает счётчик.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};
use std::sync::mpsc::Receiver;
use std::thread;

use crate::data::FACTIONS;
use crate::hotkeys::{self, Combo};

#[derive(Debug)]
pub enum Event {
    Combo(Combo),
    Sent,
}

#[derive(Default)]
pub struct DispatchState {
    pub current: usize,
    pub texts: BTreeMap<String, Vec<String>>,
    pub profiles: Vec<[String; 2]>,
    pub hotkey_map: HashMap<Combo, (usize, usize)>,
    pub megaphones: HashMap<String, String>,
    pub show_hints: bool,
    pub overlay_alpha: f32,
    pub sent_count: u64,
}

pub fn spawn(
    state: Arc<Mutex<DispatchState>>,
    rx: Receiver<Event>,
    send_tx: std::sync::mpsc::Sender<String>,
) {
    thread::spawn(move || {
        for event in rx {
            match event {
                Event::Sent => {
                    if let Ok(mut s) = state.lock() {
                        s.sent_count += 1;
                    }
                }
                Event::Combo(combo) => {
                    let text = {
                        let Ok(mut s) = state.lock() else { continue; };

                        if hotkeys::is_ctrl_hints(combo) {
                            s.show_hints = !s.show_hints;
                            continue;
                        }

                        let faction = &FACTIONS[s.current];
                        let raw = if hotkeys::is_ctrl_megaphone(combo) {
                            faction.megaphone
                                .and_then(|key| s.megaphones.get(key))
                                .cloned()
                        } else if let Some(&(si, ri)) = s.hotkey_map.get(&combo) {
                            faction.sections.get(si)
                                .and_then(|key| s.texts.get(*key))
                                .and_then(|rows| rows.get(ri))
                                .cloned()
                        } else {
                            None
                        };

                        raw.map(|raw| {
                            let profile = s.profiles.get(s.current)
                                .cloned()
                                .unwrap_or_else(|| [
                                    faction.rank_default.to_owned(),
                                    faction.name_default.to_owned(),
                                ]);
                            raw.replace("{rank}", &profile[0]).replace("{name}", &profile[1])
                        })
                    };

                    if let Some(text) = text {
                        let _ = send_tx.send(text);
                    }
                }
            }
        }
    });
}
