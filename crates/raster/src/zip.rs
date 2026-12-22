//! Writes ZIP archives.

/// A file for [`write`]: path inside the archive, with `/` between folders, and content.
pub type Entry = (String, Vec<u8>);

/// 1 January 1980, the earliest date the format knows: the same input gives the same file.
const DATE: u16 = 0x21;
/// Names are UTF-8.
const FLAGS: u16 = 0x800;
const VERSION: u16 = 20;

struct Packed<'a> {
    name: String,
    crc: u32,
    size: u32,
    method: u16,
    data: std::borrow::Cow<'a, [u8]>,
    offset: u32,
}

/// Packs the files; pictures that are already compressed are stored as they are.
pub fn write(files: &[Entry]) -> Result<Vec<u8>, String> {
    if files.len() > u16::MAX as usize {
        return Err("too many files for one ZIP archive".into());
    }
    let mut out = vec![];
    let mut names: Vec<String> = vec![];
    let mut packed = vec![];
    for (name, data) in files {
        let name = unique(clean(name), &names);
        names.push(name.clone());
        let mut p = pack(name, data)?;
        p.offset = u32::try_from(out.len()).map_err(|_| TOO_BIG)?;
        out.extend(b"PK\x03\x04");
        header(&mut out, &p);
        out.extend(p.name.as_bytes());
        out.extend(p.data.iter());
        // Only the directory is needed from here on.
        p.data = Default::default();
        packed.push((p, out.len()));
    }
    let start = u32::try_from(out.len()).map_err(|_| TOO_BIG)?;
    for (p, end) in &packed {
        let stored = end - p.offset as usize - 30 - p.name.len();
        directory_entry(&mut out, p, stored as u32);
    }
    let length = out.len() as u32 - start;
    let n = files.len() as u16;
    out.extend(b"PK\x05\x06");
    [0, 0, n, n].iter().for_each(|v| out.extend(v.to_le_bytes()));
    [length, start].iter().for_each(|v| out.extend(v.to_le_bytes()));
    out.extend([0, 0]);
    Ok(out)
}

const TOO_BIG: &str = "the files are too large for one ZIP archive (4 GB); choose a smaller size";

fn pack(name: String, data: &[u8]) -> Result<Packed<'_>, String> {
    let (size, crc) = (u32::try_from(data.len()).map_err(|_| TOO_BIG)?, crc32(data));
    let small = if data.starts_with(b"\x89PNG") { vec![] } else { miniz_oxide::deflate::compress_to_vec(data, 6) };
    let (method, data) = if small.is_empty() || small.len() >= data.len() { (0, data.into()) } else { (8, small.into()) };
    Ok(Packed { name, crc, size, method, data, offset: 0 })
}

fn header(out: &mut Vec<u8>, p: &Packed) {
    common(out, p, p.data.len() as u32);
    out.extend([0, 0]);
}

/// Fields that the local header and the directory have in common.
fn common(out: &mut Vec<u8>, p: &Packed, stored: u32) {
    [VERSION, FLAGS, p.method, 0, DATE].iter().for_each(|v| out.extend(v.to_le_bytes()));
    [p.crc, stored, p.size].iter().for_each(|v| out.extend(v.to_le_bytes()));
    out.extend((p.name.len() as u16).to_le_bytes());
}

fn directory_entry(out: &mut Vec<u8>, p: &Packed, stored: u32) {
    out.extend(b"PK\x01\x02");
    out.extend(VERSION.to_le_bytes());
    common(out, p, stored);
    // Extra field, comment, disk, attributes.
    out.extend([0; 2 + 2 + 2 + 2 + 4]);
    out.extend(p.offset.to_le_bytes());
    out.extend(p.name.as_bytes());
}

