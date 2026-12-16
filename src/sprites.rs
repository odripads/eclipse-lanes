//! Pre-rendered 3D sprites.
//!
//! The C++ forge (`tools/forge`) bakes every unit, structure and prop into an atlas
//! `assets/units/<name>.png` plus a manifest `<name>.txt` (format in tools/forge/README.md).
//! `build.rs` embeds all of them; atlases are decoded once behind the loading card.
//! Heroes without a forge atlas fall back to the older KayKit bakes in assets/heroes.
use crate::contract::*;
use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

const EMBEDDED: &[(&str, &str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/units.rs"));

#[derive(Clone, Debug)]
struct Anim {
    first: usize,
    count: usize,
    fps: f32,
    looped: bool,
    release: Option<usize>,
}

struct Atlas {
    tex: Texture2D,
    cell: f32,
    anchor: Vec2,
    scale: f32,
    dirs: usize,
    cols: usize,
    anims: HashMap<String, Anim>,
}

impl Atlas {
    fn parse(manifest: &str, png: &[u8]) -> Option<Self> {
        // The bakes have very dark midtones, especially on the backs of
        // heroes. Lift them once on upload, keeping transparency untouched.
        let mut image = Image::from_file_with_format(png, Some(ImageFormat::Png)).ok()?;
        let lift: [u8; 256] =
            std::array::from_fn(|i| ((i as f32 / 255.).powf(0.66) * 255.).round() as u8);
        for pixel in image.get_image_data_mut() {
            if pixel[3] != 0 {
                for c in &mut pixel[..3] {
                    *c = lift[*c as usize];
                }
            }
        }
        let mut a = Atlas {
            tex: Texture2D::from_image(&image),
            cell: 128.,
            anchor: vec2(64., 100.),
            scale: 1.,
            dirs: 1,
            cols: 16,
            anims: HashMap::new(),
        };
        a.tex.set_filter(FilterMode::Linear);
        for line in manifest.lines() {
            let line = line.split('#').next().unwrap_or("");
            let w: Vec<&str> = line.split_whitespace().collect();
            let num = |i: usize| w.get(i).and_then(|s| s.parse::<f32>().ok());
            match w.first().copied() {
                Some("cell") => a.cell = num(1)?,
                Some("anchor") => a.anchor = vec2(num(1)?, num(2)?),
                Some("scale") => a.scale = num(1)?,
                Some("dirs") => a.dirs = num(1)? as usize,
                Some("cols") => a.cols = num(1)? as usize,
                Some("anim") if w.len() >= 6 => {
                    a.anims.insert(
                        w[1].to_string(),
                        Anim {
                            first: num(2)? as usize,
                            count: (num(3)? as usize).max(1),
                            fps: num(4)?.max(0.1),
                            looped: w[5] == "loop",
                            release: w.get(6).and_then(|s| s.parse().ok()),
                        },
                    );
                }
                _ => {}
            }
        }
        Some(a)
    }

    /// Map an 8-way direction (0 = north, clockwise) to (rendered direction, mirrored).
    fn dir(&self, d8: usize) -> (usize, bool) {
        match self.dirs {
            1 => (0, false),
            5 if d8 > 4 => (8 - d8, true),
            5 => (d8, false),
            n => (d8 % n, false),
        }
    }

    fn draw(&self, frame: usize, d8: usize, at: Vec2, size: f32, tint: Color) {
        let (d, flip) = self.dir(d8);
        let src = Rect::new(
            (frame % self.cols) as f32 * self.cell,
            ((frame / self.cols) * self.dirs + d) as f32 * self.cell,
            self.cell,
            self.cell,
        );
        let k = self.scale * size;
        let ax = if flip {
            self.cell - self.anchor.x
        } else {
            self.anchor.x
        };
        draw_texture_ex(
            &self.tex,
            at.x - ax * k,
            at.y - self.anchor.y * k,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(self.cell * k, self.cell * k)),
                source: Some(src),
                flip_x: flip,
                ..Default::default()
            },
        );
    }

    /// Frame index of `anim` at `t` seconds (once-anims hold their last frame).
    fn frame_at(&self, anim: &Anim, t: f32) -> usize {
        let f = (t.max(0.) * anim.fps) as usize;
        anim.first
            + if anim.looped {
                f % anim.count
            } else {
                f.min(anim.count - 1)
            }
    }

    /// Frame for an attack/cast at `phase` 0..1 so that the anim's release frame lands
    /// exactly when the simulation releases (`release` fraction of the phase).
    fn frame_phase(&self, anim: &Anim, phase: f32, release: f32) -> usize {
        let last = (anim.count - 1) as f32;
        let r = anim.release.unwrap_or(anim.count / 2) as f32;
        let release = release.clamp(0.05, 0.95);
        let f = if phase < release {
            phase / release * r
        } else {
            r + (phase - release) / (1. - release) * (last - r)
        };
        anim.first + (f.round() as usize).min(anim.count - 1)
    }
}

