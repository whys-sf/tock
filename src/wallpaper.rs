//! Antigravity-style animated wallpapers rendered on the CPU behind the main view.
//! Every scene is deterministic from time so a theme needs no image assets.

use std::f32::consts::TAU;

use cpui::{Color, ColorStop, FillRule, GradientShape, Painter, Path, Rect, StrokeStyle};

use crate::theme_pack::{Scene, ThemePack, ThemePalette};

const WHITE: Color = Color::hex(0xFFFFFF);

fn hash(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    (x & 0x00FF_FFFF) as f32 / 16_777_215.0
}

fn cyl(phase: f32) -> f32 {
    phase.rem_euclid(1.0)
}

fn glow(p: &mut Painter<'_>, cx: f32, cy: f32, radius: f32, color: Color, alpha: f32) {
    if radius <= 1.0 || alpha <= 0.0 {
        return;
    }
    let rect = Rect::new(cx - radius, cy - radius, radius * 2.0, radius * 2.0);
    p.fill_gradient(
        rect,
        radius,
        GradientShape::Radial,
        &[
            ColorStop::new(color.alpha(alpha), 0.0),
            ColorStop::new(color.alpha(alpha * 0.35), 0.55),
            ColorStop::new(color.alpha(0.0), 1.0),
        ],
    );
}

fn polygon(p: &mut Painter<'_>, points: &[(f32, f32)], color: Color) {
    if points.len() < 3 {
        return;
    }
    let mut path = Path::new();
    path.move_to(points[0].0, points[0].1);
    for &(x, y) in &points[1..] {
        path.line_to(x, y);
    }
    path.close();
    p.fill_path(&path, FillRule::NonZero, color);
}

fn petal(p: &mut Painter<'_>, x: f32, y: f32, size: f32, spin: f32, color: Color) {
    // Two overlapping small ovals read as a soft petal without rotation transforms.
    let wobble = (spin * TAU).sin();
    p.rounded(
        Rect::new(x - size, y - size * 0.36, size * 1.8, size * 0.72),
        size * 0.36,
        color,
    );
    p.rounded(
        Rect::new(
            x - size * 0.55 + wobble * size * 0.4,
            y - size * 0.55,
            size * 0.9,
            size * 0.9,
        ),
        size * 0.45,
        color.alpha(0.75),
    );
}

struct SceneCtx<'p, 'a> {
    p: &'a mut Painter<'p>,
    rect: Rect,
    pal: &'a ThemePalette,
    dark: bool,
    density: f32,
    speed: f32,
    time: f32,
}

impl SceneCtx<'_, '_> {
    fn bg(&self) -> Color {
        self.pal.background_color()
    }
    fn surface(&self) -> Color {
        self.pal.surface_color()
    }
    fn fg(&self) -> Color {
        self.pal.foreground_color()
    }
    fn accent(&self) -> Color {
        self.pal.accent_color()
    }
    fn accent_fill(&self) -> Color {
        self.pal.accent_fill_color()
    }
    fn warning(&self) -> Color {
        self.pal.warning_color()
    }
    fn danger(&self) -> Color {
        self.pal.danger_color()
    }
    fn success(&self) -> Color {
        self.pal.success_color()
    }
    fn count(&self, base: usize) -> usize {
        ((base as f32 * self.density) as usize).clamp(2, base * 2)
    }
    fn x(&self, t: f32) -> f32 {
        self.rect.x + t * self.rect.w
    }
    fn y(&self, t: f32) -> f32 {
        self.rect.y + t * self.rect.h
    }
}

fn sky(ctx: &mut SceneCtx<'_, '_>, top: Color, bottom: Color) {
    let rect = ctx.rect;
    ctx.p.fill_gradient(
        rect,
        0.0,
        GradientShape::Linear(165.0),
        &[ColorStop::new(top, 0.0), ColorStop::new(bottom, 1.0)],
    );
}

