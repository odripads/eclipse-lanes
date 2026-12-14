//! The painted ability icons and the baked HUD chrome, shared with the Godot client:
//!   - assets/icons/spells/<hero>.png: 256 px sheets of four 128 px paintings, Q top
//!     left, W top right, E bottom left, R bottom right (godot/tools/slice_icons.gd);
//!   - assets/icons/items/<item name>.png (optional): a painting that replaces an item's
//!     procedural illustration, named as in `slug`;
//!   - assets/icons/ui/*.png (godot/tools/bake_ui.gd): the gold and ornate ability
//!     frames, a tintable bevel, the 256-frame cooldown sweep mask, glow, ring, sheen and
//!     the empty-slot inset.
//!
//! build.rs embeds them; `preload` uploads each once behind the loading card, with
//! mipmaps, plus a greyed copy of every sheet for unlearned and out-of-mana abilities.
//! Each icon on screen is then one textured quad. A hero without a sheet keeps its
//! procedural glyph and a missing chrome texture falls back to plain lines (icons.rs).
use super::*;
use macroquad::miniquad::{MipmapFilterMode, TextureAccess, TextureParams, TextureSource};
use std::cell::RefCell;

include!(concat!(env!("OUT_DIR"), "/icons.rs"));

/// One painting in a sheet (px).
const CELL: f32 = 128.;
/// The icon fills the middle 192 px of bevel*.png and 184 px of ornate_gold.png (256 px
/// textures), so a frame round icon rect r covers r grown by these fractions of its width.
const BEVEL_PAD: f32 = 32. / 192.;
const ORNATE_PAD: f32 = 36. / 184.;
/// glow.png and ring.png: the button fills the middle 80 px of 128.
const GLOW_PAD: f32 = 24. / 80.;
/// sweep.png: 256 frames of 64 px, 16 to a row; frame k covers what is still recharging
/// when k / 255 of the cooldown is left.
const SWEEP_FRAMES: usize = 256;
const SWEEP_CELL: f32 = 64.;

#[derive(Default)]
struct Paint {
    /// Per hero, in `HEROES` order: the sheet and its greyed copy.
    sheets: Vec<Option<[Texture2D; 2]>>,
    /// Per item, in `SHOP` order: its painting, when one is embedded.
    items: Vec<Option<Texture2D>>,
    /// The chrome, by file name.
    chrome: Vec<(&'static str, Texture2D)>,
}

thread_local! {
    static PAINT: RefCell<Paint> = RefCell::new(Paint::default());
}

/// An item name as its painting's file name: "Ember Blade" -> "ember_blade".
pub fn slug(name: &str) -> String {
    name.to_lowercase()
        .replace(' ', "_")
        .chars()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
        .collect()
}

fn decode(bytes: &[u8]) -> Option<Image> {
    Image::from_file_with_format(bytes, Some(ImageFormat::Png)).ok()
}

/// A static texture with a full mipmap chain, so the paintings stay clean at the small
/// sizes (status icons, recipe parts) the HUD draws them at.
fn upload(img: &Image) -> Texture2D {
    let ctx = unsafe { get_internal_gl() }.quad_context;
    let id = ctx.new_texture(
        TextureAccess::Static,
        TextureSource::Bytes(&img.bytes),
        TextureParams {
            width: img.width as u32,
            height: img.height as u32,
            mipmap_filter: MipmapFilterMode::Linear,
            allocate_mipmaps: true,
            ..Default::default()
        },
    );
    ctx.texture_generate_mipmaps(id);
    Texture2D::from_miniquad_texture(id)
}

/// The greyed copy: darker, flatter and nearly colourless, as the Godot client's
/// `Image.adjust_bcs(0.86, 0.92, 0.12)`.
fn grey(img: &Image) -> Image {
    let mut out = img.clone();
    for px in out.bytes.chunks_exact_mut(4) {
        let mut c = [px[0], px[1], px[2]].map(|v| v as f32 / 255. * 0.86);
        c = c.map(|v| 0.5 + (v - 0.5) * 0.92);
        let mean = (c[0] + c[1] + c[2]) / 3.;
        for (k, v) in c.iter().enumerate() {
            px[k] = ((mean + (v - mean) * 0.12).clamp(0., 1.) * 255.).round() as u8;
        }
    }
    out
}

/// Upload every embedded painting and chrome texture. Needs a live GL context.
pub fn preload() {
    PAINT.with(|p| {
        let mut p = p.borrow_mut();
        p.sheets = HEROES
            .iter()
            .map(|h| {
                let name = h.to_lowercase();
                let img = decode(SHEETS.iter().find(|s| s.0 == name)?.1)?;
                (img.width as f32 >= CELL * 2. && img.height as f32 >= CELL * 2.)
                    .then(|| [upload(&img), upload(&grey(&img))])
            })
            .collect();
        p.items = SHOP
            .iter()
            .map(|it| {
                let name = slug(it.0);
                ITEM_ART
                    .iter()
                    .find(|s| s.0 == name)
                    .and_then(|s| decode(s.1))
                    .map(|img| upload(&img))
            })
            .collect();
        p.chrome = CHROME
            .iter()
            .filter_map(|&(n, b)| Some((n, upload(&decode(b)?))))
            .collect();
    });
}

/// Heroes with a painted sheet, by name.
pub fn painted() -> Vec<&'static str> {
    PAINT.with(|p| {
        let p = p.borrow();
        HEROES
            .iter()
            .enumerate()
            .filter(|(h, _)| p.sheets.get(*h).is_some_and(|s| s.is_some()))
            .map(|(_, n)| *n)
            .collect()
    })
}

