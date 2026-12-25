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

/// Выпадающий список шириной `width`: длинный выбор или место, где сегменты не помещаются.
/// `changed()` — когда выбран другой вариант.
pub fn select<T: PartialEq + Copy>(ui: &mut Ui, id: &str, value: &mut T, options: &[(T, &str)], width: f32) -> Response {
    let before = *value;
    let current = options.iter().find(|(v, _)| *v == before).map_or("", |(_, l)| *l);
    let mut resp = egui::ComboBox::from_id_salt(id)
        .width(width)
        .selected_text(current)
        .show_ui(ui, |ui| {
            for &(v, label) in options {
                ui.selectable_value(value, v, label);
            }
        })
        .response;
    if *value != before {
        resp.mark_changed();
    }
    resp
}

/// Сегменты: выбор одного из 2–5 вариантов. Возвращает ответ всей полосы, `changed()` —
/// когда выбран другой вариант. Недоступный вариант — `(value, label, false)` через [`segmented_with`].
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> Response {
    let opts: Vec<(T, &str, bool)> = options.iter().map(|&(v, l)| (v, l, true)).collect();
    segmented_with(ui, value, &opts)
}

/// Сегменты с недоступными вариантами.
pub fn segmented_with<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str, bool)]) -> Response {
    segments(ui, value, options, None)
}

/// Сегменты по сетке полей в строке `widgets::row`: от первой колонки до правого края поля
/// второй колонки — вровень с полями «Позиция X/Y» над ними.
pub fn segmented_grid<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> Response {
    let opts: Vec<(T, &str, bool)> = options.iter().map(|&(v, l)| (v, l, true)).collect();
    segments(ui, value, &opts, Some(crate::widgets::grid_span(ui)))
}

/// Сегменты во всю доступную ширину (каждому — по тексту, остаток поровну) — для выбора под подписью
/// («Относительно: Выделения | Холста»).
pub fn segmented_full<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> Response {
    let opts: Vec<(T, &str, bool)> = options.iter().map(|&(v, l)| (v, l, true)).collect();
    let w = ui.available_width();
    segments(ui, value, &opts, Some(w))
}

fn segments<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str, bool)], full: Option<f32>) -> Response {
    let p = theme::p();
    let pad = 2.0;
    let seg_h = theme::FIELD_H - pad * 2.0;
    let font = theme::body();
    let galleys: Vec<_> = options.iter().map(|(_, l, _)| ui.painter().layout_no_wrap((*l).to_owned(), font.clone(), p.text)).collect();
    let gaps = pad * 2.0 + 2.0 * (options.len().saturating_sub(1)) as f32;
    let widths: Vec<f32> = match full {
        // во всю ширину: каждому — по тексту, остаток поровну
        Some(w) => {
            let natural: Vec<f32> = galleys.iter().map(|g| g.size().x + 14.0).collect();
            let extra = ((w - gaps - natural.iter().sum::<f32>()) / options.len().max(1) as f32).max(0.0);
            let mut ws: Vec<f32> = natural.iter().map(|n| (n + extra).floor()).collect();
            // остаток от округления — последнему, чтобы полоса кончалась ровно у края
            let used: f32 = ws.iter().sum::<f32>() + gaps;
            if let Some(last) = ws.last_mut() {
                *last += (w - used).max(0.0);
            }
            ws
        }
        None => galleys.iter().map(|g| g.size().x + 24.0).collect(),
    };
    let total = widths.iter().sum::<f32>() + gaps;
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

/// Сегменты-значки (например, easing): как [`segmented`], но вместо подписей — значки 14 px
/// с подсказкой.
pub fn segmented_icons<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, egui::ImageSource<'static>, &str)]) -> Response {
    let p = theme::p();
    let (pad, seg) = (2.0, Vec2::new(30.0, theme::FIELD_H - 4.0));
    let total = Vec2::new(options.len() as f32 * (seg.x + 2.0) - 2.0 + pad * 2.0, seg.y + pad * 2.0);
    let (rect, mut resp) = ui.allocate_exact_size(total, Sense::hover());
    let painter = ui.painter_at(rect.expand(2.0));
    painter.rect_filled(rect, CornerRadius::same(theme::RADIUS + 2), p.button);
    for (i, (v, icon, hint)) in options.iter().enumerate() {
        let r = Rect::from_min_size(rect.min + Vec2::new(pad + i as f32 * (seg.x + 2.0), pad), seg);
        let enabled = ui.is_enabled();
        let hit = ui.interact(r, resp.id.with(i), if enabled { Sense::click() } else { Sense::hover() });
        let selected = *value == *v;
        if selected {
            let fill = if theme::is_light() { Color32::WHITE } else { Color32::from_rgb(99, 99, 102) };
            painter.rect_filled(r.translate(Vec2::new(0.0, 0.5)), CornerRadius::same(theme::RADIUS), Color32::from_black_alpha(45));
            painter.rect_filled(r, CornerRadius::same(theme::RADIUS), fill);
        } else if hit.hovered() && enabled {
            painter.rect_filled(r, CornerRadius::same(theme::RADIUS), p.button_hover);
        }
        let tint = if selected { p.text } else { p.text_weak };
        egui::Image::new(icon.clone()).tint(tint).paint_at(ui, Rect::from_center_size(r.center(), Vec2::splat(16.0)));
        if hit.on_hover_text(*hint).clicked() && !selected {
            *value = *v;
            resp.mark_changed();
        }
    }
    resp
}