fn paint_rain_lantern(ctx: &mut SceneCtx<'_, '_>) {
    let bg = ctx.bg();
    let surface = ctx.surface();
    let fg = ctx.fg();
    let accent = ctx.accent();
    let warning = ctx.warning();
    let t = ctx.time * ctx.speed;
    sky(ctx, bg.mix(surface, 0.35), bg.mix(ctx.danger(), 0.08));
    // Soft shrine silhouette and path.
    let silhouette = bg.mix(fg, 0.14);
    let (x, y, w, h) = (ctx.rect.x, ctx.rect.y, ctx.rect.w, ctx.rect.h);
    // Torii gate on the left.
    let gx = x + w * 0.10;
    let gy = y + h * 0.58;
    let gw = w * 0.18;
    let gh = h * 0.26;
    let post = (gw * 0.09).max(5.0);
    ctx.p.rounded(
        Rect::new(gx, gy, post, gh),
        post * 0.2,
        silhouette.alpha(0.55),
    );
    ctx.p.rounded(
        Rect::new(gx + gw - post, gy, post, gh),
        post * 0.2,
        silhouette.alpha(0.55),
    );
    ctx.p.rounded(
        Rect::new(gx - gw * 0.12, gy - h * 0.025, gw * 1.24, post * 0.6),
        post * 0.3,
        silhouette.alpha(0.6),
    );
    ctx.p.rounded(
        Rect::new(gx - gw * 0.05, gy + gh * 0.18, gw * 1.1, post * 0.42),
        post * 0.2,
        silhouette.alpha(0.5),
    );
    // Lanterns.
    let lanterns = [(0.26, 0.22, 0.14), (0.76, 0.18, 0.16), (0.90, 0.52, 0.11)];
    for (index, (lx, ly, size)) in lanterns.iter().enumerate() {
        let flicker = 0.88 + 0.12 * (t * 2.3 + index as f32 * 1.7).sin();
        let (cx, cy, r) = (ctx.x(*lx), ctx.y(*ly), w * *size * 0.72 * flicker);
        glow(ctx.p, cx, cy, r * 2.7, warning, 0.26 * flicker);
        let body_w = w * *size * 0.42;
        let body_h = body_w * 1.35;
        ctx.p
            .line((cx, y), (cx, cy - body_h * 0.55), 1.2, fg.alpha(0.28));
        ctx.p.rounded(
            Rect::new(
                cx - body_w * 0.55,
                cy - body_h * 0.55,
                body_w * 1.1,
                body_h * 1.1,
            ),
            body_w * 0.42,
            warning.alpha(0.75 * flicker),
        );
        ctx.p.rounded(
            Rect::new(
                cx - body_w * 0.34,
                cy - body_h * 0.4,
                body_w * 0.5,
                body_h * 0.8,
            ),
            body_w * 0.25,
            Color::hex(0xFFF1C7).alpha(0.65),
        );
        ctx.p.rounded(
            Rect::new(
                cx - body_w * 0.45,
                cy - body_h * 0.62,
                body_w * 0.9,
                body_h * 0.12,
            ),
            body_w * 0.06,
            silhouette.alpha(0.9),
        );
        ctx.p.rounded(
            Rect::new(
                cx - body_w * 0.45,
                cy + body_h * 0.5,
                body_w * 0.9,
                body_h * 0.12,
            ),
            body_w * 0.06,
            silhouette.alpha(0.9),
        );
        ctx.p.line(
            (cx, cy + body_h * 0.62),
            (cx, cy + body_h * 1.0),
            1.4,
            accent.alpha(0.6),
        );
    }
    // Falling rain.
    let rain = ctx.count(64);
    for i in 0..rain {
        let rx = hash(i as u32 * 3 + 1) * w;
        let speed = 0.45 + hash(i as u32 * 5 + 2) * 0.35;
        let ry = cyl(hash(i as u32 * 7 + 3) + t * speed * 0.38) * (h + 40.0) - 20.0;
        let length = h * (0.035 + hash(i as u32 * 11 + 4) * 0.05);
        ctx.p.line(
            (x + rx, y + ry),
            (x + rx - length * 0.22, y + ry + length),
            1.1,
            fg.alpha(0.10 + hash(i as u32 + 9) * 0.12),
        );
    }
    // Puddle ripples.
    let ripples = ctx.count(14);
    for i in 0..ripples {
        let phase = cyl(hash(i as u32 * 13 + 5) + t * 0.16);
        let cx = x + hash(i as u32 * 17 + 6) * w;
        let cy = y + h * (0.82 + hash(i as u32 * 19 + 7) * 0.13);
        let radius = 6.0 + phase * 34.0;
        ctx.p
            .circle((cx, cy), radius, 1.2, accent.alpha((1.0 - phase) * 0.22));
    }
    // Drifting sakura petals.
    let petals = ctx.count(20);
    for i in 0..petals {
        let phase = cyl(hash(i as u32 * 23 + 8) + t * (0.045 + hash(i as u32 + 3) * 0.035));
        let sway = (t * 0.7 + i as f32 * 1.3).sin() * w * 0.025;
        let px = x + cyl(hash(i as u32 * 29 + 9) + phase * 0.25) * w + sway;
        let py = y + phase * (h + 30.0) - 15.0;
        let size = 3.0 + hash(i as u32 * 31 + 10) * 3.4;
        let color = accent
            .mix(Color::hex(0xFFC7D9), 0.55)
            .mix(WHITE, 0.2)
            .alpha(0.55);
        petal(ctx.p, px, py, size, phase * 3.0 + i as f32, color);
    }
}

