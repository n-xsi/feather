use super::sidebar::LibKind;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Route {
    #[default]
    Home,
    Search,
    Liked,
    Playlist(String),
    Album(String),
    Artist(String),
    Settings,
    Lyrics,
    /// `None` is everything
    Library(Option<LibKind>),
    Local,
    Queue,
    History,
    Profile,
}

impl Route {
    /// Like "playlist:ID", for lists and sidebar entries
    pub fn key(&self) -> Option<String> {
        match self {
            Route::Liked => Some("liked".into()),
            Route::Playlist(id) => Some(format!("playlist:{id}")),
            Route::Album(id) => Some(format!("album:{id}")),
            Route::Artist(id) => Some(format!("artist:{id}")),
            Route::Local => Some("local".into()),
            _ => None,
        }
    }

    pub fn from_key(key: &str) -> Option<Route> {
        let (k, id) = key.split_once(':').unwrap_or((key, ""));
        Some(match k {
            "liked" => Route::Liked,
            "local" => Route::Local,
            "history" => Route::History,
            "playlist" => Route::Playlist(id.into()),
            "album" => Route::Album(id.into()),
            "artist" => Route::Artist(id.into()),
            _ => return None,
        })
    }
}

#[derive(Default)]
pub struct Nav {
    pub route: Route,
    pub back: Vec<Route>,
    pub fwd: Vec<Route>,
}

impl Nav {
    pub fn open(&mut self, r: Route) {
        self.back.push(std::mem::replace(&mut self.route, r));
        self.fwd.clear();
    }

    pub fn go_back(&mut self) {
        if let Some(r) = self.back.pop() {
            self.fwd.push(std::mem::replace(&mut self.route, r));
        }
    }

    pub fn go_forward(&mut self) {
        if let Some(r) = self.fwd.pop() {
            self.back.push(std::mem::replace(&mut self.route, r));
        }
    }
}
