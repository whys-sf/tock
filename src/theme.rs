//! Winc's built-in themes, ported from DEEIX-AI/Winc
//! (`crates/winc-app/src/theme/{winc,palettes,veil}.rs`).
//!
//! Each theme is described by a few base tokens; every other colour (group fill, borders,
//! hover, selection, scrollbar, ...) is derived by the same rules Winc uses, so the same theme
//! gives Tock the same paper colours as Winc. Theme ids and display names match Winc's config.

use cpui::{Color, Theme};

use crate::settings::{Accent, UiSkin};

const WHITE: Color = Color::hex(0xFFFFFF);
const BLACK: Color = Color::hex(0x000000);
const INK: Color = Color::hex(0x16130F);

fn mix(fg: Color, bg: Color, t: f32) -> Color {
    Color {
        r: bg.r + (fg.r - bg.r) * t,
        g: bg.g + (fg.g - bg.g) * t,
        b: bg.b + (fg.b - bg.b) * t,
        a: 1.0,
    }
}

/// The base colours of a Winc theme (the syntax and terminal tables are only needed for the
/// thumbnail preview here).
#[derive(Clone, Copy)]
struct Tokens {
    dark: bool,
    frame: Color,
    card: Color,
    popup: Color,
    text: Color,
    text_muted: Color,
    text_dim: Color,
    accent: Color,
    accent_fill: Color,
    selection: Color,
    error: Color,
    warning: Color,
    git: [Color; 4],
    syntax: [Color; 10],
}

const WINC_NIGHT_TOKENS: Tokens = Tokens {
    dark: true,
    frame: Color::hex(0x15171C),
    card: Color::hex(0x1B1E24),
    popup: Color::hex(0x23272E),
    text: Color::hex(0xD4D8DF),
    text_muted: Color::hex(0x959CA8),
    text_dim: Color::hex(0x656C78),
    accent: Color::hex(0x78AEF2),
    accent_fill: Color::hex(0x3D6FC4),
    selection: Color::hex(0x2C4468),
    error: Color::hex(0xF07F7F),
    warning: Color::hex(0xE2BA6A),
    git: [
        Color::hex(0x72A7EC),
        Color::hex(0x5FBFA0),
        Color::hex(0xEB7F6C),
        Color::hex(0xD898E0),
    ],
    syntax: [
        Color::hex(0xD4D8DF),
        Color::hex(0xD7915C),
        Color::hex(0x6DDAD6),
        Color::hex(0x75B18B),
        Color::hex(0xC28EC4),
        Color::hex(0x7F8796),
        Color::hex(0x6FB7F0),
        Color::hex(0xE4CF7A),
        Color::hex(0xF9AEB9),
        Color::hex(0x78AEF2),
    ],
};

const WINC_SLATE_TOKENS: Tokens = Tokens {
    dark: true,
    frame: Color::hex(0x1E2127),
    card: Color::hex(0x252930),
    popup: Color::hex(0x2C3038),
    text: Color::hex(0xCED3DB),
    text_muted: Color::hex(0x99A0AC),
    text_dim: Color::hex(0x6C7380),
    accent: Color::hex(0x7DB2F2),
    accent_fill: Color::hex(0x4472C2),
    selection: Color::hex(0x35496B),
    error: Color::hex(0xF08585),
    warning: Color::hex(0xE2BD70),
    git: [
        Color::hex(0x78ABEC),
        Color::hex(0x66C2A5),
        Color::hex(0xEC8573),
        Color::hex(0xDA9DE2),
    ],
    syntax: [
        Color::hex(0xCED3DB),
        Color::hex(0xDB9763),
        Color::hex(0x72DCD8),
        Color::hex(0x7DB892),
        Color::hex(0xC895CA),
        Color::hex(0x8A92A0),
        Color::hex(0x76BCF2),
        Color::hex(0xE6D282),
        Color::hex(0xF9B3BE),
        Color::hex(0x9ECBFF),
    ],
};

const WINC_DAY_TOKENS: Tokens = Tokens {
    dark: false,
    frame: Color::hex(0xE9EBEF),
    card: Color::hex(0xFBFBFC),
    popup: Color::hex(0xFFFFFF),
    text: Color::hex(0x24272E),
    text_muted: Color::hex(0x5C6370),
    text_dim: Color::hex(0x9AA0AB),
    accent: Color::hex(0x2B66D2),
    accent_fill: Color::hex(0x2B66D2),
    selection: Color::hex(0xC9DCFA),
    error: Color::hex(0xC2373A),
    warning: Color::hex(0x9A6200),
    git: [
        Color::hex(0x2B66D2),
        Color::hex(0x16805F),
        Color::hex(0xC4432F),
        Color::hex(0xA43F98),
    ],
    syntax: [
        Color::hex(0x24272E),
        Color::hex(0xA43E3A),
        Color::hex(0x156686),
        Color::hex(0x1D691A),
        Color::hex(0x58309D),
        Color::hex(0x6B717D),
        Color::hex(0x0A59CA),
        Color::hex(0x574504),
        Color::hex(0x7E2166),
        Color::hex(0x0A59CA),
    ],
};

const WINC_PAPER_TOKENS: Tokens = Tokens {
    dark: false,
    frame: Color::hex(0xEAE6DE),
    card: Color::hex(0xF7F4EE),
    popup: Color::hex(0xFCFAF6),
    text: Color::hex(0x2A2824),
    text_muted: Color::hex(0x5F5A52),
    text_dim: Color::hex(0x9C968C),
    accent: Color::hex(0x2A62C8),
    accent_fill: Color::hex(0x2A62C8),
    selection: Color::hex(0xD6E0EE),
    error: Color::hex(0xBB3434),
    warning: Color::hex(0x935C00),
    git: [
        Color::hex(0x2A62C8),
        Color::hex(0x157A5A),
        Color::hex(0xBC402C),
        Color::hex(0x9D3B92),
    ],
    syntax: [
        Color::hex(0x2A2824),
        Color::hex(0x9C3934),
        Color::hex(0x12607E),
        Color::hex(0x1B6318),
        Color::hex(0x542D96),
        Color::hex(0x6A665E),
        Color::hex(0x0954C0),
        Color::hex(0x524000),
        Color::hex(0x781E5F),
        Color::hex(0x0954C0),
    ],
};

