//! The font files Feather is drawn with, and where they come from.

use eframe::egui::{FontData, FontDefinitions};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

/// The faces to use, by key in `FontDefinitions::font_data`.
#[derive(Default)]
pub(super) struct Faces {
    pub text: Vec<String>,
    /// Wider script coverage for titles in other languages.
    pub fallback: Vec<String>,
    /// The same in bold, where it's installed.
    pub fallback_bold: Vec<String>,
    /// Those with Arabic and Hebrew letters, and the spaces to go with them.
    pub rtl: Vec<String>,
    pub semibold: Option<String>,
    pub bold: Option<String>,
    pub icons: Option<String>,
}

/// Windows: Segoe UI Variable and Segoe Fluent Icons, from the system.
pub(super) fn windows_faces(defs: &mut FontDefinitions) -> Faces {
    let mut load = |key: &str, file: &str| {
        load_file(defs, key, Path::new(&format!("C:\\Windows\\Fonts\\{file}")), 0).then(|| key.to_owned())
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

/// Anywhere else: what ships with Feather, and the installed fonts for other scripts.
pub(super) fn portable_faces(defs: &mut FontDefinitions) -> Faces {
    let mut add = |key: &str, file: &str| {
        let bytes = bundled(file)?;
        defs.font_data.insert(key.to_owned(), Arc::new(FontData::from_static(bytes)));
        Some(key.to_owned())
    };
    let mut f = Faces::default();
    f.text.extend(add("inter", "Inter-Regular.ttf"));
    f.semibold = add("inter-semi", "Inter-SemiBold.ttf");
    f.bold = add("inter-bold", "Inter-Bold.ttf");
    f.icons = add("icons", "icons.ttf");
    // Phosphor draws a little smaller in its box than Segoe Fluent does.
    if let Some(d) = defs.font_data.get_mut("icons") {
        Arc::make_mut(d).tweak.scale = 1.12;
    }
    // The installed fonts for other scripts, as fontconfig or `installed` picks them for
    // each language.
    let mut seen = std::collections::HashSet::new();
    for lang in ["ja", "ko", "zh-cn", "zh-tw", "ar", "he", "th", "hi", "sym"] {
        let Some((path, index)) = installed(lang) else { continue };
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

/// Maps a font file rather than reading it: only the parts actually drawn are ever loaded, and
/// they don't count against Feather's own memory. The CJK fallbacks alone are 45 MB of files,
/// almost none of which a typical library touches.
fn load_file(defs: &mut FontDefinitions, key: &str, path: &Path, index: u32) -> bool {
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

/// Fonts that ship with Feather where the Segoe fonts don't exist (Linux and macOS): Inter for the
/// full-screen player and for what Figtree can't write, and Feather's icon font (Phosphor icons at
/// the Segoe code points `ic` uses; see assets/linux).
#[cfg(not(windows))]
fn bundled(name: &str) -> Option<&'static [u8]> {
    Some(match name {
        "Inter-Regular.ttf" => include_bytes!("../../../assets/linux/Inter-Regular.ttf"),
        "Inter-SemiBold.ttf" => include_bytes!("../../../assets/linux/Inter-SemiBold.ttf"),
        "Inter-Bold.ttf" => include_bytes!("../../../assets/linux/Inter-Bold.ttf"),
        "icons.ttf" => include_bytes!("../../../assets/linux/icons.ttf"),
        _ => return None,
    })
}

/// On Windows the bundled fonts aren't built in; for previewing the Linux look,
/// FEATHER_BUNDLED_FONTS can name a folder that has them (assets/linux).
#[cfg(windows)]
fn bundled(name: &str) -> Option<&'static [u8]> {
    let dir = std::env::var_os("FEATHER_BUNDLED_FONTS")?;
    let bytes = std::fs::read(Path::new(&dir).join(name)).ok()?;
    Some(Box::leak(bytes.into_boxed_slice()))
}

/// Where macOS has its font for a language. ("sym" is for symbols, like the keys on a Mac.)
#[cfg(target_os = "macos")]
fn installed(lang: &str) -> Option<(PathBuf, u32)> {
    let file = match lang {
        "ja" => "ヒラギノ角ゴシック W3.ttc",
        "ko" => "AppleSDGothicNeo.ttc",
        "zh-cn" => "Hiragino Sans GB.ttc",
        "zh-tw" => "STHeiti Light.ttc",
        "ar" => "SFArabic.ttf",
        "he" => "SFHebrew.ttf",
        "th" => "Supplemental/Thonburi.ttc",
        "hi" => "Kohinoor.ttc",
        "sym" => "Apple Symbols.ttf",
        _ => return None,
    };
    Some((Path::new("/System/Library/Fonts").join(file), 0))
}

/// Where a font for a language is installed, from fontconfig ("file", face index).
#[cfg(not(target_os = "macos"))]
fn installed(lang: &str) -> Option<(PathBuf, u32)> {
    if lang == "sym" {
        return None;
    }
    let pattern = format!(":lang={lang}");
    let out = std::process::Command::new("fc-match").args(["-f", "%{file}|%{index}", &pattern]).output().ok()?;
    let s = String::from_utf8(out.stdout).ok()?;
    let (file, index) = s.trim().split_once('|')?;
    (!file.is_empty()).then(|| (file.into(), index.parse().unwrap_or(0)))
}