/// Ряд значков без подложки ровно в одну колонку сетки полей (поворот на 90°, отражения):
/// ячейки поровну, не шире 26. Возвращает номер нажатого.
pub fn icon_row(ui: &mut Ui, items: &[(egui::ImageSource<'static>, &str)]) -> Option<usize> {
    let p = theme::p();
    let col = crate::widgets::field_w(ui);
    let cell = (col / items.len().max(1) as f32).min(26.0).floor();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(col, theme::FIELD_H), Sense::hover());
    let mut hit = None;
    for (i, (icon, hint)) in items.iter().enumerate() {
        let r = Rect::from_min_size(rect.min + Vec2::new(i as f32 * cell, (rect.height() - cell) / 2.0), Vec2::splat(cell));
        let resp = ui.interact(r, ui.scope_id().with(("icon-row", i)), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(theme::RADIUS), p.button_hover);
        }
        egui::Image::new(icon.clone()).tint(p.text).paint_at(ui, Rect::from_center_size(r.center(), Vec2::splat(16.0)));
        if resp.on_hover_text(*hint).clicked() {
            hit = Some(i);
        }
    }
    hit
}

/// Ряд кнопок-значков на подложке во всю оставшуюся ширину строки, ячейки поровну
/// (выравнивание): правый край — там же, где у полей и сегментов. Возвращает номер нажатой.
pub fn icon_cells(ui: &mut Ui, items: &[(egui::ImageSource<'static>, bool, &str)]) -> Option<usize> {
    let p = theme::p();
    let gap = ui.spacing().item_spacing.x;
    let total = ui.available_width();
    let n = items.len().max(1) as f32;
    let cell = ((total - gap * (n - 1.0)) / n).floor();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total, theme::FIELD_H), Sense::hover());
    // несколько рядов в одном Ui: id от id_salt строки, иначе egui ругается на повтор
    let base = ui.scope_id().with(("icon-cells", rect.min.y as i32));
    let mut hit = None;
    for (i, (src, enabled, hint)) in items.iter().enumerate() {
        let mut r = Rect::from_min_size(rect.min + Vec2::new(i as f32 * (cell + gap), 0.0), Vec2::new(cell, theme::FIELD_H));
        if i + 1 == items.len() {
            r.max.x = rect.max.x;
        }
        let resp = ui.interact(r, base.with(i), if *enabled { Sense::click() } else { Sense::hover() });
        let fill = if *enabled && resp.hovered() { p.button_hover } else { p.button };
        ui.painter().rect_filled(r, CornerRadius::same(theme::RADIUS), fill);
        let tint = if *enabled { p.text } else { p.text_weak.gamma_multiply(0.5) };
        egui::Image::new(src.clone()).tint(tint).paint_at(ui, Rect::from_center_size(r.center(), Vec2::splat(16.0)));
        let resp = resp.on_hover_text(*hint);
        if *enabled && resp.clicked() {
            hit = Some(i);
        }
    }
    hit
}

/// Вложенные строки — настройки, что относятся к строке над ними (параметры включённого
/// эффекта), как вложенный список в инспекторах macOS: та же карточка и те же колонки
/// полей, подписи сдвинуты вправо на [`crate::widgets::NEST`], линии между строками
/// начинаются от этого сдвига.
pub fn sub_card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let ctx = ui.ctx().clone();
    let was = crate::widgets::set_nest(&ctx, crate::widgets::NEST);
    let r = add(ui);
    crate::widgets::set_nest(&ctx, was);
    r
}

/// Поле карточки слева — по нему же стоит её заголовок над ней.
const CARD_PAD_L: f32 = 14.0;

