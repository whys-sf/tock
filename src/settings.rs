//! User preferences stored alongside the tasks.

use serde::{Deserialize, Serialize};

use crate::model::View;
use crate::pet_sheet::InstalledPet;
use crate::theme_pack::ThemePack;

/// Which appearance the window follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

/// An optional accent colour overriding the chosen Winc theme's accent. The six Tock
/// accents are tuned for white text on filled surfaces in both appearances.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Accent {
    #[default]
    Pine,
    Clay,
    Amber,
    Ocean,
    Indigo,
    Plum,
}

impl Accent {
    /// The accents offered in Settings, in display order.
    pub const ALL: [Accent; 6] = [
        Accent::Pine,
        Accent::Clay,
        Accent::Amber,
        Accent::Ocean,
        Accent::Indigo,
        Accent::Plum,
    ];

    /// The accent colour as 0xRRGGBB for the light or dark theme.
    pub fn rgb(self, dark: bool) -> u32 {
        match (self, dark) {
            (Accent::Pine, false) => 0x2B8360,
            (Accent::Pine, true) => 0x2C8363,
            (Accent::Clay, false) => 0xBC4F38,
            (Accent::Clay, true) => 0xBD5239,
            (Accent::Amber, false) => 0xB45309,
            (Accent::Amber, true) => 0xB5580F,
            (Accent::Ocean, false) => 0x1C7A9E,
            (Accent::Ocean, true) => 0x1D7A9D,
            (Accent::Indigo, false) => 0x4B55C9,
            (Accent::Indigo, true) => 0x5A66D6,
            (Accent::Plum, false) => 0x8E4A9E,
            (Accent::Plum, true) => 0x9956AB,
        }
    }
}

/// The overall UI material style. Colours still come from the light/dark themes and optional
/// accent; the skin changes shapes, borders, surface treatments, fonts and small decorations
/// across the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum UiSkin {
    /// The clean Winc-style look Tock started with.
    #[default]
    Classic,
    /// A bright, rounded, glossy instant-messenger look inspired by classic QQ.
    Qq,
    /// Square corners, heavier frames and a paper/typewriter feel.
    Retro,
    /// Big rounded corners, thick outlines and playful pastel surfaces.
    Cartoon,
    /// Warm rice paper, hairline rules, serif headings and a vermilion accent.
    Paper,
    /// Soft, rounded, almost borderless light surfaces with gentle shadows.
    Soft,
    /// Frosted, airy translucent islands with cool light borders and large corners.
    Glass,
    /// Compact, dense, dark graphite workspace with crisp accent hairlines.
    DenseNight,
    /// Midnight rain scene behind warm, dark, translucent glass cards.
    Nocturne,
}

impl UiSkin {
    /// The primary materials offered in the settings gallery, in display order.
    pub const MAIN: [UiSkin; 6] = [
        UiSkin::Classic,
        UiSkin::Paper,
        UiSkin::Soft,
        UiSkin::Glass,
        UiSkin::DenseNight,
        UiSkin::Nocturne,
    ];

    /// Older materials kept behind the "More materials" disclosure.
    pub const LEGACY: [UiSkin; 3] = [UiSkin::Qq, UiSkin::Retro, UiSkin::Cartoon];

    /// All materials in display order.
    pub const ALL: [UiSkin; 9] = [
        UiSkin::Classic,
        UiSkin::Paper,
        UiSkin::Soft,
        UiSkin::Glass,
        UiSkin::DenseNight,
        UiSkin::Nocturne,
        UiSkin::Qq,
        UiSkin::Retro,
        UiSkin::Cartoon,
    ];

    pub fn key(self) -> &'static str {
        match self {
            UiSkin::Classic => "classic",
            UiSkin::Qq => "qq",
            UiSkin::Retro => "retro",
            UiSkin::Cartoon => "cartoon",
            UiSkin::Paper => "paper",
            UiSkin::Soft => "soft",
            UiSkin::Glass => "glass",
            UiSkin::DenseNight => "dense_night",
            UiSkin::Nocturne => "nocturne",
        }
    }

    /// Whether headings and brand text use the serif display stack.
    pub fn serif(self) -> bool {
        matches!(self, UiSkin::Paper | UiSkin::Nocturne)
    }

    /// Whether rows use a compact, high-density layout.
    pub fn compact(self) -> bool {
        matches!(self, UiSkin::DenseNight)
    }

    /// Whether translucent panels let the backdrop show through.
    pub fn translucent(self) -> bool {
        matches!(self, UiSkin::Glass | UiSkin::Nocturne)
    }
}

