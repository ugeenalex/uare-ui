//! Плавающие панели поверх рабочей области. Холст занимает всё окно, панели лежат над ним
//! карточками на своих местах (слева, справа, снизу) и не двигаются. Панель сворачивается
//! в значок в своём углу и разворачивается по щелчку. Ширину (высоту нижней) меняют за
//! внутренний край.

use std::ops::RangeInclusive;

use egui::{Color32, CornerRadius, CursorIcon, ImageSource, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use serde::{Deserialize, Serialize};

use crate::i18n::t;
use crate::{icons, theme};

/// Отступ панелей от краёв рабочей области и друг от друга.
pub const GAP: f32 = 10.0;
/// Сторона значка свёрнутой панели.
pub const ICON: f32 = 40.0;
/// Высота заголовка панели.
pub const HEADER_H: f32 = 40.0;
const RADIUS: u8 = 14;
/// Полоса у внутреннего края, за которую меняют размер.
const GRIP: f32 = 6.0;

/// Состояние одной панели: развёрнута ли и её ширина (у нижней — высота). Программа хранит его
/// в своих настройках.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dock {
    pub open: bool,
    pub size: f32,
}

impl Dock {
    pub const fn new(size: f32) -> Self {
        Self { open: true, size }
    }

    /// Для настроек: размер целым числом.
    #[must_use]
    pub fn rounded(self) -> Self {
        Self { size: self.size.round(), ..self }
    }
}

/// Сторона, к которой прижата панель.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
    Bottom,
}

/// Где лежат панели (или их значки) и какая часть рабочей области свободна.
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    pub left: Rect,
    pub right: Rect,
    pub bottom: Option<Rect>,
    /// Часть рабочей области, не закрытая развёрнутыми панелями: по ней вписывается холст
    /// и в ней стоят кнопки вьюпорта.
    pub free: Rect,
}

/// Раскладка: боковые панели во всю высоту над нижней, нижняя — между краями окна.
/// Свёрнутая нижняя панель — значок в левом нижнем углу, левая панель кончается над ним.
pub fn place(area: Rect, left: Dock, right: Dock, bottom: Option<Dock>) -> Placement {
    let g = GAP;
    let bottom_rect = bottom.map(|b| {
        if b.open {
            let h = b.size.min(area.height() * 0.7);
            Rect::from_min_max(Pos2::new(area.left() + g, area.bottom() - g - h), Pos2::new(area.right() - g, area.bottom() - g))
        } else {
            Rect::from_min_size(Pos2::new(area.left() + g, area.bottom() - g - ICON), Vec2::splat(ICON))
        }
    });
    let bottom_open = bottom.is_some_and(|b| b.open);
    let left_end = bottom_rect.map_or(area.bottom() - g, |r| r.top() - g);
    let right_end = if bottom_open { bottom_rect.map_or(area.bottom() - g, |r| r.top() - g) } else { area.bottom() - g };
    let top = area.top() + g;
    let side = |dock: Dock, x0: f32, end: f32, right: bool| {
        if dock.open {
            let w = dock.size.min(area.width() * 0.4);
            let x = if right { x0 - w } else { x0 };
            Rect::from_min_max(Pos2::new(x, top), Pos2::new(x + w, end.max(top + HEADER_H)))
        } else {
            let x = if right { x0 - ICON } else { x0 };
            Rect::from_min_size(Pos2::new(x, top), Vec2::splat(ICON))
        }
    };
    let left_rect = side(left, area.left() + g, left_end, false);
    let right_rect = side(right, area.right() - g, right_end, true);
    let x0 = if left.open { left_rect.right() } else { area.left() };
    // справа свободная часть кончается и у значка свёрнутой панели: там стоят кнопки вьюпорта
    let x1 = right_rect.left();
    let y1 = if bottom_open { bottom_rect.map_or(area.bottom(), |r| r.top()) } else { area.bottom() };
    let free = Rect::from_min_max(Pos2::new(x0, area.top()), Pos2::new(x1.max(x0), y1.max(area.top())));
    Placement { left: left_rect, right: right_rect, bottom: bottom_rect, free }
}

