//! Writing ordinary letters in another alphabet: what is typed as "hello" is set as ᚺᛖᛚᛚᛟ by a
//! font of runes. Designs keep what was typed; only the outlines are made from what is written.
//!
//! This goes letter by letter and sound by sound, as people do with their names. It translates
//! nothing. Characters that are not Latin pass through, so runes that were pasted stay as they are.

use std::borrow::Cow;

/// An alphabet that Latin letters can be written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Alphabet {
    /// The 24 runes of the oldest inscriptions.
    Elder,
    /// The 16 runes of the Viking age, which share one sign between similar sounds.
    Younger,
    /// The Old English runes.
    Futhorc,
    /// The dotted runes of the Middle Ages, one for every Latin letter.
    Medieval,
    Ogham,
    Greek,
    Cyrillic,
    Georgian,
    Armenian,
    Hebrew,
    Arabic,
    Devanagari,
    Thai,
    Ethiopic,
}

use Alphabet::*;

/// Sounds and their signs, "th ᚦ", longest first where one begins like another. Every table has
/// each of a to z.
const ELDER: &str = "th ᚦ|ng ᛜ|ei ᛇ|qu ᚲᚹ|ck ᚲ|ph ᚠ|a ᚨ|b ᛒ|c ᚲ|d ᛞ|e ᛖ|f ᚠ|g ᚷ|h ᚺ|i ᛁ|j ᛃ|k ᚲ|l ᛚ|m ᛗ|n ᚾ|o ᛟ|p ᛈ|q ᚲ|r ᚱ|s ᛊ|t ᛏ|u ᚢ|v ᚹ|w ᚹ|x ᚲᛊ|y ᛁ|z ᛉ\
    |æ ᚨ|ä ᚨ|å ᚨ|ø ᛟ|ö ᛟ|œ ᛟ|ü ᚢ|ï ᛇ";
const YOUNGER: &str = "th ᚦ|ng ᚾᚴ|qu ᚴᚢ|ck ᚴ|ph ᚠ|a ᛅ|b ᛒ|c ᚴ|d ᛏ|e ᛁ|f ᚠ|g ᚴ|h ᚼ|i ᛁ|j ᛁ|k ᚴ|l ᛚ|m ᛘ|n ᚾ|o ᚬ|p ᛒ|q ᚴ|r ᚱ|s ᛋ|t ᛏ|u ᚢ|v ᚢ|w ᚢ|x ᚴᛋ|y ᚢ|z ᛋ\
    |æ ᛅ|ä ᛅ|å ᚬ|ø ᚢ|ö ᚢ|œ ᚢ|ü ᚢ";
const FUTHORC: &str = "th ᚦ|ng ᛝ|ea ᛠ|eo ᛇ|io ᛡ|ia ᛡ|ae ᚫ|oe ᛟ|qu ᛢ|ck ᛣ|ph ᚠ|a ᚪ|b ᛒ|c ᚳ|d ᛞ|e ᛖ|f ᚠ|g ᚷ|h ᚻ|i ᛁ|j ᛄ|k ᛣ|l ᛚ|m ᛗ|n ᚾ|o ᚩ|p ᛈ|q ᛢ|r ᚱ|s ᛋ|t ᛏ|u ᚢ|v ᚠ|w ᚹ|x ᛉ|y ᚣ|z ᛋ\
    |æ ᚫ|ä ᚫ|å ᚩ|ø ᛟ|ö ᛟ|œ ᛟ|ü ᚣ";
const MEDIEVAL: &str = "th ᚦ|a ᛆ|b ᛒ|c ᛍ|d ᛑ|e ᛂ|f ᚠ|g ᚵ|h ᚼ|i ᛁ|j ᛁ|k ᚴ|l ᛚ|m ᛘ|n ᚿ|o ᚮ|p ᛔ|q ᛩ|r ᚱ|s ᛋ|t ᛐ|u ᚢ|v ᚡ|w ᚥ|x ᚴᛋ|y ᛦ|z ᛎ\
    |ð ᚧ|æ ᛅ|ä ᛅ|å ᚮ|ø ᚯ|ö ᚯ|œ ᚯ|ü ᛦ";
