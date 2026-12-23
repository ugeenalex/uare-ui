//! Пункты выпадающих меню: название слева, сочетание клавиш справа (`text_weak`),
//! место под галочку или переключатель, ширина [`MENU_W`] (задаётся меню через `set_min_width`).

use egui::{Response, Sense, Stroke, Ui};

use crate::shortcuts::Shortcut;
use crate::theme;

/// Ширина выпадающих меню: слева название, справа сочетание клавиш.
pub const MENU_W: f32 = 280.0;
const MENU_ROW_H: f32 = 28.0;
const MENU_GUTTER: f32 = 24.0;
/// Наименьший просвет между названием и сочетанием клавиш.
const HINT_GAP: f32 = 28.0;
/// Уже подменю не бывает, даже если пункты короткие.
const SUBMENU_MIN_W: f32 = 200.0;

/// Отметка слева от пункта меню. `Space` — пустое место под отметку, чтобы текст стоял в одну линию с галочками.
#[derive(Clone, Copy, PartialEq)]
pub enum Mark {
    None,
    Space,
    Check(bool),
    Radio(bool),
}

/// Пункт меню. По клику меню закрывается.
pub fn item(ui: &mut Ui, label: &str, shortcut: &str) -> Response {
    row(ui, true, Mark::None, label, shortcut)
}

/// Пункт меню, который может быть недоступен.
pub fn item_if(ui: &mut Ui, enabled: bool, label: &str, shortcut: &str) -> Response {
    row(ui, enabled, Mark::None, label, shortcut)
}

/// Пункт-переключатель с галочкой.
pub fn check(ui: &mut Ui, value: &mut bool, label: &str, shortcut: &str) -> Response {
    let mut r = row(ui, true, Mark::Check(*value), label, shortcut);
    if r.clicked() {
        *value = !*value;
        r.mark_changed();
    }
    r
}

/// Ширина самого длинного пункта этого меню. Пункты выше длинного ещё не знают о нём, поэтому
/// берётся и ширина с прошлого кадра (первый кадр меню egui проводит невидимым, ради размеров).
fn widest(ui: &Ui, needed: f32) -> f32 {
    #[derive(Clone, Copy, Default)]
    struct Widest {
        pass: u64,
        now: f32,
        before: f32,
    }
    let id = egui::Id::unique("uare-menu-width").with(ui.layer_id());
    let pass = ui.ctx().cumulative_pass_nr();
    ui.ctx().data_mut(|d| {
        let w = d.get_temp_mut_or_default::<Widest>(id);
        if w.pass != pass {
            *w = Widest { pass, now: 0.0, before: w.now };
        }
        w.now = w.now.max(needed.ceil());
        w.now.max(w.before)
    })
}

/// Пункт меню: название слева, сочетание клавиш (или пояснение) справа цветом `text_weak`.
pub fn row(ui: &mut Ui, enabled: bool, mark: Mark, label: &str, shortcut: &str) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let pad = ui.spacing().button_padding.x;
    let gutter = if mark == Mark::None { 0.0 } else { MENU_GUTTER };
    let font = egui::TextStyle::Button.resolve(ui.style());
    let text_w = |text: &str| ui.painter().layout_no_wrap(text.to_owned(), font.clone(), egui::Color32::WHITE).size().x;
    let hint_w = if shortcut.is_empty() { 0.0 } else { HINT_GAP + text_w(shortcut) };
    // ширина — заданная меню через `set_min_width` (MENU_W) или по самому длинному пункту
    let width = ui.min_rect().width().max(widest(ui, pad * 2.0 + gutter + text_w(label) + hint_w));
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, MENU_ROW_H), sense);
    if ui.is_rect_visible(rect) {
        let p = theme::p();
        let painter = ui.painter();
        let w = &ui.visuals().widgets.hovered;
        if enabled && resp.hovered() {
            painter.rect_filled(rect, w.corner_radius, w.weak_bg_fill);
        }
        let (text, weak) = if enabled { (p.text, p.text_weak) } else { (p.text_weak.gamma_multiply(0.6), p.text_weak.gamma_multiply(0.6)) };
        let mid = rect.center().y;
        let mark_c = egui::pos2(rect.left() + pad + 7.0, mid);
        match mark {
            Mark::Check(on) => {
                let b = egui::Rect::from_center_size(mark_c, egui::vec2(14.0, 14.0));
                painter.rect_stroke(b, 3.0, Stroke::new(1.0, p.button_stroke), egui::StrokeKind::Inside);
                if on {
                    painter.rect_filled(b, 3.0, p.accent);
                    let pts = [egui::pos2(b.left() + 3.0, mid), egui::pos2(b.left() + 6.0, mid + 3.0), egui::pos2(b.right() - 3.0, mid - 3.5)];
                    painter.add(egui::Shape::line(pts.to_vec(), Stroke::new(1.8, egui::Color32::WHITE)));
                }
            }
            Mark::Radio(on) => {
                painter.circle_stroke(mark_c, 6.5, Stroke::new(1.0, p.button_stroke));
                if on {
                    painter.circle_filled(mark_c, 3.5, p.accent);
                }
            }
            Mark::None | Mark::Space => {}
        }
        let x = rect.left() + pad + gutter;
        painter.text(egui::pos2(x, mid), egui::Align2::LEFT_CENTER, label, font.clone(), text);
        if !shortcut.is_empty() {
            painter.text(egui::pos2(rect.right() - pad, mid), egui::Align2::RIGHT_CENTER, shortcut, font, weak);
        }
    }
    if resp.clicked() {
        ui.close();
    }
    resp
}

/// Строка с подменю — той же высоты, что пункты.
pub fn submenu<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<Option<R>> {
    let height = std::mem::replace(&mut ui.spacing_mut().interact_size.y, MENU_ROW_H);
    let out = ui.menu_button(label, |ui| {
        ui.spacing_mut().interact_size.y = height;
        ui.set_min_width(SUBMENU_MIN_W);
        add(ui)
    });
    ui.spacing_mut().interact_size.y = height;
    out
}

/// Пункт с сочетанием из общей таблицы: подпись справа берётся из самого сочетания.
pub fn action(ui: &mut Ui, enabled: bool, label: &str, shortcut: &Shortcut) -> Response {
    row(ui, enabled, Mark::None, label, &shortcut.label())
}

/// Переключатель с сочетанием из общей таблицы.
pub fn check_action(ui: &mut Ui, value: &mut bool, label: &str, shortcut: &Shortcut) -> Response {
    check(ui, value, label, &shortcut.label())
}
