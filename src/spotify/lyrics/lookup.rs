//! Asking every service at once and keeping the best answer.

use super::{
    Lyrics, Rank,
    services::{CONTACT, Source, lrc_red, lrclib, spotify, unison},
};
use crate::{
    config,
    model::Track,
    spotify::{Ev, api::Api},
};
use anyhow::Result;
use futures_util::{FutureExt as _, StreamExt as _, future::BoxFuture, stream::FuturesUnordered};
use std::time::Duration;
use tokio::time::{Instant, sleep_until};

/// Raised when the lookup gets better, so songs saved by an older one are looked up again.
const LOOKUP: u32 = 1;

/// How long the first good answer waits for a better one before it's shown.
const HOLD: Duration = Duration::from_millis(1200);

const DAY: u64 = 86400;

/// Services that couldn't be asked: some of them, or every one.
struct Failed {
    any: bool,
    all: bool,
}

/// What a service found, and how good it is for this song.
struct Answer {
    from: Source,
    rank: Rank,
    lyrics: Lyrics,
}

impl Answer {
    fn beats(&self, other: &Answer) -> bool {
        self.rank > other.rank || (self.rank == other.rank && self.from < other.from)
    }
}

/// Whether saved lyrics are good enough to not look again: they already have a time for every
/// word, or they were looked up not long ago.
fn fresh(l: &Lyrics, key: &str) -> bool {
    if l.lookup != LOOKUP {
        return false;
    }
    if l.found && l.worded() {
        return true;
    }
    let days = match l {
        l if l.incomplete => 1,
        l if l.found => 30,
        _ => 7,
    };
    config::json_age(key).is_some_and(|age| age.as_secs() / DAY < days)
}

impl Api {
    /// Look up lyrics, showing saved ones straight away. Saved ones are looked up again now and
    /// then unless they already have a time for every word.
    pub async fn lyrics(&self, t: Track) -> Result<()> {
        let key = format!("lyrics-{}", if t.id.is_empty() { &t.uri } else { &t.id });
        let saved = config::load_json::<Lyrics>(&key).map(|l| Lyrics { uri: t.uri.clone(), ..l.upgraded() });
        if let Some(l) = &saved {
            let fresh = fresh(l, &key);
            if l.found || fresh {
                self.emit(Ev::Lyrics(l.clone()));
            }
            if fresh {
                return Ok(());
            }
        }
        let saved = saved.filter(|l| l.found);
        let (better, failed) = self.find_lyrics(&t, saved.as_ref().map(|l| l.rank(t.duration_ms))).await;
        let best = better.or(saved).unwrap_or_else(|| Lyrics { uri: t.uri.clone(), ..Default::default() });
        // With every service failing this PC is probably offline, so it isn't saved as the answer.
        if !failed.all {
            config::save_json(&key, &Lyrics { incomplete: failed.any, lookup: LOOKUP, ..best.clone() });
        }
        if !best.found {
            self.emit(Ev::Lyrics(best));
        }
        Ok(())
    }

    /// Ask every service at once. The first good answer is shown after a short wait for the
    /// others, and replaced if a more detailed one arrives. Returns the best answer, if it beats
    /// what's on screen already (`before`).
    async fn find_lyrics(&self, t: &Track, before: Option<Rank>) -> (Option<Lyrics>, Failed) {
        let mut asked = self.ask_for_lyrics(t).await;
        let (services, mut failures) = (asked.len(), 0);
        let mut best: Option<Answer> = None;
        let mut shown = before;
        let mut hold: Option<Instant> = None;
        let mut held = false;
        loop {
            tokio::select! {
                answer = asked.next() => match answer {
                    None => break,
                    Some((from, Ok(lyrics))) => {
                        let rank = lyrics.rank(t.duration_ms);
                        log::info!("lyrics from {from:?}: {rank}");
                        let new = Answer { from, rank, lyrics: Lyrics { uri: t.uri.clone(), ..lyrics } };
                        if new.lyrics.found && best.as_ref().is_none_or(|b| new.beats(b)) {
                            best = Some(new);
                            hold = hold.or((!held).then(|| Instant::now() + HOLD));
                        }
                    }
                    Some((from, Err(e))) => {
                        log::warn!("lyrics from {from:?}: {e:#}");
                        failures += 1;
                    }
                },
                _ = sleep_until(hold.unwrap_or_else(Instant::now)), if hold.is_some() => {
                    hold = None;
                    held = true;
                }
            }
            if held {
                self.show_lyrics(&best, &mut shown);
            }
        }
        self.show_lyrics(&best, &mut shown);
        let best = best.filter(|b| before.is_none_or(|r| b.rank > r)).map(|b| b.lyrics);
        (best, Failed { any: failures > 0, all: failures == services })
    }

    async fn ask_for_lyrics<'a>(&'a self, t: &'a Track) -> FuturesUnordered<BoxFuture<'a, (Source, Result<Lyrics>)>> {
        let asked = FuturesUnordered::new();
        asked.push(unison::find(t).map(|r| (Source::Unison, r)).boxed());
        asked.push(lrclib::find(t).map(|r| (Source::Lrclib, r)).boxed());
        if !CONTACT.is_empty() {
            asked.push(lrc_red::find(t).map(|r| (Source::LrcRed, r)).boxed());
        }
        if t.uri.starts_with("spotify:track:") && self.desktop.connected().await {
            asked.push(spotify::find(&self.desktop, t).map(|r| (Source::Spotify, r)).boxed());
        }
        asked
    }

    /// Send the best answer so far to the UI if it's more detailed than what it shows.
    fn show_lyrics(&self, best: &Option<Answer>, shown: &mut Option<Rank>) {
        if let Some(b) = best.as_ref().filter(|b| shown.is_none_or(|s| b.rank > s)) {
            *shown = Some(b.rank);
            self.emit(Ev::Lyrics(b.lyrics.clone()));
        }
    }
}
