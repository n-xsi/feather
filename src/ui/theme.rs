//! Resona's look: its colours, typefaces and egui's own style.
//!
//! Colour comes from the music. The window takes a dark tint from the cover that's playing, its
//! surfaces are greys with a trace of the same hue, and one light tone of it marks what's playing
//! (see `tint`). Nothing else is coloured. The full-screen player has a look of its own (`stage`).

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke,
    epaint::text::VariationCoords,
};
use std::{cell::Cell, sync::Arc};

pub const TEXT: Color32 = Color32::from_rgb(0xF3, 0xF3, 0xF6);
/// On light buttons, which are `TEXT` coloured.
pub const INK: Color32 = Color32::from_rgb(0x16, 0x16, 0x18);
pub const DANGER: Color32 = Color32::from_rgb(0xF0, 0x86, 0x7E);

/// The colours of the moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tones {
    /// Behind everything, from the window's top left corner to its bottom right.
    pub frame: [Color32; 2],
    /// The page and the player bar, which lie on the frame.
    pub page: Color32,
    /// A row of the page under the pointer.
    pub hover: Color32,
    /// Fields, menus and the selected place.
    pub raised: Color32,
    /// `raised`, under the pointer.
    pub lifted: Color32,
    pub line: Color32,
    /// Second lines and resting icons.
    pub dim: Color32,
    /// Hints, and labels over groups.
    pub faint: Color32,
    /// Only for what's playing.
    pub live: Color32,
    /// The full-screen player is drawing, with its own typefaces.
    pub stage: bool,
}

/// The full-screen player's look, which doesn't follow the rest of the interface.
pub mod stage {
    use super::{Color32, Tones};

    pub const BG: Color32 = Color32::from_rgb(0x13, 0x13, 0x17);
    pub const PANEL: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x24);
    pub const LINE_STRONG: Color32 = Color32::from_rgb(0x3D, 0x3D, 0x48);
    pub const ACCENT: Color32 = Color32::from_rgb(0x5F, 0x6C, 0xF6);
    pub const ACCENT_HOT: Color32 = Color32::from_rgb(0x75, 0x81, 0xFF);

    pub const TONES: Tones = Tones {
        frame: [BG, BG],
        page: PANEL,
        hover: Color32::from_rgb(0x2C, 0x2C, 0x34),
        raised: Color32::from_rgb(0x26, 0x26, 0x2D),
        lifted: Color32::from_rgb(0x34, 0x34, 0x3E),
        line: Color32::from_rgb(0x2B, 0x2B, 0x33),
        dim: Color32::from_rgb(0x9B, 0x9B, 0xA8),
        faint: Color32::from_rgb(0x66, 0x66, 0x72),
        live: ACCENT_HOT,
        stage: true,
    };
}

thread_local! {
    static NOW: Cell<Tones> = const { Cell::new(stage::TONES) };
}

/// The colours to draw with.
pub fn tone() -> Tones {
    NOW.get()
}

pub fn set_tone(t: Tones) {
    NOW.set(t);
}

/// Corners, by what they're on: the page and the player bar, covers and cards, buttons and
/// fields, small covers in lists.
pub const R_PAGE: u8 = 18;
pub const R_CARD: u8 = 12;
pub const R_CTRL: u8 = 10;
pub const R_ART: u8 = 7;

/// Space between the window's edge, the page and the player bar.
pub const GAP: f32 = 10.0;
pub const SIDEBAR_W: f32 = 216.0;
/// The sidebar folded to icons and covers.
pub const SIDEBAR_RAIL: f32 = 68.0;
/// The right column: what's next, and places to go back to.
pub const COLUMN_W: f32 = 276.0;
pub const PLAYER_H: f32 = 84.0;
/// The most a page's content spreads out, however wide the window.
pub const PAGE_MAX: f32 = 1720.0;
/// The page's top row, which stays while the page scrolls under it.
pub const TOP_H: f32 = 72.0;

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

/// For text while it's typed. A text field needs its text in reading order, so nothing can put
/// right-to-left words in their places there (see `bidi`): they get a font that has it all.
pub fn typed(text: &str, size: f32) -> FontId {
    if crate::ui::bidi::has_rtl(text) { FontId::new(size, named("rtl")) } else { body(size) }
}

/// `font` for a right-to-left word. In regular weight the full-screen player's font won't do: Segoe
/// UI Variable has two letters of Hebrew, and words with those would come from two fonts.
pub fn for_rtl(font: &FontId) -> FontId {
    if font.family == named("stage") { FontId::new(font.size, named("rtl")) } else { font.clone() }
}

