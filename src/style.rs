//! Visual style tokens, curated presets and the orthogonal style model layered on top of the
//! Winc / Antigravity palettes.
//!
//! Palettes live in `theme.rs` and `theme_pack.rs`; this module decides how those colours are
//! turned into surfaces, islands, typography and backdrops for each skin, layout and preset.

use cpui::{Color, FontKind, FontSet, FontSpec, FontStack, Theme};

use crate::settings::{
    Accent, Backdrop, Layout, Settings, SidebarMode, StylePreset, StyleSettings, UiSkin,
};
use crate::theme;
use crate::theme_pack::{self, ThemePack};

/// The first custom font stack registered on every window: a display serif for headings and
/// brand text (falls back to the interface font when no serif is installed).
pub const DISPLAY_FONT: FontKind = FontKind::Custom(0);

/// Registers all font stacks the interface can pick from. CPUI fixes fonts per window, so every
/// candidate is registered up front and styles only choose which kind to draw with.
pub fn font_set() -> FontSet {
    let mut fonts = FontSet::default();
    fonts.add(FontStack::proportional(vec![
        FontSpec::Name("Songti SC".into()),
        FontSpec::Name("STSong".into()),
        FontSpec::Name("Noto Serif SC".into()),
        FontSpec::Name("Source Han Serif SC".into()),
        FontSpec::Name("SimSun".into()),
    ]));
    fonts
}

/// The curated bundle behind one preset card: list layout, material, backdrop and
/// recommended palette. Presets never change the current task view or which page is shown.
#[derive(Clone, Debug, PartialEq)]
pub struct PresetSpec {
    pub preset: StylePreset,
    pub skin: UiSkin,
    pub layout: Layout,
    pub detail_pane: bool,
    pub backdrop: Backdrop,
    pub backdrop_strength: u8,
    /// Recommended light / dark Winc theme ids.
    pub light: &'static str,
    pub dark: &'static str,
    /// Recommended theme pack (takes the palette from the pack instead of the Winc ids).
    pub pack: Option<&'static str>,
    pub accent: Option<Accent>,
}

/// Returns the bundle for a curated preset, or `None` for Custom.
pub fn preset_spec(preset: StylePreset) -> Option<PresetSpec> {
    let spec = match preset {
        StylePreset::Classic => PresetSpec {
            preset,
            skin: UiSkin::Classic,
            layout: Layout::List,
            detail_pane: true,
            backdrop: Backdrop::Theme,
            backdrop_strength: 80,
            light: "winc-paper",
            dark: "winc-night",
            pack: None,
            accent: None,
        },
        StylePreset::Paper => PresetSpec {
            preset,
            skin: UiSkin::Paper,
            layout: Layout::List,
            detail_pane: true,
            backdrop: Backdrop::None,
            backdrop_strength: 80,
            light: "winc-paper",
            dark: "veil-umber",
            pack: None,
            accent: Some(Accent::Clay),
        },
        StylePreset::Bento => PresetSpec {
            preset,
            skin: UiSkin::Glass,
            layout: Layout::Bento,
            detail_pane: true,
            backdrop: Backdrop::SoftLight,
            backdrop_strength: 88,
            light: "winc-paper",
            dark: "winc-night",
            pack: Some("greenhouse"),
            accent: None,
        },
        StylePreset::NightFlight => PresetSpec {
            preset,
            skin: UiSkin::DenseNight,
            layout: Layout::List,
            detail_pane: true,
            backdrop: Backdrop::None,
            backdrop_strength: 80,
            light: "winc-day",
            dark: "veil-night",
            pack: None,
            accent: Some(Accent::Indigo),
        },
        StylePreset::RainLantern => PresetSpec {
            preset,
            skin: UiSkin::Nocturne,
            layout: Layout::Bento,
            detail_pane: true,
            // The kyoto-rain theme pack carries the rainy lantern scene.
            backdrop: Backdrop::Theme,
            backdrop_strength: 90,
            light: "winc-paper",
            dark: "winc-night",
            pack: Some("kyoto-rain"),
            accent: None,
        },
        StylePreset::Board => PresetSpec {
            preset,
            skin: UiSkin::Soft,
            layout: Layout::List,
            detail_pane: true,
            backdrop: Backdrop::None,
            backdrop_strength: 80,
            light: "mist",
            dark: "dusk",
            pack: None,
            accent: Some(Accent::Indigo),
        },
        StylePreset::Custom => return None,
    };
    Some(spec)
}

