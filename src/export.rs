//! Предпросмотр экспорта: то, что будет записано, — до записи.
//!
//! Программа сама рендерит картинки (своим экспортным рендером, в уменьшенном размере)
//! в фоновом потоке через [`Preview::request`]; крейт держит очередь, текстуры и рисует
//! панель: картинка на шахматке, имя и размер файла, лента файлов, если их несколько,
//! и воспроизведение, если файл — последовательность кадров.
//!
//! Запросы объединяются: пока идёт рендер, новые настройки только запоминаются, и
//! после него рисуется последний запрос. Ползунок можно тянуть, не плодя потоков.

use crate::i18n::t;
use crate::{icons, theme};
use egui::{Color32, ColorImage, Rect, Response, RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, Vec2};
use std::sync::mpsc::{self, Receiver};

/// Наибольшая сторона картинки предпросмотра: крупнее в окне не нужно.
pub const PREVIEW_SIDE: u32 = 640;
/// Ширина колонки настроек в окне экспорта.
pub const SETTINGS_W: f32 = 360.0;
/// Она же, когда в ней только поля, тумблеры и списки, без сегментов.
pub const SETTINGS_NARROW_W: f32 = 230.0;
/// Размер панели предпросмотра в окне экспорта.
pub const PREVIEW_SIZE: Vec2 = Vec2::new(480.0, 420.0);

/// Масштаб, с которым картинку стороной `side` рисовать в предпросмотре (не больше 1).
#[must_use]
pub fn preview_scale(side: u32) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let side = side.max(1) as f32;
    (PREVIEW_SIDE as f32 / side).min(1.0)
}

/// Один файл экспорта, отрисованный программой.
pub struct Rendered {
    /// Имя файла (или состояния, слоя), как его увидит пользователь.
    pub name: String,
    /// Настоящий размер файла в пикселях.
    pub size: [u32; 2],
    /// Размер посчитан приблизительно (картинка уменьшалась при рендере).
    pub approx: bool,
    /// Картинка; несколько — последовательность кадров.
    pub frames: Vec<ColorImage>,
    /// Частота кадров последовательности.
    pub fps: f32,
}

/// Результат рендера: файлы или текст ошибки.
pub type Output = Result<Vec<Rendered>, String>;
/// Что рендерить: выполняется в фоновом потоке.
pub type Job = Box<dyn FnOnce() -> Output + Send>;

struct Item {
    name: String,
    size: [u32; 2],
    approx: bool,
    frames: Vec<TextureHandle>,
    fps: f32,
}

/// Состояние панели предпросмотра; живёт столько же, сколько окно экспорта.
pub struct Preview {
    /// Ключ настроек, которые сейчас показаны или рисуются.
    wanted: Option<u64>,
    /// Последний запрос, ждущий, пока освободится поток.
    queued: Option<(u64, Job)>,
    running: Option<(u64, Receiver<Output>)>,
    items: Vec<Item>,
    error: Option<String>,
    selected: usize,
    playing: bool,
    frame: usize,
    clock: f64,
}

impl std::fmt::Debug for Preview {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Preview").field("items", &self.items.len()).field("busy", &self.busy()).finish_non_exhaustive()
    }
}

impl Default for Preview {
    fn default() -> Self {
        Self { wanted: None, queued: None, running: None, items: Vec::new(), error: None, selected: 0, playing: true, frame: 0, clock: 0.0 }
    }
}

impl Preview {
    /// Просит нарисовать предпросмотр для настроек с ключом `key` (хеш всего, от чего
    /// зависит результат). Тот же ключ повторно ничего не делает; `job` вызывается,
    /// только когда ключ новый.
    pub fn request(&mut self, key: u64, job: impl FnOnce() -> Job) {
        if self.wanted == Some(key) {
            return;
        }
        self.wanted = Some(key);
        self.queued = Some((key, job()));
    }

    /// Нарисовать заново при следующем запросе, даже с прежним ключом.
    pub fn invalidate(&mut self) {
        self.wanted = None;
    }

    /// Идёт ли рендер.
    #[must_use]
    pub fn busy(&self) -> bool {
        self.running.is_some() || self.queued.is_some()
    }

    /// Сколько файлов в последнем предпросмотре.
    #[must_use]
    pub fn count(&self) -> usize {
        self.items.len()
    }

