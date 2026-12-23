//! Автосохранение: копии несохранённых документов и их восстановление после сбоя.
//!
//! У каждого запуска программы своя папка в [`Recovery`]; пока программа жива, папка
//! заблокирована файлом `lock`, и блокировку снимает сама система — даже если программу убили.
//! Папка без блокировки, в которой остались копии, — след сбоя: при запуске их предлагают
//! восстановить. Копии пишет отдельный поток, по одной и по порядку, интерфейс их не ждёт.
//!
//! Программа каждый кадр зовёт [`Recovery::due`] и для названных документов — [`Recovery::store`];
//! при обычном выходе — [`Recovery::finish`].

use std::collections::HashMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};

use egui::RichText;
use serde::{Deserialize, Serialize};

use crate::i18n::t;
use crate::theme;

/// Как часто пишутся копии изменившихся документов.
const INTERVAL: Duration = Duration::from_secs(15);
const LOCK: &str = "lock";
/// Пустая папка без блокировки моложе этого — другая копия программы как раз запускается.
const STARTING: Duration = Duration::from_secs(60);

/// Что известно о копии: имя документа и файл, из которого он открыт.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meta {
    pub name: String,
    pub path: Option<PathBuf>,
}

/// Копия, оставшаяся после сбоя.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub file: PathBuf,
    pub meta: Meta,
    pub saved: SystemTime,
}

/// Состояние документа для [`Recovery::due`].
#[derive(Clone, Copy, Debug)]
pub struct DocStatus {
    pub id: u64,
    /// Меняется при каждой правке.
    pub revision: u64,
    pub dirty: bool,
}

/// Ответ на вопрос о восстановлении.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Restore,
    Discard,
}

type Write = Box<dyn FnOnce(&Path) -> Result<(), String> + Send>;

enum Job {
    Store { file: PathBuf, meta: Meta, write: Write },
    Remove(PathBuf),
}

/// Копии этого запуска и то, что осталось от прошлых.
#[derive(Default)]
pub struct Recovery {
    /// Папка запуска; `None` — папку создать не удалось, автосохранения нет.
    session: Option<PathBuf>,
    extension: &'static str,
    /// Держит блокировку папки до конца работы.
    lock: Option<File>,
    worker: Option<(Sender<Job>, JoinHandle<()>)>,
    /// Документы с копией и ревизия, которая в ней.
    stored: HashMap<u64, u64>,
    last: Option<Instant>,
    found: Vec<Found>,
    /// Блокировки папок с найденным: вторая копия программы не предложит то же самое.
    held: Vec<(PathBuf, File)>,
}

impl Recovery {
    /// Заводит папку запуска в `root` и собирает оставшееся от упавших запусков.
    /// `extension` — расширение документов программы.
    #[must_use]
    pub fn start(root: Option<PathBuf>, extension: &'static str) -> Self {
        let mut out = Self { extension, ..Self::default() };
        let Some(root) = root else { return out };
        out.scan(&root);
        match open_session(&root) {
            Ok((dir, lock)) => {
                out.session = Some(dir);
                out.lock = Some(lock);
                out.worker = Some(spawn_worker());
            }
            Err(err) => log::warn!("автосохранение выключено: {}: {err}", root.display()),
        }
        out
    }

