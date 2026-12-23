//! Общая таблица сочетаний клавиш UKeyAnimate и UDrawThis. Одно описание служит и обработке
//! нажатий ([`Shortcut::pressed`]), и подписи в меню ([`Shortcut::label`]) — они не разойдутся.
//!
//! Модификаторы сравниваются **точно**: Ctrl+S не срабатывает на Ctrl+Shift+S, поэтому порядок
//! проверок в программе не важен (у `consume_shortcut` egui Shift необязателен).

use egui::{Context, Key, Modifiers};

/// Сочетание: модификаторы и клавиша.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcut {
    pub mods: Modifiers,
    pub key: Key,
}

impl Shortcut {
    pub const fn new(mods: Modifiers, key: Key) -> Self {
        Self { mods, key }
    }

    pub const fn key(key: Key) -> Self {
        Self::new(Modifiers::NONE, key)
    }

    pub const fn ctrl(key: Key) -> Self {
        Self::new(Modifiers::COMMAND, key)
    }

    pub const fn ctrl_shift(key: Key) -> Self {
        Self::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), key)
    }

    /// Нажато в этом кадре (событие поглощается). Модификаторы — ровно такие, как в сочетании.
    pub fn pressed(&self, ctx: &Context) -> bool {
        ctx.input_mut(|i| {
            let pos = i
                .events
                .iter()
                .position(|e| matches!(e, egui::Event::Key { key, pressed: true, modifiers, .. } if *key == self.key && modifiers.matches_exact(self.mods)));
            pos.map(|p| i.events.remove(p)).is_some()
        })
    }

    /// Подпись для меню: `Ctrl+Shift+S`, `Esc`, `Ctrl+=`.
    pub fn label(&self) -> String {
        let mut s = String::new();
        if self.mods.command || self.mods.ctrl {
            s.push_str("Ctrl+");
        }
        if self.mods.alt {
            s.push_str("Alt+");
        }
        if self.mods.shift {
            s.push_str("Shift+");
        }
        s.push_str(key_name(self.key));
        s
    }
}

fn key_name(key: Key) -> &'static str {
    match key {
        Key::Escape => "Esc",
        Key::Delete => "Del",
        Key::Enter => "Enter",
        Key::Space => "Space",
        Key::Tab => "Tab",
        Key::Equals | Key::Plus => "=",
        Key::Minus => "−",
        Key::Semicolon => ";",
        Key::OpenBracket => "[",
        Key::CloseBracket => "]",
        other => other.name(),
    }
}

// ---- Файл ----
pub const NEW: Shortcut = Shortcut::ctrl(Key::N);
pub const OPEN: Shortcut = Shortcut::ctrl(Key::O);
pub const CLOSE_TAB: Shortcut = Shortcut::ctrl(Key::W);
pub const NEXT_TAB: Shortcut = Shortcut::ctrl(Key::Tab);
pub const PREV_TAB: Shortcut = Shortcut::ctrl_shift(Key::Tab);
pub const SAVE: Shortcut = Shortcut::ctrl(Key::S);
pub const SAVE_AS: Shortcut = Shortcut::ctrl_shift(Key::S);
/// Экспорт: в каждой программе свой (UKeyAnimate — PNG, UDrawThis — обновить .ukey).
pub const EXPORT: Shortcut = Shortcut::ctrl(Key::E);
/// Повторить последний экспорт с теми же настройками, без окна.
pub const EXPORT_AGAIN: Shortcut = Shortcut::ctrl_shift(Key::E);
pub const QUIT: Shortcut = Shortcut::ctrl(Key::Q);
/// Импорт картинок, PSD и SVG (`import`).
pub const IMPORT: Shortcut = Shortcut::ctrl(Key::I);

