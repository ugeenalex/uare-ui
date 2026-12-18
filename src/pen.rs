//! Перо под Wayland: выбор оконной системы и свой курсор пера.
//!
//! winit 0.30 не понимает протокол планшетов Wayland (`zwp_tablet_v2`), и перо в окне не работает
//! вовсе. Под XWayland перо приходит обычным указателем, а рамку окна рисует композитор, поэтому
//! при включённой настройке программы открываются через X11. Но курсор пера композитор там рисует
//! со сдвигом — над холстом программа прячет его и рисует свой ([`paint_cursor`]).

use egui::{Color32, Painter, Pos2, Stroke, Vec2};

/// Оконная система, которую нужно выбрать до создания окна.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    X11,
    Wayland,
}

/// Какую оконную систему просить у winit: `env_var` (`UKEYANIMATE_BACKEND`, `UDRAWTHIS_BACKEND`)
/// со значением `wayland|x11` перекрывает настройку; иначе X11, если включено и доступны обе.
/// `None` — оставить выбор winit.
#[must_use]
pub fn backend(env_var: &str, prefer_x11: bool) -> Option<Backend> {
    let has = |v: &str| std::env::var_os(v).is_some();
    match std::env::var(env_var).ok().as_deref() {
        Some("wayland") => Some(Backend::Wayland),
        Some("x11") => Some(Backend::X11),
        _ if prefer_x11 && has("DISPLAY") && has("WAYLAND_DISPLAY") => Some(Backend::X11),
        _ => None,
    }
}

/// Курсор пера ровно в точке ввода: перекрестие (`cross`) или кольцо с точкой.
/// Чёрная линия 1 px на белой подложке 3 px — виден на любом фоне.
pub fn paint_cursor(painter: &Painter, pos: Pos2, cross: bool) {
    let (halo, ink) = (Stroke::new(3.0, Color32::WHITE), Stroke::new(1.0, Color32::BLACK));
    if cross {
        let (gap, len) = (3.0, 9.0);
        let arms = [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].map(|d| [pos + d * gap, pos + d * len]);
        for stroke in [halo, ink] {
            for arm in arms {
                painter.line_segment(arm, stroke);
            }
        }
    } else {
        for stroke in [halo, ink] {
            painter.circle_stroke(pos, 4.0, stroke);
        }
        painter.circle_filled(pos, 1.0, Color32::BLACK);
    }
}