    fn scan(&mut self, root: &Path) {
        let Ok(dirs) = std::fs::read_dir(root) else { return };
        for dir in dirs.flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
            let Ok(lock) = File::options().create(true).truncate(false).write(true).open(dir.join(LOCK)) else { continue };
            // занято — программа ещё работает
            if lock.try_lock().is_err() {
                continue;
            }
            let copies = copies_in(&dir, self.extension);
            if copies.is_empty() {
                let fresh = std::fs::metadata(&dir).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e < STARTING));
                if !fresh {
                    let _ = std::fs::remove_dir_all(&dir);
                }
                continue;
            }
            self.found.extend(copies);
            self.held.push((dir, lock));
        }
        self.found.sort_by_key(|f| std::cmp::Reverse(f.saved));
    }

    /// Каким документам пора записать копию. Копии сохранённых и закрытых удаляются сразу.
    /// Просит кадр к следующему сроку, иначе у неподвижного окна он бы не наступил.
    pub fn due(&mut self, ctx: &egui::Context, docs: &[DocStatus]) -> Vec<u64> {
        let Some(session) = self.session.clone() else { return Vec::new() };
        let gone: Vec<u64> = self.stored.keys().copied().filter(|id| !docs.iter().any(|d| d.id == *id && d.dirty)).collect();
        for id in gone {
            self.stored.remove(&id);
            self.send(Job::Remove(copy_path(&session, id, self.extension)));
        }
        let stale: Vec<u64> = docs.iter().filter(|d| d.dirty && self.stored.get(&d.id) != Some(&d.revision)).map(|d| d.id).collect();
        if stale.is_empty() {
            return stale;
        }
        // первая правка после затишья ждёт полный срок: от неё он и отсчитывается
        let waited = self.last.get_or_insert_with(Instant::now).elapsed();
        if waited < INTERVAL {
            ctx.request_repaint_after(INTERVAL - waited);
            return Vec::new();
        }
        self.last = None;
        stale
    }

    /// Пишет копию документа в фоне; `write` получает путь и сохраняет туда снимок.
    pub fn store(&mut self, id: u64, revision: u64, meta: Meta, write: impl FnOnce(&Path) -> Result<(), String> + Send + 'static) {
        let Some(session) = &self.session else { return };
        let file = copy_path(session, id, self.extension);
        self.stored.insert(id, revision);
        self.send(Job::Store { file, meta, write: Box::new(write) });
    }

    fn send(&self, job: Job) {
        if let Some((tx, _)) = &self.worker {
            let _ = tx.send(job);
        }
    }

    /// Открыт ли вопрос о восстановлении: горячие клавиши программы в это время не работают.
    #[must_use]
    pub fn asking(&self) -> bool {
        !self.found.is_empty()
    }

    /// Окно «Восстановить несохранённое?»; после ответа [`Self::take_found`] отдаёт копии.
    pub fn window(&self, ctx: &egui::Context) -> Option<Answer> {
        if self.found.is_empty() {
            return None;
        }
        let p = theme::p();
        let mut answer = None;
        egui::Modal::new(egui::Id::unique("uare-recovery")).frame(theme::modal_frame(ctx)).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.label(RichText::new(t("Восстановить несохранённое?", "Restore unsaved work?")).font(theme::title()).color(p.text));
            ui.add_space(4.0);
            ui.label(
                RichText::new(t(
                    "В прошлый раз программа закрылась, не сохранив изменения. Остались копии:",
                    "Last time the app closed without saving changes. These copies are left:",
                ))
                .color(p.text_weak),
            );
            ui.add_space(8.0);
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                for f in &self.found {
                    let hint = f.meta.path.as_ref().map(|p| p.display().to_string());
                    ui.horizontal(|ui| {
                        ui.set_min_height(theme::ROW_H);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(crate::start::format_time(f.saved)).color(p.text_weak));
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                let r = ui.add(egui::Label::new(RichText::new(&f.meta.name).color(p.text)).truncate());
                                if let Some(hint) = hint {
                                    r.on_hover_text(hint);
                                }
                            });
                        });
                    });
                }
            });
            ui.add_space(12.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                let restore = egui::Button::new(RichText::new(t("Восстановить", "Restore")).color(egui::Color32::WHITE)).fill(p.accent);
                if ui.add(restore).clicked() {
                    answer = Some(Answer::Restore);
                }
                if ui.button(t("Удалить копии", "Delete copies")).clicked() {
                    answer = Some(Answer::Discard);
                }
            });
        });
        answer
    }

    /// Забирает найденные копии: вопрос закрыт.
    pub fn take_found(&mut self) -> Vec<Found> {
        std::mem::take(&mut self.found)
    }

    /// Копия открыта документом `id`: её файл переезжает в папку этого запуска, чтобы
    /// новый сбой до первого автосохранения её не потерял.
    pub fn adopt(&mut self, found: &Found, id: u64, revision: u64) {
        let Some(session) = &self.session else { return };
        let file = copy_path(session, id, self.extension);
        if std::fs::rename(&found.file, &file).is_ok() && std::fs::rename(meta_path(&found.file), meta_path(&file)).is_ok() {
            self.stored.insert(id, revision);
        }
    }

    /// Удаляет папки прошлых запусков: ответ дан, копии открыты или не нужны.
    /// `keep` — копии, которые открыть не удалось: их папки остаются до следующего запуска.
    pub fn clear_found(&mut self, keep: &[PathBuf]) {
        for (dir, lock) in self.held.drain(..) {
            if !keep.iter().any(|f| f.starts_with(&dir)) {
                let _ = std::fs::remove_dir_all(&dir);
            }
            drop(lock);
        }
    }

    /// Обычный выход, несохранённого нет: дожидается потока и удаляет папку запуска.
    pub fn finish(&mut self) {
        if let Some((tx, thread)) = self.worker.take() {
            drop(tx);
            let _ = thread.join();
        }
        if let Some(dir) = self.session.take() {
            let _ = std::fs::remove_dir_all(dir);
        }
        self.lock = None;
    }
}