const DARK_TOKENS: Tokens = Tokens {
    dark: true,
    frame: Color::hex(0x101114),
    card: Color::hex(0x181A1E),
    popup: Color::hex(0x212328),
    text: Color::hex(0xDFE1E5),
    text_muted: Color::hex(0x8C9098),
    text_dim: Color::hex(0x5F636B),
    accent: Color::hex(0x548AF7),
    accent_fill: Color::hex(0x3574F0),
    selection: Color::hex(0x214283),
    error: Color::hex(0xF75464),
    warning: Color::hex(0xF2C55C),
    git: [
        Color::hex(0x6C9FE8),
        Color::hex(0x73BD79),
        Color::hex(0x868A91),
        Color::hex(0xE06C75),
    ],
    syntax: [
        Color::hex(0xBCBEC4),
        Color::hex(0xCF8E6D),
        Color::hex(0xC77DBB),
        Color::hex(0x6AAB73),
        Color::hex(0x2AACB8),
        Color::hex(0x7A7E85),
        Color::hex(0x56A8F5),
        Color::hex(0xB3AE60),
        Color::hex(0xC77DBB),
        Color::hex(0x548AF7),
    ],
};

const LIGHT_TOKENS: Tokens = Tokens {
    dark: false,
    frame: Color::hex(0xEBECF0),
    card: Color::hex(0xFFFFFF),
    popup: Color::hex(0xFFFFFF),
    text: Color::hex(0x1E1F22),
    text_muted: Color::hex(0x6C707E),
    text_dim: Color::hex(0xA8ADBD),
    accent: Color::hex(0x3574F0),
    accent_fill: Color::hex(0x3574F0),
    selection: Color::hex(0xA6D2FF),
    error: Color::hex(0xE55765),
    warning: Color::hex(0xC27D04),
    git: [
        Color::hex(0x3A6FD8),
        Color::hex(0x3E8F48),
        Color::hex(0x8C8F99),
        Color::hex(0xD5441B),
    ],
    syntax: [
        Color::hex(0x080808),
        Color::hex(0x0033B3),
        Color::hex(0x871094),
        Color::hex(0x057414),
        Color::hex(0x1750EB),
        Color::hex(0x767676),
        Color::hex(0x00627A),
        Color::hex(0x736207),
        Color::hex(0x871094),
        Color::hex(0x0033B3),
    ],
};

const EMBER_TOKENS: Tokens = Tokens {
    dark: true,
    frame: Color::hex(0x313335),
    card: Color::hex(0x2B2B2B),
    popup: Color::hex(0x3C3F41),
    text: Color::hex(0xBBBBBB),
    text_muted: Color::hex(0x8C8C8C),
    text_dim: Color::hex(0x666666),
    accent: Color::hex(0x589DF6),
    accent_fill: Color::hex(0x365880),
    selection: Color::hex(0x214283),
    error: Color::hex(0xFF6B68),
    warning: Color::hex(0xBBB529),
    git: [
        Color::hex(0x6897BB),
        Color::hex(0x629755),
        Color::hex(0x6C6C6C),
        Color::hex(0xD5756C),
    ],
    syntax: [
        Color::hex(0xA9B7C6),
        Color::hex(0xCC7832),
        Color::hex(0x9876AA),
        Color::hex(0x6A8759),
        Color::hex(0x6897BB),
        Color::hex(0x808080),
        Color::hex(0xFFC66D),
        Color::hex(0xBBB529),
        Color::hex(0x9876AA),
        Color::hex(0x589DF6),
    ],
};

const MIDNIGHT_TOKENS: Tokens = Tokens {
    dark: true,
    frame: Color::hex(0x181A1C),
    card: Color::hex(0x121514),
    popup: Color::hex(0x1E2022),
    text: Color::hex(0xC0C2C1),
    text_muted: Color::hex(0x8C8E90),
    text_dim: Color::hex(0x5E6163),
    accent: Color::hex(0x3FA2CC),
    accent_fill: Color::hex(0x2A7BA3),
    selection: Color::hex(0x264F78),
    error: Color::hex(0xF48771),
    warning: Color::hex(0xCCA700),
    git: [
        Color::hex(0x4F9FD6),
        Color::hex(0x73C991),
        Color::hex(0xE5534B),
        Color::hex(0xE4676B),
    ],
    syntax: [
        Color::hex(0xCCCCCC),
        Color::hex(0x569CD6),
        Color::hex(0x4EC9B0),
        Color::hex(0xCE9178),
        Color::hex(0xB5CEA8),
        Color::hex(0x6A9955),
        Color::hex(0xDCDCAA),
        Color::hex(0xC586C0),
        Color::hex(0x9CDCFE),
        Color::hex(0x3FA2CC),
    ],
};

const PAPER_TOKENS: Tokens = Tokens {
    dark: false,
    frame: Color::hex(0xF0F0F0),
    card: Color::hex(0xFFFFFF),
    popup: Color::hex(0xFFFFFF),
    text: Color::hex(0x3B3B3B),
    text_muted: Color::hex(0x6E6E6E),
    text_dim: Color::hex(0xA0A0A0),
    accent: Color::hex(0x005FB8),
    accent_fill: Color::hex(0x005FB8),
    selection: Color::hex(0xADD6FF),
    error: Color::hex(0xC72E0F),
    warning: Color::hex(0xBF8803),
    git: [
        Color::hex(0x1F7ACC),
        Color::hex(0x388A34),
        Color::hex(0xD1402E),
        Color::hex(0xAD0707),
    ],
    syntax: [
        Color::hex(0x1F1F1F),
        Color::hex(0x0000FF),
        Color::hex(0x1F6B82),
        Color::hex(0xA31515),
        Color::hex(0x06724A),
        Color::hex(0x008000),
        Color::hex(0x795E26),
        Color::hex(0xA500CE),
        Color::hex(0x001080),
        Color::hex(0x005FB8),
    ],
};

const VERMILION_TOKENS: Tokens = Tokens {
    dark: false,
    frame: Color::hex(0xEFF2F5),
    card: Color::hex(0xFFFFFF),
    popup: Color::hex(0xFFFFFF),
    text: Color::hex(0x1F2328),
    text_muted: Color::hex(0x656D76),
    text_dim: Color::hex(0x8C959F),
    accent: Color::hex(0x0969DA),
    accent_fill: Color::hex(0x1F883D),
    selection: Color::hex(0xB6DCFF),
    error: Color::hex(0xCF222E),
    warning: Color::hex(0x9A6700),
    git: [
        Color::hex(0x0969DA),
        Color::hex(0x1A7F37),
        Color::hex(0xCF222E),
        Color::hex(0xBC4C00),
    ],
    syntax: [
        Color::hex(0x1F2328),
        Color::hex(0xC11F2A),
        Color::hex(0x953800),
        Color::hex(0x0A3069),
        Color::hex(0x0550AE),
        Color::hex(0x6E7781),
        Color::hex(0x7547C9),
        Color::hex(0x116329),
        Color::hex(0x0550AE),
        Color::hex(0x0A3069),
    ],
};

