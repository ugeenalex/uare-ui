//! Язык строк самого крейта (вкладки, «О программе»). Программа сообщает свой язык через
//! [`set_lang`] при запуске и при смене в настройках; свои строки программы переводит сама.

use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    Ru,
    En,
}

static EN: AtomicBool = AtomicBool::new(false);

pub fn set_lang(lang: Lang) {
    EN.store(lang == Lang::En, Ordering::Relaxed);
}

#[must_use]
pub fn lang() -> Lang {
    if EN.load(Ordering::Relaxed) {
        Lang::En
    } else {
        Lang::Ru
    }
}

/// Строка на текущем языке.
pub(crate) fn t(ru: &'static str, en: &'static str) -> &'static str {
    if EN.load(Ordering::Relaxed) {
        en
    } else {
        ru
    }
}
