use super::nd;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Image {
    #[serde(default, deserialize_with = "nd")]
    pub url: String,
    #[serde(default, deserialize_with = "nd")]
    pub width: u32,
}

impl Image {
    /// From the address if the API doesn't say. 0 if that doesn't either.
    pub fn px(&self) -> u32 {
        if self.width > 0 { self.width } else { width_from_url(&self.url) }
    }
}

/// Covers have the size in a code (`i.scdn.co/image/ab67616d00001e02…` is 300 px), mosaics in the
/// path (`mosaic.scdn.co/640/…`).
fn width_from_url(url: &str) -> u32 {
    if let Some(id) = url.strip_prefix("https://i.scdn.co/image/") {
        return match id.get(..16) {
            Some("ab67616d00004851") => 64,
            Some("ab67616d00001e02") => 300,
            Some("ab67616d0000b273") => 640,
            Some("ab6761610000f178") => 160,
            Some("ab67616100005174") => 320,
            Some("ab6761610000e5eb") => 640,
            _ => 0,
        };
    }
    let size = url.strip_prefix("https://mosaic.scdn.co/").and_then(|r| r.split('/').next());
    size.and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// The smallest one that's at least `min` wide. Failing that, one without a size, since it may be
/// big enough, then the largest.
pub fn pick_image(images: &[Image], min: u32) -> Option<String> {
    let mut sized: Vec<(u32, &Image)> = images.iter().filter(|i| !i.url.is_empty()).map(|i| (i.px(), i)).collect();
    sized.sort_by_key(|(w, _)| *w);
    let fits = sized.iter().find(|(w, _)| *w > 0 && *w >= min);
    fits.or_else(|| sized.iter().find(|(w, _)| *w == 0)).or(sized.last()).map(|(_, i)| i.url.clone())
}

#[cfg(test)]
mod tests {
    use super::{Image, pick_image};

    fn img(url: &str, width: u32) -> Image {
        Image { url: url.into(), width }
    }

    // smallest first, no widths
    fn soloist() -> Vec<Image> {
        ["ab67616d00004851", "ab67616d00001e02", "ab67616d0000b273", "ab67616d0000b273"]
            .iter()
            .map(|c| img(&format!("https://i.scdn.co/image/{c}0123456789abcdef01234567"), 0))
            .collect()
    }

    #[test]
    fn widths_from_urls() {
        let s = soloist();
        assert_eq!(pick_image(&s, 64), Some(s[0].url.clone()));
        assert_eq!(pick_image(&s, 120), Some(s[1].url.clone()));
        assert_eq!(pick_image(&s, 300), Some(s[1].url.clone()));
        assert_eq!(pick_image(&s, 640), Some(s[2].url.clone()));
        assert_eq!(pick_image(&s, 2000), Some(s[2].url.clone()));
        assert_eq!(img("https://mosaic.scdn.co/300/abc/def", 0).px(), 300);
    }

    #[test]
    fn picks_image() {
        // largest first, with widths
        let web = vec![img("https://x/640", 640), img("https://x/300", 300), img("https://x/64", 64)];
        assert_eq!(pick_image(&web, 120).as_deref(), Some("https://x/300"));
        assert_eq!(pick_image(&web, 1000).as_deref(), Some("https://x/640"));
        let mixed = vec![img("https://x/unknown", 0), img("https://x/300", 300)];
        assert_eq!(pick_image(&mixed, 120).as_deref(), Some("https://x/300"));
        assert_eq!(pick_image(&mixed, 640).as_deref(), Some("https://x/unknown"));
        assert_eq!(pick_image(&[img("https://x/only", 0)], 640).as_deref(), Some("https://x/only"));
        assert_eq!(pick_image(&[], 64), None);
    }
}