fn paint_sakura(ctx: &mut SceneCtx<'_, '_>) {
    let bg = ctx.bg();
    let fg = ctx.fg();
    let accent = ctx.accent();
    let accent_fill = ctx.accent_fill();
    let warning = ctx.warning();
    let t = ctx.time * ctx.speed;
    sky(ctx, bg, bg.mix(accent_fill, 0.14));
    // Sun or moon glow in the upper right.
    let sx = ctx.x(0.82);
    let sy = ctx.y(0.22);
    let sun = if ctx.dark {
        accent.mix(WHITE, 0.35)
    } else {
        warning.mix(WHITE, 0.25)
    };
    glow(ctx.p, sx, sy, ctx.rect.w * 0.34, sun, 0.32);
    glow(ctx.p, sx, sy, ctx.rect.w * 0.11, sun, 0.5);
    // Branches reaching in from the upper left.
    let branch = fg.alpha(0.26);
    let (x, y, w, h) = (ctx.rect.x, ctx.rect.y, ctx.rect.w, ctx.rect.h);
    let mut path = Path::new();
    path.move_to(x, y + h * 0.08);
    path.cubic_to(
        x + w * 0.12,
        y + h * 0.12,
        x + w * 0.18,
        y + h * 0.22,
        x + w * 0.34,
        y + h * 0.25,
    );
    ctx.p.stroke_path(&path, StrokeStyle::new(5.0), branch);
    let mut twig = Path::new();
    twig.move_to(x + w * 0.19, y + h * 0.17);
    twig.cubic_to(
        x + w * 0.24,
        y + h * 0.10,
        x + w * 0.31,
        y + h * 0.12,
        x + w * 0.37,
        y + h * 0.09,
    );
    ctx.p.stroke_path(&twig, StrokeStyle::new(3.0), branch);
    let blossom_spots = [
        (0.07, 0.12),
        (0.13, 0.16),
        (0.20, 0.22),
        (0.27, 0.24),
        (0.34, 0.24),
        (0.25, 0.12),
        (0.31, 0.11),
        (0.37, 0.09),
        (0.16, 0.26),
        (0.41, 0.30),
    ];
    for (i, (bx, by)) in blossom_spots.iter().enumerate() {
        let cx = ctx.x(*bx);
        let cy = ctx.y(*by);
        let r = 4.2 + hash(i as u32 + 5) * 2.6;
        let tint = accent_fill
            .mix(accent, hash(i as u32 + 8) * 0.5)
            .mix(WHITE, 0.18);
        for petal_index in 0..5 {
            let angle = petal_index as f32 / 5.0 * TAU + i as f32 * 0.4;
            ctx.p.rounded(
                Rect::new(
                    cx + angle.cos() * r * 0.62 - r * 0.45,
                    cy + angle.sin() * r * 0.62 - r * 0.45,
                    r * 0.9,
                    r * 0.9,
                ),
                r * 0.45,
                tint.alpha(0.45),
            );
        }
        ctx.p.rounded(
            Rect::new(cx - r * 0.24, cy - r * 0.24, r * 0.48, r * 0.48),
            r * 0.24,
            warning.mix(WHITE, 0.4).alpha(0.6),
        );
    }
    // Falling petals.
    let petals = ctx.count(44);
    for i in 0..petals {
        let phase = cyl(hash(i as u32 * 7 + 3) + t * (0.035 + hash(i as u32 + 4) * 0.03));
        let sway = (t * 0.6 + i as f32 * 1.1).sin() * w * 0.04;
        let px = x + cyl(hash(i as u32 * 11 + 5) + phase * 0.2) * w + sway;
        let py = y + phase * (h + 24.0) - 12.0;
        let size = 3.2 + hash(i as u32 * 13 + 6) * 4.0;
        let color = accent_fill
            .mix(accent, hash(i as u32 + 7))
            .mix(WHITE, 0.25)
            .alpha(0.55);
        petal(ctx.p, px, py, size, phase * 2.4 + i as f32, color);
    }
}

fn paint_biolume(ctx: &mut SceneCtx<'_, '_>) {
    let bg = ctx.bg();
    let surface = ctx.surface();
    let fg = ctx.fg();
    let accent = ctx.accent();
    let accent_fill = ctx.accent_fill();
    let t = ctx.time * ctx.speed;
    sky(ctx, bg, bg.mix(surface, 0.55));
    let (x, y, w, h) = (ctx.rect.x, ctx.rect.y, ctx.rect.w, ctx.rect.h);
    // Caustic light rays descending from the surface.
    for i in 0..5 {
        let offset = (i as f32 + 0.3) / 5.0;
        let sway = (t * 0.25 + i as f32).sin() * w * 0.05;
        let top_x = x + w * (offset * 0.9 + 0.05) + sway;
        let width = w * (0.05 + hash(i as u32 + 4) * 0.05);
        polygon(
            ctx.p,
            &[
                (top_x, y),
                (top_x + width, y),
                (top_x - w * 0.12 + width * 1.8, y + h),
                (top_x - w * 0.18, y + h),
            ],
            accent.alpha(0.055),
        );
    }
    // Jellyfish drifting upward.
    let jellies = ctx.count(5);
    for i in 0..jellies {
        let phase = cyl(hash(i as u32 * 7 + 1) + t * 0.015);
        let cx = x + cyl(hash(i as u32 * 11 + 2) + (t * 0.03 + i as f32 * 0.2).sin() * 0.02) * w;
        let cy = y + (1.0 - phase) * (h * 0.8) + h * 0.12;
        let scale = 0.65 + hash(i as u32 * 13 + 3) * 0.7;
        let size = w * 0.045 * scale;
        let pulse = 1.0 + 0.08 * (t * 1.8 + i as f32).sin();
        let tint = if i % 2 == 0 {
            accent
        } else {
            accent_fill.mix(WHITE, 0.35)
        };
        glow(ctx.p, cx, cy, size * 3.0, tint, 0.26);
        ctx.p.rounded(
            Rect::new(
                cx - size * pulse,
                cy - size * 0.8,
                size * 2.0 * pulse,
                size * 1.45,
            ),
            size,
            tint.alpha(0.5),
        );
        ctx.p.rounded(
            Rect::new(
                cx - size * 0.55 * pulse,
                cy - size * 0.62,
                size * 0.9 * pulse,
                size * 0.55,
            ),
            size * 0.3,
            WHITE.alpha(0.22),
        );
        for tentacle in 0..4 {
            let tx = cx + (tentacle as f32 - 1.5) * size * 0.42;
            let sway = (t * 1.3 + i as f32 + tentacle as f32).sin() * size * 0.25;
            let mut path = Path::new();
            path.move_to(tx, cy + size * 0.55);
            path.cubic_to(
                tx + sway,
                cy + size * 1.4,
                tx - sway,
                cy + size * 2.1,
                tx + sway * 0.6,
                cy + size * 2.9,
            );
            ctx.p
                .stroke_path(&path, StrokeStyle::new(1.6), tint.alpha(0.35));
        }
    }
    // Bubbles and marine snow.
    let bubbles = ctx.count(24);
    for i in 0..bubbles {
        let phase = cyl(hash(i as u32 * 17 + 4) + t * (0.035 + hash(i as u32 + 5) * 0.03));
        let bx = x + hash(i as u32 * 19 + 6) * w + (t * 0.5 + i as f32).sin() * 6.0;
        let by = y + h - phase * (h + 16.0) + 8.0;
        let radius = 1.6 + hash(i as u32 * 23 + 7) * 3.4;
        ctx.p.circle((bx, by), radius, 1.1, fg.alpha(0.16));
        ctx.p
            .circle((bx, by), (radius * 0.45).max(0.7), 0.8, WHITE.alpha(0.22));
    }
    let snow = ctx.count(46);
    for i in 0..snow {
        let sx = x + hash(i as u32 * 29 + 8) * w;
        let sy = y + cyl(hash(i as u32 * 31 + 9) + t * 0.01) * h;
        ctx.p.rounded(
            Rect::new(sx, sy, 1.6, 1.6),
            0.8,
            fg.alpha(0.12 + hash(i as u32 + 11) * 0.16),
        );
    }
}

