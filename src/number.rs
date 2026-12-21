//! Числовое поле и ползунок — одни на обе программы. В поле только цифры; обозначение оси
//! («X», «W») или единицы («%», «°») — справа от поля в месте постоянной ширины, приглушённым
//! цветом. У поля с осью и единицами справа стоит ось: единицы видны по строке.
//! Поле — подложка `button` без рамки, в фокусе кольцо акцента. Ширина — по сетке полей
//! карточки ([`crate::widgets::fit_fields`]): обозначение и единицы входят в колонку, так что
//! поля соседних строк стоят ровно.

use std::ops::RangeInclusive;

use egui::emath::Numeric;
use egui::{Response, Ui, Widget};

use crate::theme;

type GetSet<'a> = Box<dyn 'a + FnMut(Option<f64>) -> f64>;

/// Промежуток между обозначением, полем и единицами.
const GAP: f32 = 4.0;
/// Место под обозначение справа от поля — постоянной ширины, даже пустое, чтобы колонки всех
/// строк совпадали.
pub const SLOT: f32 = 18.0;
/// Меньше поле не становится.
const MIN_FIELD: f32 = 36.0;

fn get_set<N: Numeric>(value: &mut N) -> GetSet<'_> {
    Box::new(move |v: Option<f64>| {
        if let Some(v) = v {
            *value = N::from_f64(v);
        }
        value.to_f64()
    })
}

/// Подпись в месте постоянной ширины (по левому краю).
fn slot(ui: &mut Ui, text: &str, w: f32) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(w, theme::FIELD_H), egui::Sense::hover());
    if !text.is_empty() {
        ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, text, theme::body(), theme::p().text_weak);
    }
}

/// Числовое поле: `ui.add(Number::new(&mut x).prefix("X").unit("px"))`. Методы — как у
/// `egui::DragValue`; `prefix` и `suffix` можно передавать и со старыми пробелами («W », « px»).
pub struct Number<'a> {
    get_set: GetSet<'a>,
    prefix: String,
    unit: String,
    range: RangeInclusive<f64>,
    clamp: bool,
    speed: f64,
    min_decimals: usize,
    max_decimals: Option<usize>,
    width: Option<f32>,
    column: Option<f32>,
    scale: f64,
}

impl<'a> Number<'a> {
    pub fn new<N: Numeric>(value: &'a mut N) -> Self {
        let integer = N::INTEGRAL;
        Self {
            get_set: get_set(value),
            prefix: String::new(),
            unit: String::new(),
            range: f64::NEG_INFINITY..=f64::INFINITY,
            clamp: true,
            speed: 1.0,
            min_decimals: 0,
            max_decimals: integer.then_some(0),
            width: None,
            column: None,
            scale: 1.0,
        }
    }

    /// Ширина колонки: обозначение, поле и единицы вместе. По умолчанию — сетка полей карточки.
    pub fn column(mut self, w: f32) -> Self {
        self.column = Some(w);
        self
    }

    /// Обозначение перед полем: «X», «W».
    pub fn prefix(mut self, text: impl Into<String>) -> Self {
        self.prefix = text.into().trim().to_owned();
        self
    }

    /// Единицы после поля: «px», «%», «°».
    pub fn unit(mut self, text: impl Into<String>) -> Self {
        self.unit = text.into().trim().to_owned();
        self
    }

    /// То же, что [`Self::unit`] (имя как у `egui::DragValue`).
    pub fn suffix(self, text: impl Into<String>) -> Self {
        self.unit(text)
    }

    pub fn range<N: Numeric>(mut self, range: RangeInclusive<N>) -> Self {
        self.range = range.start().to_f64()..=range.end().to_f64();
        self
    }

    /// `false` — диапазон ограничивает только перетаскивание, ввод может выйти за него.
    pub fn clamp_existing_to_range(mut self, clamp: bool) -> Self {
        self.clamp = clamp;
        self
    }

    pub fn speed(mut self, speed: impl Into<f64>) -> Self {
        self.speed = speed.into();
        self
    }

    pub fn fixed_decimals(mut self, n: usize) -> Self {
        self.min_decimals = n;
        self.max_decimals = Some(n);
        self
    }

    pub fn max_decimals(mut self, n: usize) -> Self {
        self.max_decimals = Some(n);
        self
    }

