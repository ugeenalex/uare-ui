//! Окно выбора цвета, общее для обеих программ, в духе Figma: квадрат насыщенности и
//! яркости, полосы тона и прозрачности, пипетка, значение HEX / RGB / HSB с процентом
//! непрозрачности. Окно всплывает рядом с местом щелчка ([`popup`]) и закрывается щелчком
//! в любом другом месте и Esc.
//!
//! Цвета — sRGB 0..1 без премультипликации (`[r, g, b, a]`). Что именно правится (заливка,
//! тень, точка градиента) и какие образцы показывать под полями, решает программа:
//! [`Picker`] — только сам выбор цвета.

use crate::color_text::{self, ParsedColor};
use crate::i18n::t;
use crate::{icons, theme};
use egui::{Color32, Pos2, Rect, Sense, Stroke, Ui, Vec2};

/// Ширина содержимого окна.
pub const WIDTH: f32 = 248.0;
/// Высота квадрата насыщенности и яркости.
const SQUARE_HEIGHT: f32 = 184.0;
/// Высота полос тона и прозрачности.
const TRACK_HEIGHT: f32 = 12.0;
/// Сторона клетки образца.
pub const CELL: f32 = 20.0;

/// HSB: тон 0..360, насыщенность и яркость 0..1 — над каналами sRGB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsb {
    pub h: f32,
    pub s: f32,
    pub b: f32,
}

impl Hsb {
    #[must_use]
    pub fn from_rgb([r, g, b]: [f32; 3]) -> Self {
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        let h = if delta <= f32::EPSILON {
            0.0
        } else if (max - r).abs() <= f32::EPSILON {
            60.0 * ((g - b) / delta).rem_euclid(6.0)
        } else if (max - g).abs() <= f32::EPSILON {
            60.0 * ((b - r) / delta + 2.0)
        } else {
            60.0 * ((r - g) / delta + 4.0)
        };
        let s = if max <= f32::EPSILON { 0.0 } else { delta / max };
        Self { h, s, b: max }
    }

    #[must_use]
    pub fn to_rgb(self) -> [f32; 3] {
        let h = self.h.rem_euclid(360.0) / 60.0;
        let c = self.b * self.s;
        let x = c * (1.0 - (h.rem_euclid(2.0) - 1.0).abs());
        let m = self.b - c;
        // Сектор тона 0..5; `h` уже в 0..6.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let [r, g, b] = match h as u32 {
            0 => [c, x, 0.0],
            1 => [x, c, 0.0],
            2 => [0.0, c, x],
            3 => [0.0, x, c],
            4 => [x, 0.0, c],
            _ => [c, 0.0, x],
        };
        [r + m, g + m, b + m]
    }
}

