//! Reads the command line: words, `--name value` and `--name=value`.

/// An option of some commands.
pub struct Opt {
    pub name: &'static str,
    /// What the value looks like; `None` for switches.
    pub value: Option<&'static str>,
    pub help: &'static str,
}

const fn opt(name: &'static str, value: &'static str, help: &'static str) -> Opt {
    Opt { name, value: Some(value), help }
}

const fn switch(name: &'static str, help: &'static str) -> Opt {
    Opt { name, value: None, help }
}

pub const OPTIONS: &[Opt] = &[
    opt("size", "PIXELS", "longer side of the picture (default: 2048, scenes 1600, films 560)"),
    opt("dpi", "N", "printing resolution, noted in PNG and JPEG and used for PDF (default 300)"),
    opt("cm", "WIDTH", "width on paper; pixels follow from --dpi, and a PDF page gets this width"),
    opt("page", "NAME", "PDF page: fit, a5, a4, a3, letter, legal, tabloid or WIDTHxHEIGHT in mm"),
    opt("style", "ID", "draw in another style (tabard-cli list styles)"),
    opt("background", "COLOUR", "#rrggbb, or none for a transparent picture"),
    opt("margin", "PERCENT", "space around the design (default: as designed)"),
    opt("quality", "1-100", "JPEG quality (default 92)"),
    switch("flat", "plain colours without light and texture"),
    switch("bare", "only the shield or flag, without helm, supporters, motto…"),
    switch("no-frame", "without the frame"),
    opt("to", "FORMAT", "png, jpg, webp, svg, pdf, ico, icns or tabard"),
    opt("out", "FOLDER", "where to write (default: next to each file)"),
    opt("theme", "ID", "kind of design (tabard-cli list themes; default: any)"),
    opt("mood", "ID", "feeling of an invented design (tabard-cli list moods)"),
    opt("charge", "NAME", "what an invented design shows, such as stag (tabard-cli list charges)"),
    opt("colours", "A/B", "tinctures an invented design uses, such as azure/or"),
    opt("seed", "N", "same number, same result (default 1)"),
    opt("count", "N", "how many (default 1)"),
    opt("busy", "0-100", "from very simple to very busy (default 50)"),
    switch("achievement", "with helm, crest, supporters…"),
    switch("strict", "keep the rule of tincture"),
    opt("shape", "ID", "shape of the field (tabard-cli list shapes)"),
    opt("color", "COLOUR", "colour of the thing itself: shirt, wax, leather…"),
    opt("metal", "NAME", "gold, silver, bronze or copper"),
    opt("text", "TEXT", "lettering, where the scene has some"),
    opt("wind", "0-100", "0 droops from the pole, 100 stands straight out (default 85)"),
    opt("waves", "0-200", "depth of the waves (default 100)"),
    opt("sky", "NAME", "day, sunset, night, storm or plain; with plain, --background sets the colour (default day)"),
    opt("seconds", "N", "length of the loop (default 2)"),
    opt("fps", "N", "frames per second (default 20)"),
    switch("banner", "hang it from a crossbar instead of a pole"),
    switch("help", "show this help"),
];

#[derive(Debug, Default, PartialEq)]
pub struct Args {
    pub words: Vec<String>,
    options: Vec<(&'static str, String)>,
}

impl Args {
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
        let mut out = Args::default();
        let mut args = args.into_iter();
        while let Some(a) = args.next() {
            // A lone dash is standard input, and "-5" a number.
            let Some(name) = a.strip_prefix("--").or(if a == "-h" { Some("help") } else { None }) else {
                if a.len() > 1 && a.starts_with('-') && a.parse::<f64>().is_err() {
                    return Err(format!("unknown option {a}"));
                }
                out.words.push(a);
                continue;
            };
            if name.is_empty() {
                out.words.extend(args);
                break;
            }
            let (name, inline) = name.split_once('=').map_or((name, None), |(n, v)| (n, Some(v.to_string())));
            let known = OPTIONS.iter().find(|o| o.name == name).ok_or_else(|| unknown(name))?;
            let value = match (known.value, inline) {
                (None, Some(_)) => return Err(format!("--{name} takes no value")),
                (None, None) => String::new(),
                (Some(_), Some(v)) => v,
                (Some(hint), None) => args.next().ok_or_else(|| format!("--{name} needs a value: --{name} {hint}"))?,
            };
            out.options.push((known.name, value));
        }
        Ok(out)
    }

