//! Файлы настроек программ: общие значения и запись, которая не портит файл при сбое.

use std::io::Write;
use std::path::{Path, PathBuf};

/// Шаги масштаба интерфейса в меню «Настройки».
pub const UI_SCALES: [f32; 7] = [0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75];

/// Папка настроек программы: `$XDG_CONFIG_HOME/<app>` или `~/.config/<app>`; во Flatpak —
/// в песочнице приложения.
#[must_use]
pub fn dir(app: &str) -> Option<PathBuf> {
    let home = || std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config"));
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(home).map(|base| base.join(app))
}

/// Записывает `bytes` во временный файл рядом и подменяет им `path`; папку создаёт.
/// Сбой или нехватка места посреди записи не оставят половину файла.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    let tmp = path.with_file_name(name);
    let result = std::fs::File::create(&tmp).and_then(|mut f| f.write_all(bytes).and_then(|()| f.sync_all())).and_then(|()| std::fs::rename(&tmp, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_replaces_and_leaves_no_temporary_files() {
        let dir = std::env::temp_dir().join(format!("uare-ui-config-{}", std::process::id()));
        let path = dir.join("nested").join("settings.json");
        write_atomic(&path, b"one").unwrap();
        write_atomic(&path, b"two").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"two");
        assert_eq!(std::fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
        // на месте файла папка — ошибка, а временный файл убран
        assert!(write_atomic(&dir.join("nested"), b"x").is_err());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