/// A one-click visual direction: a curated bundle of skin, layout, backdrop and palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum StylePreset {
    #[default]
    Classic,
    Paper,
    Bento,
    NightFlight,
    RainLantern,
    Board,
    Custom,
}

/// Preset ids as older files may hold them. The timeline preset is retired with its page, so
/// a file that still names it loads as a custom style instead of failing to parse.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum LegacyPreset {
    Classic,
    Paper,
    Bento,
    NightFlight,
    RainLantern,
    Timeline,
    Board,
    Custom,
}

impl<'de> Deserialize<'de> for StylePreset {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(match LegacyPreset::deserialize(deserializer)? {
            LegacyPreset::Classic => StylePreset::Classic,
            LegacyPreset::Paper => StylePreset::Paper,
            LegacyPreset::Bento => StylePreset::Bento,
            LegacyPreset::NightFlight => StylePreset::NightFlight,
            LegacyPreset::RainLantern => StylePreset::RainLantern,
            LegacyPreset::Timeline => StylePreset::Custom,
            LegacyPreset::Board => StylePreset::Board,
            LegacyPreset::Custom => StylePreset::Custom,
        })
    }
}

impl StylePreset {
    /// Offered presets in display order (including Custom).
    pub const ALL: [StylePreset; 7] = [
        StylePreset::Classic,
        StylePreset::Paper,
        StylePreset::Bento,
        StylePreset::NightFlight,
        StylePreset::RainLantern,
        StylePreset::Board,
        StylePreset::Custom,
    ];

    /// The curated presets shown as cards (Custom appears only while active).
    pub const CURATED: [StylePreset; 6] = [
        StylePreset::Classic,
        StylePreset::Paper,
        StylePreset::Bento,
        StylePreset::NightFlight,
        StylePreset::RainLantern,
        StylePreset::Board,
    ];

    pub fn key(self) -> &'static str {
        match self {
            StylePreset::Classic => "classic",
            StylePreset::Paper => "paper",
            StylePreset::Bento => "bento",
            StylePreset::NightFlight => "night_flight",
            StylePreset::RainLantern => "rain_lantern",
            StylePreset::Board => "board",
            StylePreset::Custom => "custom",
        }
    }
}

/// The top-level page structure of the main window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    /// The task list with views, projects, search and the chosen list layout.
    #[default]
    List,
    /// A three-column board grouping every task by stage.
    Board,
}

/// Page ids as older files may hold them; the retired timeline page now reads as the list.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum LegacyPage {
    List,
    Timeline,
    Board,
}

impl<'de> Deserialize<'de> for Page {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(match LegacyPage::deserialize(deserializer)? {
            LegacyPage::List | LegacyPage::Timeline => Page::List,
            LegacyPage::Board => Page::Board,
        })
    }
}

impl Page {
    pub const ALL: [Page; 2] = [Page::List, Page::Board];

    pub fn key(self) -> &'static str {
        match self {
            Page::List => "list",
            Page::Board => "board",
        }
    }
}

/// The list layout used on the task-list page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    /// The classic sidebar and task list.
    #[default]
    List,
    /// Floating rounded panels (sidebar, list) over the backdrop.
    Bento,
}

impl Layout {
    pub const ALL: [Layout; 2] = [Layout::List, Layout::Bento];

    pub fn key(self) -> &'static str {
        match self {
            Layout::List => "list",
            Layout::Bento => "bento",
        }
    }
}

/// The animated backdrop behind the whole window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Backdrop {
    /// No wallpaper or backdrop scene.
    None,
    /// Follow the active theme pack: its wallpaper image or animated scene.
    #[default]
    Theme,
    /// A soft drifting light backdrop tinted by the current palette.
    SoftLight,
}

impl Backdrop {
    pub const ALL: [Backdrop; 3] = [Backdrop::None, Backdrop::Theme, Backdrop::SoftLight];

    pub fn key(self) -> &'static str {
        match self {
            Backdrop::None => "none",
            Backdrop::Theme => "theme",
            Backdrop::SoftLight => "soft_light",
        }
    }
}

