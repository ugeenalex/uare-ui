//! Общие элементы панелей: секции, строки свойств, числовые поля.

use egui::{Response, RichText, Sense, Stroke, Ui};

use crate::icons;
use crate::theme;

/// Сворачиваемая секция: шеврон и полужирная подпись приглушённым цветом.
pub fn section<R>(ui: &mut Ui, id: &str, title: &str, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    section_tools(ui, id, title, |_| {}, add)
}

/// Секция с кнопками в заголовке (справа).
pub fn section_tools<R>(ui: &mut Ui, id: &str, title: &str, tools: impl FnOnce(&mut Ui), add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let r = section_header(ui, id, title, tools, add);
    if r.is_some() {
        ui.add_space(8.0);
    }
    r
}

/// Заголовок секции и содержимое под ним, без отступа после; основа [`section_tools`] и
/// [`crate::controls::card`].
pub fn section_header<R>(ui: &mut Ui, id: &str, title: &str, tools: impl FnOnce(&mut Ui), add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let id = ui.make_persistent_id(id);
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true);
    let open = state.is_open();

    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), Sense::click());
    if resp.clicked() {
        state.toggle(ui);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    // кнопки справа — добавляются после заголовка и перехватывают свои клики
    let mut tools_ui = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::right_to_left(egui::Align::Center)));
    tools(&mut tools_ui);
    let tools_left = if tools_ui.min_rect().width() > 1.0 { tools_ui.min_rect().left() - 8.0 } else { rect.right() - 4.0 };

    let src = if open { icons::CHEVRON_DOWN } else { icons::CHEVRON_RIGHT };
    let icon_rect = egui::Rect::from_center_size(rect.left_center() + egui::vec2(8.0, 0.0), egui::vec2(12.0, 12.0));
    egui::Image::new(src).tint(theme::p().text_weak).paint_at(ui, icon_rect);
    let text_rect = egui::Rect::from_min_max(rect.min + egui::vec2(20.0, 0.0), egui::pos2(tools_left, rect.bottom()));
    truncated(ui, &resp, text_rect, title, theme::section_title(), theme::p().text_weak);
    state.store(ui.ctx());

    if open {
        let r = ui.scope(|ui| {
            ui.add_space(2.0);
            add(ui)
        });
        Some(r.inner)
    } else {
        None
    }
}

fn card_rows_id() -> egui::Id {
    egui::Id::unique("uare-card-rows")
}

/// Строки внутри карточки разделяются линиями: карточка включает счёт строк на время
/// содержимого, возвращает прежнее состояние для [`end_card_rows`].
pub(crate) fn begin_card_rows(ctx: &egui::Context) -> Option<u32> {
    ctx.data_mut(|d| {
        let was = d.get_temp::<Option<u32>>(card_rows_id()).flatten();
        d.insert_temp(card_rows_id(), Some(0u32));
        was
    })
}

/// Сдвиг подписей вложенных строк ([`crate::controls::sub_card`]).
pub const NEST: f32 = 18.0;

fn nest_id() -> egui::Id {
    egui::Id::unique("uare-row-nest")
}

/// Ставит сдвиг вложенных строк, возвращает прежний.
pub(crate) fn set_nest(ctx: &egui::Context, nest: f32) -> f32 {
    ctx.data_mut(|d| {
        let was = d.get_temp::<f32>(nest_id()).unwrap_or(0.0);
        d.insert_temp(nest_id(), nest);
        was
    })
}

/// Сдвиг подписи текущей строки.
#[must_use]
pub fn nest(ui: &Ui) -> f32 {
    ui.ctx().data(|d| d.get_temp::<f32>(nest_id())).unwrap_or(0.0)
}

pub(crate) fn end_card_rows(ctx: &egui::Context, was: Option<u32>) {
    ctx.data_mut(|d| d.insert_temp(card_rows_id(), was));
}