/// `[r, g, b, a]` 0..1 → 0..255.
#[must_use]
pub fn to_rgba8(c: [f32; 4]) -> [u8; 4] {
    // значение зажато в 0..=255 — приведение без потерь смысла
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// 0..255 → `[r, g, b, a]` 0..1.
#[must_use]
pub fn from_rgba8(c: [u8; 4]) -> [f32; 4] {
    c.map(|v| f32::from(v) / 255.0)
}

/// Цвет для рисования в egui.
#[must_use]
pub fn color32(c: [f32; 4]) -> Color32 {
    let [r, g, b, a] = to_rgba8(c);
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

#[must_use]
pub fn color32_rgb([r, g, b]: [f32; 3]) -> Color32 {
    color32([r, g, b, 1.0])
}

/// Сетка вершин с цветом `f(u, v)`: градиенты квадрата и полос.
pub fn paint_grid(painter: &egui::Painter, rect: Rect, nx: u32, ny: u32, f: impl Fn(f32, f32) -> Color32) {
    let mut mesh = egui::Mesh::default();
    #[allow(clippy::cast_precision_loss)]
    for j in 0..=ny {
        for i in 0..=nx {
            let (u, v) = (i as f32 / nx as f32, j as f32 / ny as f32);
            mesh.colored_vertex(rect.min + Vec2::new(u, v) * rect.size(), f(u, v));
        }
    }
    let row = nx + 1;
    for j in 0..ny {
        for i in 0..nx {
            let a = j * row + i;
            mesh.add_triangle(a, a + 1, a + row);
            mesh.add_triangle(a + 1, a + row + 1, a + row);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Шахматка под прозрачным цветом.
pub fn paint_checker(painter: &egui::Painter, rect: Rect) {
    let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    painter.rect_filled(rect, 0.0, Color32::from_gray(255));
    let cell = 5.0;
    let mut y = rect.top();
    let mut row = 0;
    while y < rect.bottom() {
        let mut x = rect.left() + if row % 2 == 0 { 0.0 } else { cell };
        while x < rect.right() {
            painter.rect_filled(Rect::from_min_size(Pos2::new(x, y), Vec2::splat(cell)), 0.0, Color32::from_gray(204));
            x += cell * 2.0;
        }
        y += cell;
        row += 1;
    }
}

/// Образец цвета; `None` — «без цвета»: белый с красной диагональю.
pub fn paint_swatch(painter: &egui::Painter, rect: Rect, color: Option<[f32; 4]>, rounding: f32) {
    match color {
        Some(c) => {
            if c[3] < 1.0 {
                paint_checker(painter, rect);
            }
            painter.rect_filled(rect, rounding, color32(c));
        }
        None => {
            painter.rect_filled(rect, rounding, Color32::WHITE);
            let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
            clip.line_segment([rect.left_bottom(), rect.right_top()], Stroke::new(2.0, Color32::from_rgb(220, 40, 40)));
        }
    }
}

/// Образец-кнопка в строке свойства: рамка поля первой колонки, щелчок — открыть окно цвета.
pub fn swatch_button(ui: &mut Ui, color: Option<[f32; 4]>, active: bool) -> egui::Response {
    let size = Vec2::new(crate::widgets::field_box_w(ui), theme::FIELD_H);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    paint_swatch(ui.painter(), rect, color, 4.0);
    let p = theme::p();
    let frame = if active { p.accent } else { p.button_stroke };
    ui.painter().rect_stroke(rect, 4.0, Stroke::new(1.0, frame), egui::StrokeKind::Outside);
    response.on_hover_text(t("Выбрать цвет…", "Pick a color…"))
}

/// Как показывать значение цвета.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorModel {
    #[default]
    Hex,
    Rgb,
    Hsb,
}

impl ColorModel {
    pub const ALL: [Self; 3] = [Self::Hex, Self::Rgb, Self::Hsb];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hex => "HEX",
            Self::Rgb => "RGB",
            Self::Hsb => "HSB",
        }
    }
}

/// Выбор цвета: текущий цвет, что видели у цели и правка, ждущая применения.
#[derive(Clone, Debug)]
pub struct Picker {
    /// Цвет цели, который окно видело или применило последним; `None` — «без цвета».
    pub seen: Option<[f32; 4]>,
    hsb: Hsb,
    alpha: f32,
    /// Текст поля HEX, пока его правят.
    text: String,
    /// Пипетка включена: следующий щелчок по холсту берёт цвет.
    pub eyedropper: bool,
    /// Цвет изменён в окне, пипеткой или вставкой и ждёт применения.
    dirty: bool,
    /// Цвет без прозрачности: полосы и поля прозрачности не показываются.
    pub opaque: bool,
}

impl Picker {
    /// Окно для цвета `shown`; `None` («без цвета») — показывается `fallback`.
    #[must_use]
    pub fn new(shown: Option<[f32; 4]>, fallback: [f32; 4]) -> Self {
        let mut picker =
            Self { seen: shown, hsb: Hsb { h: 0.0, s: 0.0, b: 0.0 }, alpha: 1.0, text: String::new(), eyedropper: false, dirty: false, opaque: false };
        picker.load(shown.unwrap_or(fallback));
        picker
    }

    #[must_use]
    pub fn rgba(&self) -> [f32; 4] {
        let [r, g, b] = self.hsb.to_rgb();
        [r, g, b, self.alpha]
    }

    #[must_use]
    pub fn rgba8(&self) -> [u8; 4] {
        to_rgba8(self.rgba())
    }

    /// Показать цвет, не считая его правкой.
    pub fn load(&mut self, [r, g, b, a]: [f32; 4]) {
        self.set_rgb([r, g, b]);
        self.alpha = a;
    }

    /// Выбрать цвет (образец, пипетка): правка, ждущая применения.
    pub fn pick(&mut self, c: [f32; 4]) {
        self.load(c);
        self.dirty = true;
    }

    /// Цвет с холста (пипетка): тон берётся, прозрачность остаётся прежней.
    pub fn pick_rgb8(&mut self, rgb: [u8; 3]) {
        self.set_rgb8(rgb);
        self.dirty = true;
    }

    fn set_rgb(&mut self, rgb: [f32; 3]) {
        let hsb = Hsb::from_rgb(rgb);
        // у серого тон не определён — оставляем прежний, чтобы ползунок не прыгал
        self.hsb = if hsb.s <= f32::EPSILON || hsb.b <= f32::EPSILON { Hsb { h: self.hsb.h, ..hsb } } else { hsb };
    }

    fn set_rgb8(&mut self, [r, g, b]: [u8; 3]) {
        let [r, g, b, _] = from_rgba8([r, g, b, 255]);
        self.set_rgb([r, g, b]);
    }

    /// Цвет из текста или буфера обмена; без альфы в тексте прозрачность остаётся прежней.
    pub fn set_parsed(&mut self, parsed: ParsedColor) {
        self.set_rgb8(parsed.rgb);
        if let Some(a) = parsed.alpha {
            self.alpha = f32::from(a) / 255.0;
        }
        self.dirty = true;
    }

    /// Цвет цели изменился не в окне (выделение, отмена) — показать его.
    pub fn sync(&mut self, shown: Option<[f32; 4]>) {
        if !self.dirty && shown != self.seen {
            if let Some(c) = shown {
                self.load(c);
            }
            self.seen = shown;
        }
    }

    /// Новый цвет для применения, если он есть.
    pub fn take_change(&mut self) -> Option<[f32; 4]> {
        if !std::mem::take(&mut self.dirty) {
            return None;
        }
        let rgba = self.rgba();
        self.seen = Some(rgba);
        Some(rgba)
    }

    /// Квадрат, пипетка (если `eyedropper`), полосы тона и прозрачности, значение.
    pub fn body(&mut self, ui: &mut Ui, model: &mut ColorModel, eyedropper: bool) {
        let before = (self.hsb, self.alpha);
        self.sv_square(ui);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if eyedropper {
                self.eyedropper_button(ui);
                ui.add_space(2.0);
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                ui.add_space(2.0);
                self.hue_slider(ui);
                if !self.opaque {
                    self.alpha_slider(ui);
                }
            });
        });
        ui.add_space(4.0);
        self.fields(ui, model);
        if (self.hsb, self.alpha) != before {
            self.dirty = true;
        }
    }

    /// Сетка образцов; щелчок выбирает цвет. Возвращает ответы клеток (для меню образца).
    pub fn swatches(&mut self, ui: &mut Ui, colors: &[[u8; 4]]) -> Vec<egui::Response> {
        let p = theme::p();
        let current = self.rgba8();
        let mut out = Vec::with_capacity(colors.len());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(4.0);
            for &rgba in colors {
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(CELL), Sense::click());
                paint_swatch(ui.painter(), rect, Some(from_rgba8(rgba)), 2.0);
                let outline = if response.hovered() { Some(p.text) } else { (rgba == current).then_some(p.accent) };
                if let Some(c) = outline {
                    ui.painter().rect_stroke(rect, 2.0, Stroke::new(1.5, c), egui::StrokeKind::Outside);
                }
                let response = response.on_hover_text(color_text::format_hex(rgba));
                if response.clicked() {
                    self.pick(from_rgba8(rgba));
                }
                out.push(response);
            }
        });
        out
    }

    /// Квадрат насыщенности (по горизонтали) и яркости (по вертикали).
    fn sv_square(&mut self, ui: &mut Ui) {
        let (rect, response) = ui.allocate_exact_size(Vec2::new(WIDTH, SQUARE_HEIGHT), Sense::click_and_drag());
        let hue = self.hsb.h;
        paint_grid(ui.painter(), rect, 16, 16, |u, v| color32_rgb(Hsb { h: hue, s: u, b: 1.0 - v }.to_rgb()));
        if let Some(pos) = response.interact_pointer_pos() {
            let t = (pos - rect.min) / rect.size();
            self.hsb.s = t.x.clamp(0.0, 1.0);
            self.hsb.b = 1.0 - t.y.clamp(0.0, 1.0);
        }
        let marker = rect.min + Vec2::new(self.hsb.s, 1.0 - self.hsb.b) * rect.size();
        let painter = ui.painter_at(rect.expand(8.0));
        knob(&painter, marker, color32_rgb(self.hsb.to_rgb()));
    }

    /// Пипетка: включённая подсвечена, щелчок по холсту берёт цвет.
    fn eyedropper_button(&mut self, ui: &mut Ui) {
        let p = theme::p();
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
        if self.eyedropper {
            ui.painter().rect_filled(rect, 4.0, p.selection);
        } else if response.hovered() {
            ui.painter().rect_filled(rect, 4.0, p.button_hover);
        }
        let tint = if self.eyedropper { p.accent } else { p.text };
        egui::Image::new(icons::EYEDROPPER).tint(tint).paint_at(ui, Rect::from_center_size(rect.center(), Vec2::splat(16.0)));
        if response.on_hover_text(t("Пипетка: щёлкните по холсту (Esc — отмена)", "Eyedropper: click the canvas (Esc to cancel)")).clicked()
        {
            self.eyedropper = !self.eyedropper;
        }
    }

    /// Полоса тона.
    fn hue_slider(&mut self, ui: &mut Ui) {
        let (rect, response) = track(ui);
        paint_grid(ui.painter(), rect, 36, 1, |u, _| color32_rgb(Hsb { h: 360.0 * u, s: 1.0, b: 1.0 }.to_rgb()));
        if let Some(pos) = response.interact_pointer_pos() {
            self.hsb.h = (360.0 * (pos.x - rect.left()) / rect.width()).clamp(0.0, 359.99);
        }
        let x = rect.left() + rect.width() * self.hsb.h / 360.0;
        let painter = ui.painter_at(rect.expand(8.0));
        knob(&painter, Pos2::new(x, rect.center().y), color32_rgb(Hsb { s: 1.0, b: 1.0, ..self.hsb }.to_rgb()));
        response.on_hover_text(t("Тон", "Hue"));
    }

    /// Полоса прозрачности поверх шахматки.
    fn alpha_slider(&mut self, ui: &mut Ui) {
        let (rect, response) = track(ui);
        paint_checker(ui.painter(), rect);
        let [r, g, b] = self.hsb.to_rgb();
        paint_grid(ui.painter(), rect, 16, 1, |u, _| color32([r, g, b, u]));
        if let Some(pos) = response.interact_pointer_pos() {
            self.alpha = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        }
        let x = rect.left() + rect.width() * self.alpha;
        let painter = ui.painter_at(rect.expand(8.0));
        knob(&painter, Pos2::new(x, rect.center().y), color32([r, g, b, self.alpha.max(0.0)]));
        response.on_hover_text(t("Непрозрачность", "Opacity"));
    }

    /// Модель (HEX/RGB/HSB), значение и процент непрозрачности в одну строку.
    fn fields(&mut self, ui: &mut Ui, model: &mut ColorModel) {
        // поле непрозрачности вместе со знаком «%» справа
        const ALPHA_COLUMN: f32 = 72.0;
        let opts = ColorModel::ALL.map(|m| (m, m.label()));
        crate::controls::segmented_full(ui, model, &opts);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let alpha_w = if self.opaque { 0.0 } else { ALPHA_COLUMN + ui.spacing().item_spacing.x };
            let value_width = ui.available_width() - alpha_w;
            match model {
                ColorModel::Hex => self.hex_field(ui, value_width),
                ColorModel::Rgb => self.rgb_fields(ui, value_width),
                ColorModel::Hsb => self.hsb_fields(ui, value_width),
            }
            if self.opaque {
                return;
            }
            let mut percent = self.alpha * 100.0;
            let field = crate::number::Number::new(&mut percent).range(0.0..=100.0).suffix("%").max_decimals(0).speed(0.5).column(ALPHA_COLUMN);
            if ui.add(field).on_hover_text(t("Непрозрачность", "Opacity")).changed() {
                self.alpha = percent / 100.0;
            }
        });
    }

    fn hex_field(&mut self, ui: &mut Ui, width: f32) {
        let edit = egui::TextEdit::singleline(&mut self.text).font(egui::TextStyle::Monospace).hint_text("#RRGGBB");
        let response = ui
            .add_sized([width, theme::FIELD_H], edit)
            .on_hover_text(t("HEX или rgb(): введите или вставьте (Ctrl+V)", "HEX or rgb(): type or paste (Ctrl+V)"));
        // короткий hex (#RGB, #RGBA) — лишь начало полного при наборе: принимаем его только
        // по завершении ввода, иначе «3A7B» успело бы задать альфу
        let typed = response.changed() && !color_text::is_short_hex(&self.text);
        if typed || response.lost_focus() {
            if let Some(parsed) = color_text::parse(&self.text) {
                self.set_parsed(parsed);
            }
        }
        // вне ввода поле показывает текущий цвет; неверный текст откатывается
        if !response.has_focus() {
            let [r, g, b, _] = self.rgba8();
            self.text = color_text::format_hex([r, g, b, u8::MAX]);
        }
    }

    fn rgb_fields(&mut self, ui: &mut Ui, width: f32) {
        let mut rgb = self.rgba8();
        let mut changed = false;
        let cell = (width - 2.0 * ui.spacing().item_spacing.x) / 3.0;
        for (channel, name) in rgb.iter_mut().zip(["R", "G", "B"]) {
            let field = crate::number::Number::new(channel).range(0..=255).prefix(name).column(cell);
            changed |= ui.add(field).on_hover_text(name).changed();
        }
        if changed {
            self.set_rgb8([rgb[0], rgb[1], rgb[2]]);
        }
    }

    fn hsb_fields(&mut self, ui: &mut Ui, width: f32) {
        let cell = (width - 2.0 * ui.spacing().item_spacing.x) / 3.0;
        let field = |ui: &mut Ui, v: &mut f32, max: f32, k: f32, suffix: &str, tip: &str| {
            let mut shown = *v * k;
            let drag = crate::number::Number::new(&mut shown).range(0.0..=max * k).suffix(suffix).max_decimals(0).column(cell);
            if ui.add(drag).on_hover_text(tip).changed() {
                *v = shown / k;
            }
        };
        field(ui, &mut self.hsb.h, 359.0, 1.0, "°", t("H — тон", "H — hue"));
        field(ui, &mut self.hsb.s, 1.0, 100.0, "%", t("S — насыщенность", "S — saturation"));
        field(ui, &mut self.hsb.b, 1.0, 100.0, "%", t("B — яркость", "B — brightness"));
    }
}