fn quad(tex: &Texture2D, r: Rect, source: Option<Rect>, tint: Color, flip_x: bool) {
    draw_texture_ex(
        tex,
        r.x,
        r.y,
        tint,
        DrawTextureParams {
            dest_size: Some(r.size()),
            source,
            flip_x,
            ..Default::default()
        },
    );
}

/// Run `f` with chrome texture `name`; false when it isn't embedded.
fn with_chrome(name: &str, f: impl FnOnce(&Texture2D)) -> bool {
    PAINT.with(|p| {
        p.borrow()
            .chrome
            .iter()
            .find(|c| c.0 == name)
            .map(|c| f(&c.1))
            .is_some()
    })
}

/// Where ability `slot` sits in a sheet: Q top left, W top right, E bottom left, R bottom
/// right, inset a texel so mipmaps don't pull in the neighbouring painting.
fn cell_src(slot: usize) -> Rect {
    let s = slot.min(3);
    Rect::new(
        (s % 2) as f32 * CELL + 1.,
        (s / 2) as f32 * CELL + 1.,
        CELL - 2.,
        CELL - 2.,
    )
}

/// Ability `slot` of `hero` painted into `r` (the greyed copy when `grey`), tinted.
/// False when the hero has no sheet: the caller draws the procedural glyph.
pub fn spell(hero: usize, slot: usize, r: Rect, grey: bool, tint: Color) -> bool {
    PAINT.with(|p| {
        let p = p.borrow();
        let Some(Some(sheet)) = p.sheets.get(hero) else {
            return false;
        };
        quad(&sheet[grey as usize], r, Some(cell_src(slot)), tint, false);
        true
    })
}

/// Item `k`'s painting in `r`, tinted; false without one.
pub fn item(k: usize, r: Rect, tint: Color) -> bool {
    PAINT.with(|p| {
        let p = p.borrow();
        let Some(Some(tex)) = p.items.get(k) else {
            return false;
        };
        quad(tex, r, None, tint, false);
        true
    })
}

/// The cooldown sweep over `r` with `left` (0..1) still to go: the dark part shrinks as
/// the clock hand turns clockwise from 12 o'clock. `mirror` turns it the other way, so
/// the dark part grows clockwise from 12 o'clock as `left` rises (a buff's elapsed time).
/// False without the mask: the caller draws the fan.
pub fn sweep(r: Rect, left: f32, c: Color, mirror: bool) -> bool {
    if left <= 0. {
        return true;
    }
    let k =
        ((left.min(1.) * (SWEEP_FRAMES - 1) as f32).round() as usize).clamp(1, SWEEP_FRAMES - 1);
    let src = Rect::new(
        (k % 16) as f32 * SWEEP_CELL,
        (k / 16) as f32 * SWEEP_CELL,
        SWEEP_CELL,
        SWEEP_CELL,
    );
    with_chrome("sweep", |t| quad(t, r, Some(src), c, mirror))
}

