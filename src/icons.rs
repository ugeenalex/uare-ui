//! Общие иконки Tabler Icons — Paweł Kuna, MIT (https://github.com/tabler/tabler-icons), лицензия в
//! `assets/icons/LICENSE`. Обводка белая — иконка тонируется цветом текста. Иконки, нужные одной
//! программе, остаются в ней, но берутся из того же набора.

use egui::{Image, ImageSource, Response, Ui};

pub const HOME: ImageSource<'static> = egui::include_image!("../assets/icons/focus-centered.svg");
pub const ROTATE_CW: ImageSource<'static> = egui::include_image!("../assets/icons/rotate-clockwise.svg");
pub const ROTATE_CCW: ImageSource<'static> = egui::include_image!("../assets/icons/rotate.svg");
pub const CHEVRON_RIGHT: ImageSource<'static> = egui::include_image!("../assets/icons/chevron-right.svg");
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
pub const EYEDROPPER: ImageSource<'static> = egui::include_image!("../assets/icons/color-picker.svg");
pub const HELP: ImageSource<'static> = egui::include_image!("../assets/icons/help.svg");
pub const MINIMIZE: ImageSource<'static> = egui::include_image!("../assets/icons/arrows-minimize.svg");
pub const SIDEBAR_LEFT: ImageSource<'static> = egui::include_image!("../assets/icons/layout-sidebar-left.svg");
pub const SIDEBAR_RIGHT: ImageSource<'static> = egui::include_image!("../assets/icons/layout-sidebar-right.svg");
pub const BOTTOMBAR: ImageSource<'static> = egui::include_image!("../assets/icons/layout-bottombar.svg");
pub const MAGNET: ImageSource<'static> = egui::include_image!("../assets/icons/magnet.svg");
pub const ADJUSTMENTS: ImageSource<'static> = egui::include_image!("../assets/icons/adjustments.svg");
pub const ALIGN: ImageSource<'static> = egui::include_image!("../assets/icons/layout-align-left.svg");
pub const TEXTURE: ImageSource<'static> = egui::include_image!("../assets/icons/texture.svg");
pub const BEND: ImageSource<'static> = egui::include_image!("../assets/icons/bend.svg");
/// Значки easing — как на ключах таймлайна: Linear, Ease In, Ease Out, Ease In-Out, Step.
pub const EASE_LINEAR: ImageSource<'static> = egui::include_image!("../assets/icons/ease-linear.svg");
pub const EASE_IN: ImageSource<'static> = egui::include_image!("../assets/icons/ease-in.svg");
pub const EASE_OUT: ImageSource<'static> = egui::include_image!("../assets/icons/ease-out.svg");
pub const EASE_IN_OUT: ImageSource<'static> = egui::include_image!("../assets/icons/ease-in-out.svg");
pub const EASE_STEP: ImageSource<'static> = egui::include_image!("../assets/icons/ease-step.svg");
pub const REPLACE: ImageSource<'static> = egui::include_image!("../assets/icons/replace.svg");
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

/// Кнопка-иконка с подсказкой: без рамки, подложка появляется под курсором.
pub fn button(ui: &mut Ui, src: ImageSource<'static>, hint: &str) -> Response {
    let img = image(src, ui);
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(5.0, 5.0);
        ui.add(egui::Button::image(img).frame_when_inactive(false).min_size(egui::vec2(26.0, 26.0)))
    })
    .inner
    .on_hover_text(hint)
}

/// Кнопка-иконка с подписью.
pub fn button_text(ui: &mut Ui, src: ImageSource<'static>, text: &str) -> Response {
    let img = image(src, ui);
    ui.add(egui::Button::image_and_text(img, text))
}

/// Переключатель-иконка: включённый — значок цвета акцента на подложке `selection`.
pub fn toggle(ui: &mut Ui, on: &mut bool, src: ImageSource<'static>, hint: &str) -> Response {
    let r = toggle_button(ui, *on, src, hint);
    if r.clicked() {
        *on = !*on;
    }
    r
}

/// То же, что [`toggle`], но состояние меняет вызывающий.
pub fn toggle_button(ui: &mut Ui, on: bool, src: ImageSource<'static>, hint: &str) -> Response {
    let tint = if on { crate::theme::p().accent } else { ui.visuals().text_color() };
    let img = Image::new(src).fit_to_exact_size(egui::vec2(16.0, 16.0)).tint(tint);
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(5.0, 5.0);
        ui.add(egui::Button::image(img).selected(on).frame_when_inactive(on).min_size(egui::vec2(26.0, 26.0)))
    })
    .inner
    .on_hover_text(hint)
}