    /// Забирает готовый результат и запускает очередной запрос.
    fn poll(&mut self, ctx: &egui::Context) {
        if let Some((key, rx)) = &self.running {
            match rx.try_recv() {
                Ok(result) => {
                    if Some(*key) == self.wanted || self.queued.is_none() {
                        self.accept(ctx, result);
                    }
                    self.running = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.running = None;
                    self.error = Some(t("Не удалось построить предпросмотр", "Preview failed").to_owned());
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if self.running.is_none() {
            if let Some((key, job)) = self.queued.take() {
                let (tx, rx) = mpsc::channel();
                let repaint = ctx.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(job());
                    repaint.request_repaint();
                });
                self.running = Some((key, rx));
            }
        }
        if self.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }

    fn accept(&mut self, ctx: &egui::Context, result: Output) {
        let rendered = match result {
            Ok(r) => {
                self.error = None;
                r
            }
            Err(e) => {
                self.error = Some(e);
                Vec::new()
            }
        };
        // имя выбранного файла сохраняем: сменились настройки, а смотрим тот же слой
        let keep = self.items.get(self.selected).map(|i| i.name.clone());
        self.items = rendered
            .into_iter()
            .enumerate()
            .map(|(i, r)| {
                // мелкие картинки (пиксель-арт) увеличиваются без размытия
                let small = r.size[0].max(r.size[1]) <= 256;
                let opts = if small { TextureOptions::NEAREST } else { TextureOptions::LINEAR };
                let frames = r.frames.into_iter().enumerate().map(|(f, img)| ctx.load_texture(format!("export-preview-{i}-{f}"), img, opts)).collect();
                Item { name: r.name, size: r.size, approx: r.approx, frames, fps: r.fps }
            })
            .collect();
        self.selected = keep.and_then(|n| self.items.iter().position(|i| i.name == n)).unwrap_or(0);
        self.frame = 0;
        self.clock = 0.0;
    }

    /// Панель предпросмотра на всё доступное место.
    pub fn show(&mut self, ui: &mut Ui) {
        self.poll(ui.ctx());
        let pal = theme::p();
        let item_count = self.items.len();
        self.selected = self.selected.min(item_count.saturating_sub(1));

        // сверху — имя файла; справа воспроизведение
        ui.horizontal(|ui| {
            ui.set_min_height(theme::ROW_H);
            let name = self.items.get(self.selected).map(|i| i.name.clone());
            let room = (ui.available_width() - 160.0).max(60.0);
            match name {
                Some(name) => crate::widgets::label_truncated(ui, &name, room, pal.text),
                None => crate::widgets::label_truncated(ui, t("Предпросмотр", "Preview"), room, pal.text_weak),
            };
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.items.get(self.selected).is_some_and(|i| i.frames.len() > 1) {
                    let (icon, hint) =
                        if self.playing { (icons::PAUSE, t("Пауза", "Pause")) } else { (icons::PLAY, t("Воспроизвести", "Play")) };
                    if icons::button(ui, icon, hint).clicked() {
                        self.playing = !self.playing;
                    }
                }
            });
        });