/// Applies a curated preset to the settings, including its recommended palette, list
/// layout, material and backdrop. The current task view and page are left untouched.
pub fn apply_preset(settings: &mut Settings, preset: StylePreset) -> bool {
    let Some(spec) = preset_spec(preset) else {
        return false;
    };
    settings.style.preset = preset;
    settings.style.base = preset;
    settings.style.layout = spec.layout;
    settings.style.detail_pane = spec.detail_pane;
    settings.style.backdrop = spec.backdrop;
    settings.style.backdrop_strength = spec.backdrop_strength;
    settings.set_skin(spec.skin);
    settings.theme = spec.pack.map(str::to_string);
    settings.theme_light = spec.light.to_string();
    settings.theme_dark = spec.dark.to_string();
    settings.accent_override = spec.accent;
    true
}

/// Palette used to preview a preset tile in the settings gallery.
pub fn preset_palette(preset: StylePreset, dark: bool) -> Option<theme::Palette> {
    let spec = preset_spec(preset)?;
    if let Some(id) = spec.pack {
        let pack = theme_pack::builtins().iter().find(|pack| pack.id == id)?;
        return Some(theme::pack_palette(pack, dark));
    }
    Some(theme::palette(if dark { spec.dark } else { spec.light }))
}

/// The current palette (tuned for the active skin on Winc themes, pack palette otherwise).
pub fn current_palette(settings: &Settings, custom: &[ThemePack], dark: bool) -> theme::Palette {
    if let Some(pack) = settings
        .theme
        .as_deref()
        .and_then(|id| theme_pack::find(id, custom))
    {
        return theme::pack_palette(pack, dark);
    }
    theme::palette_for(&settings.theme_light, &settings.theme_dark, dark)
}

/// Everything the drawing code needs to know about the chosen look for this frame. Copyable so
/// widget helpers can take it by value without borrowing the app.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub preset: StylePreset,
    pub skin: UiSkin,
    pub layout: Layout,
    pub detail_pane: bool,
    pub sidebar: SidebarMode,
    pub backdrop: Backdrop,
    pub backdrop_strength: u8,
    pub island_radius: Option<f32>,
    pub island_pad: Option<f32>,
    pub island_gap: Option<f32>,
    pub island_inner_pad: Option<f32>,
    pub dark: bool,
}

impl Look {
    pub fn new(style: &StyleSettings, dark: bool) -> Look {
        Look {
            preset: style.preset,
            skin: style.skin,
            layout: style.layout,
            detail_pane: style.detail_pane,
            sidebar: style.sidebar,
            backdrop: style.backdrop,
            backdrop_strength: style.backdrop_strength,
            island_radius: style.island_radius,
            island_pad: style.island_pad,
            island_gap: style.island_gap,
            island_inner_pad: style.island_inner_pad,
            dark,
        }
    }

    /// Whether the shell floats rounded islands over the window backdrop. Only the Bento
    /// list layout does; materials never force floating islands.
    pub fn islands(&self) -> bool {
        self.layout == Layout::Bento
    }

    /// Normalized backdrop visibility, 0..=1.
    pub fn backdrop_level(&self) -> f32 {
        (self.backdrop_strength.clamp(0, 100) as f32 / 100.0).clamp(0.15, 1.0)
    }

    /// Font used for headings and brand text, when the skin calls for a display serif.
    pub fn display_font(&self) -> Option<FontKind> {
        if self.skin.serif() {
            Some(DISPLAY_FONT)
        } else {
            None
        }
    }

    /// Width of the full sidebar for this skin.
    pub fn sidebar_width(&self) -> f32 {
        match self.skin {
            UiSkin::DenseNight => 208.0,
            UiSkin::Paper => 216.0,
            UiSkin::Glass | UiSkin::Nocturne => 232.0,
            _ => 256.0,
        }
    }