struct Track {
    pos: Vec2,
    walked: f32,
    still: f32,
    died: Option<f64>,
}

thread_local! {
    static ATLASES: RefCell<HashMap<&'static str, Option<Atlas>>> = RefCell::new(HashMap::new());
    static TRACK: RefCell<HashMap<usize, Track>> = RefCell::new(HashMap::new());
    static LEGACY: [Texture2D; 3] = {
        let tex = |bytes: &[u8]| {
            let t = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
            t.set_filter(FilterMode::Linear);
            t
        };
        [
            tex(include_bytes!("../assets/heroes/hero0.png")),
            tex(include_bytes!("../assets/heroes/hero1.png")),
            tex(include_bytes!("../assets/heroes/hero2.png")),
        ]
    };
}

fn with_atlas<R>(name: &str, f: impl FnOnce(&Atlas) -> R) -> Option<R> {
    ATLASES.with(|cache| {
        let mut cache = cache.borrow_mut();
        let key = EMBEDDED.iter().find(|e| e.0 == name)?.0;
        let entry = cache.entry(key).or_insert_with(|| {
            let (_, txt, png) = EMBEDDED.iter().find(|e| e.0 == key)?;
            Atlas::parse(txt, png)
        });
        entry.as_ref().map(f)
    })
}

/// Decode every embedded atlas (and the legacy hero sheets) up front. Loading lazily meant
/// multi-megabyte PNG decodes and texture uploads in the middle of a match frame: a visible
/// hitch, and on that frame the UI text rendered as black boxes.
pub fn preload() {
    for e in EMBEDDED {
        with_atlas(e.0, |_| ());
    }
    LEGACY.with(|_| ());
    OUTLINE.with(|_| ());
    crate::terrain::fill_forest(
        eclipse_lanes::layout::forest_fill()
            .iter()
            .map(|f| (f.pos, 62. * f.scale, f.rot.to_bits(), f.variant as u8)),
    );
    crate::terrain::ensure_ground();
}

/// Direction index (0 = up, clockwise) for a screen-space facing vector.
fn direction8(f: Vec2) -> usize {
    if f.length_squared() < 1e-4 {
        return 4;
    }
    let a = f.y.atan2(f.x) + std::f32::consts::FRAC_PI_2;
    ((a / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as usize
}

/// Updates and returns (moving, distance walked, seconds since death).
fn track(u: &Unit) -> (bool, f32, Option<f32>) {
    TRACK.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 6000 {
            m.clear();
        }
        let now = get_time();
        let e = m.entry(u.id).or_insert(Track {
            pos: u.pos,
            walked: 0.,
            still: 1.,
            died: None,
        });
        let step = e.pos.distance(u.pos);
        if step > 0.05 && step < 80. {
            e.walked += step;
            e.still = 0.;
        } else {
            e.still += get_frame_time();
        }
        e.pos = u.pos;
        if u.hp <= 0. {
            e.died.get_or_insert(now);
        } else {
            e.died = None;
        }
        (e.still < 0.12, e.walked, e.died.map(|t| (now - t) as f32))
    })
}

pub fn visual_scale(kind: Kind) -> f32 {
    match kind {
        Kind::Hero(_) => 1.6,
        Kind::Melee | Kind::Ranged => 1.3,
        Kind::Tower | Kind::Core | Kind::Ward | Kind::Courier => 1.,
        Kind::Neutral(_) | Kind::Boss => 1.3 * wild(kind).map_or(1., |w| w.0),
    }
}