        let strip_h = if item_count > 1 { 66.0 } else { 0.0 };
        let avail = ui.available_size();
        let area = Vec2::new(avail.x, (avail.y - strip_h).max(120.0));
        let (rect, _) = ui.allocate_exact_size(area, Sense::hover());
        ui.painter().rect_filled(rect, 6.0, pal.viewport);
        self.picture(ui, rect.shrink(12.0));
        if self.busy() {
            let r = Rect::from_min_size(rect.right_top() + Vec2::new(-30.0, 8.0), Vec2::splat(20.0));
            // именно `paint_at`: `put` сдвинул бы раскладку, и лента запрыгнула бы на картинку
            egui::Spinner::new().paint_at(ui, r.shrink(2.0));
        }
        if item_count > 1 {
            self.strip(ui);
        }
    }

    fn picture(&mut self, ui: &Ui, rect: Rect) {
        let pal = theme::p();
        let Some(item) = self.items.get(self.selected) else {
            let text = self.error.clone().unwrap_or_else(|| {
                if self.busy() { t("Рисую…", "Rendering…") } else { t("Нечего экспортировать", "Nothing to export") }.to_owned()
            });
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text, theme::body(), pal.text_weak);
            return;
        };
        let n = item.frames.len();
        if n == 0 {
            return;
        }
        if n > 1 && self.playing {
            self.clock += f64::from(ui.input(|i| i.stable_dt).min(0.1));
            let step = 1.0 / f64::from(item.fps.max(1.0));
            while self.clock >= step {
                self.clock -= step;
                self.frame = (self.frame + 1) % n;
            }
            ui.ctx().request_repaint();
        }
        let tex = &item.frames[self.frame.min(n - 1)];
        let image = fit(rect, tex.size_vec2(), item.size);
        checkerboard(ui.painter(), image);
        ui.painter().image(tex.id(), image, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        // граница картинки, чтобы были видны прозрачные края
        ui.painter().rect_stroke(image, 0.0, Stroke::new(1.0, pal.button_stroke), StrokeKind::Outside);
        // настоящий размер файла (и кадр анимации) — плашкой в левом нижнем углу предпросмотра
        let mut badge = format!("{}{} × {} px", if item.approx { "≈ " } else { "" }, item.size[0], item.size[1]);
        if n > 1 {
            badge = format!("{badge}   {} / {n}", self.frame + 1);
        }
        let galley = ui.painter().layout_no_wrap(badge, theme::mono(), pal.text_weak);
        let at = rect.left_bottom() + Vec2::new(-4.0, 4.0);
        let chip = Rect::from_min_size(at - Vec2::new(0.0, galley.size().y + 6.0), galley.size() + Vec2::new(12.0, 6.0));
        ui.painter().rect_filled(chip, 5.0, pal.panel.gamma_multiply(0.92));
        ui.painter().galley(chip.min + Vec2::new(6.0, 3.0), galley, pal.text_weak);
    }

    /// Лента файлов: миниатюры от левого края, щелчок выбирает.
    fn strip(&mut self, ui: &mut Ui) {
        let pal = theme::p();
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            egui::ScrollArea::horizontal().id_salt("export-strip").show(ui, |ui| {
                ui.horizontal(|ui| {
                    let mut pick = None;
                    for (i, item) in self.items.iter().enumerate() {
                        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(50.0), Sense::click());
                        let selected = i == self.selected;
                        ui.painter().rect_filled(
                            rect,
                            6.0,
                            if selected {
                                pal.selection
                            } else if resp.hovered() {
                                pal.button_hover
                            } else {
                                pal.panel
                            },
                        );
                        if let Some(tex) = item.frames.first() {
                            let image = fit(rect.shrink(5.0), tex.size_vec2(), item.size);
                            checkerboard(ui.painter(), image);
                            ui.painter().image(tex.id(), image, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                        }
                        if selected {
                            ui.painter().rect_stroke(rect, 6.0, Stroke::new(1.5, pal.accent), StrokeKind::Inside);
                        }
                        let resp = resp.on_hover_text(format!("{} · {} × {} px", item.name, item.size[0], item.size[1]));
                        if resp.clicked() {
                            pick = Some(i);
                        }
                    }
                    if let Some(i) = pick {
                        self.select(i);
                    }
                });
            });
        });
    }

    fn select(&mut self, i: usize) {
        if i != self.selected {
            self.selected = i;
            self.frame = 0;
            self.clock = 0.0;
        }
    }
}

/// Прямоугольник картинки внутри `area`: по центру, в пропорциях файла `size`.
/// Мелкое увеличивается кратно (пиксель-арт), но не больше чем в 8 раз.
fn fit(area: Rect, tex: Vec2, size: [u32; 2]) -> Rect {
    #[allow(clippy::cast_precision_loss)]
    let real = Vec2::new(size[0].max(1) as f32, size[1].max(1) as f32);
    let aspect = if tex.x > 0.0 && tex.y > 0.0 { tex } else { real };
    let k = (area.width() / aspect.x).min(area.height() / aspect.y);
    // во сколько раз картинка на экране больше настоящей
    let zoom = k * aspect.x / real.x;
    let k = if zoom > 1.0 { k * zoom.floor().min(8.0) / zoom } else { k };
    Rect::from_center_size(area.center(), aspect * k)
}

/// Сторона клетки шахматки, точки экрана.
pub const CHECKER_CELL: f32 = 8.0;
/// Серые шахматки: угловая клетка тёмная, дальше через одну.
pub const CHECKER_DARK: u8 = 214;
pub const CHECKER_LIGHT: u8 = 250;

