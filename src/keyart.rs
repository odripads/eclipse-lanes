//! The painted key art (`assets/art`, shared with the Godot client), embedded in the
//! binary: the loading card at start-up, the backdrop of the hero select screen, and
//! a face crop of each hero's splash on the hero cards. Decoded once at start-up,
//! never during a match.
use macroquad::prelude::*;

const LOADING: &[u8] = include_bytes!("../assets/art/loading.jpg");
const MENU: &[u8] = include_bytes!("../assets/art/menu.jpg");
/// Hero splashes in `HEROES` order, one file per asset key in `contract::HERO_SLUGS`
/// (`include_bytes!` needs literal paths; the test below ties the two together).
const SPLASH: [&[u8]; 16] = [
    include_bytes!("../assets/art/veyra.jpg"),
    include_bytes!("../assets/art/mordren.jpg"),
    include_bytes!("../assets/art/aethra.jpg"),
    include_bytes!("../assets/art/grothak.jpg"),
    include_bytes!("../assets/art/sable.jpg"),
    include_bytes!("../assets/art/pyra.jpg"),
    include_bytes!("../assets/art/thorne.jpg"),
    include_bytes!("../assets/art/grimjaw.jpg"),
    include_bytes!("../assets/art/morwen.jpg"),
    include_bytes!("../assets/art/brannoc.jpg"),
    include_bytes!("../assets/art/kessa.jpg"),
    include_bytes!("../assets/art/haldor.jpg"),
    include_bytes!("../assets/art/yselle.jpg"),
    include_bytes!("../assets/art/wenna.jpg"),
    include_bytes!("../assets/art/bramgar.jpg"),
    include_bytes!("../assets/art/vespera.jpg"),
];
/// Each splash's face (head and shoulders), in its 1280x720 pixels.
const FACE: [(f32, f32); 16] = [
    (1000., 170.),
    (875., 130.),
    (905., 240.),
    (815., 200.),
    (960., 200.),
    (930., 110.),
    (910., 160.),
    (910., 200.),
    (950., 130.),
    (890., 190.),
    (875., 245.),
    (815., 85.),
    (905., 85.),
    (875., 185.),
    (800., 210.),
    (890., 150.),
];
/// Card art size (1440x900 screen units): the crop is scaled to this once, on the CPU.
pub const CARD: (u32, u32) = (220, 112);

/// The decoded art; any piece that fails to decode is `None` and its screen falls back
/// to the procedural look.
#[derive(Default)]
pub struct KeyArt {
    pub menu: Option<Texture2D>,
    pub cards: Vec<Option<Texture2D>>,
}

impl KeyArt {
    pub fn load() -> Self {
        Self {
            menu: texture(MENU),
            cards: (0..SPLASH.len()).map(card).collect(),
        }
    }
    pub fn card(&self, hero: usize) -> Option<&Texture2D> {
        self.cards.get(hero).and_then(|c| c.as_ref())
    }
}

fn decode(bytes: &[u8]) -> Option<image::RgbaImage> {
    image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg)
        .ok()
        .map(|i| i.to_rgba8())
}

fn upload(img: &image::RgbaImage) -> Texture2D {
    let t = Texture2D::from_rgba8(img.width() as u16, img.height() as u16, img.as_raw());
    t.set_filter(FilterMode::Linear);
    t
}

fn texture(bytes: &[u8]) -> Option<Texture2D> {
    decode(bytes).map(|i| upload(&i))
}

/// The loading card's art (decoded first, for the first frame).
pub fn loading() -> Option<Texture2D> {
    texture(LOADING)
}

/// The region of a `w` x `h` splash around hero `h`'s face with the card's aspect.
fn face_crop(hero: usize, w: u32, h: u32) -> (u32, u32, u32, u32) {
    let cw = 560u32.min(w);
    let ch = (cw as f32 * CARD.1 as f32 / CARD.0 as f32) as u32;
    let (fx, fy) = FACE[hero];
    let x = (fx - cw as f32 * 0.5).clamp(0., (w - cw) as f32) as u32;
    // the face a third of the way down, so the shoulders show
    let y = (fy - ch as f32 * 0.36).clamp(0., (h - ch) as f32) as u32;
    (x, y, cw, ch)
}

