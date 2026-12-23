//! Стартовый экран: размер нового файла (пресеты и свой), недавние файлы, «Открыть…».
//!
//! Показывается при запуске без файлов, по «Файл → Новый…» (Ctrl+N) и когда закрыта последняя
//! вкладка. Сам экран ничего не создаёт: он возвращает [`StartAction`], а программа выполняет его.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use egui::{Align, Color32, CornerRadius, ImageSource, Layout, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::i18n::{lang, t, Lang};
use crate::{icons, theme, widgets};

/// Размер холста с названием на двух языках.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preset {
    pub ru: &'static str,
    pub en: &'static str,
    pub width: u32,
    pub height: u32,
}

/// Группа пресетов («Мобильные», «Видео»…).
#[derive(Clone, Copy, Debug)]
pub struct Group {
    pub ru: &'static str,
    pub en: &'static str,
    pub presets: &'static [Preset],
}

const fn p(ru: &'static str, en: &'static str, width: u32, height: u32) -> Preset {
    Preset { ru, en, width, height }
}

/// Общие пресеты обеих программ; свои группы программа ставит перед ними.
pub const COMMON: &[Group] = &[
    Group {
        ru: "Мобильные",
        en: "Mobile",
        presets: &[
            p("Телефон", "Phone", 1080, 1920),
            p("Телефон HD", "Phone HD", 720, 1280),
            p("Телефон гориз.", "Phone landscape", 1920, 1080),
            p("Планшет", "Tablet", 1536, 2048),
            p("Планшет гориз.", "Tablet landscape", 2048, 1536),
        ],
    },
    Group {
        ru: "Десктоп",
        en: "Desktop",
        presets: &[p("Ноутбук", "Laptop", 1366, 768), p("Десктоп", "Desktop", 1440, 900), p("Full HD", "Full HD", 1920, 1080), p("QHD", "QHD", 2560, 1440)],
    },
    Group {
        ru: "Видео",
        en: "Video",
        presets: &[
            p("HD 720p", "HD 720p", 1280, 720),
            p("Full HD 1080p", "Full HD 1080p", 1920, 1080),
            p("2K", "2K", 2560, 1440),
            p("4K UHD", "4K UHD", 3840, 2160),
        ],
    },
];

/// Самый большой размер холста, который можно задать.
pub const MAX_SIZE: u32 = 16384;

/// Что пользователь выбрал на стартовом экране.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartAction {
    /// Новый файл с холстом такого размера.
    Create { width: u32, height: u32 },
    /// Открыть файл из списка недавних.
    Open(PathBuf),
    /// Открыть файл через диалог.
    Browse,
    /// Очистить список недавних.
    ClearRecent,
    /// Закрыть экран и вернуться к открытым вкладкам.
    Close,
}

/// Что показать: имя и иконка программы, свои группы пресетов, недавние файлы.
pub struct StartView<'a> {
    pub app_name: &'a str,
    pub icon: ImageSource<'a>,
    /// Группы программы — перед общими ([`COMMON`]).
    pub groups: &'a [Group],
    pub recent: &'a [PathBuf],
    /// Есть открытые вкладки: экран можно закрыть (Esc, «Отмена»).
    pub can_close: bool,
}

/// Состояние экрана: выбранный размер.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartScreen {
    pub width: u32,
    pub height: u32,
}

