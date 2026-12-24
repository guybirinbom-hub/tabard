//! In a browser, tabs share one storage and know nothing of each other. This tells what another tab
//! has written, and keeps this one from writing over it with what it has had all along.

use eframe::Storage;
use std::collections::HashMap;

/// For every shared key, the hash of what this tab last read or wrote there.
#[derive(Default)]
pub struct Tabs(HashMap<&'static str, u64>);

fn hash(value: Option<&str>) -> u64 {
    value.map_or(0, |v| crate::recent::hash(v.as_bytes()))
}

impl Tabs {
    pub fn new(storage: Option<&dyn Storage>, keys: &[&'static str]) -> Tabs {
        Tabs(keys.iter().map(|k| (*k, hash(storage.and_then(|s| s.get_string(k)).as_deref()))).collect())
    }

    /// What another tab has written under a key since the last call.
    pub fn news(&mut self, storage: &dyn Storage, key: &'static str) -> Option<String> {
        let now = storage.get_string(key);
        let new = hash(now.as_deref());
        if self.0.insert(key, new) == Some(new) { None } else { now }
    }

    /// The storage, but shared keys are only written if this tab has something new for them.
    pub fn sharing<'a>(&'a mut self, storage: &'a mut dyn Storage) -> Sharing<'a> {
        Sharing(self, storage)
    }
}

pub struct Sharing<'a>(&'a mut Tabs, &'a mut dyn Storage);

impl Storage for Sharing<'_> {
    fn get_string(&self, key: &str) -> Option<String> {
        self.1.get_string(key)
    }

    fn set_string(&mut self, key: &str, value: String) {
        let Some(own) = self.0 .0.get_mut(key) else { return self.1.set_string(key, value) };
        if *own != hash(Some(&value)) {
            self.1.set_string(key, value);
            // Not what was meant if the storage is full. Then it is tried again.
            *own = hash(self.1.get_string(key).as_deref());
        }
    }

    fn remove_string(&mut self, key: &str) {
        self.1.remove_string(key);
    }

    fn flush(&mut self) {
        self.1.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recent::{Recents, STORE};
    use crate::session::Versions;
    use tabard_core::Document;

    /// Holds only so many bytes under one key.
    struct Store(HashMap<String, String>, usize);

    impl Storage for Store {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            if value.len() <= self.1 {
                self.0.insert(key.into(), value);
            }
        }
        fn remove_string(&mut self, key: &str) {
            self.0.remove(key);
        }
        fn flush(&mut self) {}
    }

    #[test]
    fn two_tabs_keep_the_designs_of_both() {
        let named = |n: &str| Document { name: n.into(), ..Default::default() };
        let mut store = Store(HashMap::new(), usize::MAX);
        let open = |s: &Store| (Tabs::new(Some(s), &[STORE, "versions"]), Recents::load(s.get_string(STORE)), Versions::load(s.get_string("versions")));
        let mut tabs = [open(&store), open(&store)];
        // What the app does whenever it writes to the storage.
        let mut save = |i: usize, name: &str| {
            let (tabs, recents, versions) = &mut tabs[i];
            if let Some(news) = tabs.news(&store, "versions") {
                versions.adopt(Some(news));
            }
            if let Some(news) = tabs.news(&store, STORE) {
                recents.adopt(Some(news));
            }
            recents.keep(&named(name), None);
            versions.keep(&named(name), i as u64);
            let mut to = tabs.sharing(&mut store);
            to.set_string(STORE, recents.save());
            to.set_string("versions", versions.save());
        };
        save(0, "one");
        save(1, "two");
        save(0, "one, changed");
        save(1, "two, changed");
        let (_, recents, mut versions) = open(&store);
        let names: Vec<_> = recents.list.iter().map(|r| r.doc.name.as_str()).collect();
        assert_eq!(names, ["two, changed", "one, changed"]);
        assert!(["one", "two"].iter().all(|n| versions.save().contains(&format!("\"name\":\"{n}\""))));
    }

    #[test]
    fn only_what_this_tab_has_changed_is_written() {
        let mut store = Store(HashMap::from([("settings".into(), "old".into())]), 9);
        let mut tabs = Tabs::new(Some(&store), &["settings"]);
        store.set_string("settings", "theirs".into());
        tabs.sharing(&mut store).set_string("settings", "old".into());
        assert_eq!(store.0["settings"], "theirs");
        tabs.sharing(&mut store).set_string("settings", "mine".into());
        assert_eq!(store.0["settings"], "mine");
        // What did not fit is tried again.
        tabs.sharing(&mut store).set_string("settings", "much too long".into());
        store.1 = 100;
        tabs.sharing(&mut store).set_string("settings", "much too long".into());
        assert_eq!(store.0["settings"], "much too long");
    }
}
