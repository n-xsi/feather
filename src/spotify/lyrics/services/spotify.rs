//! Spotify's own lyrics, for those who've connected its services.

use crate::{
    model::Track,
    spotify::{
        api::urlencode,
        desktop::Desktop,
        lyrics::{
            Lane, LyricLine, Lyrics, Word,
            formats::{end_before, is_break, tidy},
        },
        proto::Msg,
    },
};
use anyhow::Result;

pub async fn find(desktop: &Desktop, t: &Track) -> Result<Lyrics> {
    let answer = desktop.call(&format!("/color-lyrics/v3/track/{}", urlencode(&t.id)), None).await?;
    Ok(answer.map(|b| read(Msg(&b))).unwrap_or_default())
}

fn read(answer: Msg) -> Lyrics {
    let Some(sheet) = answer.msg(1) else { return Lyrics::default() };
    let timed = sheet.int(1) != 0;
    let mut plain = Vec::new();
    let mut lines: Vec<LyricLine> = Vec::new();
    for l in sheet.msgs(2) {
        let text = l.text(3);
        plain.push(if is_break(&text) { String::new() } else { text.trim().to_owned() });
        if !timed {
            continue;
        }
        let start = l.int(1);
        end_before(&mut lines, start);
        if !is_break(&text) {
            lines.push(LyricLine { start, end: l.int(2), main: lane(l, &text), ..Default::default() });
        }
    }
    Lyrics::with(tidy(lines), plain).credited(&[("Spotify", "https://open.spotify.com")])
}

/// A line's text with the times of its syllables, which come as numbers of characters.
fn lane(line: Msg, text: &str) -> Lane {
    let mut words = Vec::new();
    let mut chars = text.chars();
    for s in line.msgs(4) {
        let part: String = chars.by_ref().take(s.int(3) as usize).collect();
        words.push(Word { start: s.int(1), end: s.int(2), text: part });
    }
    // Anything the timings don't cover goes with the last word.
    if let Some(w) = words.last_mut() {
        w.text.extend(chars);
    }
    if words.is_empty() { Lane::plain(text) } else { Lane::of(words) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spotify::proto::Out;

    #[test]
    fn spotify_lines_and_syllables() {
        let line = |start, end, text: &str, sy: &[(u64, u64, u64)]| {
            sy.iter().fold(Out::default().int(1, start).int(2, end).text(3, text), |o, s| {
                o.msg(4, Out::default().int(1, s.0).int(2, s.1).int(3, s.2))
            })
        };
        let sheet = Out::default()
            .int(1, 2)
            .msg(2, line(1000, 0, "Hé you", &[(1000, 1300, 3), (1300, 2000, 3)]))
            .msg(2, line(2500, 0, "♪", &[]))
            .msg(2, line(9000, 0, "Bye", &[]));
        let l = read(Msg(&Out::default().msg(1, sheet).0));
        assert_eq!(l.lines[0].main.timings(), [(1000, 1300, "Hé "), (1300, 2000, "you")]);
        assert_eq!((l.lines[0].end, l.lines.len()), (2500, 2));
        assert_eq!(l.plain, ["Hé you", "", "Bye"]);
        // Without times, only the text is used.
        let l = read(Msg(&Out::default().msg(1, Out::default().msg(2, line(0, 0, "Hey", &[]))).0));
        assert!(l.found && l.lines.is_empty());
        assert!(!read(Msg(&[])).found);
    }
}
