//! What the UI asks the backend for, and what it hears back.

use super::{
    ArtistPage, CacheSizes, Collection, DesktopState, Edit, EngineInfo, Home, LibraryMore, Lyrics, Playback, Repeat,
    SearchResults, Shelf,
};
use crate::{
    config::Settings,
    history::Played,
    model::{Me, Playlist, Track},
};
use std::time::Instant;

pub enum Cmd {
    SaveClientId(String),
    SaveSoloistKey(String),
    Login,
    Logout,
    /// Sign in for Spotify's own shelves, playlists and artist banners.
    DesktopLogin,
    /// Stop waiting for that sign-in.
    DesktopCancel,
    DesktopLogout,
    Home,
    Liked,
    /// Playlist id and the snapshot id from the library list, if known.
    Playlist(String, Option<String>),
    Album(String),
    Artist(String),
    /// Every song on an artist's releases.
    ArtistSongs(String),
    Search(String),
    /// Play `tracks[index]`; `key` names the context ("playlist:ID", "album:ID", "liked", ...).
    Play {
        key: String,
        tracks: Vec<Track>,
        index: usize,
    },
    /// Play the i-th queued track now.
    JumpQueue(usize),
    /// Play the j-th track of "next from" now.
    JumpNext(usize),
    Enqueue(Track),
    PlayNext(Track),
    Dequeue(usize),
    /// Remove the j-th track of "next from" for this run of the list.
    RemoveNext(usize),
    /// Move queue item `.0` to position `.1`.
    QueueMove(usize, usize),
    ClearQueue,
    /// Move the j-th track of "next from" to the front of the queue.
    NextToQueue(usize),
    /// Send the whole listening history (answered with `Ev::History`).
    History,
    ClearHistory,
    /// Forget the play that started at this time (Unix seconds).
    ForgetPlay(u64),
    /// Find audio files in these folders (answered with `Ev::Local`).
    LocalScan(Vec<String>),
    /// Look up lyrics for a track (answered with `Ev::Lyrics`).
    Lyrics(Track),
    TogglePause,
    /// Play or pause, whichever it isn't doing already.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    SetPlaying(bool),
    /// Move playback from another device to this PC.
    PlayHere,
    Next,
    Prev,
    Seek(u64),
    Volume(f32),
    Shuffle(bool),
    Repeat(Repeat),
    SetSaved(String, bool),
    /// Look up which of these songs (by id, at most `CHECK_MAX`) are in Liked Songs.
    CheckSaved(Vec<String>),
    /// Change the songs of a playlist (`title` is for messages).
    EditPlaylist {
        id: String,
        title: String,
        edit: Edit,
    },
    ApplySettings(Settings),
    CacheInfo,
    ClearCache,
    RestartEngine,
    UpdateEngine,
    Repair,
    Quit,
}

pub enum Ev {
    /// The whole listening history, newest first.
    History(Vec<Played>),
    /// A song just counted as played.
    Played(Played),
    NeedSetup,
    NeedLogin,
    LoggingIn(String),
    LoginFailed(String),
    Ready(Me),
    Settings(Settings),
    Engine(EngineInfo),
    CacheInfo(CacheSizes),
    Library(Vec<Playlist>),
    /// Saved albums and followed artists, for the sidebar library.
    LibraryMore(LibraryMore),
    /// Audio files found on this PC.
    Local(Vec<Track>),
    Home(Home),
    /// Spotify's own home shelves.
    Shelves(Vec<Shelf>),
    /// Whether the extra Spotify sign-in is there.
    Desktop(DesktopState),
    Collection(Collection),
    CollectionMore {
        key: String,
        tracks: Vec<Track>,
        complete: bool,
    },
    Artist(ArtistPage),
    ArtistSongs(String, Vec<Track>),
    Search(SearchResults),
    Playback(Playback),
    Saved(String, bool),
    /// What's liked and what isn't: answers `Cmd::CheckSaved`, says so for each song that starts,
    /// and takes back a `Cmd::SetSaved` that failed. True as of `at`.
    AreSaved {
        at: Instant,
        songs: Vec<(String, bool)>,
    },
    Toast(String),
    Lyrics(Lyrics),
}