// ---- Правка ----
pub const UNDO: Shortcut = Shortcut::ctrl(Key::Z);
pub const REDO: Shortcut = Shortcut::ctrl_shift(Key::Z);
pub const REDO_ALT: Shortcut = Shortcut::ctrl(Key::Y);
/// Вырезать, копировать, вставить egui отдаёт событиями буфера обмена (`Event::Cut/Copy/Paste`),
/// эти значения — для подписей в меню.
pub const CUT: Shortcut = Shortcut::ctrl(Key::X);
pub const COPY: Shortcut = Shortcut::ctrl(Key::C);
pub const PASTE: Shortcut = Shortcut::ctrl(Key::V);
pub const DUPLICATE: Shortcut = Shortcut::ctrl(Key::D);
pub const DELETE: Shortcut = Shortcut::key(Key::Delete);
pub const SELECT_ALL: Shortcut = Shortcut::ctrl(Key::A);
/// Снять выделение — только Esc (решение 18.12.2026).
pub const DESELECT: Shortcut = Shortcut::key(Key::Escape);
pub const GROUP: Shortcut = Shortcut::ctrl(Key::G);
pub const UNGROUP: Shortcut = Shortcut::ctrl(Key::U);
/// Как в Illustrator — то же, что [`UNGROUP`].
pub const UNGROUP_ALT: Shortcut = Shortcut::ctrl_shift(Key::G);
/// Соединить контуры (UDrawThis).
pub const JOIN: Shortcut = Shortcut::ctrl(Key::J);
pub const BRING_FORWARD: Shortcut = Shortcut::ctrl(Key::CloseBracket);
pub const BRING_TO_FRONT: Shortcut = Shortcut::ctrl_shift(Key::CloseBracket);
pub const SEND_BACKWARD: Shortcut = Shortcut::ctrl(Key::OpenBracket);
pub const SEND_TO_BACK: Shortcut = Shortcut::ctrl_shift(Key::OpenBracket);

// ---- Вид: масштаб холста (не интерфейса — решение 18.12.2026) ----
pub const ZOOM_IN: Shortcut = Shortcut::ctrl(Key::Equals);
/// «+» на цифровом блоке или с Shift — то же, что [`ZOOM_IN`].
pub const ZOOM_IN_ALT: Shortcut = Shortcut::ctrl(Key::Plus);
pub const ZOOM_OUT: Shortcut = Shortcut::ctrl(Key::Minus);
pub const ZOOM_100: Shortcut = Shortcut::ctrl(Key::Num1);
pub const ZOOM_FIT: Shortcut = Shortcut::ctrl(Key::Num0);
pub const RULERS: Shortcut = Shortcut::ctrl(Key::R);
pub const GUIDES: Shortcut = Shortcut::ctrl(Key::Semicolon);
pub const SNAP: Shortcut = Shortcut::ctrl_shift(Key::Semicolon);

#[cfg(test)]
mod tests {
    use super::*;

    fn press(mods: Modifiers, key: Key) -> egui::RawInput {
        egui::RawInput { events: vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: mods }], ..Default::default() }
    }

    #[test]
    fn labels() {
        assert_eq!(SAVE_AS.label(), "Ctrl+Shift+S");
        assert_eq!(DESELECT.label(), "Esc");
        assert_eq!(ZOOM_OUT.label(), "Ctrl+−");
        assert_eq!(ZOOM_FIT.label(), "Ctrl+0");
        assert_eq!(SNAP.label(), "Ctrl+Shift+;");
    }

    #[test]
    fn modifiers_match_exactly() {
        let ctx = Context::default();
        let mut hits = (false, false);
        let mut out = ctx.run_ui(press(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::S), |ui| {
            hits = (SAVE.pressed(ui.ctx()), SAVE_AS.pressed(ui.ctx()));
        });
        out.textures_delta.clear();
        assert_eq!(hits, (false, true), "Ctrl+S не должен срабатывать на Ctrl+Shift+S");
        let mut out = ctx.run_ui(press(Modifiers::COMMAND, Key::S), |ui| {
            hits = (SAVE_AS.pressed(ui.ctx()), SAVE.pressed(ui.ctx()));
        });
        out.textures_delta.clear();
        assert_eq!(hits, (false, true));
        // так приходит Ctrl на Linux: и ctrl, и command
        let linux_ctrl = Modifiers { ctrl: true, command: true, ..Default::default() };
        let mut out = ctx.run_ui(press(linux_ctrl, Key::Num0), |ui| {
            hits = (ZOOM_FIT.pressed(ui.ctx()), false);
        });
        out.textures_delta.clear();
        assert!(hits.0, "Ctrl+0 с ctrl и command");
    }
}
