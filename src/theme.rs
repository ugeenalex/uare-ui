//! Темы в духе macOS: спокойные серые панели, скруглённые элементы, синий акцент, шрифт Inter.
//! Тёмная и светлая.
//! Все цвета интерфейса берутся только отсюда (`UI_GUIDELINES.md`, §2).

use egui::{Color32, CornerRadius, Margin, Stroke, Style, Theme, Visuals};

use std::sync::atomic::{AtomicBool, Ordering};

/// Все цвета интерфейса. Две палитры — тёмная и светлая — переключаются в настройках.
pub struct Palette {
    /// Фон окна между панелями.
    pub bg: Color32,
    /// Фон панелей и окон.
    pub panel: Color32,
    /// Полоса заголовка панели.
    pub header: Color32,
    /// Поля ввода.
    pub field: Color32,
    /// Карточка: фон разделов «Свойств», всплывающих окон и плавающих панелей.
    pub card: Color32,
    pub button: Color32,
    pub button_hover: Color32,
    /// Обводка кнопки под курсором.
    pub button_stroke: Color32,
    pub text: Color32,
    /// Подписи, подсказки, неактивный текст.
    pub text_weak: Color32,
    /// Фон выделенной строки.
    pub selection: Color32,
    /// Акцент: активные элементы, полоса заголовка, фокус.
    pub accent: Color32,
    pub separator: Color32,
    /// Чередующийся фон (полосы в списках).
    pub faint: Color32,
    /// Строка списка: обычная и под курсором.
    pub row: Color32,
    pub row_hover: Color32,
    /// Вьюпорт: фон, холст (активный/выключенный), его рамка, подписи.
    pub viewport: Color32,
    pub canvas: Color32,
    pub canvas_off: Color32,
    pub canvas_stroke: Color32,
    pub canvas_stroke_off: Color32,
    pub viewport_text: Color32,
    /// Ручки рамки трансформации (заливка) и цвет рамки/центра вращения.
    pub handle_fill: Color32,
    pub gizmo: Color32,
    /// Линейки вьюпорта.
    pub ruler_bg: Color32,
    pub ruler_fg: Color32,
    /// Таймлайн: сетка кадров.
    pub grid_bg: Color32,
    pub grid_band: Color32,
    pub grid_line: Color32,
    pub tick: Color32,
    /// Промежуток между ключами, ячейка ключа, точка ключа, полоска «держится».
    pub tween: Color32,
    pub key_cell: Color32,
    pub key_dot: Color32,
    pub hold_bar: Color32,
    /// Полоса прокрутки таймлайна.
    pub scroll_track: Color32,
    pub scroll_thumb: Color32,
    pub scroll_thumb_hot: Color32,
}

pub const DARK: Palette = Palette {
    bg: Color32::from_rgb(30, 30, 30),
    panel: Color32::from_rgb(37, 37, 38),
    header: Color32::from_rgb(42, 42, 44),
    field: Color32::from_rgb(28, 28, 30),
    card: Color32::from_rgb(44, 44, 46),
    button: Color32::from_rgb(58, 58, 60),
    button_hover: Color32::from_rgb(72, 72, 74),
    button_stroke: Color32::from_rgb(84, 84, 88),
    text: Color32::from_rgb(242, 242, 247),
    text_weak: Color32::from_rgb(152, 152, 157),
    selection: Color32::from_rgb(29, 64, 99),
    accent: Color32::from_rgb(10, 132, 255),
    separator: Color32::from_rgb(57, 57, 58),
    faint: Color32::from_rgb(41, 41, 43),
    row: Color32::from_rgb(37, 37, 38),
    row_hover: Color32::from_rgb(48, 48, 51),
    viewport: Color32::from_gray(24),
    canvas: Color32::from_gray(42),
    canvas_off: Color32::from_gray(33),
    canvas_stroke: Color32::from_gray(100),
    canvas_stroke_off: Color32::from_gray(64),
    viewport_text: Color32::from_gray(140),
    handle_fill: Color32::from_gray(25),
    gizmo: Color32::from_rgb(255, 200, 60),
    ruler_bg: Color32::from_rgb(32, 32, 34),
    ruler_fg: Color32::from_gray(140),
    grid_bg: Color32::from_rgb(31, 31, 33),
    grid_band: Color32::from_rgb(36, 36, 38),
    grid_line: Color32::from_rgb(25, 25, 26),
    tick: Color32::from_gray(90),
    tween: Color32::from_rgb(47, 111, 104),
    key_cell: Color32::from_rgb(142, 142, 147),
    key_dot: Color32::from_rgb(28, 28, 30),
    hold_bar: Color32::from_gray(110),
    scroll_track: Color32::from_gray(44),
    scroll_thumb: Color32::from_gray(80),
    scroll_thumb_hot: Color32::from_gray(110),
};

