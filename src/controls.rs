//! Элементы управления в духе macOS: тумблер вместо галочки, сегменты вместо радиокнопок,
//! карточка раздела «Свойств», подсказка «?» и стиль ползунка.

use egui::{Color32, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, Widget, WidgetInfo, WidgetText};

use crate::{icons, theme};

/// Размер дорожки тумблера и диаметр ручки.
const SWITCH: Vec2 = Vec2::new(32.0, 18.0);
const KNOB: f32 = 14.0;

/// Тумблер с подписью справа — замена `egui::Checkbox` с тем же поведением:
/// `ui.add(Switch::new(&mut on, "по холсту"))`, `changed()` при переключении.
pub struct Switch<'a> {
    on: &'a mut bool,
    text: WidgetText,
}

impl<'a> Switch<'a> {
    pub fn new(on: &'a mut bool, text: impl Into<WidgetText>) -> Self {
        Self { on, text: text.into() }
    }
}

impl Widget for Switch<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Switch { on, text } = self;
        let gap = 8.0;
        let galley = (!text.is_empty()).then(|| text.into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Body));
        let text_w = galley.as_ref().map_or(0.0, |g| g.size().x + gap);
        let size = Vec2::new(SWITCH.x + text_w, ui.spacing().interact_size.y.max(SWITCH.y));
        let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
        if resp.clicked() {
            *on = !*on;
            resp.mark_changed();
        }
        let label = galley.as_ref().map_or_else(String::new, |g| g.text().to_owned());
        resp.widget_info(|| WidgetInfo::selected(egui::Role::Switch, ui.is_enabled(), *on, &label));

        if ui.is_rect_visible(rect) {
            let track = Rect::from_min_size(egui::pos2(rect.left(), rect.center().y - SWITCH.y / 2.0), SWITCH);
            paint_switch(ui, track, *on, resp.id, resp.hovered());
            if let Some(g) = galley {
                let color = if ui.is_enabled() { theme::p().text } else { theme::p().text_weak };
                ui.painter().galley(egui::pos2(track.right() + gap, rect.center().y - g.size().y / 2.0), g, color);
            }
        }
        resp
    }
}

/// Только тумблер, без подписи, — для строк «подпись … тумблер справа».
pub fn switch(ui: &mut Ui, on: &mut bool) -> Response {
    ui.add(Switch::new(on, ""))
}