/// Начало строки свойства: в карточке между строками — линия `separator` во всю ширину
/// содержимого, по середине промежутка. Возвращает высоту строки.
pub fn row_start(ui: &mut Ui) -> f32 {
    let n = ui.ctx().data(|d| d.get_temp::<Option<u32>>(card_rows_id()).flatten());
    let Some(n) = n else { return theme::ROW_H };
    if n > 0 {
        let y = ui.cursor().top() - ui.spacing().item_spacing.y / 2.0 - 0.5;
        let x1 = ui.cursor().left() + ui.available_width();
        let x0 = ui.cursor().left() + nest(ui);
        ui.painter().hline(x0..=x1, y, Stroke::new(1.0, theme::p().separator));
    }
    ui.ctx().data_mut(|d| d.insert_temp(card_rows_id(), Some(n + 1)));
    theme::CARD_ROW_H
}

/// Заголовок карточки над ней: шеврон в поле слева, название (`section_title`, `text_weak`)
/// с отступом `inset` — вровень с подписями строк, кнопки справа. Щелчок сворачивает.
/// Возвращает, открыта ли карточка.
pub(crate) fn card_title(ui: &mut Ui, id: &str, title: &str, tools: impl FnOnce(&mut Ui), inset: f32) -> bool {
    let id = ui.make_persistent_id(id);
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), Sense::click());
    if resp.clicked() {
        state.toggle(ui);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let open = state.is_open();
    let mut tools_ui =
        ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(egui::vec2(6.0, 0.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
    tools(&mut tools_ui);
    let tools_left = if tools_ui.min_rect().width() > 1.0 { tools_ui.min_rect().left() - 8.0 } else { rect.right() - 4.0 };
    let src = if open { icons::CHEVRON_DOWN } else { icons::CHEVRON_RIGHT };
    let icon_rect = egui::Rect::from_center_size(rect.left_center() + egui::vec2(inset / 2.0 - 1.0, 0.0), egui::vec2(11.0, 11.0));
    egui::Image::new(src).tint(theme::p().text_weak).paint_at(ui, icon_rect);
    let text_rect = egui::Rect::from_min_max(rect.min + egui::vec2(inset, 0.0), egui::pos2(tools_left, rect.bottom()));
    truncated(ui, &resp, text_rect, title, theme::section_title(), theme::p().text_weak);
    state.store(ui.ctx());
    open
}

/// Цвет подписи строки: `text`, у вложенной — приглушённее, у недоступной — `text_weak`.
#[must_use]
pub fn label_color(ui: &Ui) -> egui::Color32 {
    let p = theme::p();
    if !ui.is_enabled() {
        p.text_weak
    } else if nest(ui) > 0.0 {
        egui::Color32::from_rgb(mid(p.text.r(), p.text_weak.r()), mid(p.text.g(), p.text_weak.g()), mid(p.text.b(), p.text_weak.b()))
    } else {
        p.text
    }
}

fn mid(a: u8, b: u8) -> u8 {
    ((u16::from(a) * 2 + u16::from(b) * 3) / 5) as u8
}

/// Заглушка панели, которой нечего показать: текст `text_weak` по центру `area`.
pub fn placeholder(ui: &Ui, area: egui::Rect, text: &str) {
    ui.painter().text(area.center(), egui::Align2::CENTER_CENTER, text, theme::body(), theme::p().text_weak);
}

/// Строка «подпись — содержимое» с фиксированной колонкой подписей.
pub fn row<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    row_tool(ui, label, |_| {}, add)
}

/// Строка с кнопкой-значком в конце колонки подписи (замок «Пропорционально»,
/// «Развернуть»): колонки полей остаются те же, справа ничего не выступает.
pub fn row_tool<R>(ui: &mut Ui, label: &str, tool: impl FnOnce(&mut Ui), add: impl FnOnce(&mut Ui) -> R) -> R {
    let h = row_start(ui);
    ui.horizontal(|ui| {
        ui.set_min_height(h);
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(theme::LABEL_W, h), Sense::hover());
        let color = label_color(ui);
        let mut tools = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::right_to_left(egui::Align::Center)));
        tool(&mut tools);
        let tools_w = tools.min_rect().width();
        let right = if tools_w > 1.0 { rect.right() - tools_w - 4.0 } else { rect.right() };
        // вложенная строка: подпись сдвинута, колонка полей — та же
        let text = egui::Rect::from_min_max(rect.min + egui::vec2(nest(ui), 0.0), egui::pos2(right, rect.bottom()));
        truncated(ui, &resp, text, label, theme::body(), color);
        add(ui)
    })
    .inner
}