/// Jungle creatures and the river boss wear a lane creep's body until they have
/// art of their own: scaled to their size and washed in warm ochre (the boss in
/// deep river teal). Size factor and tint; None for every other unit.
pub fn wild(kind: Kind) -> Option<(f32, Color)> {
    match kind {
        Kind::Neutral(n) => Some((
            (eclipse_lanes::sim::NEUTRALS[n].radius / 18.).powf(0.7),
            Color::from_rgba(240, 196, 128, 255),
        )),
        Kind::Boss => Some((2.4, Color::from_rgba(132, 196, 200, 255))),
        _ => None,
    }
}

/// Bramgar and Vespera have no atlas of their own in this client: they wear the
/// druid's and the hexer's.
const HERO_ATLAS: [&str; 16] = [
    "hero0", "hero1", "hero2", "hero3", "hero4", "hero5", "hero6", "hero7", "hero8", "hero9",
    "hero10", "hero11", "hero12", "hero13", "hero6", "hero8",
];

/// Sprite scale and height above the ground anchor, measured on the standing
/// frame. The larger weapons and the stairs on the cores extend below the feet.
pub fn size(kind: Kind, summon: bool) -> (f32, f32) {
    if summon {
        return (1.22, 87.);
    }
    match kind {
        Kind::Hero(h) => {
            let scale = match h {
                3 => 1.15,
                7 => 1.26,
                9 => 1.74,
                _ => 1.48,
            };
            (
                scale,
                [
                    67., 65., 71., 91., 60., 71., 69., 72., 62., 47., 66., 69., 71., 66., 69., 62.,
                ][h] * scale,
            )
        }
        Kind::Tower => (0.80, 182.),
        Kind::Core => (0.74, 158.),
        Kind::Melee | Kind::Ranged => (1.03, 49.),
        Kind::Ward => (1., 44.),
        Kind::Neutral(_) | Kind::Boss => {
            let w = wild(kind).map_or(1., |w| w.0);
            (1.03 * w, 49. * w)
        }
        Kind::Courier => (1., 40.),
    }
}

fn atlas_name(u: &Unit, summon: bool) -> &'static str {
    if summon {
        return "summon_treant";
    }
    match u.kind {
        Kind::Hero(h) => HERO_ATLAS[h],
        Kind::Melee => ["creep_dawn_melee", "creep_dusk_melee"][u.team],
        Kind::Ranged => ["creep_dawn_ranged", "creep_dusk_ranged"][u.team],
        Kind::Tower => ["tower_dawn", "tower_dusk"][u.team],
        Kind::Core => ["core_dawn", "core_dusk"][u.team],
        // drawn by `art::ward`
        Kind::Ward => "ward",
        Kind::Neutral(n) if eclipse_lanes::sim::NEUTRALS[n].missile > 0. => "creep_dusk_ranged",
        Kind::Neutral(_) => "creep_dusk_melee",
        Kind::Boss => "creep_dawn_melee",
        // no atlas: drawn procedurally (`art::courier`)
        Kind::Courier => "courier",
    }
}

/// Where each hero's face sits in its atlas (the facing frame): centre x, top, edge.
const FACE: [(f32, f32, f32); 16] = [
    (94., 46., 52.),
    (96., 43., 56.),
    (96., 53., 54.),
    (96., 62., 66.),
    (93., 61., 48.),
    (96., 48., 57.),
    (95., 62., 59.),
    (92., 72., 53.),
    (96., 68., 53.),
    (96., 59., 56.),
    (96., 80., 50.),
    (96., 74., 48.),
    (96., 70., 56.),
    (96., 78., 50.),
    (95., 62., 59.),
    (96., 68., 53.),
];

/// Use an actual facing camera crop of each hero, including in the tiny roster.
pub fn bust(h: usize, r: Rect) -> bool {
    with_atlas(HERO_ATLAS[h], |a| {
        let (cx, top, edge) = FACE[h];
        draw_texture_ex(
            &a.tex,
            r.x,
            r.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(r.size()),
                source: Some(Rect::new(
                    cx - edge * 0.5,
                    a.dir(4).0 as f32 * a.cell + top,
                    edge,
                    edge,
                )),
                ..Default::default()
            },
        );
    })
    .is_some()
}