    pub fn min_decimals(mut self, n: usize) -> Self {
        self.min_decimals = n;
        self
    }

    /// Ширина самого поля (без обозначения и единиц). По умолчанию — по сетке полей.
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }

    /// Доля показывается процентами: 0.5 → «50 %».
    pub fn percent(mut self) -> Self {
        self.scale = 100.0;
        self.unit = "%".to_owned();
        self.max_decimals = Some(0);
        self
    }
}

impl Widget for Number<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        // справа — ось, а если её нет — единицы; место под них постоянное
        let tag = if self.prefix.is_empty() { self.unit.clone() } else { self.prefix.clone() };
        let column = self.column.unwrap_or_else(|| crate::widgets::field_w(ui));
        let field = self.width.unwrap_or(column - SLOT - GAP).max(MIN_FIELD);
        let scale = self.scale;
        let lo = *self.range.start() * scale;
        let hi = *self.range.end() * scale;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            crate::widgets::field_style(ui);
            let gs = &mut self.get_set;
            let mut dv = egui::DragValue::from_get_set(|v| gs(v.map(|v| v / scale)) * scale)
                .range(lo..=hi)
                .clamp_existing_to_range(self.clamp)
                .speed(self.speed * scale.min(10.0))
                .min_decimals(self.min_decimals);
            if let Some(m) = self.max_decimals {
                dv = dv.max_decimals(m);
            }
            digits_only(ui);
            let r = ui.add_sized([field, theme::FIELD_H], dv);
            // все числовые поля кадра: фильтр узнаёт своё поле, даже если фокус пришёл только что
            ui.ctx().data_mut(|d| d.get_temp_mut_or_default::<std::collections::HashSet<egui::Id>>(focus_id()).insert(r.id));
            crate::controls::focus_ring(ui, &r);
            slot(ui, &tag, SLOT);
            r
        })
        .inner
    }
}

fn focus_id() -> egui::Id {
    egui::Id::unique("uare-number-focus")
}

/// Пока числовое поле в фокусе, в него вводятся только цифры, знак и разделитель:
/// буквы и прочее отбрасываются ещё до поля.
fn digits_only(ui: &Ui) {
    let ctx = ui.ctx();
    let Some(focused) = ctx.memory(|m| m.focused()) else { return };
    let ours = ctx.data_mut(|d| d.get_temp_mut_or_default::<std::collections::HashSet<egui::Id>>(focus_id()).contains(&focused));
    if !ours {
        return;
    }
    let keep = |t: &str| t.chars().filter(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-' | '+')).collect::<String>();
    ctx.input_mut(|i| {
        i.events.retain_mut(|e| match e {
            egui::Event::Text(t) | egui::Event::Paste(t) => {
                *t = keep(t);
                !t.is_empty()
            }
            _ => true,
        });
    });
}

/// Ползунок со своим полем значения и единицами: дорожка, справа поле с цифрами и единицы.
/// `ui.add(Slider::new(&mut v, 0.0..=1.0).percent())`.
pub struct Slider<'a> {
    get_set: GetSet<'a>,
    range: RangeInclusive<f64>,
    unit: String,
    decimals: Option<usize>,
    logarithmic: bool,
    clamping: egui::SliderClamping,
    scale: f64,
    width: Option<f32>,
    field: f32,
    lead: f32,
}

impl<'a> Slider<'a> {
    pub fn new<N: Numeric>(value: &'a mut N, range: RangeInclusive<N>) -> Self {
        Self {
            get_set: get_set(value),
            range: range.start().to_f64()..=range.end().to_f64(),
            unit: String::new(),
            decimals: N::INTEGRAL.then_some(0),
            logarithmic: false,
            clamping: egui::SliderClamping::Always,
            scale: 1.0,
            width: None,
            field: 52.0,
            lead: 0.0,
        }
    }

    pub fn unit(mut self, text: impl Into<String>) -> Self {
        self.unit = text.into().trim().to_owned();
        self
    }

    pub fn suffix(self, text: impl Into<String>) -> Self {
        self.unit(text)
    }

    pub fn fixed_decimals(mut self, n: usize) -> Self {
        self.decimals = Some(n);
        self
    }

    pub fn max_decimals(mut self, n: usize) -> Self {
        self.decimals = Some(n);
        self
    }

    pub fn logarithmic(mut self, on: bool) -> Self {
        self.logarithmic = on;
        self
    }

