//! Audio: recorded effects and announcer lines (generated with ElevenLabs, see assets/sfx/README.md),
//! driven by the simulation's cue stream.
use eclipse_lanes::contract::{Game, Kind};
use eclipse_lanes::items;
use eclipse_lanes::sim::{Cue, Heard, PIN_TIME};
use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};

macro_rules! clips {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_bytes!(concat!("../assets/sfx/", $name, ".wav")) as &[u8])),*]
    };
}

const CLIPS: &[(&str, &[u8])] = clips![
    "alarm",
    "arrow_hit",
    "arrow_rain",
    "artillery",
    "blink",
    "boulder",
    "bow_shot",
    "buy",
    "cannon_shot",
    "claw_hit_a",
    "claw_hit_b",
    "coins",
    "creep_death_a",
    "creep_death_b",
    "dash",
    "deny",
    "error",
    "fire_explode",
    "fire_mote",
    "forest_ambience",
    "frost",
    "grenade",
    "heal",
    "hero_death",
    "hex",
    "horn",
    "inferno",
    "level_up",
    "magic_cast",
    "magic_hit",
    "meteor",
    "poison",
    "quake",
    "roar",
    "roots",
    "shadow_strike",
    "shield",
    "sword_hit_a",
    "sword_hit_b",
    "tower_fall",
    "tower_shot",
    "ui_click",
    "whirlwind",
    "wraiths",
    "vo_battle",
    "vo_defeat",
    "vo_double",
    "vo_enemy_slain",
    "vo_first_blood",
    "vo_penta",
    "vo_quad",
    "vo_streak3",
    "vo_streak4",
    "vo_streak5",
    "vo_streak6",
    "vo_streak7",
    "vo_streak8",
    "vo_streak9",
    "vo_streak_broken",
    "vo_tower_attack",
    "vo_tower_lost",
    "vo_tower_won",
    "vo_triple",
    "vo_victory",
    "vo_welcome",
    "vo_you_fell",
];

/// Music (ElevenLabs Music, OGG Vorbis, 90 s loops).
const MUSIC: &[(&str, &[u8])] = &[
    ("music_menu", include_bytes!("../assets/music/menu.ogg")),
    ("music_battle", include_bytes!("../assets/music/battle.ogg")),
];

/// What is looping in the background.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    Silent,
    Menu,
    Battle,
}

impl Scene {
    /// Looped layers and their volumes.
    fn layers(self) -> &'static [(&'static str, f32)] {
        match self {
            Scene::Silent => &[],
            Scene::Menu => &[("music_menu", 0.42)],
            Scene::Battle => &[("music_battle", 0.12), ("forest_ambience", 0.16)],
        }
    }
}

/// Spell sound per hero (docs/heroes.md order) and slot Q W E R.
const SPELL_SFX: [[&str; 4]; 10] = [
    ["bow_shot", "dash", "dash", "arrow_rain"],
    ["sword_hit_b", "shield", "dash", "quake"],
    ["frost", "heal", "blink", "meteor"],
    ["boulder", "shield", "quake", "quake"],
    ["shadow_strike", "blink", "poison", "hex"],
    ["fire_explode", "inferno", "dash", "inferno"],
    ["roots", "heal", "roots", "roots"],
    ["whirlwind", "roar", "quake", "roar"],
    ["magic_cast", "hex", "frost", "wraiths"],
    ["cannon_shot", "grenade", "dash", "artillery"],
];

/// Basic-attack launch sound for ranged heroes (None = melee, sound plays on impact).
const LAUNCH_SFX: [Option<&str>; 10] = [
    Some("bow_shot"),
    None,
    Some("magic_cast"),
    None,
    None,
    Some("fire_mote"),
    Some("bow_shot"),
    None,
    Some("magic_cast"),
    Some("cannon_shot"),
];

/// Impact sound per hero basic attack.
const IMPACT_SFX: [&str; 10] = [
    "arrow_hit",
    "sword_hit_a",
    "magic_hit",
    "boulder",
    "sword_hit_b",
    "magic_hit",
    "arrow_hit",
    "sword_hit_a",
    "magic_hit",
    "magic_hit",
];

