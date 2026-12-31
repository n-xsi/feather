//! The typefaces: Figtree, and what the system has for everything it can't write.

use super::{
    faces::{Faces, portable_faces, windows_faces},
    tone,
};
use crate::ui::bidi;
use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId, epaint::text::VariationCoords};
use std::sync::Arc;

/// Feather's typeface, in one file for every weight, and its digits for times (see assets/fonts).
const FIGTREE: &[u8] = include_bytes!("../../../assets/fonts/Figtree.ttf");
const FIGTREE_DIGITS: &[u8] = include_bytes!("../../../assets/fonts/Figtree-digits.ttf");
/// The app's mark as the letter F, and with the name beside it as L.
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
/// For times: every digit is equally wide.
pub fn digits(size: f32) -> FontId {
    FontId::new(size, named("digits"))
}
/// For the app's mark and logo: the mark is as high as the font's size.
pub fn mark_font(height: f32) -> FontId {
    FontId::new(height, named("mark"))
}

/// For text while it's typed. A text field needs its text in reading order, so nothing can put
/// right-to-left words in their places there (see `bidi`): they get a font that has it all.
pub fn typed(text: &str, size: f32) -> FontId {
    if bidi::has_rtl(text) { FontId::new(size, named("rtl")) } else { body(size) }
}

/// `font` for a right-to-left word. In regular weight the full-screen player's font won't do: Segoe
/// UI Variable has two letters of Hebrew, and words with those would come from two fonts.
pub fn for_rtl(font: &FontId) -> FontId {
    if font.family == named("stage") { FontId::new(font.size, named("rtl")) } else { font.clone() }
}

/// The system's faces in each weight: what the full-screen player is set in, and what writes
/// everything Figtree has no letters for. The heavier ones fall back to the regular ones.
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
    // What Figtree leaves goes to a font with whole alphabets first (see `for_rtl`).
    let mut rest = system.regular.clone();
    if !portable {
        rest.retain(|k| !faces.rtl.contains(k));
        rest.splice(0..0, faces.rtl.iter().cloned());
    }
    // Each weight and purpose is a family of its own: its own faces, then those of another.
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