/// Полоса ползунка во всю доступную ширину.
fn track(ui: &mut Ui) -> (Rect, egui::Response) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), TRACK_HEIGHT), Sense::click_and_drag());
    ui.painter().rect_stroke(rect, 0.0, Stroke::new(1.0, theme::p().separator), egui::StrokeKind::Outside);
    (rect, response)
}

/// Ручка ползунка и квадрата: кружок цвета в белом кольце с тёмной каймой.
fn knob(painter: &egui::Painter, center: Pos2, fill: Color32) {
    painter.circle_filled(center, 7.0, Color32::from_black_alpha(90));
    painter.circle_filled(center, 6.0, Color32::WHITE);
    painter.circle_filled(center, 4.0, fill.to_opaque());
}

/// Всплывающее окно цвета рядом с точкой `anchor` (место щелчка): слева от неё в правой
/// половине экрана, справа — в левой. Заголовок `title` с крестиком, поле [`theme::EDGE`].
/// Закрывается крестиком, Esc и щелчком в любом другом месте, кроме случая `keep_open`
/// (включена пипетка). Возвращает содержимое и `false`, если окно надо закрыть.
pub fn popup<R>(ctx: &egui::Context, anchor: Pos2, title: &str, keep_open: bool, add: impl FnOnce(&mut Ui) -> R) -> (R, bool) {
    let screen = ctx.content_rect();
    let (pivot, pos) = if anchor.x > screen.center().x {
        (egui::Align2::RIGHT_TOP, Pos2::new(anchor.x - 18.0, anchor.y - 24.0))
    } else {
        (egui::Align2::LEFT_TOP, Pos2::new(anchor.x + 18.0, anchor.y - 24.0))
    };
    let mut open = true;
    let frame = egui::Frame::popup(&ctx.global_style())
        .inner_margin(egui::Margin::same(theme::EDGE as i8))
        .corner_radius(egui::CornerRadius::same(theme::WINDOW_RADIUS));
    let shown =
        egui::Area::new(egui::Id::unique("uare-color-popup")).order(egui::Order::Foreground).pivot(pivot).fixed_pos(pos).constrain(true).show(ctx, |ui| {
            frame
                .show(ui, |ui| {
                    ui.set_width(WIDTH);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(title).font(theme::title()).color(theme::p().text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icons::button(ui, icons::CLOSE, t("Закрыть (Esc)", "Close (Esc)")).clicked() {
                                open = false;
                            }
                        });
                    });
                    ui.add_space(6.0);
                    add(ui)
                })
                .inner
        });
    let outside = ctx.input(|i| i.pointer.any_pressed() && i.pointer.press_origin().is_some_and(|p| !shown.response.rect.contains(p)));
    if !keep_open && (outside || ctx.input(|i| i.key_pressed(egui::Key::Escape))) {
        open = false;
    }
    (shown.inner, open)
}

