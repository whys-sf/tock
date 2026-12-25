//! Spritesheet pets: the curated set bundled with Tock (from the public ChatGPT Pet library at
//! chatgptpet.com, creator-original entries) and pets installed from a user's ZIP package.
//!
//! Sheets use the Codex pet format: 8 columns, 9 rows (version 1) or 11 rows (version 2) of
//! 192×208 cells; row 0..8 are idle, running right, running left, waving, jumping, failed,
//! waiting, working and reviewing.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use cpui::Bitmap;
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use crate::settings::Lang;

/// How long one spritesheet frame stays on screen for each action. Idle is deliberately slow
/// (about 0.42 s per frame) so the pet feels calm on the desktop instead of twitchy.
pub fn frame_ms(anim: SpriteAnim) -> u64 {
    match anim {
        SpriteAnim::Idle => 420,
        SpriteAnim::RunRight | SpriteAnim::RunLeft => 150,
        SpriteAnim::Wave => 300,
        SpriteAnim::Jump => 230,
        SpriteAnim::Waiting => 380,
        SpriteAnim::Failed | SpriteAnim::Running | SpriteAnim::Review => 260,
    }
}

/// A pet installed from a user ZIP into Tock's `pets/` folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledPet {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub summary: String,
    /// 1 for 9-row sheets, 2 for 11-row sheets.
    #[serde(default = "default_version")]
    pub version: u8,
    /// File name inside `pets/` (`.webp` or `.png`).
    #[serde(default)]
    pub file: String,
}

fn default_version() -> u8 {
    1
}

impl InstalledPet {
    pub fn file_name(&self) -> String {
        if self.file.is_empty() {
            format!("{}.webp", self.id)
        } else {
            self.file.clone()
        }
    }
}

/// One curated pet bundled into the app from chatgptpet.com.
pub struct BundledPet {
    pub id: &'static str,
    pub name_zh: &'static str,
    pub name_en: &'static str,
    pub summary_zh: &'static str,
    pub summary_en: &'static str,
    pub version: u8,
    pub bytes: &'static [u8],
}

impl BundledPet {
    pub fn name(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Zh => self.name_zh,
            Lang::En => self.name_en,
        }
    }

    pub fn summary(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Zh => self.summary_zh,
            Lang::En => self.summary_en,
        }
    }
}

