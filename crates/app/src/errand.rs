//! Work described by data. On the desktop a thread does it; the browser hands it to a web worker,
//! which has a memory of its own, so that everything has to travel there and back as bytes.

use crate::task::Progress;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tabard_raster::Image;

/// A new kind also needs a line in [`ERRANDS`].
pub trait Errand: Serialize + DeserializeOwned + Send + 'static {
    const NAME: &'static str;
    type Result: Freight;

    fn run(self, progress: &Progress) -> Result<Self::Result, String>;
}

type Perform = fn(&str, &Progress) -> Result<Vec<u8>, String>;

/// Everything a web worker can be sent for.
const ERRANDS: [(&str, Perform); 18] = {
    use crate::{mockups, panels::export::errands as export, panels::import, styles::palettes, vision, wave};
    const fn entry<E: Errand>() -> (&'static str, Perform) {
        (E::NAME, perform::<E>)
    }
    [
        entry::<export::Examine>(),
        entry::<export::Show>(),
        entry::<export::Measure>(),
        entry::<export::Weigh>(),
        entry::<export::Make>(),
        entry::<export::Copy>(),
        entry::<mockups::DrawScene>(),
        entry::<mockups::SaveScene>(),
        entry::<mockups::SaveScenes>(),
        entry::<wave::Weave>(),
        entry::<wave::SetStage>(),
        entry::<wave::PaintSkies>(),
        entry::<wave::Record>(),
        entry::<vision::Look>(),
        entry::<vision::Large>(),
        entry::<import::Read>(),
        entry::<import::Trace>(),
        entry::<palettes::TakeColors>(),
    ]
};

fn perform<E: Errand>(order: &str, p: &Progress) -> Result<Vec<u8>, String> {
    let errand: E = serde_json::from_str(order).map_err(|e| e.to_string())?;
    let mut out = vec![];
    errand.run(p)?.load(&mut out);
    Ok(out)
}

/// Runs an errand that arrived as text.
#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
pub fn perform_by_name(name: &str, order: &str, p: &Progress) -> Result<Vec<u8>, String> {
    let (_, perform) = ERRANDS.iter().find(|e| e.0 == name).ok_or_else(|| format!("unknown errand {name}"))?;
    perform(order, p)
}

/// What an errand can bring back.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub trait Freight: Sized + Send + 'static {
    fn load(self, out: &mut Vec<u8>);
    /// Takes itself off the front.
    fn unload(from: &mut &[u8]) -> Option<Self>;
}

fn put(bytes: &[u8], out: &mut Vec<u8>) {
    out.extend((bytes.len() as u32).to_le_bytes());
    out.extend(bytes);
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn take<'a>(from: &mut &'a [u8]) -> Option<&'a [u8]> {
    let (n, rest) = from.split_first_chunk()?;
    let (bytes, rest) = rest.split_at_checked(u32::from_le_bytes(*n) as usize)?;
    *from = rest;
    Some(bytes)
}

/// Small things travel as JSON.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Facts<T>(pub T);

impl<T: Serialize + DeserializeOwned + Send + 'static> Freight for Facts<T> {
    fn load(self, out: &mut Vec<u8>) {
        put(&serde_json::to_vec(&self.0).unwrap_or_default(), out);
    }

    fn unload(from: &mut &[u8]) -> Option<Self> {
        serde_json::from_slice(take(from)?).ok().map(Facts)
    }
}

/// Contents of a file.
impl Freight for Vec<u8> {
    fn load(self, out: &mut Vec<u8>) {
        put(&self, out);
    }

    fn unload(from: &mut &[u8]) -> Option<Self> {
        take(from).map(<[u8]>::to_vec)
    }
}

impl Freight for Image {
    fn load(self, out: &mut Vec<u8>) {
        Facts((self.width, self.height)).load(out);
        put(&self.rgba, out);
    }

    fn unload(from: &mut &[u8]) -> Option<Self> {
        let Facts((width, height)) = Freight::unload(from)?;
        let rgba = take(from)?.to_vec();
        (rgba.len() as u64 == width as u64 * height as u64 * 4).then_some(Image { width, height, rgba })
    }
}