const OGHAM: &str = "ng ᚍ|ea ᚕ|oi ᚖ|ui ᚗ|ia ᚘ|ae ᚙ|qu ᚊ|ck ᚉ|ph ᚃ|a ᚐ|b ᚁ|c ᚉ|d ᚇ|e ᚓ|f ᚃ|g ᚌ|h ᚆ|i ᚔ|j ᚔ|k ᚉ|l ᚂ|m ᚋ|n ᚅ|o ᚑ|p ᚚ|q ᚊ|r ᚏ|s ᚄ|t ᚈ|u ᚒ|v ᚃ|w ᚒ|x ᚉᚄ|y ᚔ|z ᚎ|æ ᚙ|œ ᚖ";
const GREEK: &str = "th θ|ph φ|ch χ|kh χ|sh σ|ps ψ|ks ξ|ck κ|ou ου|oo ου|qu κυ|a α|b β|c κ|d δ|e ε|f φ|g γ|h χ|i ι|j ι|k κ|l λ|m μ|n ν|o ο|p π|q κ|r ρ|s σ|t τ|u υ|v β|w ω|x ξ|y υ|z ζ";
const CYRILLIC: &str = "shch щ|sh ш|ch ч|zh ж|kh х|ts ц|tz ц|ph ф|ck к|qu кв|ya я|yu ю|yo ё|ye е|ee и|oo у|ay ай|ey ей|oy ой|uy уй|a а|b б|c к|d д|e е|f ф|g г|h х|i и|j й|k к|l л|m м|n н|o о|p п|q к|r р|s с|t т|u у|v в|w в|x кс|y и|z з\
    |ä э|æ э|ö ё|ø ё|œ ё|ü ю";
const GEORGIAN: &str = "sh შ|ch ჩ|ts ც|tz წ|dz ძ|zh ჟ|kh ხ|gh ღ|th თ|ph ფ|ck კ|qu ქვ|a ა|b ბ|c კ|d დ|e ე|f ფ|g გ|h ჰ|i ი|j ჯ|k კ|l ლ|m მ|n ნ|o ო|p პ|q ქ|r რ|s ს|t ტ|u უ|v ვ|w ვ|x ქს|y ი|z ზ";
const ARMENIAN: &str = "sh շ|ch չ|ts ց|tz ծ|dz ձ|zh ժ|kh խ|gh ղ|th թ|ph փ|ck կ|qu քվ|ya յա|ye յե|yi յի|yo յո|yu յու|ay այ|ey եյ|oy ոյ|uy ույ|a ա|b բ|c կ|d դ|e ե|f ֆ|g գ|h հ|i ի|j ջ|k կ|l լ|m մ|n ն|o ո|p պ|q ք|r ր|s ս|t տ|u ու|v վ|w վ|x քս|y ի|z զ";
const HEBREW: &str = "sh ש|ch ח|kh ח|tz צ|ts צ|th ת|ph פ|ck ק|oo ו|ee י|ou ו|qu קו|a א|b ב|c ק|d ד|e |f פ|g ג|h ה|i י|j י|k ק|l ל|m מ|n נ|o ו|p פ|q ק|r ר|s ס|t ט|u ו|v ב|w ו|x קס|y י|z ז";
const ARABIC: &str = "sh ش|ch تش|kh خ|gh غ|dh ذ|th ث|ph ف|ck ك|oo و|ee ي|ou و|qu كو|aa ا|a ا|b ب|c ك|d د|e ي|f ف|g غ|h ه|i ي|j ج|k ك|l ل|m م|n ن|o و|p ب|q ق|r ر|s س|t ت|u و|v ف|w و|x كس|y ي|z ز";
/// Consonants only, like the next two: the vowels follow rules of their own.
const DEVANAGARI: &str = "chh छ|ksh क्ष|kh ख|gh घ|ch च|jh झ|th थ|dh ध|ph फ|bh भ|sh श|ck क|qu क्व|b ब|c क|d ड|f फ|g ग|h ह|j ज|k क|l ल|m म|n न|p प|q क|r र|s स|t ट|v व|w व|x क्स|y य|z ज";
const THAI: &str = "sh ช|ch ช|kh ข|th ท|ph พ|ng ง|ck ก|qu คว|b บ|c ค|d ด|f ฟ|g ก|h ฮ|j จ|k ค|l ล|m ม|n น|p ป|q ค|r ร|s ส|t ต|v ว|w ว|x กซ|y ย|z ซ";
const ETHIOPIC: &str = "sh ሸ|ch ቸ|zh ዠ|ts ጸ|th ተ|ph ፈ|ck ከ|kh ኀ|b በ|c ከ|d ደ|f ፈ|g ገ|h ሀ|j ጀ|k ከ|l ለ|m መ|n ነ|p ፐ|q ቀ|r ረ|s ሰ|t ተ|v ቨ|w ወ|x ክሰ|y የ|z ዘ";