const DUSK_TOKENS: Tokens = Tokens {
    dark: true,
    frame: Color::hex(0x1E2227),
    card: Color::hex(0x282C34),
    popup: Color::hex(0x2F343E),
    text: Color::hex(0xABB2BF),
    text_muted: Color::hex(0x929BAB),
    text_dim: Color::hex(0x737D8F),
    accent: Color::hex(0x61AFEF),
    accent_fill: Color::hex(0x4D78CC),
    selection: Color::hex(0x3E4451),
    error: Color::hex(0xE06C75),
    warning: Color::hex(0xE5C07B),
    git: [
        Color::hex(0x61AFEF),
        Color::hex(0x98C379),
        Color::hex(0xE06C75),
        Color::hex(0xD19A66),
    ],
    syntax: [
        Color::hex(0xABB2BF),
        Color::hex(0xC678DD),
        Color::hex(0xE5C07B),
        Color::hex(0x98C379),
        Color::hex(0xD19A66),
        Color::hex(0x8993A5),
        Color::hex(0x61AFEF),
        Color::hex(0x56B6C2),
        Color::hex(0xE06C75),
        Color::hex(0x61AFEF),
    ],
};

const MIST_TOKENS: Tokens = Tokens {
    dark: false,
    frame: Color::hex(0xE8E8E9),
    card: Color::hex(0xFAFAFA),
    popup: Color::hex(0xFFFFFF),
    text: Color::hex(0x383A42),
    text_muted: Color::hex(0x696C77),
    text_dim: Color::hex(0xA0A1A7),
    accent: Color::hex(0x4078F2),
    accent_fill: Color::hex(0x4078F2),
    selection: Color::hex(0xE5E5E6),
    error: Color::hex(0xE45649),
    warning: Color::hex(0xC18401),
    git: [
        Color::hex(0x4078F2),
        Color::hex(0x50A14F),
        Color::hex(0xE45649),
        Color::hex(0xC18401),
    ],
    syntax: [
        Color::hex(0x383A42),
        Color::hex(0xA325A1),
        Color::hex(0x825800),
        Color::hex(0x336C33),
        Color::hex(0x9A4900),
        Color::hex(0x737378),
        Color::hex(0x2F5BBB),
        Color::hex(0x016693),
        Color::hex(0xA73D33),
        Color::hex(0x2F5BBB),
    ],
};

const VEIL_NIGHT_TOKENS: Tokens = Tokens {
    dark: true,
    frame: Color::hex(0x0A0B0D),
    card: Color::hex(0x101114),
    popup: Color::hex(0x1C1E23),
    text: Color::hex(0xF4F5F8),
    text_muted: Color::hex(0xA8AFBC),
    text_dim: Color::hex(0x828995),
    accent: Color::hex(0x8DBBFF),
    accent_fill: Color::hex(0x3A6FCC),
    selection: Color::hex(0x2B4A78),
    error: Color::hex(0xFFBFBF),
    warning: Color::hex(0xF1C97B),
    git: [
        Color::hex(0x90BCF6),
        Color::hex(0x66D0A8),
        Color::hex(0xF7A494),
        Color::hex(0xE4A2EA),
    ],
    syntax: [
        Color::hex(0xF4F5F8),
        Color::hex(0xF5C5A1),
        Color::hex(0x7FE3DE),
        Color::hex(0xA3DBB3),
        Color::hex(0xE3C4E8),
        Color::hex(0xA2A9B6),
        Color::hex(0xA3D3FF),
        Color::hex(0xF0D987),
        Color::hex(0xFFBDC8),
        Color::hex(0x8DBBFF),
    ],
};

const VEIL_UMBER_TOKENS: Tokens = Tokens {
    dark: true,
    frame: Color::hex(0x0D0B09),
    card: Color::hex(0x14110E),
    popup: Color::hex(0x221D18),
    text: Color::hex(0xF8F5EF),
    text_muted: Color::hex(0xB8AD9E),
    text_dim: Color::hex(0x91877A),
    accent: Color::hex(0xF0B463),
    accent_fill: Color::hex(0x9A5E14),
    selection: Color::hex(0x4A3A22),
    error: Color::hex(0xFFBFB7),
    warning: Color::hex(0xF2C96D),
    git: [
        Color::hex(0x92BDEF),
        Color::hex(0x8FCB8A),
        Color::hex(0xF5A691),
        Color::hex(0xE2A6DA),
    ],
    syntax: [
        Color::hex(0xF8F5EF),
        Color::hex(0xF6C4A6),
        Color::hex(0x9FDACB),
        Color::hex(0xC1D79D),
        Color::hex(0xEAC4DA),
        Color::hex(0xB0A89C),
        Color::hex(0xF2CE7A),
        Color::hex(0xB7D1F2),
        Color::hex(0xF7C3B6),
        Color::hex(0xF0B463),
    ],
};

const VEIL_SNOW_TOKENS: Tokens = Tokens {
    dark: false,
    frame: Color::hex(0xEDEFF2),
    card: Color::hex(0xFCFCFD),
    popup: Color::hex(0xFFFFFF),
    text: Color::hex(0x14171C),
    text_muted: Color::hex(0x4C5462),
    text_dim: Color::hex(0x717986),
    accent: Color::hex(0x194DA8),
    accent_fill: Color::hex(0x194DA8),
    selection: Color::hex(0xC4D8F7),
    error: Color::hex(0x831C16),
    warning: Color::hex(0x5E3D00),
    git: [
        Color::hex(0x194DA8),
        Color::hex(0x0F5D3E),
        Color::hex(0x942D19),
        Color::hex(0x84288F),
    ],
    syntax: [
        Color::hex(0x14171C),
        Color::hex(0x70310A),
        Color::hex(0x064B4E),
        Color::hex(0x164D2A),
        Color::hex(0x602E76),
        Color::hex(0x565E6B),
        Color::hex(0x14408A),
        Color::hex(0x574000),
        Color::hex(0x792441),
        Color::hex(0x14408A),
    ],
};

const VEIL_LINEN_TOKENS: Tokens = Tokens {
    dark: false,
    frame: Color::hex(0xF0ECE4),
    card: Color::hex(0xFDFBF7),
    popup: Color::hex(0xFFFFFF),
    text: Color::hex(0x1C1814),
    text_muted: Color::hex(0x574E42),
    text_dim: Color::hex(0x7D7365),
    accent: Color::hex(0x7C4307),
    accent_fill: Color::hex(0x7C4307),
    selection: Color::hex(0xF0DDBF),
    error: Color::hex(0x801F16),
    warning: Color::hex(0x5E3D00),
    git: [
        Color::hex(0x225097),
        Color::hex(0x305C26),
        Color::hex(0x90321C),
        Color::hex(0x82317C),
    ],
    syntax: [
        Color::hex(0x1C1814),
        Color::hex(0x742D0B),
        Color::hex(0x164B48),
        Color::hex(0x334A13),
        Color::hex(0x6A2D5C),
        Color::hex(0x655C4F),
        Color::hex(0x5C3E00),
        Color::hex(0x1F437B),
        Color::hex(0x7B2435),
        Color::hex(0x5C3E00),
    ],
};

