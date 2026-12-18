//! Общее управление холстом мышью (UKeyAnimate и UDrawThis):
//! - колесо — масштаб вокруг курсора (так же Ctrl+колесо и щипок на тачпаде);
//! - горизонтальная прокрутка (Shift+колесо, тачпад) — сдвиг по горизонтали;
//! - зажатое колесо (средняя кнопка) — рука: холст двигается за курсором;
//! - пробел + левая кнопка — тоже рука.

use egui::{Context, PointerButton, Response, Vec2};

/// Множитель масштаба на одно деление колеса (≈ 50 пикселей прокрутки).
const WHEEL_SPEED: f32 = 0.0015;

/// Что пользователь сделал с холстом в этом кадре.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraInput {
    /// Во сколько раз изменить масштаб (1 — без изменений), вокруг [`Self::anchor`].
    pub zoom: f32,
    /// Точка экрана, которая остаётся на месте при масштабе (курсор).
    pub anchor: Option<egui::Pos2>,
    /// Сдвиг холста в экранных пикселях.
    pub pan: Vec2,
    /// Идёт перетаскивание рукой.
    pub grabbing: bool,
}

impl CameraInput {
    pub const NONE: Self = Self { zoom: 1.0, anchor: None, pan: Vec2::ZERO, grabbing: false };
}

/// Масштаб колесом за кадр: вертикальная прокрутка плюс Ctrl+колесо и щипок (их egui отдаёт как `zoom_delta`).
pub fn wheel_zoom(ctx: &Context) -> f32 {
    ctx.input(|i| (i.smooth_scroll_delta.y * WHEEL_SPEED).exp() * i.zoom_delta())
}

/// Горизонтальная прокрутка за кадр — сдвиг холста.
pub fn wheel_pan(ctx: &Context) -> Vec2 {
    ctx.input(|i| Vec2::new(i.smooth_scroll_delta.x, 0.0))
}

/// Ввод камеры для области холста `resp` (она должна слушать `click_and_drag`).
/// `hand` — включена рука без кнопки мыши (пробел или инструмент «Рука»): тогда тянет и левая кнопка.
pub fn input(resp: &Response, hand: bool) -> CameraInput {
    let ctx = &resp.ctx;
    let grabbing = resp.dragged_by(PointerButton::Middle) || (hand && resp.dragged_by(PointerButton::Primary));
    let mut out = CameraInput { grabbing, pan: if grabbing { resp.drag_delta() } else { Vec2::ZERO }, ..CameraInput::NONE };
    if resp.hovered() {
        out.zoom = wheel_zoom(ctx);
        out.pan += wheel_pan(ctx);
        out.anchor = resp.hover_pos();
    }
    if grabbing {
        ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
    } else if hand && resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::Grab);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_input_no_change() {
        let ctx = Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| assert!((wheel_zoom(ui.ctx()) - 1.0).abs() < 1e-6));
        out.textures_delta.clear();
    }
}