impl Alphabet {
    fn table(self) -> &'static str {
        match self {
            Elder => ELDER,
            Younger => YOUNGER,
            Futhorc => FUTHORC,
            Medieval => MEDIEVAL,
            Ogham => OGHAM,
            Greek => GREEK,
            Cyrillic => CYRILLIC,
            Georgian => GEORGIAN,
            Armenian => ARMENIAN,
            Hebrew => HEBREW,
            Arabic => ARABIC,
            Devanagari => DEVANAGARI,
            Thai => THAI,
            Ethiopic => ETHIOPIC,
        }
    }

    pub fn is_runes(self) -> bool {
        matches!(self, Elder | Younger | Futhorc | Medieval)
    }

    /// The script, as in "Written in …".
    pub fn name(self) -> &'static str {
        match self {
            Elder => "runes",
            Younger => "Viking age runes",
            Futhorc => "Old English runes",
            Medieval => "medieval runes",
            Ogham => "Ogham",
            Greek => "Greek letters",
            Cyrillic => "Cyrillic letters",
            Georgian => "Georgian letters",
            Armenian => "Armenian letters",
            Hebrew => "Hebrew letters",
            Arabic => "Arabic letters",
            Devanagari => "Devanagari",
            Thai => "Thai letters",
            Ethiopic => "Ethiopic letters",
        }
    }

    /// Its entry in [`super::SCRIPTS`].
    pub fn script(self) -> &'static str {
        match self {
            Elder | Younger | Futhorc | Medieval => "Runes",
            Ogham => "Ogham",
            Greek => "Greek",
            Cyrillic => "Cyrillic",
            Georgian => "Georgian",
            Armenian => "Armenian",
            Hebrew => "Hebrew",
            Arabic => "Arabic",
            Devanagari => "Devanagari",
            Thai => "Thai",
            Ethiopic => "Ethiopic",
        }
    }
}

/// `text` as `alphabet` writes it. In runes, `between` takes the place of spaces unless empty.
pub(super) fn write<'t>(text: &'t str, alphabet: Alphabet, between: &str) -> Cow<'t, str> {
    let divided = alphabet.is_runes() && !between.is_empty() && text.contains(' ');
    if !divided && !text.chars().any(is_ours) {
        return text.into();
    }
    text.split('\n').map(|l| line(l, alphabet, between)).collect::<Vec<_>>().join("\n").into()
}

/// Characters that are rewritten: Latin letters and the signs of a keyboard.
fn is_ours(c: char) -> bool {
    c.is_ascii_graphic() || is_latin(c) || matches!(c, '‐'..='‟' | '…' | '«' | '»')
}

fn is_latin(c: char) -> bool {
    c.is_ascii_alphabetic() || (c.is_alphabetic() && matches!(c as u32, 0xc0..=0x24f | 0x1e00..=0x1eff))
}

