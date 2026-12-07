//! NIRU suite colours, as NIRUPRODRIVE paints with them.
//!
//! The theme itself comes from NIRUKIT (`nirukit::theme`): the theme
//! NIRUWM publishes as `_NIRUWM_THEME` on the root window (else `theme` in
//! `~/.config/niruwm/config.toml`), a user theme file and the `[colors]` of
//! `~/.config/niruwm/appearance.toml`. Here its colours become the few this
//! window uses, with NIRUPRODRIVE's own shades for the surface, the
//! selection and the signal colours on a light ground.
use nirukit::theme as kit;
use std::path::Path;

pub use nirukit::theme::{config_home, home};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub background: u32,
    pub surface: u32,
    pub foreground: u32,
    pub muted: u32,
    pub border: u32,
    pub accent: u32,
    pub selected: u32,
    pub warning: u32,
    pub error: u32,
    pub success: u32,
}

impl Palette {
    /// A light theme (Carl Larsson) needs the light icon set.
    pub fn is_light(&self) -> bool {
        luminance(self.background) > 0.5
    }

    /// The accent, lifted towards the text when it is too close to the
    /// ground to mark anything (Noir's grey focus colour).
    pub fn mark(&self) -> u32 {
        if (luminance(self.accent) - luminance(self.background)).abs() < 0.35 {
            blend(self.accent, self.foreground, 0.55)
        } else {
            self.accent
        }
    }

    /// The window's colours from a NIRUKIT palette.
    pub fn from_kit(k: &kit::Palette) -> Self {
        let (background, foreground, accent) = (k.background, k.foreground, k.accent);
        let mut p = Palette {
            background,
            surface: blend(background, foreground, 0.05),
            foreground,
            muted: k.muted,
            border: k.border,
            accent,
            selected: blend(background, accent, 0.28),
            warning: k.warning,
            error: k.error,
            success: k.success,
        };
        // NIRUKIT's own signal colours (dark or light) give way to the
        // ones this window was made with; a colour the user chose stays.
        let light = p.is_light();
        let pick = |c: u32, kit_dark: u32, kit_light: u32, dark: u32, light_c: u32| {
            if c == kit_dark || c == kit_light {
                if light {
                    light_c
                } else {
                    dark
                }
            } else {
                c
            }
        };
        p.warning = pick(p.warning, 0xd7b36a, 0x8c5c1a, 0xd7b36a, 0x9a6a00);
        p.error = pick(p.error, 0xd77a7a, 0x9b3737, 0xd77a7a, 0xa02020);
        p.success = pick(p.success, 0x8fbf7f, 0x2f6f41, 0x8fbf7f, 0x3a7a2a);
        p
    }
}

/// The palette and the theme's name of a loaded NIRUKIT theme.
pub fn split(t: &kit::Theme) -> (Palette, String) {
    (Palette::from_kit(&t.palette), t.name.clone())
}

/// The palette and the theme's name, `root` being the theme NIRUWM
/// publishes on the root window (if any).
#[cfg(test)]
pub fn load(base: &Path, root: Option<&str>) -> (Palette, String) {
    split(&kit::load_from(base, root))
}

/// NIRUWM's font size (`font_size` in its configuration).
pub fn configured_font_size(base: &Path) -> Option<f32> {
    kit::configured_font_size(base)
}

/// `a` moved `amount` of the way to `b` (NIRUPRODRIVE's rounding, which
/// its look was made with).
pub fn blend(a: u32, b: u32, amount: f32) -> u32 {
    let mix = |x: u32, y: u32| {
        let x = (x & 0xff) as f32;
        let y = (y & 0xff) as f32;
        (x + (y - x) * amount).round().clamp(0.0, 255.0) as u32
    };
    (mix(a >> 16, b >> 16) << 16) | (mix(a >> 8, b >> 8) << 8) | mix(a, b)
}

fn luminance(c: u32) -> f32 {
    kit::luminance(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(tag: &str) -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("niruprodrive-theme-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("niruwm/themes")).unwrap();
        d
    }

    #[test]
    fn builtin_themes_keep_their_colours() {
        let d = dir("builtin");
        // Nord: what NIRUPRODRIVE 0.1 painted with.
        let (p, name) = load(&d, Some("niru-nord"));
        assert_eq!(name, "niru-nord");
        assert_eq!(p.background, 0x2e3440);
        assert_eq!(p.surface, blend(0x2e3440, 0xeceff4, 0.05));
        assert_eq!(p.selected, blend(0x2e3440, 0x88c0d0, 0.28));
        assert_eq!(
            (p.warning, p.error, p.success),
            (0xd7b36a, 0xd77a7a, 0x8fbf7f)
        );
        assert!(!p.is_light());
        let (p, _) = load(&d, Some("niru-carl-larsson"));
        assert!(p.is_light());
        assert_eq!(
            (p.warning, p.error, p.success),
            (0x9a6a00, 0xa02020, 0x3a7a2a)
        );
        // No theme anywhere: Noir.
        let (p, name) = load(&d, None);
        assert_eq!(name, "niru-noir");
        assert_eq!(p.background, 0x0f0f10);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_user_theme_file_wins_over_the_builtin_palette() {
        let d = dir("user");
        std::fs::write(
            d.join("niruwm/themes/mine.toml"),
            "[colors]\nbackground = \"101010\"\naccent = \"#ff8800\"\n",
        )
        .unwrap();
        std::fs::write(
            d.join("niruwm/config.toml"),
            "theme = \"mine\"\nfont_size = 15\n",
        )
        .unwrap();
        let (p, _) = load(&d, None);
        assert_eq!(p.background, 0x101010);
        assert_eq!(p.accent, 0xff8800);
        assert_eq!(configured_font_size(&d), Some(15.0));
        std::fs::remove_dir_all(d).unwrap();
    }
}