fn paint_greenhouse(ctx: &mut SceneCtx<'_, '_>) {
    let bg = ctx.bg();
    let fg = ctx.fg();
    let accent = ctx.accent();
    let accent_fill = ctx.accent_fill();
    let warning = ctx.warning();
    let t = ctx.time * ctx.speed;
    let (x, y, w, h) = (ctx.rect.x, ctx.rect.y, ctx.rect.w, ctx.rect.h);
    sky(
        ctx,
        bg,
        bg.mix(accent_fill, if ctx.dark { 0.22 } else { 0.16 }),
    );
    // Sun by day, moon by night.
    let (cx, cy) = (ctx.x(0.82), ctx.y(0.22));
    let orb = if ctx.dark {
        accent.mix(WHITE, 0.45)
    } else {
        warning.mix(WHITE, 0.35)
    };
    glow(ctx.p, cx, cy, w * 0.28, orb, 0.26);
    glow(ctx.p, cx, cy, w * 0.08, orb, 0.55);
    // Drifting clouds built from soft rounded puffs.
    let clouds = ctx.count(6);
    let cloud_color = if ctx.dark {
        fg.alpha(0.07)
    } else {
        WHITE.alpha(0.38)
    };
    for i in 0..clouds {
        let drift = t * (0.012 + hash(i as u32 + 3) * 0.008);
        let cloud_x = x + (cyl(hash(i as u32 * 7 + 2) + drift) * 1.25 - 0.15) * w;
        let cloud_y = y + h * (0.10 + hash(i as u32 * 11 + 4) * 0.36);
        let size = w * (0.07 + hash(i as u32 * 13 + 5) * 0.06);
        ctx.p.rounded(
            Rect::new(cloud_x, cloud_y, size * 2.4, size * 0.62),
            size * 0.31,
            cloud_color,
        );
        ctx.p.rounded(
            Rect::new(
                cloud_x + size * 0.35,
                cloud_y - size * 0.36,
                size * 1.2,
                size * 0.8,
            ),
            size * 0.4,
            cloud_color,
        );
        ctx.p.rounded(
            Rect::new(
                cloud_x + size * 1.2,
                cloud_y - size * 0.16,
                size * 1.0,
                size * 0.6,
            ),
            size * 0.3,
            cloud_color,
        );
    }
    // Distant floating hills.
    let hill = bg.mix(accent_fill, if ctx.dark { 0.20 } else { 0.24 });
    polygon(
        ctx.p,
        &[
            (x, y + h * 0.84),
            (x + w * 0.16, y + h * 0.72),
            (x + w * 0.32, y + h * 0.80),
            (x + w * 0.50, y + h * 0.66),
            (x + w * 0.70, y + h * 0.78),
            (x + w * 0.86, y + h * 0.70),
            (x + w, y + h * 0.80),
            (x + w, y + h),
            (x, y + h),
        ],
        hill.alpha(0.55),
    );
    // Glasshouse silhouette on the hill.
    let gx = x + w * 0.56;
    let gy = y + h * 0.66;
    let gw = w * 0.22;
    let gh = h * 0.23;
    let glass = bg.mix(accent, if ctx.dark { 0.28 } else { 0.18 });
    ctx.p
        .rounded(Rect::new(gx, gy, gw, gh), gw * 0.08, glass.alpha(0.6));
    let mut dome = Path::new();
    dome.move_to(gx, gy + gh * 0.28);
    dome.cubic_to(
        gx,
        gy - gh * 0.42,
        gx + gw,
        gy - gh * 0.42,
        gx + gw,
        gy + gh * 0.28,
    );
    dome.close();
    ctx.p.fill_path(&dome, FillRule::NonZero, glass.alpha(0.6));
    let frame = fg.alpha(0.30);
    ctx.p.line(
        (gx + gw * 0.5, gy - gh * 0.22),
        (gx + gw * 0.5, gy + gh),
        1.6,
        frame,
    );
    ctx.p.line(
        (gx + gw * 0.24, gy - gh * 0.05),
        (gx + gw * 0.24, gy + gh),
        1.2,
        frame,
    );
    ctx.p.line(
        (gx + gw * 0.76, gy - gh * 0.05),
        (gx + gw * 0.76, gy + gh),
        1.2,
        frame,
    );
    ctx.p
        .line((gx, gy + gh * 0.28), (gx + gw, gy + gh * 0.28), 1.4, frame);
    // Little plants inside.
    for (i, px) in [0.18_f32, 0.42, 0.66].iter().enumerate() {
        let stem_x = gx + gw * px;
        let stem_y = gy + gh * 0.82;
        ctx.p.line(
            (stem_x, stem_y),
            (stem_x + 2.0, stem_y - gh * 0.26),
            1.3,
            ctx.success().alpha(0.55),
        );
        ctx.p.rounded(
            Rect::new(stem_x - 4.0 + i as f32, stem_y - gh * 0.28, 9.0, 5.0),
            2.5,
            ctx.success().alpha(0.5),
        );
    }
    // Fireflies at night / pollen by day.
    let flies = ctx.count(34);
    for i in 0..flies {
        let fx = x + cyl(hash(i as u32 * 17 + 6) + t * (0.02 + hash(i as u32 + 2) * 0.02)) * w;
        let fy = y + h * (0.42 + hash(i as u32 * 19 + 7) * 0.52) + (t + i as f32).sin() * h * 0.035;
        let pulse = 0.35 + 0.65 * ((t * 1.6 + i as f32 * 1.7).sin() * 0.5 + 0.5);
        let color = if ctx.dark {
            warning.mix(accent, hash(i as u32 + 4) * 0.5)
        } else {
            accent_fill.mix(WHITE, 0.35)
        };
        let radius = 1.4 + hash(i as u32 * 23 + 8) * 1.6;
        glow(
            ctx.p,
            fx,
            fy,
            radius * 5.0,
            color,
            if ctx.dark { 0.35 * pulse } else { 0.16 * pulse },
        );
        ctx.p.rounded(
            Rect::new(fx - radius, fy - radius, radius * 2.0, radius * 2.0),
            radius,
            color.alpha((if ctx.dark { 0.85 } else { 0.5 }) * pulse),
        );
    }
}

