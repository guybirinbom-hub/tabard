//! Splits a blazon into words and marks of punctuation.

use super::words::{fold, singular, word};
use std::ops::Range;

/// Longer texts are cut off; the longest real blazons have a few hundred words.
pub const MAX_TOKENS: usize = 1500;

#[derive(Clone, Debug)]
pub struct Tok {
    /// Word in its usual spelling, or one of `, ; : . ( )`, or `"` for a quotation.
    pub w: String,
    /// Singular of the word; the text of a quotation.
    pub s: String,
    /// Bytes in the source.
    pub at: Range<usize>,
}

impl Tok {
    pub fn is_word(&self) -> bool {
        self.w.starts_with(|c: char| c.is_alphanumeric() || c == '#')
    }
}

fn is_letter(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '\'' | '’' | '#')
}

/// Words that are often shortened with a full stop, which then does not end anything.
const SHORT: &[&str] = &[
    "az", "gu", "gul", "arg", "ar", "argt", "sa", "sab", "vt", "purp", "erm", "ppr", "st", "bet", "betw", "ramp", "rampt", "pass", "passt",
    "guard", "eng", "engr", "engd", "ind", "chev", "b", "or",
];

/// The words, and whether something was cut off.
pub fn split(src: &str) -> (Vec<Tok>, bool) {
    let mut out: Vec<Tok> = vec![];
    let mut chars = src.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if out.len() >= MAX_TOKENS {
            return (out, true);
        }
        if is_letter(c) {
            let mut end = i + c.len_utf8();
            while let Some(&(j, d)) = chars.peek() {
                // A point between digits belongs to the number.
                let decimal = d == '.' && src[..j].ends_with(|x: char| x.is_ascii_digit()) && src[j + 1..].starts_with(|x: char| x.is_ascii_digit());
                if !is_letter(d) && !decimal {
                    break;
                }
                end = j + d.len_utf8();
                chars.next();
            }
            let w = word(&src[i..end]);
            if w.is_empty() {
                continue;
            }
            out.push(Tok { s: singular(&w), w, at: i..end });
            continue;
        }
        let mut sym = |w: &str| out.push(Tok { w: w.into(), s: w.into(), at: i..i + c.len_utf8() });
        match c {
            ',' | '/' => sym(","),
            ';' | ':' | '(' | ')' => sym(&c.to_string()),
            '[' | '{' => sym("("),
            ']' | '}' => sym(")"),
            '&' | '+' => sym("and"),
            '.' => {
                let short = out.last().is_some_and(|t| t.at.end == i && SHORT.contains(&fold(&src[t.at.clone()]).as_str()));
                // "Az." in mid-sentence, but "… Or." at the end of one.
                let ends = fold(out.last().map_or("", |t| &src[t.at.clone()])) == "or" && src[i + 1..].trim_start().starts_with(|x: char| x.is_uppercase());
                if !short || ends {
                    out.push(Tok { w: ".".into(), s: ".".into(), at: i..i + 1 });
                }
            }
            '"' | '“' | '”' | '«' => {
                let rest = i + c.len_utf8();
                // One of the French marks within others is part of the text.
                if let Some(n) = src[rest..].find(|x| matches!(x, '"' | '”' | '“') || x == '»' && c == '«') {
                    let close = rest + n;
                    let end = close + src[close..].chars().next().map_or(0, char::len_utf8);
                    out.push(Tok { w: "\"".into(), s: src[rest..close].trim().into(), at: i..end });
                    while chars.peek().is_some_and(|&(j, _)| j < end) {
                        chars.next();
                    }
                }
            }
            _ => {}
        }
    }
    (out, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(s: &str) -> Vec<String> {
        split(s).0.into_iter().map(|t| t.w).collect()
    }

    #[test]
    fn splits_words_and_marks() {
        assert_eq!(words("Az., three Fleurs-de-lys or."), ["az", ",", "three", "fleurs", "de", "lis", "or"]);
        assert_eq!(words("Per pale; Gu. & Or. A lion"), ["per", "pale", ";", "gu", "and", "or", ".", "a", "lion"]);
        assert_eq!(words("the word “Libertas” Or"), ["the", "word", "\"", "or"]);
        assert_eq!(words("2:1.5"), ["2", ":", "1.5"]);
    }

    #[test]
    fn ranges_fit_the_source() {
        let s = "Émaux: é, “ü” «x — ligne…";
        for t in split(s).0 {
            assert!(s.get(t.at.clone()).is_some());
        }
    }
}