/// The hand-picked pets bundled with the app (all creator-original from chatgptpet.com).
pub const CURATED_PETS: [BundledPet; 10] = [
    BundledPet {
        id: "clay-fox",
        name_zh: "黏土狐",
        name_en: "Clay Fox",
        summary_zh: "戴蓝绿色围巾的橘色小狐狸，动作灵动。",
        summary_en: "A lively orange fox wearing a teal scarf.",
        version: 2,
        bytes: include_bytes!("../assets/pets/clay-fox.webp"),
    },
    BundledPet {
        id: "puppy",
        name_zh: "小狗",
        name_en: "Puppy",
        summary_zh: "奶油色的小狗，爱笑又黏人。",
        summary_en: "A cream-colored puppy with a big smile.",
        version: 2,
        bytes: include_bytes!("../assets/pets/puppy.webp"),
    },
    BundledPet {
        id: "siamese",
        name_zh: "厘普",
        name_en: "Lipi",
        summary_zh: "暹罗猫厘普，空闲时会眨眼，鼠标靠近时会晃动身体。",
        summary_en: "Lipi the Siamese cat blinks when idle and wiggles when you hover.",
        version: 2,
        bytes: include_bytes!("../assets/pets/siamese.webp"),
    },
    BundledPet {
        id: "panda",
        name_zh: "一一的熊猫",
        name_en: "Yiyi's Panda",
        summary_zh: "抱着竹子的小熊猫，软萌圆滚滚。",
        summary_en: "A round little panda holding bamboo.",
        version: 2,
        bytes: include_bytes!("../assets/pets/panda.webp"),
    },
    BundledPet {
        id: "snow-bird",
        name_zh: "小鸟",
        name_en: "Snow Bird",
        summary_zh: "白色小鸟，会眨眼和扑腾翅膀。",
        summary_en: "A white little bird that blinks and flaps.",
        version: 2,
        bytes: include_bytes!("../assets/pets/snow-bird.webp"),
    },
    BundledPet {
        id: "fluff",
        name_zh: "绒绒",
        name_en: "Fluff",
        summary_zh: "浅蓝色毛球，长着丝带般的长耳。",
        summary_en: "A sky-blue puff with ribbon-long ears.",
        version: 2,
        bytes: include_bytes!("../assets/pets/fluff.webp"),
    },
    BundledPet {
        id: "web-sprite",
        name_zh: "织网跃影",
        name_en: "Web Sprite",
        summary_zh: "原创织网小精灵，会发光、摆荡和织网。",
        summary_en: "A glowing little weaver sprite.",
        version: 2,
        bytes: include_bytes!("../assets/pets/web-sprite.webp"),
    },
    BundledPet {
        id: "cow",
        name_zh: "草地牛",
        name_en: "Meadow Cow",
        summary_zh: "浓眉大眼的黑白小牛，表情倔强又好笑。",
        summary_en: "A black-and-white cow with bold brows and a deadpan look.",
        version: 2,
        bytes: include_bytes!("../assets/pets/cow.webp"),
    },
    BundledPet {
        id: "light-core",
        name_zh: "光核小守护",
        name_en: "Light Core",
        summary_zh: "原创光核守护者，胸口光核会呼吸、蓄能并发出暖金脉冲。",
        summary_en: "An original guardian whose chest core breathes and pulses gold.",
        version: 2,
        bytes: include_bytes!("../assets/pets/light-core.webp"),
    },
    BundledPet {
        id: "atom-lizard",
        name_zh: "小原子",
        name_en: "Atom Lizard",
        summary_zh: "原创原子巨蜥幼崽，背鳍会逐节蓄能并甩尾招呼。",
        summary_en: "An original atomic lizard whose dorsal fins charge up one by one.",
        version: 2,
        bytes: include_bytes!("../assets/pets/atom-lizard.webp"),
    },
];

pub fn bundled(id: &str) -> Option<&'static BundledPet> {
    CURATED_PETS.iter().find(|pet| pet.id == id)
}

/// A decoded spritesheet, kept in memory only for the pet currently on screen.
pub struct Sheet {
    width: u32,
    cell_w: u32,
    cell_h: u32,
    rows: u32,
    rgba: Vec<u8>,
}

impl Sheet {
    /// Decodes a WebP or PNG spritesheet in the Codex pet layout and returns the sheet with
    /// its detected version (1 for 9 rows, 2 for 11 rows).
    pub fn decode(bytes: &[u8]) -> Result<(Sheet, u8), String> {
        let bitmap = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
            Bitmap::from_png(bytes)
        } else {
            Bitmap::from_webp(bytes)
        }
        .map_err(|error| error.to_string())?;
        let (width, height) = bitmap.size();
        if width < 8 || height == 0 || !width.is_multiple_of(8) {
            return Err("图集尺寸应为 8 列".into());
        }
        let cell_w = width / 8;
        let cell_h = ((cell_w as f32) * 13.0 / 12.0).round() as u32;
        if cell_h == 0 || !cell_h.is_multiple_of(2) {
            return Err("图集格子尺寸不正确".into());
        }
        let (rows, version) = if height == cell_h * 9 {
            (9, 1)
        } else if height == cell_h * 11 {
            (11, 2)
        } else {
            return Err("图集应为 8×9 或 8×11 格".into());
        };
        Ok((
            Sheet {
                width,
                cell_w,
                cell_h,
                rows,
                rgba: bitmap.rgba().to_vec(),
            },
            version,
        ))
    }

    /// Builds a sheet directly from RGBA pixels (for tests and small fixtures).
    #[cfg(test)]
    fn from_rgba(width: u32, rows: u32, rgba: Vec<u8>) -> Sheet {
        let cell_w = width / 8;
        let cell_h = (cell_w * 13) / 12;
        Sheet {
            width,
            cell_w,
            cell_h,
            rows,
            rgba,
        }
    }

    pub fn size(&self) -> (u32, u32) {
        (self.width, self.cell_h * self.rows)
    }

    pub fn version(&self) -> u8 {
        if self.rows >= 11 { 2 } else { 1 }
    }

    /// Extracts the frame at `col` (0–7) and `row` as a bitmap.
    pub fn frame(&self, row: usize, col: usize) -> Option<Bitmap> {
        if row >= self.rows as usize || col >= 8 {
            return None;
        }
        let (cw, ch) = (self.cell_w as usize, self.cell_h as usize);
        let mut pixels = Vec::with_capacity(cw * ch * 4);
        for line in 0..ch {
            let y = row * ch + line;
            let start = (y * self.width as usize + col * cw) * 4;
            pixels.extend_from_slice(&self.rgba[start..start + cw * 4]);
        }
        Bitmap::from_rgba(self.cell_w, self.cell_h, pixels)
    }
}

