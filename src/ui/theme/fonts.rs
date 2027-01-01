//! Figtree, and the system's fonts for what it doesn't have.

use super::{
    faces::{Faces, portable_faces, windows_faces},
    tone,
};
use crate::ui::bidi;
use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId, epaint::text::VariationCoords};
use std::sync::Arc;

/// All weights in one file. The digits are for times, see assets/fonts.
const FIGTREE: &[u8] = include_bytes!("../../../assets/fonts/Figtree.ttf");
const FIGTREE_DIGITS: &[u8] = include_bytes!("../../../assets/fonts/Figtree-digits.ttf");
/// F is the mark, L the logo with the name
const MARK: &[u8] = include_bytes!("../../../assets/fonts/mark.ttf");

fn named(name: &str) -> FontFamily {
    FontFamily::Name(name.into())
}

pub fn body(size: f32) -> FontId {
    FontId::new(size, if tone().stage { named("stage") } else { FontFamily::Proportional })
}
pub fn semi(size: f32) -> FontId {
    FontId::new(size, named(if tone().stage { "stage-semibold" } else { "semibold" }))
}
pub fn heavy(size: f32) -> FontId {
    FontId::new(size, named(if tone().stage { "stage-bold" } else { "bold" }))
}
pub fn icon(size: f32) -> FontId {
    FontId::new(size, named("icons"))
}
/// For times, all digits are equally wide
pub fn digits(size: f32) -> FontId {
    FontId::new(size, named("digits"))
}
/// The mark is as high as the font size.
pub fn mark_font(height: f32) -> FontId {
    FontId::new(height, named("mark"))
}

/// For text fields. They need the text in reading order, so right-to-left words can't be put in
/// their places there (see `bidi`) and need one font that has everything.
pub fn typed(text: &str, size: f32) -> FontId {
    if bidi::has_rtl(text) { FontId::new(size, named("rtl")) } else { body(size) }
}

/// Segoe UI Variable has two letters of Hebrew, so words with those would be a mix of two fonts.
pub fn for_rtl(font: &FontId) -> FontId {
    if font.family == named("stage") { FontId::new(font.size, named("rtl")) } else { font.clone() }
}

/// For full screen, and for what Figtree doesn't have. Heavier weights fall back to the regular
/// one.
struct System {
    regular: Vec<String>,
    semibold: Vec<String>,
    bold: Vec<String>,
}

impl System {
    fn new(defs: &FontDefinitions, faces: &Faces) -> Self {
        let eguis = defs.families.get(&FontFamily::Proportional).into_iter().flatten();
        let regular: Vec<String> = faces.text.iter().chain(eguis).chain(&faces.fallback).cloned().collect();
        let starting_with = |head: &Option<String>, then: &[String]| -> Vec<String> {
            head.iter().chain(then).chain(&regular).cloned().collect()
        };
        System {
            semibold: starting_with(&faces.semibold, &[]),
            bold: starting_with(&faces.bold, &faces.fallback_bold),
            regular,
        }
    }
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();
    let portable = cfg!(not(windows)) || std::env::var_os("FEATHER_BUNDLED_FONTS").is_some();
    let faces = if portable { portable_faces(&mut defs) } else { windows_faces(&mut defs) };
    let system = System::new(&defs, &faces);

    defs.font_data.insert("mark".to_owned(), Arc::new(FontData::from_static(MARK)));
    let mut figtree = |key: &str, bytes: &'static [u8], weight: f32| {
        let mut data = FontData::from_static(bytes);
        data.tweak.coords = VariationCoords::new([(b"wght", weight)]);
        defs.font_data.insert(key.to_owned(), Arc::new(data));
        key.to_owned()
    };
    let text = figtree("figtree", FIGTREE, 430.0);
    // fonts with whole alphabets first, see `for_rtl`
    let mut rest = system.regular.clone();
    if !portable {
        rest.retain(|k| !faces.rtl.contains(k));
        rest.splice(0..0, faces.rtl.iter().cloned());
    }
    // one family per weight and use, with its own fonts first
    let families = [
        ("digits", vec![figtree("figtree-digits", FIGTREE_DIGITS, 460.0), text.clone()], &rest),
        ("semibold", vec![figtree("figtree-semibold", FIGTREE, 560.0)], &system.semibold),
        ("bold", vec![figtree("figtree-bold", FIGTREE, 660.0)], &system.bold),
        ("stage", vec![], &system.regular),
        ("stage-semibold", vec![], &system.semibold),
        ("stage-bold", vec![], &system.bold),
        ("rtl", faces.rtl.clone(), &system.regular),
        ("mark", vec!["mark".to_owned()], &system.regular),
        ("icons", faces.icons.iter().cloned().collect(), &system.regular),
    ];
    for (name, mut own, then) in families {
        own.extend(then.iter().cloned());
        defs.families.insert(named(name), own);
    }
    rest.insert(0, text);
    defs.families.insert(FontFamily::Proportional, rest);
    ctx.set_fonts(defs);
}
