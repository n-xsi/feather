//! Right-to-left text. egui shapes each section with HarfBuzz but has no bidi: a line with mixed
//! directions is shaped in one of them, and where the font changes, the parts go left to right.
//! Fonts without Arabic still have the spaces, so with those it's every word.
//!
//! So each line is split into pieces in drawing order, with one direction and one font each. The
//! text inside stays in reading order, that's what HarfBuzz wants.

use eframe::egui::{Color32, FontId, text::LayoutJob, text::TextFormat};
use unicode_bidi::{BidiClass, BidiInfo, bidi_class};
use unicode_segmentation::UnicodeSegmentation;

fn is_rtl_char(c: char) -> bool {
    matches!(c as u32, 0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF)
}

pub fn has_rtl(s: &str) -> bool {
    s.chars().any(is_rtl_char)
}

/// Goes by the first strong character.
pub fn is_rtl(s: &str) -> bool {
    for c in s.chars() {
        match bidi_class(c) {
            BidiClass::L => return false,
            BidiClass::R | BidiClass::AL => return true,
            _ => {}
        }
    }
    false
}

/// Left to right as drawn. Each piece stays in reading order for the shaper.
pub fn pieces(s: &str) -> Vec<String> {
    if !has_rtl(s) {
        return vec![s.to_owned()];
    }
    let info = BidiInfo::new(s, None);
    let mut out = Vec::new();
    for para in &info.paragraphs {
        let line = para.range.clone();
        let (levels, runs) = info.visual_runs(para, line);
        for run in runs {
            let text = s[run.clone()].trim_end_matches(['\n', '\r']);
            if text.is_empty() {
                continue;
            }
            if levels[run.start].is_rtl() { out.extend(words(text)) } else { out.push(text.to_owned()) }
        }
    }
    out
}

/// Words and what's between them, left to right as drawn
fn words(run: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut in_word = false;
    for g in run.graphemes(true) {
        let letter = g.chars().next().is_some_and(is_rtl_char);
        match out.last_mut() {
            Some(word) if letter && in_word => word.push_str(g),
            // gaps are shaped left to right, so turn them around
            Some(gap) if !letter && !in_word => gap.insert_str(0, mirrored(g)),
            _ => out.push(if letter { g } else { mirrored(g) }.to_owned()),
        }
        in_word = letter;
    }
    out.reverse();
    out
}

/// Brackets open the other way in right-to-left text.
fn mirrored(g: &str) -> &str {
    const PAIRS: [(&str, &str); 6] = [("(", ")"), ("[", "]"), ("{", "}"), ("<", ">"), ("«", "»"), ("‹", "›")];
    PAIRS.iter().find_map(|&(a, b)| if g == a { Some(b) } else { (g == b).then_some(a) }).unwrap_or(g)
}

/// For one line
pub fn job(s: &str, font: FontId, color: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    push(&mut job, s, font, color);
    job
}

/// One section per piece. `LayoutJob::append` merges sections with the same format unless there's
/// some leading space, and they'd be shaped together again. So each gets a tiny one.
pub fn push(job: &mut LayoutJob, s: &str, font: FontId, color: Color32) {
    for (i, p) in pieces(s).iter().enumerate() {
        let lead = if i == 0 { 0.0 } else { f32::MIN_POSITIVE };
        let font = if p.starts_with(is_rtl_char) { crate::ui::theme::for_rtl(&font) } else { font.clone() };
        job.append(p, lead, TextFormat::simple(font, color));
    }
}

/// Wraps in reading order, so the first row is the start of the sentence. `width` measures text,
/// [`job`] lays out the rows.
pub fn rows(s: &str, max_w: f32, max_rows: usize, width: impl Fn(&str) -> f32) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in s.split_whitespace() {
        let next = if cur.is_empty() { word.to_owned() } else { format!("{cur} {word}") };
        if !cur.is_empty() && width(&next) > max_w {
            rows.push(std::mem::replace(&mut cur, word.to_owned()));
        } else {
            cur = next;
        }
    }
    if !cur.is_empty() || rows.is_empty() {
        rows.push(cur);
    }
    if rows.len() > max_rows {
        let rest = rows.split_off(max_rows - 1).join(" ");
        rows.push(rest);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latin() {
        assert_eq!(pieces("Hello world"), vec!["Hello world"]);
        assert!(!is_rtl("Hello هوا"));
        assert!(is_rtl("هوا Hello"));
    }

    #[test]
    fn arabic() {
        // the shaper turns the letters around itself
        assert_eq!(pieces("هوا"), vec!["هوا"]);
        assert_eq!(pieces("يا ليل يا عين"), vec!["عين", " ", "يا", " ", "ليل", " ", "يا"]);
        // Persian has an invisible mark inside words
        assert_eq!(pieces("می\u{200c}خواهم"), vec!["می\u{200c}خواهم"]);
    }

    #[test]
    fn gaps_are_mirrored() {
        assert_eq!(pieces("مرحبا!"), vec!["!", "مرحبا"]);
        assert_eq!(pieces("هوا (ليل)"), vec!["(", "ليل", ") ", "هوا"]);
        // one emoji, several characters
        assert_eq!(pieces("حبيبي ❤️‍🔥"), vec!["❤️‍🔥 ", "حبيبي"]);
    }

    #[test]
    fn mixed_lines() {
        // left-to-right title, so Latin stays first
        assert_eq!(pieces("HAWA / هوا").concat(), "HAWA / هوا");
        // right-to-left line, so the English word is on the left
        let p = pieces("حبيبي baby");
        assert_eq!(p.first().map(String::as_str), Some("baby"));
        assert_eq!(p.last().map(|s| s.trim()), Some("حبيبي"));
    }

    #[test]
    fn rows_in_reading_order() {
        let r = rows("واحد اثنان ثلاثة", 10.0, 4, |s| s.chars().count() as f32);
        assert_eq!(r, vec!["واحد اثنان", "ثلاثة"]);
    }
}
