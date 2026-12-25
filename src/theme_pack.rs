//! Antigravity-style themes: a paired light/dark palette plus an optional animated wallpaper.
//! Built-in themes ship with the app; users can generate more with AI or import a theme JSON.

use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

use cpui::{Bitmap, Color};
use serde::{Deserialize, Serialize};

use crate::settings::Lang;

/// Animated wallpaper scenes the main view can render behind the content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Scene {
    /// No wallpaper; just the theme's colours.
    #[default]
    None,
    /// Rainy night with warm lanterns, ripples and drifting petals (Kyoto midnight rain).
    RainLantern,
    /// Soft daylight or moonlit blossom petals and branches.
    Sakura,
    /// Deep-sea glow with jellyfish, caustic rays, marine snow and bubbles.
    Biolume,
    /// Floating greenhouse: clouds by day, fireflies and a glasshouse silhouette by night.
    Greenhouse,
    /// Waves of polar light above snowy hills.
    Aurora,
    /// Dusk glow with rising embers and drifting smoke.
    Embers,
}

impl Scene {
    pub const ALL: [Scene; 7] = [
        Scene::None,
        Scene::RainLantern,
        Scene::Sakura,
        Scene::Biolume,
        Scene::Greenhouse,
        Scene::Aurora,
        Scene::Embers,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Scene::None => "none",
            Scene::RainLantern => "rain_lantern",
            Scene::Sakura => "sakura",
            Scene::Biolume => "biolume",
            Scene::Greenhouse => "greenhouse",
            Scene::Aurora => "aurora",
            Scene::Embers => "embers",
        }
    }
}

/// One half (light or dark) of a theme's colours. Colours are `#RRGGBB` strings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemePalette {
    pub background: String,
    pub surface: String,
    pub foreground: String,
    pub muted: String,
    pub accent: String,
    pub accent_fill: String,
    pub danger: String,
    pub warning: String,
    pub success: String,
}

impl ThemePalette {
    pub fn background_color(&self) -> Color {
        parse_hex(&self.background).unwrap_or(Color::hex(0xF7F4EE))
    }

    pub fn surface_color(&self) -> Color {
        parse_hex(&self.surface).unwrap_or(Color::hex(0xFCFAF6))
    }

    pub fn foreground_color(&self) -> Color {
        parse_hex(&self.foreground).unwrap_or(Color::hex(0x2A2824))
    }

    pub fn muted_color(&self) -> Color {
        parse_hex(&self.muted).unwrap_or(Color::hex(0xEAE6DE))
    }

    pub fn accent_color(&self) -> Color {
        parse_hex(&self.accent).unwrap_or(Color::hex(0x2A62C8))
    }

    pub fn accent_fill_color(&self) -> Color {
        parse_hex(&self.accent_fill).unwrap_or(Color::hex(0x2A62C8))
    }

    pub fn danger_color(&self) -> Color {
        parse_hex(&self.danger).unwrap_or(Color::hex(0xB93A42))
    }

    pub fn warning_color(&self) -> Color {
        parse_hex(&self.warning).unwrap_or(Color::hex(0x8A5A00))
    }

    pub fn success_color(&self) -> Color {
        parse_hex(&self.success).unwrap_or(Color::hex(0x1C7A52))
    }
}

pub fn parse_hex(text: &str) -> Option<Color> {
    let hex = text.trim().strip_prefix('#').unwrap_or(text.trim());
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(hex, 16).ok().map(Color::hex)
}

/// Decodes JPEG, PNG or WebP wallpaper bytes and reports the file extension to store them with.
pub fn decode_image(bytes: &[u8]) -> Result<(Bitmap, &'static str), String> {
    let (bitmap, extension) = if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        (Bitmap::from_jpeg(bytes), "jpg")
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        (Bitmap::from_png(bytes), "png")
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        (Bitmap::from_webp(bytes), "webp")
    } else {
        return Err("不支持的图片格式（需要 JPEG、PNG 或 WebP）".into());
    };
    bitmap
        .map(|bitmap| (bitmap, extension))
        .map_err(|error| error.to_string())
}

/// Reads and decodes the wallpaper a theme JSON refers to, making sure the path stays inside
/// the theme's own folder.
fn load_pack_image(pack: &mut ThemePack, base: &Path) -> Result<(), String> {
    let Some(name) = pack.wallpaper.clone() else {
        return Ok(());
    };
    let relative = Path::new(&name);
    let mut parts = relative.components();
    let safe = matches!(parts.next(), Some(Component::Normal(_))) && parts.next().is_none();
    if name.trim().is_empty() || !safe {
        return Err(format!("无效的壁纸文件名：{name}"));
    }
    let bytes = std::fs::read(base.join(relative))
        .map_err(|error| format!("读取壁纸 {name} 失败：{error}"))?;
    let (bitmap, _) = decode_image(&bytes).map_err(|error| format!("壁纸 {name} 无效：{error}"))?;
    pack.image = Some(bitmap);
    Ok(())
}

