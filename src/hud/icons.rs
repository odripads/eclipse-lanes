//! Spell glyphs, item illustrations and status icons, baked once behind the loading card
//! into an anti-aliased atlas (4x MSAA render target, then mipmapped), then drawn as
//! textured quads. The motifs match the Godot client's (`godot/scripts/ui.gd`): one glyph
//! per ability, one illustration per item (upgrades reuse their components' shapes in
//! gold-trimmed metalwork) and one glyph per status effect. Items bake whole: their
//! tier's backdrop warmed by the item's colour, a soft drop shadow, the art, a darker rim
//! and the tier's trim. Painted abilities and items (paint.rs) take the glyphs' place.
use super::*;
use macroquad::miniquad::MipmapFilterMode;
use std::cell::RefCell;
use std::f32::consts::{PI, TAU};

const CELL: f32 = 96.;
const COLS: usize = 8;
/// Cells 0..40 hold spell glyphs (hero * 4 + slot); items start here.
const ITEM0: usize = 40;
/// Item cells baked: the fifteen items, plus spares for items the sim adds later.
const ITEMS: usize = 20;
/// Status icons (`STATUS` order) start here.
const STATUS0: usize = ITEM0 + ITEMS;

/// Glyph per hero and slot (Q W E R), in `HEROES` order.
const GLYPHS: [[&str; 4]; 10] = [
    ["arrow", "wind", "chevrons", "rain"],
    ["crescent", "shield", "charge", "quake"],
    ["lance", "heal", "blink", "meteor"],
    ["boulder", "shield", "quake", "meteor"],
    ["blink", "smoke", "drop", "eye"],
    ["orb", "flame", "chevrons", "ring"],
    ["vine", "heal", "tree", "thorns"],
    ["whirl", "flame", "charge", "fist"],
    ["skull", "eye", "frost", "wraiths"],
    ["cone", "orb", "chevrons", "meteor"],
];

/// Item colours in `SHOP` order; the later ones cover items the sim may add.
const ITEM_COLS: [Color; 15] = [
    color_u8!(255, 140, 80, 255),
    color_u8!(140, 180, 220, 255),
    color_u8!(170, 150, 255, 255),
    color_u8!(170, 220, 120, 255),
    color_u8!(230, 80, 90, 255),
    color_u8!(120, 200, 255, 255),
    color_u8!(255, 168, 96, 255),
    color_u8!(168, 184, 200, 255),
    color_u8!(196, 140, 255, 255),
    color_u8!(130, 228, 176, 255),
    color_u8!(240, 72, 108, 255),
    color_u8!(126, 196, 255, 255),
    // active items, as in the Godot client: Clearwater Charm, Wayglass Shard,
    // Hearthward Lantern
    color_u8!(110, 220, 230, 255),
    color_u8!(200, 170, 255, 255),
    color_u8!(255, 196, 110, 255),
];
const GOLD_DEEP: Color = color_u8!(176, 132, 62, 255);
const BLOOD: Color = color_u8!(236, 58, 58, 255);
const NONE: Color = Color::new(0., 0., 0., 0.);

pub fn item_color(k: usize) -> Color {
    ITEM_COLS[k % ITEM_COLS.len()]
}

/// Item tiers, by recipe: components steel grey, mid-tier upgrades (themselves part of
/// another recipe) green, finished upgrades gold, the priciest violet, active items blue.
/// The same rule and colours as the Godot client's `Icons.Tier`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tier {
    Basic,
    Upgrade,
    Top,
    Legend,
    Active,
}
pub const TIER_COLS: [Color; 5] = [
    color_u8!(150, 162, 174, 255),
    color_u8!(104, 206, 130, 255),
    color_u8!(235, 195, 124, 255),
    color_u8!(186, 132, 255, 255),
    color_u8!(104, 180, 255, 255),
];
pub const TIER_NAMES: [&str; 5] = ["Component", "Upgrade", "Upgrade", "Legendary", "Active"];
/// Backdrop gradients per tier (top, bottom): steel, jade, amber, amethyst, azure.
const TIER_BACKS: [[Color; 2]; 5] = [
    [color_u8!(50, 58, 68, 255), color_u8!(11, 15, 20, 255)],
    [color_u8!(30, 70, 50, 255), color_u8!(7, 20, 15, 255)],
    [color_u8!(92, 66, 30, 255), color_u8!(22, 14, 7, 255)],
    [color_u8!(70, 40, 104, 255), color_u8!(16, 9, 28, 255)],
    [color_u8!(26, 58, 96, 255), color_u8!(7, 16, 30, 255)],
];
/// An upgrade at least this dear is legendary.
const LEGEND_PRICE: usize = 2500;

pub fn tier(k: usize) -> Tier {
    if sim::active_slot(k).is_some() {
        Tier::Active
    } else if Game::recipe(k).is_none() {
        Tier::Basic
    } else if SHOP.get(k).is_some_and(|it| it.2 >= LEGEND_PRICE) {
        Tier::Legend
    } else if (0..SHOP.len()).any(|u| Game::recipe(u).is_some_and(|(parts, _)| parts.contains(&k))) {
        Tier::Upgrade
    } else {
        Tier::Top
    }
}

pub fn tier_color(k: usize) -> Color {
    TIER_COLS[tier(k) as usize]
}

/// A status effect as an icon: its name, whether it helps, its colour, its glyph, and
/// the painted ability (hero, slot) behind it when one ability alone applies it.
pub struct Status {
    pub label: &'static str,
    pub buff: bool,
    pub col: Color,
    glyph: &'static str,
    paint: Option<(usize, usize)>,
}

const fn st(label: &'static str, buff: bool, col: Color, glyph: &'static str, paint: Option<(usize, usize)>) -> Status {
    Status { label, buff, col, glyph, paint }
}

/// Every status icon, in the order `Match::status_values` reports them (the Godot
/// client's `Icons.STATUS`, plus the Gloamwell's Favor and the enemy's).
pub const STATUS: [Status; 16] = [
    st("Stunned", false, STUN_C, "stun", None),
    st("Silenced", false, SILENCE_C, "silence", None),
    st("Rooted", false, ROOT_C, "vine", None),
    st("Slowed", false, SLOW_C, "slow", None),
    st("Poisoned", false, POISON_C, "drop", None),
    st("Bound", false, BLOOD_C, "chain", Some((4, 3))),
    st("Shielded", true, color_u8!(140, 200, 255, 255), "shield", None),
    st("Hasted", true, GOLD, "haste", None),
    st("Granite Skin", true, STONE_C, "plate", Some((3, 1))),
    st("Hidden", true, SILENCE_C, "eye", Some((4, 1))),
    st("Venom Edge", true, POISON_C, "drop", Some((4, 2))),
    st("Battle Fervor", true, BLOOD_C, "flame", Some((7, 1))),
    st("Red Tempest", true, BLOOD_C, "fist", Some((7, 3))),
    st("Whirlwind", true, LIGHT, "whirl", Some((7, 0))),
    st("Gloamwell's Favor", true, SHRINE_C, "orb", None),
    st("Enemy Favor", false, color_u8!(255, 101, 99, 255), "orb", None),
];
pub const BUFF_EDGE: Color = color_u8!(196, 214, 110, 255);
pub const DEBUFF_EDGE: Color = color_u8!(226, 64, 58, 255);

