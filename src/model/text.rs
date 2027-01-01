pub fn capitalize(s: &str) -> String {
    let mut rest = s.chars();
    rest.next().map(|first| first.to_uppercase().chain(rest).collect()).unwrap_or_default()
}

/// `3:07`, `1:02:45`
pub fn fmt_ms(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// `1 hr 12 min`, `43 min 10 sec`
pub fn fmt_total(ms: u64) -> String {
    let m = ms / 60_000;
    if m >= 60 { format!("{} hr {} min", m / 60, m % 60) } else { format!("{} min {} sec", m, (ms / 1000) % 60) }
}

/// Playlist descriptions come with entities and links.
pub fn clean_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#x27;", "'")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&#x2F;", "/")
}

/// "Song - Remastered 2011" and "Song (feat. X)" to "Song"
pub fn plain_title(name: &str) -> &str {
    let mut n = name;
    for cut in [" - ", " (feat", " (with", " [feat", " (Feat"] {
        if let Some(i) = n.find(cut) {
            n = &n[..i];
        }
    }
    n.trim()
}

/// Lowercase letters and digits only, for comparing
pub fn fold(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_titles() {
        assert_eq!(plain_title("Song - Remastered 2011"), "Song");
        assert_eq!(plain_title("Song (feat. X)"), "Song");
    }
}