/// A Latin letter without its accents, in lower case.
fn plain(c: char) -> &'static str {
    /// Letters after the one they are a kind of.
    const KINDS: &[&str] = &[
        "aàáâãäåāăąǎǟǡǻȁȃȧạảấầẩẫậắằẳẵặ", "bḃḅɓƀ", "cçćĉċčƈ", "dďđḋḍḏḑɗ", "eèéêëēĕėęěȅȇȩẹẻẽếềểễệəǝ", "fḟƒ", "gĝğġģǥǧǵḡ", "hĥħȟḣḥḧḩḫ",
        "iìíîïĩīĭįıǐȉȋịỉ", "jĵǰȷ", "kķĸǩḱḳḵƙ", "lĺļľŀłḷḹḻḽƚ", "mḿṁṃ", "nñńņňŉǹṅṇṉṋ", "oòóôõöøōŏőơǒǫǭǿȍȏȫȭȯȱọỏốồổỗộớờởỡợ", "pṕṗƥ", "qɋ",
        "rŕŗřȑȓṙṛṝṟ", "sśŝşšșſṡṣ", "tţťŧțṫṭṯṱẗ", "uùúûüũūŭůűųưǔǖǘǚǜȕȗụủứừửữự", "vṽṿʋ", "wŵẁẃẅẇẉẘ", "xẋẍ", "yýÿŷȳẏẙỳỵỷỹƴ", "zźżžẑẓẕƶ",
        "æǽǣ", "œ", "þ", "ð", "ßẞ", "ŋ", "ĳ",
    ];
    const FOLDED: &[(&str, &str)] = &[("æ", "ae"), ("œ", "oe"), ("þ", "th"), ("ð", "th"), ("ß", "ss"), ("ŋ", "ng"), ("ĳ", "ij")];
    let first = |k: &'static str| k.char_indices().nth(1).map_or(k, |(i, _)| &k[..i]);
    let small = c.to_lowercase().next().unwrap_or(c);
    let base = KINDS.iter().find(|k| k.contains(small)).map_or("", |k| first(k));
    FOLDED.iter().find(|f| f.0 == base).map_or(base, |f| f.1)
}

/// A letter to be written, in lower case, and whether it was a capital.
type Letter = (char, bool);

/// Plain letters, keeping those that the alphabet has a sign of its own for.
fn letters(word: &[char], alphabet: Alphabet) -> Vec<Letter> {
    let table = alphabet.table();
    let own = |c: char| !c.is_ascii() && table.split('|').any(|e| e.starts_with(c));
    let mut out: Vec<Letter> = vec![];
    for &c in word {
        let small = c.to_lowercase().next().unwrap_or(c);
        if own(small) {
            out.push((small, c.is_uppercase()));
        } else {
            out.extend(plain(c).chars().map(|p| (p, c.is_uppercase())));
        }
    }
    let vowel = |l: Option<&Letter>| l.is_some_and(|l| "aeiouyæøåäöüœï".contains(l.0));
    for i in 0..out.len() {
        let next = out.get(i + 1).copied();
        out[i].0 = match out[i].0 {
            // As in "city"; the Irish always said k.
            'c' if alphabet != Ogham && alphabet != Medieval && next.is_some_and(|l| "eiyæäöœ".contains(l.0)) => 's',
            // As in "year", where it is no vowel.
            'y' if !matches!(alphabet, Medieval | Cyrillic | Georgian | Armenian | Arabic | Devanagari | Thai | Ethiopic) && vowel(next.as_ref()) && !vowel(i.checked_sub(1).and_then(|b| out.get(b))) => 'j',
            c => c,
        };
    }
    out
}

/// The sign for the sound that `rest` begins with, and how many letters that takes.
fn sound(table: &'static str, rest: &[Letter]) -> Option<(usize, &'static str)> {
    table.split('|').find_map(|e| {
        let (sound, sign) = e.split_once(' ')?;
        let n = sound.chars().count();
        (rest.len() >= n && sound.chars().zip(rest).all(|(a, b)| a == b.0)).then_some((n, sign))
    })
}