/// A relative path without anything that could escape the folder it is unpacked in.
fn clean(name: &str) -> String {
    let parts: Vec<String> = name
        .split(['/', '\\'])
        .map(|p| p.chars().filter(|c| !c.is_control() && !"<>:\"|?*".contains(*c)).take(120).collect::<String>())
        .map(|p| p.trim_end_matches('.').trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();
    if parts.is_empty() { "file".into() } else { parts.join("/") }
}

/// Adds a number before the extension while the name is taken.
fn unique(name: String, taken: &[String]) -> String {
    let same = |n: &String| taken.iter().any(|t| t.eq_ignore_ascii_case(n));
    if !same(&name) {
        return name;
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) if !name[i..].contains('/') => name.split_at(i),
        _ => (name.as_str(), ""),
    };
    (2..).map(|i| format!("{stem} {i}{ext}")).find(|n| !same(n)).expect("endless")
}

fn crc32(data: &[u8]) -> u32 {
    const TABLE: [u32; 256] = {
        let mut t = [0; 256];
        let mut i = 0;
        while i < 256 {
            let (mut c, mut k) = (i as u32, 0);
            while k < 8 {
                c = if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
                k += 1;
            }
            t[i] = c;
            i += 1;
        }
        t
    };
    !data.iter().fold(!0, |c, b| TABLE[((c ^ *b as u32) & 255) as usize] ^ (c >> 8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_of_the_standard_test_text() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn names_are_safe_and_unique() {
        assert_eq!(clean("../../etc/pass:wd"), "etc/passwd");
        assert_eq!(clean("C:\\x\\..\\y.png"), "C/x/y.png");
        assert_eq!(clean("..//"), "file");
        let taken = ["a.png".to_string(), "a 2.png".into()];
        assert_eq!(unique("A.png".into(), &taken), "A 3.png");
        assert_eq!(unique("b.c/d".into(), &["b.c/d".into()]), "b.c/d 2");
    }

    /// Reads the archive back through its directory.
    fn read(zip: &[u8]) -> Vec<Entry> {
        let u16_at = |i: usize| u16::from_le_bytes([zip[i], zip[i + 1]]) as usize;
        let u32_at = |i: usize| u32::from_le_bytes(zip[i..i + 4].try_into().unwrap()) as usize;
        let end = zip.len() - 22;
        assert_eq!(&zip[end..end + 4], b"PK\x05\x06");
        let (n, mut at) = (u16_at(end + 10), u32_at(end + 16));
        assert_eq!(at + u32_at(end + 12), end);
        (0..n)
            .map(|_| {
                assert_eq!(&zip[at..at + 4], b"PK\x01\x02");
                let (method, crc, stored, size) = (u16_at(at + 10), u32_at(at + 16), u32_at(at + 20), u32_at(at + 24));
                let (name_len, local) = (u16_at(at + 28), u32_at(at + 42));
                let name = String::from_utf8(zip[at + 46..at + 46 + name_len].to_vec()).unwrap();
                assert_eq!(&zip[local..local + 4], b"PK\x03\x04");
                assert_eq!(&zip[local + 30..local + 30 + name_len], name.as_bytes());
                let from = local + 30 + name_len + u16_at(local + 28);
                let raw = &zip[from..from + stored];
                let data = if method == 0 { raw.to_vec() } else { miniz_oxide::inflate::decompress_to_vec(raw).unwrap() };
                assert_eq!((data.len(), crc32(&data) as usize), (size, crc));
                at += 46 + name_len;
                (name, data)
            })
            .collect()
    }

    #[test]
    fn round_trip() {
        let png = [b"\x89PNG".as_slice(), &[7; 500]].concat();
        let files = vec![("a/wappen ü.svg".to_string(), b"<svg/>".repeat(200)), ("b.png".into(), png), ("empty.txt".into(), vec![])];
        let zip = write(&files).unwrap();
        assert_eq!(read(&zip), files);
        assert!(zip.len() < 500 + 700);
        assert_eq!(read(&write(&[]).unwrap()), vec![]);
        assert_eq!(zip, write(&files).unwrap());
    }
}
