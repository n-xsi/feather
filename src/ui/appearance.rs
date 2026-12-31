//! How the interface looks, as the user chose it: colours that follow the music or stay with a
//! theme, solid or glass, and the themes to pick from.

use super::theme::Seed;
use crate::config;
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// The numbers a theme's colours are worked out from. Hues are in degrees, the rest is 0..1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Colors {
    /// The surfaces: their hue, how strong it is, and how light they are.
    pub hue: f32,
    pub color: f32,
    pub light: f32,
    /// What's playing: its hue, and how strong that is.
    pub accent_hue: f32,
    pub accent: f32,
}

impl Colors {
    /// How much stronger than the most colourful cover's the colours can be.
    const SURFACES: f32 = 2.0;
    const ACCENT: f32 = 1.2;
    /// How much darker than usual the darkest surfaces are.
    const DARKEST: f32 = -0.15;

    pub fn seed(self) -> Seed {
        let hue = |degrees: f32, k: f32| [degrees.to_radians().cos() * k, degrees.to_radians().sin() * k];
        let color = self.color.clamp(0.0, 1.0) * Self::SURFACES;
        Seed {
            main: hue(self.hue, color),
            // The window's far corner leans towards green, whatever the hue: blues stay clear of purple.
            other: hue(self.hue + 28.0 * (self.hue - 90.0).to_radians().cos(), color),
            live: hue(self.accent_hue, self.accent.clamp(0.0, 1.0) * Self::ACCENT),
            level: egui::lerp(Self::DARKEST..=Seed::BRIGHTEST, self.light.clamp(0.0, 1.0)),
        }
    }

    /// The theme closest to colours that are on screen.
    pub fn of(seed: Seed) -> Self {
        let degrees = |hue: [f32; 2]| hue[1].atan2(hue[0]).to_degrees().rem_euclid(360.0);
        let strength = |hue: [f32; 2], most: f32| (hue[0].hypot(hue[1]) / most).clamp(0.0, 1.0);
        Colors {
            hue: degrees(seed.main),
            color: strength(seed.main, Self::SURFACES),
            light: egui::remap_clamp(seed.level, Self::DARKEST..=Seed::BRIGHTEST, 0.0..=1.0),
            accent_hue: degrees(seed.live),
            accent: strength(seed.live, Self::ACCENT),
        }
    }
}

/// The themes that come with the app.
pub const PRESETS: [(&str, Colors); 4] = [
    ("Graphite", Colors { hue: 0.0, color: 0.0, light: 0.81, accent_hue: 0.0, accent: 0.0 }),
    ("Midnight", Colors { hue: 255.0, color: 0.85, light: 0.62, accent_hue: 240.0, accent: 0.75 }),
    ("Forest", Colors { hue: 158.0, color: 0.62, light: 0.66, accent_hue: 150.0, accent: 0.7 }),
    ("Ember", Colors { hue: 38.0, color: 0.72, light: 0.66, accent_hue: 60.0, accent: 0.85 }),
];

/// A theme the user made.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Theme {
    pub name: String,
    #[serde(flatten)]
    pub colors: Colors,
}

impl Theme {
    const NAME: &str = "My theme";

    /// What to call it, also while its name is being typed.
    pub fn shown_name(&self) -> &str {
        if self.name.trim().is_empty() { Self::NAME } else { &self.name }
    }
}

/// Which theme is picked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pick {
    /// One of the app's own, by name.
    Preset(String),
    /// One of the user's.
    Own(usize),
}

/// Kept between runs in the data folder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    /// The colours follow the cover that's playing, instead of staying with a theme.
    pub changing: bool,
    /// Surfaces are glass over the cover's colours, instead of solid.
    pub glass: bool,
    /// With a theme, the full-screen player still follows the cover.
    pub stage_follows: bool,
    pub picked: Pick,
    pub own: Vec<Theme>,
}

impl Default for Appearance {
    fn default() -> Self {
        Appearance {
            changing: true,
            glass: false,
            stage_follows: true,
            picked: Pick::Preset(PRESETS[0].0.into()),
            own: Vec::new(),
        }
    }
}