fn word(word: &[char], alphabet: Alphabet, out: &mut String) {
    let l = letters(word, alphabet);
    match alphabet {
        Devanagari => return devanagari(&l, out),
        Thai => return thai(&l, out),
        Ethiopic => return ethiopic(&l, out),
        _ => {}
    }
    let all_capitals = l.len() > 1 && l.iter().all(|l| l.1);
    let mut i = 0;
    while i < l.len() {
        let Some((n, sign)) = sound(alphabet.table(), &l[i..]) else {
            i += 1;
            continue;
        };
        let (start, end) = (i == 0, i + n == l.len());
        let sign = match (alphabet, sign) {
            (Greek, "σ") if end && !start && !l[i].1 => "ς",
            (Armenian, "ե") if start && l.len() > n => "է",
            (Armenian, "ո") if start && l.len() > n => "օ",
            // Hebrew and Arabic words do not begin with a bare vowel, and five Hebrew letters
            // have a form for the end of a word.
            // Both write a doubled consonant once, and in Hebrew the last one has a form of its own.
            (Hebrew, _) if n == 1 && !"aeiou".contains(l[i].0) && l.get(i + 1).is_some_and(|b| b.0 == l[i].0) => "",
            (Hebrew, "") if start => "א",
            (Hebrew, "") if end => "ה",
            (Hebrew, "ו") if start && "ou".contains(l[i].0) => "או",
            (Hebrew, "י") if start && l[i].0 == 'i' => "אי",
            (Hebrew, "מ") if end && !start => "ם",
            (Hebrew, "נ") if end && !start => "ן",
            (Hebrew, "צ") if end && !start => "ץ",
            (Hebrew, "פ") if end && !start && l[i].0 == 'f' => "ף",
            (Arabic, "ي") if start && "ei".contains(l[i].0) => "إي",
            (Arabic, "و") if start && "ou".contains(l[i].0) => "أو",
            (Arabic, "ا") if start => if n == 2 { "آ" } else { "أ" },
            (Arabic, _) if i > 0 && l[i].0 == l[i - 1].0 && !"aeiou".contains(l[i].0) => "",
            // So did rune carvers. It matters for this sign, as two of them are the badge of the SS.
            (_, "ᛋ") if out.ends_with('ᛋ') => "",
            _ => sign,
        };
        if all_capitals {
            out.extend(sign.chars().flat_map(char::to_uppercase));
        } else if l[i].1 && alphabet != Georgian {
            let mut c = sign.chars();
            out.extend(c.next().into_iter().flat_map(char::to_uppercase));
            out.extend(c);
        } else {
            // Georgian capitals only stand together.
            out.push_str(sign);
        }
        i += n;
    }
}

/// Vowels as they are read: doubled and paired ones first.
fn vowel(rest: &[Letter]) -> Option<(usize, &'static str)> {
    const VOWELS: &str = "aa aa|ai ai|au au|ee ii|ii ii|oo uu|uu uu|ou uu|a a|e e|i i|o o|u u";
    sound(VOWELS, rest)
}

/// Consonants carry an a; other vowels are signs on them, and a stroke joins those without any.
fn devanagari(l: &[Letter], out: &mut String) {
    let (mut i, mut bare) = (0, false);
    while i < l.len() {
        if let Some((n, v)) = vowel(&l[i..]) {
            let last = i + n == l.len();
            i += n;
            let (own, sign) = match v {
                "a" => ("अ", if last { "ा" } else { "" }),
                "aa" => ("आ", "ा"),
                "i" => ("इ", if last { "ी" } else { "ि" }),
                "ii" => ("ई", "ी"),
                "u" => ("उ", "ु"),
                "uu" => ("ऊ", "ू"),
                "e" => ("ए", "े"),
                "ai" => ("ऐ", "ै"),
                "o" => ("ओ", "ो"),
                _ => ("औ", "ौ"),
            };
            out.push_str(if bare { sign } else { own });
            bare = false;
        } else if let Some((n, sign)) = sound(DEVANAGARI, &l[i..]) {
            // A final y sounds as a vowel.
            if l[i].0 == 'y' && bare && i + n == l.len() {
                out.push('ी');
                return;
            }
            if bare {
                out.push('्');
            }
            out.push_str(sign);
            (i, bare) = (i + n, true);
        } else {
            i += 1;
        }
    }
}

/// Some vowels stand before the consonant that they follow in speech.
fn thai(l: &[Letter], out: &mut String) {
    let mut i = 0;
    while i < l.len() {
        let consonant = sound(THAI, &l[i..]);
        let (n, sign) = consonant.unwrap_or((0, "อ"));
        let Some((m, v)) = vowel(&l[i + n..]) else {
            out.push_str(if consonant.is_some() { sign } else { "" });
            i += n.max(1);
            continue;
        };
        i += n + m;
        let end = i == l.len();
        // The short sign for a needs a consonant after it that closes the syllable.
        let closed = sound(THAI, &l[i..]).is_some_and(|(n, _)| vowel(&l[i + n..]).is_none());
        let (before, after) = match v {
            "a" if closed => ("", "ั"),
            "a" | "aa" => ("", "า"),
            "i" => ("", if end { "ี" } else { "ิ" }),
            "ii" => ("", "ี"),
            "u" => ("", "ุ"),
            "uu" => ("", "ู"),
            "e" => ("เ", ""),
            "ai" => ("ไ", ""),
            "o" => ("โ", ""),
            _ => ("เ", "า"),
        };
        // The vowel goes in front of the last consonant only.
        let split = sign.char_indices().last().map_or(0, |c| c.0);
        out.push_str(&sign[..split]);
        out.push_str(before);
        out.push_str(&sign[split..]);
        out.push_str(after);
    }
}

