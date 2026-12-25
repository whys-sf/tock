//! Custom-painted pieces: the round checkbox, color swatches, dots and the illustration
//! shown on empty views. All of them read their colors from the theme.

use cpui::accesskit::Role;
use cpui::{Color, ColorStop, Font, GradientShape, IconName, Key, Rect, Response, Ui};

/// A round checkbox. Fills with the accent and draws a check that eases in when `done`.
/// Returns the response; the caller checks `clicked()` or the activation keys.
pub fn checkbox(ui: &mut Ui, key: u64, done: bool, label: &str) -> Response {
    let progress = ui.animate((key, "check"), if done { 1.0 } else { 0.0 });
    ui.canvas(22.0, 22.0)
        .focusable()
        .keys(&[Key::Space, Key::Enter])
        .rounded(11.0)
        .aria_role(Role::CheckBox)
        .aria_label(label)
        .paint(move |p| {
            let t = *p.theme();
            let skin = crate::theme::ui_skin(&t);
            let (cx, cy) = (11.0_f32, 11.0_f32);
            let radius = match skin {
                crate::settings::UiSkin::Paper | crate::settings::UiSkin::DenseNight => 4.0,
                _ => 9.0_f32,
            };
            let hovered = p.response().hovered() || p.response().focused();
            if progress > 0.0 {
                let r = radius * (0.62 + 0.38 * progress);
                p.rounded(Rect::new(cx - r, cy - r, r * 2.0, r * 2.0), r, t.accent);
                let mark = ((progress - 0.35) / 0.65).clamp(0.0, 1.0);
                if mark > 0.0 {
                    p.icon(
                        IconName::Check,
                        Rect::new(cx - 7.0, cy - 7.0, 14.0, 14.0),
                        t.accent_foreground.alpha(mark),
                    );
                }
            }
            if progress < 1.0 {
                if hovered && progress < 0.2 {
                    p.rounded(
                        Rect::new(cx - radius, cy - radius, radius * 2.0, radius * 2.0),
                        radius,
                        t.accent.alpha(0.10),
                    );
                }
                let ring = if hovered { t.accent } else { t.border_strong };
                p.circle((cx, cy), radius, 1.6, ring.alpha(1.0 - progress));
            }
        })
}

/// A theme tile: a miniature window painted with the theme's own palette, its name below
/// and an accent ring when selected. Mirrors Winc's `draw_theme_grid` / `mini_window`.
pub fn theme_tile(
    ui: &mut Ui,
    id: &'static str,
    name: &'static str,
    width: f32,
    height: f32,
    selected: bool,
) -> Response {
    let palette = crate::theme::palette(id);
    theme_tile_with_palette(ui, palette, name, width, height, selected)
}

/// Like [`theme_tile`], with an explicit palette (used by the Winc theme tiles).
pub fn theme_tile_with_palette(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    name: &'static str,
    width: f32,
    height: f32,
    selected: bool,
) -> Response {
    ui.canvas(width, height)
        .focusable()
        .keys(&[Key::Space, Key::Enter])
        .rounded(6.0)
        .aria_role(Role::RadioButton)
        .aria_label(name)
        .paint(move |p| {
            let t = *p.theme();
            let hovered = p.response().hovered() || p.response().focused();
            let thumb_h = height - 24.0;
            let thumb = Rect::new(0.0, 0.0, width, thumb_h);
            let name_rect = Rect::new(0.0, thumb_h + 4.0, width, 20.0);
            // Ring and the group-coloured gap around the thumbnail, as in Winc.
            if selected || hovered {
                let ink = if t.is_dark() {
                    Color::hex(0xFFFFFF)
                } else {
                    Color::hex(0x000000)
                };
                let group = t
                    .background
                    .mix(ink, if t.is_dark() { 0.035 } else { 0.03 });
                let ring = if selected {
                    crate::theme::accent_ink(&t)
                } else {
                    t.muted_foreground
                };
                p.rounded(thumb.inset(-2.5, -2.5), 8.5, ring);
                p.rounded(thumb.inset(-1.0, -1.0), 7.0, group);
            }
            // A faint outline keeps the thumbnail distinct from the group background.
            p.rounded(thumb, 6.0, t.border);
            mini_window(p, &palette, thumb.inset(1.0, 1.0), 1.0);
            let font = Font::ui(12.0);
            let w = p.measure(font, name);
            let x = ((width - w) / 2.0).round();
            let color = if selected {
                t.foreground
            } else {
                t.muted_foreground
            };
            p.text(font, (x, name_rect.y + 2.0), name, color);
        })
}