fn card(hero: usize) -> Option<Texture2D> {
    let img = decode(SPLASH[hero])?;
    let (x, y, w, h) = face_crop(hero, img.width(), img.height());
    let crop = image::imageops::crop_imm(&img, x, y, w, h).to_image();
    let small =
        image::imageops::resize(&crop, CARD.0, CARD.1, image::imageops::FilterType::Triangle);
    Some(upload(&small))
}

/// Draw `t` covering `r` (cropping the overflow), `focus` (0..1) picking the part kept.
pub fn cover(t: &Texture2D, r: Rect, focus: Vec2, tint: Color) {
    let size = t.size();
    let k = (r.w / size.x).max(r.h / size.y);
    let src = vec2(r.w, r.h) / k;
    let at = (size - src) * focus.clamp(Vec2::ZERO, Vec2::ONE);
    draw_texture_ex(
        t,
        r.x,
        r.y,
        tint,
        DrawTextureParams {
            dest_size: Some(vec2(r.w, r.h)),
            source: Some(Rect::new(at.x, at.y, src.x, src.y)),
            ..Default::default()
        },
    );
}

/// A vertical scrim over `r`: `c` from alpha `a0` at the top to `a1` at the bottom,
/// eased (smoothstep), as one vertex-coloured mesh so no seam shows between bands.
pub fn shade(r: Rect, c: Color, a0: f32, a1: f32) {
    const ROWS: u16 = 16;
    let mut vertices = Vec::with_capacity(2 * (ROWS as usize + 1));
    let mut indices = Vec::with_capacity(6 * ROWS as usize);
    for i in 0..=ROWS {
        let t = i as f32 / ROWS as f32;
        let col = c.with_alpha(a0 + (a1 - a0) * t * t * (3. - 2. * t));
        let y = r.y + r.h * t;
        vertices.push(Vertex::new(r.x, y, 0., 0., 0., col));
        vertices.push(Vertex::new(r.x + r.w, y, 0., 0., 0., col));
        if i < ROWS {
            let k = 2 * i;
            indices.extend_from_slice(&[k, k + 1, k + 2, k + 1, k + 3, k + 2]);
        }
    }
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: None,
    });
}

#[test]
fn every_painting_decodes_at_1280x720_and_every_face_crop_fits() {
    for (name, bytes) in [("loading", LOADING), ("menu", MENU)].into_iter().chain(
        SPLASH
            .iter()
            .enumerate()
            .map(|(i, b)| (eclipse_lanes::contract::HERO_SLUGS[i], *b)),
    ) {
        let img = decode(bytes).unwrap_or_else(|| panic!("{name} does not decode"));
        assert_eq!((img.width(), img.height()), (1280, 720), "{name}");
    }
    for h in 0..SPLASH.len() {
        let (x, y, w, ch) = face_crop(h, 1280, 720);
        assert!(x + w <= 1280 && y + ch <= 720, "hero {h}");
        let (fx, fy) = FACE[h];
        assert!(
            (x as f32..(x + w) as f32).contains(&fx) && (y as f32..(y + ch) as f32).contains(&fy)
        );
    }
}

/// Each embedded splash is the file its hero's asset key names, so the display names can
/// change without touching the art.
#[test]
fn splashes_are_keyed_by_hero_slug() {
    use eclipse_lanes::contract::{HEROES, HERO_SLUGS};
    assert_eq!(SPLASH.len(), HERO_SLUGS.len());
    assert_eq!(SPLASH.len(), HEROES.len());
    for (i, slug) in HERO_SLUGS.iter().enumerate() {
        let path = format!("{}/assets/art/{slug}.jpg", env!("CARGO_MANIFEST_DIR"));
        let disk = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert!(SPLASH[i] == disk.as_slice(), "SPLASH[{i}] is not {path}");
    }
}