/// Плавающая панель в `rect`. `header: false` — без заголовка: кнопку «свернуть» ставит само
/// содержимое ([`collapse_button`]), как у таймлайна; `title` тогда — только подсказка значка.
/// Возвращает результат `add`, если панель развёрнута.
#[allow(clippy::too_many_arguments)]
pub fn panel<R>(
    ctx: &egui::Context,
    id: &str,
    rect: Rect,
    edge: Edge,
    dock: &mut Dock,
    title: &str,
    header: bool,
    icon: ImageSource<'static>,
    range: RangeInclusive<f32>,
    add: impl FnOnce(&mut Ui, &mut Dock) -> R,
) -> Option<R> {
    let p = theme::p();
    let area = egui::Area::new(egui::Id::unique(id)).order(egui::Order::Middle).fixed_pos(rect.min).movable(false).constrain(false);
    if !dock.open {
        let name = title.to_owned();
        area.show(ctx, |ui| {
            let (r, resp) = ui.allocate_exact_size(Vec2::splat(ICON), Sense::click());
            paint_card(ui, r, 12, resp.hovered());
            egui::Image::new(icon).tint(p.text).paint_at(ui, Rect::from_center_size(r.center(), Vec2::splat(17.0)));
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.on_hover_text(format!("{} — {}", t("Развернуть", "Expand"), name)).clicked() {
                dock.open = true;
            }
        });
        return None;
    }
    let out = area.show(ctx, |ui| {
        let (frame_rect, _) = ui.allocate_exact_size(rect.size(), Sense::hover());
        paint_card(ui, frame_rect, RADIUS, false);
        let pad = theme::EDGE as i8;
        let margin = if header { egui::Margin { left: pad, right: pad, top: 4, bottom: pad - 4 } } else { egui::Margin::ZERO };
        let inner = frame_rect - margin;
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
        child.set_clip_rect(frame_rect.shrink(1.0));
        if header {
            let (h, _) = child.allocate_exact_size(Vec2::new(inner.width(), HEADER_H), Sense::hover());
            child.painter().text(Pos2::new(h.left(), h.center().y), egui::Align2::LEFT_CENTER, title, theme::title(), p.text);
            let mut tools = child.new_child(egui::UiBuilder::new().max_rect(h).layout(egui::Layout::right_to_left(egui::Align::Center)));
            collapse_button(&mut tools, dock);
        }
        let r = add(&mut child, dock);
        resize_grip(ui, frame_rect, edge, dock, range);
        r
    });
    Some(out.inner)
}

/// Кнопка полосы разделов: значок, подсказка, доступна ли.
pub struct DockItem<'a> {
    pub icon: ImageSource<'static>,
    pub title: &'a str,
    pub enabled: bool,
}

/// Ширина полосы разделов.
pub const STRIP_W: f32 = 40.0;

fn popover_bottom_key() -> egui::Id {
    egui::Id::unique("uare-popover-bottom")
}

fn popover_key() -> egui::Id {
    egui::Id::unique("uare-popover-shown")
}

/// Щелчок мимо открытой всплывающей панели и полосы закрывает панель. Щелчки во
/// всплывающих элементах, открытых из неё (списки, окно цвета, меню), её не закрывают.
fn close_on_outside(ctx: &egui::Context, strip: Rect, strip_layer: egui::LayerId, open: &mut Option<usize>) {
    if open.is_none() {
        return;
    }
    let Some((rect, layer)) = ctx.data(|d| d.get_temp::<(Rect, egui::LayerId)>(popover_key())) else { return };
    let Some(pos) = ctx.input(|i| i.pointer.any_pressed().then(|| i.pointer.press_origin()).flatten()) else { return };
    if rect.contains(pos) || strip.contains(pos) || ctx.any_popup_open() {
        return;
    }
    let hit = ctx.layer_id_at(pos);
    let foreign_popup = hit.is_some_and(|l| l != layer && l != strip_layer && matches!(l.order, egui::Order::Foreground | egui::Order::Tooltip));
    if !foreign_popup {
        *open = None;
    }
}