/// The same face cropped to a disc of radius `rad` round `c` (minimap heroes): one
/// textured fan, built on the stack.
pub fn bust_disc(h: usize, c: Vec2, rad: f32) -> bool {
    const N: usize = 20;
    with_atlas(HERO_ATLAS[h], |a| {
        let (cx, top, edge) = FACE[h];
        let size = a.tex.size();
        let mid = vec2(cx, a.dir(4).0 as f32 * a.cell + top + edge * 0.5);
        let vert = |p: Vec2, uv: Vec2| Vertex::new2(p.extend(0.), uv, WHITE);
        let mut verts = [vert(c, mid / size); N + 1];
        for k in 0..N {
            let d = Vec2::from_angle(std::f32::consts::TAU * k as f32 / N as f32);
            verts[k + 1] = vert(c + d * rad, (mid + d * edge * 0.5) / size);
        }
        let mut idx = [0u16; N * 3];
        for k in 0..N {
            idx[k * 3] = 0;
            idx[k * 3 + 1] = (k + 1) as u16;
            idx[k * 3 + 2] = ((k + 1) % N + 1) as u16;
        }
        let gl = unsafe { get_internal_gl() }.quad_gl;
        gl.texture(Some(&a.tex));
        gl.draw_mode(DrawMode::Triangles);
        gl.geometry(&verts, &idx);
        gl.texture(None);
    })
    .is_some()
}

