//! The part of `rfd` the app uses, done by the page: the browser's own file chooser and downloads,
//! without the extra window `rfd` puts in front of them.

use super::page;
use wasm_bindgen::JsCast;

#[derive(Clone, Default)]
pub struct AsyncFileDialog {
    /// Like `.svg,.json`.
    accept: String,
    name: String,
}

impl AsyncFileDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_filter(mut self, _what: impl Into<String>, extensions: &[impl ToString]) -> Self {
        for e in extensions {
            self.accept += &format!("{}.{}", if self.accept.is_empty() { "" } else { "," }, e.to_string());
        }
        self
    }

    pub fn set_file_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub async fn pick_file(self) -> Option<FileHandle> {
        let file = page::pick(&self.accept).await.ok().filter(|f| !f.is_null_or_undefined())?;
        let file: page::Picked = file.unchecked_into();
        Some(FileHandle { name: file.name(), data: file.data() })
    }

    /// Nothing to ask: the browser decides where downloads go.
    pub async fn save_file(self) -> Option<FileHandle> {
        Some(FileHandle { name: page::name_for(&self.name), data: vec![] })
    }
}

pub struct FileHandle {
    name: String,
    data: Vec<u8>,
}

impl FileHandle {
    pub fn file_name(&self) -> String {
        self.name.clone()
    }

    pub async fn read(&self) -> Vec<u8> {
        self.data.clone()
    }

    pub async fn write(&self, data: &[u8]) -> Result<(), String> {
        match page::save(&self.name, data).await {
            Ok(_) => Ok(()),
            Err(e) => Err(e.as_string().unwrap_or_else(|| "the browser refused".into())),
        }
    }
}
