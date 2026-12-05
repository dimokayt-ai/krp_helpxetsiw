//! Глобальный перехват клавиатуры (Windows / macOS / X11 через rdev).

use std::sync::mpsc;
use std::thread;

use rdev::{EventType, Key};

pub const MOD_CTRL: u8 = 1;
pub const MOD_ALT: u8 = 2;
pub const MOD_SHIFT: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Combo {
    pub mods: u8,
    pub key: Key,
}

fn digit(d: char) -> Option<Key> {
    Some(match d {
        '1' => Key::Num1, '2' => Key::Num2, '3' => Key::Num3, '4' => Key::Num4,
        '5' => Key::Num5, '6' => Key::Num6, '7' => Key::Num7, '8' => Key::Num8,
        '9' => Key::Num9, '0' => Key::Num0,
        _ => return None,
    })
}

fn function(n: u32) -> Option<Key> {
    Some(match n {
        1 => Key::F1, 2 => Key::F2, 3 => Key::F3, 4 => Key::F4,
        5 => Key::F5, 6 => Key::F6, 7 => Key::F7, 8 => Key::F8,
        9 => Key::F9, 10 => Key::F10, 11 => Key::F11, 12 => Key::F12,
        _ => return None,
    })
}

/// Парсит строку из phrases.json (`ctrl+shift+1`, `f5`, `alt+0` …).
pub fn parse(hotkey: &str) -> Option<Combo> {
    let normalized = hotkey.to_lowercase().replace(' ', "");
    let parts: Vec<&str> = normalized.split('+').collect();
    let (last, mods_part) = parts.split_last()?;
    let mut mods = 0u8;
    for m in mods_part {
        match *m {
            "ctrl" => mods |= MOD_CTRL,
            "alt" => mods |= MOD_ALT,
            "shift" => mods |= MOD_SHIFT,
            _ => return None,
        }
    }
    let key = if let Some(n) = last.strip_prefix('f') {
        function(n.parse().ok()?)?
    } else if last.chars().count() == 1 {
        digit(last.chars().next()?)?
    } else {
        return None;
    };
    Some(Combo { mods, key })
}

/// Запускает поток-слушатель. Возвращает None при ошибке установки хука.
pub fn spawn(tx: mpsc::Sender<Combo>) -> Option<thread::JoinHandle<()>> {
    let handle = thread::spawn(move || {
        let mut mods = 0u8;
        let callback = move |event: rdev::Event| {
            match event.event_type {
                EventType::KeyPress(key) => {
                    match key {
                        Key::ControlLeft | Key::ControlRight => { mods |= MOD_CTRL; return; }
                        Key::Alt | Key::AltGr => { mods |= MOD_ALT; return; }
                        Key::ShiftLeft | Key::ShiftRight => { mods |= MOD_SHIFT; return; }
                        _ => {}
                    }
                    let _ = tx.send(Combo { mods, key });
                }
                EventType::KeyRelease(key) => {
                    match key {
                        Key::ControlLeft | Key::ControlRight => mods &= !MOD_CTRL,
                        Key::Alt | Key::AltGr => mods &= !MOD_ALT,
                        Key::ShiftLeft | Key::ShiftRight => mods &= !MOD_SHIFT,
                        _ => {}
                    }
                }
                _ => {}
            }
        };
        if let Err(err) = rdev::listen(callback) {
            eprintln!("[krp_helpxetsiw] не удалось установить глобальный хук: {err:?}");
        }
    });
    Some(handle)
}

pub fn is_ctrl_hints(c: Combo) -> bool {
    c.mods == MOD_CTRL && c.key == Key::BackQuote
}

pub fn is_ctrl_megaphone(c: Combo) -> bool {
    c.mods == MOD_CTRL && c.key == Key::SemiColon
}