    /// Complains about options that a command does not have.
    pub fn allow(&self, names: &[&str]) -> Result<(), String> {
        match self.options.iter().find(|(n, _)| *n != "help" && !names.contains(n)) {
            Some((n, _)) => Err(format!("--{n} has no effect here")),
            None => Ok(()),
        }
    }

    pub fn has(&self, name: &str) -> bool {
        self.options.iter().any(|(n, _)| *n == name)
    }

    /// The last value given wins.
    pub fn get(&self, name: &str) -> Option<&str> {
        debug_assert!(OPTIONS.iter().any(|o| o.name == name), "{name}");
        self.options.iter().rev().find(|(n, _)| *n == name).map(|(_, v)| v.as_str())
    }

    /// A number within limits.
    pub fn number(&self, name: &str, range: std::ops::RangeInclusive<f64>) -> Result<Option<f64>, String> {
        let Some(text) = self.get(name) else { return Ok(None) };
        let v: f64 = text.trim_end_matches('%').parse().map_err(|_| format!("--{name}: {text:?} is not a number"))?;
        if range.contains(&v) {
            Ok(Some(v))
        } else {
            Err(format!("--{name} must be between {} and {}", range.start(), range.end()))
        }
    }

    pub fn number_or(&self, name: &str, range: std::ops::RangeInclusive<f64>, default: f64) -> Result<f64, String> {
        Ok(self.number(name, range)?.unwrap_or(default))
    }
}

fn unknown(name: &str) -> String {
    match nearest(name, OPTIONS.iter().map(|o| o.name)) {
        Some(n) => format!("unknown option --{name}; did you mean --{n}?"),
        None => format!("unknown option --{name}"),
    }
}

/// The most similar word, if one is close enough to be a typing mistake.
pub fn nearest<'a>(word: &str, list: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let best = list.into_iter().map(|w| (distance(word, w), w)).min()?;
    (best.0 <= 1 + word.chars().count() / 4).then_some(best.1)
}

/// Levenshtein distance.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut before = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let change = before + (ca != *cb) as usize;
            before = row[j + 1];
            row[j + 1] = change.min(before + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Result<Args, String> {
        Args::parse(line.split_whitespace().map(String::from))
    }

    #[test]
    fn words_and_options_in_any_order() {
        let a = parse("render --size 512 in.tabard --flat out.png --style=flat --size=64").unwrap();
        assert_eq!(a.words, ["render", "in.tabard", "out.png"]);
        assert_eq!((a.get("size"), a.get("style"), a.get("dpi")), (Some("64"), Some("flat"), None));
        assert!(a.has("flat") && !a.has("bare"));
        assert_eq!(a.allow(&["size", "flat", "style"]), Ok(()));
        assert!(a.allow(&["size", "flat"]).unwrap_err().contains("--style"));
    }

    #[test]
    fn dashes() {
        assert_eq!(parse("render - -5 -- --size").unwrap().words, ["render", "-", "-5", "--size"]);
        assert!(parse("-h").unwrap().has("help"));
        assert!(parse("-x").is_err());
    }

    #[test]
    fn mistakes_are_explained() {
        assert_eq!(parse("--sise 3").unwrap_err(), "unknown option --sise; did you mean --size?");
        assert_eq!(parse("--qwertyuiop").unwrap_err(), "unknown option --qwertyuiop");
        assert!(parse("--size").unwrap_err().contains("PIXELS"));
        assert!(parse("--flat=1").unwrap_err().contains("no value"));
    }

    #[test]
    fn numbers_have_limits() {
        let a = parse("--size 12 --quality high --margin 5% --dpi NaN").unwrap();
        assert_eq!(a.number("size", 1.0..=99.0), Ok(Some(12.0)));
        assert!(a.number("size", 20.0..=99.0).unwrap_err().contains("between 20 and 99"));
        assert!(a.number("quality", 1.0..=100.0).unwrap_err().contains("not a number"));
        assert_eq!(a.number_or("margin", 0.0..=100.0, 1.0), Ok(5.0));
        assert_eq!(a.number_or("cm", 0.0..=100.0, 1.0), Ok(1.0));
        assert!(a.number("dpi", 1.0..=100.0).is_err());
    }

    #[test]
    fn similar_words() {
        assert_eq!(nearest("mokup", ["mockup", "wave"]), Some("mockup"));
        assert_eq!(nearest("xyz", ["mockup", "wave"]), None);
        assert_eq!((distance("", "abc"), distance("kitten", "sitting")), (3, 3));
    }
}