pub const LIGHT: Palette = Palette {
    bg: Color32::from_rgb(245, 245, 247),
    panel: Color32::from_rgb(236, 236, 238),
    header: Color32::from_rgb(228, 228, 231),
    field: Color32::from_rgb(255, 255, 255),
    card: Color32::from_rgb(255, 255, 255),
    button: Color32::from_rgb(227, 227, 232),
    button_hover: Color32::from_rgb(216, 216, 221),
    button_stroke: Color32::from_rgb(199, 199, 204),
    text: Color32::from_rgb(29, 29, 31),
    text_weak: Color32::from_rgb(110, 110, 115),
    selection: Color32::from_rgb(198, 218, 241),
    accent: Color32::from_rgb(0, 122, 255),
    separator: Color32::from_rgb(215, 215, 217),
    faint: Color32::from_rgb(242, 242, 244),
    row: Color32::from_rgb(236, 236, 238),
    row_hover: Color32::from_rgb(226, 226, 231),
    viewport: Color32::from_rgb(216, 216, 220),
    canvas: Color32::from_rgb(244, 244, 246),
    canvas_off: Color32::from_rgb(226, 226, 230),
    canvas_stroke: Color32::from_gray(140),
    canvas_stroke_off: Color32::from_gray(175),
    viewport_text: Color32::from_gray(90),
    handle_fill: Color32::from_gray(250),
    gizmo: Color32::from_rgb(235, 140, 0),
    ruler_bg: Color32::from_rgb(233, 233, 236),
    ruler_fg: Color32::from_gray(100),
    grid_bg: Color32::from_rgb(250, 250, 252),
    grid_band: Color32::from_rgb(240, 240, 243),
    grid_line: Color32::from_rgb(226, 226, 230),
    tick: Color32::from_gray(160),
    tween: Color32::from_rgb(169, 220, 211),
    key_cell: Color32::from_rgb(154, 154, 160),
    key_dot: Color32::from_rgb(255, 255, 255),
    hold_bar: Color32::from_gray(130),
    scroll_track: Color32::from_gray(226),
    scroll_thumb: Color32::from_gray(190),
    scroll_thumb_hot: Color32::from_gray(150),
};

// Смысловые цвета — одинаковы в обеих темах.
/// Бегунок таймлайна.
pub const PLAYHEAD: Color32 = Color32::from_rgb(235, 72, 60);
/// Маркер конца анимации.
pub const END_MARKER: Color32 = Color32::from_rgb(90, 160, 255);
/// Скобки onion skin на линейке: до и после текущего кадра.
pub const ONION_BEFORE: Color32 = Color32::from_rgb(90, 140, 255);
pub const ONION_AFTER: Color32 = Color32::from_rgb(80, 210, 140);
/// Призраки onion skin во вьюпорте.
pub const GHOST_BEFORE: Color32 = Color32::from_rgb(255, 90, 90);
pub const GHOST_AFTER: Color32 = Color32::from_rgb(90, 255, 140);
/// Направляющие и маркеры градиента.
pub const GUIDE: Color32 = Color32::from_rgb(0, 200, 230);

static LIGHT_ON: AtomicBool = AtomicBool::new(false);

/// Текущая палитра.
pub fn p() -> &'static Palette {
    if LIGHT_ON.load(Ordering::Relaxed) {
        &LIGHT
    } else {
        &DARK
    }
}