    /// Outer inset between the window edge and the floating islands.
    pub fn island_pad(&self) -> f32 {
        self.island_pad.unwrap_or(12.0)
    }

    /// Gap between the floating islands.
    pub fn island_gap(&self) -> f32 {
        self.island_gap.unwrap_or(10.0)
    }

    /// Corner radius of the large floating panels.
    pub fn island_radius(&self, t: &Theme) -> f32 {
        if let Some(value) = self.island_radius {
            return value;
        }
        match self.skin {
            UiSkin::Glass => 20.0,
            UiSkin::Nocturne => 18.0,
            UiSkin::DenseNight => 8.0,
            UiSkin::Paper => 12.0,
            _ => theme::radius(t, 12.0).max(12.0),
        }
    }

    /// Padding between an island's border and its main content; the sidebar keeps a
    /// narrower, proportional share of it.
    pub fn island_inner_pad(&self) -> f32 {
        if let Some(value) = self.island_inner_pad {
            return value;
        }
        match self.skin {
            UiSkin::DenseNight => 14.0,
            UiSkin::Paper => 20.0,
            UiSkin::Soft => 22.0,
            UiSkin::Glass | UiSkin::Nocturne => 18.0,
            _ => 26.0,
        }
    }

    /// Corner radius of an inner task card in the current shell.
    pub fn card_radius(&self, t: &Theme) -> f32 {
        match self.skin {
            UiSkin::Glass => 16.0,
            UiSkin::Nocturne => 15.0,
            UiSkin::DenseNight => 8.0,
            UiSkin::Paper => 10.0,
            UiSkin::Soft => 14.0,
            _ => theme::radius(t, 12.0),
        }
    }

    /// Whether list rows are drawn as separate rounded cards (Bento / glass materials).
    pub fn card_rows(&self) -> bool {
        matches!(self.skin, UiSkin::Glass | UiSkin::Nocturne) || self.layout == Layout::Bento
    }

    /// Background of a main / floating panel over the backdrop.
    pub fn panel_bg(&self, t: &Theme) -> Color {
        let dark = t.is_dark();
        match self.skin {
            UiSkin::Classic | UiSkin::Qq | UiSkin::Retro | UiSkin::Cartoon | UiSkin::Paper => {
                t.background
            }
            UiSkin::Soft => {
                if self.islands() {
                    t.surface.alpha(if dark { 0.9 } else { 0.92 })
                } else {
                    t.background
                }
            }
            UiSkin::Glass => {
                let tint = t.surface.mix(t.background, 0.3);
                if self.islands() {
                    tint.alpha(if dark { 0.66 } else { 0.74 })
                } else {
                    t.background.alpha(0.88)
                }
            }
            UiSkin::DenseNight => t.background.alpha(if self.backdrop != Backdrop::None {
                0.94
            } else {
                1.0
            }),
            UiSkin::Nocturne => {
                t.surface
                    .mix(t.background, 0.35)
                    .alpha(if dark { 0.6 } else { 0.72 })
            }
        }
    }

    /// Background of a sidebar / side island.
    pub fn side_bg(&self, t: &Theme) -> Color {
        let dark = t.is_dark();
        match self.skin {
            UiSkin::Classic => t.muted.mix(t.background, if dark { 0.45 } else { 0.5 }),
            UiSkin::Qq => t.muted.mix(t.accent, if dark { 0.16 } else { 0.1 }),
            UiSkin::Retro => t.muted.mix(t.warning, if dark { 0.04 } else { 0.05 }),
            UiSkin::Cartoon => t.muted.mix(t.accent, if dark { 0.2 } else { 0.12 }),
            UiSkin::Paper => {
                if dark {
                    t.muted.mix(t.background, 0.35)
                } else {
                    t.muted.mix(t.background, 0.45)
                }
            }
            UiSkin::Soft => t.muted.mix(t.accent, if dark { 0.1 } else { 0.05 }),
            UiSkin::Glass => t
                .surface
                .mix(t.background, 0.25)
                .alpha(if dark { 0.62 } else { 0.7 }),
            UiSkin::DenseNight => t.background.mix(t.surface, if dark { 0.55 } else { 0.15 }),
            UiSkin::Nocturne => {
                t.surface
                    .mix(t.background, 0.45)
                    .alpha(if dark { 0.54 } else { 0.66 })
            }
        }
    }