impl<T: Freight> Freight for Vec<T> {
    fn load(self, out: &mut Vec<u8>) {
        Facts(self.len()).load(out);
        self.into_iter().for_each(|x| x.load(out));
    }

    fn unload(from: &mut &[u8]) -> Option<Self> {
        let Facts(n) = Facts::<usize>::unload(from)?;
        (0..n).map(|_| T::unload(from)).collect()
    }
}

impl<T: Freight> Freight for Option<T> {
    fn load(self, out: &mut Vec<u8>) {
        self.into_iter().collect::<Vec<T>>().load(out);
    }

    fn unload(from: &mut &[u8]) -> Option<Self> {
        Some(Vec::unload(from)?.pop())
    }
}

impl<A: Freight, B: Freight> Freight for (A, B) {
    fn load(self, out: &mut Vec<u8>) {
        self.0.load(out);
        self.1.load(out);
    }

    fn unload(from: &mut &[u8]) -> Option<Self> {
        Some((A::unload(from)?, B::unload(from)?))
    }
}

/// Something worked out from a design that several errands in a row need. It travels as the design;
/// a web worker keeps the last one.
pub mod shared {
    use super::*;
    use serde::{Deserializer, Serializer};
    use std::any::Any;
    use std::cell::RefCell;
    use std::sync::Arc;
    use tabard_core::Document;

    pub trait OfDesign: Send + Sync + 'static {
        fn of(doc: Document) -> Self;
        fn doc(&self) -> &Document;
    }

    thread_local! {
        static LAST: RefCell<Option<Arc<dyn Any + Send + Sync>>> = const { RefCell::new(None) };
    }

    pub fn serialize<T: OfDesign, S: Serializer>(x: &Arc<T>, s: S) -> Result<S::Ok, S::Error> {
        x.doc().serialize(s)
    }

    pub fn deserialize<'de, T: OfDesign, D: Deserializer<'de>>(d: D) -> Result<Arc<T>, D::Error> {
        let doc = Document::deserialize(d)?;
        let last = LAST.with_borrow(|l| l.clone()).and_then(|l| l.downcast::<T>().ok()).filter(|l| *l.doc() == doc);
        Ok(last.unwrap_or_else(|| {
            let new = Arc::new(T::of(doc));
            LAST.set(Some(new.clone()));
            new
        }))
    }
}

/// Does an errand the way a web worker would.
#[cfg(test)]
pub fn by_post<E: Errand>(errand: E) -> Result<E::Result, String> {
    let order = serde_json::to_string(&errand).map_err(|e| e.to_string())?;
    let bytes = perform_by_name(E::NAME, &order, &Progress::ignored())?;
    let mut rest = bytes.as_slice();
    let result = E::Result::unload(&mut rest).ok_or("spoiled on the way")?;
    if rest.is_empty() { Ok(result) } else { Err("something is left over".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn freight_arrives_whole() {
        let img = |n: u8| Image::new(n as u32, 2, [n, 1, 2, 3]);
        let goods = (Facts(("name".to_string(), 0.1_f32)), (vec![img(1), img(3)], (Some(img(2)), vec![7_u8, 8])));
        let mut bytes = vec![];
        goods.clone().load(&mut bytes);
        type Goods = (Facts<(String, f32)>, (Vec<Image>, (Option<Image>, Vec<u8>)));
        assert_eq!(Goods::unload(&mut bytes.as_slice()), Some(goods));
        for n in 0..bytes.len() {
            assert_eq!(Goods::unload(&mut &bytes[..n]), None, "{n}");
        }
    }

    #[test]
    fn names_are_unique() {
        for (i, (name, _)) in ERRANDS.iter().enumerate() {
            assert!(ERRANDS[..i].iter().all(|e| e.0 != *name), "{name}");
        }
        assert!(perform_by_name("nonsense", "", &Progress::ignored()).is_err());
    }
}