/// One of Winc's built-in themes.
#[derive(Clone, Copy)]
pub struct ThemeDef {
    pub id: &'static str,
    pub dark: bool,
    tokens: Tokens,
}

/// Winc's eight light themes, in the order its theme grid lists them.
pub static LIGHT_THEMES: [ThemeDef; 8] = [
    ThemeDef {
        id: "winc-day",
        dark: false,
        tokens: WINC_DAY_TOKENS,
    },
    ThemeDef {
        id: "winc-paper",
        dark: false,
        tokens: WINC_PAPER_TOKENS,
    },
    ThemeDef {
        id: "sky",
        dark: false,
        tokens: LIGHT_TOKENS,
    },
    ThemeDef {
        id: "paper",
        dark: false,
        tokens: PAPER_TOKENS,
    },
    ThemeDef {
        id: "vermilion",
        dark: false,
        tokens: VERMILION_TOKENS,
    },
    ThemeDef {
        id: "mist",
        dark: false,
        tokens: MIST_TOKENS,
    },
    ThemeDef {
        id: "veil-snow",
        dark: false,
        tokens: VEIL_SNOW_TOKENS,
    },
    ThemeDef {
        id: "veil-linen",
        dark: false,
        tokens: VEIL_LINEN_TOKENS,
    },
];

/// Winc's eight dark themes.
pub static DARK_THEMES: [ThemeDef; 8] = [
    ThemeDef {
        id: "winc-night",
        dark: true,
        tokens: WINC_NIGHT_TOKENS,
    },
    ThemeDef {
        id: "winc-slate",
        dark: true,
        tokens: WINC_SLATE_TOKENS,
    },
    ThemeDef {
        id: "ink",
        dark: true,
        tokens: DARK_TOKENS,
    },
    ThemeDef {
        id: "ember",
        dark: true,
        tokens: EMBER_TOKENS,
    },
    ThemeDef {
        id: "midnight",
        dark: true,
        tokens: MIDNIGHT_TOKENS,
    },
    ThemeDef {
        id: "dusk",
        dark: true,
        tokens: DUSK_TOKENS,
    },
    ThemeDef {
        id: "veil-night",
        dark: true,
        tokens: VEIL_NIGHT_TOKENS,
    },
    ThemeDef {
        id: "veil-umber",
        dark: true,
        tokens: VEIL_UMBER_TOKENS,
    },
];

/// The themes of one appearance, in display order.
pub fn defs(dark: bool) -> &'static [ThemeDef] {
    if dark { &DARK_THEMES } else { &LIGHT_THEMES }
}

/// Default theme id for an appearance. Tock defaults its light side to Winc 宣纸, the theme
/// this app's look is modelled on, and its dark side to Winc 夜航.
pub fn default_id(dark: bool) -> &'static str {
    if dark { "winc-night" } else { "winc-paper" }
}

/// Looks a theme up by its Winc id.
pub fn def(id: &str) -> Option<&'static ThemeDef> {
    LIGHT_THEMES
        .iter()
        .chain(DARK_THEMES.iter())
        .find(|def| def.id == id)
}

/// Resolves a theme id, falling back to the default for that appearance when unknown.
fn resolve(id: &str, dark: bool) -> &'static ThemeDef {
    def(id).unwrap_or_else(|| def(default_id(dark)).expect("default theme is built in"))
}

/// The palette derived from a Winc theme, used for theme thumbnails and by `theme`.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    pub frame_bg: Color,
    pub card: Color,
    pub popup: Color,
    pub group_bg: Color,
    pub text: Color,
    pub text_muted: Color,
    pub text_dim: Color,
    pub accent: Color,
    pub accent_fill: Color,
    pub selection: Color,
    pub git_modified: Color,
    pub git_added: Color,
    pub git_deleted: Color,
    pub syntax: [Color; 10],
}

/// Derives the full palette from a theme's base tokens, following Winc's `Palette::build`.
pub fn palette(id: &str) -> Palette {
    let def = resolve(id, false);
    palette_of(def)
}

/// The palette of a theme given its definition.
pub fn palette_of(def: &ThemeDef) -> Palette {
    palette_from_tokens(&def.tokens)
}

fn palette_from_tokens(t: &Tokens) -> Palette {
    let dark = t.dark;
    let ink = if dark { WHITE } else { BLACK };
    Palette {
        dark,
        frame_bg: t.frame,
        card: t.card,
        popup: t.popup,
        group_bg: mix(ink, t.card, if dark { 0.035 } else { 0.03 }),
        text: t.text,
        text_muted: t.text_muted,
        text_dim: t.text_dim,
        accent: t.accent,
        accent_fill: t.accent_fill,
        selection: t.selection,
        git_modified: t.git[0],
        git_added: t.git[1],
        git_deleted: t.git[2],
        syntax: t.syntax,
    }
}

