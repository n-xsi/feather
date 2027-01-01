use super::{Backend, News};
use crate::{
    clock,
    history::{self, Played},
    spotify::Ev,
};
use tokio::task::spawn_blocking;

pub(super) struct Listening {
    /// Newest first
    plays: Vec<Played>,
    /// The current play is already in there
    heard: bool,
    /// When it started, in Unix seconds
    since: u64,
    /// Spotify's recent plays were added, once per run
    synced: bool,
}

impl Listening {
    pub fn load() -> Self {
        Self { plays: history::load(), heard: false, since: 0, synced: false }
    }
}

impl Backend {
    pub(super) fn new_play(&mut self) {
        self.history.heard = false;
        self.history.since = clock::now_secs();
    }

    /// Called every few seconds.
    pub(super) fn note_listen(&mut self) {
        if self.history.heard || !self.pb.playing || self.pb.loading {
            return;
        }
        let private = &self.settings.private;
        if private.on() || private.covers(self.history.since) {
            return;
        }
        let Some(track) = self.pb.track.clone() else { return };
        if self.pb.position_now() < history::counts_after(track.duration_ms) {
            return;
        }
        self.history.heard = true;
        let play = Played { track, at: self.history.since, context: self.pb.context.clone() };
        history::push(&mut self.history.plays, play.clone());
        let plays = self.history.plays.clone();
        spawn_blocking(move || history::save(&plays));
        self.emit(Ev::Played(play));
    }

    pub(super) fn show_history(&mut self) {
        self.emit(Ev::History(self.history.plays.clone()));
        if !std::mem::replace(&mut self.history.synced, true) {
            let (tell, private) = (self.tell.clone(), self.settings.private.clone());
            self.spawn_quiet(move |a| async move {
                let mut v = a.get("/me/player/recently-played?limit=50").await?;
                history::leave_out_private(&mut v, &private);
                let _ = tell.send(News::Recent(history::from_spotify(&v)));
                Ok(())
            });
        }
    }

    pub(super) fn on_recent(&mut self, plays: Vec<Played>) {
        if history::merge(&mut self.history.plays, plays) {
            self.keep_history();
        }
    }

    pub(super) fn edit_history(&mut self, change: impl FnOnce(&mut Vec<Played>)) {
        change(&mut self.history.plays);
        self.keep_history();
    }

    fn keep_history(&self) {
        history::save(&self.history.plays);
        self.emit(Ev::History(self.history.plays.clone()));
    }
}