/// Шахматка под прозрачным: холст, предпросмотр, экспорт. Светлая в обеих темах, как в
/// графических редакторах: её не спутать с цветным фоном, и тёмный рисунок на ней виден.
/// Повторяющаяся текстура 2×2 — один прямоугольник при любом размере и масштабе.
pub fn checkerboard(painter: &egui::Painter, rect: Rect) {
    let ctx = painter.ctx();
    let id = egui::Id::unique("uare-checkerboard");
    let cached: Option<egui::TextureHandle> = ctx.data(|d| d.get_temp(id));
    let texture = cached.unwrap_or_else(|| {
        let (a, b) = (Color32::from_gray(CHECKER_LIGHT), Color32::from_gray(CHECKER_DARK));
        let image = egui::ColorImage::new([2, 2], vec![b, a, a, b]);
        let texture = ctx.load_texture("uare-checkerboard", image, egui::TextureOptions::NEAREST_REPEAT);
        ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
        texture
    });
    // клетки — от левого верхнего угла `rect`; одна текстура — две клетки
    let uv = Rect::from_min_size(egui::Pos2::ZERO, rect.size() / (CHECKER_CELL * 2.0));
    painter.image(texture.id(), rect, uv, Color32::WHITE);
}

/// Вкладка окна экспорта: тип экспорта со своими настройками.
#[derive(Clone, Copy, Debug)]
pub struct Tab<'a> {
    pub label: &'a str,
    /// Недоступная вкладка видна, но не выбирается (например, «Выделенное» без выделения).
    pub enabled: bool,
    /// Что делает вкладка — в «?» заголовка окна; пустая — без «?».
    pub help: &'a str,
}

/// Что нажали в окне.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Кнопка с папкой у строки «Куда»: программа открывает свой диалог выбора.
    Browse,
    Export,
    Cancel,
}

/// Куда пишет активная вкладка.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dest {
    /// Один файл: в строке путь к нему.
    File,
    /// Несколько файлов: в строке папка.
    Folder,
}

/// Общее окно экспорта: заголовок, вкладки сверху, настройки вкладки слева,
/// предпросмотр справа, внизу строка «Куда» и кнопки. Esc — отмена, а при открытом
/// списке закрывает только список. `settings_w` — [`SETTINGS_W`] или [`SETTINGS_NARROW_W`].
#[allow(clippy::too_many_arguments)]
pub fn window(
    ctx: &egui::Context,
    tabs: &[Tab<'_>],
    active: &mut usize,
    dest: &mut String,
    kind: Dest,
    preview: &mut Preview,
    settings_w: f32,
    settings: impl FnOnce(&mut Ui, usize),
) -> Option<Action> {
    let mut action = None;
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !egui::Popup::is_any_open(ctx) {
        action = Some(Action::Cancel);
    }
    let pal = theme::p();
    egui::Modal::new(egui::Id::unique("uare-export-window")).frame(theme::modal_frame(ctx)).show(ctx, |ui| {
        // ширина — по двум колонкам: иначе широкая строка первого кадра распёрла бы окно насовсем
        ui.set_width(settings_w + COLUMNS_GAP + PREVIEW_SIZE.x);
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("Экспорт", "Export")).font(theme::title()).color(pal.text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icons::button(ui, icons::CLOSE, t("Закрыть (Esc)", "Close (Esc)")).clicked() {
                    action = Some(Action::Cancel);
                }
                // что делает вкладка — «?» рядом с крестиком
                if let Some(help) = tabs.get(*active).map(|t| t.help).filter(|h| !h.is_empty()) {
                    crate::controls::help(ui, help);
                }
            });
        });
        ui.add_space(6.0);
        tab_bar(ui, tabs, active);
        ui.add_space(14.0);
        let tab = *active;
        columns(
            ui,
            settings_w,
            |ui| {
                // настройки — вровень с картинкой предпросмотра, а не с её подписью сверху
                ui.add_space(theme::ROW_H + ui.spacing().item_spacing.y);
                // числовые поля — шириной 66 и место под единицы
                let grid = crate::widgets::field_w(ui);
                ui.ctx().data_mut(|d| d.insert_temp(crate::widgets::field_w_key(), VALUE_COL));
                settings_column(ui, |ui| settings(ui, tab));
                ui.ctx().data_mut(|d| d.insert_temp(crate::widgets::field_w_key(), grid));
            },
            |ui| preview.show(ui),
        );
        ui.add_space(12.0);
        if let Some(a) = footer(ui, dest, kind) {
            action = Some(a);
        }
    });
    action
}