    /// Background for task rows / cards inside the list.
    pub fn card_bg(&self, t: &Theme) -> Color {
        let dark = t.is_dark();
        match self.skin {
            UiSkin::Glass => t.surface.alpha(if dark { 0.78 } else { 0.86 }),
            UiSkin::Nocturne => t.surface.alpha(if dark { 0.7 } else { 0.8 }),
            UiSkin::Soft => t.surface.alpha(if dark { 0.86 } else { 0.9 }),
            UiSkin::DenseNight => t.surface.alpha(if dark { 0.72 } else { 0.9 }),
            UiSkin::Paper => t.surface.alpha(if dark { 0.85 } else { 0.8 }),
            _ => t.surface,
        }
    }

    /// Subtle highlight border used on floating glass islands.
    pub fn glass_edge(&self, t: &Theme) -> Color {
        let dark = t.is_dark();
        match self.skin {
            UiSkin::Glass | UiSkin::Nocturne => {
                if dark {
                    t.accent.mix(Color::hex(0xFFFFFF), 0.28).alpha(0.26)
                } else {
                    Color::hex(0xFFFFFF).alpha(0.78)
                }
            }
            _ => t.border,
        }
    }

    /// Selection / active tint for navigation rows.
    pub fn accent_tint(&self, t: &Theme, amount_light: f32, amount_dark: f32) -> Color {
        t.accent.alpha(if t.is_dark() {
            amount_dark
        } else {
            amount_light
        })
    }
}

/// The navigation row styling for a skin: radius, height, selected fill, label/icon ink and
/// whether the selected row shows an accent bar.
#[derive(Clone, Copy, Debug)]
pub struct NavStyle {
    pub radius: f32,
    pub height: f32,
    pub bg: Option<Color>,
    pub label: Color,
    pub ink: Color,
    pub accent: Color,
    pub bar: bool,
}

