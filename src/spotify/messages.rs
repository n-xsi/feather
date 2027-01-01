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
    /// The second sign-in, for Spotify's home page
    DesktopLogin,
    DesktopCancel,
    DesktopLogout,
    Home,
    Liked,
    /// Id, and the snapshot id if known
    Playlist(String, Option<String>),
    Album(String),
    Artist(String),
    ArtistSongs(String),
    Search(String),
    /// `key` is "playlist:ID", "album:ID", "liked", ...
    Play {
        key: String,
        tracks: Vec<Track>,
        index: usize,
    },
    JumpQueue(usize),
    /// In what's left of the list
    JumpNext(usize),
    Enqueue(Track),
    PlayNext(Track),
    Dequeue(usize),
    RemoveNext(usize),
    /// From, to
    QueueMove(usize, usize),
    ClearQueue,
    NextToQueue(usize),
    History,
    ClearHistory,
    /// By when it started
    ForgetPlay(u64),
    LocalScan(Vec<String>),
    Lyrics(Track),
    TogglePause,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    SetPlaying(bool),
    /// Takes over from another device.
    PlayHere,
    Next,
    Prev,
    Seek(u64),
    Volume(f32),
    Shuffle(bool),
    Repeat(Repeat),
    SetSaved(String, bool),
    /// At most `CHECK_MAX` ids
    CheckSaved(Vec<String>),
    /// `title` is for messages.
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
    History(Vec<Played>),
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
    LibraryMore(LibraryMore),
    Local(Vec<Track>),
    Home(Home),
    Shelves(Vec<Shelf>),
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
    /// For `CheckSaved`, for each song that starts, and to undo a `SetSaved` that failed
    AreSaved {
        at: Instant,
        songs: Vec<(String, bool)>,
    },
    Toast(String),
    Lyrics(Lyrics),
}
