//! Общий интерфейс программ UAreCreative — UKeyAnimate и UDrawThis (egui 0.37).
//!
//! - [`theme`] — палитры тёмной и светлой темы, шрифты, размеры, стиль egui;
//! - [`widgets`] — секции, строки свойств, числовые поля, заголовки панелей;
//! - [`menu`] — пункты выпадающих меню с сочетанием клавиш справа;
//! - [`shortcuts`] — общая таблица сочетаний (обработка нажатий и подписи);
//! - [`icons`] — общие иконки Tabler Icons;
//! - [`camera`] — колесо — масштаб, зажатое колесо — рука;
//! - [`tabs`] — полоса вкладок документов;
//! - [`about`] — окно «О программе» с проверкой обновлений;
//! - [`start`] — стартовый экран: размер нового файла и недавние файлы;
//! - [`tablet`], [`pen`] — перо планшета: нажим, XWayland, свой курсор;
//! - [`recovery`] — автосохранение и восстановление после сбоя;
//! - [`status`] — строка состояния с выбором масштаба;
//! - [`config`] — запись файлов настроек;
//! - [`i18n`] — язык строк самого крейта (русский / английский).
//!
//! Правила, по которым всё это сделано, — `docs/UI_GUIDELINES.md`.

pub mod about;
pub mod camera;
pub mod color;
pub mod color_text;
pub mod config;
pub mod controls;
pub mod export;
pub mod float;
pub mod i18n;
pub mod import;
pub use image;
pub mod icons;
pub mod menu;
pub mod number;
pub mod pen;
pub mod recovery;
pub mod shortcuts;
pub mod start;
pub mod status;
pub mod tabs;
pub mod theme;
pub mod widgets;

#[cfg(target_os = "linux")]
pub mod tablet;
#[cfg(not(target_os = "linux"))]
#[path = "tablet_stub.rs"]
pub mod tablet;
