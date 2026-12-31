//! LRC: a time in front of each line, and sometimes in front of each word.

use super::{end_before, is_break, parse_time, tidy};
use crate::spotify::lyrics::{Lane, LyricLine, Word};

/// "[01:02.34] line" (several stamps per line allowed) -> sorted (ms, line).
pub fn parse(text: &str) -> Vec<(u64, String)> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let mut rest = raw.trim();
        let mut stamps = Vec::new();
        while let Some(r) = rest.strip_prefix('[') {
            let Some(end) = r.find(']') else { break };
            let tag = &r[..end];
            rest = r[end + 1..].trim_start();
            if tag.contains(':') {
                stamps.extend(parse_time(tag));
            }
        }
        for t in stamps {
            out.push((t, rest.trim().to_owned()));
        }
    }
    out.sort_by_key(|(t, _)| *t);
    out
}

/// Words timed as `<01:02.34>word <01:02.80>word<01:03.10>`, with the line's end if it has one.
fn timed_words(text: &str) -> Option<(Vec<Word>, u64)> {
    let mut words: Vec<Word> = Vec::new();
    let mut end = 0;
    for piece in text.split('<').skip(1) {
        let (at, word) = piece.split_once('>')?;
        let at = parse_time(at)?;
        if let Some(p) = words.last_mut().filter(|p| p.end == 0) {
            p.end = at;
        }
        if word.is_empty() {
            end = at;
        } else {
            words.push(Word { start: at, end: 0, text: word.to_owned() });
        }
    }
    (!words.is_empty()).then_some((words, end))
}

/// Lines from what `parse` found.
pub fn timed_lines(raw: Vec<(u64, String)>) -> Vec<LyricLine> {
    let mut out: Vec<LyricLine> = Vec::new();
    for (start, text) in raw {
        end_before(&mut out, start);
        if is_break(&text) {
            continue;
        }
        let (main, end) = match timed_words(&text) {
            Some((words, end)) => (Lane::of(words), end),
            None => (Lane::plain(&text), 0),
        };
        out.push(LyricLine { start, end, main, ..Default::default() });
    }
    tidy(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lrc() {
        let l = parse("[00:12.50] Hello\n[01:02.00][01:30.10] Chorus\n[ar: x]\n[00:00.00]");
        assert_eq!(l[0], (0, String::new()));
        assert_eq!(l[1], (12_500, "Hello".into()));
        assert_eq!(l[2], (62_000, "Chorus".into()));
        assert_eq!(l[3], (90_100, "Chorus".into()));
    }

    #[test]
    fn empty_lrc_lines_end_the_one_before() {
        let l = timed_lines(parse("[00:01.00]One\n[00:03.00]\n[00:20.00]Two\n[00:22.00]Three"));
        let got: Vec<_> = l.iter().map(|l| (l.start, l.end, l.main.text.as_str())).collect();
        assert_eq!(got, [(1000, 3000, "One"), (20_000, 22_000, "Two"), (22_000, 0, "Three")]);
    }

    #[test]
    fn lrc_with_word_times() {
        let l = timed_lines(parse("[00:01.00]<00:01.00>One <00:01.50>two<00:02.00>\n[00:05.00]a < b"));
        assert_eq!(l[0].main.text, "One two");
        assert_eq!(l[0].main.timings(), [(1000, 1500, "One "), (1500, 2000, "two")]);
        // Not a time: just text.
        assert_eq!((l[1].main.text.as_str(), l[1].main.words.len()), ("a < b", 0));
    }
}