/// A tile previewing one of the UI skins (shape and border weight) in the current theme's
/// colours.
pub fn skin_tile(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    skin: crate::settings::UiSkin,
    name: &'static str,
    width: f32,
    height: f32,
    selected: bool,
) -> Response {
    ui.canvas(width, height)
        .focusable()
        .keys(&[Key::Space, Key::Enter])
        .rounded(6.0)
        .aria_role(Role::RadioButton)
        .aria_label(name)
        .paint(move |p| {
            let rscale: f32 = match skin {
                crate::settings::UiSkin::Classic => 1.0,
                crate::settings::UiSkin::Qq => 1.6,
                crate::settings::UiSkin::Retro => 0.15,
                crate::settings::UiSkin::Cartoon => 2.3,
                crate::settings::UiSkin::Paper => 0.6,
                crate::settings::UiSkin::Soft => 2.0,
                crate::settings::UiSkin::Glass => 2.6,
                crate::settings::UiSkin::DenseNight => 0.8,
                crate::settings::UiSkin::Nocturne => 2.4,
            };
            let t = *p.theme();
            let hovered = p.response().hovered() || p.response().focused();
            let thumb_h = height - 24.0;
            let thumb = Rect::new(0.0, 0.0, width, thumb_h);
            let name_rect = Rect::new(0.0, thumb_h + 4.0, width, 20.0);
            // Ring and the group-coloured gap around the thumbnail, as in Winc.
            if selected || hovered {
                let ink = if t.is_dark() {
                    Color::hex(0xFFFFFF)
                } else {
                    Color::hex(0x000000)
                };
                let group = t
                    .background
                    .mix(ink, if t.is_dark() { 0.035 } else { 0.03 });
                let ring = if selected {
                    crate::theme::accent_ink(&t)
                } else {
                    t.muted_foreground
                };
                p.rounded(thumb.inset(-2.5, -2.5), 8.5, ring);
                p.rounded(thumb.inset(-1.0, -1.0), 7.0, group);
            }
            // A faint outline keeps the thumbnail distinct from the group background.
            p.rounded(thumb, (6.0 * rscale).clamp(1.0, 14.0), t.border);
            mini_window(p, &palette, thumb.inset(1.0, 1.0), rscale);
            let font = Font::ui(12.0);
            let w = p.measure(font, name);
            let x = ((width - w) / 2.0).round();
            let color = if selected {
                t.foreground
            } else {
                t.muted_foreground
            };
            p.text(font, (x, name_rect.y + 2.0), name, color);
        })
}