fn paint_switch(ui: &Ui, track: Rect, on: bool, id: egui::Id, hovered: bool) {
    let p = theme::p();
    let t = ui.ctx().animate_bool_with_time(id, on, 0.12);
    let off = if theme::is_light() { Color32::from_rgb(214, 214, 219) } else { p.button_hover };
    let mut fill = lerp_color(off, p.accent, t);
    if hovered && ui.is_enabled() {
        fill = fill.gamma_multiply(if theme::is_light() { 0.92 } else { 1.12 });
    }
    let alpha = if ui.is_enabled() { 1.0 } else { 0.45 };
    let painter = ui.painter();
    painter.rect_filled(track, CornerRadius::same((SWITCH.y / 2.0) as u8), fill.gamma_multiply(alpha));
    let x = egui::lerp((track.left() + 2.0 + KNOB / 2.0)..=(track.right() - 2.0 - KNOB / 2.0), t);
    let c = egui::pos2(x, track.center().y);
    painter.circle_filled(c + Vec2::new(0.0, 0.6), KNOB / 2.0 + 0.4, Color32::from_black_alpha((60.0 * alpha) as u8));
    painter.circle_filled(c, KNOB / 2.0, Color32::WHITE.gamma_multiply(alpha));
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// Сегменты: выбор одного из 2–5 вариантов. Возвращает ответ всей полосы, `changed()` —
/// когда выбран другой вариант. Недоступный вариант — `(value, label, false)` через [`segmented_with`].
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> Response {
    let opts: Vec<(T, &str, bool)> = options.iter().map(|&(v, l)| (v, l, true)).collect();
    segmented_with(ui, value, &opts)
}

/// Сегменты с недоступными вариантами.
pub fn segmented_with<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str, bool)]) -> Response {
    let p = theme::p();
    let pad = 2.0;
    let seg_h = 24.0;
    let font = theme::body();
    let galleys: Vec<_> = options.iter().map(|(_, l, _)| ui.painter().layout_no_wrap((*l).to_owned(), font.clone(), p.text)).collect();
    let widths: Vec<f32> = galleys.iter().map(|g| g.size().x + 24.0).collect();
    let total = widths.iter().sum::<f32>() + pad * 2.0 + 2.0 * (options.len().saturating_sub(1)) as f32;
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(total, seg_h + pad * 2.0), Sense::hover());
    let painter = ui.painter_at(rect.expand(2.0));
    painter.rect_filled(rect, CornerRadius::same(theme::RADIUS + 2), p.button);
    let mut x = rect.left() + pad;
    for (i, ((v, _, enabled), galley)) in options.iter().zip(galleys).enumerate() {
        let seg = Rect::from_min_size(egui::pos2(x, rect.top() + pad), Vec2::new(widths[i], seg_h));
        x += widths[i] + 2.0;
        let id = resp.id.with(i);
        let enabled = *enabled && ui.is_enabled();
        let r = ui.interact(seg, id, if enabled { Sense::click() } else { Sense::hover() });
        let selected = *value == *v;
        if selected {
            let fill = if theme::is_light() { Color32::WHITE } else { Color32::from_rgb(99, 99, 102) };
            painter.rect_filled(seg.translate(Vec2::new(0.0, 0.5)), CornerRadius::same(theme::RADIUS), Color32::from_black_alpha(45));
            painter.rect_filled(seg, CornerRadius::same(theme::RADIUS), fill);
        } else if r.hovered() && enabled {
            painter.rect_filled(seg, CornerRadius::same(theme::RADIUS), p.button_hover);
        }
        let color = if !enabled {
            p.text_weak.gamma_multiply(0.6)
        } else if selected {
            p.text
        } else {
            p.text_weak
        };
        painter.galley(seg.center() - galley.size() / 2.0, galley, color);
        if r.clicked() && !selected {
            *value = *v;
            resp.mark_changed();
        }
        if r.hovered() && enabled {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    resp
}

/// Карточка раздела «Свойств»: фон `card`, скругление 10, тонкое кольцо `separator`,
/// внутри — заголовок с шевроном и содержимое. `tools` — кнопки справа в заголовке.
pub fn card<R>(ui: &mut Ui, id: &str, title: &str, tools: impl FnOnce(&mut Ui), add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let p = theme::p();
    let r = egui::Frame::new()
        .fill(p.card)
        .corner_radius(CornerRadius::same(theme::WINDOW_RADIUS))
        .stroke(Stroke::new(1.0, p.separator))
        .inner_margin(egui::Margin { left: 10, right: 8, top: 2, bottom: 6 })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // поля — по ширине карточки, а не панели
            crate::widgets::fit_fields(ui);
            crate::widgets::section_header(ui, id, title, tools, add)
        });
    ui.add_space(8.0);
    r.inner
}

/// Кнопка-подсказка «?»: по наведению показывает `text`. Ставится в угол заголовка панели
/// или раздела вместо строки пояснения.
pub fn help(ui: &mut Ui, text: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
    let tint = if resp.hovered() { theme::p().text } else { theme::p().text_weak };
    egui::Image::new(icons::HELP).tint(tint).paint_at(ui, Rect::from_center_size(rect.center(), Vec2::splat(15.0)));
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Help);
    }
    resp.on_hover_ui(|ui| {
        ui.set_max_width(260.0);
        ui.label(text);
    })
}

/// Ползунок: заливка до ручки цвета акцента (а не `selection`). Тонкая дорожка и круглая
/// ручка заданы темой для всех ползунков. Действует внутри текущего `ui` (вызывайте в `ui.scope`).
pub fn slider_style(ui: &mut Ui) {
    ui.style_mut().visuals.selection.bg_fill = theme::p().accent;
}

/// Тонкое кольцо фокуса вокруг поля: 2 px цвета акцента.
pub fn focus_ring(ui: &Ui, resp: &Response) {
    if resp.has_focus() {
        ui.painter().rect_stroke(resp.rect.expand(1.0), CornerRadius::same(theme::RADIUS + 1), Stroke::new(2.0, theme::p().accent), StrokeKind::Outside);
    }
}

/// Строка «подпись … тумблер справа» во всю ширину — для списков опций (типы привязки).
pub fn switch_row(ui: &mut Ui, label: &str, on: &mut bool) -> Response {
    ui.horizontal(|ui| {
        ui.set_min_height(28.0);
        ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| switch(ui, on)).inner
    })
    .inner
}