/// Segoe Fluent Icons code points.
pub mod ic {
    pub const PLAY: &str = "\u{E768}";
    pub const PREV: &str = "\u{E892}";
    pub const NEXT: &str = "\u{E893}";
    pub const SHUFFLE: &str = "\u{E8B1}";
    pub const REPEAT_ALL: &str = "\u{E8EE}";
    pub const REPEAT_ONE: &str = "\u{E8ED}";
    pub const VOL1: &str = "\u{E993}";
    pub const VOL2: &str = "\u{E994}";
    pub const VOL3: &str = "\u{E995}";
    pub const MUTE: &str = "\u{E74F}";
    pub const HOME: &str = "\u{E80F}";
    pub const SEARCH: &str = "\u{E721}";
    pub const LIBRARY: &str = "\u{E8F1}";
    pub const HEART: &str = "\u{EB51}";
    pub const HEART_FILL: &str = "\u{EB52}";
    pub const BACK: &str = "\u{E72B}";
    pub const FORWARD: &str = "\u{E72A}";
    pub const QUEUE: &str = "\u{E8FD}";
    pub const NOTE: &str = "\u{EC4F}";
    pub const PERSON: &str = "\u{E77B}";
    pub const CLOCK: &str = "\u{E823}";
    pub const SIGN_OUT: &str = "\u{F3B1}";
    pub const CLOSE: &str = "\u{E711}";
    pub const ALBUM: &str = "\u{E93C}";
    pub const LIST: &str = "\u{E8A4}";
    pub const SETTINGS: &str = "\u{E713}";
    pub const ADD: &str = "\u{E710}";
    pub const UP: &str = "\u{E70E}";
    pub const DOWN: &str = "\u{E70D}";
    pub const PC: &str = "\u{E7F4}";
    pub const WIN_MIN: &str = "\u{E921}";
    pub const WIN_MAX: &str = "\u{E922}";
    pub const WIN_RESTORE: &str = "\u{E923}";
    pub const WIN_CLOSE: &str = "\u{E8BB}";
    /// Speech bubble, for lyrics.
    pub const LYRICS: &str = "\u{E8BD}";
    pub const FULLSCREEN: &str = "\u{E740}";
    pub const EXIT_FULLSCREEN: &str = "\u{E73F}";
    pub const PIN: &str = "\u{E718}";
    pub const FOLDER: &str = "\u{E8B7}";
    pub const UNPIN: &str = "\u{E77A}";
    pub const SORT: &str = "\u{E8CB}";
    pub const FILTER: &str = "\u{E71C}";
    pub const CHECK: &str = "\u{E73E}";
    pub const COPY: &str = "\u{E8C8}";
    pub const PANE_CLOSE: &str = "\u{E89F}";
    pub const PANE_OPEN: &str = "\u{E8A0}";
}

/// Maps a font file rather than reading it: only the parts actually drawn are ever loaded, and
/// they don't count against Resona's own memory. The CJK fallbacks alone are 45 MB of files,
/// almost none of which a typical library touches.
fn load_file(defs: &mut FontDefinitions, key: &str, path: &std::path::Path, index: u32) -> bool {
    let Ok(f) = std::fs::File::open(path) else { return false };
    // Safety: installed fonts aren't rewritten while in use.
    let Ok(map) = (unsafe { memmap2::Mmap::map(&f) }) else { return false };
    // Fonts live as long as the app, so the mapping is never unmapped.
    let bytes: &'static [u8] = Box::leak(Box::new(map));
    let mut data = FontData::from_static(bytes);
    data.index = index;
    defs.font_data.insert(key.to_owned(), Arc::new(data));
    true
}

/// The faces to use, by key in `FontDefinitions::font_data`.
#[derive(Default)]
struct Faces {
    text: Vec<String>,
    /// Wider script coverage for titles in other languages.
    fallback: Vec<String>,
    /// The same in bold, where it's installed.
    fallback_bold: Vec<String>,
    /// Those with Arabic and Hebrew letters, and the spaces to go with them.
    rtl: Vec<String>,
    semibold: Option<String>,
    bold: Option<String>,
    icons: Option<String>,
}

/// Windows: Segoe UI Variable and Segoe Fluent Icons, from the system.
fn windows_faces(defs: &mut FontDefinitions) -> Faces {
    let mut load = |key: &str, file: &str| {
        load_file(defs, key, std::path::Path::new(&format!("C:\\Windows\\Fonts\\{file}")), 0).then(|| key.to_owned())
    };
    let mut f = Faces::default();
    let segoe = load("segoe", "segoeui.ttf");
    f.text.extend(load("segvar", "SegUIVar.ttf").into_iter().chain(segoe.clone()));
    f.rtl.extend(segoe);
    f.fallback.extend(
        [
            load("sym", "seguisym.ttf"),
            load("jp", "YuGothM.ttc"),
            load("kr", "malgun.ttf"),
            load("zh", "msyh.ttc"),
            load("ar", "arial.ttf"),
        ]
        .into_iter()
        .flatten(),
    );
    f.fallback_bold.extend(
        [
            load("jp-bold", "YuGothB.ttc"),
            load("kr-bold", "malgunbd.ttf"),
            load("zh-bold", "msyhbd.ttc"),
            load("ar-bold", "arialbd.ttf"),
        ]
        .into_iter()
        .flatten(),
    );
    f.semibold = load("segsemi", "seguisb.ttf");
    f.bold = load("segbold", "segoeuib.ttf");
    f.icons = load("fluent", "SegoeIcons.ttf").or_else(|| load("fluent", "segmdl2.ttf"));
    f
}