/// Открытое окно образца-кнопки ([`edit`]): одно на всё приложение.
#[derive(Clone)]
struct Open {
    owner: egui::Id,
    picker: Picker,
    anchor: Pos2,
    model: ColorModel,
}

fn open_id() -> egui::Id {
    egui::Id::unique("uare-color-edit-open")
}

/// Образец цвета `rgba` (sRGB 0..1); щелчок открывает рядом общее окно цвета, цвет правится
/// на месте — `changed()` у ответа, пока его тянут. Щелчок по образцу — тоже `clicked()`:
/// программа ставит по нему точку отмены, и вся правка в окне — один шаг истории.
/// `opaque` — без прозрачности.
pub fn edit(ui: &mut Ui, rgba: &mut [f32; 4], opaque: bool, enabled: bool) -> egui::Response {
    let size = Vec2::new(crate::widgets::field_box_w(ui), theme::FIELD_H);
    edit_shaped(ui, rgba, opaque, enabled, size, false)
}

/// [`edit_rgb`] круглым маркером диаметра `d` (цвет слоя в списке).
pub fn edit_marker(ui: &mut Ui, rgb: &mut [u8; 3], d: f32) -> egui::Response {
    let mut c = from_rgba8([rgb[0], rgb[1], rgb[2], 255]);
    let r = edit_shaped(ui, &mut c, true, true, Vec2::splat(d), true);
    if r.changed() {
        let [r8, g8, b8, _] = to_rgba8(c);
        *rgb = [r8, g8, b8];
    }
    r
}

