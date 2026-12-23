//! Строка состояния: слева короткое сообщение, которое само гаснет, справа координаты
//! курсора и масштаб холста — кнопкой со списком.

use egui::{RichText, Ui};

use crate::i18n::t;
use crate::menu::{self, Mark};
use crate::shortcuts as sc;
use crate::theme;

/// Сообщение в строке состояния.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    pub text: String,
    pub is_error: bool,
    /// Когда гаснет; `None` — ещё не показано.
    until: Option<f64>,
}

impl Status {
    #[must_use]
    pub fn info(text: impl Into<String>) -> Self {
        Self { text: text.into(), is_error: false, until: None }
    }

    #[must_use]
    pub fn error(text: impl Into<String>) -> Self {
        Self { text: text.into(), is_error: true, until: None }
    }

    /// Гасит показанное: обычное — через 6 с, ошибку — через 15, её дольше читать.
    fn expire(&mut self, ctx: &egui::Context) {
        if self.text.is_empty() {
            return;
        }
        let now = ctx.input(|i| i.time);
        let until = *self.until.get_or_insert(now + if self.is_error { 15.0 } else { 6.0 });
        if now >= until {
            *self = Self::default();
        } else {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(until - now));
        }
    }
}

/// Холст под строкой состояния; его нет на стартовом экране.
#[derive(Clone, Copy, Debug)]
pub struct CanvasInfo {
    /// Координаты курсора над холстом.
    pub cursor: Option<[f64; 2]>,
    /// Масштаб: 1 — 100 %.
    pub zoom: f64,
}

/// Масштаб, выбранный в списке.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Zoom {
    Fit,
    To(f64),
}

/// Масштабы списка в процентах.
const LEVELS: [u32; 8] = [25, 50, 75, 100, 200, 400, 800, 1600];

/// Рисует строку. `text` — перевод сообщения; `busy` — крутить индикатор фоновой работы.
pub fn bar(ui: &mut Ui, status: &mut Status, text: impl FnOnce(&str) -> String, busy: bool, canvas: Option<CanvasInfo>) -> Option<Zoom> {
    status.expire(ui.ctx());
    let p = theme::p();
    let mut picked = None;
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        // пустая строка той же высоты, что с кнопкой масштаба
        ui.set_min_height(HEIGHT);
        if let Some(canvas) = canvas {
            picked = zoom_button(ui, canvas.zoom);
            if let Some([x, y]) = canvas.cursor {
                ui.label(RichText::new(format!("X {x:.0}  Y {y:.0}")).color(p.text_weak).monospace());
            }
        }
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            if busy {
                ui.spinner();
            }
            if !status.text.is_empty() {
                let color = if status.is_error { ui.visuals().error_fg_color } else { p.text_weak };
                ui.add(egui::Label::new(RichText::new(text(&status.text)).color(color)).truncate());
            }
        });
    });
    picked
}

const HEIGHT: f32 = 22.0;

/// Кнопка «68 %» с шевроном: список масштабов открывается над строкой.
fn zoom_button(ui: &mut Ui, zoom: f64) -> Option<Zoom> {
    let p = theme::p();
    let mut picked = None;
    // ширина постоянная: координаты слева не прыгают при зуме
    let (rect, response) = ui.allocate_exact_size(egui::vec2(72.0, HEIGHT), egui::Sense::click());
    let popup = egui::Popup::menu(&response).align(egui::RectAlign::TOP_END).gap(6.0);
    if response.hovered() || popup.is_open() {
        ui.painter().rect_filled(rect, theme::RADIUS, p.button_hover);
    }
    let text = format!("{:.0} %", zoom * 100.0);
    ui.painter().text(egui::pos2(rect.right() - 24.0, rect.center().y), egui::Align2::RIGHT_CENTER, text, theme::body(), p.text_weak);
    let chevron = egui::Rect::from_center_size(egui::pos2(rect.right() - 13.0, rect.center().y), egui::Vec2::splat(12.0));
    egui::Image::new(crate::icons::CHEVRON_UP).tint(p.text_weak).paint_at(ui, chevron);
    popup.show(|ui| {
        ui.set_min_width(190.0);
        if menu::row(ui, true, Mark::Space, t("Вписать холст", "Fit canvas"), &sc::ZOOM_FIT.label()).clicked() {
            picked = Some(Zoom::Fit);
        }
        ui.separator();
        for level in LEVELS {
            let value = f64::from(level) / 100.0;
            let shortcut = if level == 100 { sc::ZOOM_100.label() } else { String::new() };
            let current = if (zoom - value).abs() < 0.005 { Mark::Radio(true) } else { Mark::Space };
            if menu::row(ui, true, current, &format!("{level} %"), &shortcut).clicked() {
                picked = Some(Zoom::To(value));
            }
        }
    });
    response.on_hover_text(t("Масштаб холста", "Canvas zoom"));
    picked
}