/// Вкладки типов экспорта — сегменты по центру окна.
fn tab_bar(ui: &mut Ui, tabs: &[Tab<'_>], active: &mut usize) {
    let opts: Vec<(usize, &str, bool)> = tabs.iter().enumerate().map(|(i, t)| (i, t.label, t.enabled)).collect();
    ui.vertical_centered(|ui| crate::controls::segmented_with(ui, active, &opts));
}

/// Строка «Куда» (путь к файлу или папке и кнопка выбора) и кнопки «Отмена» / «Экспорт».
fn footer(ui: &mut Ui, dest: &mut String, kind: Dest) -> Option<Action> {
    let pal = theme::p();
    let mut action = None;
    ui.horizontal(|ui| {
        let label = match kind {
            Dest::File => t("Файл", "File"),
            Dest::Folder => t("Папка", "Folder"),
        };
        // подпись — по левому краю, вровень с подписями настроек
        let (rect, _) = ui.allocate_exact_size(Vec2::new(56.0, theme::ROW_H), Sense::hover());
        ui.painter().text(rect.left_center(), egui::Align2::LEFT_CENTER, label, theme::body(), pal.text_weak);
        let hint = match kind {
            Dest::File => t("путь к файлу", "path to the file"),
            Dest::Folder => t("путь к папке", "path to the folder"),
        };
        let buttons = 220.0;
        let w = (ui.available_width() - buttons).max(160.0);
        ui.add_sized([w, theme::FIELD_H], egui::TextEdit::singleline(dest).hint_text(hint));
        let browse = match kind {
            Dest::File => t("Выбрать файл…", "Choose a file…"),
            Dest::Folder => t("Выбрать папку…", "Choose a folder…"),
        };
        if icons::button(ui, icons::FOLDER_OPEN, browse).clicked() {
            action = Some(Action::Browse);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let export = egui::Button::new(RichText::new(t("Экспорт", "Export")).color(Color32::WHITE)).fill(pal.accent);
            if ui.add_enabled(!dest.trim().is_empty(), export).on_disabled_hover_text(t("Укажите, куда записать", "Choose where to write")).clicked()
            {
                action = Some(Action::Export);
            }
            if ui.button(t("Отмена", "Cancel")).clicked() {
                action = Some(Action::Cancel);
            }
        });
    });
    action
}

fn label_col_id() -> egui::Id {
    egui::Id::unique("uare-export-label-col")
}

fn label_max_id() -> egui::Id {
    egui::Id::unique("uare-export-label-max")
}

/// Строка настроек окна экспорта: подпись слева цветом `text`, значение — сразу за колонкой
/// подписей (по самой длинной подписи вкладки), так что поля, тумблеры и сегменты стоят на
/// одной вертикали и не отрываются от текста. Не помещается — встаёт вплотную к своей подписи.
pub fn setting<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    let col: f32 = ui.ctx().data(|d| d.get_temp(label_col_id())).unwrap_or(theme::LABEL_W);
    let color = if ui.is_enabled() { theme::p().text } else { theme::p().text_weak };
    let text_w = ui.painter().layout_no_wrap(label.to_owned(), theme::body(), color).size().x;
    ui.ctx().data_mut(|d| {
        let m: f32 = d.get_temp(label_max_id()).unwrap_or(0.0);
        d.insert_temp(label_max_id(), m.max(text_w));
    });
    let width_id = egui::Id::unique("uare-export-setting-w").with(label);
    let content_w: f32 = ui.ctx().data(|d| d.get_temp(width_id)).unwrap_or(0.0);
    ui.horizontal(|ui| {
        ui.set_min_height(theme::ROW_H);
        let gap = ui.spacing().item_spacing.x;
        let own = text_w + 12.0;
        let w = if col + gap + content_w <= ui.available_width() { col } else { own };
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, theme::ROW_H), Sense::hover());
        crate::widgets::truncated(ui, &resp, rect, label, theme::body(), color);
        let start = ui.cursor().left();
        let r = add(ui);
        let used = ui.min_rect().right() - start;
        if (used - content_w).abs() > 0.5 {
            ui.ctx().data_mut(|d| d.insert_temp(width_id, used));
            ui.ctx().request_repaint();
        }
        r
    })
    .inner
}

/// То же, что [`setting`] (сегменты встают в ту же колонку).
pub fn setting_wide<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    setting(ui, label, add)
}

