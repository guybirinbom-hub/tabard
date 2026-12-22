//! Everything outside the field.

use crate::app::App;
use crate::widgets::heading;
use eframe::egui::Ui;
use tabard_core::*;

pub fn show(app: &mut App, ui: &mut Ui) {
    heading(ui, "Around the field");
    fn switch<T: Default>(ui: &mut Ui, name: &str, v: &mut Option<T>) {
        let mut on = v.is_some();
        if ui.checkbox(&mut on, name).changed() {
            *v = on.then(T::default);
        }
    }
    let a: &mut Achievement = &mut app.studio.doc.achievement;
    switch(ui, "Helm", &mut a.helm);
    switch(ui, "Mantling", &mut a.mantling);
    switch(ui, "Crown", &mut a.crown);
    switch(ui, "Crest", &mut a.crest);
    let mut on = a.supporters.is_some();
    if ui.checkbox(&mut on, "Supporters").changed() {
        a.supporters = on.then(|| Supporters { dexter: Some(Default::default()), sinister: Some(Default::default()) });
    }
    switch(ui, "Compartment", &mut a.compartment);
    switch(ui, "Motto", &mut a.motto);
    switch(ui, "Slogan above", &mut a.slogan);
    switch(ui, "Pavilion", &mut a.pavilion);
    switch(ui, "Behind the shield", &mut a.behind);
    switch(ui, "Wreath", &mut a.wreath);
    switch(ui, "Collar", &mut a.collar);
    switch(ui, "Flag pole", &mut a.hardware);
}