fn paint_aurora(ctx: &mut SceneCtx<'_, '_>) {
    let bg = ctx.bg();
    let surface = ctx.surface();
    let fg = ctx.fg();
    let accent = ctx.accent();
    let success = ctx.success();
    let warning = ctx.warning();
    let t = ctx.time * ctx.speed;
    sky(ctx, bg, bg.mix(surface, 0.5));
    let (x, y, w, h) = (ctx.rect.x, ctx.rect.y, ctx.rect.w, ctx.rect.h);
    // Stars.
    let stars = ctx.count(86);
    for i in 0..stars {
        let sx = x + hash(i as u32 * 3 + 1) * w;
        let sy = y + hash(i as u32 * 5 + 2) * h * 0.68;
        let twinkle = 0.45 + 0.55 * (t * (0.8 + hash(i as u32 + 4)) + i as f32).sin().abs();
        let size = 1.0 + hash(i as u32 * 7 + 3) * 1.7;
        ctx.p.rounded(
            Rect::new(sx, sy, size, size),
            size * 0.5,
            fg.alpha(0.2 + 0.5 * twinkle),
        );
    }
    // Aurora ribbons made from overlapping translucent vertical strokes.
    let bands = 4;
    let columns = 26;
    for band in 0..bands {
        let phase = band as f32 * 1.7;
        let base_y = 0.18 + band as f32 * 0.06;
        let tint_a = accent.mix(success, (band as f32 / bands as f32 + 0.2) % 1.0);
        let tint_b = success.mix(warning, band as f32 * 0.25);
        for col in 0..columns {
            let fx = col as f32 / (columns - 1) as f32;
            let wave =
                (fx * 5.5 + t * 0.5 + phase).sin() * 0.055 + (fx * 2.2 - t * 0.3).sin() * 0.03;
            let cx = x + fx * w;
            let cy = y + (base_y + wave) * h;
            let height = h * (0.24 + 0.09 * (fx * 3.0 + phase).sin());
            let width = w / columns as f32 * 1.5;
            let color = tint_a.mix(tint_b, fx);
            let strength = (fx * 3.0 + t * 0.4 + phase).sin() * 0.5 + 0.5;
            let alpha = if ctx.dark {
                0.05 + 0.12 * strength
            } else {
                0.035 + 0.07 * strength
            };
            ctx.p.fill_gradient(
                Rect::new(cx - width * 0.5, cy - height * 0.5, width, height),
                width * 0.45,
                GradientShape::Linear(180.0),
                &[
                    ColorStop::new(color.alpha(0.0), 0.0),
                    ColorStop::new(color.alpha(alpha), 0.5),
                    ColorStop::new(color.alpha(0.0), 1.0),
                ],
            );
        }
    }
    // Snowy hills and drifting snow.
    let hill = bg.mix(fg, if ctx.dark { 0.18 } else { 0.30 });
    polygon(
        ctx.p,
        &[
            (x, y + h * 0.86),
            (x + w * 0.22, y + h * 0.74),
            (x + w * 0.42, y + h * 0.83),
            (x + w * 0.64, y + h * 0.70),
            (x + w * 0.82, y + h * 0.80),
            (x + w, y + h * 0.74),
            (x + w, y + h),
            (x, y + h),
        ],
        hill.alpha(0.6),
    );
    let flakes = ctx.count(52);
    for i in 0..flakes {
        let phase = cyl(hash(i as u32 * 11 + 4) + t * (0.025 + hash(i as u32 + 5) * 0.02));
        let sway = (t * 0.8 + i as f32).sin() * w * 0.02;
        let sx = x + hash(i as u32 * 13 + 6) * w + sway;
        let sy = y + phase * (h + 14.0) - 7.0;
        let size = 1.4 + hash(i as u32 * 17 + 7) * 2.4;
        ctx.p.rounded(
            Rect::new(sx, sy, size, size),
            size * 0.5,
            fg.alpha(0.2 + hash(i as u32 + 8) * 0.22),
        );
    }
}

