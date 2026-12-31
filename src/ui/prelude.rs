//! What nearly every part of the interface uses.

pub(super) use super::{
    App,
    acts::Act,
    cards::Face,
    layout::Fit,
    motion::{Spring, lerp_color, smooth},
    onboarding::Phase,
    route::Route,
    rows::ROW_H,
    theme::*,
    tracks::ListOpts,
    widgets::*,
    window::frame_at,
};
pub(super) use crate::{
    config::{self, Settings, computer},
    model::{self, Album, Artist, Me, Playlist, Track},
    spotify::{
        ArtistPage, CacheSizes, Card, Cmd, Collection, DesktopState, Edit, EngineInfo, EngineState, Ev, Home, Kind,
        LibraryMore, Lyrics, Playback, Repeat, SearchResults, Shelf, Shortcut,
    },
};
pub(super) use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Galley, Id, Key, Margin, Painter, Pos2, Rect,
    Response, Sense, Stroke, Ui, Vec2, pos2, text::LayoutJob, vec2,
};
pub(super) use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, mpsc::Receiver},
    time::{Duration, Instant},
};
