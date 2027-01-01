use super::theme::Seed;
use crate::config;
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// All colours of a theme come from these. Hues are in degrees, the rest is 0..1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Colors {
    /// Surfaces
    pub hue: f32,
    pub color: f32,
    pub light: f32,
    /// What's playing
    pub accent_hue: f32,
    pub accent: f32,
}

impl Colors {
    /// A theme can be this much stronger than the most colourful cover.
    const SURFACES: f32 = 2.0;
    const ACCENT: f32 = 1.2;
    /// Darker than any cover gets
    const DARKEST: f32 = -0.15;

    pub fn seed(self) -> Seed {
        let hue = |degrees: f32, k: f32| [degrees.to_radians().cos() * k, degrees.to_radians().sin() * k];
        let color = self.color.clamp(0.0, 1.0) * Self::SURFACES;
        Seed {
            main: hue(self.hue, color),
            // the far corner leans towards green, or blues turn purple
            other: hue(self.hue + 28.0 * (self.hue - 90.0).to_radians().cos(), color),
            live: hue(self.accent_hue, self.accent.clamp(0.0, 1.0) * Self::ACCENT),
            level: egui::lerp(Self::DARKEST..=Seed::BRIGHTEST, self.light.clamp(0.0, 1.0)),
        }
    }

    /// The closest theme to what's on screen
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

pub const PRESETS: [(&str, Colors); 4] = [
    ("Graphite", Colors { hue: 0.0, color: 0.0, light: 0.81, accent_hue: 0.0, accent: 0.0 }),
    ("Midnight", Colors { hue: 255.0, color: 0.85, light: 0.62, accent_hue: 240.0, accent: 0.75 }),
    ("Forest", Colors { hue: 158.0, color: 0.62, light: 0.66, accent_hue: 150.0, accent: 0.7 }),
    ("Ember", Colors { hue: 38.0, color: 0.72, light: 0.66, accent_hue: 60.0, accent: 0.85 }),
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Theme {
    pub name: String,
    #[serde(flatten)]
    pub colors: Colors,
}

impl Theme {
    const NAME: &str = "My theme";

    /// The name can be empty while it's being typed.
    pub fn shown_name(&self) -> &str {
        if self.name.trim().is_empty() { Self::NAME } else { &self.name }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pick {
    Preset(String),
    /// Index in `own`
    Own(usize),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    /// Follow the cover instead of a theme
    pub changing: bool,
    /// Frosted glass
    pub glass: bool,
    /// Full screen follows the cover even with a theme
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
        if config::is_preview() {
            return;
        }
        if let Ok(b) = serde_json::to_vec_pretty(self) {
            let _ = std::fs::write(Self::path(), b);
        }
    }

    /// The first preset if the picked one is gone
    pub fn colors(&self) -> Colors {
        let found = match &self.picked {
            Pick::Preset(name) => PRESETS.iter().find(|(n, _)| n == name).map(|(_, c)| *c),
            Pick::Own(i) => self.own.get(*i).map(|t| t.colors),
        };
        found.unwrap_or(PRESETS[0].1)
    }

    pub fn pick(&mut self, theme: Pick) {
        self.picked = theme;
        self.changing = false;
    }

    /// Also picks it.
    pub fn add(&mut self, colors: Colors) {
        let name = (1..)
            .map(|n| if n == 1 { Theme::NAME.to_owned() } else { format!("{} {n}", Theme::NAME) })
            .find(|name| self.own.iter().all(|t| t.name != *name));
        self.own.push(Theme { name: name.unwrap_or_default(), colors });
        self.pick(Pick::Own(self.own.len() - 1));
    }

    /// If it was picked, the one before it is now.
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
    fn theme_from_colours() {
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
    fn add_and_remove_themes() {
        let mut a = Appearance::default();
        assert!(a.changing && !a.glass);
        for name in ["My theme", "My theme 2", "My theme 3"] {
            a.add(PRESETS[1].1);
            assert_eq!(a.own.last().map(|t| t.name.as_str()), Some(name));
        }
        assert_eq!((a.changing, a.picked.clone(), a.colors()), (false, Pick::Own(2), PRESETS[1].1));
        // stays picked when others go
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
    fn saves_and_loads() {
        let mut a = Appearance { glass: true, ..Default::default() };
        a.add(PRESETS[3].1);
        let saved = serde_json::to_string(&a).unwrap();
        assert_eq!(serde_json::from_str::<Appearance>(&saved).unwrap(), a);
        let old: Appearance =
            serde_json::from_str(r#"{"changing": false, "own": [{"name": "Sea", "hue": 200}]}"#).unwrap();
        assert_eq!((old.changing, old.own[0].colors.hue, old.own[0].colors.light), (false, 200.0, 0.0));
    }
}