/// Which row of the spritesheet a sprite pet plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpriteAnim {
    Idle,
    RunRight,
    RunLeft,
    Wave,
    Jump,
    Failed,
    Waiting,
    Running,
    Review,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameStrip {
    pub row: usize,
    pub frames: usize,
}

/// The spritesheet row and frame count for an action; version 2 pets have 7 idle frames.
pub fn animation(version: u8, anim: SpriteAnim) -> FrameStrip {
    let idle_frames = if version >= 2 { 7 } else { 6 };
    let (row, frames) = match anim {
        SpriteAnim::Idle => (0, idle_frames),
        SpriteAnim::RunRight => (1, 8),
        SpriteAnim::RunLeft => (2, 8),
        SpriteAnim::Wave => (3, 4),
        SpriteAnim::Jump => (4, 5),
        SpriteAnim::Failed => (5, 8),
        SpriteAnim::Waiting => (6, 6),
        SpriteAnim::Running => (7, 6),
        SpriteAnim::Review => (8, 6),
    };
    FrameStrip { row, frames }
}

/// A pet read from a user ZIP, ready to be saved into `pets/` and listed in `tock.json`.
pub struct ImportedPet {
    pub pet: InstalledPet,
    pub bytes: Vec<u8>,
}

const MAX_SHEET_BYTES: u64 = 32 * 1024 * 1024;
const MAX_JSON_BYTES: u64 = 64 * 1024;

