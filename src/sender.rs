//! Отправка фразы в чат игры: буфер обмена → открытие чата → Ctrl+A/V → Enter.

use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use enigo::{Direction, Enigo, Key, Keyboard, Settings};

use crate::data::{CHAT_SCAN, COOLDOWN_MS, SEND_DELAY_MS};

const CTRL_A: [Key; 2] = [Key::Control, Key::A];
const CTRL_V: [Key; 2] = [Key::Control, Key::V];

fn chord(enigo: &mut Enigo, keys: &[Key]) {
    for key in keys { let _ = enigo.key(*key, Direction::Press); }
    for key in keys.iter().rev() { let _ = enigo.key(*key, Direction::Release); }
}

fn worker(rx: mpsc::Receiver<String>, done: mpsc::Sender<()>) {
    let mut enigo = match Enigo::new(&Settings::default()) {
        Ok(e) => e,
        Err(err) => {
            eprintln!("[krp_helpxetsiw] Enigo недоступен: {err:?}");
            return;
        }
    };
    let mut clipboard = arboard::Clipboard::new().ok();
    let pause = Duration::from_millis(SEND_DELAY_MS);
    let cooldown = Duration::from_millis(COOLDOWN_MS);
    let mut last_send: Option<Instant> = None;

    while let Ok(text) = rx.recv() {
        if let Some(t) = last_send {
            if t.elapsed() < cooldown {
                let _ = done.send(());
                continue;
            }
        }
        last_send = Some(Instant::now());

        let old_clip = clipboard.as_mut().and_then(|c| c.get_text().ok());
        if let Some(c) = clipboard.as_mut() {
            let _ = c.set_text(text.clone());
        }

        // Снимаем залипшие модификаторы, чтобы сочетания не сработали в игре.
        for key in [Key::Alt, Key::Control, Key::Shift] {
            let _ = enigo.key(key, Direction::Release);
        }
        thread::sleep(pause);
        let _ = enigo.raw(CHAT_SCAN, Direction::Click);
        thread::sleep(pause);
        chord(&mut enigo, &CTRL_A);
        chord(&mut enigo, &CTRL_V);
        thread::sleep(pause);
        let _ = enigo.key(Key::Return, Direction::Click);

        if let (Some(old), Some(c)) = (old_clip, clipboard.as_mut()) {
            thread::sleep(pause);
            let _ = c.set_text(old);
        }
        let _ = done.send(());
    }
}

/// Возвращает (канал команд, канал подтверждений отправки).
pub fn spawn() -> (mpsc::Sender<String>, mpsc::Receiver<()>) {
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    thread::spawn(move || worker(cmd_rx, done_tx));
    (cmd_tx, done_rx)
}