pub fn is_light() -> bool {
    LIGHT_ON.load(Ordering::Relaxed)
}

/// Два размера шрифта во всём интерфейсе: заголовки (полужирные) и основной текст.
pub const TITLE_SIZE: f32 = 13.5;
pub const BODY_SIZE: f32 = 13.0;

/// Начертания Inter сверх обычного: средний (активная вкладка, кнопки) и полужирный (заголовки).
pub const MEDIUM: &str = "Inter Medium";
pub const SEMIBOLD: &str = "Inter SemiBold";

/// Заголовок панели или раздела.
pub fn title() -> egui::FontId {
    egui::FontId::new(TITLE_SIZE, egui::FontFamily::Name(SEMIBOLD.into()))
}

pub fn body() -> egui::FontId {
    egui::FontId::proportional(BODY_SIZE)
}

/// Основной текст средним начертанием.
pub fn medium() -> egui::FontId {
    egui::FontId::new(BODY_SIZE, egui::FontFamily::Name(MEDIUM.into()))
}

/// Подпись раздела «Свойств»: мельче основного, полужирная.
pub fn section_title() -> egui::FontId {
    egui::FontId::new(12.0, egui::FontFamily::Name(SEMIBOLD.into()))
}

/// Числа в полях: JetBrains Mono.
pub fn mono() -> egui::FontId {
    egui::FontId::monospace(BODY_SIZE)
}

/// Высота строки свойства.
pub const ROW_H: f32 = 30.0;
/// Строка свойства внутри карточки (между строками — линия).
pub const CARD_ROW_H: f32 = 36.0;
/// Высота любого поля ввода — числового, текстового, выпадающего списка, кнопки в строке.
pub const FIELD_H: f32 = 26.0;
/// Ширина колонки подписей в инспекторе.
pub const LABEL_W: f32 = 116.0;
/// Высота строки слоя.
pub const LAYER_H: f32 = 34.0;

/// Скругления: элементы управления, карточки, окна.
pub const RADIUS: u8 = 6;
pub const CARD_RADIUS: u8 = 9;
pub const WINDOW_RADIUS: u8 = 10;
/// Поле от внешней кромки окон, панелей и всплывающих панелей до содержимого — одно во всём
/// интерфейсе.
pub const EDGE: f32 = 20.0;
const EDGE_I: i8 = 20;

/// Рамка модального окна (экспорт, «Сохранить изменения?»): как у меню, с полем [`EDGE`].
pub fn modal_frame(ctx: &egui::Context) -> egui::Frame {
    egui::Frame::popup(&ctx.global_style()).inner_margin(Margin::same(EDGE_I)).corner_radius(CornerRadius::same(WINDOW_RADIUS))
}

/// Включает тему; вызывать при старте и при смене в настройках.
pub fn apply(ctx: &egui::Context, light: bool) {
    LIGHT_ON.store(light, Ordering::Relaxed);
    ctx.set_fonts(fonts());
    let theme = if light { Theme::Light } else { Theme::Dark };
    ctx.set_theme(theme);
    ctx.style_mut_of(theme, |s| configure(s, light));
    // Ctrl+0 / Ctrl+± управляют холстом, а не размером интерфейса (решение 18.12.2026)
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
}