/// Resona's typeface, in one file for every weight, and its digits for times (see assets/fonts).
const FIGTREE: &[u8] = include_bytes!("../../assets/fonts/Figtree.ttf");
const FIGTREE_DIGITS: &[u8] = include_bytes!("../../assets/fonts/Figtree-digits.ttf");

/// Fonts that ship with Resona where the Segoe fonts don't exist (Linux): Inter for the full-screen
/// player and for what Figtree can't write, and Resona's icon font (Phosphor icons at the Segoe
/// code points `ic` uses; see assets/linux).
#[cfg(not(windows))]
fn bundled(name: &str) -> Option<&'static [u8]> {
    Some(match name {
        "Inter-Regular.ttf" => include_bytes!("../../assets/linux/Inter-Regular.ttf"),
        "Inter-SemiBold.ttf" => include_bytes!("../../assets/linux/Inter-SemiBold.ttf"),
        "Inter-Bold.ttf" => include_bytes!("../../assets/linux/Inter-Bold.ttf"),
        "resona-icons.ttf" => include_bytes!("../../assets/linux/resona-icons.ttf"),
        _ => return None,
    })
}

/// On Windows the bundled fonts aren't built in; for previewing the Linux look,
/// RESONA_BUNDLED_FONTS can name a folder that has them (assets/linux).
#[cfg(windows)]
fn bundled(name: &str) -> Option<&'static [u8]> {
    let dir = std::env::var_os("RESONA_BUNDLED_FONTS")?;
    let bytes = std::fs::read(std::path::Path::new(&dir).join(name)).ok()?;
    Some(Box::leak(bytes.into_boxed_slice()))
}

/// Where a font that can draw `pattern` is installed, from fontconfig ("file", face index).
fn fontconfig(pattern: &str) -> Option<(std::path::PathBuf, u32)> {
    let out = std::process::Command::new("fc-match").args(["-f", "%{file}|%{index}", pattern]).output().ok()?;
    let s = String::from_utf8(out.stdout).ok()?;
    let (file, index) = s.trim().split_once('|')?;
    (!file.is_empty()).then(|| (file.into(), index.parse().unwrap_or(0)))
}

fn portable_faces(defs: &mut FontDefinitions) -> Faces {
    let mut add = |key: &str, file: &str| {
        let bytes = bundled(file)?;
        defs.font_data.insert(key.to_owned(), Arc::new(FontData::from_static(bytes)));
        Some(key.to_owned())
    };
    let mut f = Faces::default();
    f.text.extend(add("inter", "Inter-Regular.ttf"));
    f.semibold = add("inter-semi", "Inter-SemiBold.ttf");
    f.bold = add("inter-bold", "Inter-Bold.ttf");
    f.icons = add("resona-icons", "resona-icons.ttf");
    // Phosphor draws a little smaller in its box than Segoe Fluent does.
    if let Some(d) = defs.font_data.get_mut("resona-icons") {
        Arc::make_mut(d).tweak.scale = 1.12;
    }
    // The installed fonts for other scripts, as fontconfig picks them for each language.
    let mut seen = std::collections::HashSet::new();
    for lang in ["ja", "ko", "zh-cn", "zh-tw", "ar", "he", "th", "hi"] {
        let Some((path, index)) = fontconfig(&format!(":lang={lang}")) else { continue };
        if !seen.insert((path.clone(), index)) {
            continue;
        }
        let key = format!("fc-{lang}");
        if load_file(defs, &key, &path, index) {
            if matches!(lang, "ar" | "he") {
                f.rtl.push(key.clone());
            }
            f.fallback.push(key);
        }
    }
    f
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();
    let portable = cfg!(not(windows)) || std::env::var_os("RESONA_BUNDLED_FONTS").is_some();
    let faces = if portable { portable_faces(&mut defs) } else { windows_faces(&mut defs) };

    // The system's faces: what the full-screen player is set in, and what writes everything
    // Figtree has no letters for. Semibold, bold and icons are families of their own, each
    // falling back to the text faces.
    let prop = defs.families.entry(FontFamily::Proportional).or_default();
    for (i, k) in faces.text.iter().enumerate() {
        prop.insert(i, k.clone());
    }
    prop.extend(faces.fallback.iter().cloned());
    let system = prop.clone();
    let with_head = |head: &Option<String>, then: &[String]| {
        let mut v: Vec<String> = head.iter().chain(then).cloned().collect();
        v.extend(system.iter().cloned());
        v
    };
    let semibold = with_head(&faces.semibold, &[]);
    let bold = with_head(&faces.bold, &faces.fallback_bold);

    let mut figtree = |key: &str, bytes: &'static [u8], weight: f32| {
        let mut data = FontData::from_static(bytes);
        data.tweak.coords = VariationCoords::new([(b"wght", weight)]);
        defs.font_data.insert(key.to_owned(), Arc::new(data));
        key.to_owned()
    };
    let text = figtree("figtree", FIGTREE, 430.0);
    // What Figtree leaves goes to a font with whole alphabets first (see `for_rtl`).
    let mut rest = system.clone();
    if !portable {
        rest.retain(|k| !faces.rtl.contains(k));
        rest.splice(0..0, faces.rtl.iter().cloned());
    }
    let families = [
        ("digits", vec![figtree("figtree-digits", FIGTREE_DIGITS, 460.0), text.clone()], &rest),
        ("semibold", vec![figtree("figtree-semibold", FIGTREE, 560.0)], &semibold),
        ("bold", vec![figtree("figtree-bold", FIGTREE, 660.0)], &bold),
        ("stage", vec![], &system),
        ("stage-semibold", vec![], &semibold),
        ("stage-bold", vec![], &bold),
        ("rtl", faces.rtl.clone(), &system),
        ("icons", faces.icons.iter().cloned().collect(), &system),
    ];
    for (name, mut faces, then) in families {
        faces.extend(then.iter().cloned());
        defs.families.insert(named(name), faces);
    }
    rest.insert(0, text);
    defs.families.insert(FontFamily::Proportional, rest);
    ctx.set_fonts(defs);
}

