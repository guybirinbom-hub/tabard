//! The long work of the export dialog. See [`crate::errand`].

use super::plan::{self, Choices, Goal, Preview, Size, Source, Study};
use crate::errand::{shared, Errand, Facts, Freight};
use crate::task::Progress;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tabard_core::Document;
use tabard_raster::{pixelate, Image, Look};

impl shared::OfDesign for Source {
    fn of(doc: Document) -> Source {
        Source::new(doc)
    }

    fn doc(&self) -> &Document {
        &self.doc
    }
}

impl Freight for Preview {
    fn load(self, out: &mut Vec<u8>) {
        Facts((self.true_size, self.crisp)).load(out);
        self.pictures.into_iter().map(|s| (Facts(s.caption), s.image)).collect::<Vec<_>>().load(out);
    }

    fn unload(from: &mut &[u8]) -> Option<Self> {
        let Facts((true_size, crisp)) = Freight::unload(from)?;
        let pictures: Vec<(Facts<String>, Image)> = Freight::unload(from)?;
        let pictures = pictures.into_iter().map(|(caption, image)| plan::Shown { image, caption: caption.0 }).collect();
        Some(Preview { pictures, true_size, crisp })
    }
}

/// Finds out what can be said about a design, and draws the pixel art for its tile.
#[derive(Serialize, Deserialize)]
pub struct Examine {
    #[serde(with = "shared")]
    pub src: Arc<Source>,
}

impl Errand for Examine {
    const NAME: &'static str = "export: examine";
    type Result = (Facts<Study>, Image);

    fn run(self, _: &Progress) -> Result<Self::Result, String> {
        let study = Study::of(&self.src.doc)?;
        let art = Look { flat: true, ..Look::cut_out() }.draw(&self.src.doc, 420)?;
        Ok((Facts(study), pixelate(&art, 26, 12)))
    }
}

/// What is to be exported, and how.
#[derive(Clone, Serialize, Deserialize)]
pub struct Order {
    #[serde(with = "shared")]
    pub src: Arc<Source>,
    pub choices: Choices,
    pub study: Study,
}

/// An errand that takes an order to a function.
macro_rules! orders {
    ($($(#[$doc:meta])* $name:ident($id:literal) -> $result:ty = $run:expr;)*) => {$(
        $(#[$doc])*
        #[derive(Serialize, Deserialize)]
        pub struct $name(pub Order);

        impl Errand for $name {
            const NAME: &'static str = $id;
            type Result = $result;

            fn run(self, p: &Progress) -> Result<$result, String> {
                let Order { src, choices, study } = &self.0;
                let run: fn(&Source, &Choices, &Study, &Progress) -> Result<$result, String> = $run;
                run(src, choices, study, p)
            }
        }
    )*};
}

orders! {
    /// Draws what the dialog shows.
    Show("export: show") -> (Facts<Goal>, Preview) = |src, c, study, p| Ok((Facts(c.goal), plan::preview(src, c, study, p)?));
    /// Measures what is drawn with the choices: height / width.
    Measure("export: measure") -> Facts<f32> = |src, c, _, _| c.ratio(&src.doc).map(Facts);
    /// Estimates the size of the file.
    Weigh("export: weigh") -> Facts<Size> = |src, c, study, p| plan::estimate(src, c, study, p).map(Facts);
    /// Makes the file.
    Make("export: make") -> Vec<u8> = plan::make;
    /// Makes a picture for the clipboard.
    Copy("export: copy") -> Option<Image> = plan::picture;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errand::by_post;
    use tabard_core::Coat;

    #[test]
    fn orders_work_by_post() {
        let src = Arc::new(Source::new(Document::new("Test", "heater", Coat::plain("gules"))));
        let (Facts(study), tile) = by_post(Examine { src: src.clone() }).unwrap();
        assert!(study.ratio > 1.0 && tile.width > 0);
        let choices = Choices { pixels: 64, ..Default::default() };
        let order = Order { src, choices, study };
        let (goal, shown) = by_post(Show(order.clone())).unwrap();
        assert!(goal.0 == Goal::Online && shown.pictures.len() == 1);
        assert_eq!(by_post(Measure(order.clone())).unwrap().0, order.study.ratio);
        assert!(by_post(Weigh(order.clone())).unwrap().0 .0 > 0);
        assert!(by_post(Copy(order.clone())).unwrap().is_some());
        assert!(by_post(Make(order)).unwrap().starts_with(b"\x89PNG"));
    }
}
