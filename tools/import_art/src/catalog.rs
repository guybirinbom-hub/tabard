//! The hand-written tables that decide what is imported and what it is called.

#[derive(Clone, Default)]
pub struct Row {
    pub file: String,
    pub id: String,
    pub group: String,
    /// "Lion rampant"
    pub name: String,
    /// "lion rampant", "lions rampant"
    pub blazon: String,
    pub plural: String,
    /// Natural colours for the main, second and third areas.
    pub proper: Vec<u32>,
    pub tags: String,
    /// `swap` exchanges the main and second areas, so that a sword's main colour is its blade.
    /// `2=` and `3=` set default colours: a tincture, `metal` or `dark`.
    pub options: String,
}

/// Tab-separated: file, group, name, proper, tags, and optionally id and options.
pub fn parse(text: &str) -> Vec<Row> {
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let mut c: Vec<&str> = l.split('\t').collect();
            assert!(c.len() >= 4, "too few columns: {l}");
            c.resize(7, "");
            let (blazon, plural) = names(c[2]);
            let (blazon, plural) = (proper_nouns(&blazon), proper_nouns(&plural));
            let id = if c[5].is_empty() { snake(c[0].rsplit('/').next().unwrap()) } else { c[5].into() };
            Row {
                file: c[0].into(),
                id,
                group: c[1].into(),
                name: blazon[..1].to_uppercase() + &blazon[1..],
                blazon,
                plural,
                proper: c[3].split(',').filter(|s| *s != "-" && !s.is_empty()).map(pigment).collect(),
                tags: c[4].into(),
                options: c[6].into(),
            }
        })
        .collect()
}

/// "lion* rampant" → lion rampant, lions rampant. "wolf/wolves rampant" → both forms; a slash
/// without a common rest gives two whole phrases.
fn names(s: &str) -> (String, String) {
    if let Some((a, b)) = s.split_once('/') {
        // The shorter side shares what follows it: "bunch/bunches of grapes".
        let rest = b.split_once(' ').map_or("", |x| x.1);
        if !a.contains(' ') && !rest.is_empty() {
            return (format!("{a} {rest}"), b.into());
        }
        return (a.into(), b.into());
    }
    (s.replace('*', ""), s.replace('*', "s"))
}

fn proper_nouns(s: &str) -> String {
    const NOUNS: &str = "fuji africa europe australia america americas asia egypt samarra asclepius hannes horus \
        jerusalem maltese latin celtic corinthian bactrian st james toulouse greek roman egyptian viking \
        spartan canada ionic doric triton burgundy carolingian vitruvian penrose gothic";
    let cap = |w: &str| if NOUNS.split_whitespace().any(|n| n == w) { w[..1].to_uppercase() + &w[1..] } else { w.into() };
    s.split(' ').map(cap).collect::<Vec<String>>().join(" ")
}

/// camelCase or kebab-case to snake_case, digits apart: `bookClosed2` → `book_closed_2`.
pub fn snake(s: &str) -> String {
    let mut o = String::new();
    let mut prev = ' ';
    for c in s.chars() {
        let split = c.is_ascii_uppercase() || (c.is_ascii_digit() && !prev.is_ascii_digit());
        if !c.is_ascii_alphanumeric() {
            o.push('_');
        } else {
            if split && !o.is_empty() && !o.ends_with('_') {
                o.push('_');
            }
            o.push(c.to_ascii_lowercase());
        }
        prev = c;
    }
    o
}

/// Natural colours, chosen to sit with the default palette: pigments, not RGB primaries.
#[rustfmt::skip]
fn pigment(name: &str) -> u32 {
    match name {
        "white" => 0xeee6d6, "ivory" => 0xe9dfc4, "bone" => 0xdccfae, "silver" => 0xc9ccd0,
        "black" => 0x2b2628, "grey" => 0x85837f, "slate" => 0x4b5560, "stone" => 0xb3a78f,
        "iron" => 0x5b5f66, "steel" => 0xaab2bc, "bronze" => 0xa9763a, "gold" => 0xd5a23c,
        "brown" => 0x7a4b2a, "darkbrown" => 0x4d3121, "russet" => 0xa4522a, "tawny" => 0xc18a3e,
        "fawn" => 0xb98d5c, "sand" => 0xcfae78, "wood" => 0x8a5b33, "terracotta" => 0xb2613a,
        "horn" => 0xa98f66, "straw" => 0xd6ad4f, "skin" => 0xdcb08d, "brownskin" => 0x9a6644,
        "red" => 0xa3271f, "crimson" => 0x8f2434, "orange" => 0xcd6f25, "yellow" => 0xe2b93c,
        "pink" => 0xd08c93, "purple" => 0x5d3468, "thistle" => 0x855089,
        "green" => 0x3f7044, "darkgreen" => 0x274d35, "leaf" => 0x4c7a3a, "olive" => 0x76763c,
        "seagreen" => 0x3d7d74, "blue" => 0x2d5490, "navy" => 0x223456, "sky" => 0x7fa9c4,
        "water" => 0x3f7ca0,
        _ => panic!("unknown pigment {name}"),
    }
}