/// Reads a Codex/ChatGPT Pet ZIP: `pet.json` (optional) plus `spritesheet.webp` or
/// `spritesheet.png`, either at the root or inside a folder. Validates the sheet layout and
/// returns the metadata and image bytes to install.
pub fn import_zip(path: &Path) -> Result<ImportedPet, String> {
    let file = File::open(path).map_err(|error| format!("无法打开 ZIP：{error}"))?;
    let mut archive = ZipArchive::new(file).map_err(|error| format!("不是有效的 ZIP：{error}"))?;
    let mut names = Vec::with_capacity(archive.len());
    for index in 0..archive.len() {
        let name = archive
            .by_index(index)
            .map_err(|error| error.to_string())?
            .name()
            .replace('\\', "/");
        names.push(name);
    }
    let depth = |name: &str| -> usize {
        let parent = name.rsplit_once('/').map_or("", |(dir, _)| dir);
        parent.matches('/').count() + usize::from(!parent.is_empty())
    };
    let mut sheet: Option<(usize, usize)> = None;
    let mut pet_json: Option<(usize, usize)> = None;
    for (index, name) in names.iter().enumerate() {
        if name.ends_with('/') {
            continue;
        }
        let lower = name.to_ascii_lowercase();
        let base = lower.rsplit('/').next().unwrap_or("");
        let depth = depth(name);
        if base == "spritesheet.webp" || base == "spritesheet.png" {
            if sheet.is_none_or(|(_, best)| depth < best) {
                sheet = Some((index, depth));
            }
        } else if base == "pet.json" && pet_json.is_none_or(|(_, best)| depth < best) {
            pet_json = Some((index, depth));
        }
    }
    let (sheet_index, _) =
        sheet.ok_or_else(|| "ZIP 中没有 spritesheet.webp 或 spritesheet.png".to_string())?;
    // Prefer pet.json in the same folder as the sheet, otherwise the shallowest one.
    let sheet_parent = names[sheet_index]
        .rsplit_once('/')
        .map_or("", |(dir, _)| dir);
    let json_index = names
        .iter()
        .enumerate()
        .find_map(|(index, name)| {
            let lower = name.to_ascii_lowercase();
            let base = lower.rsplit('/').next().unwrap_or("");
            let parent = name.rsplit_once('/').map_or("", |(dir, _)| dir);
            (base == "pet.json" && parent == sheet_parent).then_some(index)
        })
        .or_else(|| pet_json.map(|(index, _)| index));
    let sheet_bytes = read_entry(&mut archive, sheet_index, MAX_SHEET_BYTES)?;
    let json_bytes = match json_index {
        Some(index) if index < archive.len() => {
            Some(read_entry(&mut archive, index, MAX_JSON_BYTES)?)
        }
        _ => None,
    };
    let (_, version) = Sheet::decode(&sheet_bytes)?;
    let json: serde_json::Value = json_bytes
        .as_deref()
        .and_then(|bytes| serde_json::from_slice(bytes).ok())
        .unwrap_or(serde_json::Value::Null);
    let text = |keys: &[&str]| -> Option<String> {
        keys.iter().find_map(|key| {
            json.get(*key)
                .and_then(|value| value.as_str())
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        })
    };
    let png = sheet_bytes.starts_with(&[0x89, b'P', b'N', b'G']);
    let extension = if png { "png" } else { "webp" };
    let id = text(&["id", "slug"])
        .map(|value| clean_id(&value))
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| fallback_id(path));
    let name = text(&["nameZh", "name", "nameEn", "title"]).unwrap_or_else(|| {
        let stem = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .map(str::trim)
            .filter(|stem| !stem.is_empty());
        match stem {
            Some(stem) => stem.to_string(),
            None => "我的宠物".to_string(),
        }
    });
    let summary = text(&["summaryZh", "summary", "description", "summaryEn"]).unwrap_or_default();
    let file = format!("{id}.{extension}");
    Ok(ImportedPet {
        pet: InstalledPet {
            id,
            name,
            summary,
            version,
            file,
        },
        bytes: sheet_bytes,
    })
}

fn read_entry(archive: &mut ZipArchive<File>, index: usize, limit: u64) -> Result<Vec<u8>, String> {
    let mut entry = archive.by_index(index).map_err(|error| error.to_string())?;
    if entry.size() > limit {
        return Err("宠物文件过大".into());
    }
    let mut bytes = Vec::new();
    entry
        .by_ref()
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() as u64 > limit {
        return Err("宠物文件过大".into());
    }
    Ok(bytes)
}

