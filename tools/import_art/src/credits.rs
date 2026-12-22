//! Writes docs/CREDITS.md.

use crate::Charge;
use std::collections::BTreeMap;
use std::fmt::Write;

const INTRO: &str = "\
# Credits

Made by `tools/import_art`; do not edit by hand.

The charge library mixes art from several collections. Tabard recolours, outlines and scales it.
Inside the app, `charges::credits` lists the works a particular design uses.

**Before publishing or selling a design**, check the licences of its charges. *NC* and unknown
licences do not allow commercial use, *SA* asks for the same licence on what you make from it, and
all *BY* licences ask you to name the author.

## Collections

* [Armoria](https://github.com/Azgaar/armoria) by Azgaar: heraldic charges by many hands, most of
  them from [WappenWiki](https://wappenwiki.org) and Wikimedia Commons. Each file names its source,
  author and licence, and they are kept with every charge.
* [Game-icons.net](https://game-icons.net): CC BY 3.0 (a few CC0), by the authors listed below.
  Tabard adds solid backing and engraved lines to the original one-colour icons.
* [region-flags](https://github.com/fonttools/region-flags): flags from Wikimedia Commons in the
  public domain. Tabard takes single emblems from them.
* Tabard's own parametric charges are drawn by the program and free of conditions.

Fonts have their licences next to them in `crates/core/assets/fonts`.
";

pub fn markdown(charges: &[Charge]) -> String {
    let mut out = String::from(INTRO);
    let mut licenses: BTreeMap<(&str, bool), usize> = BTreeMap::new();
    let mut authors: BTreeMap<(&str, &str), Vec<&Charge>> = BTreeMap::new();
    for c in charges {
        *licenses.entry((&c.license, c.commercial)).or_default() += 1;
        authors.entry((&c.license, &c.author)).or_default().push(c);
    }
    out.push_str("\n## Licences\n\n| Licence | Charges | Commercial use |\n|---|---:|---|\n");
    for ((name, commercial), n) in &licenses {
        let _ = writeln!(out, "| {name} | {n} | {} |", if *commercial { "yes" } else { "no" });
    }
    out.push_str("\n## Authors\n\n| Author | Licence | Charges |\n|---|---|---:|\n");
    for ((license, author), list) in &authors {
        let _ = writeln!(out, "| {} | {license} | {} |", cell(author), list.len());
    }
    out.push_str("\n## Every charge\n");
    for ((license, author), list) in &authors {
        let _ = write!(out, "\n**{}**, {license}: ", cell(author));
        let links: Vec<String> = list
            .iter()
            .map(|c| if c.source.starts_with("http") { format!("[{}](<{}>)", c.row.id, c.source) } else { c.row.id.clone() })
            .collect();
        out.push_str(&links.join(", "));
        out.push('\n');
    }
    out
}

/// Text that cannot break the table.
fn cell(s: &str) -> String {
    s.replace('|', "/").replace(['\n', '<', '>'], " ")
}