fn edit_shaped(ui: &mut Ui, rgba: &mut [f32; 4], opaque: bool, enabled: bool, size: Vec2, round: bool) -> egui::Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, mut response) = ui.allocate_exact_size(size, sense);
    let ctx = ui.ctx().clone();
    let mut open: Option<Open> = ctx.data(|d| d.get_temp(open_id()));
    let mine = open.as_ref().is_some_and(|o| o.owner == response.id);
    let p = theme::p();
    let shown = if enabled { *rgba } else { [rgba[0], rgba[1], rgba[2], rgba[3] * 0.4] };
    let frame = if mine { p.accent } else { p.button_stroke };
    if round {
        ui.painter().circle_filled(rect.center(), size.x / 2.0, color32(shown));
        if mine || response.hovered() {
            ui.painter().circle_stroke(rect.center(), size.x / 2.0 + 1.5, Stroke::new(1.5, if mine { p.accent } else { p.text }));
        }
    } else {
        paint_swatch(ui.painter(), rect, Some(shown), 4.0);
        ui.painter().rect_stroke(rect, 4.0, Stroke::new(1.0, frame), egui::StrokeKind::Outside);
    }
    if !enabled {
        return response;
    }
    response = response.on_hover_text(t("Выбрать цвет…", "Pick a color…"));
    if response.clicked() && !mine {
        let mut picker = Picker::new(Some(*rgba), *rgba);
        picker.opaque = opaque;
        let model = open.as_ref().map_or_else(ColorModel::default, |o| o.model);
        // якорь — край образца, ближний к середине экрана: окно всплывает рядом с ним
        let screen = ctx.content_rect();
        let x = if rect.center().x > screen.center().x { rect.left() } else { rect.right() };
        open = Some(Open { owner: response.id, picker, anchor: Pos2::new(x, rect.center().y), model });
    } else if response.clicked() {
        open = None;
    }
    if let Some(o) = open.as_mut().filter(|o| o.owner == response.id) {
        o.picker.sync(Some(*rgba));
        let (picker, model) = (&mut o.picker, &mut o.model);
        let ((), still) = popup(&ctx, o.anchor, t("Цвет", "Color"), false, |ui| picker.body(ui, model, false));
        if let Some(mut c) = o.picker.take_change() {
            if opaque {
                c[3] = 1.0;
            }
            *rgba = c;
            response.mark_changed();
        }
        // щелчок по самому образцу закрывает окно выше, здесь — только «мимо»
        let on_swatch = ctx.input(|i| i.pointer.press_origin().is_some_and(|p| rect.contains(p)));
        if !still && !on_swatch {
            open = None;
        }
    }
    ctx.data_mut(|d| match open {
        Some(o) => {
            d.insert_temp(open_id(), o);
        }
        None => d.remove::<Open>(open_id()),
    });
    response
}