/// Computes the selected state look for sidebar rows.
pub fn nav_style(look: Look, t: &Theme) -> NavStyle {
    let dark = t.is_dark();
    let tint = t.accent.alpha(if dark { 0.2 } else { 0.11 });
    match look.skin {
        UiSkin::Classic => NavStyle {
            radius: 8.0,
            height: 34.0,
            bg: Some(tint),
            label: t.foreground,
            ink: t.foreground,
            accent: theme::accent_ink(t),
            bar: false,
        },
        UiSkin::Qq | UiSkin::Cartoon => NavStyle {
            radius: 17.0,
            height: 34.0,
            bg: Some(t.accent),
            label: t.accent_foreground,
            ink: t.accent_foreground,
            accent: t.accent_foreground,
            bar: false,
        },
        UiSkin::Retro => NavStyle {
            radius: 2.0,
            height: 34.0,
            bg: Some(t.foreground),
            label: t.background,
            ink: t.background,
            accent: t.background,
            bar: false,
        },
        UiSkin::Paper => NavStyle {
            radius: 8.0,
            height: 34.0,
            bg: Some(t.accent.alpha(if dark { 0.12 } else { 0.075 })),
            label: t.accent.mix(t.foreground, 0.25),
            ink: t.foreground,
            accent: t.accent.mix(t.foreground, 0.15),
            bar: true,
        },
        UiSkin::Soft => NavStyle {
            radius: 17.0,
            height: 34.0,
            bg: Some(tint),
            label: t.foreground,
            ink: t.foreground,
            accent: theme::accent_ink(t),
            bar: false,
        },
        UiSkin::Glass | UiSkin::Nocturne => NavStyle {
            radius: 14.0,
            height: 34.0,
            bg: Some(t.accent.alpha(if dark { 0.22 } else { 0.15 })),
            label: t.foreground,
            ink: t.foreground,
            accent: theme::accent_ink(t),
            bar: false,
        },
        UiSkin::DenseNight => NavStyle {
            radius: 6.0,
            height: 30.0,
            bg: Some(t.accent.alpha(if dark { 0.16 } else { 0.12 })),
            label: t.accent.mix(t.foreground, 0.3),
            ink: t.foreground,
            accent: theme::accent_ink(t),
            bar: false,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::View;
    use crate::settings::Settings;

    #[test]
    fn look_honours_configured_island_geometry() {
        let t = theme::theme("winc-paper");
        let mut style = Settings::default().style;
        style.layout = Layout::Bento;
        let look = Look::new(&style, false);
        // Without overrides the skin decides: the islands stay compact by default.
        assert!(look.island_radius(&t) <= 20.0);
        assert_eq!(look.island_pad(), 12.0);
        assert_eq!(look.island_gap(), 10.0);
        assert!(look.island_inner_pad() <= 26.0);
        // Configured numbers win.
        style.island_radius = Some(6.0);
        style.island_pad = Some(4.0);
        style.island_gap = Some(6.0);
        style.island_inner_pad = Some(10.0);
        let look = Look::new(&style, false);
        assert_eq!(look.island_radius(&t), 6.0);
        assert_eq!(look.island_pad(), 4.0);
        assert_eq!(look.island_gap(), 6.0);
        assert_eq!(look.island_inner_pad(), 10.0);
    }

    #[test]
    fn presets_apply_expected_style_and_palette() {
        let mut settings = Settings::default();
        assert!(apply_preset(&mut settings, StylePreset::Paper));
        assert_eq!(settings.style.preset, StylePreset::Paper);
        assert_eq!(settings.style.base, StylePreset::Paper);
        assert_eq!(settings.style.skin, UiSkin::Paper);
        assert_eq!(settings.ui_skin, UiSkin::Paper);
        assert_eq!(settings.style.layout, Layout::List);
        assert_eq!(settings.accent_override, Some(Accent::Clay));
        assert_eq!(settings.theme, None);
        let (light, _) = crate::theme::themes_for(
            &settings.theme_light,
            &settings.theme_dark,
            settings.accent_override,
            settings.style.skin,
        );
        assert_eq!(light.ring, Color::hex(Accent::Clay.rgb(false)));

        assert!(apply_preset(&mut settings, StylePreset::RainLantern));
        assert_eq!(settings.style.layout, Layout::Bento);
        assert_eq!(settings.style.backdrop, Backdrop::Theme);
        assert_eq!(settings.theme.as_deref(), Some("kyoto-rain"));

        // Presets always carry their recommended palette; manual tweaks below leave it alone.
        settings.theme = None;
        settings.accent_override = Some(Accent::Pine);
        settings.style.layout = Layout::List;
        settings.style.mark_custom();
        assert_eq!(settings.style.layout, Layout::List);
        assert_eq!(settings.style.preset, StylePreset::Custom);
        assert_eq!(settings.style.base, StylePreset::RainLantern);
        assert_eq!(settings.accent_override, Some(Accent::Pine));

        // Presets never change the current task view or page; switching pages is navigation.
        settings.view = View::Upcoming;
        settings.style.page = crate::settings::Page::Board;
        assert!(apply_preset(&mut settings, StylePreset::Board));
        assert_eq!(settings.style.page, crate::settings::Page::Board);
        assert_eq!(settings.style.layout, Layout::List);
        assert_eq!(settings.view, View::Upcoming);
    }

    #[test]
    fn only_the_bento_layout_floats_islands() {
        let mut style = StyleSettings::default();
        style.skin = UiSkin::Nocturne;
        let look = Look::new(&style, true);
        assert!(!look.islands());
        style.layout = Layout::Bento;
        let look = Look::new(&style, true);
        assert!(look.islands());
    }

    #[test]
    fn curated_presets_have_specs_and_preview_palettes() {
        for preset in StylePreset::CURATED {
            let spec = preset_spec(preset).expect("curated preset spec");
            assert_eq!(spec.preset, preset);
            assert!(preset_palette(preset, false).is_some());
            assert!(preset_palette(preset, true).is_some());
            assert_eq!(preset_palette(preset, false).unwrap().dark, false);
            assert_eq!(preset_palette(preset, true).unwrap().dark, true);
        }
        assert!(preset_spec(StylePreset::Custom).is_none());
    }
}
