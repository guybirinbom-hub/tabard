//! Guards the file in which eframe keeps the app's storage: settings, safety copies, looks.
//!
//! eframe writes it in place, so a crash or a full disk at the wrong moment would cost everything
//! in it. A spare of the last whole one lies beside it.

use crate::platform::write_whole;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn file() -> Option<PathBuf> {
    Some(eframe::storage_dir("tabard")?.join("app.ron"))
}

fn spare(file: &Path) -> PathBuf {
    file.with_extension("spare.ron")
}

/// Call before eframe reads the storage. Returns what the user should know about it.
pub fn prepare() -> Option<&'static str> {
    let file = file()?;
    let probe = file.with_extension("probe");
    let writable = std::fs::create_dir_all(file.parent()?).and_then(|()| std::fs::write(&probe, "")).is_ok();
    let _ = std::fs::remove_file(probe);
    if !writable {
        return Some("Tabard may not write to its own folder, so it cannot keep safety copies. Save your work to files.");
    }
    match mend(&file) {
        Some(true) => Some("Tabard was interrupted while storing its safety copies. The ones before that are back."),
        Some(false) => Some("Tabard’s own storage is damaged and could not be read, so it starts afresh."),
        None => None,
    }
}

/// Replaces a damaged file with its spare. None if there was nothing to do, false if that failed.
fn mend(file: &Path) -> Option<bool> {
    let text = std::fs::read(file).ok()?;
    if is_whole(&text) {
        return None;
    }
    let _ = std::fs::rename(file, file.with_extension("damaged.ron"));
    let good = std::fs::read(spare(file)).ok().filter(|t| is_whole(t));
    Some(good.is_some_and(|t| write_whole(file, &t).is_ok()))
}

/// Reads the text the way eframe does.
fn is_whole(text: &[u8]) -> bool {
    struct Text(String);
    impl eframe::Storage for Text {
        fn get_string(&self, _: &str) -> Option<String> {
            Some(self.0.clone())
        }
        fn set_string(&mut self, _: &str, _: String) {}
        fn remove_string(&mut self, _: &str) {}
        fn flush(&mut self) {}
    }
    let Ok(text) = String::from_utf8(text.into()) else { return false };
    eframe::get_value::<HashMap<String, String>>(&Text(text), "").is_some()
}

/// Call before the storage is written again.
pub fn keep_spare() {
    if let Some(file) = file() {
        copy_whole(&file);
    }
}

fn copy_whole(file: &Path) {
    let Ok(text) = std::fs::read(file) else { return };
    // Line breaks inside a value are escaped, so only a whole file ends like this.
    if text.trim_ascii_end().ends_with(b"\n}") {
        let _ = write_whole(&spare(file), &text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_half_written_storage_is_replaced_by_its_spare() {
        let dir = std::env::temp_dir().join(format!("tabard-store-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("app.ron");
        let good = "{\n    \"a\": \"{\\n}\",\n    \"b\": \"2\",\n}";
        std::fs::write(&file, good).unwrap();
        assert_eq!(mend(&file), None);
        copy_whole(&file);
        std::fs::write(&file, &good[..12]).unwrap();
        copy_whole(&file);
        assert_eq!(mend(&file), Some(true));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), good);
        std::fs::remove_file(spare(&file)).unwrap();
        std::fs::write(&file, "").unwrap();
        assert_eq!(mend(&file), Some(false));
        assert_eq!(mend(&file), None);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
