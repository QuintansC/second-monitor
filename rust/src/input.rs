use anyhow::Result;
use serde::Deserialize;
use std::sync::mpsc;

use enigo::{Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};

use crate::capture;

// ---------------------------------------------------------------------------
// Event types — deserialized directly from the JSON sent by the frontend
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum InputEvent {
    Move     { x: f64, y: f64 },
    Click    { x: f64, y: f64, #[serde(default)] button: Option<String> },
    Dblclick { x: f64, y: f64 },
    Scroll   { x: f64, y: f64, delta: i32 },
    Keydown  { key: String },
    Keypress { text: String },
}

// ---------------------------------------------------------------------------
// Startup — spawns a dedicated native thread that owns the Enigo instance
// and processes events from a sync channel.
//
// Using a dedicated thread (not spawn_blocking) because:
//   - Enigo is created once and reused → no overhead per event
//   - Mouse events arrive at ~60Hz; a channel avoids saturating the blocking pool
//   - Input events must be sequential (can't have concurrent mouse moves)
// ---------------------------------------------------------------------------

pub fn start(monitor_index: usize) -> Result<mpsc::SyncSender<InputEvent>> {
    // Bounded channel: if the input thread falls behind, excess events are dropped
    // rather than buffering indefinitely (correct behavior for live input)
    let (tx, rx) = mpsc::sync_channel::<InputEvent>(64);

    std::thread::spawn(move || {
        let rect = match get_monitor_rect(monitor_index) {
            Some(r) => r,
            None    => {
                tracing::error!("Monitor {} não encontrado — input desativado", monitor_index);
                return;
            }
        };

        let mut enigo = match Enigo::new(&Settings::default()) {
            Ok(e)  => e,
            Err(e) => {
                tracing::error!("Falha ao inicializar Enigo: {:?}", e);
                return;
            }
        };

        tracing::info!("Thread de input iniciada — monitor {} ({},{} {}x{})",
            monitor_index, rect.0, rect.1, rect.2, rect.3);

        while let Ok(event) = rx.recv() {
            if let Err(e) = process(&mut enigo, event, rect) {
                tracing::warn!("Input falhou: {:#}", e);
            }
        }
    });

    Ok(tx)
}

// ---------------------------------------------------------------------------
// Event processing
// ---------------------------------------------------------------------------

fn process(enigo: &mut Enigo, event: InputEvent, rect: (i32, i32, u32, u32)) -> Result<()> {
    let (left, top, width, height) = rect;

    match event {
        InputEvent::Move { x, y } => {
            let (ax, ay) = to_abs(left, top, width, height, x, y);
            enigo.move_mouse(ax, ay, Coordinate::Abs)?;
        }

        InputEvent::Click { x, y, button } => {
            let (ax, ay) = to_abs(left, top, width, height, x, y);
            enigo.move_mouse(ax, ay, Coordinate::Abs)?;
            enigo.button(parse_button(button.as_deref()), Direction::Click)?;
        }

        InputEvent::Dblclick { x, y } => {
            let (ax, ay) = to_abs(left, top, width, height, x, y);
            enigo.move_mouse(ax, ay, Coordinate::Abs)?;
            enigo.button(Button::Left, Direction::Click)?;
            enigo.button(Button::Left, Direction::Click)?;
        }

        InputEvent::Scroll { x, y, delta } => {
            let (ax, ay) = to_abs(left, top, width, height, x, y);
            enigo.move_mouse(ax, ay, Coordinate::Abs)?;
            enigo.scroll(delta, Axis::Vertical)?;
        }

        InputEvent::Keydown { key } => {
            if let Some(k) = map_key(&key) {
                enigo.key(k, Direction::Click)?;
            } else {
                tracing::debug!("Tecla desconhecida: {}", key);
            }
        }

        InputEvent::Keypress { text } => {
            for ch in text.chars() {
                enigo.key(Key::Unicode(ch), Direction::Click)?;
            }
        }
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn to_abs(left: i32, top: i32, w: u32, h: u32, rx: f64, ry: f64) -> (i32, i32) {
    let ax = left + (rx * w as f64) as i32;
    let ay = top  + (ry * h as f64) as i32;
    (ax, ay)
}

fn parse_button(s: Option<&str>) -> Button {
    match s {
        Some("right")  => Button::Right,
        Some("middle") => Button::Middle,
        _              => Button::Left,
    }
}

fn map_key(key: &str) -> Option<Key> {
    Some(match key {
        "enter"    => Key::Return,
        "backspace"=> Key::Backspace,
        "tab"      => Key::Tab,
        "escape"   => Key::Escape,
        "delete"   => Key::Delete,
        "insert"   => Key::Insert,
        "home"     => Key::Home,
        "end"      => Key::End,
        "pageup"   => Key::PageUp,
        "pagedown" => Key::PageDown,
        "up"       => Key::UpArrow,
        "down"     => Key::DownArrow,
        "left"     => Key::LeftArrow,
        "right"    => Key::RightArrow,
        "f1"  => Key::F1,  "f2"  => Key::F2,  "f3"  => Key::F3,
        "f4"  => Key::F4,  "f5"  => Key::F5,  "f6"  => Key::F6,
        "f7"  => Key::F7,  "f8"  => Key::F8,  "f9"  => Key::F9,
        "f10" => Key::F10, "f11" => Key::F11, "f12" => Key::F12,
        "space" => Key::Space,
        "ctrl"  => Key::Control,
        "alt"   => Key::Alt,
        "shift" => Key::Shift,
        "win"   => Key::Meta,
        _ => return None,
    })
}

fn get_monitor_rect(monitor_index: usize) -> Option<(i32, i32, u32, u32)> {
    capture::list_monitors()
        .ok()?
        .into_iter()
        .find(|m| m.index == monitor_index)
        .map(|m| (m.left, m.top, m.width, m.height))
}