/// Draws a miniature window with the given palette: a frame, a sidebar card, an editor card,
/// file rows, a current tab and a few lines of coloured code. `rscale` grows or squares off
/// corners for the skin previews.
fn mini_window(p: &mut cpui::Painter<'_>, pal: &crate::theme::Palette, rect: Rect, rscale: f32) {
    let unit = rect.h / 66.0;
    let bar = (2.0 * unit).max(1.5);
    let pitch = 6.5 * unit;
    let pad = (4.0 * unit).round();
    let radius = 3.0 * unit;
    let rr = |r: f32| (r * rscale).max(0.2);
    let line = |p: &mut cpui::Painter<'_>, x: f32, y: f32, w: f32, color: Color| {
        p.rounded(Rect::new(x, y, w, bar), rr(bar / 2.0), color);
    };

    p.rounded(rect, rr(5.0), pal.frame_bg);
    let top = (8.0 * unit).round();
    let inner = Rect::new(
        rect.x + pad,
        rect.y + top,
        rect.w - pad * 2.0,
        rect.h - top - pad,
    );
    let side_w = (inner.w * 0.3).round();
    let side = Rect::new(inner.x, inner.y, side_w, inner.h);
    let editor = Rect::new(
        side.right() + pad,
        inner.y,
        inner.right() - side.right() - pad,
        inner.h,
    );
    p.rounded(side, rr(radius), pal.card);
    p.rounded(editor, rr(radius), pal.card);

    // Window dots.
    for i in 0..3 {
        let d = 2.5 * unit;
        let dot = Rect::new(
            rect.x + pad + 1.0 + i as f32 * 4.5 * unit,
            rect.y + 3.0 * unit,
            d,
            d,
        );
        p.rounded(dot, rr(d / 2.0), pal.text_dim.alpha(0.6));
    }

    // File tree rows; the third is the selected file and one is modified.
    let rows: [(f32, Color); 6] = [
        (0.55, pal.text_muted),
        (0.7, pal.text_muted),
        (0.6, pal.text),
        (0.75, pal.git_modified),
        (0.5, pal.text_muted),
        (0.65, pal.git_added),
    ];
    for (i, (w, color)) in rows.into_iter().enumerate() {
        let y = side.y + 5.0 * unit + i as f32 * pitch;
        if i == 2 {
            let back = Rect::new(side.x + 2.0, y - 2.0 * unit, side.w - 4.0, bar + 4.0 * unit);
            p.rounded(back, rr(1.5 * unit), pal.selection);
        }
        let indent = if i == 0 { 0.0 } else { 3.0 * unit };
        line(
            p,
            side.x + 4.0 * unit + indent,
            y,
            (side.w - 10.0 * unit) * w,
            color,
        );
    }

    // Current tab.
    let tab = Rect::new(
        editor.x + 3.0 * unit,
        editor.y + 3.0 * unit,
        (editor.w * 0.34).round(),
        7.0 * unit,
    );
    p.rounded(tab, rr(2.0 * unit), pal.accent_fill.mix(pal.card, 0.45));
    p.rounded(
        tab.inset(0.5, 0.5),
        rr(2.0 * unit),
        pal.accent_fill.mix(pal.card, 0.1),
    );
    line(
        p,
        tab.x + 3.0 * unit,
        tab.y + (tab.h - bar) / 2.0,
        tab.w - 6.0 * unit,
        pal.text,
    );

    // Code lines with syntax colours; one current line and one added line.
    let gutter = editor.x + 4.0 * unit;
    let x0 = editor.x + 12.0 * unit;
    let room = editor.right() - 4.0 * unit - x0;
    let code: [(f32, &[(Color, f32)]); 6] = [
        (0.0, &[(pal.syntax[5], 0.55)]),
        (
            0.0,
            &[
                (pal.syntax[1], 0.14),
                (pal.syntax[6], 0.28),
                (pal.syntax[0], 0.08),
            ],
        ),
        (
            0.1,
            &[
                (pal.syntax[1], 0.1),
                (pal.syntax[0], 0.12),
                (pal.syntax[3], 0.32),
            ],
        ),
        (0.1, &[(pal.syntax[8], 0.16), (pal.syntax[6], 0.2)]),
        (0.1, &[(pal.syntax[6], 0.2), (pal.syntax[4], 0.08)]),
        (0.0, &[(pal.syntax[0], 0.06)]),
    ];
    for (i, (indent, parts)) in code.into_iter().enumerate() {
        let y = tab.bottom() + 5.0 * unit + i as f32 * pitch;
        let band = Rect::new(editor.x, y - 2.0 * unit, editor.w, bar + 4.0 * unit);
        let number = if i == 2 {
            p.rounded(band, 0.0, pal.text.alpha(0.025));
            pal.text_muted
        } else if i == 4 {
            p.rounded(band, 0.0, pal.git_added.alpha(0.16));
            let mark = Rect::new(gutter + 4.0 * unit, band.y, 1.0 * unit, band.h);
            p.rounded(mark, 0.0, pal.git_added);
            pal.text_dim
        } else {
            pal.text_dim
        };
        line(p, gutter, y, 3.0 * unit, number);
        let mut x = x0 + indent * room;
        for &(color, w) in parts {
            let w = (w * room).round();
            line(p, x, y, w, color);
            x += w + 2.0 * unit;
        }
    }
}