/// Whether the task-list sidebar is shown. The narrow icon-only sidebar is retired; old
/// configs that name it open it full instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SidebarMode {
    #[default]
    Full,
    Hidden,
}

impl<'de> Deserialize<'de> for SidebarMode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = Option::<String>::deserialize(deserializer)?;
        Ok(match raw.as_deref() {
            Some("hidden") => SidebarMode::Hidden,
            _ => SidebarMode::Full,
        })
    }
}

/// User-chosen visual style: material, page, list layout and backdrop, with the last
/// one-click preset remembered for the settings gallery. The palette stays in the existing
/// theme fields.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StyleSettings {
    /// Last preset picked (`Custom` after any manual tweak below).
    pub preset: StylePreset,
    /// Curated preset the custom tweaks started from (never `Custom`).
    pub base: StylePreset,
    /// Material skin (shapes, borders, surfaces, fonts; never a palette or page).
    pub skin: UiSkin,
    /// Last page shown (task list or board). Navigation state, not a style tweak.
    pub page: Page,
    /// List layout used on the task-list page.
    pub layout: Layout,
    /// Whether the right summary panel is shown on the board page.
    pub detail_pane: bool,
    /// Sidebar variant for the task-list page.
    pub sidebar: SidebarMode,
    /// Full-window backdrop.
    pub backdrop: Backdrop,
    /// Backdrop intensity, 0–100 (higher shows more of the scene).
    pub backdrop_strength: u8,
    /// Corner radius of the floating islands in points; `None` follows the skin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub island_radius: Option<f32>,
    /// Inset between the window edge and the floating islands in points; `None` uses 12.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub island_pad: Option<f32>,
    /// Gap between the two floating islands in points; `None` uses 10.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub island_gap: Option<f32>,
    /// Padding between an island's border and its content in points; `None` follows the skin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub island_inner_pad: Option<f32>,
}

impl Default for StyleSettings {
    fn default() -> Self {
        StyleSettings {
            preset: StylePreset::Classic,
            base: StylePreset::Classic,
            skin: UiSkin::Classic,
            page: Page::List,
            layout: Layout::List,
            detail_pane: true,
            sidebar: SidebarMode::Full,
            backdrop: Backdrop::Theme,
            backdrop_strength: 80,
            island_radius: None,
            island_pad: None,
            island_gap: None,
            island_inner_pad: None,
        }
    }
}

impl StyleSettings {
    /// Marks the style as custom after a manual change to one of its parts, remembering the
    /// preset it started from so it can be reset later.
    pub fn mark_custom(&mut self) {
        if self.preset != StylePreset::Custom {
            if self.base == StylePreset::Custom || self.base != self.preset {
                self.base = self.preset;
            }
            self.preset = StylePreset::Custom;
        }
    }

    /// Keeps the base preset concrete and aligned with non-custom presets.
    pub fn normalize(&mut self) {
        if self.base == StylePreset::Custom {
            self.base = StylePreset::Classic;
        }
        if self.preset != StylePreset::Custom {
            self.base = self.preset;
        }
        self.backdrop_strength = self.backdrop_strength.min(100);
        // Keep hand-edited numbers usable: a negative radius or a padding wider than the
        // window would break the island layout.
        self.island_radius = self.island_radius.map(|v| v.clamp(0.0, 44.0));
        self.island_pad = self.island_pad.map(|v| v.clamp(0.0, 32.0));
        self.island_gap = self.island_gap.map(|v| v.clamp(0.0, 32.0));
        self.island_inner_pad = self.island_inner_pad.map(|v| v.clamp(4.0, 40.0));
    }
}

#[derive(Clone, Copy, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
enum LegacyLayout {
    #[default]
    List,
    /// Kept so older files still load; it now maps to the plain list.
    ThreePane,
    Bento,
    Agenda,
    Board,
}

impl LegacyLayout {
    fn layout(self) -> Layout {
        match self {
            LegacyLayout::Bento => Layout::Bento,
            // The three-pane layout is gone: details open in the task sheet instead.
            _ => Layout::List,
        }
    }