/// Ducking: incidental sounds (attacks, tower shots, creep deaths) drop to `DUCK_GAIN`
/// for `DUCK_TIME` s after a big event (a hero or structure falling, an ultimate going
/// off or landing, a pin, a bind breaking, the Gloamwell claimed), easing back over the
/// last half. Same numbers as the Godot client's sfx.gd.
const DUCK_GAIN: f32 = 0.45;
const DUCK_TIME: f64 = 0.7;
/// A bind that ends with more than this many seconds left broke (`counterplay`).
const BIND_SNAP: f32 = 0.2;
/// The Gloamwell claimed: ours bright, theirs dark (layered clips; this client has no
/// playback rate, so it layers where Godot also shifts pitch).
const CLAIM_OURS: [&str; 2] = ["level_up", "shield"];
const CLAIM_THEIRS: [&str; 2] = ["hex", "quake"];
/// Stoneweight's count passing its first and second third (a rumble growing), the pin
/// landing, and a Nightbound bind breaking.
const PIN_STEP_SFX: [(&str, f32); 3] = [("", 0.), ("quake", 0.22), ("quake", 0.4)];
const PIN_SFX: [&str; 2] = ["boulder", "quake"];
const BIND_BREAK_SFX: [&str; 2] = ["blink", "hex"];

pub struct Audio {
    clips: HashMap<&'static str, (Sound, f32)>,
    st: RefCell<Mix>,
}

struct Mix {
    muted: bool,
    /// Last play time per clip, for rate limiting.
    last: HashMap<&'static str, f64>,
    /// Pending announcer lines; one plays at a time.
    voice: VecDeque<&'static str>,
    voice_until: f64,
    seen: u64,
    /// Background scene wanted, and the layers actually looping now.
    scene: Scene,
    looping: Vec<&'static str>,
    wave_seen: usize,
    duck_until: f64,
    /// Per hero, last frame: the pin count's third (0-2), bind seconds left, and
    /// whether its counterplay row was known at all.
    pin_step: [u8; 10],
    bind_left: [f32; 10],
    row_seen: [bool; 10],
}

fn wav_seconds(b: &[u8]) -> f32 {
    // 16-bit mono PCM written by ffmpeg: find the "data" chunk.
    let rate = u32::from_le_bytes([b[24], b[25], b[26], b[27]]) as f32;
    let mut i = 12;
    while i + 8 <= b.len() {
        let size = u32::from_le_bytes([b[i + 4], b[i + 5], b[i + 6], b[i + 7]]) as f32;
        if &b[i..i + 4] == b"data" {
            return size / (2. * rate);
        }
        i += 8 + size as usize;
    }
    1.
}

impl Audio {
    pub async fn new() -> Self {
        let mut clips = HashMap::new();
        for &(name, bytes) in CLIPS {
            if let Ok(s) = load_sound_from_bytes(bytes).await {
                clips.insert(name, (s, wav_seconds(bytes)));
            }
        }
        for &(name, bytes) in MUSIC {
            if let Ok(s) = load_sound_from_bytes(bytes).await {
                clips.insert(name, (s, 90.));
            }
        }
        Self {
            clips,
            st: RefCell::new(Mix {
                muted: std::env::var_os("ECLIPSE_SMOKE").is_some(),
                last: HashMap::new(),
                voice: VecDeque::new(),
                voice_until: 0.,
                seen: 0,
                scene: Scene::Silent,
                looping: Vec::new(),
                wave_seen: 0,
                duck_until: 0.,
                pin_step: [0; 10],
                bind_left: [0.; 10],
                row_seen: [false; 10],
            }),
        }
    }

    pub fn muted(&self) -> bool {
        self.st.borrow().muted
    }

    /// Duck incidental sounds for `DUCK_TIME` from now.
    fn duck(&self) {
        self.st.borrow_mut().duck_until = get_time() + DUCK_TIME;
    }

    /// An incidental sound: `play`, ducked under a recent big event.
    fn play_minor(&self, name: &'static str, volume: f32, gap: f64) {
        let left = self.st.borrow().duck_until - get_time();
        let k = if left <= 0. {
            1.
        } else {
            let t = (left / (DUCK_TIME * 0.5)).clamp(0., 1.) as f32;
            1. + (DUCK_GAIN - 1.) * t
        };
        self.play(name, volume * k, gap);
    }

