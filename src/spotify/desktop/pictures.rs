//! Addresses of Spotify's pictures.

use crate::{model::Image, spotify::proto::Msg};

pub(super) fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub(super) fn image_address(id: &[u8]) -> String {
    format!("https://i.scdn.co/image/{}", hex(id))
}

/// A playlist picture's web address.
pub(super) fn picture_url(s: &str) -> Option<String> {
    let hash = |id: &str| id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit());
    if let Some(id) = s.strip_prefix("spotify:image:") {
        return hash(id).then(|| format!("https://i.scdn.co/image/{id}"));
    }
    if let Some(ids) = s.strip_prefix("spotify:mosaic:") {
        let ids: Vec<&str> = ids.split(':').collect();
        return (ids.len() == 4 && ids.iter().all(|i| hash(i)))
            .then(|| format!("https://mosaic.scdn.co/640/{}", ids.concat()));
    }
    s.starts_with("https://").then(|| s.to_owned())
}

pub(super) fn pick_picture(all: &[(String, String)], order: &[&str]) -> Option<String> {
    order.iter().find_map(|n| all.iter().find(|p| p.0 == *n)).or(all.last()).map(|p| p.1.clone())
}

/// Pictures listed in field `list`, or in field 1 of the group in field `group`.
pub(super) fn images(m: Msg, list: u32, group: u32) -> Vec<Image> {
    let grouped = m.msg(group).map(|g| g.msgs(1).collect::<Vec<_>>()).unwrap_or_default();
    let all = if grouped.is_empty() { m.msgs(list).collect() } else { grouped };
    all.into_iter()
        .filter_map(|i| {
            let id = i.bytes(1).filter(|b| b.len() == 20)?;
            let width = match i.sint(3) {
                w if w > 0 => w as u32,
                _ => [300, 64, 640, 1000].get(i.int(2) as usize).copied().unwrap_or(300),
            };
            Some(Image { url: image_address(id), width })
        })
        .collect()
}
