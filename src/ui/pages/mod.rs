//! The pages, one module each.

mod artist;
mod collection;
mod history;
mod home;
mod library;
mod local;
mod queue;
mod search;

pub use artist::{ArtistTab, ArtistView, Artists};
pub use history::History;
pub use local::LocalFiles;
pub use search::Search;