/// Выпадающий список в колонке значений, шириной в неё.
pub fn setting_select<T: PartialEq + Copy>(ui: &mut Ui, label: &str, value: &mut T, options: &[(T, &str)]) -> Response {
    setting(ui, label, |ui| crate::controls::select(ui, label, value, options, VALUE_COL))
}

/// Тумблер в колонке значений.
pub fn setting_switch(ui: &mut Ui, label: &str, on: &mut bool) -> Response {
    ui.push_id(("setting-switch", label), |ui| setting(ui, label, |ui| crate::controls::switch(ui, on))).inner
}

/// Колонка подписей настроек: по самой длинной подписи прошлого кадра, не уже `LABEL_W`.
fn settings_column(ui: &mut Ui, settings: impl FnOnce(&mut Ui)) {
    ui.ctx().data_mut(|d| d.insert_temp(label_max_id(), 0.0f32));
    settings(ui);
    let max: f32 = ui.ctx().data(|d| d.get_temp(label_max_id())).unwrap_or(0.0);
    let col = (max + 20.0).max(theme::LABEL_W).ceil();
    let was: f32 = ui.ctx().data(|d| d.get_temp(label_col_id())).unwrap_or(theme::LABEL_W);
    if (col - was).abs() > 0.5 {
        ui.ctx().data_mut(|d| d.insert_temp(label_col_id(), col));
        ui.ctx().request_repaint();
    }
}

/// Числовое поле окна экспорта: 66 и место под единицы.
const VALUE_COL: f32 = 66.0 + crate::number::SLOT + 4.0;

/// Просвет между настройками и предпросмотром.
const COLUMNS_GAP: f32 = 32.0;

/// Окно экспорта в две колонки: слева настройки шириной `settings_w`, справа предпросмотр.
pub fn columns(ui: &mut Ui, settings_w: f32, settings: impl FnOnce(&mut Ui), preview: impl FnOnce(&mut Ui)) {
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(settings_w);
            settings(ui);
        });
        ui.add_space(COLUMNS_GAP - ui.spacing().item_spacing.x);
        ui.allocate_ui_with_layout(PREVIEW_SIZE, egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_min_size(PREVIEW_SIZE);
            preview(ui);
        });
    });
}

/// Хеш настроек для [`Preview::request`].
#[must_use]
pub fn key(parts: &impl std::hash::Hash) -> u64 {
    use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
    BuildHasherDefault::<DefaultHasher>::default().hash_one(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_never_enlarges() {
        assert!((preview_scale(100) - 1.0).abs() < f32::EPSILON);
        assert!((preview_scale(1280) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn small_pictures_zoom_by_whole_steps() {
        let area = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(400.0, 300.0));
        let r = fit(area, Vec2::new(64.0, 64.0), [64, 64]);
        // 300/64 = 4.69 → кратно 4
        assert!((r.width() - 256.0).abs() < 0.01);
        let big = fit(area, Vec2::new(640.0, 360.0), [1920, 1080]);
        assert!((big.width() - 400.0).abs() < 0.01);
    }

    #[test]
    fn same_key_requests_once() {
        let mut p = Preview::default();
        let mut calls = 0;
        for _ in 0..3 {
            p.request(7, || {
                calls += 1;
                Box::new(|| Ok(Vec::new()))
            });
        }
        assert_eq!(calls, 1);
        assert!(p.busy());
    }

    /// Индикатор рендера не сдвигает раскладку: лента файлов стоит под картинкой и пока он крутится.
    #[test]
    fn strip_stays_in_place_while_busy() {
        let ctx = egui::Context::default();
        theme::apply(&ctx, false);
        let file =
            |name: &str| Rendered { name: name.to_owned(), size: [8, 8], approx: false, frames: vec![ColorImage::filled([8, 8], Color32::RED)], fps: 0.0 };
        let mut preview = Preview::default();
        preview.accept(&ctx, Ok(vec![file("a.png"), file("b.png")]));
        let bottom = |preview: &mut Preview| {
            let mut y = 0.0;
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                ui.allocate_ui(PREVIEW_SIZE, |ui| {
                    preview.show(ui);
                    y = ui.cursor().top();
                });
            });
            out.textures_delta.clear();
            y
        };
        let idle = bottom(&mut preview);
        let (_tx, rx) = mpsc::channel();
        preview.running = Some((1, rx));
        assert!(preview.busy());
        assert!((bottom(&mut preview) - idle).abs() < 0.5);
    }
}