/// Шрифты интерфейса: Inter (три начертания) и JetBrains Mono, оба под лицензией OFL
/// (`assets/fonts`). Встроенные шрифты egui остаются запасными — для эмодзи и редких знаков.
pub fn fonts() -> egui::FontDefinitions {
    use egui::{FontData, FontFamily};
    use std::sync::Arc;
    let mut f = egui::FontDefinitions::default();
    let faces: [(&str, &'static [u8]); 4] = [
        ("Inter", include_bytes!("../assets/fonts/Inter-Regular.ttf")),
        (MEDIUM, include_bytes!("../assets/fonts/Inter-Medium.ttf")),
        (SEMIBOLD, include_bytes!("../assets/fonts/Inter-SemiBold.ttf")),
        ("JetBrains Mono", include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf")),
    ];
    for (name, bytes) in faces {
        f.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    let fallback = f.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let with = |first: &str| std::iter::once(first.to_owned()).chain(fallback.iter().cloned()).collect::<Vec<_>>();
    f.families.insert(FontFamily::Proportional, with("Inter"));
    f.families.insert(FontFamily::Name(MEDIUM.into()), with(MEDIUM));
    f.families.insert(FontFamily::Name(SEMIBOLD.into()), with(SEMIBOLD));
    f.families.entry(FontFamily::Monospace).or_default().insert(0, "JetBrains Mono".to_owned());
    f
}

fn configure(style: &mut Style, light: bool) {
    let c = if light { &LIGHT } else { &DARK };
    use egui::{FontFamily, FontId, TextStyle};
    style.text_styles = [
        (TextStyle::Heading, title()),
        (TextStyle::Body, FontId::new(BODY_SIZE, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(BODY_SIZE, FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(12.0, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(BODY_SIZE - 0.5, FontFamily::Monospace)),
    ]
    .into();
    let r = CornerRadius::same(RADIUS);
    let s = &mut style.spacing;
    s.item_spacing = egui::vec2(6.0, 6.0);
    s.button_padding = egui::vec2(10.0, 4.0);
    s.interact_size = egui::vec2(28.0, 26.0);
    s.window_margin = Margin::same(EDGE_I);
    s.menu_margin = Margin::same(6);
    s.indent = 16.0;
    s.combo_width = 120.0;
    s.slider_rail_height = 4.0;
    // полосы прокрутки тонкие, всегда видны и не перекрывают содержимое
    s.scroll = egui::style::ScrollStyle::solid();
    s.scroll.bar_width = 8.0;
    s.scroll.handle_min_length = 24.0;

    let v: &mut Visuals = &mut style.visuals;
    v.dark_mode = !light;
    v.panel_fill = c.panel;
    v.window_fill = c.card;
    v.extreme_bg_color = c.field;
    v.text_edit_bg_color = Some(c.field);
    v.faint_bg_color = c.faint;
    v.code_bg_color = c.field;
    v.window_stroke = Stroke::new(1.0, c.separator);
    v.window_corner_radius = CornerRadius::same(WINDOW_RADIUS);
    v.menu_corner_radius = CornerRadius::same(CARD_RADIUS);
    v.window_shadow = egui::Shadow { offset: [0, 4], blur: 14, spread: 0, color: Color32::from_black_alpha(if light { 26 } else { 70 }) };
    v.popup_shadow = egui::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(if light { 22 } else { 56 }) };
    // выделение — «таблетка» цвета акцента без обводки; текст на ней остаётся обычным
    v.selection.bg_fill = c.selection;
    v.selection.stroke = Stroke::new(1.0, c.text);
    v.hyperlink_color = c.accent;
    v.indent_has_left_vline = false;
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Circle;
    v.collapsing_header_frame = false;

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = c.panel;
    w.noninteractive.weak_bg_fill = c.panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0, c.separator);
    w.noninteractive.fg_stroke = Stroke::new(1.0, c.text_weak);
    w.noninteractive.corner_radius = r;

    for (wv, fill) in [(&mut w.inactive, c.button), (&mut w.hovered, c.button_hover), (&mut w.active, c.button_hover), (&mut w.open, c.button)] {
        wv.bg_fill = fill;
        wv.weak_bg_fill = fill;
        wv.corner_radius = r;
        wv.expansion = 0.0;
        wv.bg_stroke = Stroke::NONE;
        wv.fg_stroke = Stroke::new(1.0, c.text);
    }
    // рамка только у фокуса: тонкая, цвета акцента
    w.active.bg_stroke = Stroke::new(1.0, c.accent);
}

/// Тень плавающих панелей и полосы разделов: едва заметная, чтобы панели не «выпирали»
/// над холстом (особенно над светлым).
#[must_use]
pub fn panel_shadow() -> egui::Shadow {
    egui::Shadow { offset: [0, 1], blur: 6, spread: 0, color: Color32::from_black_alpha(if is_light() { 16 } else { 40 }) }
}