    fn page(self) -> Option<Page> {
        match self {
            // The timeline page is gone: an old agenda layout now reads as the task list.
            LegacyLayout::Board => Some(Page::Board),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
enum LegacyBackdrop {
    None,
    #[default]
    Theme,
    SoftLight,
    RainLantern,
}

impl<'de> Deserialize<'de> for StyleSettings {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(default)]
        struct Wire {
            preset: StylePreset,
            base: Option<StylePreset>,
            skin: UiSkin,
            page: Option<Page>,
            layout: LegacyLayout,
            detail_pane: bool,
            sidebar: SidebarMode,
            backdrop: LegacyBackdrop,
            backdrop_strength: u8,
            island_radius: Option<f32>,
            island_pad: Option<f32>,
            island_gap: Option<f32>,
            island_inner_pad: Option<f32>,
        }
        impl Default for Wire {
            fn default() -> Self {
                let d = StyleSettings::default();
                Wire {
                    preset: d.preset,
                    base: None,
                    skin: d.skin,
                    page: None,
                    layout: LegacyLayout::List,
                    detail_pane: d.detail_pane,
                    sidebar: d.sidebar,
                    backdrop: LegacyBackdrop::Theme,
                    backdrop_strength: d.backdrop_strength,
                    island_radius: None,
                    island_pad: None,
                    island_gap: None,
                    island_inner_pad: None,
                }
            }
        }
        let wire = Wire::deserialize(deserializer)?;
        // Older files stored the timeline and board as layout values; fold them into the page
        // field, keeping the chosen list layout untouched.
        let page = wire.page.or_else(|| wire.layout.page()).unwrap_or_default();
        let base = wire
            .base
            .filter(|base| *base != StylePreset::Custom)
            .unwrap_or(if wire.preset == StylePreset::Custom {
                StylePreset::Classic
            } else {
                wire.preset
            });
        let backdrop = match wire.backdrop {
            LegacyBackdrop::None => Backdrop::None,
            LegacyBackdrop::Theme | LegacyBackdrop::RainLantern => Backdrop::Theme,
            LegacyBackdrop::SoftLight => Backdrop::SoftLight,
        };
        Ok(StyleSettings {
            preset: wire.preset,
            base,
            skin: wire.skin,
            page,
            layout: wire.layout.layout(),
            detail_pane: wire.detail_pane,
            sidebar: wire.sidebar,
            backdrop,
            backdrop_strength: wire.backdrop_strength.min(100),
            island_radius: wire.island_radius,
            island_pad: wire.island_pad,
            island_gap: wire.island_gap,
            island_inner_pad: wire.island_inner_pad,
        })
    }
}

/// What the main window's close button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CloseAction {
    /// Hide the app from the Dock and keep running in the tray, the default.
    #[default]
    MinimizeToTray,
    /// Quit the app straight away.
    Quit,
}

/// Desktop pet preferences.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PetSettings {
    /// Whether the floating pet window is shown.
    pub enabled: bool,
    /// Selected spritesheet pet: a curated bundled id or an installed custom pet id.
    /// Defaults to the first curated pet (`clay-fox`), also for older files without one.
    #[serde(
        default = "default_pet_sprite",
        skip_serializing_if = "Option::is_none"
    )]
    pub sprite: Option<String>,
    /// Last dragged position of the pet (top-left in logical screen pixels). `None` places it
    /// in the top-right corner the first time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<[f32; 2]>,
}

fn default_pet_sprite() -> Option<String> {
    Some(crate::pet_sheet::CURATED_PETS[0].id.to_string())
}

impl Default for PetSettings {
    fn default() -> Self {
        PetSettings {
            enabled: false,
            sprite: default_pet_sprite(),
            position: None,
        }
    }
}

impl PetSettings {
    /// Whether `id` is the selected sprite pet.
    pub fn sprite_is(&self, id: &str) -> bool {
        self.sprite.as_deref() == Some(id)
    }

    /// The custom sprite pet this selection refers to, if it is installed.
    pub fn installed<'a>(&self, pets: &'a [InstalledPet]) -> Option<&'a InstalledPet> {
        let id = self.sprite.as_deref()?;
        pets.iter().find(|pet| pet.id == id)
    }
}

/// Interface language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Zh,
    En,
}

/// A model service preset. Every provider speaks the OpenAI-compatible chat completions API;
/// picking one only suggests its address and usual model, both of which stay editable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AiProvider {
    #[default]
    Telecom,
    DeepSeek,
    OpenAi,
    Ollama,
    Custom,
}

impl AiProvider {
    /// The providers offered in Settings, in display order.
    pub const ALL: [AiProvider; 5] = [
        AiProvider::Telecom,
        AiProvider::DeepSeek,
        AiProvider::OpenAi,
        AiProvider::Ollama,
        AiProvider::Custom,
    ];

