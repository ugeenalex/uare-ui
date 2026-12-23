//! Полоса вкладок документов (под меню, над всей рабочей областью).
//! Средняя кнопка мыши закрывает вкладку, как в браузере.

use egui::{Pos2, Rect, Sense, Vec2};

use crate::i18n::t;
use crate::{icons, theme};

/// Подпись вкладки: имя, есть ли несохранённые изменения, полный путь для подсказки.
#[derive(Clone, Debug, Default)]
pub struct TabInfo {
    pub name: String,
    pub dirty: bool,
    pub path: Option<String>,
}

/// Что пользователь сделал в полосе вкладок.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabAction {
    Select(usize),
    Close(usize),
    New,
}

/// Высота полосы вкладок.
pub const TAB_H: f32 = 30.0;
/// Поля полосы вкладок: сверху и снизу поровну, чтобы вкладка не липла к линейке холста.
pub const MARGIN: egui::Margin = egui::Margin { left: 12, right: 12, top: 4, bottom: 4 };
const TAB_MAX_W: f32 = 260.0;
const CLOSE: f32 = 18.0;

/// Полоса вкладок с кнопкой «+» в конце. `active: None` — открыт стартовый экран:
/// ни одна вкладка не подсвечена, вместо неё подсвечен «+».
pub fn bar(ui: &mut egui::Ui, tabs: &[TabInfo], active: Option<usize>) -> Option<TabAction> {
    let mut action = None;
    let scroll = egui::ScrollArea::horizontal().id_salt("tabs").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
    scroll.show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (i, info) in tabs.iter().enumerate() {
                if let Some(hit) = tab(ui, info, active == Some(i)) {
                    action = Some(match hit {
                        Hit::Select => TabAction::Select(i),
                        Hit::Close => TabAction::Close(i),
                    });
                }
            }
            ui.add_space(4.0);
            let plus = egui::Button::image(icons::image(icons::PLUS, ui))
                .selected(active.is_none())
                .frame_when_inactive(active.is_none())
                .min_size(Vec2::splat(TAB_H - 4.0));
            if ui.add(plus).on_hover_text(t("Новая вкладка (Ctrl+N)", "New tab (Ctrl+N)")).clicked() {
                action = Some(TabAction::New);
            }
        });
    });
    action
}

enum Hit {
    Select,
    Close,
}

/// Высота «таблетки» вкладки внутри полосы.
const PILL_H: f32 = 26.0;

fn tab(ui: &mut egui::Ui, info: &TabInfo, active: bool) -> Option<Hit> {
    let p = theme::p();
    let font = if active { theme::medium() } else { theme::body() };
    let color = if active { p.text } else { p.text_weak };
    let galley = ui.painter().layout_no_wrap(info.name.clone(), font, color);
    let width = (galley.size().x + 12.0 + 8.0 + CLOSE + 6.0).clamp(90.0, TAB_MAX_W);
    let (cell, resp) = ui.allocate_exact_size(Vec2::new(width, TAB_H), Sense::click());
    let rect = Rect::from_center_size(cell.center(), Vec2::new(width, PILL_H));
    let close_rect = Rect::from_center_size(Pos2::new(rect.right() - 6.0 - CLOSE * 0.5, rect.center().y), Vec2::splat(CLOSE));
    let close_hot = resp.hover_pos().is_some_and(|q| close_rect.contains(q));

    let painter = ui.painter_at(cell);
    if active {
        painter.rect_filled(rect, theme::RADIUS + 1, p.button);
    } else if resp.hovered() {
        painter.rect_filled(rect, theme::RADIUS + 1, p.row_hover);
    }
    // имя обрезается, если не помещается
    let text_rect = Rect::from_min_max(Pos2::new(rect.left() + 12.0, rect.top()), Pos2::new(close_rect.left() - 6.0, rect.bottom()));
    ui.painter_at(text_rect).galley(Pos2::new(text_rect.left(), rect.center().y - galley.size().y * 0.5), galley, color);

    // справа: под курсором — крестик; иначе точка «есть несохранённое», а у активной — крестик
    if resp.hovered() || (active && !info.dirty) {
        if close_hot {
            painter.rect_filled(close_rect, theme::RADIUS - 2, p.button_hover);
        }
        let tint = if close_hot { p.text } else { p.text_weak };
        egui::Image::new(icons::CLOSE).tint(tint).paint_at(ui, close_rect.shrink(3.0));
    } else if info.dirty {
        painter.circle_filled(close_rect.center(), 3.0, p.text_weak);
    }

    let tip = if close_hot {
        t("Закрыть вкладку (Ctrl+W)", "Close tab (Ctrl+W)").to_owned()
    } else {
        info.path.clone().unwrap_or_else(|| info.name.clone())
    };
    let resp = resp.on_hover_text(tip);
    if resp.middle_clicked() || (resp.clicked() && close_hot) {
        Some(Hit::Close)
    } else if resp.clicked() {
        Some(Hit::Select)
    } else {
        None
    }
}