/// A small filled dot in a 17 pixel slot, aligned with the icons of navigation rows.
pub fn list_dot(ui: &mut Ui, color: Color) {
    ui.canvas(17.0, 20.0).paint(move |p| {
        p.rounded(Rect::new(5.0, 6.5, 7.0, 7.0), 3.5, color);
    });
}

/// A 6 pixel dot inside a tall slot, used before group headings.
pub fn heading_dot(ui: &mut Ui, color: Color) {
    ui.canvas(6.0, 18.0).paint(move |p| {
        p.rounded(Rect::new(0.0, 6.0, 6.0, 6.0), 3.0, color);
    });
}

/// The illustration on an empty view: a floating tile with `icon` in the accent color, a
/// soft halo, and two small cards drifting beside it.
pub fn empty_art(ui: &mut Ui, icon: IconName) {
    ui.canvas(268.0, 140.0).paint(move |p| {
        let t = *p.theme();
        let dark = t.is_dark();
        let (cx, cy) = (134.0_f32, 70.0_f32);
        let ink = t.accent;

        // Halo and orbit.
        let halo = if dark { 0.12 } else { 0.085 };
        p.rounded(
            Rect::new(cx - 60.0, cy - 60.0, 120.0, 120.0),
            60.0,
            ink.alpha(halo),
        );
        p.circle((cx, cy), 72.0, 1.0, t.border.alpha(0.85));

        // Scattered dots.
        for &(x, y, r, a) in &[
            (36.0, 40.0, 3.0, 0.38),
            (232.0, 32.0, 2.5, 0.3),
            (242.0, 112.0, 3.5, 0.34),
            (24.0, 106.0, 2.0, 0.3),
            (206.0, 22.0, 1.8, 0.25),
            (74.0, 132.0, 2.0, 0.3),
        ] {
            p.rounded(Rect::new(x - r, y - r, r * 2.0, r * 2.0), r, ink.alpha(a));
        }

        // A small card on the upper left with a check.
        let left = Rect::new(62.0, 26.0, 36.0, 36.0);
        p.rounded(
            Rect::new(left.x + 1.0, left.y + 3.0, left.w, left.h),
            11.0,
            t.shadow,
        );
        p.rounded(left, 11.0, t.border);
        p.rounded(left.inset(1.0, 1.0), 10.0, t.surface);
        p.icon(
            IconName::Check,
            Rect::new(left.x + 10.0, left.y + 10.0, 16.0, 16.0),
            ink,
        );

        // A small card on the lower right with three lines, like a note.
        let right = Rect::new(174.0, 82.0, 42.0, 38.0);
        p.rounded(
            Rect::new(right.x + 1.0, right.y + 3.0, right.w, right.h),
            11.0,
            t.shadow,
        );
        p.rounded(right, 11.0, t.border);
        p.rounded(right.inset(1.0, 1.0), 10.0, t.surface);
        for (i, width) in [22.0_f32, 16.0, 20.0].into_iter().enumerate() {
            let y = right.y + 10.0 + i as f32 * 7.0;
            p.rounded(
                Rect::new(right.x + 9.0, y, width, 3.0),
                1.5,
                t.muted_foreground.alpha(if i == 0 { 0.55 } else { 0.32 }),
            );
        }

        // The main tile.
        let tile = Rect::new(cx - 37.0, cy - 37.0, 74.0, 74.0);
        p.rounded(
            Rect::new(tile.x, tile.y + 6.0, tile.w, tile.h),
            23.0,
            t.shadow,
        );
        let top = ink.mix(Color::hex(0xFFFFFF), if dark { 0.14 } else { 0.16 });
        let bottom = ink.mix(Color::hex(0x000000), if dark { 0.1 } else { 0.08 });
        let stops = [ColorStop::new(top, 0.0), ColorStop::new(bottom, 1.0)];
        p.fill_gradient(tile, 23.0, GradientShape::Linear(150.0), &stops);
        p.rounded(
            Rect::new(tile.x + 12.0, tile.y + 6.0, tile.w - 24.0, 6.0),
            3.0,
            Color::hex(0xFFFFFF).alpha(0.16),
        );
        p.icon(
            icon,
            Rect::new(cx - 19.0, cy - 19.0, 38.0, 38.0),
            t.accent_foreground,
        );
    });
}