/// Relative luminance of an sRGB colour.
fn luminance(color: Color) -> f32 {
    fn linear(channel: f32) -> f32 {
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

/// WCAG contrast ratio between two colours.
fn contrast(a: Color, b: Color) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Darkens a fill just enough for white text to reach 4.5:1, leaving Winc's colours intact
/// whenever they already pass.
fn white_ink_fill(fill: Color) -> Color {
    if contrast(fill, WHITE) >= 4.5 {
        return fill;
    }
    let mut c = fill;
    // Pale fills (some dark-theme reds are near pink) need many small steps to get dark
    // enough, so keep going until white clears the bar.
    for _ in 0..80 {
        c = mix(BLACK, c, 0.035);
        if contrast(c, WHITE) >= 4.5 {
            break;
        }
    }
    c
}

/// Picks a readable text/icon colour for a coloured surface; when neither ink reaches 4.5:1
/// the fill is darkened slightly toward black until white does.
fn surface_pair(fill: Color) -> (Color, Color) {
    if contrast(fill, WHITE) >= 4.5 {
        (fill, WHITE)
    } else if contrast(fill, INK) >= 4.5 {
        (fill, INK)
    } else {
        (white_ink_fill(fill), WHITE)
    }
}

/// Builds the CPUI theme for a Winc theme id. Unknown ids fall back to Winc 宣纸.
pub fn theme(id: &str) -> Theme {
    with_accent(id, None)
}

/// Builds the CPUI theme for a Winc theme id, optionally replacing the theme's accent colour
/// with one of Tock's six accents (which only changes accents/links/focus, not the paper).
pub fn with_accent(id: &str, accent_override: Option<Accent>) -> Theme {
    let def = resolve(id, false);
    build_theme(def.tokens, accent_override, UiSkin::Classic)
}

fn build_theme(tokens: Tokens, accent_override: Option<Accent>, skin: UiSkin) -> Theme {
    build_theme_with(tokens, accent_override, skin)
}

/// Builds a theme from the palette tokens, letting the material change only shape, borders,
/// typography and shadow weight; colours always come straight from the palette.
fn build_theme_with(tokens: Tokens, accent_override: Option<Accent>, skin: UiSkin) -> Theme {
    let p = palette_from_tokens(&tokens);
    let dark = p.dark;
    let ink = if dark { WHITE } else { BLACK };
    let (radius, radius_lg, radius_sm, font_size) = match skin {
        UiSkin::Classic => (8.0, 10.0, 4.0, 14.0),
        UiSkin::Qq => (11.0, 16.0, 6.0, 14.0),
        UiSkin::Retro => (2.5, 4.0, 1.5, 13.5),
        UiSkin::Cartoon => (14.0, 20.0, 8.0, 14.5),
        UiSkin::Paper => (5.0, 14.0, 3.0, 14.0),
        UiSkin::Soft => (16.0, 20.0, 8.0, 14.0),
        UiSkin::Glass => (20.0, 26.0, 10.0, 14.0),
        UiSkin::DenseNight => (7.0, 10.0, 4.0, 13.0),
        UiSkin::Nocturne => (18.0, 24.0, 9.0, 14.0),
    };
    let base = (if dark { Theme::dark() } else { Theme::light() }).with_font_size(font_size);
    // Filled accent surfaces always carry white text, as in Winc (and Tock's contrast
    // rule); a fill that misses 4.5:1 by a hair is darkened rather than recoloured.
    let (accent, accent_ink, accent_foreground) = match accent_override {
        Some(chosen) => {
            let fill = white_ink_fill(Color::hex(chosen.rgb(dark)));
            let ink = if dark {
                Color::hex(chosen.rgb(dark)).mix(WHITE, 0.42)
            } else {
                Color::hex(chosen.rgb(dark))
            };
            (fill, ink, WHITE)
        }
        None => (white_ink_fill(p.accent_fill), p.accent, WHITE),
    };
    // Danger fills always carry white text and icons, like the accent: a red that misses
    // 4.5:1 against white is darkened rather than given dark ink (dark themes used to draw
    // pale red buttons with near-black labels).
    let danger = white_ink_fill(tokens.error);
    let danger_ink = WHITE;
    let (success, success_ink) = surface_pair(p.git_added);
    let (warning, warning_ink) = surface_pair(tokens.warning);
    // Hover states move away from the ink so contrast only grows.
    let away = |ink: Color, fill: Color, amount: f32| {
        if ink == WHITE {
            fill.mix(BLACK, amount)
        } else {
            fill.mix(WHITE, amount)
        }
    };
    Theme {
        background: p.card,
        foreground: p.text,
        surface: p.popup,
        muted: p.group_bg,
        muted_foreground: p.text_muted,
        border: match skin {
            UiSkin::Classic => mix(ink, p.card, if dark { 0.07 } else { 0.09 }),
            UiSkin::Qq => mix(p.accent, p.card, if dark { 0.38 } else { 0.42 }),
            UiSkin::Retro => mix(ink, p.card, if dark { 0.36 } else { 0.3 }),
            UiSkin::Cartoon => mix(ink, p.card, if dark { 0.55 } else { 0.62 }),
            UiSkin::Paper => mix(ink, p.card, if dark { 0.12 } else { 0.13 }),
            UiSkin::Soft => mix(ink, p.card, if dark { 0.1 } else { 0.055 }),
            UiSkin::Glass => mix(p.accent, p.card, if dark { 0.3 } else { 0.22 }),
            UiSkin::DenseNight => mix(p.accent, p.card, if dark { 0.18 } else { 0.12 }),
            UiSkin::Nocturne => mix(p.accent, p.card, if dark { 0.3 } else { 0.22 }),
        },
        border_strong: match skin {
            UiSkin::Classic => mix(ink, p.card, if dark { 0.2 } else { 0.18 }),
            UiSkin::Qq => mix(p.accent_fill, p.card, if dark { 0.52 } else { 0.58 }),
            UiSkin::Retro => mix(ink, p.card, if dark { 0.58 } else { 0.52 }),
            UiSkin::Cartoon => mix(ink, p.card, if dark { 0.78 } else { 0.82 }),
            UiSkin::Paper => mix(ink, p.card, if dark { 0.3 } else { 0.27 }),
            UiSkin::Soft => mix(p.accent, p.card, if dark { 0.4 } else { 0.3 }),
            UiSkin::Glass => mix(p.accent, p.card, if dark { 0.6 } else { 0.48 }),
            UiSkin::DenseNight => mix(p.accent, p.card, if dark { 0.42 } else { 0.34 }),
            UiSkin::Nocturne => mix(p.accent, p.card, if dark { 0.55 } else { 0.42 }),
        },
        secondary: match skin {
            UiSkin::Classic => mix(ink, p.card, if dark { 0.08 } else { 0.05 }),
            UiSkin::Qq => mix(p.accent, p.card, if dark { 0.14 } else { 0.1 }),
            UiSkin::Retro => mix(ink, p.card, if dark { 0.1 } else { 0.08 }),
            UiSkin::Cartoon => mix(p.accent, p.card, if dark { 0.24 } else { 0.16 }),
            UiSkin::Paper => mix(p.accent, p.card, if dark { 0.16 } else { 0.09 }),
            UiSkin::Soft => mix(p.accent, p.card, if dark { 0.18 } else { 0.08 }),
            UiSkin::Glass => mix(p.accent, p.card, if dark { 0.2 } else { 0.1 }),
            UiSkin::DenseNight => mix(p.accent, p.card, if dark { 0.16 } else { 0.1 }),
            UiSkin::Nocturne => mix(p.accent, p.card, if dark { 0.18 } else { 0.1 }),
        },
        secondary_foreground: p.text,
        radius,
        radius_lg,
        radius_sm,
        accent,
        accent_hover: accent.mix(BLACK, 0.12),
        accent_active: accent.mix(BLACK, 0.24),
        accent_foreground,
        ring: accent_ink,
        danger,
        danger_hover: away(danger_ink, danger, 0.12),
        danger_active: away(danger_ink, danger, 0.24),
        danger_foreground: danger_ink,
        success,
        success_foreground: success_ink,
        warning,
        warning_foreground: warning_ink,
        shadow: BLACK.alpha(match skin {
            UiSkin::Classic => {
                if dark {
                    0.5
                } else {
                    0.14
                }
            }
            UiSkin::Qq => {
                if dark {
                    0.45
                } else {
                    0.12
                }
            }
            UiSkin::Retro => {
                if dark {
                    0.45
                } else {
                    0.2
                }
            }
            UiSkin::Cartoon => {
                if dark {
                    0.55
                } else {
                    0.24
                }
            }
            UiSkin::Paper => {
                if dark {
                    0.38
                } else {
                    0.12
                }
            }
            UiSkin::Soft => {
                if dark {
                    0.32
                } else {
                    0.08
                }
            }
            UiSkin::Glass => {
                if dark {
                    0.36
                } else {
                    0.10
                }
            }
            UiSkin::DenseNight => {
                if dark {
                    0.48
                } else {
                    0.12
                }
            }
            UiSkin::Nocturne => {
                if dark {
                    0.42
                } else {
                    0.12
                }
            }
        }),
        scrim: BLACK.alpha(if dark { 0.62 } else { 0.36 }),
        tooltip: p.text,
        tooltip_foreground: p.card,
        selection: p.selection,
        ..base
    }
}

/// The UI skin encoded in a theme, read back from its corner radius.
pub fn ui_skin(t: &Theme) -> UiSkin {
    // Skins have distinct radii (set in build_theme_with); match them exactly first, then
    // fall back to the old coarse buckets for unknown values.
    match (t.radius * 2.0).round() as i32 {
        16 => UiSkin::Classic,
        22 => UiSkin::Qq,
        5 => UiSkin::Retro,
        28 => UiSkin::Cartoon,
        10 => UiSkin::Paper,
        32 => UiSkin::Soft,
        40 => UiSkin::Glass,
        14 => UiSkin::DenseNight,
        36 => UiSkin::Nocturne,
        _ if t.radius >= 19.0 => UiSkin::Glass,
        _ if t.radius >= 15.0 => UiSkin::Soft,
        _ if t.radius >= 12.0 => UiSkin::Cartoon,
        _ if t.radius <= 3.0 => UiSkin::Retro,
        _ if t.radius >= 9.5 => UiSkin::Qq,
        _ => UiSkin::Classic,
    }
}

/// Scales an explicit corner radius for the active skin.
pub fn radius(t: &Theme, base: f32) -> f32 {
    (base * t.radius / 8.0).round().clamp(1.0, 32.0)
}

/// Scales an explicit border width for the active skin.
pub fn border_width(t: &Theme, base: f32) -> f32 {
    match ui_skin(t) {
        UiSkin::Retro => (base * 1.5).max(1.5),
        UiSkin::Cartoon => (base * 2.0).max(2.0),
        _ => base,
    }
}

/// An approximate palette of an Antigravity-style theme pack for previews and backdrops.
pub fn pack_palette(pack: &crate::theme_pack::ThemePack, dark: bool) -> Palette {
    let spec = pack.palette(dark);
    let bg = spec.background_color();
    let surface = spec.surface_color();
    let foreground = spec.foreground_color();
    let muted = spec.muted_color();
    let accent = spec.accent_color();
    let accent_fill = spec.accent_fill_color();
    let danger = spec.danger_color();
    let warning = spec.warning_color();
    let success = spec.success_color();
    let selection = accent_fill.mix(bg, 0.72);
    Palette {
        dark,
        frame_bg: bg,
        card: bg,
        popup: surface,
        group_bg: muted,
        text: foreground,
        text_muted: mix(foreground, bg, 0.32),
        text_dim: mix(foreground, bg, 0.52),
        accent,
        accent_fill,
        selection,
        git_modified: accent,
        git_added: success,
        git_deleted: danger,
        syntax: [
            foreground,
            danger,
            accent,
            success,
            accent_fill,
            mix(foreground, bg, 0.55),
            accent,
            warning,
            selection,
            accent_fill,
        ],
    }
}

/// Converts a palette into the string colour spec the wallpaper scenes read.
pub fn palette_spec(p: &Palette) -> crate::theme_pack::ThemePalette {
    fn hex(color: Color) -> String {
        format!(
            "#{:02X}{:02X}{:02X}",
            (color.r.clamp(0.0, 1.0) * 255.0).round() as u8,
            (color.g.clamp(0.0, 1.0) * 255.0).round() as u8,
            (color.b.clamp(0.0, 1.0) * 255.0).round() as u8
        )
    }
    crate::theme_pack::ThemePalette {
        background: hex(p.card),
        surface: hex(p.popup),
        foreground: hex(p.text),
        muted: hex(p.group_bg),
        accent: hex(p.accent),
        accent_fill: hex(p.accent_fill),
        danger: hex(p.git_deleted),
        warning: hex(p.syntax[1]),
        success: hex(p.git_added),
    }
}

/// The palette used for theme/skin previews: the chosen Winc light or dark theme.
pub fn palette_for(light_id: &str, dark_id: &str, dark: bool) -> Palette {
    let def = resolve(if dark { dark_id } else { light_id }, false);
    palette_of(def)
}

/// Builds the light and dark CPUI themes for the settings: the chosen Winc themes with the
/// accent override and the UI skin's shape/border style applied.
pub fn themes_for(
    light_id: &str,
    dark_id: &str,
    accent: Option<Accent>,
    skin: UiSkin,
) -> (Theme, Theme) {
    let light = resolve(light_id, false);
    let dark = resolve(dark_id, true);
    (
        build_theme(light.tokens, accent, skin),
        build_theme(dark.tokens, accent, skin),
    )
}

/// Pulls a text colour toward white on dark backgrounds or ink on light ones until it
/// reaches `min` contrast against `bg`.
fn ensure_contrast(color: Color, bg: Color, min: f32) -> Color {
    if contrast(color, bg) >= min {
        return color;
    }
    let target = if luminance(bg) < 0.45 { WHITE } else { INK };
    let mut out = color;
    for _ in 0..24 {
        out = mix(target, out, 0.08);
        if contrast(out, bg) >= min {
            break;
        }
    }
    out
}

fn ensure_both(color: Color, bg: Color, surface: Color, min: f32) -> Color {
    ensure_contrast(ensure_contrast(color, bg, min), surface, min)
}

fn theme_from_palette(spec: &crate::theme_pack::ThemePalette, dark: bool, skin: UiSkin) -> Theme {
    let bg = spec.background_color();
    let surface = spec.surface_color();
    let foreground = ensure_both(spec.foreground_color(), bg, surface, 7.0);
    let muted_fill = spec.muted_color();
    let muted_source = mix(foreground, bg, 0.72);
    let muted_foreground = ensure_both(muted_source, bg, surface, 4.5);
    let accent_ink = ensure_both(spec.accent_color(), bg, surface, 4.5);
    let (accent_fill, accent_fg) = surface_pair(spec.accent_fill_color());
    let danger = white_ink_fill(ensure_both(spec.danger_color(), bg, surface, 4.5));
    let danger_fg = WHITE;
    let (warning, warning_fg) = surface_pair(ensure_both(spec.warning_color(), bg, surface, 4.5));
    let (success, success_fg) = surface_pair(ensure_both(spec.success_color(), bg, surface, 4.5));
    let mut selection = mix(accent_fill, bg, if dark { 0.28 } else { 0.18 });
    while contrast(foreground, selection) < 4.5 && contrast(selection, bg) > 1.05 {
        selection = mix(selection, bg, 0.06);
    }
    let text_dim = mix(foreground, bg, 0.55);
    let tokens = Tokens {
        dark,
        frame: bg,
        card: bg,
        popup: surface,
        text: foreground,
        text_muted: muted_foreground,
        text_dim,
        accent: accent_ink,
        accent_fill,
        selection,
        error: danger,
        warning,
        git: [accent_fill, success, danger, warning],
        syntax: [
            foreground,
            danger,
            accent_ink,
            success,
            accent_fill,
            muted_foreground,
            accent_ink,
            warning,
            selection,
            accent_fill,
        ],
    };
    let mut theme = build_theme_with(tokens, None, skin);
    theme.muted = muted_fill;
    theme.accent_foreground = accent_fg;
    theme.danger_foreground = danger_fg;
    theme.warning_foreground = warning_fg;
    theme.success_foreground = success_fg;
    theme
}

/// Builds the light and dark CPUI themes for an Antigravity-style theme pack, keeping the
/// chosen UI skin's shape and border style but taking the pack's palette.
pub fn themes_from_pack(pack: &crate::theme_pack::ThemePack, skin: UiSkin) -> (Theme, Theme) {
    (
        theme_from_palette(&pack.light, false, skin),
        theme_from_palette(&pack.dark, true, skin),
    )
}

/// The accent as ink for text and icons drawn straight on a background. Winc uses its
/// `accent` token for text and icons, kept in the theme's focus ring colour.
pub fn accent_ink(t: &Theme) -> Color {
    t.ring
}

/// The colour of a project dot/bar, using Winc's light and dark badge palettes.
pub fn list_color(index: u8, dark: bool) -> Color {
    const LIGHT: [u32; 8] = [
        0xD9475D, 0xDE7333, 0xB98618, 0x3E9C58, 0x1F948C, 0x2E86C7, 0x4767DB, 0x8454D4,
    ];
    const DARK: [u32; 8] = [
        0xF2949F, 0xF5B07E, 0xEBCB72, 0x9AD3A2, 0x7DD3CB, 0x86C5EE, 0x9FB4F7, 0xC4A8F2,
    ];
    let palette = if dark { DARK } else { LIGHT };
    Color::hex(palette[usize::from(index) % palette.len()])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_themes() -> impl Iterator<Item = &'static ThemeDef> {
        LIGHT_THEMES.iter().chain(DARK_THEMES.iter())
    }

    #[test]
    fn xuan_paper_matches_winc_tokens() {
        let p = palette("winc-paper");
        assert!(!p.dark);
        assert_eq!(p.frame_bg, Color::hex(0xEAE6DE));
        assert_eq!(p.card, Color::hex(0xF7F4EE));
        assert_eq!(p.popup, Color::hex(0xFCFAF6));
        assert_eq!(p.text, Color::hex(0x2A2824));
        assert_eq!(p.text_muted, Color::hex(0x5F5A52));
        assert_eq!(p.text_dim, Color::hex(0x9C968C));
        assert_eq!(p.accent, Color::hex(0x2A62C8));
        assert_eq!(p.selection, Color::hex(0xD6E0EE));
        assert_eq!(p.git_added, Color::hex(0x157A5A));
        let t = theme("winc-paper");
        assert_eq!(t.foreground, p.text);
        assert_eq!(t.muted_foreground, p.text_muted);
        assert_eq!(accent_ink(&t), p.accent);
    }

    #[test]
    fn every_winc_theme_has_enough_contrast_on_colored_surfaces() {
        for def in all_themes() {
            let theme = theme(def.id);
            for (name, fill, ink) in [
                ("accent", theme.accent, theme.accent_foreground),
                ("accent_hover", theme.accent_hover, theme.accent_foreground),
                (
                    "accent_active",
                    theme.accent_active,
                    theme.accent_foreground,
                ),
                ("danger", theme.danger, theme.danger_foreground),
                ("danger_hover", theme.danger_hover, theme.danger_foreground),
                (
                    "danger_active",
                    theme.danger_active,
                    theme.danger_foreground,
                ),
                ("success", theme.success, theme.success_foreground),
                ("warning", theme.warning, theme.warning_foreground),
            ] {
                let ratio = contrast(fill, ink);
                assert!(
                    ratio >= 4.5,
                    "{} {name}: contrast {ratio:.2} is below 4.5",
                    def.id
                );
            }
        }
    }

    #[test]
    fn theme_ink_reads_on_its_background() {
        for def in all_themes() {
            let theme = theme(def.id);
            // Winc's own accent ink colours are kept verbatim; a few of its older light
            // themes sit around 4.3:1 on their cards.
            let ratio = contrast(theme.background, accent_ink(&theme));
            assert!(ratio >= 3.5, "{}: accent ink contrast {ratio:.2}", def.id);
            // Winc's own series reaches 7:1+; its older ports keep comfortable body contrast.
            let body = contrast(theme.background, theme.foreground);
            assert!(body >= 6.0, "{}: body text contrast {body:.2}", def.id);
            // Most themes clear 4.5:1; Winc's own "Ember" sits just under on its card.
            let muted = contrast(theme.background, theme.muted_foreground);
            assert!(muted >= 4.0, "{}: muted text contrast {muted:.2}", def.id);
        }
    }

    #[test]
    fn accent_override_keeps_the_paper_and_replaces_the_accent() {
        let base = theme("winc-paper");
        let clay = with_accent("winc-paper", Some(Accent::Clay));
        assert_eq!(clay.background, base.background);
        assert_eq!(clay.foreground, base.foreground);
        assert_eq!(clay.surface, base.surface);
        assert_eq!(clay.accent, Color::hex(Accent::Clay.rgb(false)));
        assert_eq!(clay.ring, Color::hex(Accent::Clay.rgb(false)));
        assert_eq!(accent_ink(&clay), Color::hex(Accent::Clay.rgb(false)));
        // Following the theme again restores Winc 宣纸's own blue accent.
        assert_eq!(theme("winc-paper").ring, base.ring);
    }

    #[test]
    fn every_accent_override_carries_readable_white_text() {
        for def in all_themes() {
            for accent in Accent::ALL {
                let t = with_accent(def.id, Some(accent));
                let ratio = contrast(t.accent, t.accent_foreground);
                assert!(
                    ratio >= 4.5,
                    "{} {accent:?}: accent contrast {ratio:.2}",
                    def.id
                );
            }
        }
    }

    #[test]
    fn ui_skins_change_shape_borders_and_keep_theme_colours() {
        let paper = resolve("winc-paper", false).tokens;
        let classic = build_theme(paper, None, UiSkin::Classic);
        let qq = build_theme(paper, None, UiSkin::Qq);
        let retro = build_theme(paper, None, UiSkin::Retro);
        let cartoon = build_theme(paper, None, UiSkin::Cartoon);
        for theme in [&classic, &qq, &retro, &cartoon] {
            assert_eq!(theme.foreground, classic.foreground);
            assert_eq!(theme.accent, classic.accent);
            assert!(contrast(theme.foreground, theme.background) >= 6.0);
            assert!(contrast(theme.foreground, theme.surface) >= 5.0);
        }
        // Materials no longer tint the palette: every surface colour stays the theme's own.
        for theme in [&qq, &retro, &cartoon] {
            assert_eq!(theme.background, classic.background);
            assert_eq!(theme.surface, classic.surface);
            assert_eq!(theme.muted, classic.muted);
        }
        assert_eq!(ui_skin(&classic), UiSkin::Classic);
        assert_eq!(ui_skin(&qq), UiSkin::Qq);
        assert_eq!(ui_skin(&retro), UiSkin::Retro);
        assert_eq!(ui_skin(&cartoon), UiSkin::Cartoon);
        assert!(qq.radius > classic.radius && retro.radius < classic.radius);
        assert!(cartoon.radius > qq.radius);
        assert_ne!(qq.border, classic.border);
        assert_ne!(retro.border, classic.border);
        assert_ne!(cartoon.border, classic.border);
        assert!(border_width(&cartoon, 1.0) >= 2.0);
        assert!(radius(&cartoon, 12.0) > radius(&classic, 12.0));
        assert!(radius(&retro, 12.0) < radius(&classic, 12.0));
    }

    #[test]
    fn builtin_theme_packs_build_readable_themes() {
        for pack in crate::theme_pack::builtins() {
            let (light, dark) = themes_from_pack(pack, UiSkin::Classic);
            assert!(!light.is_dark() && dark.is_dark());
            for theme in [&light, &dark] {
                assert!(
                    contrast(theme.foreground, theme.background) >= 4.5,
                    "{} text on bg",
                    pack.id
                );
                assert!(
                    contrast(theme.foreground, theme.surface) >= 4.5,
                    "{} text on surface",
                    pack.id
                );
                assert!(
                    contrast(theme.muted_foreground, theme.background) >= 4.5,
                    "{} muted text",
                    pack.id
                );
                assert!(
                    contrast(theme.accent_foreground, theme.accent) >= 4.5,
                    "{} accent fill",
                    pack.id
                );
                assert!(
                    contrast(theme.danger_foreground, theme.danger) >= 4.5,
                    "{} danger fill",
                    pack.id
                );
            }
        }
    }

    #[test]
    fn themes_for_applies_the_skin_to_both_appearances() {
        let (light, dark) = themes_for("winc-paper", "winc-night", None, UiSkin::Cartoon);
        assert_eq!(ui_skin(&light), UiSkin::Cartoon);
        assert_eq!(ui_skin(&dark), UiSkin::Cartoon);
        assert_eq!(light.background, theme("winc-paper").background);
        assert_eq!(dark.background, theme("winc-night").background);
        assert_ne!(light.radius, theme("winc-paper").radius);
        assert_ne!(dark.radius, theme("winc-night").radius);
        assert_eq!(light.accent, theme("winc-paper").accent);
        assert_eq!(dark.accent, theme("winc-night").accent);
        let (clay, _) = themes_for("winc-paper", "winc-night", Some(Accent::Clay), UiSkin::Qq);
        assert_eq!(clay.accent, Color::hex(Accent::Clay.rgb(false)));
        // Unknown theme ids still fall back to Winc 宣纸.
        let (fallback, _) = themes_for("missing", "missing", None, UiSkin::Retro);
        let (paper_retro, _) = themes_for("winc-paper", "winc-night", None, UiSkin::Retro);
        assert_eq!(fallback.background, paper_retro.background);
        assert_eq!(ui_skin(&fallback), UiSkin::Retro);
    }

    #[test]
    fn ids_are_unique_and_unknown_ids_fall_back() {
        let mut ids: Vec<_> = all_themes().map(|def| def.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 16);
        assert_eq!(
            theme("no-such-theme").background,
            theme("winc-paper").background
        );
    }

    #[test]
    fn every_skin_has_a_distinct_shape_and_keeps_text_readable() {
        let mut radii = std::collections::BTreeSet::new();
        for skin in UiSkin::ALL {
            for dark in [false, true] {
                let id = if dark { "winc-night" } else { "winc-paper" };
                let def = resolve(id, false);
                let theme = build_theme_with(def.tokens, None, skin);
                assert_eq!(ui_skin(&theme), skin, "{skin:?} dark={dark}");
                assert!(
                    contrast(theme.foreground, theme.background) >= 4.5,
                    "{skin:?} dark={dark} body contrast {:.2}",
                    contrast(theme.foreground, theme.background)
                );
                assert!(
                    contrast(theme.foreground, theme.surface) >= 4.5,
                    "{skin:?} dark={dark} surface contrast {:.2}",
                    contrast(theme.foreground, theme.surface)
                );
                assert!(
                    contrast(theme.muted_foreground, theme.background) >= 3.6,
                    "{skin:?} dark={dark} muted contrast {:.2}",
                    contrast(theme.muted_foreground, theme.background)
                );
                assert!(
                    contrast(theme.accent, theme.accent_foreground) >= 4.5,
                    "{skin:?} dark={dark} accent contrast"
                );
                assert!(
                    contrast(theme.danger, theme.danger_foreground) >= 4.5,
                    "{skin:?} dark={dark} danger contrast"
                );
                if !dark {
                    radii.insert((theme.radius * 2.0).round() as i32);
                }
            }
        }
        assert_eq!(radii.len(), UiSkin::ALL.len(), "skins need distinct radii");
    }

    #[test]
    fn every_skin_layers_over_every_builtin_theme_pack() {
        for pack in crate::theme_pack::builtins() {
            for skin in UiSkin::ALL {
                let (light, dark) = themes_from_pack(pack, skin);
                for (theme, dark_mode) in [(&light, false), (&dark, true)] {
                    assert!(!theme.is_dark() && !dark_mode || theme.is_dark() && dark_mode);
                    assert!(
                        contrast(theme.foreground, theme.background) >= 4.5,
                        "{} {skin:?} body contrast",
                        pack.id
                    );
                    assert!(
                        contrast(theme.foreground, theme.surface) >= 4.5,
                        "{} {skin:?} surface contrast",
                        pack.id
                    );
                    assert!(
                        contrast(theme.muted_foreground, theme.background) >= 4.5,
                        "{} {skin:?} muted contrast {:.2}",
                        pack.id,
                        contrast(theme.muted_foreground, theme.background)
                    );
                    assert!(
                        contrast(theme.accent_foreground, theme.accent) >= 4.5,
                        "{} {skin:?} accent fill contrast",
                        pack.id
                    );
                }
            }
        }
    }
}