/// Текст в одну строку в `rect` по левому краю; не помещается — обрезается многоточием, полный
/// текст — в подсказке по наведению на `resp`. Размер панели не меняется.
pub fn truncated(ui: &Ui, resp: &Response, rect: egui::Rect, text: &str, font: egui::FontId, color: egui::Color32) {
    if text.is_empty() {
        return;
    }
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width().max(1.0));
    let galley = ui.painter().layout_job(job);
    let cut = galley.elided;
    ui.painter().galley(egui::pos2(rect.left(), rect.center().y - galley.size().y / 2.0), galley, color);
    if cut {
        resp.clone().on_hover_text(text);
    }
}

/// Подпись, которая обрезается многоточием по доступной ширине (`max_w`), с полным текстом
/// в подсказке.
pub fn label_truncated(ui: &mut Ui, text: &str, max_w: f32, color: egui::Color32) -> Response {
    let font = theme::body();
    let full = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), color).size().x;
    let w = full.min(max_w.max(10.0));
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, theme::FIELD_H), Sense::hover());
    truncated(ui, &resp, rect, text, font, color);
    resp
}

/// Ползунок процентов для доли (`v` = 0.5 показывается как 50 %); `range` — в процентах.
/// По сетке полей: дорожка в первой колонке, поле во второй.
pub fn percent_slider(ui: &mut Ui, v: &mut f32, range: std::ops::RangeInclusive<f32>) -> Response {
    ui.add(crate::number::Slider::new(v, *range.start() / 100.0..=*range.end() / 100.0).percent())
}

/// Ползунок в пикселях: шкала `0..=hi`, но вписать можно и больше; меньше нуля не бывает.
pub fn px_slider(ui: &mut Ui, v: &mut f32, hi: f32, decimals: usize) -> Response {
    let r = ui.add(crate::number::Slider::new(v, 0.0..=hi).unit("px").fixed_decimals(decimals).clamping(egui::SliderClamping::Never));
    if r.changed() {
        *v = v.max(0.0);
    }
    r
}

/// Подпись над содержимым (для широких строк, как «Pivot» в Animate).
pub fn caption(ui: &mut Ui, label: &str) {
    ui.label(RichText::new(label).color(theme::p().text_weak));
}

/// Ключ ширины колонки полей в данных контекста — окно экспорта ставит свою на время настроек.
pub(crate) fn field_w_key() -> egui::Id {
    field_w_id()
}

fn field_w_id() -> egui::Id {
    egui::Id::unique("ukey-field-width")
}

/// Колонка значка в конце строки (замок, сброс).
pub const TRAIL_W: f32 = 26.0;

/// Сетка строки свойства: подпись `LABEL_W` | колонка | колонка | значок `TRAIL_W`, между ними
/// `item_spacing.x`. Колонка — поле и место под обозначение справа ([`crate::number::SLOT`]).
/// Одиночное поле, тумблер, ряд значков ([`crate::controls::icon_row`]) занимают одну колонку
/// и начинаются там же, где поля, — всё стоит по одним вертикалям и не распирает панель.
pub fn fit_fields(ui: &Ui) {
    let gap = ui.spacing().item_spacing.x;
    // колонки до правого края: значки строки — в конце колонки подписи ([`row_tool`])
    let w = ((ui.available_width() - theme::LABEL_W - gap * 2.0) / 2.0).clamp(64.0, 160.0).floor();
    ui.ctx().data_mut(|d| d.insert_temp(field_w_id(), w));
}

/// Фон строки списка (слои, состояния, кисти) в обеих программах: без полосы цвета и
/// линий между строками; выделенная — «таблетка» `selection`, под курсором — `row_hover`,
/// со скруглением `RADIUS` и отступом 2 от краёв, чтобы скругление было видно.
/// `faint` — приглушённое выделение (активное состояние, когда фокус на слоях).
pub fn paint_row(painter: &egui::Painter, rect: egui::Rect, hovered: bool, selected: bool, faint: bool) {
    let p = theme::p();
    let fill = if selected {
        p.selection
    } else if faint {
        p.selection.gamma_multiply(0.45)
    } else if hovered {
        p.row_hover
    } else {
        return;
    };
    painter.rect_filled(row_pill(rect), theme::RADIUS, fill);
}