thread_local! {
    // The whole target, not just its texture: dropping the RenderTarget
    // deletes the render pass and, with it, the resolved texture.
    static ATLAS: RefCell<Option<RenderTarget>> = const { RefCell::new(None) };
}

fn cell_rect(k: usize) -> Rect {
    Rect::new((k % COLS) as f32 * CELL, (k / COLS) as f32 * CELL, CELL, CELL)
}

/// The default shader, blending alpha as "over" (the default blend squares a
/// translucent shape's alpha into the target, leaving baked icons see-through), or,
/// with `shadow`, every shape drawn as a faint black copy (an item's drop shadow).
fn bake_material(shadow: bool) -> Option<Material> {
    use macroquad::miniquad::*;
    let fragment = if shadow {
        "#version 100
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = vec4(0., 0., 0., color.a * texture2D(Texture, uv).a * 0.17);
}"
    } else {
        "#version 100
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = color * texture2D(Texture, uv);
}"
    };
    load_material(
        ShaderSource::Glsl {
            vertex: "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}",
            fragment,
        },
        MaterialParams {
            pipeline_params: PipelineParams {
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::Value(BlendValue::SourceAlpha),
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                alpha_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::One,
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .ok()
}

/// Draw every glyph, item and status icon into the atlas. Needs a live GL context.
pub fn preload() {
    let size = (CELL as usize * COLS) as u32;
    let rows = (STATUS0 + STATUS.len()).div_ceil(COLS) as u32;
    let rt = render_target_msaa(size, rows * CELL as u32);
    rt.texture.set_filter(FilterMode::Linear);
    set_camera(&Camera2D {
        target: vec2(size as f32 / 2., rows as f32 * CELL / 2.),
        zoom: vec2(2. / size as f32, 2. / (rows as f32 * CELL)),
        render_target: Some(rt.clone()),
        ..Default::default()
    });
    clear_background(NONE);
    let over = bake_material(false);
    let shadow = bake_material(true);
    let normal = || match &over {
        Some(m) => gl_use_material(m),
        None => gl_use_default_material(),
    };
    normal();
    for hero in 0..10 {
        for slot in 0..4 {
            let r = cell_rect(hero * 4 + slot);
            let c = r.center();
            let a = ACC[hero];
            let g = lighten(a, 0.35);
            glyph(GLYPHS[hero][slot], c, CELL * 0.5, g, g.with_alpha(0.45));
        }
    }
    for k in 0..ITEMS {
        let r = cell_rect(ITEM0 + k);
        item_back(r, k);
        // a soft drop shadow: three faint black copies of the art, down and right
        if let Some(m) = &shadow {
            gl_use_material(m);
            for o in [vec2(2., 3.), vec2(3.5, 4.5), vec2(2.5, 5.5)] {
                item_art(r.offset(o * CELL / 96.), k);
            }
            normal();
        }
        item_art(r, k);
        item_trim(Rect::new(r.x + 1., r.y + 1., r.w - 2., r.h - 2.), k);
    }
    for (k, s) in STATUS.iter().enumerate() {
        let r = cell_rect(STATUS0 + k);
        let (top, bot) = if s.buff {
            (color_u8!(52, 62, 34, 255), color_u8!(12, 16, 9, 255))
        } else {
            (color_u8!(74, 26, 24, 255), color_u8!(20, 7, 7, 255))
        };
        gradient(r, top, bot);
        let c = r.center();
        disc(c, CELL * 0.33, s.col.with_alpha(0.14));
        glyph(s.glyph, c, CELL * 0.47, lighten(s.col, 0.3).with_alpha(0.98), s.col.with_alpha(0.55));
    }
    gl_use_default_material();
    // The next clear_background throws away queued draw calls, so submit
    // the bake to the render target now.
    unsafe { get_internal_gl().flush() };
    set_default_camera();
    // mipmaps, so icons stay clean at the small sizes (recipe parts, status icons)
    let ctx = unsafe { get_internal_gl() }.quad_context;
    let id = rt.texture.raw_miniquad_id();
    ctx.texture_generate_mipmaps(id);
    ctx.texture_set_min_filter(id, FilterMode::Linear, MipmapFilterMode::Linear);
    ATLAS.with(|a| *a.borrow_mut() = Some(rt));
}

fn blit(k: usize, r: Rect, tint: Color) {
    ATLAS.with(|a| {
        if let Some(rt) = a.borrow().as_ref() {
            // inset a texel, so mipmaps don't pull in the neighbouring cell
            let cell = cell_rect(k);
            draw_texture_ex(
                &rt.texture,
                r.x,
                r.y,
                tint,
                DrawTextureParams {
                    dest_size: Some(r.size()),
                    source: Some(Rect::new(cell.x + 1., cell.y + 1., CELL - 2., CELL - 2.)),
                    ..Default::default()
                },
            );
        }
    });
}

/// Ability icon: a tinted backdrop and the hero's glyph for `slot` (the procedural
/// fallback for a hero without a painted sheet).
pub fn ability(hero: usize, slot: usize, r: Rect, dim: f32) {
    let a = ACC[hero % 10];
    let top = darken(a, 0.70);
    let bot = darken(a, 0.90);
    gradient(r, top, bot);
    let c = r.center();
    draw_circle(c.x, c.y, r.w * 0.31, a.with_alpha(0.10 * dim));
    blit(hero % 10 * 4 + slot.min(3), r, Color::new(dim, dim, dim, 1.));
}

/// Ability `slot` of `hero` in `r`: its painting (the greyed copy when `grey`), tinted,
/// else its glyph.
pub fn spell(hero: usize, slot: usize, r: Rect, grey: bool, tint: Color) {
    if !paint::spell(hero, slot, r, grey, tint) {
        ability(hero, slot, r, if grey { 0.45 } else { tint.r.max(tint.g).max(tint.b) });
    }
}

/// Item icon `k` (`SHOP` order) filling `r`: its painting with its tier's trim, else its
/// baked illustration. `dim` darkens it (unaffordable, recharging).
pub fn item(k: usize, r: Rect, dim: f32) {
    let tint = Color::new(dim, dim, dim, 1.);
    if paint::item(k, r, tint) {
        item_trim(r, k);
        return;
    }
    blit(ITEM0 + k.min(ITEMS - 1), r, tint);
}

/// Status icon `k` (`STATUS` order) in `r`: the painting of the ability behind it when
/// one ability alone applies it, else its glyph.
pub fn status(k: usize, r: Rect) {
    let Some(s) = STATUS.get(k) else { return };
    if let Some((h, slot)) = s.paint {
        if paint::spell(h, slot, r, false, WHITE) {
            return;
        }
    }
    blit(STATUS0 + k, r, WHITE);
}

/// An item's backdrop: its tier's gradient warmed by the item's own colour and lit from
/// the top left, with a soft glow behind the illustration.
fn item_back(r: Rect, k: usize) {
    let col = item_color(k);
    let [top, bot] = TIER_BACKS[tier(k) as usize];
    let warm = darken(col, 0.55);
    let top = Color::new(top.r + (warm.r - top.r) * 0.3, top.g + (warm.g - top.g) * 0.3, top.b + (warm.b - top.b) * 0.3, 1.);
    gradient(r, lighten(top, 0.05), darken(bot, 0.1));
    let c = r.center();
    let s = r.w * 0.5;
    // light from the top left
    for k in 0..4 {
        let q = r.point() + vec2(r.w, r.h) * 0.22;
        disc(q, s * (0.95 - k as f32 * 0.2), Color::new(1., 0.96, 0.88, 0.025));
    }
    for k in 0..3 {
        disc(c, s * (0.92 - k as f32 * 0.22), col.with_alpha(0.05 + k as f32 * 0.03));
    }
}

/// An item's trim, by tier: finished and legendary upgrades wear a studded frame in
/// their tier's colour, the rest a rim in it; all over a darker inner edge.
fn item_trim(r: Rect, k: usize) {
    let w = (r.w / 48.).max(1.);
    draw_rectangle_lines(r.x + w, r.y + w, r.w - 2. * w, r.h - 2. * w, 1., Color::new(0., 0., 0., 0.35));
    let t = tier(k);
    if matches!(t, Tier::Top | Tier::Legend) {
        gold_frame(r, TIER_COLS[t as usize]);
    } else {
        draw_rectangle_lines(r.x, r.y, r.w, r.h, w, TIER_COLS[t as usize].with_alpha(0.6));
    }
}

fn gradient(r: Rect, top: Color, bot: Color) {
    let n = 6;
    for k in 0..n {
        let t = k as f32 / (n - 1) as f32;
        let c = Color::new(
            top.r + (bot.r - top.r) * t,
            top.g + (bot.g - top.g) * t,
            top.b + (bot.b - top.b) * t,
            1.,
        );
        let h = r.h / n as f32;
        draw_rectangle(r.x, r.y + k as f32 * h, r.w, h + 0.5, c);
    }
}

fn gold_frame(r: Rect, col: Color) {
    let s = r.w * 0.5;
    let t = (s * 0.07).max(1.);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, t * 2., col);
    if s > 16. {
        draw_rectangle_lines(r.x + t * 2.2, r.y + t * 2.2, r.w - t * 4.4, r.h - t * 4.4, 1., darken(col, 0.3).with_alpha(0.8));
    }
    let k = (s * 0.1).max(1.5);
    let c = r.center();
    for p in [r.point(), vec2(r.right(), r.y), vec2(r.right(), r.bottom()), vec2(r.x, r.bottom())] {
        let q = p + (c - p).normalize() * k * 0.9;
        draw_poly(q.x, q.y, 4, k, 0., col);
    }
}

pub fn lighten(c: Color, t: f32) -> Color {
    Color::new(c.r + (1. - c.r) * t, c.g + (1. - c.g) * t, c.b + (1. - c.b) * t, c.a)
}
pub fn darken(c: Color, t: f32) -> Color {
    Color::new(c.r * (1. - t), c.g * (1. - t), c.b * (1. - t), c.a)
}

// ---------------------------------------------------------------- primitives

fn seg(a: Vec2, b: Vec2, w: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, w, c);
    if w >= 2.5 {
        draw_circle(a.x, a.y, w * 0.5, c);
        draw_circle(b.x, b.y, w * 0.5, c);
    }
}