    /// The suggested base URL (without a trailing slash).
    pub fn default_url(self) -> &'static str {
        match self {
            AiProvider::Telecom => "https://aigw.telecomjs.com/v1",
            AiProvider::DeepSeek => "https://api.deepseek.com/v1",
            AiProvider::OpenAi => "https://api.openai.com/v1",
            AiProvider::Ollama => "http://localhost:11434/v1",
            AiProvider::Custom => "",
        }
    }

    /// The suggested model name.
    pub fn default_model(self) -> &'static str {
        match self {
            AiProvider::Telecom => "deepseek-v4.1-flash-new",
            AiProvider::DeepSeek => "deepseek-chat",
            AiProvider::OpenAi => "gpt-4o-mini",
            AiProvider::Ollama => "qwen2.5:7b",
            AiProvider::Custom => "",
        }
    }
}

/// The connection settings of the model service used for AI features.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiSettings {
    pub provider: AiProvider,
    /// The OpenAI-compatible base address, for example `https://aigw.telecomjs.com/v1`.
    pub api_url: String,
    /// The bearer token. Stored only in the local data file.
    pub api_key: String,
    pub model: String,
}

impl Default for AiSettings {
    fn default() -> Self {
        AiSettings {
            provider: AiProvider::Telecom,
            api_url: AiProvider::Telecom.default_url().to_string(),
            api_key: String::new(),
            model: AiProvider::Telecom.default_model().to_string(),
        }
    }
}

/// Everything the app remembers between launches besides the tasks themselves.
fn default_light_theme() -> String {
    "winc-paper".to_string()
}

fn default_dark_theme() -> String {
    "winc-night".to_string()
}

/// Everything the app remembers between launches besides the tasks themselves.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub mode: ThemeMode,
    /// Id of the Winc light theme, for example `winc-paper` (Winc 宣纸).
    #[serde(default = "default_light_theme")]
    pub theme_light: String,
    /// Id of the Winc dark theme, for example `winc-night` (Winc 夜航).
    #[serde(default = "default_dark_theme")]
    pub theme_dark: String,
    /// Optional Tock accent overriding the Winc theme's accent; `None` follows the theme.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent_override: Option<Accent>,
    /// Legacy single-axis UI style. Kept in sync with `style.skin` for older files and tools;
    /// new code reads and writes `style` instead.
    #[serde(default)]
    pub ui_skin: UiSkin,
    /// Visual style: skin, layout, backdrop and panel options.
    #[serde(default)]
    pub style: StyleSettings,
    #[serde(default)]
    pub lang: Lang,
    #[serde(default)]
    pub view: View,
    /// What closing the main window does: shrink to the tray (default) or quit.
    #[serde(default)]
    pub close_action: CloseAction,
    /// Desktop pet: enabled state and chosen character.
    #[serde(default)]
    pub pet: PetSettings,
    /// Selected Antigravity-style theme pack id; `None` uses the Winc themes below.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    /// Legacy custom theme packs from older `tock.json` files. New custom themes live as
    /// JSON files under the app data `themes/` folder; this is read once and migrated.
    #[serde(default, skip_serializing)]
    pub themes: Vec<ThemePack>,
    #[serde(default)]
    pub ai: AiSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mode: ThemeMode::System,
            theme_light: default_light_theme(),
            theme_dark: default_dark_theme(),
            accent_override: None,
            ui_skin: UiSkin::Classic,
            style: StyleSettings::default(),
            lang: Lang::Zh,
            view: View::All,
            close_action: CloseAction::MinimizeToTray,
            pet: PetSettings::default(),
            theme: None,
            themes: Vec::new(),
            ai: AiSettings::default(),
        }
    }
}

impl Settings {
    /// Normalizes legacy files: an old `ui_skin` (when no new style block exists) becomes the
    /// chosen skin, and both skin fields stay in sync afterwards.
    pub fn normalize(&mut self) {
        if self.style == StyleSettings::default() && self.ui_skin != UiSkin::Classic {
            self.style.skin = self.ui_skin;
        }
        self.ui_skin = self.style.skin;
        self.style.normalize();
    }

