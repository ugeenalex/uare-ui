//! Общий интерфейс программ UAreCreative — UKeyAnimate и UDrawThis (egui 0.37).
//!
//! - [`theme`] — палитры тёмной и светлой темы, шрифты, размеры, стиль egui;
//! - [`widgets`] — секции, строки свойств, числовые поля, заголовки панелей;
//! - [`menu`] — пункты выпадающих меню с сочетанием клавиш справа;
//! - [`shortcuts`] — общая таблица сочетаний (обработка нажатий и подписи);
//! - [`icons`] — общие иконки Tabler Icons.
//!
//! Правила, по которым всё это сделано, — `docs/UI_GUIDELINES.md`.

pub mod icons;
pub mod menu;
pub mod shortcuts;
pub mod theme;
pub mod widgets;
