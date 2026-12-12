//! Pre-rendered 3D sprites.
//!
//! The C++ forge (`tools/forge`) bakes every unit, structure and prop into an atlas
//! `assets/units/<name>.png` plus a manifest `<name>.txt` (format in tools/forge/README.md).
//! `build.rs` embeds all of them; atlases are decoded lazily on first use.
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
        let mut a = Atlas {
            tex: Texture2D::from_file_with_format(png, Some(ImageFormat::Png)),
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
}

pub fn has(name: &str) -> bool {
    EMBEDDED.iter().any(|e| e.0 == name)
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

/// On-screen size multiplier per unit kind. Classic lane combat reads best when a hero stands
/// about a third of a ranged attack tall, and creeps a little smaller.
/// Forge atlases already carry each character's true height (Grothak 2.6 m, a creep 1.4 m),
/// so they need less boost than the small legacy sheets.
fn forge_scale(kind: Kind) -> f32 {
    match kind {
        Kind::Hero(_) => 1.3,
        Kind::Melee | Kind::Ranged => 1.15,
        Kind::Tower | Kind::Core => 1.,
    }
}

pub fn visual_scale(kind: Kind) -> f32 {
    match kind {
        Kind::Hero(_) => 1.6,
        Kind::Melee | Kind::Ranged => 1.3,
        Kind::Tower | Kind::Core => 1.,
    }
}

pub fn atlas_name(u: &Unit) -> String {
    let side = if u.team == 0 { "dawn" } else { "dusk" };
    match u.kind {
        Kind::Hero(h) => format!("hero{h}"),
        Kind::Melee => format!("creep_{side}_melee"),
        Kind::Ranged => format!("creep_{side}_ranged"),
        Kind::Tower => format!("tower_{side}"),
        Kind::Core => format!("core_{side}"),
    }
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
        let c = if u.team == 0 {
            Color::from_rgba(33, 205, 190, 255)
        } else {
            Color::from_rgba(238, 77, 86, 255)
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

/// Draw `u` from its forge atlas. `attack`/`cast` are animation phases in 0..1 (negative when
/// inactive) and `release` the phase fraction where the sim releases the attack. Returns false
/// when no atlas exists for this unit (caller falls back to procedural drawing).
pub fn unit(u: &Unit, time: f32, attack: f32, release: f32, cast: f32) -> bool {
    let name = atlas_name(u);
    if !has(&name) {
        return match u.kind {
            Kind::Hero(h) if u.hp > 0. => {
                legacy_hero(u, h, time, attack);
                true
            }
            _ => false,
        };
    }
    let (moving, walked, dead) = track(u);
    let structure = matches!(u.kind, Kind::Tower | Kind::Core);
    if dead.is_some_and(|t| t > 2.5) && !structure {
        return true;
    }
    let vs = forge_scale(u.kind);
    with_atlas(&name, |a| {
        let pick = |n: &str| a.anims.get(n).or_else(|| a.anims.get("idle"));
        let frame = if let Some(t) = dead {
            let Some(an) = a.anims.get(if structure { "destroyed" } else { "death" }) else {
                return;
            };
            a.frame_at(an, t)
        } else if attack >= 0. && a.anims.contains_key("attack") {
            a.frame_phase(&a.anims["attack"], attack, release)
        } else if cast >= 0. && a.anims.contains_key("cast") {
            a.frame_phase(&a.anims["cast"], cast, 0.45)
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
            Kind::Melee | Kind::Ranged => 16. * vs,
            Kind::Tower | Kind::Core => a.cell * a.scale * vs * 0.24,
        };
        if dead.is_none() {
            ground(u, foot.max(14.), matches!(u.kind, Kind::Hero(_)));
        }
        let fade = dead.map_or(1., |t| {
            if structure {
                1.
            } else {
                (2.5 - t).clamp(0., 1.)
            }
        });
        a.draw(
            frame,
            direction8(u.facing),
            u.pos,
            vs,
            WHITE.with_alpha(fade),
        );
    })
    .is_some()
}

#[allow(dead_code)] // wired up once forge props land
/// Static scenery prop from an atlas (`variant` picks a frame of its idle anim).
pub fn prop(name: &str, at: Vec2, variant: usize, size: f32) -> bool {
    with_atlas(name, |a| {
        let Some(an) = a.anims.get("idle") else {
            return;
        };
        a.draw(an.first + variant % an.count, 4, at, size, WHITE);
    })
    .is_some()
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
    (1, [176, 160, 140], 1.15), // Grothak: stone
    (1, [236, 136, 220], 0.92), // Sable: magenta
    (2, [255, 156, 96], 0.96),  // Pyra: flame
    (2, [150, 230, 128], 1.03), // Thorne: leaf
    (1, [255, 108, 96], 1.1),   // Grimjaw: blood
    (2, [126, 236, 214], 0.98), // Morwen: spectral
    (0, [178, 150, 136], 1.12), // Brannoc: gunmetal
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
