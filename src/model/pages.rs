//! Lists as the Web API sends them, a page at a time.

use serde::Deserialize;
use serde_json::Value;

/// A paging object reduced to what we use: parsed items, the next URL and the total.
pub struct Page<T> {
    pub items: Vec<T>,
    pub next: Option<String>,
    pub total: u32,
}

/// One entry of a paging object, or none if there's nothing usable in it (see `page`).
pub fn entry<T: for<'de> Deserialize<'de>>(e: &Value, wrap: Option<&str>) -> Option<T> {
    let inner = match wrap {
        Some(k) => e.get(k).or_else(|| e.get("item"))?,
        None => e,
    };
    if inner.is_null() {
        return None;
    }
    serde_json::from_value(inner.clone()).ok()
}

/// Parse a paging object. `wrap` names the key that holds the real object in each entry
/// ("track" for playlist and saved-track entries; newer responses use "item").
pub fn page<T: for<'de> Deserialize<'de>>(v: &Value, wrap: Option<&str>) -> Page<T> {
    let items = v
        .get("items")
        .and_then(|i| i.as_array())
        .map(|arr| arr.iter().filter_map(|e| entry(e, wrap)).collect())
        .unwrap_or_default();
    Page {
        items,
        next: v.get("next").and_then(|n| n.as_str()).map(|s| s.to_owned()),
        total: v.get("total").and_then(|t| t.as_u64()).unwrap_or(0) as u32,
    }
}

/// The entries of a plain list that make sense.
pub fn list<T: for<'de> Deserialize<'de>>(v: Option<&Value>) -> Vec<T> {
    v.and_then(|a| a.as_array())
        .map(|arr| arr.iter().filter(|e| !e.is_null()).filter_map(|e| serde_json::from_value(e.clone()).ok()).collect())
        .unwrap_or_default()
}