fn polyline(pts: &[Vec2], w: f32, c: Color) {
    for p in pts.windows(2) {
        seg(p[0], p[1], w, c);
    }
}

fn arc(c: Vec2, r: f32, a0: f32, a1: f32, w: f32, col: Color) {
    let n = (((a1 - a0).abs() * r / 5.).ceil() as usize).clamp(6, 64);
    let pts: Vec<Vec2> = (0..=n)
        .map(|k| c + Vec2::from_angle(a0 + (a1 - a0) * k as f32 / n as f32) * r)
        .collect();
    polyline(&pts, w, col);
}

fn ring(c: Vec2, r: f32, w: f32, col: Color) {
    arc(c, r, 0., TAU, w, col);
}

fn disc(c: Vec2, r: f32, col: Color) {
    draw_circle(c.x, c.y, r, col);
}

/// Fill a simple polygon (convex or not) by ear clipping.
fn fill(pts: &[Vec2], c: Color) {
    let mut idx: Vec<usize> = (0..pts.len()).collect();
    let area: f32 = (0..pts.len())
        .map(|i| pts[i].perp_dot(pts[(i + 1) % pts.len()]))
        .sum();
    let ccw = area > 0.;
    let mut guard = 0;
    while idx.len() > 3 && guard < 200 {
        guard += 1;
        let n = idx.len();
        let mut clipped = false;
        for k in 0..n {
            let (a, b, d) = (pts[idx[(k + n - 1) % n]], pts[idx[k]], pts[idx[(k + 1) % n]]);
            let cross = (b - a).perp_dot(d - b);
            if (cross > 0.) != ccw {
                continue;
            }
            let inside = idx.iter().any(|&j| {
                let p = pts[j];
                if p == a || p == b || p == d {
                    return false;
                }
                let s1 = (b - a).perp_dot(p - a);
                let s2 = (d - b).perp_dot(p - b);
                let s3 = (a - d).perp_dot(p - d);
                (s1 > 0.) == ccw && (s2 > 0.) == ccw && (s3 > 0.) == ccw
            });
            if inside {
                continue;
            }
            draw_triangle(a, b, d, c);
            idx.remove(k);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        draw_triangle(pts[idx[0]], pts[idx[1]], pts[idx[2]], c);
    }
}

/// Filled shape with an outline.
fn shape(pts: &[Vec2], fillc: Color, edge: Color, w: f32) {
    fill(pts, fillc);
    if w > 0. && edge.a > 0. {
        let mut closed = pts.to_vec();
        closed.push(pts[0]);
        polyline(&closed, w, edge);
    }
}

// ---------------------------------------------------------------- spell glyphs

/// One spell glyph centred on `c`, half-size `s`.
fn glyph(kind: &str, c: Vec2, s: f32, g: Color, soft: Color) {
    let p = |x: f32, y: f32| c + vec2(x, y) * s;
    let w = s / 24.;
    match kind {
        "arrow" => {
            seg(p(-0.6, 0.6), p(0.55, -0.55), 4. * w, g);
            fill(&[p(0.62, -0.62), p(0.18, -0.5), p(0.5, -0.18)], g);
            for k in 0..3 {
                let o = -0.6 + k as f32 * 0.12;
                seg(p(o, -o), p(o - 0.18, -o), 2. * w, g);
                seg(p(o, -o), p(o, -o + 0.18), 2. * w, g);
            }
        }
        "wind" => {
            for k in 0..3 {
                let y = -0.35 + k as f32 * 0.35;
                arc(
                    p(-0.1 + k as f32 * 0.08, y),
                    s * (0.42 - k as f32 * 0.06),
                    PI * 0.9,
                    PI * 2.1,
                    3. * w,
                    if k == 1 { g } else { soft },
                );
            }
        }
        "chevrons" => {
            for k in 0..3 {
                let x0 = -0.55 + k as f32 * 0.38;
                polyline(
                    &[p(x0, -0.42), p(x0 + 0.3, 0.), p(x0, 0.42)],
                    4. * w,
                    g.with_alpha(0.45 + 0.27 * k as f32),
                );
            }
        }
        "rain" | "meteor" => {
            disc(p(0., 0.3), s * 0.28, soft);
            ring(p(0., 0.3), s * 0.42, 2.5 * w, g);
            if kind == "meteor" {
                seg(p(0.3, -0.42), p(-0.15, 0.1), 5. * w, soft);
                disc(p(0.3, -0.42), s * 0.18, g);
            } else {
                for k in 0..3 {
                    let x = (k as f32 - 1.) * 0.35;
                    seg(p(x - 0.15, -0.7), p(x * 0.4, 0.05), 3. * w, g);
                }
            }
        }
        "crescent" | "whirl" => {
            arc(c, s * 0.55, -PI * 0.15, PI * 1.05, 5. * w, g);
            arc(c, s * 0.36, -PI * 0.1, PI * 0.9, 3. * w, soft);
            if kind == "whirl" {
                arc(c, s * 0.55, PI * 1.2, PI * 1.9, 5. * w, g);
                disc(c, s * 0.12, g);
            }
        }
        "shield" => {
            let sh = [p(-0.45, -0.55), p(0.45, -0.55), p(0.42, 0.05), p(0., 0.62), p(-0.42, 0.05)];
            shape(&sh, soft, g, 3. * w);
            seg(p(0., -0.45), p(0., 0.45), 2. * w, g);
        }
        "charge" => {
            seg(p(-0.6, 0.35), p(0.25, 0.35), 5. * w, soft);
            fill(&[p(0.05, 0.05), p(0.6, 0.35), p(0.05, 0.65)], g);
            for k in 0..3 {
                let a = -PI * 0.5 + (k as f32 - 1.) * 0.6;
                let o = p(0.2, -0.2);
                seg(o + Vec2::from_angle(a) * s * 0.18, o + Vec2::from_angle(a) * s * 0.42, 2.5 * w, g);
            }
        }
        "quake" | "ring" => {
            let o = p(0., 0.15);
            ring(o, s * 0.6, 3. * w, soft);
            ring(o, s * 0.32, 3. * w, g);
            if kind == "quake" {
                polyline(
                    &[p(-0.6, 0.), p(-0.25, 0.2), p(0., -0.1), p(0.3, 0.25), p(0.6, -0.05)],
                    3. * w,
                    g,
                );
            } else {
                for k in 0..6 {
                    let a = TAU * k as f32 / 6.;
                    let q = o + vec2(a.cos(), a.sin() * 0.8) * s * 0.6;
                    fill(&[q + vec2(-0.1, 0.) * s, q + vec2(0.1, 0.) * s, q + vec2(0., -0.3) * s], g);
                }
            }
        }
        "lance" | "frost" => {
            for k in 0..6 {
                let a = TAU * k as f32 / 6. + PI / 6.;
                seg(c, c + Vec2::from_angle(a) * s * 0.62, 3. * w, g);
                seg(
                    c + Vec2::from_angle(a) * s * 0.38,
                    c + Vec2::from_angle(a + 0.5) * s * 0.5,
                    2. * w,
                    soft,
                );
                seg(
                    c + Vec2::from_angle(a) * s * 0.38,
                    c + Vec2::from_angle(a - 0.5) * s * 0.5,
                    2. * w,
                    soft,
                );
            }
            disc(c, s * 0.14, g);
        }
        "heal" => {
            let a = p(-0.14, -0.55);
            draw_rectangle(a.x, a.y, 0.28 * s, 1.1 * s, g);
            let b = p(-0.55, -0.14);
            draw_rectangle(b.x, b.y, 1.1 * s, 0.28 * s, g);
            ring(c, s * 0.68, 2. * w, soft);
        }
        "blink" => {
            fill(&[p(-0.45, -0.1), p(-0.25, -0.45), p(-0.05, -0.1), p(-0.25, 0.25)], soft);
            fill(&[p(0.05, 0.1), p(0.3, -0.3), p(0.55, 0.1), p(0.3, 0.5)], g);
            for k in 0..4 {
                disc(p(-0.2 + k as f32 * 0.12, 0.25 - k as f32 * 0.12), s * 0.04, soft);
            }
        }
        "boulder" | "orb" => {
            disc(c, s * 0.42, soft);
            disc(c, s * 0.3, g);
            disc(p(-0.1, -0.12), s * 0.1, WHITE.with_alpha(0.6 * g.a));
            if kind == "orb" {
                for k in 0..3 {
                    let k = k as f32;
                    seg(p(-0.3 - k * 0.12, 0.3 + k * 0.1), p(-0.65 - k * 0.1, 0.55 + k * 0.08), 3. * w, soft);
                }
            } else {
                polyline(&[p(-0.18, -0.05), p(0.02, 0.1), p(0.2, 0.02)], 2. * w, darken(g, 0.5));
            }
        }
        "smoke" => {
            for k in 0..4 {
                let kf = k as f32;
                disc(p(-0.3 + kf * 0.2, 0.15 - (kf * 1.7).sin() * 0.2), s * (0.25 - kf * 0.02), soft);
            }
            arc(c, s * 0.5, PI * 0.2, PI * 1.6, 2.5 * w, g);
        }
        "drop" => {
            fill(
                &[p(0., -0.6), p(0.32, 0.05), p(0.25, 0.35), p(0., 0.48), p(-0.25, 0.35), p(-0.32, 0.05)],
                g,
            );
            disc(p(-0.08, 0.15), s * 0.08, WHITE.with_alpha(0.5 * g.a));
        }
        "eye" => {
            let pts: Vec<Vec2> = (0..=24)
                .map(|k| {
                    let t = k as f32 / 24. * TAU;
                    c + vec2(t.cos() * 0.62, t.sin() * 0.3) * s
                })
                .collect();
            polyline(&pts, 3. * w, g);
            disc(c, s * 0.2, g);
            disc(c, s * 0.08, BLACK.with_alpha(0.8));
        }
        "flame" => {
            fill(
                &[p(0., -0.65), p(0.25, -0.2), p(0.42, 0.2), p(0.25, 0.55), p(-0.25, 0.55), p(-0.42, 0.2), p(-0.15, -0.05)],
                soft,
            );
            fill(&[p(0.02, -0.3), p(0.2, 0.15), p(0.12, 0.45), p(-0.12, 0.45), p(-0.2, 0.15)], g);
        }
        "vine" => {
            let pts: Vec<Vec2> = (0..=24)
                .map(|k| {
                    let t = k as f32 / 24.;
                    p(-0.6 + t * 1.2, (t * TAU * 1.5).sin() * 0.3)
                })
                .collect();
            polyline(&pts, 4. * w, g);
            for k in 0..3 {
                let q = p(-0.35 + k as f32 * 0.35, if k % 2 == 0 { -0.3 } else { 0.3 });
                fill(&[q, q + vec2(0.18, -0.1) * s, q + vec2(0.08, 0.12) * s], soft);
            }
        }
        "tree" => {
            let t = p(-0.08, 0.05);
            draw_rectangle(t.x, t.y, 0.16 * s, 0.55 * s, g);
            disc(p(0., -0.18), s * 0.38, soft);
            disc(p(-0.18, -0.05), s * 0.22, g);
            disc(p(0.2, -0.28), s * 0.2, g);
        }
        "fist" => {
            let a = p(-0.38, -0.3);
            draw_rectangle(a.x, a.y, 0.76 * s, 0.55 * s, g);
            for k in 0..4 {
                let x = -0.38 + k as f32 * 0.19;
                seg(p(x, -0.3), p(x, 0.), 2. * w, BLACK.with_alpha(0.5));
            }
            let b = p(-0.25, 0.25);
            draw_rectangle(b.x, b.y, 0.5 * s, 0.35 * s, soft);
        }
        "skull" => {
            disc(p(0., -0.1), s * 0.42, g);
            let a = p(-0.22, 0.2);
            draw_rectangle(a.x, a.y, 0.44 * s, 0.3 * s, g);
            disc(p(-0.16, -0.1), s * 0.11, BLACK.with_alpha(0.75));
            disc(p(0.16, -0.1), s * 0.11, BLACK.with_alpha(0.75));
            ring(c, s * 0.68, 2. * w, soft);
        }
        "thorns" => {
            ring(c, s * 0.3, 3. * w, g);
            for k in 0..8 {
                let d = Vec2::from_angle(TAU * k as f32 / 8. + PI / 8.);
                let base = c + d * s * 0.3;
                let tip = c + d.rotate(Vec2::from_angle(0.38)) * s * 0.7;
                let n = d.perp() * s * 0.09;
                fill(&[base + n, base - n, tip], if k % 2 == 0 { g } else { soft });
            }
            disc(c, s * 0.13, soft);
        }
        "wraiths" => {
            ring(c, s * 0.52, 2. * w, soft);
            for k in 0..3 {
                let d = Vec2::from_angle(TAU * k as f32 / 3. - PI * 0.5);
                let head = c + d * s * 0.36;
                let tail = head - d.perp() * s * 0.5 - d * s * 0.08;
                fill(&[head + d * s * 0.15, head - d * s * 0.15, tail], soft);
                disc(head, s * 0.15, g);
                let eye = d.perp() * s * 0.05;
                disc(head + eye - d * s * 0.02, s * 0.035, BLACK.with_alpha(0.8));
                disc(head - eye - d * s * 0.02, s * 0.035, BLACK.with_alpha(0.8));
            }
        }
        "cone" => {
            fill(&[p(-0.55, 0.05), p(0.55, -0.55), p(0.55, 0.65)], soft);
            for k in 0..3 {
                disc(p(0.2 + k as f32 * 0.12, -0.2 + k as f32 * 0.25), s * 0.07, g);
            }
            disc(p(-0.55, 0.05), s * 0.12, g);
        }
        "stun" => {
            // three stars wheeling over a dazed brow
            arc(p(0., 0.62), s * 0.55, PI * 1.12, PI * 1.88, 3. * w, soft);
            ring(p(0., -0.02), s * 0.56, 2. * w, soft.with_alpha(soft.a * 0.6));
            for k in 0..3 {
                let a = -PI * 0.5 + (k as f32 - 1.) * 1.05;
                star(c + vec2(a.cos() * 0.56, a.sin() * 0.36 - 0.02) * s, s * if k == 1 { 0.24 } else { 0.19 }, g);
            }
        }
        "silence" => {
            // a horn of sound struck through
            fill(&[p(-0.58, -0.17), p(-0.32, -0.17), p(0., -0.46), p(0., 0.46), p(-0.32, 0.17), p(-0.58, 0.17)], g);
            arc(p(0.04, 0.), s * 0.3, -0.9, 0.9, 2.5 * w, soft);
            arc(p(0.04, 0.), s * 0.52, -0.8, 0.8, 2.5 * w, soft);
            seg(p(-0.62, 0.62), p(0.62, -0.62), s * 0.24, Color::new(0.04, 0.03, 0.05, g.a));
            seg(p(-0.62, 0.62), p(0.62, -0.62), s * 0.12, g);
        }
        "slow" => {
            // an hourglass, its sand run low
            fill(&[p(-0.36, -0.54), p(0.36, -0.54), p(0.05, 0.), p(-0.05, 0.)], soft);
            fill(&[p(-0.05, 0.), p(0.05, 0.), p(0.36, 0.54), p(-0.36, 0.54)], soft);
            fill(&[p(-0.26, 0.54), p(0., 0.2), p(0.26, 0.54)], g);
            polyline(&[p(-0.36, -0.54), p(0.05, 0.), p(-0.36, 0.54)], 2. * w, g);
            polyline(&[p(0.36, -0.54), p(-0.05, 0.), p(0.36, 0.54)], 2. * w, g);
            seg(p(-0.46, -0.6), p(0.46, -0.6), 3.5 * w, g);
            seg(p(-0.46, 0.6), p(0.46, 0.6), 3.5 * w, g);
        }
        "chain" => {
            // two links locked together
            let d = vec2(1., -1.).normalize();
            link(p(-0.24, 0.24), d, s * 0.16, s * 0.2, g, 3.5 * w);
            link(p(0.24, -0.24), d, s * 0.16, s * 0.2, g, 3.5 * w);
            link(c, d.perp(), s * 0.1, s * 0.08, soft, 3. * w);
        }
        "haste" => {
            // a wing of three swept feathers
            for k in 0..3 {
                let (k, y) = (k as f32, -0.42 + k as f32 * 0.3);
                fill(
                    &[p(-0.46, y + 0.16), p(0.6 - k * 0.2, y - 0.2), p(0.4 - k * 0.2, y + 0.1), p(-0.42, y + 0.32)],
                    if k == 0. { g } else { soft },
                );
            }
            seg(p(-0.56, 0.55), p(-0.44, -0.3), 3.5 * w, g);
        }
        "plate" => {
            // a breastplate
            let sh = [
                p(-0.52, -0.5),
                p(-0.16, -0.58),
                p(0., -0.42),
                p(0.16, -0.58),
                p(0.52, -0.5),
                p(0.44, 0.1),
                p(0.26, 0.56),
                p(-0.26, 0.56),
                p(-0.44, 0.1),
            ];
            shape(&sh, soft, g, 2.5 * w);
            seg(p(0., -0.42), p(0., 0.5), 2. * w, g);
            arc(p(0., -0.02), s * 0.3, PI * 0.15, PI * 0.85, 2. * w, g);
        }
        _ => ring(c, s * 0.55, 3. * w, g),
    }
}

/// A four-pointed star of radius `k` at `q`.
fn star(q: Vec2, k: f32, col: Color) {
    let pts: Vec<Vec2> = (0..8)
        .map(|j| q + Vec2::from_angle(-PI * 0.5 + j as f32 * PI / 4.) * if j % 2 == 0 { k } else { k * 0.36 })
        .collect();
    fill(&pts, col);
}

/// A chain link: a stadium of half-length `len` and radius `rr` along unit vector `d`.
fn link(q: Vec2, d: Vec2, len: f32, rr: f32, col: Color, w: f32) {
    let n = d.perp();
    let (a, b) = (q - d * len, q + d * len);
    seg(a + n * rr, b + n * rr, w, col);
    seg(a - n * rr, b - n * rr, w, col);
    let ang = d.y.atan2(d.x);
    arc(b, rr, ang - PI * 0.5, ang + PI * 0.5, w, col);
    arc(a, rr, ang + PI * 0.5, ang + PI * 1.5, w, col);
}

// ---------------------------------------------------------------- item art

fn item_art(r: Rect, k: usize) {
    let col = item_color(k);
    let c = r.center();
    let s = r.w * 0.5;
    let p = move |x: f32, y: f32| c + vec2(x, y) * s;
    disc(c, s * 0.72, col.with_alpha(if k < 6 { 0.1 } else { 0.18 }));
    match k {
        0 => sword(&p, s, col, false, false),
        1 => shield(&p, s, col, false),
        2 => prism(&p, s, col),
        3 => boot(&p, s, col, false),
        4 => fang(&p, s, col),
        5 => orb(c, s, col, false, false),
        6 => sword(&p, s, col, true, true),
        7 => {
            let w = s / 24.;
            shape(
                &[p(-0.76, -0.3), p(-0.36, -0.58), p(0.36, -0.58), p(0.76, -0.3), p(0.58, 0.58), p(-0.58, 0.58)],
                darken(col, 0.45),
                GOLD_DEEP,
                1.5 * w,
            );
            for side in [-1f32, 1.] {
                shape(
                    &[p(side * 0.18, -0.46), p(side * 0.68, -0.3), p(side * 0.58, 0.02), p(side * 0.22, -0.06)],
                    lighten(col, 0.18),
                    GOLD_DEEP,
                    1.2 * w,
                );
            }
            let q = move |x: f32, y: f32| p(x * 0.72, y * 0.72 + 0.12);
            shield(&q, s * 0.72, col, true);
        }
        8 => {
            let w = s / 24.;
            shape(
                &[p(-0.7, 0.42), p(-0.64, -0.3), p(-0.3, 0.), p(0., -0.48), p(0.3, 0.), p(0.64, -0.3), p(0.7, 0.42)],
                darken(GOLD, 0.12),
                darken(GOLD_DEEP, 0.25),
                1.5 * w,
            );
            seg(p(-0.68, 0.3), p(0.68, 0.3), 2. * w, lighten(GOLD, 0.35));
            let q = move |x: f32, y: f32| p(x * 0.62, y * 0.62 + 0.12);
            prism(&q, s * 0.62, col);
            orb(p(0., -0.5), s * 0.28, color_u8!(120, 200, 255, 255), true, false);
        }
        9 => {
            let w = s / 24.;
            let q = move |x: f32, y: f32| p(x * 0.9 + 0.08, y * 0.9);
            boot(&q, s * 0.9, col, true);
            for k in 0..3 {
                let k = k as f32;
                shape(
                    &[p(-0.3, -0.38 + k * 0.2), p(-0.78, -0.58 + k * 0.18), p(-0.52, -0.22 + k * 0.2)],
                    Color::new(0.82, 0.95, 0.9, 0.9),
                    GOLD_DEEP,
                    0.8 * w,
                );
            }
            shape(
                &[p(0.02, -0.48), p(0.3, -0.48), p(0.26, -0.18), p(0.14, -0.06), p(0.02, -0.18)],
                color_u8!(140, 180, 220, 255),
                GOLD,
                1. * w,
            );
        }
        10 => {
            let w = s / 24.;
            shape(
                &[
                    p(-0.58, 0.36),
                    p(-0.2, 0.08),
                    p(0.1, -0.3),
                    p(0.38, -0.68),
                    p(0.68, -0.78),
                    p(0.5, -0.4),
                    p(0.26, -0.02),
                    p(-0.04, 0.34),
                    p(-0.38, 0.58),
                ],
                lighten(col, 0.3),
                GOLD_DEEP,
                1.5 * w,
            );
            seg(p(-0.38, 0.4), p(0.48, -0.56), 1.4 * w, Color::new(1., 0.85, 0.8, 0.7));
            seg(p(-0.58, 0.26), p(-0.18, 0.62), 3. * w, GOLD);
            seg(p(-0.42, 0.48), p(-0.7, 0.72), 5. * w, color_u8!(74, 45, 35, 255));
            let q = move |x: f32, y: f32| p(-0.3 + x * 0.34, 0.12 + y * 0.34);
            fang(&q, s * 0.34, col);
            fill(&[p(0.42, 0.2), p(0.56, 0.46), p(0.42, 0.64), p(0.28, 0.46)], BLOOD);
        }
        11 => {
            orb(c, s, col, true, true);
            arc(c, s * 0.72, PI * 0.65, PI * 1.8, 1.4 * s / 24., lighten(GOLD, 0.2));
        }
        12 => droplet(c, s, col),
        13 => wayglass(&p, s, col),
        14 => lantern(&p, c, s, col),
        _ => {
            // items the sim adds later: a faceted charm in the item's colour
            orb(c, s * 0.85, col, true, false);
            ring(c, s * 0.76, 1.5 * s / 24., col.with_alpha(0.65));
        }
    }
}

/// Active items wear a ring so they read as usable (the Godot client does too).
fn active_ring(c: Vec2, s: f32, col: Color) {
    ring(c, s * 0.8, 1.6 * s / 24., col.with_alpha(0.5));
}

/// Clearwater Charm: a water droplet on a small gold cap and loop.
fn droplet(c: Vec2, s: f32, col: Color) {
    let w = s / 24.;
    active_ring(c, s, col);
    let p = |x: f32, y: f32| c + vec2(x, y) * s;
    let (cc, r) = (vec2(0., 0.16), 0.4);
    // round belly from tangent to tangent, the long way round, then the tip
    let phi = (r / 0.82f32).acos();
    let mut pts: Vec<Vec2> = (0..=20)
        .map(|k| {
            let a = phi + (TAU - 2. * phi) * k as f32 / 20.;
            p(cc.x + r * a.sin(), cc.y - r * a.cos())
        })
        .collect();
    pts.push(p(0., -0.66));
    shape(&pts, lighten(col, 0.12), Color::new(0.03, 0.06, 0.08, 0.95), 1.4 * w);
    // depth: a darker lower lobe and two highlights
    disc(p(0.06, 0.26), s * 0.24, darken(col, 0.25).with_alpha(0.55));
    disc(p(-0.14, 0.06), s * 0.11, Color::new(1., 1., 1., 0.8));
    arc(p(0., 0.16), s * 0.28, PI * 0.15, PI * 0.6, 1.3 * w, Color::new(1., 1., 1., 0.45));
    // cap and loop
    fill(&[p(-0.1, -0.62), p(0.1, -0.62), p(0.06, -0.72), p(-0.06, -0.72)], GOLD);
    ring(p(0., -0.8), s * 0.08, 1.4 * w, GOLD);
}

/// Wayglass Shard: a tall faceted shard, and a step arrow away from it.
fn wayglass(p: &dyn Fn(f32, f32) -> Vec2, s: f32, col: Color) {
    let w = s / 24.;
    active_ring(p(0., 0.), s, col);
    let edge = Color::new(0.05, 0.03, 0.09, 0.95);
    shape(
        &[p(-0.36, 0.6), p(-0.3, -0.12), p(-0.12, -0.66), p(0.04, -0.1), p(0.0, 0.6)],
        lighten(col, 0.18),
        edge,
        1.4 * w,
    );
    fill(&[p(-0.12, -0.66), p(-0.3, -0.12), p(-0.36, 0.6), p(-0.18, 0.6)], lighten(col, 0.5));
    seg(p(-0.12, -0.62), p(-0.18, 0.56), 1. * w, darken(col, 0.35));
    // the step: a fading trail and a bright head
    for k in 0..3 {
        let x = 0.14 + k as f32 * 0.12;
        disc(p(x, 0.06), s * 0.035 * (1. + k as f32 * 0.3), Color::new(1., 1., 1., 0.35 + 0.2 * k as f32));
    }
    seg(p(0.3, 0.06), p(0.56, 0.06), 2.2 * w, Color::new(1., 1., 1., 0.9));
    fill(&[p(0.46, -0.14), p(0.72, 0.06), p(0.46, 0.26)], Color::new(1., 1., 1., 0.92));
}

/// Hearthward Lantern: a bronze lantern with a warm flame and its glow.
fn lantern(p: &dyn Fn(f32, f32) -> Vec2, c: Vec2, s: f32, col: Color) {
    let w = s / 24.;
    active_ring(c, s, col);
    let bronze = color_u8!(120, 82, 46, 255);
    let edge = Color::new(0.06, 0.04, 0.02, 0.95);
    disc(p(0., 0.04), s * 0.56, col.with_alpha(0.22));
    arc(p(0., -0.5), s * 0.2, PI, TAU, 1.8 * w, GOLD);
    shape(&[p(-0.34, -0.36), p(0.34, -0.36), p(0.22, -0.52), p(-0.22, -0.52)], bronze, edge, 1.2 * w);
    // glass with the flame
    shape(&[p(-0.28, -0.36), p(0.28, -0.36), p(0.24, 0.4), p(-0.24, 0.4)], lighten(col, 0.45), edge, 1.2 * w);
    fill(
        &[p(0., -0.16), p(0.12, 0.08), p(0.08, 0.24), p(0., 0.28), p(-0.08, 0.24), p(-0.12, 0.08)],
        color_u8!(255, 244, 196, 255),
    );
    disc(p(0., 0.18), s * 0.07, color_u8!(255, 170, 70, 255));
    shape(&[p(-0.38, 0.4), p(0.38, 0.4), p(0.3, 0.56), p(-0.3, 0.56)], bronze, edge, 1.2 * w);
}

fn sword(p: &dyn Fn(f32, f32) -> Vec2, s: f32, col: Color, gold: bool, heavy: bool) {
    let w = s / 24.;
    let blade: Vec<Vec2> = if heavy {
        vec![p(-0.46, 0.18), p(0.18, -0.62), p(0.58, -0.78), p(0.7, -0.54), p(0.28, 0.12), p(-0.08, 0.5)]
    } else {
        vec![p(-0.4, 0.26), p(0.44, -0.54), p(0.68, -0.72), p(0.56, -0.36), p(-0.12, 0.52)]
    };
    let edge = if gold { GOLD_DEEP } else { Color::new(0.08, 0.07, 0.08, 1.) };
    shape(&blade, lighten(col, 0.25), edge, 1.4 * w);
    let first = if heavy { p(-0.46, 0.18) } else { p(-0.4, 0.26) };
    fill(&[first, p(0.58, -0.68), p(0.28, -0.2), p(-0.12, 0.52)], lighten(col, 0.52));
    seg(p(-0.22, 0.38), p(0.54, -0.56), 1.2 * w, darken(col, 0.35));
    let guard = if gold { GOLD } else { color_u8!(222, 184, 125, 255) };
    seg(p(-0.6, 0.18), p(-0.06, 0.64), 5. * w, Color::new(0.03, 0.025, 0.025, 1.));
    seg(p(-0.6, 0.18), p(-0.06, 0.64), 3. * w, guard);
    seg(p(-0.32, 0.46), p(-0.66, 0.76), 5. * w, color_u8!(74, 45, 35, 255));
    seg(p(-0.42, 0.56), p(-0.56, 0.68), 1.5 * w, darken(guard, 0.2));
    disc(p(-0.68, 0.78), 2.5 * w, guard);
    if heavy {
        disc(p(0.12, -0.35), 2. * w, GOLD);
        disc(p(0.3, -0.48), 1.6 * w, GOLD);
    }
}

fn shield(p: &dyn Fn(f32, f32) -> Vec2, s: f32, col: Color, gold: bool) {
    let w = s / 24.;
    let edge = if gold { GOLD } else { lighten(col, 0.45) };
    shape(
        &[p(-0.58, -0.58), p(0.58, -0.58), p(0.5, 0.14), p(0., 0.7), p(-0.5, 0.14)],
        darken(col, 0.35),
        Color::new(0.02, 0.03, 0.05, 1.),
        2. * w,
    );
    shape(&[p(-0.45, -0.46), p(0., -0.46), p(0., 0.52), p(-0.38, 0.08)], lighten(col, 0.22), edge, 1.2 * w);
    shape(&[p(0., -0.46), p(0.45, -0.46), p(0.38, 0.08), p(0., 0.52)], col, edge, 1.2 * w);
    seg(p(0., -0.42), p(0., 0.5), 1.4 * w, edge);
    for x in [-0.34, 0.34] {
        disc(p(x, -0.32), 1.8 * w, edge);
    }
}

fn prism(p: &dyn Fn(f32, f32) -> Vec2, s: f32, col: Color) {
    let w = s / 24.;
    seg(p(-0.82, -0.18), p(-0.25, 0.02), 2. * w, Color::new(1., 0.95, 0.8, 0.8));
    for (k, c) in [color_u8!(255, 130, 150, 255), color_u8!(190, 160, 255, 255), color_u8!(110, 210, 255, 255)]
        .into_iter()
        .enumerate()
    {
        seg(p(0.18, 0.12), p(0.8, -0.24 + k as f32 * 0.22), 1.6 * w, c);
    }
    shape(&[p(-0.42, -0.5), p(0.34, 0.38), p(-0.56, 0.28)], darken(col, 0.25), lighten(col, 0.5), 1.3 * w);
    fill(&[p(-0.42, -0.5), p(-0.08, 0.08), p(-0.56, 0.28)], lighten(col, 0.45));
    fill(&[p(-0.42, -0.5), p(0.34, 0.38), p(-0.08, 0.08)], lighten(col, 0.15));
    seg(p(-0.42, -0.5), p(-0.08, 0.08), 1.2 * w, WHITE.with_alpha(0.65));
}

fn boot(p: &dyn Fn(f32, f32) -> Vec2, s: f32, col: Color, gold: bool) {
    let w = s / 24.;
    shape(
        &[p(-0.34, -0.66), p(0.16, -0.66), p(0.16, 0.08), p(0.66, 0.3), p(0.68, 0.54), p(-0.34, 0.54)],
        darken(col, 0.15),
        Color::new(0.025, 0.035, 0.03, 1.),
        2. * w,
    );
    fill(
        &[p(-0.24, -0.54), p(0.05, -0.54), p(0.05, 0.14), p(0.52, 0.36), p(0.1, 0.32), p(-0.24, 0.18)],
        lighten(col, 0.3),
    );
    let trim = if gold { GOLD } else { lighten(col, 0.5) };
    seg(p(-0.36, -0.62), p(0.18, -0.62), 3. * w, trim);
    seg(p(-0.38, 0.48), p(0.7, 0.48), 4. * w, Color::new(0.05, 0.055, 0.045, 1.));
    seg(p(-0.32, 0.42), p(0.62, 0.42), 1.5 * w, darken(trim, 0.15));
    for k in 0..3 {
        let k = k as f32;
        seg(p(-0.26, -0.34 + k * 0.18), p(0.12, -0.26 + k * 0.16), 1.4 * w, trim);
    }
    seg(p(-0.68, 0.06), p(-0.46, 0.06), 1.5 * w, col.with_alpha(0.7));
    seg(p(-0.74, 0.24), p(-0.46, 0.24), 1.5 * w, col.with_alpha(0.45));
}

fn fang(p: &dyn Fn(f32, f32) -> Vec2, s: f32, col: Color) {
    let w = s / 24.;
    shape(
        &[p(-0.38, -0.52), p(0.34, -0.44), p(0.24, -0.02), p(0.02, 0.64), p(-0.08, 0.76), p(-0.14, 0.2), p(-0.34, -0.1)],
        color_u8!(241, 222, 190, 255),
        color_u8!(86, 42, 46, 255),
        1.5 * w,
    );
    fill(&[p(0.12, -0.4), p(0.34, -0.44), p(0.24, -0.02), p(0.02, 0.64), p(0.06, 0.06)], color_u8!(184, 153, 139, 255));
    for k in 0..3 {
        let k = k as f32;
        seg(p(-0.38, -0.42 + k * 0.12), p(0.26, -0.34 + k * 0.1), 2.4 * w, col);
    }
    fill(&[p(0.48, 0.12), p(0.62, 0.38), p(0.48, 0.56), p(0.34, 0.38)], lighten(col, 0.2));
}

fn orb(c: Vec2, s: f32, col: Color, gold: bool, satellites: bool) {
    let w = s / 24.;
    disc(c, s * 0.53, Color::new(0.025, 0.04, 0.09, 0.95));
    disc(c, s * 0.46, darken(col, 0.2));
    disc(c + vec2(-0.1, -0.12) * s, s * 0.3, lighten(col, 0.35));
    arc(c, s * 0.65, -0.2, PI * 1.45, 1.5 * w, if gold { GOLD } else { lighten(col, 0.4) });
    disc(c + vec2(-0.17, -0.2) * s, s * 0.1, WHITE.with_alpha(0.75));
    let q = c + vec2(0.36, -0.42) * s;
    let star: Vec<Vec2> = (0..8)
        .map(|k| q + Vec2::from_angle(-PI * 0.5 + k as f32 * PI / 4.) * s * if k % 2 == 0 { 0.2 } else { 0.055 })
        .collect();
    fill(&star, Color::new(1., 0.98, 0.8, 1.));
    if satellites {
        disc(c + vec2(-0.62, 0.28) * s, s * 0.1, lighten(col, 0.45));
        disc(c + vec2(0.58, 0.34) * s, s * 0.08, GOLD);
    }
}