/// The gold ability frame round icon rect `r` (the ornate one for an ultimate), tinted.
pub fn frame(r: Rect, ornate: bool, tint: Color) {
    let grow = r.w * if ornate { ORNATE_PAD } else { BEVEL_PAD };
    let drawn = with_chrome(if ornate { "ornate_gold" } else { "bevel_gold" }, |t| {
        quad(
            t,
            Rect::new(r.x - grow, r.y - grow, r.w + grow * 2., r.h + grow * 2.),
            None,
            tint,
            false,
        )
    });
    if !drawn {
        let c = Color::new(GOLD.r * tint.r, GOLD.g * tint.g, GOLD.b * tint.b, tint.a);
        draw_rectangle_lines(r.x - 1., r.y - 1., r.w + 2., r.h + 2., 3., c);
    }
}

/// The neutral steel bevel round `r`, tinted (item tiers).
pub fn bevel(r: Rect, tint: Color) {
    let grow = r.w * BEVEL_PAD;
    let drawn = with_chrome("bevel", |t| {
        quad(
            t,
            Rect::new(r.x - grow, r.y - grow, r.w + grow * 2., r.h + grow * 2.),
            None,
            tint,
            false,
        )
    });
    if !drawn {
        draw_rectangle_lines(r.x - 1., r.y - 1., r.w + 2., r.h + 2., 2., tint);
    }
}

fn soft(name: &str, r: Rect, c: Color, grow: f32) {
    let half = r.size() * 0.5 * grow;
    let pad = half.x * 2. * GLOW_PAD;
    let box_ = Rect::new(
        r.center().x - half.x - pad,
        r.center().y - half.y - pad,
        (half.x + pad) * 2.,
        (half.y + pad) * 2.,
    );
    if !with_chrome(name, |t| quad(t, box_, None, c, false)) {
        let b = Rect::new(
            r.center().x - half.x,
            r.center().y - half.y,
            half.x * 2.,
            half.y * 2.,
        );
        if name == "glow" {
            draw_rectangle(b.x, b.y, b.w, b.h, c.with_alpha(c.a * 0.4));
        } else {
            draw_rectangle_lines(b.x, b.y, b.w, b.h, 2., c);
        }
    }
}

/// A soft glow filling `r` and spreading past it (hover, flashes); `grow` scales it.
pub fn glow(r: Rect, c: Color, grow: f32) {
    soft("glow", r, c, grow);
}

/// A soft outline on `r`'s edge; `grow` scales it (the ready pulse).
pub fn ring(r: Rect, c: Color, grow: f32) {
    soft("ring", r, c, grow);
}

/// A diagonal sheen crossing `r`: `phase` 0..1 slides it from the left edge to the right.
pub fn sheen(r: Rect, phase: f32, alpha: f32) {
    if phase <= 0. || phase >= 1. {
        return;
    }
    let src = Rect::new(128. * (1. - phase), 0., 64., 64.);
    with_chrome("sheen", |t| {
        quad(t, r, Some(src), Color::new(1., 1., 1., alpha), false)
    });
}