fn paint_embers(ctx: &mut SceneCtx<'_, '_>) {
    let bg = ctx.bg();
    let surface = ctx.surface();
    let fg = ctx.fg();
    let accent = ctx.accent();
    let accent_fill = ctx.accent_fill();
    let warning = ctx.warning();
    let t = ctx.time * ctx.speed;
    let (x, y, w, h) = (ctx.rect.x, ctx.rect.y, ctx.rect.w, ctx.rect.h);
    sky(ctx, bg, bg.mix(surface, 0.55).mix(accent_fill, 0.10));
    // Setting sun glow low on the left.
    glow(
        ctx.p,
        ctx.x(0.24),
        ctx.y(0.70),
        w * 0.42,
        accent,
        if ctx.dark { 0.30 } else { 0.24 },
    );
    glow(
        ctx.p,
        ctx.x(0.24),
        ctx.y(0.70),
        w * 0.13,
        warning.mix(WHITE, 0.35),
        0.55,
    );
    // Layered hills.
    let far = bg.mix(accent_fill, if ctx.dark { 0.26 } else { 0.22 });
    let near = bg.mix(fg, if ctx.dark { 0.18 } else { 0.28 });
    polygon(
        ctx.p,
        &[
            (x, y + h * 0.72),
            (x + w * 0.20, y + h * 0.58),
            (x + w * 0.40, y + h * 0.68),
            (x + w * 0.62, y + h * 0.52),
            (x + w * 0.82, y + h * 0.64),
            (x + w, y + h * 0.56),
            (x + w, y + h),
            (x, y + h),
        ],
        far.alpha(0.5),
    );
    polygon(
        ctx.p,
        &[
            (x, y + h * 0.86),
            (x + w * 0.25, y + h * 0.76),
            (x + w * 0.50, y + h * 0.84),
            (x + w * 0.72, y + h * 0.74),
            (x + w, y + h * 0.82),
            (x + w, y + h),
            (x, y + h),
        ],
        near.alpha(0.68),
    );
    // Smoke drifts.
    for i in 0..4 {
        let phase = cyl(t * 0.02 + i as f32 * 0.25);
        let cx = x + cyl(hash(i as u32 * 7 + 1) + phase * 0.4) * w;
        let cy = y + h * (0.62 - phase * 0.3);
        ctx.p.rounded(
            Rect::new(cx, cy, w * 0.16, h * 0.04),
            h * 0.02,
            fg.alpha(0.05),
        );
    }
    // Rising embers.
    let embers = ctx.count(58);
    for i in 0..embers {
        let speed = 0.035 + hash(i as u32 * 3 + 2) * 0.04;
        let phase = cyl(hash(i as u32 * 5 + 3) + t * speed);
        let flicker = ((t * 3.2 + i as f32 * 1.3).sin() * 0.5 + 0.5).powi(2);
        let sway = (t * 0.9 + i as f32 * 0.7).sin() * w * 0.035;
        let ex = x + hash(i as u32 * 7 + 4) * w + sway;
        let ey = y + h - phase * (h * 0.92) + h * 0.05;
        let size = 1.3 + hash(i as u32 * 11 + 5) * 3.0;
        let color = accent.mix(warning, hash(i as u32 + 6));
        if i % 4 == 0 {
            glow(ctx.p, ex, ey, size * 5.0, color, 0.25 * (0.4 + flicker));
        }
        ctx.p.rounded(
            Rect::new(ex, ey, size, size),
            size * 0.5,
            color.alpha(0.25 + 0.65 * flicker),
        );
    }
}

