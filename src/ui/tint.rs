//! The interface's colours at this moment: they follow the music, or stay with a theme, and fade
//! over when that changes.

use super::{appearance::Appearance, motion::smooth, palette::palette_of, theme::Seed};
use crate::{art::art_uri, ui::appearance::Pick};
use eframe::egui::{self, SizeHint, load::ImagePoll};

/// What the colours come from.
#[derive(Clone, PartialEq)]
enum Source {
    /// A cover's address; none is grey.
    Cover(Option<String>),
    Theme(Pick),
}

#[derive(Default)]
pub struct Tint {
    source: Option<Source>,
    from: Seed,
    to: Seed,
    at: f64,
}

impl Tint {
    const FADE: f64 = 0.8;

    fn at(&self, now: f64) -> (Seed, bool) {
        let t = (now - self.at) / Self::FADE;
        if t >= 1.0 { (self.to, false) } else { (self.from.mix(self.to, smooth(t as f32)), true) }
    }

    fn turn_to(&mut self, source: Source, seed: Seed, now: f64) {
        self.from = self.at(now).0;
        self.to = seed;
        self.at = now;
        self.source = Some(source);
    }

    /// Follow a cover, once it has loaded: until then, the colours stay as they are.
    pub fn follow(&mut self, ctx: &egui::Context, url: Option<&str>) {
        let source = Source::Cover(url.map(str::to_owned));
        if self.source.as_ref() == Some(&source) {
            return;
        }
        let seed = match url.map(|u| ctx.try_load_image(&art_uri(u, 48.0), SizeHint::default())) {
            Some(Ok(ImagePoll::Ready { image })) => Seed::of(&palette_of(&image)),
            Some(Ok(_)) => return,
            None | Some(Err(_)) => Seed::default(),
        };
        self.turn_to(source, seed, ctx.input(|i| i.time));
    }

    /// Stay with the theme that's picked. Changes to it show at once, and so does the first one after
    /// the start.
    pub fn stay(&mut self, ctx: &egui::Context, look: &Appearance) {
        let (source, seed) = (Source::Theme(look.picked.clone()), look.colors().seed());
        let same = self.source.as_ref() == Some(&source);
        if self.source.is_none() || (same && self.to != seed) {
            (self.source, self.from, self.to) = (Some(source), seed, seed);
        } else if !same {
            self.turn_to(source, seed, ctx.input(|i| i.time));
        }
    }

    /// The colours of this frame.
    pub fn now(&self, ctx: &egui::Context) -> Seed {
        let (seed, moving) = self.at(ctx.input(|i| i.time));
        if moving {
            ctx.request_repaint();
        }
        seed
    }
}