/// egui's own style, for what isn't drawn by hand: menus, tooltips, text fields, scroll bars.
pub fn install_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        let s = &mut style.spacing;
        s.item_spacing = egui::vec2(8.0, 6.0);
        s.button_padding = egui::vec2(12.0, 6.0);
        // Menus wrap long rows at this width; rows themselves are sized to their text.
        s.menu_width = 280.0;
        s.scroll.bar_width = 8.0;
        s.scroll.floating = true;
    });
    color_style(ctx);
}

/// Give egui's style the colours of the moment.
pub fn color_style(ctx: &egui::Context) {
    let t = tone();
    let r_menu = CornerRadius::same(if t.stage { 8 } else { R_CARD });
    ctx.all_styles_mut(|style| {
        use egui::TextStyle::*;
        style.text_styles = [
            (Heading, body(22.0)),
            (Body, body(14.0)),
            (Button, body(14.0)),
            (Small, body(12.0)),
            (Monospace, FontId::monospace(13.0)),
        ]
        .into();
        style.spacing.menu_margin = Margin::same(if t.stage { 5 } else { 6 });

        let v = &mut style.visuals;
        v.dark_mode = true;
        v.override_text_color = Some(TEXT);
        v.panel_fill = t.frame[0];
        v.window_fill = t.raised;
        v.window_stroke = Stroke::new(1.0, if t.stage { t.line } else { t.lifted });
        v.window_corner_radius = r_menu;
        v.menu_corner_radius = r_menu;
        v.extreme_bg_color = t.raised;
        v.faint_bg_color = t.page;
        v.hyperlink_color = TEXT;
        v.selection.bg_fill = t.live.linear_multiply(0.35);
        v.selection.stroke = Stroke::new(1.0, t.live);
        v.slider_trailing_fill = true;
        v.window_shadow = egui::Shadow::NONE;
        // Menus lie over the page, and need to be told apart from it.
        v.popup_shadow = if t.stage {
            egui::Shadow::NONE
        } else {
            egui::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(90) }
        };

        let w = &mut v.widgets;
        for (wv, fill) in [
            (&mut w.noninteractive, t.page),
            (&mut w.inactive, t.raised),
            (&mut w.hovered, t.hover),
            (&mut w.active, t.lifted),
            (&mut w.open, t.lifted),
        ] {
            wv.bg_fill = fill;
            wv.weak_bg_fill = fill;
            wv.corner_radius = CornerRadius::same(6);
            wv.bg_stroke = Stroke::NONE;
            wv.expansion = 0.0;
        }
        w.noninteractive.fg_stroke = Stroke::new(1.0, t.dim);
        w.noninteractive.bg_stroke = Stroke::new(1.0, t.line);
        w.inactive.fg_stroke = Stroke::new(1.0, t.dim);
        w.hovered.fg_stroke = Stroke::new(1.0, TEXT);
        w.active.fg_stroke = Stroke::new(1.0, TEXT);
    });
}