/// Every consonant has seven forms in a row, one for each vowel.
fn ethiopic(l: &[Letter], out: &mut String) {
    let mut i = 0;
    while i < l.len() {
        let consonant = sound(ETHIOPIC, &l[i..]);
        let (n, sign) = consonant.unwrap_or((0, "አ"));
        let v = vowel(&l[i + n..]);
        if consonant.is_none() && v.is_none() {
            i += 1;
            continue;
        }
        let mut chars: Vec<char> = sign.chars().collect();
        let form = match v.map(|v| v.1) {
            None => 5,
            Some("a") if consonant.is_none() => 0,
            Some("a" | "aa" | "ai" | "au") => 3,
            Some("e") => 4,
            Some("i" | "ii") => 2,
            Some("o") => 6,
            Some(_) => 1,
        };
        if let Some(c) = chars.last_mut() {
            *c = char::from_u32(*c as u32 + form).unwrap_or(*c);
        }
        out.extend(chars);
        i += n + v.map_or(0, |v| v.0);
    }
}

fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '’' | '‘' | 'ʼ' | '`' | '´')
}

fn line(text: &str, alphabet: Alphabet, between: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        // "Jarl's" is one word; accents that are typed on their own belong to the letter before.
        let joins = |j: usize| is_apostrophe(c[j]) && j > 0 && is_latin(c[j - 1]) && c.get(j + 1).is_some_and(|&n| is_latin(n));
        let n = (i..c.len()).take_while(|&j| is_latin(c[j]) || (j > i && (joins(j) || matches!(c[j] as u32, 0x300..=0x36f)))).count();
        if n > 0 {
            let w: Vec<char> = c[i..i + n].iter().copied().filter(|&c| is_latin(c)).collect();
            word(&w, alphabet, &mut out);
            i += n;
        } else {
            sign(c[i], alphabet, &mut out);
            i += 1;
        }
    }
    match alphabet {
        Ogham => stem(&out),
        a if a.is_runes() => divide(&out, between),
        _ => out,
    }
}

/// Digits and punctuation.
fn sign(c: char, alphabet: Alphabet, out: &mut String) {
    let digit = |zero: u32| c.to_digit(10).and_then(|d| char::from_u32(zero + d));
    match alphabet {
        // Carvers separated words with dots and crosses, and had no other punctuation.
        a if a.is_runes() => out.push(match c {
            '.' | ',' | '-' | '–' | '—' | '·' | '•' | '"' | '“' | '”' | '„' | '«' | '»' => '᛫',
            _ if is_apostrophe(c) => '᛫',
            ':' | ';' | '/' | '\\' | '|' | '…' => '᛬',
            '&' | '+' | '*' => '᛭',
            '_' => ' ',
            _ => c,
        }),
        // Whatever has no strokes of its own leaves a gap on the stem line, or a knot.
        Ogham => out.push(match c {
            '0'..='9' => c,
            '&' | '+' | '*' | '#' | '@' | '!' | '?' | '%' | '$' | '=' | '•' => '·',
            _ if c.is_ascii() || is_apostrophe(c) || matches!(c, '–' | '—' | '…' | '“' | '”' | '„' | '«' | '»') => '\u{1680}',
            _ => c,
        }),
        Arabic => out.push(match c {
            ',' => '،',
            ';' => '؛',
            '?' => '؟',
            _ => digit(0x660).unwrap_or(c),
        }),
        Devanagari => out.push(digit(0x966).unwrap_or(c)),
        Thai => out.push(digit(0xe50).unwrap_or(c)),
        _ => out.push(c),
    }
}

/// Dividers take the place of the spaces around them, and `between` that of the other spaces.
fn divide(text: &str, between: &str) -> String {
    let divider = |c: char| matches!(c, '᛫' | '᛬' | '᛭');
    let c: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        let run = c[i..].iter().take_while(|&&x| x == ' ' || divider(x)).count();
        if run == 0 {
            out.push(c[i]);
            i += 1;
            continue;
        }
        let gap = &c[i..i + run];
        match gap.iter().filter(|&&x| divider(x)).max() {
            Some(&d) if gap.contains(&' ') || run == 1 => out.push(d),
            // "..." and the like, as typed.
            Some(_) => out.extend(gap),
            None if between.is_empty() || i == 0 || i + run == c.len() => out.extend(gap),
            None => out.push_str(between),
        }
        i += run;
    }
    out
}