    pub fn clamping(mut self, c: egui::SliderClamping) -> Self {
        self.clamping = c;
        self
    }

    /// Доля показывается процентами: 0.5 → «50 %».
    pub fn percent(mut self) -> Self {
        self.scale = 100.0;
        self.unit = "%".to_owned();
        self.decimals = Some(0);
        self
    }

    /// Ширина дорожки. По умолчанию — по сетке полей: дорожка в первой колонке, поле во второй.
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }

    /// Ширина поля значения при своей ширине дорожки (по умолчанию 52).
    pub fn field_width(mut self, w: f32) -> Self {
        self.field = w;
        self
    }
}

impl Slider<'_> {
    /// По сетке: в первой колонке перед дорожкой уже стоит элемент шириной `w` (круг угла) —
    /// дорожка короче на него и промежуток, поле остаётся во второй колонке.
    #[must_use]
    pub fn lead(mut self, w: f32) -> Self {
        self.lead = w;
        self
    }
}

impl Widget for Slider<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let scale = self.scale;
        // без своей ширины — по сетке полей: дорожка вровень с рамкой поля первой колонки,
        // поле — в начале второй (между ними — слот обозначения и промежуток колонок)
        let (rail, field, between) = match self.width {
            Some(w) => (w, self.field, GAP + 2.0),
            None => {
                let col = crate::widgets::field_w(ui);
                (col - SLOT - GAP - self.lead, col - SLOT - GAP, SLOT + GAP + ui.spacing().item_spacing.x)
            }
        };
        let rail = rail.max(40.0);
        let lo = *self.range.start() * scale;
        let hi = *self.range.end() * scale;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.x = between;
            let gs = &mut self.get_set;
            let s = ui
                .scope(|ui| {
                    crate::controls::slider_style(ui);
                    ui.spacing_mut().slider_width = rail;
                    let mut sl = egui::Slider::from_get_set(lo..=hi, |v| gs(v.map(|v| v / scale)) * scale)
                        .show_value(false)
                        .logarithmic(self.logarithmic)
                        .clamping(self.clamping);
                    if let Some(d) = self.decimals {
                        sl = sl.fixed_decimals(d);
                    }
                    ui.add(sl)
                })
                .inner;
            let gs = &mut self.get_set;
            let clamp = self.clamping == egui::SliderClamping::Always;
            let num = Number {
                get_set: Box::new(gs),
                prefix: String::new(),
                unit: self.unit.clone(),
                range: if clamp { self.range.clone() } else { f64::NEG_INFINITY..=f64::INFINITY },
                clamp,
                speed: (hi - lo).abs() / scale / 200.0,
                min_decimals: 0,
                max_decimals: self.decimals,
                width: Some(field),
                column: None,
                scale,
            };
            let f = ui.add(num);
            s | f
        })
        .inner
    }
}

/// Для тестов программ: строки исходника, где элемент управления egui взят напрямую, а не из
/// `uare-ui` (числовое поле, ползунок, галочка, радиокнопка, выпадающий список). Строки с
/// пометкой `// uare-ui: исключение` пропускаются — например, выпадающий список режимов наложения.
pub fn raw_egui_controls(source: &str) -> Vec<(usize, String)> {
    const RAW: [&str; 8] = ["egui::DragValue", "egui::Slider::", "egui::Slider<", ".checkbox(", "Checkbox::new", "ComboBox::", "radio_value", "RadioButton"];
    source
        .lines()
        .enumerate()
        .filter(|(_, l)| {
            let code = l.split("//").next().unwrap_or("");
            RAW.iter().any(|r| code.contains(r)) && !l.contains("uare-ui: исключение")
        })
        .map(|(i, l)| (i + 1, l.trim().to_owned()))
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn finds_raw_controls_and_skips_exceptions() {
        let src = "ui.add(egui::DragValue::new(&mut x));\nui.checkbox(&mut b, \"\");\negui::ComboBox::from_id_salt(\"b\") // uare-ui: исключение\n// egui::Slider::new в комментарии\nSlider::new(v, r).clamping(egui::SliderClamping::Edits)\n";
        let found = super::raw_egui_controls(src);
        assert_eq!(found.iter().map(|f| f.0).collect::<Vec<_>>(), vec![1, 2]);
    }
}
