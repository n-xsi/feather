//! TTML, as Apple Music writes it.

use super::{parse_time, tidy};
use crate::spotify::lyrics::{Lane, LyricLine, Word};
use anyhow::Result;
use roxmltree::{Document, Node};

/// Text and timed words inside a TTML element: `main`, with backing vocals in `back`, and text
/// that has no times of its own in `loose`.
#[derive(Default)]
struct Line {
    main: Vec<Word>,
    back: Vec<Word>,
    loose: String,
}

impl Line {
    fn read(&mut self, n: Node) {
        for c in n.children() {
            if c.is_text() {
                let t = c.text().unwrap_or("");
                // Between words it's a space, usually.
                match self.main.last_mut() {
                    Some(w) if t.trim().is_empty() => {
                        if !w.text.ends_with(' ') {
                            w.text.push(' ');
                        }
                    }
                    Some(w) => w.text.push_str(t),
                    None => self.loose.push_str(t),
                }
                continue;
            }
            if !c.is_element() {
                continue;
            }
            let role = attr(c, "role").unwrap_or("");
            if role == "x-bg" {
                let mut inner = Line::default();
                inner.read(c);
                self.back.extend(inner.main);
            } else if role.starts_with("x-") {
                // Translations and romanizations.
            } else if let Some(start) = attr(c, "begin").and_then(parse_time) {
                let end = attr(c, "end").and_then(parse_time).unwrap_or(0);
                let text = c.descendants().filter(|d| d.is_text()).filter_map(|d| d.text()).collect();
                self.main.push(Word { start, end, text });
            } else {
                self.read(c);
            }
        }
    }
}

fn attr<'a>(n: Node<'a, '_>, name: &str) -> Option<&'a str> {
    n.attributes().find(|a| a.name() == name).map(|a| a.value())
}

/// Apple-style TTML: `<p>` lines with timed `<span>` words, a second voice and backing vocals.
pub fn parse(xml: &str) -> Result<Vec<LyricLine>> {
    let doc = Document::parse(xml)?;
    let second = doc
        .descendants()
        .filter(|n| n.tag_name().name() == "agent" && attr(*n, "type") == Some("person"))
        .filter_map(|n| attr(n, "id"))
        .nth(1);
    let mut out = Vec::new();
    for p in doc.descendants().filter(|n| n.tag_name().name() == "p") {
        let mut l = Line::default();
        l.read(p);
        let begin = attr(p, "begin").and_then(parse_time);
        let Some(start) = begin.or(l.main.first().map(|w| w.start)) else { continue };
        let main = if l.main.is_empty() {
            Lane::plain(&l.loose.split_whitespace().collect::<Vec<_>>().join(" "))
        } else {
            Lane::of(l.main)
        };
        out.push(LyricLine {
            start,
            end: attr(p, "end").and_then(parse_time).unwrap_or(0),
            main,
            back: (!l.back.is_empty()).then(|| Lane::of(l.back)),
            second: second.is_some() && attr(p, "agent") == second,
        });
    }
    Ok(tidy(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ttml_words_voices_and_backing() {
        let xml = r#"<tt xmlns="http://www.w3.org/ns/ttml" xmlns:ttm="http://www.w3.org/ns/ttml#metadata">
          <head><metadata><ttm:agent type="person" xml:id="v1"/><ttm:agent type="person" xml:id="v2"/><ttm:agent type="group" xml:id="v3"/></metadata></head>
          <body><div><p begin="1.000" end="3.200" ttm:agent="v1"><span begin="1.000" end="1.400">Hol</span><span begin="1.400" end="1.800">ding</span> <span begin="1.800" end="2.500">on</span><span ttm:role="x-bg"><span begin="2.500" end="2.800">(to</span> <span begin="2.800" end="3.200">me)</span></span><span ttm:role="x-translation">nope</span></p><p begin="4.0" end="5.0" ttm:agent="v2"><span begin="4.0" end="5.0">Yes</span></p><p begin="6.0" end="7.0" ttm:agent="v3">All  of us</p></div></body></tt>"#;
        let l = parse(xml).unwrap();
        assert_eq!(l[0].main.text, "Holding on");
        assert_eq!(l[0].main.timings(), [(1000, 1400, "Hol"), (1400, 1800, "ding "), (1800, 2500, "on")]);
        assert_eq!(l[0].back.as_ref().unwrap().text, "(to me)");
        assert_eq!((l[0].start, l[0].end, l[0].second), (1000, 3200, false));
        assert!(l[1].second);
        assert_eq!((l[2].main.text.as_str(), l[2].main.words.len(), l[2].second), ("All of us", 0, false));
        assert!(parse("not xml").is_err());
    }
}