/// A complete theme: identity, wallpaper animation and paired palettes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ThemePack {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_en: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description_en: Option<String>,
    #[serde(default)]
    pub scene: Scene,
    /// Fraction of the scene's particles (0.2–1.5).
    #[serde(default = "default_density")]
    pub density: f32,
    /// Playback speed multiplier (0.2–2.0).
    #[serde(default = "default_speed")]
    pub speed: f32,
    pub light: ThemePalette,
    pub dark: ThemePalette,
    /// File name of a generated or imported wallpaper inside this theme's folder, relative
    /// to `theme.json` (for example `wallpaper.jpg`). When absent the animated scene paints.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wallpaper: Option<String>,
    /// The decoded wallpaper image, loaded at scan or generation time and never serialized.
    #[serde(skip)]
    pub image: Option<Bitmap>,
}

fn default_density() -> f32 {
    0.8
}

fn default_speed() -> f32 {
    1.0
}

impl ThemePack {
    pub fn name(&self, lang: Lang) -> &str {
        match lang {
            Lang::En => self.name_en.as_deref().unwrap_or(&self.name),
            Lang::Zh => &self.name,
        }
    }

    pub fn description(&self, lang: Lang) -> &str {
        match lang {
            Lang::En => self.description_en.as_deref().unwrap_or(&self.description),
            Lang::Zh => &self.description,
        }
    }

    pub fn palette(&self, dark: bool) -> &ThemePalette {
        if dark { &self.dark } else { &self.light }
    }

    /// Validates the colour strings and keeps density/speed in sensible ranges.
    pub fn normalize(&mut self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            self.name = self.id.clone();
        }
        self.id = slugify(&self.id);
        if self.id.is_empty() {
            self.id = "custom-theme".into();
        }
        for (mode, palette) in [("浅色", &self.light), ("深色", &self.dark)] {
            for (key, value) in [
                ("背景", &palette.background),
                ("面板", &palette.surface),
                ("文字", &palette.foreground),
                ("弱底色", &palette.muted),
                ("强调墨色", &palette.accent),
                ("强调填充", &palette.accent_fill),
                ("危险", &palette.danger),
                ("警告", &palette.warning),
                ("成功", &palette.success),
            ] {
                if parse_hex(value).is_none() {
                    return Err(format!("{mode}配色的「{key}」不是有效的 #RRGGBB 颜色"));
                }
            }
        }
        self.density = self.density.clamp(0.2, 1.5);
        self.speed = self.speed.clamp(0.2, 2.0);
        Ok(())
    }
}

/// The built-in Antigravity-style theme presets: each lives as its own folder with a
/// `theme.json` under the repository's `themes/` folder and is embedded at compile time.
pub fn builtins() -> &'static [ThemePack] {
    static PACKS: OnceLock<Vec<ThemePack>> = OnceLock::new();
    PACKS.get_or_init(|| {
        [
            include_str!("../themes/kyoto-rain/theme.json"),
            include_str!("../themes/abyssal-glow/theme.json"),
            include_str!("../themes/greenhouse/theme.json"),
            include_str!("../themes/aurora/theme.json"),
            include_str!("../themes/ember-dusk/theme.json"),
            include_str!("../themes/sakura-drift/theme.json"),
        ]
        .into_iter()
        .map(|text| {
            let mut pack: ThemePack =
                serde_json::from_str(text).expect("bundled theme JSON is valid");
            pack.normalize().expect("bundled theme has valid colours");
            pack
        })
        .collect()
    })
}

/// Where user themes live: a `themes/` folder beside `tock.json`, mirroring the plugin folder.
pub fn themes_dir(data_file: &Path) -> PathBuf {
    data_file
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("themes")
}

/// Saves a theme as `<dir>/<id>/theme.json`, pretty-printed for sharing or editing.
pub fn save_theme(dir: &Path, pack: &ThemePack) -> Result<PathBuf, String> {
    let mut normalized = pack.clone();
    normalized.normalize()?;
    let folder = dir.join(&normalized.id);
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let path = folder.join("theme.json");
    let mut json = serde_json::to_string_pretty(&normalized).map_err(|error| error.to_string())?;
    json.push('\n');
    std::fs::write(&path, json).map_err(|error| error.to_string())?;
    Ok(path)
}