    /// Sets the material skin in both the new style block and the legacy field.
    pub fn set_skin(&mut self, skin: UiSkin) {
        self.style.skin = skin;
        self.ui_skin = skin;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ai_settings_default_to_the_telecom_gateway() {
        let ai = AiSettings::default();
        assert_eq!(ai.provider, AiProvider::Telecom);
        assert_eq!(ai.api_url, "https://aigw.telecomjs.com/v1");
        assert_eq!(ai.model, "deepseek-v4.1-flash-new");
        assert!(ai.api_key.is_empty());
        let json = serde_json::to_string(&ai).unwrap();
        let back: AiSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(back, ai);
    }

    #[test]
    fn every_provider_has_a_distinct_preset() {
        let urls: Vec<&str> = AiProvider::ALL.iter().map(|p| p.default_url()).collect();
        for (i, url) in urls.iter().enumerate() {
            for other in &urls[i + 1..] {
                assert_ne!(url, other, "provider URLs should differ");
            }
        }
        assert!(urls[0].starts_with("https://aigw.telecomjs.com/v1"));
        assert!(
            AiProvider::Ollama
                .default_url()
                .starts_with("http://localhost")
        );
        assert_eq!(AiProvider::Custom.default_url(), "");
    }

    #[test]
    fn old_ui_skin_migrates_into_style_and_stays_in_sync() {
        let json = r#"{"ui_skin":"retro"}"#;
        let mut settings: Settings = serde_json::from_str(json).unwrap();
        settings.normalize();
        assert_eq!(settings.style.skin, UiSkin::Retro);
        assert_eq!(settings.ui_skin, UiSkin::Retro);
        assert_eq!(settings.style.preset, StylePreset::Classic);
        assert_eq!(settings.style.layout, Layout::List);
        // New style block wins over a stale legacy field.
        let json = r#"{"ui_skin":"retro","style":{"skin":"glass","layout":"bento","backdrop":"soft_light"}}"#;
        let mut settings: Settings = serde_json::from_str(json).unwrap();
        settings.normalize();
        assert_eq!(settings.style.skin, UiSkin::Glass);
        assert_eq!(settings.ui_skin, UiSkin::Glass);
        assert_eq!(settings.style.layout, Layout::Bento);
        assert_eq!(settings.style.page, Page::List);
        assert_eq!(settings.style.backdrop, Backdrop::SoftLight);
        // Round-trip preserves the new style settings.
        let back: Settings =
            serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
        assert_eq!(back.style, settings.style);
    }

    #[test]
    fn island_geometry_is_configurable_and_clamped() {
        // Absent fields follow the skin; hand-edited numbers are kept within usable ranges.
        let json = r#"{"style":{"layout":"bento"}}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.style.island_radius, None);
        assert_eq!(settings.style.island_pad, None);
        assert_eq!(settings.style.island_gap, None);
        assert_eq!(settings.style.island_inner_pad, None);

        let json = r#"{"style":{"layout":"bento","island_radius":8,"island_pad":6,"island_gap":5,"island_inner_pad":10}}"#;
        let mut settings: Settings = serde_json::from_str(json).unwrap();
        settings.normalize();
        assert_eq!(settings.style.island_radius, Some(8.0));
        assert_eq!(settings.style.island_pad, Some(6.0));
        assert_eq!(settings.style.island_gap, Some(5.0));
        assert_eq!(settings.style.island_inner_pad, Some(10.0));
        let back: StyleSettings =
            serde_json::from_str(&serde_json::to_string(&settings.style).unwrap()).unwrap();
        assert_eq!(back, settings.style);

        let json = r#"{"style":{"island_radius":-4,"island_pad":200,"island_gap":-1,"island_inner_pad":0}}"#;
        let mut settings: Settings = serde_json::from_str(json).unwrap();
        settings.normalize();
        assert_eq!(settings.style.island_radius, Some(0.0));
        assert_eq!(settings.style.island_pad, Some(32.0));
        assert_eq!(settings.style.island_gap, Some(0.0));
        assert_eq!(settings.style.island_inner_pad, Some(4.0));
    }

    #[test]
    fn old_layouts_and_backdrops_migrate_into_the_new_style_model() {
        // The timeline and board used to be layout values; the retired timeline now loads as
        // the task list with a custom style, and its preset as a custom one.
        let json = r#"{"style":{"preset":"timeline","layout":"agenda","backdrop":"soft_light"}}"#;
        let mut settings: Settings = serde_json::from_str(json).unwrap();
        settings.normalize();
        assert_eq!(settings.style.page, Page::List);
        assert_eq!(settings.style.layout, Layout::List);
        assert_eq!(settings.style.preset, StylePreset::Custom);
        assert_eq!(settings.style.base, StylePreset::Classic);
        assert_eq!(settings.style.backdrop, Backdrop::SoftLight);
        // A file that still names the page itself loads too.
        let json = r#"{"style":{"page":"timeline"}}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.style.page, Page::List);

        let json = r#"{"style":{"layout":"board","preset":"board"}}"#;
        let mut settings: Settings = serde_json::from_str(json).unwrap();
        settings.normalize();
        assert_eq!(settings.style.page, Page::Board);
        assert_eq!(settings.style.layout, Layout::List);
        assert_eq!(settings.style.base, StylePreset::Board);

        // The retired rain-lantern backdrop falls back to following the theme pack.
        let json = r#"{"style":{"backdrop":"rain_lantern"}}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.style.backdrop, Backdrop::Theme);

        // The compact sidebar was retired; files that name it open it full.
        let json = r#"{"style":{"sidebar":"compact"}}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.style.sidebar, SidebarMode::Full);
        let json = r#"{"style":{"sidebar":"hidden"}}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.style.sidebar, SidebarMode::Hidden);

        // Old custom styles remember the default preset as their base.
        let json = r#"{"style":{"preset":"custom","page":"board","layout":"bento"}}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.style.base, StylePreset::Classic);
        assert_eq!(settings.style.page, Page::Board);
        assert_eq!(settings.style.layout, Layout::Bento);

        // New files round-trip page, layout and base untouched.
        let mut style = StyleSettings::default();
        style.preset = StylePreset::Bento;
        style.base = StylePreset::Bento;
        style.page = Page::Board;
        style.layout = Layout::Bento;
        style.mark_custom();
        let json = serde_json::to_string(&style).unwrap();
        let back: StyleSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(back, style);
        assert_eq!(back.page, Page::Board);
        assert_eq!(back.layout, Layout::Bento);
        assert_eq!(back.base, StylePreset::Bento);
    }

    #[test]
    fn style_settings_defaults_are_classic_and_safe() {
        let style = StyleSettings::default();
        assert_eq!(style.preset, StylePreset::Classic);
        assert_eq!(style.base, StylePreset::Classic);
        assert_eq!(style.skin, UiSkin::Classic);
        assert_eq!(style.page, Page::List);
        assert_eq!(style.layout, Layout::List);
        assert_eq!(style.sidebar, SidebarMode::Full);
        assert_eq!(style.backdrop, Backdrop::Theme);
        assert!(style.detail_pane);
        let mut tweaked = style.clone();
        tweaked.page = Page::Board;
        tweaked.mark_custom();
        assert_eq!(tweaked.preset, StylePreset::Custom);
        assert_eq!(tweaked.base, StylePreset::Classic);
    }

    #[test]
    fn old_settings_without_an_ai_block_get_the_default() {
        let json = r#"{"mode":"dark","accent":"clay","lang":"en","view":"all"}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.ai, AiSettings::default());
        assert_eq!(settings.mode, ThemeMode::Dark);
        assert_eq!(settings.theme_light, "winc-paper");
        assert_eq!(settings.theme_dark, "winc-night");
        // The old mandatory accent is ignored; the light/dark themes start as Winc 宣纸 / 夜航.
        assert_eq!(settings.accent_override, None);
        assert_eq!(settings.ui_skin, UiSkin::Classic);
        // Closing the window shrinks to the tray unless the user changes it.
        assert_eq!(settings.close_action, CloseAction::MinimizeToTray);
        assert!(!settings.pet.enabled);
        assert_eq!(settings.pet.sprite.as_deref(), Some("clay-fox"));
        assert_eq!(settings.pet.position, None);
        assert_eq!(settings.theme, None);
        assert!(settings.themes.is_empty());
    }

    #[test]
    fn close_action_round_trips_and_defaults_to_tray() {
        let mut settings = Settings::default();
        assert_eq!(settings.close_action, CloseAction::MinimizeToTray);
        settings.close_action = CloseAction::Quit;
        let json = serde_json::to_string(&settings).unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.close_action, CloseAction::Quit);
        let old: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(old.close_action, CloseAction::MinimizeToTray);
    }
}
