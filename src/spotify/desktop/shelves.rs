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

pub(super) const MADE_FOR_YOU: &str = "spotify:genre:0JQ5DAt0tbjZptfcdMSKl3";
/// Has New Music Friday and the like.
pub(super) const NEW_RELEASES: &str = "spotify:genre:0JQ5DAqbMKFz6FAsUtgAab";

const CARDS_PER_SHELF: usize = 20;

/// They change through the day.
const SHELVES_SECS: u64 = 15 * 60;

/// Title and URIs
type Row = (String, Vec<String>);

impl Api {
    /// Shows the cached ones first.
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
    /// In Spotify's order, with the new releases near the top and the rest of "Made For You" below
    pub(super) async fn shelves(&self) -> Result<Vec<Shelf>> {
        let zone = iana_time_zone::get_timezone().unwrap_or_else(|_| "UTC".into());
        let path = format!("/casita/v1/home/default?timezone={}", urlencode(&zone));
        let (home, new, made) = tokio::join!(self.call(&path, None), self.page(NEW_RELEASES), self.page(MADE_FOR_YOU));
        let mut rows = read_home(&home?.unwrap_or_default());
        let at = rows.len().min(2);
        rows.splice(at..at, rows_of("New Releases", new).into_iter().map(name_new));
        rows.extend(rows_of("Made For You", made));
        let uris: Vec<String> =
            rows.iter().flat_map(|(_, uris)| uris.iter().take(CARDS_PER_SHELF * 2).cloned()).collect();
        let cards = self.cards(&uris).await?;
        Ok(build_shelves(rows, &cards))
    }
}

fn rows_of(page: &str, rows: Result<Vec<Row>>) -> Vec<Row> {
    rows.inspect_err(|e| log::warn!("{page}: {e:#}")).unwrap_or_default()
}

/// Its sections can come without a title.
fn name_new((title, uris): Row) -> Row {
    if !title.trim().is_empty() {
        return (title, uris);
    }
    let playlists = uris.iter().any(|u| u.starts_with("spotify:playlist:"));
    (if playlists { "New music" } else { "New releases" }.into(), uris)
}

fn read_home(bytes: &[u8]) -> Vec<Row> {
    let Some(page) = Msg(bytes).msg(1) else { return Vec::new() };
    let mut out = Vec::new();
    let mut others = Vec::new();
    for section in page.msgs(1) {
        if let Some(shelf) = section.msg(3) {
            let items = shelf.msg(2).and_then(|p| p.msg(1)).map(|i| i.msgs(1).map(|x| x.text(1)).collect());
            out.push((shelf.msg(1).map(heading).unwrap_or_default(), items.unwrap_or_default()));
        } else if let Some(one) = section.msg(12) {
            let items = one.msgs(2).map(|x| x.text(1)).collect();
            out.push((one.msg(1).map(heading).unwrap_or_default(), items));
        } else {
            others.extend(section.fields().map(|(kind, _)| kind).filter(|kind| *kind != 1));
        }
    }
    if !others.is_empty() {
        log::info!("home: sections of other kinds: {others:?}");
    }
    out
}

/// Spotify sends these in several forms.
pub(super) fn heading(h: Msg) -> String {
    if let Some(t) = h.msg(3) {
        // "More like {0}" and the names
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

/// Drops rows without a title or cards, and repeats: a title that was there before, or cards that
/// were all in an earlier row.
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