fn render_scene(
    p: &mut Painter<'_>,
    scene: Scene,
    palette: &ThemePalette,
    dark: bool,
    density: f32,
    speed: f32,
    time: f32,
    rect: Rect,
) {
    let mut ctx = SceneCtx {
        p,
        rect,
        pal: palette,
        dark,
        density: density.clamp(0.2, 1.5),
        speed: speed.clamp(0.2, 2.0),
        time,
    };
    match scene {
        Scene::None => {
            let bg = palette.background_color();
            let surface = palette.surface_color();
            sky(&mut ctx, bg, bg.mix(surface, 0.4));
        }
        Scene::RainLantern => paint_rain_lantern(&mut ctx),
        Scene::Sakura => paint_sakura(&mut ctx),
        Scene::Biolume => paint_biolume(&mut ctx),
        Scene::Greenhouse => paint_greenhouse(&mut ctx),
        Scene::Aurora => paint_aurora(&mut ctx),
        Scene::Embers => paint_embers(&mut ctx),
    }
}

/// Paints one animated scene with an explicit palette and veil strength (0..=1, higher shows
/// more of the scene). Used for full-window theme backdrops and explicit backdrop choices.
pub fn paint_scene(
    p: &mut Painter<'_>,
    scene: Scene,
    palette: &ThemePalette,
    dark: bool,
    density: f32,
    speed: f32,
    time: f32,
    strength: f32,
) {
    let (w, h) = p.size();
    let rect = Rect::new(0.0, 0.0, w, h);
    render_scene(p, scene, palette, dark, density, speed, time, rect);
    let bg = palette.background_color();
    let base: f32 = if dark { 0.56 } else { 0.68 };
    let side = (base * (1.0 - 0.28 * (strength.clamp(0.0, 1.0) - 0.8))).clamp(0.3, 0.84);
    p.fill_gradient(
        rect,
        0.0,
        GradientShape::Linear(90.0),
        &[
            ColorStop::new(bg.alpha((side + 0.08).min(0.86)), 0.0),
            ColorStop::new(bg.alpha(side), 0.55),
            ColorStop::new(bg.alpha((side - 0.06).max(0.28)), 1.0),
        ],
    );
}

/// Paints the animated wallpaper behind the main view, followed by a soft veil of the theme's
/// background so task text stays comfortably readable over the scene.
pub fn paint(p: &mut Painter<'_>, pack: &ThemePack, dark: bool, time: f32) {
    paint_scene(
        p,
        pack.scene,
        pack.palette(dark),
        dark,
        pack.density,
        pack.speed,
        time,
        0.8,
    );
}

/// A soft ambient backdrop: a palette-tinted gradient with slow drifting light blobs and tiny
/// floating specks. Used by the Bento / soft light directions; works with any palette.
pub fn paint_soft_light(
    p: &mut Painter<'_>,
    palette: &ThemePalette,
    dark: bool,
    time: f32,
    strength: f32,
) {
    let (w, h) = p.size();
    let rect = Rect::new(0.0, 0.0, w, h);
    let bg = palette.background_color();
    let surface = palette.surface_color();
    let accent = palette.accent_color();
    let warning = palette.warning_color();
    let white = Color::hex(0xFFFFFF);
    let strength = strength.clamp(0.0, 1.0);
    let t = time * 0.12;
    let top = if dark {
        bg.mix(surface, 0.45)
    } else {
        bg.mix(white, 0.42)
    };
    let bottom = if dark {
        bg.mix(accent, 0.12)
    } else {
        bg.mix(accent, 0.08).mix(white, 0.22)
    };
    p.fill_gradient(
        rect,
        0.0,
        GradientShape::Linear(155.0),
        &[
            ColorStop::new(top, 0.0),
            ColorStop::new(bg.mix(top, 0.5), 0.5),
            ColorStop::new(bottom, 1.0),
        ],
    );
    let blobs = [
        (
            0.16 + (t * 0.8).sin() * 0.03,
            0.18 + (t * 0.6).cos() * 0.04,
            0.48,
            accent.mix(white, 0.5),
            if dark { 0.28 } else { 0.56 },
        ),
        (
            0.86 + (t * 0.5).cos() * 0.03,
            0.26 + (t * 0.7).sin() * 0.05,
            0.40,
            warning.mix(white, 0.5),
            if dark { 0.16 } else { 0.34 },
        ),
        (
            0.72 + (t * 0.6).sin() * 0.04,
            0.94 + (t * 0.4).cos() * 0.02,
            0.50,
            accent.mix(white, 0.62),
            if dark { 0.18 } else { 0.36 },
        ),
    ];
    for (bx, by, br, color, alpha) in blobs {
        glow(
            p,
            w * bx,
            h * by,
            w * br,
            color,
            alpha * (0.35 + 0.65 * strength),
        );
    }
    for i in 0..34u32 {
        let seed = i * 37 + 11;
        let phase = cyl(hash(seed) + t * (0.04 + hash(seed + 1) * 0.05));
        let x = hash(seed + 2) * w + (t * 2.0 + i as f32).sin() * w * 0.012;
        let y = h * (0.12 + hash(seed + 3) * 0.88) - phase * h * 0.05;
        let radius = 1.1 + hash(seed + 4) * 2.2;
        let color = if i % 3 == 0 {
            white
        } else {
            accent.mix(white, 0.55)
        };
        p.rounded(
            Rect::new(x, y, radius, radius),
            radius * 0.5,
            color.alpha((if dark { 0.14 } else { 0.28 }) * (0.4 + 0.6 * strength)),
        );
    }
    let veil = if dark { 0.16 } else { 0.10 } * (1.2 - 0.5 * strength);
    p.fill_gradient(
        rect,
        0.0,
        GradientShape::Linear(180.0),
        &[
            ColorStop::new(bg.alpha(veil), 0.0),
            ColorStop::new(bg.alpha(veil * 1.6), 1.0),
        ],
    );
}