/// Saves a theme together with generated wallpaper bytes as `<dir>/<id>/wallpaper.<ext>` and
/// returns the pack with its wallpaper reference and decoded runtime image filled in.
pub fn save_generated_theme(
    dir: &Path,
    pack: &ThemePack,
    bytes: &[u8],
) -> Result<ThemePack, String> {
    let mut saved = pack.clone();
    saved.normalize()?;
    let (bitmap, extension) = decode_image(bytes)?;
    let folder = dir.join(&saved.id);
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let name = format!("wallpaper.{extension}");
    std::fs::write(folder.join(&name), bytes).map_err(|error| error.to_string())?;
    saved.wallpaper = Some(name);
    saved.image = Some(bitmap);
    save_theme(dir, &saved)?;
    Ok(saved)
}

/// Loads user themes from `<dir>/*.json` or `<dir>/<id>/theme.json`. Invalid files are skipped
/// and reported in the second return value.
pub fn scan_external(dir: &Path) -> (Vec<ThemePack>, Vec<String>) {
    let mut packs: Vec<ThemePack> = Vec::new();
    let mut errors = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return (packs, errors);
    };
    let mut paths = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let theme = path.join("theme.json");
            if theme.is_file() {
                paths.push(theme);
            }
        } else if path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
        {
            paths.push(path);
        }
    }
    paths.sort();
    for path in paths {
        let label = path
            .strip_prefix(dir)
            .unwrap_or(&path)
            .display()
            .to_string();
        let result = std::fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|text| parse_theme(&text, &[], false));
        match result {
            Ok(mut pack) => {
                let base = path.parent().unwrap_or(dir);
                if let Err(error) = load_pack_image(&mut pack, base) {
                    errors.push(format!("{label}: {error}"));
                    pack.wallpaper = None;
                }
                if let Some(existing) = packs.iter_mut().find(|theme| theme.id == pack.id) {
                    *existing = pack;
                } else {
                    packs.push(pack);
                }
            }
            Err(error) => errors.push(format!("{label}: {error}")),
        }
    }
    (packs, errors)
}

pub fn find<'a>(id: &str, custom: &'a [ThemePack]) -> Option<&'a ThemePack> {
    if let Some(pack) = builtins().iter().find(|pack| pack.id == id) {
        return Some(pack);
    }
    custom.iter().find(|pack| pack.id == id)
}

pub fn slugify(value: &str) -> String {
    let slug: String = value
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let slug = slug.trim_matches('-').to_string();
    if slug.len() > 40 {
        slug[..40].trim_end_matches('-').to_string()
    } else {
        slug
    }
}

/// Picks a unique id for a new custom theme (never reusing a built-in id).
pub fn unique_id(preferred: &str, existing: &[ThemePack]) -> String {
    let base = {
        let slug = slugify(preferred);
        if slug.is_empty() {
            "custom-theme".to_string()
        } else if builtins().iter().any(|pack| pack.id == slug) {
            format!("my-{slug}")
        } else {
            slug
        }
    };
    let taken = |id: &str| {
        builtins().iter().any(|pack| pack.id == id) || existing.iter().any(|pack| pack.id == id)
    };
    if !taken(&base) {
        return base;
    }
    for index in 2..1000 {
        let candidate = format!("{base}-{index}");
        if !taken(&candidate) {
            return candidate;
        }
    }
    format!("{base}-{}", existing.len() + 2)
}

/// Extracts a JSON object from an AI reply (possibly fenced or with surrounding prose).
pub fn extract_json(text: &str) -> Option<&str> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    (end > start).then_some(&text[start..=end])
}

