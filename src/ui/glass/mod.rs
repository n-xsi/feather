//! Frosted glass. What's behind the panels doesn't move, so two small pictures are enough: one for
//! between the panels, and the same blurred and darkened for the panels. They're made when the
//! cover or the theme changes.

mod pane;
mod picture;

pub use pane::{line, pane};

use crate::{
    art::art_uri,
    ui::{
        motion::{lerp_color, smooth},
        theme::Seed,
    },
};
use eframe::egui::{
    self, Color32, ColorImage, Pos2, Rect, SizeHint, TextureHandle, TextureId, TextureOptions, epaint::Vertex,
    load::ImagePoll,
};
use picture::{GAIN, Pictures};
use std::{cell::RefCell, rc::Rc};

/// Panels get this much darker towards the bottom right.
const SHADE: f32 = 0.20;

#[derive(Clone, PartialEq)]
enum Scene {
    /// URL
    Cover(String),
    Colours(Seed),
}

#[derive(Default)]
pub struct Glass {
    scene: Option<Scene>,
    from: Option<Pictures>,
    to: Option<Pictures>,
    at: f64,
    shown: Option<Shown>,
}

struct Shown {
    open: TextureHandle,
    glass: TextureHandle,
    pixels: Rc<Pictures>,
}

struct Now {
    open: TextureId,
    glass: TextureId,
    pixels: Rc<Pictures>,
    panels: Vec<Rect>,
}

impl Now {
    /// Linear across the panel, so a mesh over any part of it looks the same as the panel.
    fn lit(&self, p: Pos2) -> f32 {
        self.panels.iter().rev().find(|r| r.contains(p)).map_or(1.0, |r| {
            let at = (p - r.min) / r.size();
            1.0 - SHADE * (at.x + at.y) / 2.0
        })
    }
}

thread_local! {
    static NOW: RefCell<Option<Now>> = const { RefCell::new(None) };
}

pub fn on() -> bool {
    NOW.with_borrow(Option::is_some)
}

pub fn pause() {
    NOW.set(None);
}

impl Glass {
    const FADE: f64 = 0.8;

    /// Once it has loaded
    pub fn follow(&mut self, ctx: &egui::Context, cover: &str) {
        let scene = Scene::Cover(cover.to_owned());
        if self.scene.as_ref() != Some(&scene) {
            match ctx.try_load_image(&art_uri(cover, 48.0), SizeHint::default()) {
                Ok(ImagePoll::Ready { image }) => self.turn_to(ctx, scene, Pictures::of_cover(&image)),
                Ok(_) if self.to.is_some() => {}
                _ => return self.stay(ctx, Seed::default()),
            }
        }
        self.show(ctx);
    }

    /// The seed fades by itself.
    pub fn stay(&mut self, ctx: &egui::Context, seed: Seed) {
        let scene = Scene::Colours(seed);
        if self.scene.as_ref() != Some(&scene) {
            let pictures = Pictures::of_colours(seed);
            if matches!(self.scene, Some(Scene::Colours(_))) {
                self.scene = Some(scene);
                self.from = None;
                self.upload(ctx, pictures.clone());
                self.to = Some(pictures);
            } else {
                self.turn_to(ctx, scene, pictures);
            }
        }
        self.show(ctx);
    }

    fn turn_to(&mut self, ctx: &egui::Context, scene: Scene, to: Pictures) {
        self.from = self.shown.as_ref().map(|s| (*s.pixels).clone());
        self.to = Some(to);
        self.at = ctx.input(|i| i.time);
        self.scene = Some(scene);
    }

    fn show(&mut self, ctx: &egui::Context) {
        let Some(to) = &self.to else { return };
        let t = ((ctx.input(|i| i.time) - self.at) / Self::FADE) as f32;
        let changed = match &self.from {
            Some(from) if t < 1.0 => Some(from.mix(to, smooth(t))),
            Some(_) => Some(to.clone()),
            None => self.shown.is_none().then(|| to.clone()),
        };
        if t >= 1.0 {
            self.from = None;
        } else if self.from.is_some() {
            ctx.request_repaint();
        }
        if let Some(pixels) = changed {
            self.upload(ctx, pixels);
        }
        if let Some(s) = &self.shown {
            let (open, glass, pixels) = (s.open.id(), s.glass.id(), s.pixels.clone());
            NOW.set(Some(Now { open, glass, pixels, panels: Vec::new() }));
        }
    }

    fn upload(&mut self, ctx: &egui::Context, p: Pictures) {
        const LOOK: TextureOptions = TextureOptions::LINEAR;
        if let Some(s) = &mut self.shown {
            s.open.set_partial([0, 0], p.open.clone(), LOOK);
            s.glass.set_partial([0, 0], p.glass.clone(), LOOK);
            s.pixels = Rc::new(p);
        } else {
            let open = ctx.load_texture("open", p.open.clone(), LOOK);
            let glass = ctx.load_texture("glass", p.glass.clone(), LOOK);
            self.shown = Some(Shown { open, glass, pixels: Rc::new(p) });
        }
    }
}

impl Pictures {
    fn mix(&self, to: &Pictures, t: f32) -> Pictures {
        let one = |a: &ColorImage, b: &ColorImage| {
            let px = a.pixels().iter().zip(b.pixels()).map(|(a, b)| lerp_color(*a, *b, t));
            ColorImage::new(a.resolution(), px.collect())
        };
        Pictures { open: one(&self.open, &to.open), glass: one(&self.glass, &to.glass) }
    }
}

/// For menus: the average of the panels plus some white. They aren't see-through, that would be
/// hard to read.
pub fn over(white: f32) -> Color32 {
    NOW.with_borrow(|n| n.as_ref().map_or(Color32::BLACK, |n| lerp_color(n.pixels.mean(), Color32::WHITE, white)))
}

/// Position in the pictures, 0..1
pub fn uv(full: Rect, p: Pos2) -> Pos2 {
    ((p - full.min) / full.size()).to_pos2()
}

/// `through` is the one for panels.
pub fn texture(through: bool) -> Option<TextureId> {
    NOW.with_borrow(|n| n.as_ref().map(|n| if through { n.glass } else { n.open }))
}

pub fn vertex(full: Rect, pos: Pos2, through: bool, alpha: f32) -> Vertex {
    let light = NOW.with_borrow(|n| n.as_ref().filter(|_| through).map_or(1.0, |n| n.lit(pos)));
    let color = Color32::from_gray((255.0 * light / GAIN).round() as u8).gamma_multiply(alpha);
    Vertex { pos, uv: uv(full, pos), color }
}

pub fn at(full: Rect, p: Pos2) -> Color32 {
    NOW.with_borrow(|n| {
        let Some(n) = n else { return Color32::BLACK };
        let ([r, g, b, _], lit) = (n.pixels.seen(uv(full, p)).to_array(), n.lit(p));
        let [r, g, b] = [r, g, b].map(|v| (v as f32 * lit).round() as u8);
        Color32::from_rgb(r, g, b)
    })
}