fn clean_id(value: &str) -> String {
    value
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

/// A stable fallback id from the file name when no usable id is inside the package.
/// Non-ASCII file names get a short hash instead of collapsing into one shared id.
pub fn fallback_id(path: &Path) -> String {
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("custom-pet");
    let clean = clean_id(stem);
    if !clean.is_empty() {
        return clean;
    }
    let mut hash = 2_166_136_261_u32;
    for byte in stem.as_bytes() {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(16_777_619);
    }
    format!("custom-{hash:08x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_timing_is_calm_with_slower_idle() {
        assert!(frame_ms(SpriteAnim::Idle) >= 400);
        assert!(frame_ms(SpriteAnim::Idle) > frame_ms(SpriteAnim::RunRight));
        assert!(frame_ms(SpriteAnim::Wave) >= 250);
    }

    #[test]
    fn animation_rows_follow_the_codex_pet_layout() {
        assert_eq!(
            animation(1, SpriteAnim::Idle),
            FrameStrip { row: 0, frames: 6 }
        );
        assert_eq!(
            animation(2, SpriteAnim::Idle),
            FrameStrip { row: 0, frames: 7 }
        );
        assert_eq!(
            animation(2, SpriteAnim::RunLeft),
            FrameStrip { row: 2, frames: 8 }
        );
        assert_eq!(
            animation(2, SpriteAnim::Wave),
            FrameStrip { row: 3, frames: 4 }
        );
        assert_eq!(
            animation(2, SpriteAnim::Jump),
            FrameStrip { row: 4, frames: 5 }
        );
        assert_eq!(
            animation(2, SpriteAnim::Waiting),
            FrameStrip { row: 6, frames: 6 }
        );
        assert_eq!(
            animation(2, SpriteAnim::Review),
            FrameStrip { row: 8, frames: 6 }
        );
    }

    #[test]
    fn a_sheet_crops_the_requested_cell() {
        // 8 columns × 9 rows of 2×2 cells (the test helper scales the cell height).
        let (width, rows) = (16u32, 9u32);
        let cell_h = (2 * 13) / 12;
        let height = rows * cell_h;
        let mut rgba = vec![0u8; (width * height * 4) as usize];
        for y in 0..height {
            for x in 0..width {
                let i = ((y * width + x) * 4) as usize;
                rgba[i] = x as u8;
                rgba[i + 1] = y as u8;
                rgba[i + 2] = 1;
                rgba[i + 3] = 255;
            }
        }
        let sheet = Sheet::from_rgba(width, rows, rgba);
        assert_eq!(sheet.size(), (16, 18));
        assert_eq!(sheet.version(), 1);
        let frame = sheet.frame(4, 3).unwrap();
        assert_eq!(frame.size(), (2, 2));
        let y0 = 4 * cell_h;
        assert_eq!(&frame.rgba()[0..4], &[6, y0 as u8, 1, 255]);
        assert_eq!(&frame.rgba()[12..16], &[7, (y0 + cell_h - 1) as u8, 1, 255]);
        assert!(sheet.frame(9, 0).is_none());
        assert!(sheet.frame(0, 8).is_none());
    }

    #[test]
    fn curated_pets_are_distinct_and_decode() {
        let mut ids: Vec<&str> = CURATED_PETS.iter().map(|pet| pet.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), CURATED_PETS.len());
        for pet in &CURATED_PETS {
            assert!(bundled(pet.id).is_some());
            let (sheet, version) = Sheet::decode(pet.bytes).unwrap();
            assert_eq!(version, pet.version, "{}", pet.id);
            assert_eq!(sheet.version(), pet.version);
            assert!(sheet.frame(0, 0).is_some());
        }
    }

    #[test]
    fn importing_a_zip_reads_pet_json_and_the_sheet() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("tock-zip-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("my-fox.zip");
        let pet = &CURATED_PETS[0];
        {
            let file = File::create(&path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            zip.start_file("my-fox/pet.json", options).unwrap();
            // Include the id from pet.json to verify both files are read from the folder.
            let json = format!(
                r#"{{"id":"my-fox","nameZh":"我的小狐","summaryZh":"一只测试狐狸","spriteVersionNumber":{}}}"#,
                pet.version
            );
            zip.write_all(json.as_bytes()).unwrap();
            zip.start_file("my-fox/spritesheet.webp", options).unwrap();
            zip.write_all(pet.bytes).unwrap();
            zip.finish().unwrap();
        }
        let imported = import_zip(&path).unwrap();
        assert_eq!(imported.pet.id, "my-fox");
        assert_eq!(imported.pet.name, "我的小狐");
        assert_eq!(imported.pet.summary, "一只测试狐狸");
        assert_eq!(imported.pet.version, 2);
        assert_eq!(imported.pet.file, "my-fox.webp");
        assert_eq!(imported.bytes, pet.bytes);

        // A ZIP without pet.json still imports its sheet.
        let bare = dir.join("裸宠物.zip");
        {
            let file = File::create(&bare).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            zip.start_file("spritesheet.webp", options).unwrap();
            zip.write_all(pet.bytes).unwrap();
            zip.finish().unwrap();
        }
        let imported = import_zip(&bare).unwrap();
        assert_eq!(imported.pet.name, "裸宠物");
        assert!(imported.pet.id.starts_with("custom-"));
        assert_eq!(imported.pet.version, 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_zip_without_a_sheet_is_rejected() {
        let dir = std::env::temp_dir().join(format!("tock-zip-bad-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bad.zip");
        {
            let file = File::create(&path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default();
            std::io::Write::write_all(&mut zip, b"").unwrap();
            zip.start_file("readme.txt", options).unwrap();
            std::io::Write::write_all(&mut zip, b"hello").unwrap();
            zip.finish().unwrap();
        }
        assert!(import_zip(&path).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