/// A round color swatch with an optional ring and check mark, used for project colors.
pub fn swatch(ui: &mut Ui, color: Color, selected: bool, label: &str) -> Response {
    ui.canvas(28.0, 28.0)
        .focusable()
        .keys(&[Key::Space, Key::Enter])
        .rounded(14.0)
        .aria_role(Role::RadioButton)
        .aria_label(label)
        .paint(move |p| {
            let t = *p.theme();
            let hovered = p.response().hovered() || p.response().focused();
            let center = (14.0, 14.0);
            if selected || hovered {
                let ring = if selected {
                    t.foreground
                } else {
                    t.border_strong
                };
                p.circle(center, 12.2, 1.6, ring);
            }
            p.rounded(Rect::new(4.0, 4.0, 20.0, 20.0), 10.0, color);
            if selected {
                let ink = if looks_dark(color) {
                    Color::hex(0xFFFFFF)
                } else {
                    Color::hex(0x1B1714)
                };
                p.icon(IconName::Check, Rect::new(8.5, 8.5, 11.0, 11.0), ink);
            }
        })
}

/// `true` when the color reads as dark and needs light ink on top of it.
fn looks_dark(color: Color) -> bool {
    0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b < 0.5
}

/// A tile previewing one curated style preset in the settings gallery.
pub fn preset_tile(
    ui: &mut Ui,
    preset: crate::settings::StylePreset,
    palette: crate::theme::Palette,
    name: &'static str,
    width: f32,
    height: f32,
    selected: bool,
) -> Response {
    ui.canvas(width, height)
        .focusable()
        .keys(&[Key::Space, Key::Enter])
        .rounded(6.0)
        .aria_role(Role::RadioButton)
        .aria_label(name)
        .paint(move |p| {
            let t = *p.theme();
            let hovered = p.response().hovered() || p.response().focused();
            let thumb_h = height - 24.0;
            let thumb = Rect::new(0.0, 0.0, width, thumb_h);
            let name_rect = Rect::new(0.0, thumb_h + 4.0, width, 20.0);
            if selected || hovered {
                let ink = if t.is_dark() {
                    Color::hex(0xFFFFFF)
                } else {
                    Color::hex(0x000000)
                };
                let group = t
                    .background
                    .mix(ink, if t.is_dark() { 0.035 } else { 0.03 });
                let ring = if selected {
                    crate::theme::accent_ink(&t)
                } else {
                    t.muted_foreground
                };
                p.rounded(thumb.inset(-2.5, -2.5), 8.5, ring);
                p.rounded(thumb.inset(-1.0, -1.0), 7.0, group);
            }
            p.rounded(thumb, 6.0, t.border);
            let inner = thumb.inset(1.0, 1.0);
            if let Some(spec) = crate::style::preset_spec(preset) {
                // Presets do not navigate, but the Board preset card previews the board.
                let page = if preset == crate::settings::StylePreset::Board {
                    crate::settings::Page::Board
                } else {
                    crate::settings::Page::List
                };
                mini_layout(
                    p,
                    &palette,
                    inner,
                    page,
                    spec.layout,
                    spec.skin,
                    spec.backdrop,
                );
            } else {
                mini_layout(
                    p,
                    &palette,
                    inner,
                    crate::settings::Page::List,
                    crate::settings::Layout::List,
                    crate::settings::UiSkin::Classic,
                    crate::settings::Backdrop::None,
                );
            }
            let font = Font::ui(12.0);
            let w = p.measure(font, name);
            let x = ((width - w) / 2.0).max(0.0);
            let color = if selected {
                t.foreground
            } else {
                t.muted_foreground
            };
            p.text(font, (x, name_rect.y + 2.0), name, color);
        })
}

