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
    let is_whole = |t: &[u8]| String::from_utf8(t.into()).ok().and_then(read).is_some();
    if is_whole(&text) {
        return None;
    }
    let _ = std::fs::rename(file, file.with_extension("damaged.ron"));
    let good = std::fs::read(spare(file)).ok().filter(|t| is_whole(t));
    Some(good.is_some_and(|t| write_whole(file, &t).is_ok()))
}

/// Reads the text the way eframe does.
fn read(text: String) -> Option<Entries> {
    struct Text(String);
    impl eframe::Storage for Text {
        fn get_string(&self, _: &str) -> Option<String> {
            Some(self.0.clone())
        }
        fn set_string(&mut self, _: &str, _: String) {}
        fn remove_string(&mut self, _: &str) {}
        fn flush(&mut self) {}
    }
    eframe::get_value(&Text(text), "")
}

type Entries = HashMap<String, String>;

/// Under this key every window leaves a mark when it writes.
const MARK: &str = "window";

/// Every window writes the whole file. This keeps what the others have changed in it meanwhile.
pub struct Others {
    /// The last mark that is known.
    mark: String,
    /// Kept whole, by whoever changed them last: each key with what this window had for it.
    own: HashMap<&'static str, Option<String>>,
    theirs: HashMap<&'static str, String>,
}

impl Others {
    /// `keys` are those for [`Others::spare_theirs`].
    pub fn new(storage: Option<&dyn eframe::Storage>, keys: &[&'static str]) -> Others {
        let stored = |key: &str| storage.and_then(|s| s.get_string(key));
        Others { mark: stored(MARK).unwrap_or_default(), own: keys.iter().map(|k| (*k, stored(k))).collect(), theirs: HashMap::new() }
    }

    /// Call before the storage is written again. Copies it, and gives what another window has
    /// written since.
    pub fn news(&mut self, storage: &mut dyn eframe::Storage) -> Entries {
        let text = file().and_then(|f| copy_whole(&f)).unwrap_or_default();
        self.unknown(text, storage, crate::session::now())
    }

    fn unknown(&mut self, text: String, storage: &mut dyn eframe::Storage, now: u64) -> Entries {
        // Much quicker than reading it all.
        let known = text.contains(&format!("\"{}\"", self.mark));
        self.mark = format!("window {} at {now}", std::process::id());
        storage.set_string(MARK, self.mark.clone());
        if known { Entries::new() } else { read(text).unwrap_or_default() }
    }

    /// Call when the storage has everything of this window. Puts back what only others have changed.
    pub fn spare_theirs(&mut self, storage: &mut dyn eframe::Storage, mut news: Entries) {
        for (key, own) in &mut self.own {
            let now = storage.get_string(key);
            if *own != now {
                self.theirs.remove(key);
                *own = now;
            } else if let Some(t) = news.remove(*key) {
                self.theirs.insert(key, t);
            }
            if let Some(t) = self.theirs.get(key) {
                storage.set_string(key, t.clone());
            }
        }
    }
}

fn copy_whole(file: &Path) -> Option<String> {
    let text = std::fs::read_to_string(file).ok()?;
    // Line breaks inside a value are escaped, so only a whole file ends like this.
    if !text.trim_end().ends_with("\n}") {
        return None;
    }
    let _ = write_whole(&spare(file), text.as_bytes());
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Store(Entries);

    impl eframe::Storage for Store {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.into(), value);
        }
        fn remove_string(&mut self, key: &str) {
            self.0.remove(key);
        }
        fn flush(&mut self) {}
    }

    #[test]
    fn two_windows_keep_what_the_other_has_changed() {
        let mut file = String::from("{\n    \"looks\": \"old\",\n}");
        let open = || {
            let store = Store(Entries::from([("looks".to_string(), "old".to_string())]));
            (Others::new(Some(&store), &["looks"]), store)
        };
        let mut windows = [open(), open()];
        let mut save = |i: usize, looks: &str, now: u64| {
            let (others, store) = &mut windows[i];
            let news = others.unknown(file.clone(), store, now);
            eframe::Storage::set_string(store, "looks", looks.into());
            others.spare_theirs(store, news);
            file = format!("{{\n    \"looks\": \"{}\",\n    \"window\": \"{}\",\n}}", store.0["looks"], store.0["window"]);
            store.0["looks"].clone()
        };
        assert_eq!(save(0, "old", 1), "old");
        assert_eq!(save(1, "new", 2), "new");
        assert_eq!(save(0, "old", 3), "new");
        // Nothing has happened since.
        assert_eq!(save(0, "old", 4), "new");
        assert_eq!(save(0, "newer", 5), "newer");
        assert_eq!(save(1, "new", 6), "newer");
    }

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
