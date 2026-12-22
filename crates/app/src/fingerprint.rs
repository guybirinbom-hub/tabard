//! A number that stands for what a document shows: the same number, the same picture.
//!
//! It is taken many times in every frame, so nothing is written out as text on the way.

use serde::ser::{self, Serialize};
use std::fmt::{self, Display};
use std::hash::{DefaultHasher, Hash, Hasher};
use tabard_core::Document;

/// Everything about a design that can be seen: not its name and notes. Imported artwork never
/// changes under its key, so its size stands in for its outlines, which can be megabytes.
pub fn fingerprint(doc: &Document) -> u64 {
    // Named one by one, so that nobody can add a field without deciding about it here.
    let Document { version: _, name: _, notes: _, shape, coat, achievement, style, palette, background, assets } = doc;
    let mut h = DefaultHasher::new();
    add(&mut h, &(shape, coat, achievement, style, palette, background));
    for (key, art) in assets {
        (key, art.body.len()).hash(&mut h);
        add(&mut h, &(art.bbox, art.tintable, &art.tints));
    }
    h.finish()
}

/// The same for anything else that has values, such as several things a picture depends on.
pub fn of(value: &impl Serialize) -> u64 {
    let mut h = DefaultHasher::new();
    add(&mut h, value);
    h.finish()
}

fn add(h: &mut DefaultHasher, value: &impl Serialize) {
    // Nothing in it can fail.
    let _ = value.serialize(&mut Feed(h));
}

/// Hands every value to a hasher.
struct Feed<'a>(&'a mut DefaultHasher);

#[derive(Debug)]
struct Never;

impl Display for Never {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("cannot be hashed")
    }
}

impl std::error::Error for Never {}

impl ser::Error for Never {
    fn custom<T: Display>(_: T) -> Never {
        Never
    }
}

macro_rules! plain {
    ($($name:ident: $t:ty),*) => {
        $(fn $name(self, v: $t) -> Result<(), Never> {
            v.hash(self.0);
            Ok(())
        })*
    };
}

impl<'b> ser::Serializer for &mut Feed<'b> {
    type Ok = ();
    type Error = Never;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    plain!(serialize_bool: bool, serialize_i8: i8, serialize_i16: i16, serialize_i32: i32, serialize_i64: i64, serialize_u8: u8,
        serialize_u16: u16, serialize_u32: u32, serialize_u64: u64, serialize_char: char, serialize_str: &str, serialize_bytes: &[u8]);

    fn serialize_f32(self, v: f32) -> Result<(), Never> {
        self.serialize_u32(v.to_bits())
    }

    fn serialize_f64(self, v: f64) -> Result<(), Never> {
        self.serialize_u64(v.to_bits())
    }

    fn serialize_none(self) -> Result<(), Never> {
        self.serialize_u8(0)
    }

    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<(), Never> {
        1u8.hash(self.0);
        v.serialize(self)
    }

    fn serialize_unit(self) -> Result<(), Never> {
        self.serialize_u8(0)
    }

    fn serialize_unit_struct(self, _: &'static str) -> Result<(), Never> {
        self.serialize_u8(0)
    }

