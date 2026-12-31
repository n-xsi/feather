//! Lengths and descriptions, as they're shown.

/// The same with its first letter in upper case.
pub fn capitalize(s: &str) -> String {
    let mut rest = s.chars();
    rest.next().map(|first| first.to_uppercase().chain(rest).collect()).unwrap_or_default()
}

/// A length such as `3:07` or `1:02:45`.
pub fn fmt_ms(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// How long a list plays: `1 hr 12 min`, or `43 min 10 sec`.
pub fn fmt_total(ms: u64) -> String {
    let m = ms / 60_000;
    if m >= 60 { format!("{} hr {} min", m / 60, m % 60) } else { format!("{} min {} sec", m, (ms / 1000) % 60) }
}

/// Spotify playlist descriptions arrive with HTML entities and anchor tags.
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