/// Прямоугольник «таблетки» строки — для своих рисунков поверх (рамка «внутрь» и т. п.).
#[must_use]
pub fn row_pill(rect: egui::Rect) -> egui::Rect {
    rect.shrink2(egui::vec2(2.0, 1.0))
}

/// Ширина рамки поля в колонке (без слота под обозначение) — для образцов цвета и кнопок,
/// которые должны совпадать с полями по краям.
pub fn field_box_w(ui: &Ui) -> f32 {
    field_w(ui) - crate::number::SLOT - 4.0
}

/// От начала первой колонки до правого края поля второй.
pub fn grid_span(ui: &Ui) -> f32 {
    field_w(ui) * 2.0 + ui.spacing().item_spacing.x - crate::number::SLOT - 4.0
}

pub fn field_w(ui: &Ui) -> f32 {
    ui.ctx().data(|d| d.get_temp(field_w_id())).unwrap_or(92.0)
}

/// Числовое поле по сетке полей: обозначение перед полем, единицы — после («X [165.2]»,
/// «[100.0] %»).
pub fn num(ui: &mut Ui, value: &mut f32, prefix: &str, suffix: &str, speed: f64, decimals: usize) -> Response {
    ui.add(crate::number::Number::new(value).prefix(prefix).unit(suffix).speed(speed).fixed_decimals(decimals))
}

/// То же с шириной колонки `width` (обозначение, поле и единицы вместе).
pub fn num_w(ui: &mut Ui, value: &mut f32, prefix: &str, suffix: &str, speed: f64, decimals: usize, width: f32) -> Response {
    ui.add(crate::number::Number::new(value).prefix(prefix).unit(suffix).speed(speed).fixed_decimals(decimals).column(width))
}

/// Целочисленное поле в том же стиле; `width` — ширина колонки.
pub fn int<T: egui::emath::Numeric>(ui: &mut Ui, value: &mut T, prefix: &str, suffix: &str, range: std::ops::RangeInclusive<T>, width: f32) -> Response {
    ui.add(crate::number::Number::new(value).prefix(prefix).unit(suffix).range(range).column(width))
}

/// Текстовое поле во всю ширину.
pub fn text(ui: &mut Ui, value: &mut String, hint: &str) -> Response {
    let w = ui.available_width();
    let r = ui.add_sized([w, theme::FIELD_H], egui::TextEdit::singleline(value).hint_text(hint).margin(egui::vec2(8.0, 4.0)).align(egui::Align2::LEFT_CENTER));
    crate::controls::focus_ring(ui, &r);
    r
}

/// Поля: скруглённая подложка `button` без рамки (под курсором — `button_hover`), текст
/// основным шрифтом; фокус — кольцо акцента. Так выглядят поля `egui::DragValue` по умолчанию,
/// поэтому поля обеих программ одинаковы.
pub fn field_style(ui: &mut Ui) {
    let w = &mut ui.style_mut().visuals.widgets;
    for wv in [&mut w.inactive, &mut w.hovered, &mut w.active] {
        wv.bg_stroke = Stroke::NONE;
    }
}

/// Квадратная кнопка-иконка без рамки (для строк слоёв и колонки значка в конце строки
/// свойства, `TRAIL_W`); под курсором — подложка.
pub fn icon_toggle(ui: &mut Ui, src: egui::ImageSource<'static>, on: bool, hint: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(TRAIL_W, 24.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, theme::RADIUS, theme::p().button_hover);
    }
    let tint = if on { theme::p().text } else { theme::p().text_weak.gamma_multiply(if theme::is_light() { 0.45 } else { 0.6 }) };
    egui::Image::new(src).tint(tint).paint_at(ui, egui::Rect::from_center_size(rect.center(), egui::vec2(16.0, 16.0)));
    resp.on_hover_text(hint)
}

/// Заголовок панели: полужирное название на фоне панели, без полосы.
pub fn panel_header(ui: &mut Ui, title: &str) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 36.0), Sense::hover());
    ui.painter().text(egui::pos2(rect.left() + 2.0, rect.center().y), egui::Align2::LEFT_CENTER, title, theme::title(), theme::p().text);
    ui.add_space(2.0);
}