/// Runs the stem line through the spaces and puts a feather at either end.
fn stem(text: &str) -> String {
    let words: Vec<&str> = text.split([' ', '\u{1680}']).filter(|w| !w.is_empty()).collect();
    let (first, last) = (text.starts_with('᚛'), text.ends_with('᚜'));
    let body = if words.is_empty() { "\u{1680}".into() } else { words.join("\u{1680}") };
    if text.trim().is_empty() && !text.contains('\u{1680}') {
        return text.into();
    }
    format!("{}{body}{}", if first { "" } else { "᚛" }, if last { "" } else { "᚜" })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Alphabet; 14] = [Elder, Younger, Futhorc, Medieval, Ogham, Greek, Cyrillic, Georgian, Armenian, Hebrew, Arabic, Devanagari, Thai, Ethiopic];

    #[test]
    fn tables_are_whole() {
        for a in ALL {
            let sounds: Vec<&str> = a.table().split('|').map(|e| e.split_once(' ').unwrap_or_else(|| panic!("{a:?} {e}")).0).collect();
            for c in 'a'..='z' {
                let vowel = "aeiou".contains(c) && matches!(a, Devanagari | Thai | Ethiopic);
                assert!(vowel || sounds.contains(&c.to_string().as_str()), "{a:?} lacks {c}");
            }
            for (i, s) in sounds.iter().enumerate() {
                assert!(!sounds[..i].iter().any(|b| s.starts_with(b)), "{a:?}: {s} is never reached");
            }
        }
    }

    #[test]
    fn runes() {
        let w = |s, a| write(s, a, "").into_owned();
        for (typed, elder) in [
            ("hello", "ᚺᛖᛚᛚᛟ"),
            ("HELLO", "ᚺᛖᛚᛚᛟ"),
            ("Harald", "ᚺᚨᚱᚨᛚᛞ"),
            ("Thor the king", "ᚦᛟᚱ ᚦᛖ ᚲᛁᛜ"),
            ("Leif Erikson", "ᛚᛇᚠ ᛖᚱᛁᚲᛊᛟᚾ"),
            ("quick brown fox", "ᚲᚹᛁᚲ ᛒᚱᛟᚹᚾ ᚠᛟᚲᛊ"),
            ("city, year", "ᛊᛁᛏᛁ᛫ᛃᛖᚨᚱ"),
            ("Jarl’s Æsir", "ᛃᚨᚱᛚᛊ ᚨᛊᛁᚱ"),
            ("Þórr & Oðinn", "ᚦᛟᚱᚱ᛭ᛟᚦᛁᚾᚾ"),
            ("Éowyn Ångström Groß", "ᛖᛟᚹᛁᚾ ᚨᛜᛊᛏᚱᛟᛗ ᚷᚱᛟᛊᛊ"),
            ("e\u{301}a", "ᛖᚨ"),
            ("Est. 1066", "ᛖᛊᛏ᛫1066"),
            ("a\nb", "ᚨ\nᛒ"),
        ] {
            assert_eq!(w(typed, Elder), elder, "{typed}");
        }
        assert_eq!(w("Harald king", Younger), "ᚼᛅᚱᛅᛚᛏ ᚴᛁᚾᚴ");
        assert_eq!(w("The year queen", Futhorc), "ᚦᛖ ᛄᛠᚱ ᛢᛖᛖᚾ");
        assert_eq!(w("abcdefghijklmnopqrstuvwxyz", Medieval), "ᛆᛒᛍᛑᛂᚠᚵᚼᛁᛁᚴᛚᛘᚿᚮᛔᛩᚱᛋᛐᚢᚡᚥᚴᛋᛦᛎ");
    }

    #[test]
    fn two_s_runes_never_stand_together() {
        for a in [Elder, Younger, Futhorc, Medieval] {
            for s in ["Ross", "ROSS", "Jazz", "boss's sister", "Hesse szasz", "Max Sax", "ßs", "grass snake", "s's", "Ross-Smith"] {
                for between in ["", "᛫"] {
                    assert!(!write(s, a, between).contains("ᛋᛋ"), "{a:?} {s}");
                }
            }
        }
        assert_eq!(write("Ross", Younger, ""), "ᚱᚬᛋ");
    }

    #[test]
    fn written_runes_stay() {
        for a in ALL {
            for s in ["ᚺᚨᚱᚨᛚᛞ ᛫ ᚱᚢᚾᚨ", "᚛ᚉᚂᚐᚅᚅ᚜", "", " ", "Ж 國"] {
                assert_eq!(write(s, a, ""), s);
            }
        }
        assert_eq!(write("ᚺᚨ ᚱᚨ rune", Elder, ""), "ᚺᚨ ᚱᚨ ᚱᚢᚾᛖ");
    }

    #[test]
    fn dividers() {
        assert_eq!(write("ulf the red", Elder, "᛫"), "ᚢᛚᚠ᛫ᚦᛖ᛫ᚱᛖᛞ");
        assert_eq!(write("ulf, the red", Elder, "᛬"), "ᚢᛚᚠ᛫ᚦᛖ᛬ᚱᛖᛞ");
        assert_eq!(write("ᚢᛚᚠ ᚱᛖᛞ", Elder, "᛭"), "ᚢᛚᚠ᛭ᚱᛖᛞ");
        assert_eq!(write("a b", Greek, "᛭"), "α β");
    }

    #[test]
    fn ogham() {
        let w = |s| write(s, Ogham, "").into_owned();
        assert_eq!(w("clann"), "᚛ᚉᚂᚐᚅᚅ᚜");
        assert_eq!(w("Éire go brách!"), "᚛ᚓᚔᚏᚓ\u{1680}ᚌᚑ\u{1680}ᚁᚏᚐᚉᚆ·᚜");
        assert_eq!(w("."), "᚛\u{1680}᚜");
        assert_eq!(w("a\nb"), "᚛ᚐ᚜\n᚛ᚁ᚜");
    }

    #[test]
    fn other_scripts() {
        for (a, typed, written) in [
            (Greek, "Eleutheria Marcos", "Ελευθερια Μαρκος"),
            (Greek, "THALASSA", "ΘΑΛΑΣΣΑ"),
            (Cyrillic, "Moskva Sasha", "Москва Саша"),
            (Cyrillic, "Harry", "Харри"),
            (Georgian, "Tamar", "ტამარ"),
            (Georgian, "TAMAR", "ᲢᲐᲛᲐᲠ"),
            (Armenian, "Ani Hayk", "Անի Հայկ"),
            (Armenian, "Yerevan", "Յերեվան"),
            (Georgian, "Yana", "იანა"),
            (Arabic, "Yasmin", "ياسمين"),
            (Arabic, "Muhammad Aaron", "موهاماد آرون"),
            (Hebrew, "Shalom", "שאלום"),
            (Hebrew, "hello", "הלו"),
            (Hebrew, "Mohammed Ann", "מוהאמד אן"),
            (Greek, "Khalil Shalom", "Χαλιλ Σαλομ"),
            (Thai, "Shalom Khalil", "ชาโลม ขาลิล"),
            (Thai, "Alexander", "อาเลกซันเดร"),
            (Arabic, "Salam 12", "سالام ١٢"),
            (Devanagari, "Harald", "हरल्ड"),
            (Devanagari, "namaste", "नमस्टे"),
            (Thai, "hello", "เฮลโล"),
            (Ethiopic, "hello", "ሄልሎ"),
        ] {
            assert_eq!(write(typed, a, ""), written, "{typed}");
        }
    }

    #[test]
    fn nothing_typed_is_lost() {
        for a in ALL {
            for c in (0x21..0x7f).chain(0xc0..0x250).chain(0x1e00..0x1f00).filter_map(char::from_u32).filter(|c| c.is_ascii() || c.is_alphabetic()) {
                let s = write(&c.to_string(), a, "").into_owned();
                let shown = !s.trim().is_empty();
                // Rare letters of African and other languages may be left to other fonts.
                assert!(shown || c == '_' || (c as u32) >= 0x180, "{a:?} drops {c}");
            }
        }
    }
}