// A two-pixel silhouette traced directly from the current animated frame.
// This costs one extra material switch only on the highlighted units.
fn outline() -> Option<Material> {
    use macroquad::miniquad::*;
    load_material(
        ShaderSource::Glsl {
            vertex: r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
uniform mat4 Model, Projection;
varying highp vec2 uv;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.);
    uv = texcoord;
}"#,
            fragment: r#"#version 100
varying highp vec2 uv;
uniform sampler2D Texture;
uniform highp vec2 stepUV;
uniform lowp vec4 rim;
uniform lowp float flash;
uniform lowp float fade;
void main() {
    lowp vec4 sprite = texture2D(Texture, uv);
    highp vec2 x = vec2(stepUV.x, 0.);
    highp vec2 y = vec2(0., stepUV.y);
    lowp float edge = max(max(texture2D(Texture, uv+x).a, texture2D(Texture, uv-x).a),
                          max(texture2D(Texture, uv+y).a, texture2D(Texture, uv-y).a));
    lowp vec3 body = mix(sprite.rgb, vec3(1.0, 0.97, 0.9), flash);
    gl_FragColor = vec4(mix(rim.rgb, body, sprite.a), max(sprite.a, rim.a*edge) * fade);
}"#,
        },
        MaterialParams {
            uniforms: vec![
                UniformDesc::new("stepUV", UniformType::Float2),
                UniformDesc::new("rim", UniformType::Float4),
                UniformDesc::new("flash", UniformType::Float1),
                UniformDesc::new("fade", UniformType::Float1),
            ],
            pipeline_params: PipelineParams {
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::Value(BlendValue::SourceAlpha),
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .ok()
}

thread_local! {
    static OUTLINE: Option<Material> = outline();
}

/// Ground contact shadow and team ring for a unit of the given footprint.
fn ground(u: &Unit, r: f32, ring: bool) {
    draw_ellipse(
        u.pos.x + r * 0.22,
        u.pos.y + r * 0.12,
        r * 1.08,
        r * 0.42,
        0.,
        Color::from_rgba(8, 14, 18, 120),
    );
    if ring {
        let c = if u.id == 0 {
            crate::GOLD
        } else {
            crate::TEAM[u.team]
        };
        draw_ellipse(u.pos.x, u.pos.y + 1., r, r * 0.42, 0., c.with_alpha(0.14));
        draw_ellipse_lines(
            u.pos.x,
            u.pos.y + 1.,
            r,
            r * 0.42,
            0.,
            2.5,
            c.with_alpha(0.8),
        );
    }
}

/// How a unit is drawn beyond its animation.
#[derive(Clone, Copy, Default)]
pub struct Look {
    /// Outline colour (hover, selection, the player's hero).
    pub rim: Option<Color>,
    /// Hit flash, 0..1 toward white.
    pub flash: f32,
    /// Seconds into the death animation, overriding the tracked time (the closing shot).
    pub dead_for: Option<f32>,
}

/// Draw unit `i` from its forge atlas, animated from the sim's attack and cast phases.
/// Returns false when no atlas exists for this unit (caller falls back to procedural
/// drawing).
pub fn unit(g: &Game, i: usize, time: f32, cast_at: Option<f32>, look: Look) -> bool {
    let rim = look.rim;
    let u = &g.units[i];
    let summon = g.summon_owner(i).is_some();
    let name = atlas_name(u, summon);
    let attack = g.attack_phase(i);
    let release = g.attack_release(i);
    let cast = g
        .cast_phase(i)
        .map(|(_, elapsed, point)| 0.45 * elapsed / point.max(0.01))
        .or_else(|| {
            cast_at
                .map(|t| 0.45 + (g.time - t) * 2.)
                .filter(|t| *t < 1.)
        });
    if !EMBEDDED.iter().any(|e| e.0 == name) {
        return match u.kind {
            Kind::Hero(h) if u.hp > 0. => {
                legacy_hero(u, h, time, attack);
                true
            }
            _ => false,
        };
    }
    let (moving, walked, dead) = track(u);
    let dead = look.dead_for.or(dead);
    let structure = matches!(u.kind, Kind::Tower | Kind::Core);
    if dead.is_some_and(|t| t > 2.5) && !structure {
        return true;
    }
    let vs = size(u.kind, summon).0;
    with_atlas(name, |a| {
        let pick = |n: &str| a.anims.get(n).or_else(|| a.anims.get("idle"));
        let frame = if let Some(t) = dead {
            let Some(an) = a.anims.get(if structure { "destroyed" } else { "death" }) else {
                return;
            };
            a.frame_at(an, t)
        } else if let (Some(t), Some(an)) = (cast, a.anims.get("cast")) {
            a.frame_phase(an, t, 0.45)
        } else if attack >= 0. && a.anims.contains_key("attack") {
            a.frame_phase(&a.anims["attack"], attack, release)
        } else if moving && a.anims.contains_key("run") {
            let an = &a.anims["run"];
            // Advance by distance so feet don't slide: ~330 units/s at the baked fps.
            a.frame_at(an, walked / (330. * vs))
        } else if let Some(an) = pick("idle") {
            a.frame_at(an, time + u.id as f32 * 0.37)
        } else {
            return;
        };
        // footprint by unit kind, not atlas cell size (cells grow to fit big swings)
        let foot = match u.kind {
            Kind::Hero(_) => 24. * vs,
            _ if summon => 32.,
            Kind::Melee | Kind::Ranged | Kind::Neutral(_) | Kind::Boss => 18. * vs,
            Kind::Tower => 66.,
            Kind::Core => 111.,
            Kind::Ward => 12.,
            Kind::Courier => 12.,
        };
        if dead.is_none() {
            ground(u, foot, matches!(u.kind, Kind::Hero(_)) || summon);
        }
        let fade = dead.map_or(1., |t| {
            if structure {
                1.
            } else {
                (2.5 - t).clamp(0., 1.)
            }
        });
        // In flight: the body arcs up and over while its shadow glides to the landing
        let aloft = g.inner.ex[i].aloft;
        let lift = if aloft > 0. {
            (std::f32::consts::PI * (1. - aloft / eclipse_lanes::sim::SKYFALL_TIME)).sin() * 220.
        } else {
            0.
        };
        let at = u.pos - vec2(0., lift);
        let wash = wild(u.kind).map_or(WHITE, |w| w.1);
        let draw = |tint: Color| {
            let tint = Color::new(tint.r * wash.r, tint.g * wash.g, tint.b * wash.b, tint.a);
            a.draw(frame, direction8(u.facing), at, vs, tint)
        };
        let rim = rim.filter(|_| dead.is_none());
        let flash = if dead.is_none() { look.flash } else { 0. };
        if rim.is_some() || flash > 0. {
            OUTLINE.with(|mat| {
                if let Some(mat) = mat {
                    let c = rim.unwrap_or(Color::new(0., 0., 0., 0.));
                    let d = 3. / (vs * a.scale);
                    mat.set_uniform("stepUV", vec2(d / a.tex.width(), d / a.tex.height()));
                    mat.set_uniform("rim", vec4(c.r, c.g, c.b, c.a));
                    mat.set_uniform("flash", flash);
                    mat.set_uniform("fade", fade);
                    gl_use_material(mat);
                    draw(WHITE);
                    gl_use_default_material();
                } else {
                    draw(WHITE.with_alpha(fade));
                }
            });
        } else {
            draw(WHITE.with_alpha(fade));
        }
    })
    .is_some()
}

/// Weight the canopy by overlap in projected screen space, including a tree
/// rooted well south of a unit. The rim fades gradually as the unit moves.
fn cover(tree: Vec2, size: f32, p: Vec2, height: f32) -> f32 {
    let d = tree - p;
    if d.y < 0. {
        return 0.;
    }
    let x = (d.x.abs() - height * 0.26).max(0.);
    let y = (size * 126. - d.y).clamp(0., height) + d.y - size * 126.;
    let r = vec2(x, y).length() / (size * 89.);
    ((1.25 - r) * 2.2).clamp(0., 1.)
}

pub fn scenery(prop: &crate::terrain::Prop, g: &Game, units: &[(usize, &Unit)]) {
    let Some((name, at, variant, size)) = prop.sprite() else {
        return crate::terrain::draw_prop(prop, g.time);
    };
    let tree = name.starts_with("tree");
    // Forest trees a touch smaller than baked, so heroes read at Dota-like
    // proportions (trees about twice a hero's height).
    let size = if tree { size * 0.86 } else { size };
    let mut opacity = 1f32;
    if tree {
        for &(i, u) in units {
            if u.pos.y > at.y {
                break;
            }
            if u.hp <= 0. || (u.pos.x - at.x).abs() > 180. || at.y - u.pos.y > 310. {
                continue;
            }
            let height = self::size(u.kind, g.summon_owner(i).is_some()).1;
            opacity = opacity.min(1. - 0.87 * cover(at, size, u.pos, height));
        }
    }
    let drawn = with_atlas(name, |a| {
        let idle = &a.anims["idle"];
        let v = (variant.wrapping_mul(2654435761) >> 8) % idle.count;
        let light = 0.97 + v as f32 * 0.006;
        a.draw(
            idle.first + v,
            4,
            at,
            size,
            Color::new(light, light, light, opacity),
        );
    });
    if drawn.is_none() {
        crate::terrain::draw_prop(prop, g.time);
    }
}
// ---------------------------------------------------------------- legacy KayKit heroes
// 160px cells, 12 columns; frame k, direction d at column k % 12, row (k / 12) * 8 + d.
// Frames: 0..4 idle, 4..14 run, 14..24 attack.

/// Heroes without art of their own borrow the legacy body closest to their
/// build (0 archer, 1 warrior, 2 mage) in their own colour and size.
const LEGACY_LOOK: [(usize, [u8; 3], f32); 10] = [
    (0, [255, 255, 255], 1.),
    (1, [255, 255, 255], 1.),
    (2, [255, 255, 255], 1.),
    (1, [176, 160, 140], 1.15), // Tor: stone
    (1, [236, 136, 220], 0.92), // Mortessa: magenta
    (2, [255, 156, 96], 0.96),  // Embra: flame
    (2, [150, 230, 128], 1.03), // Sylvarch: leaf
    (1, [255, 108, 96], 1.1),   // Mogrul: blood
    (2, [126, 236, 214], 0.98), // Malvessa: spectral
    (0, [178, 150, 136], 1.12), // Kardun: gunmetal
];

fn legacy_hero(u: &Unit, hero: usize, time: f32, attack: f32) {
    let (body, [r, g, b], grow) = LEGACY_LOOK[hero.min(LEGACY_LOOK.len() - 1)];
    let (moving, walked, _) = track(u);
    let vs = visual_scale(u.kind);
    let frame = if attack >= 0.0 {
        14 + 2 + ((attack * 8.0) as usize).min(7)
    } else if moving {
        4 + ((walked / (17.0 * vs)) as usize) % 10
    } else {
        ((time * 5.0 + u.id as f32 * 0.37) as usize) % 4
    };
    ground(u, 24. * vs, true);
    let size = 150. * vs * grow;
    LEGACY.with(|t| {
        let src = Rect::new(
            (frame % 12) as f32 * 160.,
            ((frame / 12) * 8 + direction8(u.facing)) as f32 * 160.,
            160.,
            160.,
        );
        draw_texture_ex(
            &t[body],
            u.pos.x - size * 0.5,
            u.pos.y - size * 0.72,
            Color::from_rgba(r, g, b, 255),
            DrawTextureParams {
                dest_size: Some(vec2(size, size)),
                source: Some(src),
                ..Default::default()
            },
        );
    });
}