/// A tile previewing one page layout for the layout picker.
pub fn layout_tile(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    layout: crate::settings::Layout,
    name: &'static str,
    width: f32,
    height: f32,
    selected: bool,
) -> Response {
    ui.canvas(width, height)
        .focusable()
        .keys(&[Key::Space, Key::Enter])
        .rounded(6.0)
        .aria_role(Role::RadioButton)
        .aria_label(name)
        .paint(move |p| {
            let t = *p.theme();
            let hovered = p.response().hovered() || p.response().focused();
            let thumb_h = height - 24.0;
            let thumb = Rect::new(0.0, 0.0, width, thumb_h);
            let name_rect = Rect::new(0.0, thumb_h + 4.0, width, 20.0);
            if selected || hovered {
                let ink = if t.is_dark() {
                    Color::hex(0xFFFFFF)
                } else {
                    Color::hex(0x000000)
                };
                let group = t
                    .background
                    .mix(ink, if t.is_dark() { 0.035 } else { 0.03 });
                let ring = if selected {
                    crate::theme::accent_ink(&t)
                } else {
                    t.muted_foreground
                };
                p.rounded(thumb.inset(-2.5, -2.5), 8.5, ring);
                p.rounded(thumb.inset(-1.0, -1.0), 7.0, group);
            }
            p.rounded(thumb, 6.0, t.border);
            mini_layout(
                p,
                &palette,
                thumb.inset(1.0, 1.0),
                crate::settings::Page::List,
                layout,
                crate::settings::UiSkin::Soft,
                crate::settings::Backdrop::None,
            );
            let font = Font::ui(12.0);
            let w = p.measure(font, name);
            let x = ((width - w) / 2.0).max(0.0);
            let color = if selected {
                t.foreground
            } else {
                t.muted_foreground
            };
            p.text(font, (x, name_rect.y + 2.0), name, color);
        })
}