    fn serialize_unit_variant(self, _: &'static str, index: u32, _: &'static str) -> Result<(), Never> {
        self.serialize_u32(index)
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(self, _: &'static str, v: &T) -> Result<(), Never> {
        v.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(self, _: &'static str, index: u32, _: &'static str, v: &T) -> Result<(), Never> {
        index.hash(self.0);
        v.serialize(self)
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self, Never> {
        len.hash(self.0);
        Ok(self)
    }

    fn serialize_tuple(self, _: usize) -> Result<Self, Never> {
        Ok(self)
    }

    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, Never> {
        Ok(self)
    }

    fn serialize_tuple_variant(self, _: &'static str, index: u32, _: &'static str, _: usize) -> Result<Self, Never> {
        index.hash(self.0);
        Ok(self)
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Self, Never> {
        len.hash(self.0);
        Ok(self)
    }

    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, Never> {
        Ok(self)
    }

    fn serialize_struct_variant(self, _: &'static str, index: u32, _: &'static str, _: usize) -> Result<Self, Never> {
        index.hash(self.0);
        Ok(self)
    }

    fn collect_str<T: Display + ?Sized>(self, v: &T) -> Result<(), Never> {
        struct Text<'a>(&'a mut DefaultHasher);
        impl fmt::Write for Text<'_> {
            fn write_str(&mut self, s: &str) -> fmt::Result {
                self.0.write(s.as_bytes());
                Ok(())
            }
        }
        let _ = fmt::write(&mut Text(self.0), format_args!("{v}"));
        self.serialize_u8(0xff)
    }
}

macro_rules! parts {
    ($($of:ident: $name:ident),*) => {
        $(impl ser::$of for &mut Feed<'_> {
            type Ok = ();
            type Error = Never;

            fn $name<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Never> {
                v.serialize(&mut **self)
            }

            fn end(self) -> Result<(), Never> {
                Ok(())
            }
        })*
    };
}

parts!(SerializeSeq: serialize_element, SerializeTuple: serialize_element, SerializeTupleStruct: serialize_field, SerializeTupleVariant: serialize_field);

macro_rules! fields {
    ($($of:ident),*) => {
        $(impl ser::$of for &mut Feed<'_> {
            type Ok = ();
            type Error = Never;

            // The names are always the same ones in the same order.
            fn serialize_field<T: Serialize + ?Sized>(&mut self, _: &'static str, v: &T) -> Result<(), Never> {
                1u8.hash(self.0);
                v.serialize(&mut **self)
            }

            fn skip_field(&mut self, _: &'static str) -> Result<(), Never> {
                0u8.hash(self.0);
                Ok(())
            }

            fn end(self) -> Result<(), Never> {
                Ok(())
            }
        })*
    };
}

fields!(SerializeStruct, SerializeStructVariant);

impl ser::SerializeMap for &mut Feed<'_> {
    type Ok = ();
    type Error = Never;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, k: &T) -> Result<(), Never> {
        k.serialize(&mut **self)
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Never> {
        v.serialize(&mut **self)
    }

    fn end(self) -> Result<(), Never> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use tabard_core::{style, templates, Layer};

    /// The text of a design and its fingerprint tell the same designs apart.
    #[test]
    fn as_good_as_the_whole_text() {
        let mut seen: HashMap<u64, String> = HashMap::new();
        let mut check = |doc: &Document| {
            let doc = Document { name: String::new(), notes: String::new(), ..doc.clone() };
            let text = doc.to_json();
            assert_eq!(*seen.entry(fingerprint(&doc)).or_insert_with(|| text.clone()), text);
            assert_eq!(fingerprint(&Document::from_json(&text).unwrap()), fingerprint(&doc));
        };
        for t in templates::all() {
            let mut doc = (t.build)();
            doc.assign_ids();
            check(&doc);
            doc.style.seed += 1;
            check(&doc);
            doc.style.kind = style::ALL[7].id.into();
            check(&doc);
            for i in 0..doc.coat.layers.len() {
                let mut d = doc.clone();
                d.coat.layers[i].visible = false;
                check(&d);
                d.coat.layers[i].name = "x".into();
                check(&d);
                if let Some(t) = d.coat.layers[i].transform_mut() {
                    t.x += 1e-9;
                }
                check(&d);
            }
            doc.coat.layers.push(Layer::charge("lion_rampant", "or"));
            doc.assign_ids();
            check(&doc);
            doc.achievement = Default::default();
            check(&doc);
        }
        assert!(seen.len() > 1000, "{}", seen.len());
    }

    #[test]
    fn a_name_cannot_be_seen() {
        let a = Document::default();
        let b = Document { name: "Another".into(), notes: "x".into(), ..a.clone() };
        assert_eq!(fingerprint(&a), fingerprint(&b));
    }
}