/// [`edit`] для цвета sRGB 0..255 без прозрачности (`[r, g, b]`).
pub fn edit_rgb(ui: &mut Ui, rgb: &mut [u8; 3]) -> egui::Response {
    let mut c = from_rgba8([rgb[0], rgb[1], rgb[2], 255]);
    let r = edit(ui, &mut c, true, true);
    if r.changed() {
        let [r8, g8, b8, _] = to_rgba8(c);
        *rgb = [r8, g8, b8];
    }
    r
}

/// Точка, где только что щёлкнули: якорь для [`popup`].
#[must_use]
pub fn click_anchor(ctx: &egui::Context) -> Pos2 {
    ctx.input(|i| i.pointer.interact_pos()).unwrap_or_else(|| ctx.content_rect().center())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsb_roundtrip() {
        for rgb in [[1.0, 0.0, 0.0], [0.2, 0.6, 0.4], [0.5, 0.5, 0.5], [0.0, 0.0, 1.0], [0.9, 0.1, 0.7]] {
            let back = Hsb::from_rgb(rgb).to_rgb();
            for (a, b) in rgb.iter().zip(back) {
                assert!((a - b).abs() < 1e-5, "{rgb:?} → {back:?}");
            }
        }
        let red = Hsb::from_rgb([0.82, 0.227, 0.227]);
        assert!(red.h.abs() < 0.5 && (red.s - 0.72).abs() < 0.01);
    }

    #[test]
    fn external_change_reloads_until_user_edits() {
        let mut p = Picker::new(Some([1.0, 0.0, 0.0, 1.0]), [0.0; 4]);
        p.sync(Some([0.0, 0.0, 1.0, 0.5]));
        assert_eq!(p.rgba8(), [0, 0, 255, 128]);
        assert_eq!(p.take_change(), None);
        p.set_parsed(ParsedColor { rgb: [0, 255, 0], alpha: None });
        // правка пользователя не затирается внешним цветом до применения
        p.sync(Some([1.0, 1.0, 1.0, 1.0]));
        assert_eq!(p.rgba8(), [0, 255, 0, 128]);
        let applied = p.take_change().unwrap();
        assert_eq!(to_rgba8(applied), [0, 255, 0, 128]);
        // применённый цвет — уже «увиденный»: повторной загрузки нет
        p.sync(Some(applied));
        assert_eq!(p.take_change(), None);
    }

    #[test]
    fn pasted_alpha_overrides_only_when_present() {
        let mut p = Picker::new(Some([0.0, 0.0, 0.0, 0.25]), [0.0; 4]);
        p.set_parsed(color_text::parse("#FF0000").unwrap());
        assert_eq!(p.rgba8(), [255, 0, 0, 64]);
        p.set_parsed(color_text::parse("#00FF0080").unwrap());
        assert_eq!(p.rgba8(), [0, 255, 0, 128]);
    }
}