/// Вертикальная полоса кнопок разделов (у левого края «Свойств»): щелчок открывает раздел во
/// всплывающей панели, повторный — закрывает. Открыт не больше одного (`open`). Возвращает
/// прямоугольник полосы.
pub fn strip(ctx: &egui::Context, id: &str, pos: Pos2, items: &[DockItem<'_>], open: &mut Option<usize>) -> Rect {
    let p = theme::p();
    if open.is_some_and(|i| items.get(i).is_none_or(|it| !it.enabled)) {
        *open = None;
    }
    let h = 8.0 + items.len() as f32 * 34.0;
    let rect = Rect::from_min_size(pos, Vec2::new(STRIP_W, h));
    close_on_outside(ctx, rect, egui::LayerId::new(egui::Order::Middle, egui::Id::unique(id)), open);
    egui::Area::new(egui::Id::unique(id)).order(egui::Order::Middle).fixed_pos(pos).movable(false).constrain(false).show(ctx, |ui| {
        let (r, _) = ui.allocate_exact_size(rect.size(), Sense::hover());
        paint_card(ui, r, 12, false);
        for (i, it) in items.iter().enumerate() {
            let b = Rect::from_min_size(Pos2::new(r.left() + 4.0, r.top() + 4.0 + i as f32 * 34.0), Vec2::splat(32.0));
            let resp = ui.interact(b, ui.scope_id().with(i), if it.enabled { Sense::click() } else { Sense::hover() });
            let on = *open == Some(i);
            if on {
                ui.painter().rect_filled(b, theme::RADIUS + 1, p.selection);
            } else if resp.hovered() && it.enabled {
                ui.painter().rect_filled(b, theme::RADIUS + 1, p.button_hover);
            }
            let tint = if !it.enabled {
                p.text_weak.gamma_multiply(0.45)
            } else if on {
                p.accent
            } else {
                p.text
            };
            egui::Image::new(it.icon.clone()).tint(tint).paint_at(ui, Rect::from_center_size(b.center(), Vec2::splat(17.0)));
            if resp.on_hover_text(it.title).clicked() {
                *open = if on { None } else { Some(i) };
            }
        }
    });
    rect
}

/// Всплывающая панель раздела слева от полосы: верх — вровень с `anchor`, ширина `width`,
/// высота по содержимому, но не ниже `max_bottom`. Карточки внутри рисуются плоско
/// ([`crate::controls::flat_cards`]): заголовок карточки становится заголовком панели.
///
/// `key` — какой раздел открыт: у каждого своя область, чтобы размер прошлого раздела не
/// ограничивал новый.
#[allow(clippy::too_many_arguments)]
pub fn popover<R>(ctx: &egui::Context, id: &str, key: usize, anchor: Rect, width: f32, max_bottom: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let pos = Pos2::new(anchor.left() - GAP - width, anchor.top());
    // поля рамки сверху и снизу и кольцо — тоже высота панели
    let (top, bottom) = (4, theme::EDGE as i8 - 4);
    let max_h = (max_bottom - pos.y).max(120.0) - f32::from(top + bottom) - 2.0;
    let shown = egui::Area::new(egui::Id::unique(id).with(key)).order(egui::Order::Middle).fixed_pos(pos).movable(false).constrain(false).show(ctx, |ui| {
        let p = theme::p();
        egui::Frame::new()
            .fill(p.panel)
            .corner_radius(CornerRadius::same(RADIUS))
            .stroke(Stroke::new(1.0, ring()))
            .shadow(theme::panel_shadow())
            .inner_margin(egui::Margin { left: theme::EDGE as i8, right: theme::EDGE as i8, top, bottom })
            .show(ui, |ui| {
                // область помнит размер прошлого кадра как предел: снимаем его, иначе
                // выросшее содержимое уходит в прокрутку
                let inner_w = width - theme::EDGE * 2.0;
                ui.set_width(inner_w);
                ui.set_max_width(inner_w);
                ui.set_max_height(max_h);
                // место под полосу прокрутки — только когда содержимое не влезло в прошлом
                // кадре, иначе справа оставался лишний отступ
                let scroll_id = egui::Id::unique(id).with(key).with("needs-scroll");
                let needs_scroll = ctx.data(|d| d.get_temp::<bool>(scroll_id)).unwrap_or(false);
                let out = egui::ScrollArea::vertical().max_height(max_h).auto_shrink([false, true]).show(ui, |ui| {
                    if needs_scroll {
                        ui.set_width(ui.available_width() - ui.spacing().scroll.allocated_width());
                    }
                    ctx.data_mut(|d| d.insert_temp(popover_bottom_key(), ui.min_rect().top() + max_h));
                    crate::controls::flat_cards(ctx, || add(ui))
                });
                let overflow = out.content_size.y > out.inner_rect.height() + 0.5;
                if overflow != needs_scroll {
                    ctx.data_mut(|d| d.insert_temp(scroll_id, overflow));
                    ctx.request_repaint();
                }
                out.inner
            })
            .inner
    });
    // где панель — для закрытия щелчком мимо неё (см. [`strip`])
    ctx.data_mut(|d| d.insert_temp(popover_key(), (shown.response.rect, shown.response.layer_id)));
    shown.inner
}

/// Сколько высоты осталось до низа всплывающей панели под курсором раскладки: столько может
/// занять список со своей прокруткой, чтобы остальное содержимое панели стояло на месте.
#[must_use]
pub fn popover_height_left(ui: &Ui) -> f32 {
    let bottom = ui.data(|d| d.get_temp::<f32>(popover_bottom_key()));
    bottom.map_or(f32::INFINITY, |bottom| (bottom - ui.cursor().top()).max(0.0))
}

/// Кнопка «свернуть панель» для своего заголовка.
pub fn collapse_button(ui: &mut Ui, dock: &mut Dock) {
    if icons::button(ui, icons::MINIMIZE, t("Свернуть панель", "Collapse panel")).clicked() {
        dock.open = false;
    }
}

/// Карточка панели: фон `panel`, кольцо, мягкая тень.
fn paint_card(ui: &Ui, r: Rect, radius: u8, hot: bool) {
    let p = theme::p();
    let shadow = theme::panel_shadow();
    ui.painter().add(shadow.as_shape(r, CornerRadius::same(radius)));
    let fill = if hot { p.row_hover } else { p.panel };
    ui.painter().rect(r, CornerRadius::same(radius), fill, Stroke::new(1.0, ring()), egui::StrokeKind::Inside);
}

/// Помещаются ли кнопки вьюпорта («?» и «Вписать холст») в свободную часть холста. На узком
/// экране открытый раздел занимает её почти целиком, и кнопки заехали бы под панели.
#[must_use]
pub fn fits_view_buttons(free: Rect) -> bool {
    free.width() >= 90.0
}

/// Плавающая карточка по содержимому — полоса инструментов: тот же вид, что у панелей.
pub fn card<R>(ctx: &egui::Context, id: &str, pos: Pos2, margin: i8, add: impl FnOnce(&mut Ui) -> R) -> R {
    let p = theme::p();
    let frame = egui::Frame::new().fill(p.panel).stroke(Stroke::new(1.0, ring())).corner_radius(12).shadow(theme::panel_shadow()).inner_margin(margin);
    let area = egui::Area::new(egui::Id::unique(id)).order(egui::Order::Middle).fixed_pos(pos).movable(false);
    area.show(ctx, |ui| frame.show(ui, add).inner).inner
}

/// Кольцо карточек.
fn ring() -> Color32 {
    if theme::is_light() {
        Color32::from_black_alpha(26)
    } else {
        Color32::from_white_alpha(26)
    }
}

/// Полоса у внутреннего края: тянуть — менять ширину (у нижней панели — высоту).
fn resize_grip(ui: &mut Ui, r: Rect, edge: Edge, dock: &mut Dock, range: RangeInclusive<f32>) {
    let grip = match edge {
        Edge::Left => Rect::from_min_max(Pos2::new(r.right() - GRIP, r.top() + RADIUS as f32), Pos2::new(r.right(), r.bottom() - RADIUS as f32)),
        Edge::Right => Rect::from_min_max(Pos2::new(r.left(), r.top() + RADIUS as f32), Pos2::new(r.left() + GRIP, r.bottom() - RADIUS as f32)),
        Edge::Bottom => Rect::from_min_max(Pos2::new(r.left() + RADIUS as f32, r.top()), Pos2::new(r.right() - RADIUS as f32, r.top() + GRIP)),
    };
    let resp = ui.interact(grip, ui.scope_id().with("float-grip"), Sense::drag());
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(if edge == Edge::Bottom { CursorIcon::ResizeVertical } else { CursorIcon::ResizeHorizontal });
    }
    if resp.dragged() {
        let d = resp.drag_delta();
        let delta = match edge {
            Edge::Left => d.x,
            Edge::Right => -d.x,
            Edge::Bottom => -d.y,
        };
        dock.size = (dock.size + delta).clamp(*range.start(), *range.end());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area() -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 800.0))
    }

    #[test]
    fn open_panels_leave_free_middle() {
        let p = place(area(), Dock::new(280.0), Dock::new(350.0), Some(Dock::new(300.0)));
        assert_eq!(p.left, Rect::from_min_max(Pos2::new(10.0, 10.0), Pos2::new(290.0, 480.0)));
        assert_eq!(p.right, Rect::from_min_max(Pos2::new(840.0, 10.0), Pos2::new(1190.0, 480.0)));
        assert_eq!(p.bottom, Some(Rect::from_min_max(Pos2::new(10.0, 490.0), Pos2::new(1190.0, 790.0))));
        assert_eq!(p.free, Rect::from_min_max(Pos2::new(290.0, 0.0), Pos2::new(840.0, 490.0)));
    }

    #[test]
    fn collapsed_panels_become_corner_icons() {
        let shut = Dock { open: false, size: 280.0 };
        let p = place(area(), shut, shut, Some(shut));
        assert_eq!(p.left, Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::splat(ICON)));
        assert_eq!(p.right, Rect::from_min_size(Pos2::new(1150.0, 10.0), Vec2::splat(ICON)));
        assert_eq!(p.bottom, Some(Rect::from_min_size(Pos2::new(10.0, 750.0), Vec2::splat(ICON))));
        assert_eq!(p.free, Rect::from_min_max(Pos2::ZERO, Pos2::new(1150.0, 800.0)));
    }
}