/// Карточка раздела «Свойств»: фон `card`, скругление 10, тонкое кольцо `separator`,
/// внутри — заголовок с шевроном и содержимое. `tools` — кнопки справа в заголовке.
pub fn card<R>(ui: &mut Ui, id: &str, title: &str, tools: impl FnOnce(&mut Ui), add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    if flat(ui.ctx()) {
        return Some(flat_card(ui, title, tools, add));
    }
    // заголовок — над карточкой, вровень с подписями строк; в карточке — строки с линиями
    let p = theme::p();
    let open = crate::widgets::card_title(ui, id, title, tools, CARD_PAD_L);
    if !open {
        ui.add_space(4.0);
        return None;
    }
    // своя область: строка шире карточки обрежется в ней, а не растянет панель и не утащит
    // за край карточки ниже
    let mut area = ui.new_child(egui::UiBuilder::new().max_rect(ui.available_rect_before_wrap()));
    let right = area.max_rect().right();
    let r = egui::Frame::new()
        .fill(p.card)
        .corner_radius(CornerRadius::same(theme::WINDOW_RADIUS))
        .stroke(Stroke::new(1.0, p.separator))
        .inner_margin(egui::Margin { left: CARD_PAD_L as i8, right: 12, top: 2, bottom: 2 })
        .show(&mut area, |ui| {
            ui.set_width(ui.available_width());
            // поля — по ширине карточки, а не панели
            crate::widgets::fit_fields(ui);
            let was = crate::widgets::begin_card_rows(ui.ctx());
            let r = add(ui);
            crate::widgets::end_card_rows(ui.ctx(), was);
            r
        });
    let mut used = r.response.rect;
    used.max.x = used.max.x.min(right);
    ui.advance_cursor_after_rect(used);
    ui.add_space(14.0);
    Some(r.inner)
}

/// Карточка, которая раскрыта, только когда её свойство есть у выделенного: `scope` — что
/// выделено, `applied` — применено ли. Новое выделение раскрывает или сворачивает её заново,
/// применение раскрывает; щелчок по заголовку действует до следующего выделения.
pub fn card_when<R>(
    ui: &mut Ui,
    id: &str,
    title: &str,
    (scope, applied): (impl std::hash::Hash + std::fmt::Debug, bool),
    tools: impl FnOnce(&mut Ui),
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let key = ui.make_persistent_id(id);
    let now = (egui::Id::unique(scope), applied);
    let was = ui.data_mut(|d| {
        let slot = d.get_temp_mut_or_insert_with(key.with("scope"), || None::<(egui::Id, bool)>);
        slot.replace(now)
    });
    if let Some(open) = auto_open(was, now) {
        let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), key, open);
        state.set_open(open);
        state.store(ui.ctx());
    }
    card(ui, id, title, tools, add)
}

/// Что сделать с карточкой [`card_when`]; `None` — оставить как есть. Свойство убрали —
/// карточка не захлопывается под рукой.
fn auto_open(was: Option<(egui::Id, bool)>, now: (egui::Id, bool)) -> Option<bool> {
    match was {
        Some((scope, _)) if scope != now.0 => Some(now.1),
        Some((_, false)) if now.1 => Some(true),
        Some(_) => None,
        None => Some(now.1),
    }
}

fn flat_id() -> egui::Id {
    egui::Id::unique("uare-flat-cards")
}

fn flat(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp(flat_id())).unwrap_or(false)
}

/// Карточки внутри `add` рисуются «плоско»: без рамки и шеврона, заголовок — названием окна,
/// кнопки заголовка справа. Так раздел «Свойств» показывается во всплывающей панели.
pub fn flat_cards<R>(ctx: &egui::Context, add: impl FnOnce() -> R) -> R {
    let was = flat(ctx);
    ctx.data_mut(|d| d.insert_temp(flat_id(), true));
    let r = add();
    ctx.data_mut(|d| d.insert_temp(flat_id(), was));
    r
}

fn flat_card<R>(ui: &mut Ui, title: &str, tools: impl FnOnce(&mut Ui), add: impl FnOnce(&mut Ui) -> R) -> R {
    let (h, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), crate::float::HEADER_H), Sense::hover());
    let mut right = ui.new_child(egui::UiBuilder::new().max_rect(h).layout(egui::Layout::right_to_left(egui::Align::Center)));
    tools(&mut right);
    let text_rect = Rect::from_min_max(h.min + Vec2::new(2.0, 0.0), egui::pos2(right.min_rect().left().min(h.right()) - 6.0, h.bottom()));
    let resp = ui.interact(text_rect, ui.scope_id().with(title), Sense::hover());
    crate::widgets::truncated(ui, &resp, text_rect, title, theme::title(), theme::p().text);
    crate::widgets::fit_fields(ui);
    add(ui)
}

