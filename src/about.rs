//! Окно «О программе» и проверка обновлений.
//!
//! CI программы публикует рядом с Flatpak-репозиторием `version.json` вида `{"version": "0.1.14"}`.
//! При запуске [`About::new`] один раз в фоне сравнивает его с версией программы; о новой версии
//! программа сообщает в строке состояния ([`About::take_announcement`]).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use egui::{ImageSource, RichText};

use crate::i18n::t;
use crate::theme;

/// Что показать в окне: имя, версия, адрес `version.json`.
#[derive(Clone, Copy, Debug)]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub version_url: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Update {
    Checking,
    Latest,
    Available(String),
    Failed(String),
}

/// Версия как кортеж чисел; лишние части и суффиксы игнорируются.
fn parse(v: &str) -> Vec<u64> {
    v.trim().trim_start_matches('v').split('.').map(|p| p.chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0)).collect()
}

/// `remote` новее `local`.
#[must_use]
pub fn newer(remote: &str, local: &str) -> bool {
    let (mut r, mut l) = (parse(remote), parse(local));
    let n = r.len().max(l.len());
    r.resize(n, 0);
    l.resize(n, 0);
    r > l
}

fn fetch(info: AppInfo) -> Result<String, String> {
    let agent: ureq::Agent =
        ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(10))).user_agent(format!("{}/{}", info.name, info.version)).build().into();
    let body = agent.get(info.version_url).call().map_err(|e| e.to_string())?.body_mut().read_to_string().map_err(|e| e.to_string())?;
    let v: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    v["version"].as_str().map(str::to_owned).ok_or_else(|| "no \"version\" field".to_owned())
}

pub struct About {
    pub open: bool,
    info: AppInfo,
    update: Arc<Mutex<Update>>,
    announced: bool,
}

impl About {
    /// Запускает фоновую проверку обновлений.
    pub fn new(ctx: &egui::Context, info: AppInfo) -> Self {
        let update = Arc::new(Mutex::new(Update::Checking));
        let (slot, ctx) = (update.clone(), ctx.clone());
        std::thread::spawn(move || {
            let result = match fetch(info) {
                Ok(v) if newer(&v, info.version) => Update::Available(v),
                Ok(_) => Update::Latest,
                Err(e) => Update::Failed(e),
            };
            if let Ok(mut s) = slot.lock() {
                *s = result;
            }
            ctx.request_repaint();
        });
        Self { open: false, info, update, announced: false }
    }

    #[must_use]
    pub fn update(&self) -> Update {
        self.update.lock().map(|u| u.clone()).unwrap_or(Update::Failed(String::new()))
    }

    /// Новая версия, о которой ещё не сообщали (сообщается один раз).
    pub fn take_announcement(&mut self) -> Option<String> {
        if self.announced {
            return None;
        }
        match self.update() {
            Update::Checking => None,
            Update::Available(v) => {
                self.announced = true;
                Some(v)
            }
            _ => {
                self.announced = true;
                None
            }
        }
    }

    /// Окно по центру: иконка 96 px, название, версия и статус обновления, «Created by UAreCreative».
    /// `note` — строка под версией (чем рисуется холст).
    pub fn window(&mut self, ctx: &egui::Context, icon: ImageSource<'_>, note: Option<&str>) {
        if !self.open {
            return;
        }
        let p = theme::p();
        let update = self.update();
        let mut open = self.open;
        egui::Window::new(t("О программе", "About"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .fixed_size(egui::vec2(300.0, 0.0))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(8.0);
                    ui.add(egui::Image::new(icon).fit_to_exact_size(egui::vec2(96.0, 96.0)));
                    ui.add_space(8.0);
                    ui.label(RichText::new(self.info.name).font(theme::title()).color(p.text));
                    ui.label(RichText::new(format!("{} {}", t("Версия", "Version"), self.info.version)).color(p.text_weak));
                    if let Some(note) = note {
                        ui.label(RichText::new(note).color(p.text_weak));
                    }
                    ui.add_space(4.0);
                    match &update {
                        Update::Checking => {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(RichText::new(t("Проверка обновлений…", "Checking for updates…")).color(p.text_weak));
                            });
                        }
                        Update::Latest => {
                            ui.label(RichText::new(t("Установлена последняя версия", "You have the latest version")).color(p.text_weak));
                        }
                        Update::Failed(err) => {
                            ui.label(RichText::new(t("Не удалось проверить обновления", "Could not check for updates")).color(p.text_weak)).on_hover_text(err);
                        }
                        Update::Available(v) => {
                            ui.label(RichText::new(format!("{} {v}", t("Доступна версия", "Version available:"))).color(p.accent));
                            ui.label(RichText::new(t("Обновить: flatpak update", "Update: flatpak update")).font(theme::mono()).color(p.text_weak));
                        }
                    }
                    ui.add_space(14.0);
                    ui.separator();
                    ui.add_space(4.0);
                    ui.label(RichText::new("Created by UAreCreative").color(p.text_weak));
                    ui.add_space(4.0);
                });
            });
        self.open = open;
    }
}

#[cfg(test)]
mod tests {
    use super::newer;

    #[test]
    fn compare_versions() {
        assert!(newer("0.1.15", "0.1.14"));
        assert!(newer("0.2.0", "0.1.99"));
        assert!(newer("v1.0", "0.9.9"));
        assert!(!newer("0.1.14", "0.1.14"));
        assert!(!newer("0.1.9", "0.1.14"));
        assert!(!newer("0.1", "0.1.0"));
    }
}