impl StartScreen {
    /// Экран с размером по умолчанию (обычно — последний созданный).
    #[must_use]
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// Рисует экран на всю `ui`.
    pub fn show(&mut self, ui: &mut Ui, view: &StartView<'_>) -> Option<StartAction> {
        let mut action = None;
        if view.can_close && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            action = Some(StartAction::Close);
        }
        let pal = theme::p();
        egui::Frame::new().fill(pal.viewport).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let width = ui.available_width().min(1060.0);
                let side = ((ui.available_width() - width) * 0.5).max(16.0);
                ui.horizontal(|ui| {
                    ui.add_space(side);
                    ui.vertical(|ui| {
                        ui.set_width(width - 32.0);
                        ui.add_space(20.0);
                        self.header(ui, view);
                        ui.add_space(14.0);
                        for g in view.groups.iter().chain(COMMON) {
                            if let Some(a) = self.group(ui, g) {
                                action = Some(a);
                            }
                        }
                        ui.add_space(6.0);
                        if let Some(a) = self.size_row(ui, view.can_close) {
                            action = Some(a);
                        }
                        ui.add_space(20.0);
                        if let Some(a) = recent(ui, view.recent) {
                            action = Some(a);
                        }
                        ui.add_space(28.0);
                    });
                });
            });
        });
        action
    }

    fn header(&self, ui: &mut Ui, view: &StartView<'_>) {
        let pal = theme::p();
        ui.horizontal(|ui| {
            ui.add(egui::Image::new(view.icon.clone()).fit_to_exact_size(Vec2::splat(48.0)));
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.add_space(4.0);
                ui.label(RichText::new(view.app_name).font(theme::title()).color(pal.text));
                ui.label(RichText::new(t("Новый файл: выберите размер рабочей области", "New file: choose the canvas size")).color(pal.text_weak));
            });
        });
    }

    fn group(&mut self, ui: &mut Ui, g: &Group) -> Option<StartAction> {
        let pal = theme::p();
        let mut action = None;
        ui.label(RichText::new(name(g.ru, g.en)).color(pal.text_weak));
        ui.add_space(1.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(8.0);
            for preset in g.presets {
                let selected = self.width == preset.width && self.height == preset.height;
                let resp = card(ui, preset, selected);
                if resp.clicked() {
                    (self.width, self.height) = (preset.width, preset.height);
                }
                if resp.double_clicked() {
                    action = Some(StartAction::Create { width: preset.width, height: preset.height });
                }
            }
        });
        ui.add_space(8.0);
        action
    }

    fn size_row(&mut self, ui: &mut Ui, can_close: bool) -> Option<StartAction> {
        let mut action = None;
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("Свой размер", "Custom size")).color(theme::p().text_weak));
            ui.add_space(8.0);
            let mut w = self.width as f32;
            let mut h = self.height as f32;
            widgets::num_w(ui, &mut w, "W", " px", 1.0, 0, 96.0);
            widgets::num_w(ui, &mut h, "H", " px", 1.0, 0, 96.0);
            // размер — целые пиксели в разумных пределах
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let clamp = |v: f32| (v.round().max(1.0) as u32).min(MAX_SIZE);
            (self.width, self.height) = (clamp(w), clamp(h));
            if icons::button(ui, icons::SWAP, t("Поменять ширину и высоту", "Swap width and height")).clicked() {
                (self.width, self.height) = (self.height, self.width);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let create = egui::Button::new(RichText::new(t("Создать", "Create")).color(Color32::WHITE)).fill(theme::p().accent);
                if ui.add(create).clicked() {
                    action = Some(StartAction::Create { width: self.width, height: self.height });
                }
                if can_close && ui.button(t("Отмена", "Cancel")).on_hover_text(t("Вернуться к вкладкам (Esc)", "Back to tabs (Esc)")).clicked()
                {
                    action = Some(StartAction::Close);
                }
            });
        });
        action
    }
}

fn name(ru: &'static str, en: &'static str) -> &'static str {
    if lang() == Lang::En {
        en
    } else {
        ru
    }
}

/// Карточка пресета: слева прямоугольник в пропорциях холста, справа название и размер.
/// Компактная, чтобы все группы и недавние файлы помещались в обычное окно без прокрутки.
fn card(ui: &mut Ui, preset: &Preset, selected: bool) -> egui::Response {
    const SIZE: Vec2 = Vec2::new(160.0, 52.0);
    const THUMB: f32 = 30.0;
    let pal = theme::p();
    let (rect, resp) = ui.allocate_exact_size(SIZE, Sense::click());
    let resp = resp.on_hover_text(t("Двойной щелчок — сразу создать", "Double-click to create"));
    let painter = ui.painter();
    let fill = if selected {
        pal.selection
    } else if resp.hovered() {
        pal.button_hover
    } else {
        pal.panel
    };
    painter.rect_filled(rect, 6.0, fill);
    if selected {
        painter.rect_stroke(rect, 6.0, Stroke::new(1.5, pal.accent), StrokeKind::Inside);
    }
    let (w, h) = (preset.width as f32, preset.height as f32);
    let k = THUMB / w.max(h);
    let thumb = Rect::from_center_size(egui::pos2(rect.left() + 8.0 + THUMB * 0.5, rect.center().y), Vec2::new(w * k, h * k).max(Vec2::splat(4.0)));
    painter.rect(thumb, CornerRadius::same(2), pal.field, Stroke::new(1.0, if selected { pal.accent } else { pal.button_stroke }), StrokeKind::Inside);
    let x = rect.left() + 16.0 + THUMB;
    painter.text(egui::pos2(x, rect.center().y - 9.0), egui::Align2::LEFT_CENTER, name(preset.ru, preset.en), theme::body(), pal.text);
    painter.text(
        egui::pos2(x, rect.center().y + 9.0),
        egui::Align2::LEFT_CENTER,
        format!("{} × {}", preset.width, preset.height),
        theme::mono(),
        pal.text_weak,
    );
    resp
}

