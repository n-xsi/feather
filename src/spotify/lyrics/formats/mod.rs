//! The formats lyrics come in, and what they have in common.

pub mod lrc;
pub mod lyricsfile;
pub mod ttml;

use super::LyricLine;

/// "12.34", "1:02.34", "1:02:03.4", "12.3s" or "500ms" in milliseconds.
fn parse_time(s: &str) -> Option<u64> {
    let s = s.trim();
    let (num, scale) = match (s.strip_suffix("ms"), s.strip_suffix('s')) {
        (Some(n), _) => (n, 1.0),
        (_, Some(n)) => (n, 1000.0),
        _ => (s, 1000.0),
    };
    let mut total = 0.0f64;
    for part in num.split(':') {
        let v: f64 = part.trim().parse().ok()?;
        if !v.is_finite() || v < 0.0 {
            return None;
        }
        total = total * 60.0 + v;
    }
    Some((total * scale).round() as u64)
}

/// A line that only marks where the one before it ends.
pub fn is_break(text: &str) -> bool {
    matches!(text.trim(), "" | "♪")
}

/// Let the last line end where the next thing starts, if it hadn't ended yet.
pub fn end_before(lines: &mut [LyricLine], start: u64) {
    if let Some(p) = lines.last_mut().filter(|p| p.end == 0 || p.end > start) {
        p.end = start;
    }
}

/// Put lines in order, drop empty ones and fill in the ends of words (and of lines, where the
/// words say).
pub fn tidy(mut lines: Vec<LyricLine>) -> Vec<LyricLine> {
    lines.retain(|l| !l.main.text.trim().is_empty());
    lines.sort_by_key(|l| l.start);
    let starts: Vec<u64> = lines.iter().map(|l| l.start).collect();
    for (i, l) in lines.iter_mut().enumerate() {
        let next = starts.get(i + 1).copied();
        let line_end = l.end;
        for lane in std::iter::once(&mut l.main).chain(&mut l.back) {
            for k in 0..lane.words.len() {
                let after = lane.words.get(k + 1).map(|w| w.start);
                let w = &mut lane.words[k];
                if w.end <= w.start {
                    // Up to the next word or the end of the line, but not through a long pause.
                    let most = w.start + 1200;
                    let until = after.or((line_end > w.start).then_some(line_end)).or(next).unwrap_or(most);
                    w.end = until.min(most);
                }
                w.end = w.end.max(w.start + 1);
            }
        }
        if l.end <= l.start {
            let lanes = std::iter::once(&l.main).chain(&l.back);
            l.end = lanes.flat_map(|b| &b.words).map(|w| w.end).max().unwrap_or(0);
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times() {
        for (s, ms) in [("12.34", 12_340), ("1:02.5", 62_500), ("1:00:01", 3_601_000), ("3.5s", 3500), ("250ms", 250)] {
            assert_eq!(parse_time(s), Some(ms), "{s}");
        }
        for s in ["", "x", "-1", "1:x", "nan"] {
            assert_eq!(parse_time(s), None, "{s}");
        }
    }
}