/// Paints a theme card's preview: the scene in miniature plus a small window mock in the
/// theme's palette. For the default Winc option no scene is drawn, only the mock.
pub fn paint_preview(
    p: &mut Painter<'_>,
    pack: Option<&ThemePack>,
    dark: bool,
    default_palette: &crate::theme::Palette,
    rect: Rect,
) {
    let (bg, surface, fg, accent, accent_fill, muted) = if let Some(pack) = pack {
        let palette = pack.palette(dark);
        render_scene(
            p,
            pack.scene,
            palette,
            dark,
            pack.density,
            pack.speed,
            1.4,
            rect,
        );
        let bg = palette.background_color();
        p.fill_gradient(
            rect,
            0.0,
            GradientShape::Linear(160.0),
            &[
                ColorStop::new(bg.alpha(if dark { 0.22 } else { 0.12 }), 0.0),
                ColorStop::new(bg.alpha(if dark { 0.42 } else { 0.34 }), 1.0),
            ],
        );
        (
            bg,
            palette.surface_color(),
            palette.foreground_color(),
            palette.accent_color(),
            palette.accent_fill_color(),
            palette.muted_color(),
        )
    } else {
        let bg = default_palette.card;
        let surface = default_palette.popup;
        let fg = default_palette.text;
        if dark {
            p.fill_gradient(
                rect,
                0.0,
                GradientShape::Linear(160.0),
                &[
                    ColorStop::new(bg, 0.0),
                    ColorStop::new(bg.mix(surface, 0.5), 1.0),
                ],
            );
        } else {
            p.fill_gradient(
                rect,
                0.0,
                GradientShape::Linear(160.0),
                &[ColorStop::new(surface, 0.0), ColorStop::new(bg, 1.0)],
            );
        }
        // Soft accent halo for the default option.
        glow(
            p,
            rect.x + rect.w * 0.78,
            rect.y + rect.h * 0.25,
            rect.w * 0.4,
            default_palette.accent,
            0.18,
        );
        (
            bg,
            surface,
            fg,
            default_palette.accent,
            default_palette.accent_fill,
            default_palette.group_bg,
        )
    };
    // Miniature app window.
    let win = Rect::new(
        rect.x + rect.w * 0.16,
        rect.y + rect.h * 0.18,
        rect.w * 0.68,
        rect.h * 0.64,
    );
    let radius = (rect.h * 0.06).max(3.0);
    p.rounded(
        Rect::new(win.x - 1.5, win.y - 1.5, win.w + 3.0, win.h + 3.0),
        radius + 1.5,
        accent.alpha(if dark { 0.35 } else { 0.26 }),
    );
    p.rounded(win, radius, bg.alpha(0.94));
    let side_w = win.w * 0.30;
    p.rounded(
        Rect::new(win.x, win.y, side_w, win.h),
        [radius, 0.0, 0.0, radius],
        muted.alpha(0.9),
    );
    let pad = (win.w * 0.06).max(2.0);
    let line_h = (win.h * 0.07).max(1.6);
    for row in 0..4 {
        let y = win.y + pad + row as f32 * line_h * 2.0;
        let w = side_w * if row == 0 { 0.58 } else { 0.46 };
        p.rounded(
            Rect::new(win.x + pad, y, w, line_h),
            line_h * 0.5,
            fg.alpha(if row == 0 { 0.55 } else { 0.3 }),
        );
    }
    // Main pane lines and an accent button.
    let main_x = win.x + side_w + pad * 1.4;
    let main_w = win.w - side_w - pad * 2.4;
    p.rounded(
        Rect::new(main_x, win.y + pad, main_w * 0.5, line_h * 1.2),
        line_h * 0.6,
        fg.alpha(0.65),
    );
    p.rounded(
        Rect::new(
            main_x + main_w * 0.68,
            win.y + pad,
            main_w * 0.32,
            line_h * 1.4,
        ),
        line_h * 0.7,
        accent_fill.alpha(0.95),
    );
    for row in 0..3 {
        let y = win.y + pad * 2.2 + line_h * 1.8 + row as f32 * line_h * 2.2;
        let w = main_w * (0.82 - row as f32 * 0.14);
        p.rounded(
            Rect::new(main_x, y, w, line_h),
            line_h * 0.5,
            fg.alpha(0.30),
        );
        p.rounded(
            Rect::new(main_x, y + line_h * 1.15, w * 0.55, line_h * 0.8),
            line_h * 0.4,
            fg.alpha(0.16),
        );
    }
    p.rounded(
        Rect::new(win.x - 1.0, win.y - 1.0, win.w + 2.0, win.h + 2.0),
        radius + 1.0,
        surface.alpha(0.25),
    );
}