/// Parses a theme from AI text or an imported JSON file, normalises it and makes sure its id
/// does not collide with a built-in theme.
pub fn parse_theme(
    text: &str,
    existing: &[ThemePack],
    force_unique: bool,
) -> Result<ThemePack, String> {
    let json = extract_json(text).ok_or_else(|| "找不到主题 JSON".to_string())?;
    let mut pack: ThemePack =
        serde_json::from_str(json).map_err(|error| format!("主题 JSON 无效：{error}"))?;
    pack.normalize()?;
    let collides_builtin = builtins().iter().any(|builtin| builtin.id == pack.id);
    let collides_custom = existing.iter().any(|theme| theme.id == pack.id);
    if force_unique || collides_builtin {
        pack.id = unique_id(&pack.id, existing);
    } else if collides_custom {
        // Importing a theme with the same custom id replaces it.
    }
    if pack.id.trim().is_empty() {
        pack.id = unique_id("custom-theme", existing);
    }
    Ok(pack)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtins_are_unique_and_valid() {
        let packs = builtins();
        assert!(packs.len() >= 5);
        let mut ids: Vec<&str> = packs.iter().map(|pack| pack.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), packs.len());
        for pack in packs {
            let mut copy = pack.clone();
            copy.normalize().unwrap();
            assert_ne!(pack.scene, Scene::None, "{}", pack.id);
            for palette in [&pack.light, &pack.dark] {
                for color in [
                    &palette.background,
                    &palette.surface,
                    &palette.foreground,
                    &palette.muted,
                    &palette.accent,
                    &palette.accent_fill,
                    &palette.danger,
                    &palette.warning,
                    &palette.success,
                ] {
                    assert!(parse_hex(color).is_some(), "{} {color}", pack.id);
                }
            }
        }
    }

    #[test]
    fn parses_fenced_ai_json_and_assigns_unique_ids() {
        let text = r##"Here is your theme:
```json
{
  "id": "kyoto-rain",
  "name": "雨夜",
  "description": "test",
  "scene": "rain_lantern",
  "density": 3.0,
  "speed": 0.0,
  "light": {"background":"#F7EFE6","surface":"#FFFBF5","foreground":"#2B2430","muted":"#EFE3D6","accent":"#8F431B","accent_fill":"#A34B1F","danger":"#B73E4A","warning":"#8A6114","success":"#2F7D5B"},
  "dark": {"background":"#0C1420","surface":"#121C2C","foreground":"#F4EEE4","muted":"#1B2638","accent":"#F0B45F","accent_fill":"#9A5423","danger":"#F08A94","warning":"#E5C07B","success":"#7DCB9C"}
}
```"##;
        let pack = parse_theme(text, &[], true).unwrap();
        assert_ne!(pack.id, "kyoto-rain");
        assert!(pack.id.starts_with("my-kyoto-rain"));
        assert_eq!(pack.density, 1.5);
        assert_eq!(pack.speed, 0.2);
        assert!(parse_theme("not json", &[], true).is_err());
    }

    #[test]
    fn saving_and_scanning_user_themes_round_trips() {
        let dir = std::env::temp_dir().join(format!("tock-themes-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut pack = builtins()[1].clone();
        pack.id = "my-fox-night".into();
        pack.name = "小狐夜行".into();
        let path = save_theme(&dir, &pack).unwrap();
        assert!(path.ends_with("my-fox-night/theme.json"));
        // A loose JSON file and one broken file are also picked up.
        let loose = pack.clone();
        std::fs::write(
            dir.join("loose.json"),
            serde_json::to_string(&loose).unwrap(),
        )
        .unwrap();
        std::fs::write(dir.join("broken.json"), "{not json").unwrap();
        let (packs, errors) = scan_external(&dir);
        assert!(
            packs
                .iter()
                .any(|theme| theme.id == "my-fox-night" && theme.name == "小狐夜行")
        );
        assert!(!errors.is_empty());
        assert!(error_mentions(&errors, "broken.json"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn error_mentions(errors: &[String], name: &str) -> bool {
        errors.iter().any(|error| error.contains(name))
    }

    #[test]
    fn rejects_invalid_colours() {
        let mut pack = builtins()[0].clone();
        pack.light.accent = "orange".into();
        assert!(pack.normalize().is_err());
    }

    #[test]
    fn saves_generated_wallpaper_and_loads_it_with_the_theme() {
        let dir = std::env::temp_dir().join(format!("tock-themes-wp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut pack = builtins()[0].clone();
        pack.id = "ashenvale-test".into();
        let png = include_bytes!("../assets/icon-256.png");
        let saved = save_generated_theme(&dir, &pack, png).unwrap();
        assert_eq!(saved.wallpaper.as_deref(), Some("wallpaper.png"));
        assert!(saved.image.is_some());
        let file = dir.join("ashenvale-test/wallpaper.png");
        assert!(file.is_file());
        let (packs, errors) = scan_external(&dir);
        assert!(errors.is_empty(), "{errors:?}");
        let loaded = packs
            .iter()
            .find(|theme| theme.id == "ashenvale-test")
            .unwrap();
        assert_eq!(loaded.wallpaper.as_deref(), Some("wallpaper.png"));
        assert!(loaded.image.is_some());

        // A wallpaper path escaping its folder is rejected instead of read.
        std::fs::write(
            dir.join("ashenvale-test/theme.json"),
            std::fs::read_to_string(dir.join("ashenvale-test/theme.json"))
                .unwrap()
                .replace("wallpaper.png", "../outside.png"),
        )
        .unwrap();
        let (packs, errors) = scan_external(&dir);
        assert!(
            errors.iter().any(|error| error.contains("壁纸文件名")),
            "{errors:?}"
        );
        assert!(
            packs
                .iter()
                .find(|theme| theme.id == "ashenvale-test")
                .is_some_and(|theme| theme.image.is_none())
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
