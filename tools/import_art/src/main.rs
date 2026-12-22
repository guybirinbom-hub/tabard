//! Rebuilds the charge library from downloaded art.
//!
//!     cargo run --manifest-path tools/import_art/Cargo.toml -- <downloads>
//!
//! `<downloads>` holds `armoria/`, `gameicons/` and `region/` (see docs/CREDITS.md for where they
//! come from). What to take, and how to name and colour it, is decided by the tables in `catalog/`.
//! Writes `crates/core/assets/charges.bin` and `docs/CREDITS.md`.

mod catalog;
mod credits;
mod encode;
mod icons;
mod sources;

use catalog::Row;
use encode::Shape;
use std::path::{Path, PathBuf};

/// One finished charge.
pub struct Charge {
    pub row: Row,
    pub shapes: Vec<Shape>,
    pub width: f64,
    pub height: f64,
    pub author: String,
    pub source: String,
    pub license: String,
    pub commercial: bool,
}

fn main() {
    let downloads = PathBuf::from(std::env::args().nth(1).expect("usage: import_art <downloads>"));
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut charges = vec![];
    for (table, load) in sources::ALL {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("catalog").join(table);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        for row in catalog::parse(&text) {
            match load(&downloads, &row) {
                Ok(c) => charges.push(c),
                Err(e) => eprintln!("{}: {e}", row.file),
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    charges.retain_mut(|c| {
        // A name that is taken: the descriptive phrase makes a good id instead.
        if seen.contains(&c.row.id) {
            c.row.id = catalog::snake(&c.row.blazon.replace(' ', "-").replace(['\'', ','], ""));
        }
        let new = seen.insert(c.row.id.clone());
        if !new {
            eprintln!("duplicate id {}", c.row.id);
        }
        new
    });
    // Drawings of our own, already in the form of the library; they need no credit.
    let own = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("catalog/own.txt")).unwrap();
    let text = encode::library(&charges) + &own;
    let packed = miniz_oxide::deflate::compress_to_vec(text.as_bytes(), 10);
    println!("{} charges, {} KB, {} KB packed", charges.len(), text.len() / 1024, packed.len() / 1024);
    std::fs::write(repo.join("crates/core/assets/charges.bin"), packed).unwrap();
    std::fs::write(repo.join("docs/CREDITS.md"), credits::markdown(&charges)).unwrap();
}
