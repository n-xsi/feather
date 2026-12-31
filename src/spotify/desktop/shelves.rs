//! Spotify's home page: rows of cards.

use super::{Card, Shelf, services::Desktop};
use crate::{
    config,
    spotify::{
        Ev,
        api::{Api, urlencode},
        proto::Msg,
    },
};
use anyhow::{Context as _, Result};
use std::collections::{HashMap, HashSet};

/// Spotify's "Made For You" page.
pub(super) const MADE_FOR_YOU: &str = "spotify:genre:0JQ5DAt0tbjZptfcdMSKl3";

const CARDS_PER_SHELF: usize = 20;

/// The shelves change through the day; fetched again at most this often.
const SHELVES_SECS: u64 = 15 * 60;

/// A row before its cards are known: its title and the URIs on it.
type Row = (String, Vec<String>);

impl Api {
    /// Show Spotify's shelves: the ones from last time, then fresh ones when those are old.
    pub async fn home_shelves(&self) -> Result<()> {
        if !self.desktop.connected().await {
            return Ok(());
        }
        let _one = self.desktop.fetching.lock().await;
        let had = config::load_json::<Vec<Shelf>>("shelves");
        if let Some(s) = &had {
            self.emit(Ev::Shelves(s.clone()));
        }
        if had.is_some() && config::json_age("shelves").is_some_and(|a| a.as_secs() < SHELVES_SECS) {
            return Ok(());
        }
        let shelves = self.desktop.shelves().await;
        self.check_desktop().await;
        let shelves = shelves.context("Spotify's home page")?;
        log::info!("home: {} shelves from Spotify", shelves.len());
        if !shelves.is_empty() {
            config::save_json("shelves", &shelves);
            self.emit(Ev::Shelves(shelves));
        } else if had.is_none() {
            self.emit(Ev::Shelves(Vec::new()));
        }
        Ok(())
    }
}

impl Desktop {
    /// Spotify's home page: its shelves in its order, then the rest of "Made For You".
    pub(super) async fn shelves(&self) -> Result<Vec<Shelf>> {
        let zone = iana_time_zone::get_timezone().unwrap_or_else(|_| "UTC".into());
        let path = format!("/casita/v1/home/default?timezone={}", urlencode(&zone));
        let (home, made) = tokio::join!(self.call(&path, None), self.page(MADE_FOR_YOU));
        let mut rows = read_home(&home?.unwrap_or_default());
        match made {
            Ok(more) => rows.extend(more),
            Err(e) => log::warn!("Made For You: {e:#}"),
        }
        let uris: Vec<String> =
            rows.iter().flat_map(|(_, uris)| uris.iter().take(CARDS_PER_SHELF * 2).cloned()).collect();
        let cards = self.cards(&uris).await?;
        Ok(build_shelves(rows, &cards))
    }
}

/// Titles and item URIs of the home page's shelves.
fn read_home(bytes: &[u8]) -> Vec<Row> {
    let Some(page) = Msg(bytes).msg(1) else { return Vec::new() };
    let mut out = Vec::new();
    for section in page.msgs(1) {
        if let Some(shelf) = section.msg(3) {
            let items = shelf.msg(2).and_then(|p| p.msg(1)).map(|i| i.msgs(1).map(|x| x.text(1)).collect());
            out.push((shelf.msg(1).map(heading).unwrap_or_default(), items.unwrap_or_default()));
        } else if let Some(one) = section.msg(12) {
            let items = one.msgs(2).map(|x| x.text(1)).collect();
            out.push((one.msg(1).map(heading).unwrap_or_default(), items));
        }
    }
    out
}

/// A shelf's title, in any of the forms Spotify sends it.
pub(super) fn heading(h: Msg) -> String {
    if let Some(t) = h.msg(3) {
        // "More like {0}", with the names to put in.
        let mut s = t.text(1);
        for (i, e) in t.msgs(2).enumerate() {
            s = s.replace(&format!("{{{i}}}"), &e.text(1));
        }
        if !s.is_empty() && !s.contains("{0}") {
            return s;
        }
    }
    [2, 5, 6].into_iter().filter_map(|n| h.msg(n)).map(|t| t.text(1)).find(|s| !s.is_empty()).unwrap_or_default()
}

/// Fill the rows with cards. Rows without a title or cards are dropped, and so are repeats: a
/// title already used, or a row whose cards were all on an earlier one.
fn build_shelves(rows: Vec<Row>, cards: &HashMap<String, Card>) -> Vec<Shelf> {
    let mut titles = HashSet::new();
    let mut shown: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    for (title, uris) in rows {
        let mut here = HashSet::new();
        let row: Vec<Card> = uris
            .iter()
            .filter_map(|u| cards.get(u))
            .filter(|c| here.insert(c.key.clone()))
            .take(CARDS_PER_SHELF)
            .cloned()
            .collect();
        if title.trim().is_empty() || row.iter().all(|c| shown.contains(&c.key)) || !titles.insert(title.to_lowercase())
        {
            continue;
        }
        shown.extend(here);
        out.push(Shelf { title, cards: row });
    }
    out
}
