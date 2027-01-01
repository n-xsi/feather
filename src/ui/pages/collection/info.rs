use crate::{model::ArtistRef, ui::prelude::*};

pub struct Info {
    pub by: Vec<ArtistRef>,
    pub facts: String,
}

impl Info {
    /// `me` is the user's name, which their own playlists don't show.
    pub fn of(c: &Collection, al: &Album, me: &str) -> Self {
        let length: u64 = c.tracks.iter().map(|t| t.duration_ms).sum();
        let count = (c.total as usize).max(c.tracks.len());
        let mut facts = plural(count, "song");
        if c.complete && length > 0 {
            facts = format!("{facts}, {}", fmt_length(length));
        }
        let by = match c.kind {
            Some(Kind::Album) => {
                let kind = match al.album_type.as_str() {
                    "single" if c.tracks.len() > 3 => "EP",
                    "single" => "Single",
                    "compilation" => "Compilation",
                    _ => "Album",
                };
                let year = if c.year.is_empty() { String::new() } else { format!(" from {}", c.year) };
                facts = format!("{kind}{year}\n{facts}");
                c.artists.clone()
            }
            Some(Kind::Playlist) if !c.owner.is_empty() && c.owner != me => {
                vec![ArtistRef { id: String::new(), name: format!("By {}", c.owner) }]
            }
            _ => Vec::new(),
        };
        Info { by, facts }
    }
}

/// "41 min", "1 hr 12 min"
fn fmt_length(ms: u64) -> String {
    let m = (ms + 30_000) / 60_000;
    if m >= 60 { format!("{} hr {} min", m / 60, m % 60) } else { format!("{m} min") }
}

/// "2026-07-31" to "July 31, 2026". Just a year stays as it is.
pub fn long_date(date: &str) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let mut parts = date.split('-');
    let year = parts.next().unwrap_or_default();
    let month = parts.next().and_then(|m| m.parse::<usize>().ok()).and_then(|m| MONTHS.get(m.wrapping_sub(1)));
    let day = parts.next().and_then(|d| d.parse::<u32>().ok());
    match (month, day) {
        (Some(month), Some(day)) => format!("{month} {day}, {year}"),
        (Some(month), None) => format!("{month} {year}"),
        (None, _) => year.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_dates() {
        for (date, text) in [
            ("2026-07-31", "July 31, 2026"),
            ("2026-12", "December 2026"),
            ("1999", "1999"),
            ("1999-00", "1999"),
            ("", ""),
        ] {
            assert_eq!(long_date(date), text);
        }
    }

    #[test]
    fn lengths() {
        assert_eq!(fmt_length(41 * 60_000 + 29_000), "41 min");
        assert_eq!(fmt_length(71 * 60_000 + 31_000), "1 hr 12 min");
    }
}