/// An empty inventory slot: recessed slate with a faint engraved star.
pub fn empty_slot(r: Rect) {
    if !with_chrome("slot_empty", |t| quad(t, r, None, WHITE, false)) {
        draw_rectangle(r.x, r.y, r.w, r.h, Color::from_hex(0x0d1820));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The slicer's record of each source painting (godot/tools/slice_icons.gd): per hero,
    /// four slots of 16 "rrggbb" mean colours on a 4x4 grid. Read with string splits:
    /// every quoted token that isn't six hex digits names the next hero.
    fn fingerprints() -> Vec<(String, Vec<[f32; 3]>)> {
        let text = include_str!("../../assets/icons/spells/fingerprints.json");
        let mut out: Vec<(String, Vec<[f32; 3]>)> = vec![];
        for tok in text.split('"').skip(1).step_by(2) {
            if tok.len() == 6 && tok.chars().all(|c| c.is_ascii_hexdigit()) {
                let v = |k: usize| u8::from_str_radix(&tok[k..k + 2], 16).unwrap() as f32;
                out.last_mut()
                    .expect("a colour before any hero")
                    .1
                    .push([v(0), v(2), v(4)]);
            } else {
                out.push((tok.to_string(), vec![]));
            }
        }
        out
    }

    /// The 4x4 grid of mean colours of region `src` of `img`, as the slicer measures it.
    fn grid(img: &Image, src: Rect) -> Vec<[f32; 3]> {
        let step = src.w / 4.;
        let mut out = vec![];
        for gy in 0..4 {
            for gx in 0..4 {
                let (mut sum, mut n) = ([0f32; 3], 0.);
                for y in
                    (src.y + gy as f32 * step) as usize..(src.y + (gy + 1) as f32 * step) as usize
                {
                    for x in (src.x + gx as f32 * step) as usize
                        ..(src.x + (gx + 1) as f32 * step) as usize
                    {
                        let i = (y * img.width as usize + x) * 4;
                        for c in 0..3 {
                            sum[c] += img.bytes[i + c] as f32;
                        }
                        n += 1.;
                    }
                }
                out.push(sum.map(|v| v / n));
            }
        }
        out
    }

    fn rms(a: &[[f32; 3]], b: &[[f32; 3]]) -> f32 {
        let d: f32 = a
            .iter()
            .zip(b)
            .map(|(p, q)| (0..3).map(|c| (p[c] - q[c]).powi(2)).sum::<f32>())
            .sum();
        (d / (a.len() * 3) as f32).sqrt()
    }

    /// Every painted hero (one with a fingerprint record) has a sheet, and the cell
    /// `spell` draws for each slot is that slot's painting: nearer its own record than
    /// any other slot's, and close to it. A hero with no painting yet has neither, and
    /// keeps its procedural glyphs (icons.rs); the original ten are all painted.
    #[test]
    fn each_slot_draws_its_own_painting() {
        let fps = fingerprints();
        let mut worst = 0f32;
        let mut cells = 0;
        for h in HEROES {
            let name = h.to_lowercase();
            if !fps.iter().any(|f| f.0 == name) {
                assert!(
                    !SHEETS.iter().any(|s| s.0 == name),
                    "{name} has a sheet but no fingerprint record"
                );
                continue;
            }
            let sheet = SHEETS
                .iter()
                .find(|s| s.0 == name)
                .unwrap_or_else(|| panic!("no sheet for {name}"));
            let img = decode(sheet.1).expect("sheet decodes");
            assert!(
                img.width >= 256 && img.height >= 256,
                "{name} sheet is {}x{}",
                img.width,
                img.height
            );
            let fp = &fps
                .iter()
                .find(|f| f.0 == name)
                .unwrap_or_else(|| panic!("no record for {name}"))
                .1;
            assert_eq!(fp.len(), 64, "{name}: four slots of 16 colours");
            for slot in 0..4 {
                let g = grid(&img, cell_src(slot));
                let own = rms(&g, &fp[slot * 16..slot * 16 + 16]);
                for other in (0..4).filter(|&o| o != slot) {
                    let d = rms(&g, &fp[other * 16..other * 16 + 16]);
                    assert!(
                        own < d,
                        "{name} slot {slot} looks like slot {other} ({own:.1} vs {d:.1})"
                    );
                }
                assert!(
                    own <= 8.,
                    "{name} slot {slot} is {own:.1} of 255 from its painting"
                );
                worst = worst.max(own);
                cells += 1;
            }
        }
        assert!(cells >= 40, "only {cells} painted cells");
        eprintln!("painted sheets: {cells} cells, worst colour distance {worst:.1} of 255");
    }

    #[test]
    fn item_names_slug_like_the_godot_client() {
        assert_eq!(slug("Ember Blade"), "ember_blade");
        assert_eq!(slug("Gloamwell's Favor"), "gloamwells_favor");
    }
}