fn spawn_worker() -> (Sender<Job>, JoinHandle<()>) {
    let (tx, rx) = channel::<Job>();
    let thread = std::thread::spawn(move || {
        for job in rx {
            match job {
                Job::Store { file, meta, write } => {
                    // сначала документ, потом описание: копия без описания не предлагается
                    let result = write(&file).and_then(|()| {
                        let json = serde_json::to_vec(&meta).map_err(|e| e.to_string())?;
                        crate::config::write_atomic(&meta_path(&file), &json).map_err(|e| e.to_string())
                    });
                    if let Err(err) = result {
                        log::warn!("автосохранение {}: {err}", file.display());
                    }
                }
                Job::Remove(file) => {
                    let _ = std::fs::remove_file(meta_path(&file));
                    let _ = std::fs::remove_file(file);
                }
            }
        }
    });
    (tx, thread)
}

fn open_session(root: &Path) -> std::io::Result<(PathBuf, File)> {
    let stamp = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let dir = root.join(format!("{stamp}-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let lock = File::create(dir.join(LOCK))?;
    lock.try_lock().map_err(std::io::Error::from)?;
    Ok((dir, lock))
}

fn copy_path(session: &Path, id: u64, extension: &str) -> PathBuf {
    session.join(format!("{id}.{extension}"))
}

fn meta_path(file: &Path) -> PathBuf {
    file.with_extension("json")
}

fn copies_in(dir: &Path, extension: &str) -> Vec<Found> {
    let Ok(files) = std::fs::read_dir(dir) else { return Vec::new() };
    files
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == extension))
        .filter_map(|file| {
            let meta = serde_json::from_slice(&std::fs::read(meta_path(&file)).ok()?).ok()?;
            let saved = std::fs::metadata(&file).and_then(|m| m.modified()).ok()?;
            Some(Found { file, meta, saved })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("uare-recovery-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn meta(name: &str) -> Meta {
        Meta { name: name.to_owned(), path: Some(PathBuf::from("/home/me/a.udt")) }
    }

    fn store(r: &mut Recovery, id: u64, text: &'static str) {
        r.store(id, 1, meta(text), move |p| std::fs::write(p, text).map_err(|e| e.to_string()));
    }

    /// Сбой: блокировка пропадает вместе с программой, папка остаётся.
    fn crash(mut r: Recovery) {
        let (tx, thread) = r.worker.take().unwrap();
        drop(tx);
        thread.join().unwrap();
        r.lock = None;
    }

    #[test]
    fn copies_survive_a_crash_and_can_be_adopted() {
        let root = root("crash");
        let mut first = Recovery::start(Some(root.clone()), "udt");
        store(&mut first, 7, "seven");
        // пока программа работает, вторая копия её файлы не трогает
        assert!(!Recovery::start(Some(root.clone()), "udt").asking());
        crash(first);

        let mut second = Recovery::start(Some(root.clone()), "udt");
        assert!(second.asking());
        // найденное уже предлагает эта программа
        assert!(!Recovery::start(Some(root.clone()), "udt").asking());
        let found = second.take_found();
        assert_eq!((found.len(), &found[0].meta), (1, &meta("seven")));
        second.adopt(&found[0], 1, 5);
        second.clear_found(&[]);
        assert!(!found[0].file.exists());
        crash(second);

        // восстановленное и снова не сохранённое переживает и второй сбой
        let mut third = Recovery::start(Some(root.clone()), "udt");
        let found = third.take_found();
        assert_eq!(std::fs::read_to_string(&found[0].file).unwrap(), "seven");
        third.clear_found(&[]);
        third.finish();
        assert!(!Recovery::start(Some(root.clone()), "udt").asking());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn saved_and_closed_documents_leave_no_copies() {
        let root = root("saved");
        let ctx = egui::Context::default();
        let mut r = Recovery::start(Some(root.clone()), "udt");
        let doc = |id, dirty| DocStatus { id, revision: 1, dirty };
        // срок ещё не вышел
        assert!(r.due(&ctx, &[doc(1, true), doc(2, true), doc(3, false)]).is_empty());
        r.last = Instant::now().checked_sub(INTERVAL);
        assert_eq!(r.due(&ctx, &[doc(1, true), doc(2, true), doc(3, false)]), vec![1, 2]);
        store(&mut r, 1, "one");
        store(&mut r, 2, "two");
        // записанная ревизия второй раз не пишется
        r.last = Instant::now().checked_sub(INTERVAL);
        assert!(r.due(&ctx, &[doc(1, true), doc(2, true)]).is_empty());
        // первый сохранили, второй закрыли
        assert!(r.due(&ctx, &[doc(1, false)]).is_empty());
        crash(r);
        assert!(!Recovery::start(Some(root.clone()), "udt").asking());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn unreadable_copies_stay_for_the_next_start() {
        let root = root("broken");
        let mut first = Recovery::start(Some(root.clone()), "udt");
        store(&mut first, 1, "broken");
        crash(first);
        let mut second = Recovery::start(Some(root.clone()), "udt");
        let found = second.take_found();
        second.clear_found(&[found[0].file.clone()]);
        second.finish();
        assert!(Recovery::start(Some(root.clone()), "udt").asking());
        std::fs::remove_dir_all(root).unwrap();
    }
}
