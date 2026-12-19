//! Общие иконки Tabler Icons — Paweł Kuna, MIT (https://github.com/tabler/tabler-icons), лицензия в
//! `assets/icons/LICENSE`. Обводка белая — иконка тонируется цветом текста. Иконки, нужные одной
//! программе, остаются в ней, но берутся из того же набора.

use egui::{Image, ImageSource, Response, Ui};

pub const CHEVRON_RIGHT: ImageSource<'static> = egui::include_image!("../assets/icons/chevron-right.svg");
pub const CHEVRON_LEFT: ImageSource<'static> = egui::include_image!("../assets/icons/chevron-left.svg");
pub const CHEVRON_DOWN: ImageSource<'static> = egui::include_image!("../assets/icons/chevron-down.svg");
pub const CHEVRON_UP: ImageSource<'static> = egui::include_image!("../assets/icons/chevron-up.svg");
pub const CLOSE: ImageSource<'static> = egui::include_image!("../assets/icons/x.svg");
pub const PLUS: ImageSource<'static> = egui::include_image!("../assets/icons/plus.svg");
pub const EYE: ImageSource<'static> = egui::include_image!("../assets/icons/eye.svg");
pub const EYE_OFF: ImageSource<'static> = egui::include_image!("../assets/icons/eye-off.svg");
pub const LOCK: ImageSource<'static> = egui::include_image!("../assets/icons/lock.svg");
pub const LOCK_OPEN: ImageSource<'static> = egui::include_image!("../assets/icons/lock-open.svg");
pub const FOLDER: ImageSource<'static> = egui::include_image!("../assets/icons/folder.svg");
pub const FOLDER_OPEN: ImageSource<'static> = egui::include_image!("../assets/icons/folder-open.svg");
pub const IMAGE: ImageSource<'static> = egui::include_image!("../assets/icons/photo.svg");
pub const TRASH: ImageSource<'static> = egui::include_image!("../assets/icons/trash.svg");
pub const DUPLICATE: ImageSource<'static> = egui::include_image!("../assets/icons/copy-plus.svg");
pub const MASK: ImageSource<'static> = egui::include_image!("../assets/icons/mask.svg");
pub const FILE: ImageSource<'static> = egui::include_image!("../assets/icons/file.svg");
pub const SWAP: ImageSource<'static> = egui::include_image!("../assets/icons/arrows-exchange.svg");
pub const PLAY: ImageSource<'static> = egui::include_image!("../assets/icons/player-play.svg");
pub const PAUSE: ImageSource<'static> = egui::include_image!("../assets/icons/player-pause.svg");
pub const ARROW_UP: ImageSource<'static> = egui::include_image!("../assets/icons/arrow-up.svg");
pub const ARROW_DOWN: ImageSource<'static> = egui::include_image!("../assets/icons/arrow-down.svg");
pub const ARROW_LEFT: ImageSource<'static> = egui::include_image!("../assets/icons/arrow-left.svg");
pub const ARROW_RIGHT: ImageSource<'static> = egui::include_image!("../assets/icons/arrow-right.svg");

/// Иконка 16×16 цветом текста.
pub fn image(src: ImageSource<'static>, ui: &Ui) -> Image<'static> {
    Image::new(src).fit_to_exact_size(egui::vec2(16.0, 16.0)).tint(ui.visuals().text_color())
}

/// Кнопка-иконка с подсказкой.
pub fn button(ui: &mut Ui, src: ImageSource<'static>, hint: &str) -> Response {
    let img = image(src, ui);
    ui.add(egui::Button::image(img)).on_hover_text(hint)
}

/// Кнопка-иконка с подписью.
pub fn button_text(ui: &mut Ui, src: ImageSource<'static>, text: &str) -> Response {
    let img = image(src, ui);
    ui.add(egui::Button::image_and_text(img, text))
}

/// Переключатель-иконка: во включённом состоянии подсвечен `selection`.
pub fn toggle(ui: &mut Ui, on: &mut bool, src: ImageSource<'static>, hint: &str) -> Response {
    let img = image(src, ui);
    let r = ui.add(egui::Button::image(img).selected(*on)).on_hover_text(hint);
    if r.clicked() {
        *on = !*on;
    }
    r
}