/// Кнопка-подсказка «?»: по наведению показывает `text`. Ставится в угол заголовка панели
/// или раздела вместо строки пояснения.
pub fn help(ui: &mut Ui, text: &str) -> Response {
    // курсор обычный: под ним только подсвечивается значок (подложка, как у кнопки-иконки)
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
    let p = theme::p();
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(theme::RADIUS), p.button_hover);
    }
    let tint = if resp.hovered() { p.text } else { p.text_weak };
    egui::Image::new(icons::HELP).tint(tint).paint_at(ui, Rect::from_center_size(rect.center(), Vec2::splat(15.0)));
    resp.on_hover_ui(|ui| {
        ui.set_max_width(260.0);
        ui.label(text);
    })
}

/// Ползунок: заливка до ручки цвета акцента (а не `selection`), ручка ~13 px вместо 21.
/// Тонкая дорожка и круглая форма ручки заданы темой для всех ползунков. Действует внутри
/// текущего `ui` (вызывайте в `ui.scope` или в строке свойства).
///
/// Ручку egui рисует радиусом «2/5 высоты ползунка + expansion». Высоту трогать нельзя — по ней
/// выравнивается поле значения рядом, поэтому ручку уменьшает отрицательный `expansion`, а
/// кнопки и поля в той же строке, которые тоже рисуются с `expansion`, получают столько же
/// внутреннего отступа сверху: их видимый размер не меняется.
pub fn slider_style(ui: &mut Ui) {
    const SHRINK: f32 = 4.0;
    let s = ui.style_mut();
    s.visuals.selection.bg_fill = theme::p().accent;
    s.spacing.button_padding += Vec2::splat(SHRINK);
    let w = &mut s.visuals.widgets;
    for wv in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
        wv.expansion = -SHRINK;
    }
}

/// Тонкое кольцо фокуса вокруг поля: 2 px цвета акцента.
pub fn focus_ring(ui: &Ui, resp: &Response) {
    if resp.has_focus() {
        ui.painter().rect_stroke(resp.rect.expand(1.0), CornerRadius::same(theme::RADIUS + 1), Stroke::new(2.0, theme::p().accent), StrokeKind::Outside);
    }
}

/// Строка «подпись … тумблер справа» во всю ширину — для списков опций (типы привязки).
pub fn switch_row(ui: &mut Ui, label: &str, on: &mut bool) -> Response {
    // тумблер — у начала колонки полей, а длинная подпись отодвигает его вплотную к себе:
    // не отрывается от текста на широкой панели
    let h = crate::widgets::row_start(ui);
    // id тумблера — по подписи: строки, что появляются выше, не сдвигают его анимацию
    ui.push_id(("switch-row", label), |ui| {
        ui.horizontal(|ui| {
            ui.set_min_height(h);
            let color = crate::widgets::label_color(ui);
            let gap = ui.spacing().item_spacing.x;
            let text_w = ui.painter().layout_no_wrap(label.to_owned(), theme::body(), color).size().x;
            let room = ui.available_width() - SWITCH.x - gap;
            let w = text_w.min(room).max(theme::LABEL_W);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w.min(room), h), Sense::hover());
            crate::widgets::truncated(ui, &resp, rect, label, theme::body(), color);
            if text_w > theme::LABEL_W {
                ui.add_space(6.0);
            }
            switch(ui, on)
        })
        .inner
    })
    .inner
}

/// Образец цвета с выбором цвета (sRGB без премультипликации) — фон холста в «Настройках
/// проекта» обеих программ. Ширина — рамка поля первой колонки сетки, высота `FIELD_H`.
pub fn color_swatch(ui: &mut Ui, rgba: &mut [u8; 4], enabled: bool) -> Response {
    // общее окно цвета (`color::edit`), а не встроенный выбор egui
    let mut c = crate::color::from_rgba8(*rgba);
    let r = crate::color::edit(ui, &mut c, false, enabled);
    if r.changed() {
        *rgba = crate::color::to_rgba8(c);
    }
    r
}

#[cfg(test)]
mod card_tests {
    use super::*;

    #[test]
    fn card_follows_selection_and_application() {
        let (a, b) = (egui::Id::new("a"), egui::Id::new("b"));
        assert_eq!(auto_open(None, (a, false)), Some(false));
        assert_eq!(auto_open(Some((a, false)), (a, false)), None, "раскрытая вручную остаётся");
        assert_eq!(auto_open(Some((a, false)), (a, true)), Some(true));
        assert_eq!(auto_open(Some((a, true)), (a, false)), None);
        assert_eq!(auto_open(Some((a, true)), (b, false)), Some(false));
        assert_eq!(auto_open(Some((a, false)), (b, true)), Some(true));
    }
}