    /// `name` when this build has that clip, else `fallback`.
    fn or_else(&self, name: &'static str, fallback: &'static str) -> &'static str {
        if self.clips.contains_key(name) {
            name
        } else {
            fallback
        }
    }

    /// Play a clip now at `volume` unless it played within `gap` seconds.
    fn play(&self, name: &'static str, volume: f32, gap: f64) {
        let mut st = self.st.borrow_mut();
        if st.muted || volume < 0.02 {
            return;
        }
        let now = get_time();
        if st.last.get(name).is_some_and(|&t| now - t < gap) {
            return;
        }
        if let Some((s, _)) = self.clips.get(name) {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume: volume.min(1.),
                },
            );
            st.last.insert(name, now);
        }
    }

    /// Interface sound (not positional).
    pub fn ui(&self, name: &'static str) {
        let v = match name {
            "ui_click" => 0.35,
            "error" => 0.3,
            _ => 0.55,
        };
        self.play(name, v, 0.05);
    }

    /// Queue an announcer line; drops duplicates already waiting and caps the backlog.
    pub fn announce(&self, line: &'static str) {
        let mut st = self.st.borrow_mut();
        if !st.muted && !st.voice.contains(&line) && st.voice.len() < 3 {
            st.voice.push_back(line);
        }
    }

    /// Start a new match: reset cue tracking, greet, start battle music and ambience.
    pub fn match_start(&self) {
        {
            let mut st = self.st.borrow_mut();
            st.seen = 0;
            st.wave_seen = 0;
            st.voice.clear();
            st.voice_until = 0.;
        }
        self.announce("vo_welcome");
        self.set_scene(Scene::Battle);
    }

    pub fn set_scene(&self, scene: Scene) {
        {
            let mut st = self.st.borrow_mut();
            if scene == Scene::Menu {
                st.voice.clear();
            }
            st.scene = scene;
        }
        self.sync_loops();
    }

    /// Start and stop looped layers so they match the scene (nothing loops while muted).
    fn sync_loops(&self) {
        let mut st = self.st.borrow_mut();
        let want: &[(&str, f32)] = if st.muted { &[] } else { st.scene.layers() };
        let looping = std::mem::take(&mut st.looping);
        for name in looping {
            if want.iter().any(|&(n, _)| n == name) {
                st.looping.push(name);
            } else if let Some((s, _)) = self.clips.get(name) {
                stop_sound(s);
            }
        }
        for &(name, volume) in want {
            if st.looping.contains(&name) {
                continue;
            }
            if let Some((s, _)) = self.clips.get(name) {
                play_sound(
                    s,
                    PlaySoundParams {
                        looped: true,
                        volume,
                    },
                );
                st.looping.push(name);
            }
        }
    }

    pub fn toggle_mute(&self) {
        {
            let mut st = self.st.borrow_mut();
            st.muted = !st.muted;
            if st.muted {
                st.voice.clear();
            }
        }
        self.sync_loops();
    }

    /// Consume new simulation cues. `listener` is the camera centre, `me` the player's unit index.
    pub fn react(&self, g: &Game, listener: Vec2, me: usize) {
        let my_team = g.units[me].team;
        let (fresh, first_wave): (Vec<_>, bool) = {
            let mut st = self.st.borrow_mut();
            let fresh = g.cues_since(st.seen).copied().collect();
            st.seen = g.inner.cue_seq;
            let first = st.wave_seen == 0 && g.inner.wave > 0;
            st.wave_seen = g.inner.wave;
            (fresh, first)
        };
        if first_wave {
            self.play("horn", 0.5, 1.);
            self.announce("vo_battle");
        }
        // Positional falloff: full inside the view, fading out by ~1.6 screens away.
        let near = |p: Vec2| {
            let d = p.distance(listener);
            (1. - (d - 650.) / 1100.).clamp(0., 1.)
        };
        let hero = |i: usize| match g.units.get(i).map(|u| u.kind) {
            Some(Kind::Hero(h)) => Some(h % 10),
            _ => None,
        };
        let kind = |i: usize| g.units.get(i).map(|u| u.kind);
        // big events this frame duck the frame's incidental hits too
        let big = fresh.iter().any(|c| {
            c.heard_by(my_team) == Heard::Seen
                && match c.cue {
                    Cue::ShrineClaim { .. } | Cue::TowerFall { .. } => true,
                    Cue::Death { unit, .. } => !matches!(kind(unit), Some(Kind::Melee | Kind::Ranged) | None),
                    Cue::Cast { src, slot } | Cue::SpellImpact { src, slot } => slot == 3 && hero(src).is_some(),
                    _ => false,
                }
        });
        if big {
            self.duck();
        }
        for c in fresh {
            // fog of war: only what our team saw happen; an enemy hero falling in
            // the fog is announced without a sound from where it fell
            let heard = c.heard_by(my_team);
            if heard == Heard::Hidden {
                continue;
            }
            let v = near(c.pos);
            match c.cue {
                Cue::AttackStart { .. } => {}
                Cue::AttackRelease { src, .. } => match kind(src) {
                    Some(Kind::Hero(_)) => {
                        if let Some(name) = hero(src).and_then(|h| LAUNCH_SFX[h]) {
                            let mine = if src == me { 1.25 } else { 1. };
                            self.play_minor(name, 0.38 * v * mine, 0.05);
                        }
                    }
                    Some(Kind::Tower) | Some(Kind::Core) => self.play_minor("tower_shot", 0.5 * v, 0.1),
                    Some(Kind::Ranged) => {
                        let name = if g.units[src].team == 0 {
                            "magic_cast"
                        } else {
                            "bow_shot"
                        };
                        self.play_minor(name, 0.12 * v, 0.12);
                    }
                    _ => {}
                },
                Cue::AttackHit { src, tgt } => {
                    let mine = src == me || tgt == me;
                    let boost = if mine { 1.3 } else { 1. };
                    match kind(src) {
                        Some(Kind::Hero(_)) => {
                            let name = IMPACT_SFX[hero(src).unwrap_or(0)];
                            self.play_minor(name, 0.42 * v * boost, 0.04);
                        }
                        Some(Kind::Melee) => {
                            let name = match (g.units[src].team, c.time as i32 % 2) {
                                (0, 0) => "sword_hit_a",
                                (0, _) => "sword_hit_b",
                                (_, 0) => "claw_hit_a",
                                _ => "claw_hit_b",
                            };
                            self.play_minor(name, 0.13 * v * boost, 0.09);
                        }
                        Some(Kind::Tower) | Some(Kind::Core) => {
                            self.play_minor("magic_hit", 0.35 * v * boost, 0.1)
                        }
                        _ => self.play_minor("arrow_hit", 0.1 * v * boost, 0.1),
                    }
                }
                Cue::Cast { src, slot } => {
                    if let Some(h) = hero(src) {
                        let mine = if src == me { 1.2 } else { 1. };
                        self.play(SPELL_SFX[h][slot.min(3)], 0.55 * v * mine, 0.05);
                    }
                }
                Cue::Death { unit, killer } => match kind(unit) {
                    Some(Kind::Hero(_)) => {
                        if heard == Heard::Seen {
                            self.play("hero_death", 0.6 * v.max(0.35), 0.1);
                        }
                        if unit == me {
                            self.announce("vo_you_fell");
                        } else if killer == me {
                            self.announce("vo_enemy_slain");
                        }
                    }
                    Some(Kind::Tower) | Some(Kind::Core) => {
                        self.play("tower_fall", 0.8 * v.max(0.4), 0.3)
                    }
                    _ => {
                        let name = if c.time as i32 % 2 == 0 {
                            "creep_death_a"
                        } else {
                            "creep_death_b"
                        };
                        self.play_minor(name, 0.14 * v, 0.15);
                    }
                },
                // a hero or courier kill pays far more than a creep: its own chime
                Cue::Bounty { src, gold } if src == me => {
                    let name = if gold >= 100 { self.or_else("bounty", "coins") } else { "coins" };
                    self.play(name, 0.45, 0.05)
                }
                Cue::Deny { src, .. } => {
                    let mine = if src == me { 1. } else { 0.5 };
                    self.play("deny", 0.4 * v * mine, 0.1)
                }
                // each item with a use has its clip (an older one while it is missing)
                Cue::ItemUse { src, slot } => {
                    let mine = if src == me { 1.2 } else { 1. };
                    let k = items::ACTIVE_ITEMS[slot.min(items::ACTIVES - 1)];
                    let (name, fallback) = items::item_sound(k);
                    self.play(self.or_else(name, fallback), 0.5 * v * mine, 0.05)
                }
                Cue::Miss { src, tgt } => {
                    let mine = if src == me || tgt == me { 1.2 } else { 1. };
                    self.play("miss", 0.4 * v * mine, 0.08)
                }
                Cue::Crit { src, tgt } => {
                    let mine = if src == me || tgt == me { 1.2 } else { 1. };
                    self.play("crit", 0.5 * v * mine, 0.06)
                }
                Cue::Bash { src, tgt } => {
                    let mine = if src == me || tgt == me { 1.2 } else { 1. };
                    self.play(self.or_else("stun_bash", "boulder"), 0.5 * v * mine, 0.06)
                }
                Cue::Delivered { unit } if unit == me => self.play("buy", 0.4, 0.2),
                // the Gloamwell: public news, heard wherever the camera is
                Cue::ShrineRise { .. } => self.play("quake", 0.3, 1.),
                Cue::ShrineClaim { team } => {
                    for clip in if team == my_team { CLAIM_OURS } else { CLAIM_THEIRS } {
                        self.play(clip, 0.5, 1.);
                    }
                }
                Cue::LevelUp { unit } if unit == me => self.play("level_up", 0.5, 0.2),
                Cue::FirstBlood { .. } => self.announce("vo_first_blood"),
                Cue::MultiKill { n, .. } => self.announce(match n {
                    2 => "vo_double",
                    3 => "vo_triple",
                    4 => "vo_quad",
                    _ => "vo_penta",
                }),
                Cue::StreakBroken { .. } => self.announce("vo_streak_broken"),
                Cue::Streak { n, .. } => {
                    let line = match n {
                        0..=2 => None,
                        3 => Some("vo_streak3"),
                        4 => Some("vo_streak4"),
                        5 => Some("vo_streak5"),
                        6 => Some("vo_streak6"),
                        7 => Some("vo_streak7"),
                        8 => Some("vo_streak8"),
                        _ => Some("vo_streak9"),
                    };
                    if let Some(l) = line {
                        self.announce(l);
                    }
                }
                Cue::TowerFall { team } => self.announce(if team == my_team {
                    "vo_tower_lost"
                } else {
                    "vo_tower_won"
                }),
                Cue::TowerUnderAttack { team } if team == my_team => {
                    self.play("alarm", 0.35, 5.);
                    self.announce("vo_tower_attack");
                }
                Cue::Victory { team } => {
                    self.set_scene(Scene::Silent);
                    self.st.borrow_mut().voice.clear();
                    self.announce(if team == my_team {
                        "vo_victory"
                    } else {
                        "vo_defeat"
                    });
                }
                _ => {}
            }
        }
        self.counterplay(g, listener, my_team);
        self.pump_voice();
    }

    /// Stoneweight and Nightbound by ear, from `Game::counterplay` (what our side may
    /// know, so a hidden hero makes no sound): a rumble growing at each third of a
    /// hero's pin count, a crack when it pins, a snap when a bind breaks early.
    fn counterplay(&self, g: &Game, listener: Vec2, team: usize) {
        let near = |p: Vec2| (1. - (p.distance(listener) - 650.) / 1100.).clamp(0., 1.);
        for i in 0..10 {
            let row = g.counterplay(i, team);
            let v = near(g.units[i].pos).max(if i == 0 { 0.35 } else { 0. });
            let step = row.map_or(0, |r| ((r.pin / (PIN_TIME / 3.)) as u8).min(2));
            let bind = row.map_or(0., |r| r.bind);
            let (was, left, seen) = {
                let st = self.st.borrow();
                (st.pin_step[i], st.bind_left[i], st.row_seen[i])
            };
            if step > was {
                let (clip, vol) = PIN_STEP_SFX[step as usize];
                self.play(clip, vol * v, 0.2);
            } else if was == 2 && step == 0 && row.is_some() && g.inner.ex[i].stun > 0. {
                for clip in PIN_SFX {
                    self.play(clip, 0.5 * v, 0.3);
                }
                self.duck();
            }
            if row.is_some() && seen && left > BIND_SNAP && bind <= 0. {
                for clip in BIND_BREAK_SFX {
                    self.play(clip, 0.45 * v, 0.3);
                }
                self.duck();
            }
            let mut st = self.st.borrow_mut();
            st.pin_step[i] = step;
            st.bind_left[i] = bind;
            st.row_seen[i] = row.is_some();
        }
    }

    /// Start the next announcer line once the previous one has finished.
    fn pump_voice(&self) {
        let now = get_time();
        let line = {
            let mut st = self.st.borrow_mut();
            if now < st.voice_until || st.muted {
                return;
            }
            let Some(line) = st.voice.pop_front() else {
                return;
            };
            let len = self.clips.get(line).map_or(1., |c| c.1);
            st.voice_until = now + len as f64 + 0.15;
            line
        };
        self.play(line, 0.85, 0.);
    }
}