/// Schematic miniature of a page/layout/skin combination used by preset and layout tiles.
#[allow(clippy::too_many_arguments)]
fn mini_layout(
    p: &mut cpui::Painter<'_>,
    pal: &crate::theme::Palette,
    rect: Rect,
    page: crate::settings::Page,
    layout: crate::settings::Layout,
    skin: crate::settings::UiSkin,
    backdrop: crate::settings::Backdrop,
) {
    use crate::settings::{Backdrop, Layout, Page, UiSkin};
    let unit = rect.h / 66.0;
    let bar = (2.0 * unit).max(1.2);
    let pad = (4.0 * unit).max(2.0);
    let rr = |r: f32| r.max(0.5);
    let line = |p: &mut cpui::Painter<'_>, x: f32, y: f32, w: f32, color: Color| {
        p.rounded(Rect::new(x, y, w, bar), bar * 0.5, color);
    };
    // Themed backgrounds for the new skins; Classic follows the palette directly.
    let paper = skin == UiSkin::Paper;
    let glass = matches!(skin, UiSkin::Glass | UiSkin::Nocturne);
    let soft = matches!(skin, UiSkin::Soft | UiSkin::DenseNight);
    let dark_skin = matches!(skin, UiSkin::DenseNight | UiSkin::Nocturne);
    let page_bg = pal.frame_bg;
    let panel = if glass {
        pal.card
            .mix(Color::hex(0xFFFFFF), if dark_skin { 0.08 } else { 0.35 })
    } else {
        pal.popup
    };
    let ink = pal.text;
    let dim = pal.text_dim;
    let accent = pal.accent;
    let accent_fill = pal.accent_fill;
    let muted = pal.group_bg;
    let radius = match skin {
        UiSkin::Paper => 1.2 * unit,
        UiSkin::DenseNight => 1.4 * unit,
        UiSkin::Glass | UiSkin::Nocturne => 4.2 * unit,
        UiSkin::Soft => 3.2 * unit,
        _ => 2.0 * unit,
    };

    p.rounded(rect, rr(radius), page_bg);
    if backdrop == Backdrop::SoftLight {
        let glow = accent.mix(Color::hex(0xFFFFFF), 0.5);
        p.fill_gradient(
            rect,
            rr(radius),
            GradientShape::Linear(150.0),
            &[
                ColorStop::new(page_bg, 0.0),
                ColorStop::new(glow.alpha(0.5), 1.0),
            ],
        );
    }

    let inner = rect.inset(pad * 0.6, pad * 0.6);
    match page {
        Page::List => match layout {
            Layout::List => {
                let side_w = inner.w * 0.3;
                let side = Rect::new(inner.x, inner.y, side_w, inner.h);
                p.rounded(
                    side,
                    rr(if glass { radius * 0.9 } else { 0.0 }),
                    if glass { panel.alpha(0.82) } else { muted },
                );
                for row in 0..5 {
                    let y = side.y + pad * 1.2 + row as f32 * (inner.h - pad * 2.0) / 6.0;
                    let w = side.w * if row == 1 { 0.64 } else { 0.5 };
                    line(
                        p,
                        side.x + pad * 0.8,
                        y,
                        w,
                        if row == 1 { accent } else { dim },
                    );
                }
                let list_x = side.right() + pad * 0.8;
                let list_w = inner.right() - list_x;
                let list = Rect::new(list_x, inner.y, list_w, inner.h);
                let card_bg = if soft {
                    pal.popup
                } else if paper {
                    Color::hex(0x000000).alpha(0.0)
                } else {
                    panel
                };
                if glass {
                    p.rounded(list, rr(radius), panel.alpha(0.85));
                }
                let rows = 5;
                for row in 0..rows {
                    let y = inner.y
                        + pad * 0.8
                        + row as f32 * (inner.h - pad * 1.6) / (rows as f32 + 0.6);
                    let row_rect = Rect::new(
                        list.x + pad * 0.5,
                        y,
                        list.w - pad,
                        (inner.h - pad * 1.6) / (rows as f32 + 1.0),
                    );
                    if glass {
                        p.rounded(
                            row_rect,
                            rr(if paper { 0.0 } else { 1.5 * unit }),
                            if row == 0 {
                                accent.alpha(0.2)
                            } else {
                                pal.popup.alpha(0.85)
                            },
                        );
                    } else if row == 0 {
                        p.rounded(row_rect, rr(1.2 * unit), accent.alpha(0.14));
                    } else if soft && !paper {
                        p.rounded(row_rect, rr(1.4 * unit), card_bg);
                    }
                    if paper && row > 0 {
                        p.rounded(
                            Rect::new(row_rect.x, row_rect.y - bar, row_rect.w, bar * 0.5),
                            0.0,
                            dim.alpha(0.35),
                        );
                    }
                    let dot_c = if row == 0 { accent } else { dim };
                    p.circle(
                        (row_rect.x + pad * 0.7, row_rect.y + row_rect.h * 0.42),
                        bar * 0.9,
                        bar * 0.5,
                        dot_c,
                    );
                    line(
                        p,
                        row_rect.x + pad * 1.8,
                        row_rect.y + row_rect.h * 0.38,
                        row_rect.w * (0.55 - (row % 3) as f32 * 0.07),
                        ink.alpha(if row == 0 { 0.85 } else { 0.55 }),
                    );
                }
            }
            Layout::Bento => {
                let gap = pad * 0.8;
                let col_w = [0.22_f32, 0.78];
                let mut x = inner.x;
                for (index, frac) in col_w.iter().enumerate() {
                    let w = inner.w * frac - if index < 1 { gap } else { 0.0 };
                    let isl = Rect::new(x, inner.y, w, inner.h);
                    p.rounded(
                        isl,
                        rr(radius),
                        panel.alpha(if glass { 0.82 } else { 0.94 }),
                    );
                    if index == 0 {
                        for row in 0..5 {
                            let y = isl.y + pad + row as f32 * (isl.h - pad * 2.0) / 6.0;
                            let r = Rect::new(isl.x + pad * 0.5, y, isl.w - pad, bar * 2.0);
                            if row == 1 {
                                p.rounded(r, rr(bar * 1.2), accent);
                            }
                            line(
                                p,
                                r.x + pad * 0.4,
                                y + bar * 0.5,
                                r.w * 0.55,
                                if row == 1 {
                                    if pal.dark {
                                        pal.popup
                                    } else {
                                        Color::hex(0xFFFFFF)
                                    }
                                } else {
                                    dim
                                },
                            );
                        }
                    } else {
                        line(p, isl.x + pad, isl.y + pad, isl.w * 0.28, ink.alpha(0.85));
                        for row in 0..4 {
                            let y = isl.y + pad * 2.6 + row as f32 * (isl.h - pad * 3.0) / 4.4;
                            let card = Rect::new(isl.x + pad * 0.5, y, isl.w - pad, bar * 3.0);
                            p.rounded(
                                card,
                                rr(1.4 * unit),
                                if row == 0 {
                                    accent.alpha(0.16)
                                } else {
                                    pal.popup.alpha(0.9)
                                },
                            );
                            p.circle(
                                (card.x + pad * 0.7, card.y + card.h * 0.5),
                                bar * 0.9,
                                bar * 0.55,
                                accent,
                            );
                            line(
                                p,
                                card.x + pad * 1.8,
                                card.y + card.h * 0.5 - bar * 0.5,
                                card.w * 0.5,
                                ink.alpha(0.72),
                            );
                        }
                    }
                    x += w + gap;
                }
            }
        },
        Page::Board => {
            let gap = pad * 0.8;
            let col_w = (inner.w - gap * 2.0) * 0.74 / 3.0;
            let tints = [
                muted,
                accent.alpha(if pal.dark { 0.28 } else { 0.2 }),
                pal.git_added.alpha(if pal.dark { 0.22 } else { 0.16 }),
            ];
            for col in 0..3 {
                let x = inner.x + col as f32 * (col_w + gap);
                let column = Rect::new(x, inner.y, col_w, inner.h);
                p.rounded(column, rr(radius), tints[col]);
                p.circle(
                    (x + pad * 1.2, inner.y + pad * 1.2),
                    bar * 0.8,
                    bar * 0.5,
                    if col == 1 {
                        accent
                    } else if col == 2 {
                        pal.git_added
                    } else {
                        dim
                    },
                );
                let cards = if col == 0 {
                    3
                } else if col == 1 {
                    2
                } else {
                    1
                };
                for row in 0..cards {
                    let y = inner.y + pad * 2.6 + row as f32 * (inner.h - pad * 3.0) / 3.6;
                    let card = Rect::new(
                        x + pad * 0.45,
                        y,
                        col_w - pad * 0.9,
                        (inner.h - pad * 2.6) * 0.24,
                    );
                    p.rounded(card, rr(1.5 * unit), pal.popup);
                    line(
                        p,
                        card.x + pad * 0.6,
                        card.y + pad * 0.7,
                        card.w * 0.62,
                        ink.alpha(0.75),
                    );
                    line(
                        p,
                        card.x + pad * 0.6,
                        card.y + pad * 1.9,
                        card.w * 0.42,
                        dim,
                    );
                    p.rounded(
                        Rect::new(
                            card.x + pad * 0.6,
                            card.y + pad * 2.9,
                            card.w * 0.24,
                            bar * 1.4,
                        ),
                        rr(bar),
                        if col == 0 {
                            accent.alpha(0.3)
                        } else {
                            accent_fill.alpha(0.8)
                        },
                    );
                }
            }
            let rail_x = inner.x + 3.0 * col_w + 2.0 * gap + gap;
            let rail = Rect::new(rail_x, inner.y, inner.right() - rail_x, inner.h * 0.55);
            p.rounded(rail, rr(radius), panel);
            p.circle(
                (rail.x + rail.w * 0.3, rail.y + rail.h * 0.48),
                rail.h * 0.24,
                rail.h * 0.08,
                accent.alpha(0.24),
            );
            p.rounded(
                Rect::new(
                    rail.x + rail.w * 0.56,
                    rail.y + rail.h * 0.35,
                    rail.w * 0.3,
                    bar,
                ),
                rr(bar),
                ink.alpha(0.7),
            );
            p.rounded(
                Rect::new(
                    rail.x + rail.w * 0.56,
                    rail.y + rail.h * 0.56,
                    rail.w * 0.24,
                    bar,
                ),
                rr(bar),
                dim,
            );
        }
    }
}