impl Appearance {
    fn path() -> PathBuf {
        config::data_dir().join("appearance.json")
    }

    pub fn load() -> Self {
        std::fs::read(Self::path()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        // Previews use sample data; never write it over the real choices.
        if config::is_preview() {
            return;
        }
        if let Ok(b) = serde_json::to_vec_pretty(self) {
            let _ = std::fs::write(Self::path(), b);
        }
    }

    /// The picked theme's colours. One that's gone leaves the first.
    pub fn colors(&self) -> Colors {
        let found = match &self.picked {
            Pick::Preset(name) => PRESETS.iter().find(|(n, _)| n == name).map(|(_, c)| *c),
            Pick::Own(i) => self.own.get(*i).map(|t| t.colors),
        };
        found.unwrap_or(PRESETS[0].1)
    }

    /// Stay with a theme.
    pub fn pick(&mut self, theme: Pick) {
        self.picked = theme;
        self.changing = false;
    }

    /// Add a theme of the user's own, starting from these colours, and pick it.
    pub fn add(&mut self, colors: Colors) {
        let name = (1..)
            .map(|n| if n == 1 { Theme::NAME.to_owned() } else { format!("{} {n}", Theme::NAME) })
            .find(|name| self.own.iter().all(|t| t.name != *name));
        self.own.push(Theme { name: name.unwrap_or_default(), colors });
        self.pick(Pick::Own(self.own.len() - 1));
    }

    /// Take away one of the user's themes. If it was picked, the one before it is now.
    pub fn remove(&mut self, at: usize) {
        if at >= self.own.len() {
            return;
        }
        self.own.remove(at);
        if let Pick::Own(i) = &mut self.picked
            && (*i > at || *i == self.own.len())
        {
            *i = i.saturating_sub(1);
        }
        if self.own.is_empty() && matches!(self.picked, Pick::Own(_)) {
            self.picked = Self::default().picked;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_theme_can_start_from_any_colours() {
        for (name, colors) in PRESETS {
            let again = Colors::of(colors.seed());
            for (a, b) in [
                (again.color, colors.color),
                (again.light, colors.light),
                (again.accent, colors.accent),
                (again.hue * colors.color, colors.hue * colors.color),
                (again.accent_hue * colors.accent, colors.accent_hue * colors.accent),
            ] {
                assert!((a - b).abs() < 0.01, "{name}: {again:?} from {colors:?}");
            }
        }
    }

    #[test]
    fn themes_come_and_go() {
        let mut a = Appearance::default();
        assert!(a.changing && !a.glass);
        for name in ["My theme", "My theme 2", "My theme 3"] {
            a.add(PRESETS[1].1);
            assert_eq!(a.own.last().map(|t| t.name.as_str()), Some(name));
        }
        assert_eq!((a.changing, a.picked.clone(), a.colors()), (false, Pick::Own(2), PRESETS[1].1));
        // The picked one stays picked as others go, and when it goes itself, the one before it is.
        a.remove(0);
        assert_eq!(a.picked, Pick::Own(1));
        a.remove(1);
        assert_eq!(a.picked, Pick::Own(0));
        a.remove(0);
        assert_eq!(a.picked, Appearance::default().picked);
        a.remove(5);
        a.picked = Pick::Own(9);
        assert_eq!(a.colors(), PRESETS[0].1, "a theme that's gone");
    }

    #[test]
    fn choices_survive_saving_and_missing_parts() {
        let mut a = Appearance { glass: true, ..Default::default() };
        a.add(PRESETS[3].1);
        let saved = serde_json::to_string(&a).unwrap();
        assert_eq!(serde_json::from_str::<Appearance>(&saved).unwrap(), a);
        let old: Appearance =
            serde_json::from_str(r#"{"changing": false, "own": [{"name": "Sea", "hue": 200}]}"#).unwrap();
        assert_eq!((old.changing, old.own[0].colors.hue, old.own[0].colors.light), (false, 200.0, 0.0));
    }
}