/// Недавние файлы: имя, папка, дата изменения; «Открыть…» и «Очистить список».
fn recent(ui: &mut Ui, files: &[PathBuf]) -> Option<StartAction> {
    let pal = theme::p();
    let mut action = None;
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("Недавние файлы", "Recent files")).font(theme::title()).color(pal.text_weak));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icons::button_text(ui, icons::FOLDER_OPEN, t("Открыть…", "Open…")).on_hover_text("Ctrl+O").clicked() {
                action = Some(StartAction::Browse);
            }
            if !files.is_empty() && ui.button(t("Очистить список", "Clear list")).clicked() {
                action = Some(StartAction::ClearRecent);
            }
        });
    });
    ui.add_space(4.0);
    if files.is_empty() {
        ui.label(RichText::new(t("Здесь появятся открытые и сохранённые файлы", "Files you open and save will appear here")).color(pal.text_weak));
        return action;
    }
    egui::Frame::new().fill(pal.panel).corner_radius(6.0).inner_margin(4.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        for path in files {
            if recent_row(ui, path).clicked() {
                action = Some(StartAction::Open(path.clone()));
            }
        }
    });
    action
}

fn recent_row(ui: &mut Ui, path: &Path) -> egui::Response {
    let pal = theme::p();
    let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let exists = modified.is_some();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), theme::LAYER_H), if exists { Sense::click() } else { Sense::hover() });
    let painter = ui.painter();
    if exists && resp.hovered() {
        painter.rect_filled(rect, 4.0, pal.row_hover);
    }
    let (text, weak) = if exists { (pal.text, pal.text_weak) } else { (pal.text_weak.gamma_multiply(0.6), pal.text_weak.gamma_multiply(0.6)) };
    let icon = Rect::from_center_size(egui::pos2(rect.left() + 20.0, rect.center().y), Vec2::splat(16.0));
    egui::Image::new(icons::FILE).tint(weak).paint_at(ui, icon);
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let galley = painter.layout_no_wrap(name, theme::body(), text);
    let name_w = galley.size().x;
    painter.galley(egui::pos2(rect.left() + 36.0, rect.center().y - galley.size().y * 0.5), galley, text);
    let date = modified.map_or_else(|| t("файла нет", "file missing").to_owned(), format_time);
    let date_rect = painter.text(egui::pos2(rect.right() - 10.0, rect.center().y), egui::Align2::RIGHT_CENTER, date, theme::body(), weak);
    // папка — между именем и датой, обрезается слева
    let dir = path.parent().map(|d| d.display().to_string()).unwrap_or_default();
    let left = rect.left() + 36.0 + name_w + 16.0;
    let room = Rect::from_min_max(egui::pos2(left, rect.top()), egui::pos2(date_rect.left() - 16.0, rect.bottom()));
    if room.width() > 40.0 {
        let max_chars = (room.width() / 7.0) as usize;
        let dir = match dir.char_indices().rev().nth(max_chars.saturating_sub(1)) {
            Some((i, _)) if i > 0 => format!("…{}", &dir[i..]),
            _ => dir,
        };
        ui.painter_at(room).text(egui::pos2(room.left(), rect.center().y), egui::Align2::LEFT_CENTER, dir, theme::body(), weak);
    }
    resp.on_hover_text(path.display().to_string())
}

/// Когда файл менялся: «5 мин назад», «3 ч назад», «2 дн. назад», дальше — дата.
/// Часовой пояс std не знает, поэтому без часов там, где нужна местная дата.
pub(crate) fn format_time(time: SystemTime) -> String {
    let ago = SystemTime::now().duration_since(time).map_or(0, |d| d.as_secs());
    match ago {
        0..60 => t("только что", "just now").to_owned(),
        60..3600 => format!("{} {}", ago / 60, t("мин назад", "min ago")),
        3600..86_400 => format!("{} {}", ago / 3600, t("ч назад", "h ago")),
        86_400..604_800 => format!("{} {}", ago / 86_400, t("дн. назад", "d ago")),
        _ => {
            let secs = time.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let (y, m, d) = civil_from_days((secs / 86_400).try_into().unwrap_or(0));
            format!("{d:02}.{m:02}.{y}")
        }
    }
}

/// Дни от 1970-01-01 → (год, месяц, день); алгоритм Говарда Хиннанта.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_806), (2026, 12, 19));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
    }

    #[test]
    fn presets_are_sane() {
        for g in COMMON {
            for p in g.presets {
                assert!(p.width > 0 && p.height > 0 && p.width <= MAX_SIZE && p.height <= MAX_SIZE, "{}", p.ru);
            }
        }
    }
}
