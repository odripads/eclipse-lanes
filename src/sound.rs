//! Audio: recorded effects, announcer lines, the player's hero voice and game-phase music
//! (generated with ElevenLabs, see assets/sfx/README.md), driven by the simulation's cue
//! stream. The 3D client's `godot/scripts/sfx.gd` follows the same rules.
//!
//! quad-snd decodes every clip to 44.1 kHz stereo floats up front, so this client keeps a
//! lean bank: the first two takes of each effect, the player's hero voice only (decoded at
//! match start), and three music beds plus the two stingers. Nothing decodes mid-match.
//!
//! The jungle: `react` routes the sim's jungle cues (`NeutralSkill`, `BossSlain`, `Pickup`,
//! `EmberSave`, `EmberRevive`, `EmberFade`, `PearlUse`, `PearlBreak`) and the attacks and
//! deaths of its creatures and Tharvok to `on_neutral_event`, `on_boss_event`,
//! `on_ember_event` and `on_pearl_event`, and `jungle` reads what our team knows of the
//! camps and Tharvok (`on_camp_spawn`, his return). The lean bank has no boss track or pit
//! ambience: Tharvok fighting near the camera drives the fight music here.
//!
//! Watchlights, misses and item passives: `react` routes `Cue::Plant` and a ward's death to
//! `on_ward_event`, and `Cue::Miss` (uphill or dodged), `Cue::Crit` and `Cue::Bash` to
//! `on_miss`, `on_crit` and `on_bash`. Each item active has its clip (`items::item_sound`).
//!
//! Pings: `Cue::Ping` (only our team hears it) plays the two-take ping chime the 3D
//! client uses, wherever the camera is.
use eclipse_lanes::contract::{Game, Kind, BASES};
use eclipse_lanes::items;
use eclipse_lanes::sim::{self, Cue, Heard, PIN_TIME};
use macroquad::audio::{
    load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound,
};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};

macro_rules! clips {
    ($ext:literal: $($name:literal),* $(,)?) => {
        &[$(($name, include_bytes!(concat!("../assets/sfx/", $name, ".", $ext)) as &[u8])),*]
    };
}

const CLIPS: &[(&str, &[u8])] = clips!["wav":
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

/// The second batch (OGG Vorbis): announcer lines, single-take effects and the first two
/// takes of each effect family (`TAKES`).
const OGG_CLIPS: &[(&str, &[u8])] = clips!["ogg":
    "vo_boss_slain_dawn",
    "vo_boss_slain_dusk",
    "vo_ember_claimed",
    "vo_ember_revive",
    "vo_ember_fades",
    "vo_boss_respawn",
    "vo_gloamwell_rises",
    "vo_gloamwell_dawn",
    "vo_gloamwell_dusk",
    "vo_wilds_awaken",
    "vo_highground_siege",
    "vo_ally_fallen",
    "vo_denied",
    "vo_comeback",
    "vo_thirty_seconds",
    "vo_choose_hero",
    "match_countdown",
    "tharvok_roar",
    "bounty_1", "bounty_2",
    "camp_respawn_1", "camp_respawn_2",
    "charm_1", "charm_2",
    "crit_1", "crit_2",
    "drake_attack_1", "drake_attack_2",
    "drake_death_1", "drake_death_2",
    "ember_fade_1", "ember_fade_2",
    "ember_pickup_1", "ember_pickup_2",
    "ember_revive_1", "ember_revive_2",
    "favor_1", "favor_2",
    "gloamwell_claim_1", "gloamwell_claim_2",
    "gloamwell_rise_1", "gloamwell_rise_2",
    "imp_attack_1", "imp_attack_2",
    "imp_death_1", "imp_death_2",
    "lantern_1", "lantern_2",
    "lynx_attack_1", "lynx_attack_2",
    "lynx_death_1", "lynx_death_2",
    "miss_1", "miss_2",
    "nightbound_bind_1", "nightbound_bind_2",
    "nightbound_break_1", "nightbound_break_2",
    "pearl_1", "pearl_2",
    "ping_1", "ping_2",
    "respawn_1", "respawn_2",
    "shaman_cast_1", "shaman_cast_2",
    "shaman_death_1", "shaman_death_2",
    "sprite_attack_1", "sprite_attack_2",
    "sprite_death_1", "sprite_death_2",
    "stoneweight_build_1", "stoneweight_build_2",
    "stoneweight_crack_1", "stoneweight_crack_2",
    "stun_bash_1", "stun_bash_2",
    "tharvok_bite_1", "tharvok_bite_2",
    "tharvok_death_1", "tharvok_death_2",
    "tharvok_shockwave_1", "tharvok_shockwave_2",
    "tharvok_slam_1", "tharvok_slam_2",
    "tower_hit_1", "tower_hit_2",
    "ui_shop_open_1", "ui_shop_open_2",
    "ward_destroy_1", "ward_destroy_2",
    "ward_plant_1", "ward_plant_2",
    "warden_attack_1", "warden_attack_2",
    "warden_death_1", "warden_death_2",
    "wayglass_1", "wayglass_2",
];

/// Effect families with several takes here: a random take plays, never the last one again.
const TAKES: &[(&str, [&str; 2])] = &[
    ("bounty", ["bounty_1", "bounty_2"]),
    ("camp_respawn", ["camp_respawn_1", "camp_respawn_2"]),
    ("charm", ["charm_1", "charm_2"]),
    ("crit", ["crit_1", "crit_2"]),
    ("drake_attack", ["drake_attack_1", "drake_attack_2"]),
    ("drake_death", ["drake_death_1", "drake_death_2"]),
    ("ember_fade", ["ember_fade_1", "ember_fade_2"]),
    ("ember_pickup", ["ember_pickup_1", "ember_pickup_2"]),
    ("ember_revive", ["ember_revive_1", "ember_revive_2"]),
    ("favor", ["favor_1", "favor_2"]),
    (
        "gloamwell_claim",
        ["gloamwell_claim_1", "gloamwell_claim_2"],
    ),
    ("gloamwell_rise", ["gloamwell_rise_1", "gloamwell_rise_2"]),
    ("imp_attack", ["imp_attack_1", "imp_attack_2"]),
    ("imp_death", ["imp_death_1", "imp_death_2"]),
    ("lantern", ["lantern_1", "lantern_2"]),
    ("lynx_attack", ["lynx_attack_1", "lynx_attack_2"]),
    ("lynx_death", ["lynx_death_1", "lynx_death_2"]),
    ("miss", ["miss_1", "miss_2"]),
    (
        "nightbound_bind",
        ["nightbound_bind_1", "nightbound_bind_2"],
    ),
    (
        "nightbound_break",
        ["nightbound_break_1", "nightbound_break_2"],
    ),
    ("pearl", ["pearl_1", "pearl_2"]),
    ("ping", ["ping_1", "ping_2"]),
    ("respawn", ["respawn_1", "respawn_2"]),
    ("shaman_cast", ["shaman_cast_1", "shaman_cast_2"]),
    ("shaman_death", ["shaman_death_1", "shaman_death_2"]),
    ("sprite_attack", ["sprite_attack_1", "sprite_attack_2"]),
    ("sprite_death", ["sprite_death_1", "sprite_death_2"]),
    (
        "stoneweight_build",
        ["stoneweight_build_1", "stoneweight_build_2"],
    ),
    (
        "stoneweight_crack",
        ["stoneweight_crack_1", "stoneweight_crack_2"],
    ),
    ("stun_bash", ["stun_bash_1", "stun_bash_2"]),
    ("tharvok_bite", ["tharvok_bite_1", "tharvok_bite_2"]),
    ("tharvok_death", ["tharvok_death_1", "tharvok_death_2"]),
    (
        "tharvok_shockwave",
        ["tharvok_shockwave_1", "tharvok_shockwave_2"],
    ),
    ("tharvok_slam", ["tharvok_slam_1", "tharvok_slam_2"]),
    ("tower_hit", ["tower_hit_1", "tower_hit_2"]),
    ("ui_shop_open", ["ui_shop_open_1", "ui_shop_open_2"]),
    ("ward_destroy", ["ward_destroy_1", "ward_destroy_2"]),
    ("ward_plant", ["ward_plant_1", "ward_plant_2"]),
    ("warden_attack", ["warden_attack_1", "warden_attack_2"]),
    ("warden_death", ["warden_death_1", "warden_death_2"]),
    ("wayglass", ["wayglass_1", "wayglass_2"]),
];

/// The hero voices (docs/heroes.md order), 24 lines each in `VOICE_LINES` order. The clips
/// live under `assets/sfx/voice/<slug>/`, keyed by `contract::HERO_SLUGS`, not the
/// display names.
const VOICE_LINES: [&str; 24] = [
    "spawn1",
    "spawn2",
    "move1",
    "move2",
    "attack",
    "kill1",
    "kill2",
    "ult1",
    "ult2",
    "death",
    "respawn",
    "level",
    "notready",
    "nomana",
    "buy",
    "lowhp",
    "deny",
    "laugh",
    "thanks",
    "boss",
    "ember",
    "taunt",
    "firstblood",
    "win",
];

macro_rules! voice {
    ($hero:literal) => {
        [
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/spawn1.ogg")) as &[u8],
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/spawn2.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/move1.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/move2.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/attack.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/kill1.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/kill2.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/ult1.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/ult2.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/death.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/respawn.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/level.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/notready.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/nomana.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/buy.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/lowhp.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/deny.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/laugh.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/thanks.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/boss.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/ember.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/taunt.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/firstblood.ogg")),
            include_bytes!(concat!("../assets/sfx/voice/", $hero, "/win.ogg")),
        ]
    };
}

const VOICE: [[&[u8]; 24]; 16] = [
    voice!("veyra"),
    voice!("mordren"),
    voice!("aethra"),
    voice!("grothak"),
    voice!("sable"),
    voice!("pyra"),
    voice!("thorne"),
    voice!("grimjaw"),
    voice!("morwen"),
    voice!("brannoc"),
    voice!("kessa"),
    voice!("haldor"),
    voice!("yselle"),
    voice!("wenna"),
    // Bramgar and Vespera borrow the druid's and the hexer's voices
    voice!("thorne"),
    voice!("morwen"),
];

/// Music (ElevenLabs Music, OGG Vorbis): the hero select (menu and results), the laning
/// bed, the mid-game and fight track, and the two stingers. (The 3D client plays the
/// full set: jungle, late game, siege, boss.)
const MUSIC: &[(&str, &[u8], f32)] = &[
    (
        "hero_select",
        include_bytes!("../assets/music/hero_select.ogg"),
        0.42,
    ),
    ("laning", include_bytes!("../assets/music/laning.ogg"), 0.18),
    (
        "battle_mid",
        include_bytes!("../assets/music/battle_mid.ogg"),
        0.22,
    ),
    (
        "victory",
        include_bytes!("../assets/music/victory.ogg"),
        0.5,
    ),
    ("defeat", include_bytes!("../assets/music/defeat.ogg"), 0.6),
];
const STINGERS: [&str; 2] = ["victory", "defeat"];
/// Seconds of a music crossfade.
const XFADE: f32 = 2.5;
/// In-match music: a state holds at least `DWELL` s before a calmer one takes over, a
/// calmer one must be wanted `CALM_HOLD` s first, and no two changes come closer than
/// `MIN_SWITCH` s (a fight may cut in after that).
const DWELL: f64 = 18.;
const CALM_HOLD: f64 = 6.;
const MIN_SWITCH: f64 = 6.;
/// Game clock (s) where the laning bed gives way to the mid game.
const MID_GAME: f32 = 600.;
/// Inside this far of a base centre is its high ground (within its inner towers).
const HIGH_GROUND_R: f32 = 950.;
const FIGHT_R: f32 = 1500.;

/// What is looping in the background.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    Silent,
    Menu,
    Battle,
}

impl Scene {
    /// Looped ambience and its volume (music runs on its own, see `Mix::tracks`).
    fn layers(self) -> &'static [(&'static str, f32)] {
        match self {
            Scene::Silent | Scene::Menu => &[],
            Scene::Battle => &[("forest_ambience", 0.16)],
        }
    }
}

/// The player's hero's line categories.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Line {
    Spawn,
    Move,
    Attack,
    Kill,
    Laugh,
    Ult,
    Death,
    Respawn,
    Level,
    NotReady,
    NoMana,
    Buy,
    LowHp,
    Deny,
    Thanks,
    Boss,
    Ember,
    Taunt,
    FirstBlood,
    Win,
}

impl Line {
    /// (lines, cooldown s, priority, chance). Priority 3+ cuts off a lower line still
    /// speaking; priority 1 or less keeps quiet while the announcer speaks.
    fn spec(self) -> (&'static [&'static str], f64, i32, f32) {
        match self {
            Line::Spawn => (&["spawn1", "spawn2"], 0., 4, 1.),
            Line::Move => (&["move1", "move2"], 8., 0, 0.5),
            Line::Attack => (&["attack"], 8., 0, 0.5),
            Line::Kill => (&["kill1", "kill2"], 4., 3, 1.),
            Line::Laugh => (&["laugh", "taunt"], 4., 3, 1.),
            Line::Ult => (&["ult1", "ult2"], 6., 3, 0.9),
            Line::Death => (&["death"], 0., 4, 1.),
            Line::Respawn => (&["respawn"], 0., 3, 1.),
            Line::Level => (&["level"], 25., 2, 1.),
            Line::NotReady => (&["notready"], 4., 1, 1.),
            Line::NoMana => (&["nomana"], 4., 1, 1.),
            Line::Buy => (&["buy"], 10., 1, 0.8),
            Line::LowHp => (&["lowhp"], 12., 2, 1.),
            Line::Deny => (&["deny"], 12., 1, 0.5),
            Line::Thanks => (&["thanks"], 25., 2, 1.),
            Line::Boss => (&["boss"], 0., 3, 1.),
            Line::Ember => (&["ember"], 0., 3, 1.),
            Line::Taunt => (&["taunt", "laugh"], 3., 2, 1.),
            Line::FirstBlood => (&["firstblood"], 0., 4, 1.),
            Line::Win => (&["win"], 0., 4, 1.),
        }
    }
}

/// Ducking (round 4): incidental sounds (attacks, tower shots, creep deaths, creature
/// attacks) drop to `DUCK_GAIN` for `DUCK_TIME` s after a big event (a hero or structure
/// falling, an ultimate going off or landing, a pin, a bind breaking, the Gloamwell
/// claimed), easing back over the last half. Same numbers as the Godot client's sfx.gd.
const DUCK_GAIN: f32 = 0.45;
const DUCK_TIME: f64 = 0.7;
/// A bind that ends with more than this many seconds left broke (`counterplay`).
const BIND_SNAP: f32 = 0.2;
/// The Gloamwell claimed: ours its chime and the Favor swell, theirs a dark low hit
/// (layered clips; this client has no playback rate, so it layers where Godot also
/// shifts pitch).
const CLAIM_OURS: [&str; 2] = ["gloamwell_claim", "favor"];
const CLAIM_THEIRS: [&str; 2] = ["hex", "quake"];
/// Landslide's count passing its first and second third (a rumble growing), a low layer
/// under the pin's `stoneweight_crack`, and a Deathmark bind breaking early.
const PIN_STEP_SFX: [(&str, f32); 3] = [("", 0.), ("quake", 0.22), ("quake", 0.4)];
const PIN_SFX: [&str; 1] = ["quake"];
const BIND_BREAK_SFX: [&str; 1] = ["nightbound_break"];

/// A kill brings a laugh or taunt instead of the kill line this often.
const KILL_LAUGH: f32 = 0.18;
const HERO_VOLUME: f32 = 0.8;

/// Tharvok, the Undertide (`on_boss_event`): his bite landing, a blow that stuns, his
/// shockwave, struck, slain (public news) and seen back in his pit by our team.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BossEvent {
    Attack,
    Bash,
    Shockwave,
    Engaged,
    Death,
    Back,
}

/// Jungle creature events (`on_neutral_event`): a ranged creature shoots, an attack lands,
/// the Stone Warden's slam or the Hollow Shaman's mend, a death.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NeutralEvent {
    Shot,
    Hit,
    Cast,
    Death,
}

/// Tide Ember events (`on_ember_event`): taken (public news), burning as its holder
/// falls, the holder rising where it fell, a held Ember running out unused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EmberEvent {
    Pickup,
    Save,
    Rise,
    Fade,
}

/// Deep Pearl events (`on_pearl_event`): taken, drunk (its heal begins), broken by a blow.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PearlEvent {
    Pickup,
    Drink,
    Break,
}

/// Jungle creatures in the sim's `NEUTRALS` order (each one's sound family), and which of
/// them shoot (their cry plays on the shot and a soft impact on the hit).
const CREATURES: [&str; 6] = ["imp", "lynx", "shaman", "warden", "sprite", "drake"];
const RANGED_CREATURES: [bool; 6] = [false, false, true, false, true, true];
/// Tharvok fighting this close to the camera drives the fight music.
const BOSS_R: f32 = 1700.;
/// A camp that fills with creatures in sight this close to the camera is heard filling.
const CAMP_HEAR_R: f32 = 1300.;

/// Spell sound per hero (docs/heroes.md order) and slot Q W E R.
const SPELL_SFX: [[&str; 4]; 16] = [
    ["bow_shot", "bow_shot", "dash", "arrow_rain"],
    ["sword_hit_b", "shield", "magic_cast", "roar"],
    ["frost", "heal", "frost", "meteor"],
    ["boulder", "shield", "quake", "stoneweight_build"],
    ["blink", "shadow_strike", "poison", "nightbound_bind"],
    ["fire_explode", "inferno", "fire_explode", "inferno"],
    ["roots", "heal", "roots", "roots"],
    ["whirlwind", "roar", "roar", "sword_hit_b"],
    ["magic_cast", "hex", "quake", "wraiths"],
    ["cannon_shot", "grenade", "artillery", "artillery"],
    ["magic_cast", "whirlwind", "roar", "blink"],
    ["whirlwind", "heal", "sword_hit_a", "roar"],
    ["frost", "shield", "magic_cast", "frost"],
    ["magic_cast", "shield", "heal", "heal"],
    ["roar", "heal", "roar", "roar"],
    ["frost", "magic_cast", "shield", "wraiths"],
];

/// Basic-attack launch sound for ranged heroes (None = melee, sound plays on impact).
const LAUNCH_SFX: [Option<&str>; 16] = [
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
    None,
    None,
    Some("magic_cast"),
    Some("magic_cast"),
    None,
    Some("magic_cast"),
];

/// Impact sound per hero basic attack.
const IMPACT_SFX: [&str; 16] = [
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
    "claw_hit_a",
    "sword_hit_b",
    "magic_hit",
    "magic_hit",
    "claw_hit_a",
    "magic_hit",
];

pub struct Audio {
    clips: HashMap<&'static str, (Sound, f32)>,
    music: HashMap<&'static str, (Sound, f32, f32)>,
    st: RefCell<Mix>,
}

/// A music track sounding: name, fade 0..1, fade direction, start time.
struct Track {
    name: &'static str,
    fade: f32,
    dir: f32,
    start: f64,
}

struct Mix {
    muted: bool,
    /// Last play time per clip, for rate limiting.
    last: HashMap<&'static str, f64>,
    /// Pending announcer lines; one plays at a time.
    voice: VecDeque<&'static str>,
    voice_until: f64,
    ann_cd: HashMap<&'static str, f64>,
    seen: u64,
    /// Background scene wanted, and the ambience actually looping now.
    scene: Scene,
    looping: Vec<&'static str>,
    wave_seen: usize,
    countdown_played: bool,
    horn_max: f32,
    said30: bool,
    listener: Vec2,
    last_take: HashMap<&'static str, usize>,
    /// The player's hero voice: its decoded lines (`VOICE_LINES` order) and channel state.
    hero: Option<usize>,
    hero_clips: Vec<Option<(Sound, f32)>>,
    hero_busy: f64,
    hero_prio: i32,
    hero_cd: HashMap<Line, f64>,
    hero_last: HashMap<Line, usize>,
    hero_pending: Option<(Line, f64)>,
    hero_want: Option<Line>,
    lowhp_armed: bool,
    /// Music: the tracks sounding (newest last) and the in-match state machine.
    tracks: Vec<Track>,
    music_name: Option<&'static str>,
    in_match: bool,
    mstate: &'static str,
    mstate_since: f64,
    want_state: &'static str,
    want_since: f64,
    music_eval: f64,
    clock: f32,
    fight_heat: f32,
    fight_until: f64,
    kills: [u32; 2],
    brawl: [u32; 2],
    brawl_before: [u32; 2],
    brawl_end: f32,
    duck_until: f64,
    /// Per hero, last frame: the pin count's third (0-2), bind seconds left, and
    /// whether its counterplay row was known at all.
    pin_step: [u8; 10],
    bind_left: [f32; 10],
    row_seen: [bool; 10],
    hg_since: f64,
    /// Tharvok: when he last fought near the camera (his roar opens a fight after a lull)
    /// and whether our team last knew him standing in his pit.
    boss_last: f64,
    boss_known_up: bool,
    /// Per camp: up as our team knew it last frame; the camps' first fill said.
    camp_up: Vec<bool>,
    wilds_awake: bool,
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

/// Length of an Ogg Vorbis file: the last page's granule position over the sample rate
/// in the identification header.
pub fn ogg_seconds(b: &[u8]) -> f32 {
    if b.len() < 64 || &b[0..4] != b"OggS" {
        return 1.;
    }
    let segs = b[26] as usize;
    let id = 27 + segs;
    if b.len() < id + 16 || &b[id + 1..id + 7] != b"vorbis" {
        return 1.;
    }
    let rate = u32::from_le_bytes([b[id + 12], b[id + 13], b[id + 14], b[id + 15]]) as f32;
    let mut i = b.len() - 4;
    while i > 0 {
        if &b[i..i + 4] == b"OggS" && i + 14 <= b.len() {
            let mut g = [0u8; 8];
            g.copy_from_slice(&b[i + 6..i + 14]);
            let granule = u64::from_le_bytes(g);
            return granule as f32 / rate.max(1.);
        }
        i -= 1;
    }
    1.
}

impl Audio {
    pub async fn new() -> Self {
        macroquad::rand::srand((get_time() * 1e6) as u64 ^ 0x9e37_79b9);
        let mut clips = HashMap::new();
        for &(name, bytes) in CLIPS {
            if let Ok(s) = load_sound_from_bytes(bytes).await {
                clips.insert(name, (s, wav_seconds(bytes)));
            }
        }
        for &(name, bytes) in OGG_CLIPS {
            if let Ok(s) = load_sound_from_bytes(bytes).await {
                clips.insert(name, (s, ogg_seconds(bytes)));
            }
        }
        let mut music = HashMap::new();
        for &(name, bytes, level) in MUSIC {
            if let Ok(s) = load_sound_from_bytes(bytes).await {
                music.insert(name, (s, ogg_seconds(bytes), level));
            }
        }
        Self {
            clips,
            music,
            st: RefCell::new(Mix {
                muted: std::env::var_os("ECLIPSE_SMOKE").is_some(),
                last: HashMap::new(),
                voice: VecDeque::new(),
                voice_until: 0.,
                ann_cd: HashMap::new(),
                seen: 0,
                scene: Scene::Silent,
                looping: Vec::new(),
                wave_seen: 0,
                countdown_played: false,
                horn_max: -1.,
                said30: false,
                listener: Vec2::splat(2400.),
                last_take: HashMap::new(),
                hero: None,
                hero_clips: Vec::new(),
                hero_busy: 0.,
                hero_prio: -1,
                hero_cd: HashMap::new(),
                hero_last: HashMap::new(),
                hero_pending: None,
                hero_want: None,
                lowhp_armed: true,
                tracks: Vec::new(),
                music_name: None,
                in_match: false,
                mstate: "",
                mstate_since: 0.,
                want_state: "",
                want_since: 0.,
                music_eval: 0.,
                clock: 0.,
                fight_heat: 0.,
                fight_until: -1.,
                kills: [0; 2],
                brawl: [0; 2],
                brawl_before: [0; 2],
                brawl_end: -1.,
                duck_until: 0.,
                pin_step: [0; 10],
                bind_left: [0.; 10],
                row_seen: [false; 10],
                hg_since: -1.,
                boss_last: -100.,
                boss_known_up: true,
                camp_up: Vec::new(),
                wilds_awake: false,
            }),
        }
    }

    pub fn muted(&self) -> bool {
        self.st.borrow().muted
    }

    /// One take of effect family `name` (random, never the last one again); other names
    /// pass through.
    fn take(&self, name: &'static str) -> &'static str {
        let Some((_, takes)) = TAKES.iter().find(|(f, _)| *f == name) else {
            return name;
        };
        let mut st = self.st.borrow_mut();
        let last = st.last_take.get(name).copied();
        let mut k = gen_range(0, takes.len());
        if Some(k) == last {
            k = (k + 1) % takes.len();
        }
        st.last_take.insert(name, k);
        takes[k]
    }

    /// Duck incidental sounds for `DUCK_TIME` from now.
    fn duck(&self) {
        self.st.borrow_mut().duck_until = get_time() + DUCK_TIME;
    }

    /// The gain incidental sounds get now: `DUCK_GAIN` just after a big event, back to 1
    /// by the end of `DUCK_TIME`.
    pub fn duck_gain(&self) -> f32 {
        let left = self.st.borrow().duck_until - get_time();
        if left <= 0. {
            1.
        } else {
            let t = (left / (DUCK_TIME * 0.5)).clamp(0., 1.) as f32;
            1. + (DUCK_GAIN - 1.) * t
        }
    }

    /// An incidental sound: `play`, ducked under a recent big event.
    fn play_minor(&self, name: &'static str, volume: f32, gap: f64) {
        self.play(name, volume * self.duck_gain(), gap);
    }

    /// Play a clip now at `volume` unless it played within `gap` seconds.
    fn play(&self, name: &'static str, volume: f32, gap: f64) {
        {
            let st = self.st.borrow();
            if st.muted || volume < 0.02 {
                return;
            }
            let now = get_time();
            if st.last.get(name).is_some_and(|&t| now - t < gap) {
                return;
            }
        }
        let file = self.take(name);
        if let Some((s, _)) = self.clips.get(file) {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume: volume.min(1.),
                },
            );
            self.st.borrow_mut().last.insert(name, get_time());
        }
    }

    /// An effect at `pos`, fading out with distance from the camera.
    fn play_at(&self, name: &'static str, pos: Vec2, volume: f32, gap: f64) {
        let v = near(pos, self.st.borrow().listener);
        self.play(name, volume * v, gap);
    }

    /// Interface sound (not positional). "buy_item" is a purchase: the buy clink and the
    /// hero's buy line.
    pub fn ui(&self, name: &'static str) {
        let (name, v) = match name {
            "ui_click" => ("ui_click", 0.35),
            "error" => ("error", 0.3),
            "buy_item" => {
                self.hero_say(Line::Buy, false);
                ("buy", 0.55)
            }
            n => (n, 0.55),
        };
        self.play(name, v, 0.05);
    }

    /// Queue an announcer line; drops duplicates already waiting and caps the backlog.
    /// A line of priority 0 is said only when the announcer is free.
    pub fn announce(&self, line: &'static str) {
        self.announce_prio(line, 1);
    }

    fn announce_prio(&self, line: &'static str, prio: i32) {
        let mut st = self.st.borrow_mut();
        if st.muted {
            return;
        }
        if prio <= 0 && (!st.voice.is_empty() || get_time() < st.voice_until) {
            return;
        }
        if !st.voice.contains(&line) && st.voice.len() < 3 {
            st.voice.push_back(line);
        }
    }

    /// Announce `line` at most once per `cooldown` seconds.
    fn announce_cd(&self, line: &'static str, cooldown: f64, prio: i32) {
        let now = get_time();
        {
            let mut st = self.st.borrow_mut();
            if st.ann_cd.get(line).is_some_and(|&t| now < t) {
                return;
            }
            st.ann_cd.insert(line, now + cooldown);
        }
        self.announce_prio(line, prio);
    }

    /// Start a new match: reset cue tracking, decode the player's hero voice, greet, start
    /// the laning music and the ambience.
    pub async fn match_start(&self, hero: usize) {
        self.set_hero(hero).await;
        {
            let mut st = self.st.borrow_mut();
            st.seen = 0;
            st.wave_seen = 0;
            st.voice.clear();
            st.voice_until = 0.;
            st.ann_cd.clear();
            st.hero_cd.clear();
            st.countdown_played = false;
            st.horn_max = -1.;
            st.said30 = false;
            st.lowhp_armed = true;
            st.kills = [0; 2];
            st.brawl_end = -1.;
            st.fight_heat = 0.;
            st.fight_until = -1.;
            st.duck_until = 0.;
            st.pin_step = [0; 10];
            st.bind_left = [0.; 10];
            st.row_seen = [false; 10];
            st.boss_last = -100.;
            st.boss_known_up = true;
            st.camp_up.clear();
            st.wilds_awake = false;
            st.in_match = true;
            st.mstate = "";
            st.hero_pending = Some((Line::Spawn, get_time() + 6.));
        }
        self.announce("vo_welcome");
        self.set_scene(Scene::Battle);
        self.set_music_state("laning", get_time());
    }

    /// Whether starting a match with `hero` decodes its voice first (show a loading card).
    pub fn voice_pending(&self, hero: usize) -> bool {
        self.st.borrow().hero != Some(hero % VOICE.len())
    }

    /// Decode hero `hero`'s 24 lines (once per hero; a new hero replaces the old voice).
    /// Runs behind the click that starts the match, never mid-match.
    async fn set_hero(&self, hero: usize) {
        let hero = hero % VOICE.len();
        if self.st.borrow().hero == Some(hero) {
            return;
        }
        let mut lines = Vec::with_capacity(VOICE_LINES.len());
        for bytes in VOICE[hero] {
            let s = load_sound_from_bytes(bytes).await.ok();
            lines.push(s.map(|s| (s, ogg_seconds(bytes))));
        }
        let mut st = self.st.borrow_mut();
        st.hero = Some(hero);
        st.hero_clips = lines;
    }

    /// The hero select appears: its music, and the announcer asks for a hero.
    pub fn enter_menu(&self) {
        self.set_scene(Scene::Menu);
        self.announce("vo_choose_hero");
    }

    pub fn set_scene(&self, scene: Scene) {
        {
            let mut st = self.st.borrow_mut();
            if scene == Scene::Menu {
                st.voice.clear();
                st.hero_pending = None;
                st.in_match = false;
            }
            if scene == Scene::Silent && st.in_match {
                st.in_match = false;
                for t in st.tracks.iter_mut() {
                    t.dir = -1.;
                }
                st.music_name = None;
            }
            st.scene = scene;
        }
        if scene == Scene::Menu {
            self.play_music("hero_select");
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
        let resume = {
            let mut st = self.st.borrow_mut();
            st.muted = !st.muted;
            if st.muted {
                st.voice.clear();
                st.hero_pending = None;
                for t in std::mem::take(&mut st.tracks) {
                    if let Some(m) = self.music.get(t.name) {
                        stop_sound(&m.0);
                    }
                }
                for c in st.hero_clips.iter().flatten() {
                    stop_sound(&c.0);
                }
                st.hero_busy = 0.;
                None
            } else {
                st.music_name.take()
            }
        };
        if let Some(name) = resume {
            self.play_music(if STINGERS.contains(&name) {
                "hero_select"
            } else {
                name
            });
        }
        self.sync_loops();
    }

    // ---------------------------------------------------------------- music

    fn play_music(&self, name: &'static str) {
        let mut st = self.st.borrow_mut();
        if st.music_name == Some(name) && !st.tracks.is_empty() {
            return;
        }
        st.music_name = Some(name);
        if st.muted {
            return;
        }
        let Some((s, _, _)) = self.music.get(name) else {
            return;
        };
        // a track already fading out of the mix is stopped before it starts again
        if let Some(i) = st.tracks.iter().position(|t| t.name == name) {
            st.tracks.remove(i);
            stop_sound(s);
        }
        for t in st.tracks.iter_mut() {
            t.dir = -1.;
        }
        play_sound(
            s,
            PlaySoundParams {
                looped: !STINGERS.contains(&name),
                volume: 0.,
            },
        );
        st.tracks.push(Track {
            name,
            fade: 0.,
            dir: 1.,
            start: get_time(),
        });
    }

    /// Crossfade the music (every frame); a stinger hands over to the hero select theme.
    fn fade_music(&self, dt: f32) {
        let mut next = None;
        {
            let mut st = self.st.borrow_mut();
            let now = get_time();
            let mut i = 0;
            while i < st.tracks.len() {
                let t = &mut st.tracks[i];
                t.fade = (t.fade + t.dir * dt / XFADE).clamp(0., 1.);
                let Some((s, len, level)) = self.music.get(t.name) else {
                    st.tracks.remove(i);
                    continue;
                };
                if t.dir < 0. && t.fade <= 0. {
                    stop_sound(s);
                    st.tracks.remove(i);
                    continue;
                }
                set_sound_volume(s, level * t.fade);
                if t.dir > 0. && STINGERS.contains(&t.name) && now - t.start > *len as f64 {
                    next = Some("hero_select");
                }
                i += 1;
            }
        }
        if let Some(n) = next {
            self.st.borrow_mut().music_name = None;
            self.play_music(n);
        }
    }

    /// The in-match state wanted now.
    fn music_wanted(&self, now: f64) -> &'static str {
        let st = self.st.borrow();
        if now < st.fight_until {
            "fight"
        } else if st.clock >= MID_GAME {
            "mid"
        } else {
            "laning"
        }
    }

    /// Priority plus hysteresis: switch to `want` or hold the current state.
    fn music_step(&self, want: &'static str, now: f64) {
        let prio = |s: &str| match s {
            "fight" => 3,
            "" => 0,
            _ => 1,
        };
        let switch = {
            let mut st = self.st.borrow_mut();
            if want == st.mstate {
                st.want_state = want;
                st.want_since = now;
                return;
            }
            if want != st.want_state {
                st.want_state = want;
                st.want_since = now;
            }
            let held = now - st.want_since;
            let dwell = now - st.mstate_since;
            if prio(want) > prio(st.mstate) {
                dwell >= MIN_SWITCH
            } else {
                held >= CALM_HOLD && dwell >= DWELL
            }
        };
        if switch {
            self.set_music_state(want, now);
        }
    }

    fn set_music_state(&self, state: &'static str, now: f64) {
        {
            let mut st = self.st.borrow_mut();
            st.mstate = state;
            st.mstate_since = now;
            st.want_state = state;
            st.want_since = now;
        }
        self.play_music(if state == "laning" {
            "laning"
        } else {
            "battle_mid"
        });
    }

    // ---------------------------------------------------------------- hero voice

    /// The player's hero says a line of category `line`, if its cooldown, chance and the
    /// voice channel allow. Returns whether it speaks.
    pub fn hero_say(&self, line: Line, sure: bool) -> bool {
        let (names, cooldown, prio, chance) = line.spec();
        let now = get_time();
        let mut st = self.st.borrow_mut();
        if st.muted || st.hero.is_none() || st.hero_cd.get(&line).is_some_and(|&t| now < t) {
            return false;
        }
        if !sure && gen_range(0., 1.) > chance {
            return false;
        }
        if now < st.hero_busy && !(prio >= 3 && prio > st.hero_prio) {
            return false;
        }
        if prio <= 1 && (now < st.voice_until || !st.voice.is_empty()) {
            return false;
        }
        let mut k = 0;
        if names.len() > 1 {
            k = gen_range(0, names.len());
            if st.hero_last.get(&line) == Some(&k) {
                k = (k + 1) % names.len();
            }
        }
        st.hero_last.insert(line, k);
        let Some(idx) = VOICE_LINES.iter().position(|&l| l == names[k]) else {
            return false;
        };
        let Some(Some((s, len))) = st.hero_clips.get(idx) else {
            return false;
        };
        let len = *len as f64;
        // a line cut off by a weightier one stops first (two lines never overlap)
        for c in st.hero_clips.iter().flatten() {
            stop_sound(&c.0);
        }
        play_sound(
            s,
            PlaySoundParams {
                looped: false,
                volume: HERO_VOLUME,
            },
        );
        st.hero_busy = now + len + 0.3;
        st.hero_prio = prio;
        if matches!(line, Line::Move | Line::Attack) {
            let cd = gen_range(6., 10.);
            st.hero_cd.insert(Line::Move, now + cd);
            st.hero_cd.insert(Line::Attack, now + cd);
        } else {
            st.hero_cd.insert(line, now + cooldown);
        }
        true
    }

    /// The line this batch of cues wants (the highest priority wins).
    fn want_line(&self, line: Line) {
        let mut st = self.st.borrow_mut();
        if st.hero_want.is_none_or(|w| line.spec().2 > w.spec().2) {
            st.hero_want = Some(line);
        }
    }

    /// Orders: a move or attack acknowledgement (sometimes; a shared 6-10 s cooldown).
    pub fn hero_order(&self, attack: bool) {
        self.hero_say(if attack { Line::Attack } else { Line::Move }, false);
    }

    /// A spell refused: on cooldown, or not enough mana.
    pub fn hero_refused(&self, line: Line) {
        self.hero_say(line, true);
    }

    /// The taunt key.
    pub fn hero_taunt(&self) {
        self.hero_say(Line::Taunt, true);
    }

    // ---------------------------------------------------------------- hooks

    /// Tharvok, the Undertide. `team` is the team that slew him (for `Death`). While he
    /// fights near the camera the fight music plays, and his roar opens a fight after a lull.
    pub fn on_boss_event(&self, e: BossEvent, pos: Vec2, team: Option<usize>, my_team: usize) {
        let fighting = matches!(
            e,
            BossEvent::Attack | BossEvent::Bash | BossEvent::Shockwave | BossEvent::Engaged
        );
        if fighting && pos.distance(self.st.borrow().listener) < BOSS_R {
            let now = get_time();
            let roar = {
                let mut st = self.st.borrow_mut();
                let lull = now - st.boss_last > 20.;
                st.boss_last = now;
                st.fight_until = st.fight_until.max(now + 10.);
                lull
            };
            if roar {
                self.play_at("tharvok_roar", pos, 0.7, 2.);
            }
        }
        match e {
            BossEvent::Attack => self.play_at("tharvok_bite", pos, 0.6, 0.15),
            BossEvent::Bash => {
                self.play_at("tharvok_slam", pos, 0.75, 0.3);
                self.play_at("stun_bash", pos, 0.5, 0.3);
            }
            BossEvent::Shockwave => self.play_at("tharvok_shockwave", pos, 0.75, 0.5),
            BossEvent::Engaged => {}
            BossEvent::Death => {
                let v = near(pos, self.st.borrow().listener).max(0.4);
                self.play("tharvok_death", 0.75 * v, 1.);
                self.st.borrow_mut().fight_until = -1.;
                if let Some(t) = team.filter(|&t| t < 2) {
                    self.announce(if t == 0 {
                        "vo_boss_slain_dawn"
                    } else {
                        "vo_boss_slain_dusk"
                    });
                    if t == my_team {
                        self.want_line(Line::Boss);
                    }
                }
            }
            BossEvent::Back => self.announce("vo_boss_respawn"),
        }
    }

    /// A jungle creature (`creature` indexes the sim's `NEUTRALS`).
    pub fn on_neutral_event(&self, e: NeutralEvent, creature: usize, pos: Vec2) {
        let k = creature % CREATURES.len();
        let c = CREATURES[k];
        let fam = |s: &str| -> &'static str {
            TAKES
                .iter()
                .map(|(f, _)| *f)
                .find(|f| *f == format!("{c}_{s}"))
                .unwrap_or("")
        };
        // the Hollow Shaman's cry is its mend
        let cry = if c == "shaman" {
            "shaman_cast"
        } else {
            fam("attack")
        };
        let ranged = RANGED_CREATURES[k];
        match e {
            NeutralEvent::Shot if ranged => self.play_at(cry, pos, 0.3 * self.duck_gain(), 0.12),
            NeutralEvent::Shot => {}
            NeutralEvent::Hit if ranged => {
                self.play_at("magic_hit", pos, 0.14 * self.duck_gain(), 0.1)
            }
            NeutralEvent::Hit => self.play_at(cry, pos, 0.32 * self.duck_gain(), 0.12),
            NeutralEvent::Cast => {
                if c == "shaman" {
                    self.play_at("shaman_cast", pos, 0.4, 0.3);
                } else if c == "warden" {
                    self.play_at(cry, pos, 0.45, 0.3);
                    self.play_at("stun_bash", pos, 0.35, 0.3);
                }
            }
            NeutralEvent::Death => self.play_at(fam("death"), pos, 0.4, 0.12),
        }
    }

    /// The Tide Ember; `mine` when it is the player's hero's.
    pub fn on_ember_event(&self, e: EmberEvent, pos: Vec2, mine: bool) {
        let v = near(pos, self.st.borrow().listener);
        match e {
            EmberEvent::Pickup => {
                self.play("ember_pickup", 0.6 * v.max(0.5), 1.);
                self.announce("vo_ember_claimed");
                if mine {
                    self.want_line(Line::Ember);
                }
            }
            EmberEvent::Save => {
                self.play("ember_revive", 0.65 * v.max(0.4), 1.);
                self.announce("vo_ember_revive");
            }
            EmberEvent::Rise => {
                self.play("respawn", 0.5 * if mine { 1. } else { v }, 1.);
                if mine {
                    self.want_line(Line::Respawn);
                    self.st.borrow_mut().lowhp_armed = true;
                }
            }
            EmberEvent::Fade => {
                self.play("ember_fade", 0.5 * v.max(0.4), 1.);
                self.announce("vo_ember_fades");
            }
        }
    }

    /// The Deep Pearl; `mine` when it is the player's hero's.
    pub fn on_pearl_event(&self, e: PearlEvent, pos: Vec2, mine: bool) {
        let m = if mine { 1.2 } else { 1. };
        match e {
            PearlEvent::Pickup => self.play_at("pearl", pos, 0.35 * m, 0.5),
            PearlEvent::Drink => self.play_at("pearl", pos, 0.55 * m, 0.3),
            PearlEvent::Break => {
                self.play_at("ward_destroy", pos, 0.45 * m, 0.3);
            }
        }
    }

    /// A Watchlight ward planted (`planted`) or destroyed.
    pub fn on_ward_event(&self, planted: bool, pos: Vec2) {
        self.play_at(
            if planted {
                "ward_plant"
            } else {
                "ward_destroy"
            },
            pos,
            0.5,
            0.2,
        );
    }

    /// A jungle camp filled (`jungle`); `first` for the camps' first fill (the wilds awaken).
    pub fn on_camp_spawn(&self, pos: Vec2, first: bool) {
        if first {
            self.announce_cd("vo_wilds_awaken", 60., 1);
        } else {
            self.play_at("camp_respawn", pos, 0.35, 1.);
        }
    }

    pub fn on_miss(&self, pos: Vec2) {
        self.play_at("miss", pos, 0.4, 0.1);
    }

    pub fn on_crit(&self, pos: Vec2) {
        self.play_at("crit", pos, 0.6, 0.1);
    }

    pub fn on_bash(&self, pos: Vec2) {
        self.play_at("stun_bash", pos, 0.55, 0.15);
    }

    // ---------------------------------------------------------------- match

    /// Consume new simulation cues. `listener` is the camera centre, `me` the player's unit index.
    pub fn react(&self, g: &Game, listener: Vec2, me: usize) {
        let my_team = g.units[me].team;
        let (fresh, first_wave): (Vec<_>, bool) = {
            let mut st = self.st.borrow_mut();
            st.listener = listener;
            st.clock = g.time;
            let fresh = g.cues_since(st.seen).copied().collect();
            st.seen = g.inner.cue_seq;
            let first = st.wave_seen == 0 && g.inner.wave > 0;
            st.wave_seen = g.inner.wave;
            st.hero_want = None;
            (fresh, first)
        };
        if first_wave {
            let countdown = !std::mem::replace(&mut self.st.borrow_mut().countdown_played, true);
            if countdown {
                self.play("match_countdown", 0.55, 1.);
            } else {
                self.play("horn", 0.5, 1.);
            }
            self.announce("vo_battle");
        } else if g.inner.wave == 0 {
            self.pre_horn(g.inner.next_wave - g.time);
        }
        let v_of = |p: Vec2| near(p, listener);
        let hero = |i: usize| match g.units.get(i).map(|u| u.kind) {
            Some(Kind::Hero(h)) => Some(h % SPELL_SFX.len()),
            _ => None,
        };
        let kind = |i: usize| g.units.get(i).map(|u| u.kind);
        let team = |i: usize| g.units.get(i).map_or(0, |u| u.team);
        let mine_pos = g.units[me].pos;
        let mut heat = 0.;
        // big events this frame duck the frame's incidental hits too
        let big = fresh.iter().any(|c| {
            c.heard_by(my_team) == Heard::Seen
                && match c.cue {
                    Cue::ShrineClaim { .. } | Cue::TowerFall { .. } => true,
                    Cue::BossSlain { .. } | Cue::EmberSave { .. } => true,
                    Cue::Death { unit, .. } => {
                        matches!(kind(unit), Some(Kind::Hero(_) | Kind::Tower | Kind::Core))
                    }
                    Cue::Cast { src, slot } | Cue::SpellImpact { src, slot } => {
                        slot == 3 && hero(src).is_some()
                    }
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
            let v = v_of(c.pos);
            let close = c.pos.distance(listener) < FIGHT_R;
            match c.cue {
                Cue::AttackStart { .. } => {}
                Cue::AttackRelease { src, .. } => match kind(src) {
                    Some(Kind::Hero(_)) => {
                        if let Some(name) = hero(src).and_then(|h| LAUNCH_SFX[h]) {
                            let mine = if src == me { 1.25 } else { 1. };
                            self.play_minor(name, 0.38 * v * mine, 0.05);
                        }
                    }
                    Some(Kind::Tower) | Some(Kind::Core) => {
                        self.play_minor("tower_shot", 0.5 * v, 0.1)
                    }
                    Some(Kind::Ranged) => {
                        let name = if team(src) == 0 {
                            "magic_cast"
                        } else {
                            "bow_shot"
                        };
                        self.play_minor(name, 0.12 * v, 0.12);
                    }
                    // the Hollow Shaman, Shard Sprite and Elder Drake shoot
                    Some(Kind::Neutral(n)) => self.on_neutral_event(NeutralEvent::Shot, n, c.pos),
                    _ => {}
                },
                Cue::AttackHit { src, tgt } => {
                    let mine = src == me || tgt == me;
                    let boost = if mine { 1.3 } else { 1. };
                    let structure = matches!(kind(tgt), Some(Kind::Tower) | Some(Kind::Core));
                    match kind(src) {
                        Some(Kind::Hero(_)) => {
                            let name = IMPACT_SFX[hero(src).unwrap_or(0)];
                            self.play_minor(name, 0.42 * v * boost, 0.04);
                            if structure {
                                self.play_minor("tower_hit", 0.3 * v * boost, 0.15);
                            } else if matches!(kind(tgt), Some(Kind::Hero(_)))
                                && team(tgt) != team(src)
                                && close
                            {
                                heat += 1.;
                            }
                        }
                        Some(Kind::Melee) if structure => {
                            self.play_minor("tower_hit", 0.16 * v * boost, 0.2)
                        }
                        Some(Kind::Melee) => {
                            let name = match (team(src), c.time as i32 % 2) {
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
                        Some(Kind::Neutral(n)) => {
                            self.on_neutral_event(NeutralEvent::Hit, n, c.pos)
                        }
                        Some(Kind::Boss) => {
                            self.on_boss_event(BossEvent::Attack, c.pos, None, my_team)
                        }
                        _ if structure => self.play_minor("tower_hit", 0.16 * v * boost, 0.2),
                        _ => self.play_minor("arrow_hit", 0.1 * v * boost, 0.1),
                    }
                    if matches!(kind(tgt), Some(Kind::Boss)) {
                        self.on_boss_event(BossEvent::Engaged, c.pos, None, my_team);
                    }
                }
                Cue::Cast { src, slot } => {
                    if let Some(h) = hero(src) {
                        let mine = if src == me { 1.2 } else { 1. };
                        self.play(SPELL_SFX[h][slot.min(3)], 0.55 * v * mine, 0.05);
                        if src == me && slot == 3 {
                            self.want_line(Line::Ult);
                        } else if src != me
                            && team(src) == my_team
                            && slot == 1
                            && (h == 2 || h == 6)
                            && c.pos.distance(mine_pos) < 550.
                            && g.units[me].hp > 0.
                            && g.units[me].hp < 0.85 * g.units[me].max_hp
                        {
                            // an ally's heal reaches the player's hurt hero
                            self.want_line(Line::Thanks);
                        }
                        if close
                            && (0..10).any(|j| {
                                let u = &g.units[j];
                                u.team != team(src)
                                    && u.hp > 0.
                                    && !g.hidden(j, my_team)
                                    && u.pos.distance(c.pos) < 900.
                            })
                        {
                            heat += 1.;
                        }
                    }
                }
                // Tor's Landslide pins (it cracks); Mortessa's Deathmark steps strike
                Cue::SpellImpact { src, slot: 3 } if hero(src) == Some(3) => {
                    self.play("stoneweight_crack", 0.6 * v, 0.05)
                }
                Cue::SpellImpact { src, slot: 3 } if hero(src) == Some(4) => {
                    self.play("shadow_strike", 0.55 * v, 0.05)
                }
                Cue::Death { unit, killer } => match kind(unit) {
                    Some(Kind::Hero(_)) => {
                        if heard == Heard::Seen {
                            self.play("hero_death", 0.6 * v.max(0.35), 0.1);
                        }
                        self.count_kill(1 - team(unit).min(1));
                        if close {
                            heat += 3.;
                        }
                        if unit == me {
                            self.announce("vo_you_fell");
                            self.want_line(Line::Death);
                            self.st.borrow_mut().lowhp_armed = true;
                        } else if killer == me {
                            self.announce("vo_enemy_slain");
                            let laugh = gen_range(0., 1.) < KILL_LAUGH;
                            self.want_line(if laugh { Line::Laugh } else { Line::Kill });
                        } else if team(unit) == my_team {
                            self.announce_cd("vo_ally_fallen", 20., 0);
                        } else if killer < 10
                            && team(killer) == my_team
                            && g.units[me].hp > 0.
                            && c.pos.distance(mine_pos) < 900.
                        {
                            // an ally finished the enemy hero beside the player
                            self.want_line(Line::Thanks);
                        }
                    }
                    Some(Kind::Tower) | Some(Kind::Core) => {
                        self.play("tower_fall", 0.8 * v.max(0.4), 0.3)
                    }
                    // his fall is heard from BossSlain (public news)
                    Some(Kind::Boss) => {}
                    Some(Kind::Ward) => self.on_ward_event(false, c.pos),
                    Some(Kind::Neutral(n)) => self.on_neutral_event(NeutralEvent::Death, n, c.pos),
                    _ => {
                        let name = if c.time as i32 % 2 == 0 {
                            "creep_death_a"
                        } else {
                            "creep_death_b"
                        };
                        self.play_minor(name, 0.14 * v, 0.15);
                    }
                },
                // hero-kill (and assist) gold rings out; last-hit gold clinks
                Cue::Bounty { src, gold } if src == me && gold >= 100 => {
                    self.play("bounty", 0.5, 0.3)
                }
                Cue::Bounty { src, .. } if src == me => self.play("coins", 0.45, 0.05),
                Cue::Deny { src, .. } => {
                    let mine = if src == me { 1. } else { 0.5 };
                    self.play("deny", 0.4 * v * mine, 0.1);
                    if src == me {
                        self.want_line(Line::Deny);
                        if gen_range(0., 1.) < 0.25 {
                            self.announce_cd("vo_denied", 90., 0);
                        }
                    }
                }
                Cue::Respawn { unit } if unit == me => {
                    self.play("respawn", 0.5, 1.);
                    self.want_line(Line::Respawn);
                    self.st.borrow_mut().lowhp_armed = true;
                }
                // each item with a use has its own clip
                Cue::ItemUse { src, slot } => {
                    let mine = if src == me { 1.2 } else { 1. };
                    let k = items::ACTIVE_ITEMS[slot.min(items::ACTIVES - 1)];
                    if k != items::BLOODMOON_FANG {
                        self.play(items::item_sound(k), 0.55 * v * mine, 0.05)
                    }
                }
                // a Lodestar Scroll: a hum at the landing as the channel starts, a
                // blink as the hero arrives (yours is heard wherever the camera is)
                Cue::TeleportStart { src } => self.play(
                    "magic_cast",
                    0.45 * if src == me { v.max(0.5) } else { v },
                    0.05,
                ),
                Cue::Teleport { src } => {
                    self.play("blink", 0.5 * if src == me { v.max(0.6) } else { v }, 0.05)
                }
                Cue::TeleportCancel { src } if src == me => self.play("blink", 0.25, 0.05),
                // a Watchlight planted (louder when it is yours)
                Cue::Plant { src } => {
                    let mine = if src == me { 1.3 } else { 1. };
                    self.play("ward_plant", 0.5 * v * mine, 0.2)
                }
                // an attack up the cliff, or one dodged, that found nothing
                Cue::BloodMoon { enabled, .. } => self.ui(if enabled { "roar" } else { "charm" }),
                Cue::Miss { .. } => self.on_miss(c.pos),
                Cue::Crit { .. } => self.on_crit(c.pos),
                Cue::Bash { .. } => self.on_bash(c.pos),
                Cue::Delivered { unit } if unit == me => self.play("buy", 0.4, 0.2),
                // a teammate's ping (Alt+click, or a bot calling a push): heard anywhere
                Cue::Ping { .. } => self.play("ping", 0.5, 0.3),
                // the Gloamwell: public news, heard wherever the camera is
                Cue::ShrineRise { .. } => {
                    self.play("gloamwell_rise", 0.45, 1.);
                    self.announce("vo_gloamwell_rises");
                }
                Cue::ShrineClaim { team: t } => {
                    // ours its chime and the Favor swell, theirs a dark low hit
                    for clip in if t == my_team {
                        CLAIM_OURS
                    } else {
                        CLAIM_THEIRS
                    } {
                        self.play(clip, 0.5, 1.);
                    }
                    self.announce(if t == 0 {
                        "vo_gloamwell_dawn"
                    } else {
                        "vo_gloamwell_dusk"
                    });
                }
                Cue::LevelUp { unit } if unit == me => {
                    self.play("level_up", 0.5, 0.2);
                    self.want_line(Line::Level);
                }
                Cue::FirstBlood { killer } => {
                    self.announce("vo_first_blood");
                    if killer == me {
                        self.want_line(Line::FirstBlood);
                    }
                }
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
                // the jungle: 0 a Stone Warden's slam, 1 a Hollow Shaman's mend, 2 Tharvok's
                // shockwave, 3 his bash
                Cue::NeutralSkill { skill, .. } => match skill {
                    0 => self.on_neutral_event(NeutralEvent::Cast, sim::WARDEN, c.pos),
                    1 => self.on_neutral_event(NeutralEvent::Cast, sim::SHAMAN, c.pos),
                    2 => self.on_boss_event(BossEvent::Shockwave, c.pos, None, my_team),
                    _ => self.on_boss_event(BossEvent::Bash, c.pos, None, my_team),
                },
                Cue::BossSlain { team, .. } => {
                    self.on_boss_event(BossEvent::Death, c.pos, Some(team), my_team)
                }
                Cue::Pickup { unit, item } if item == sim::TIDE_EMBER => {
                    self.on_ember_event(EmberEvent::Pickup, c.pos, unit == me)
                }
                Cue::Pickup { unit, .. } => {
                    self.on_pearl_event(PearlEvent::Pickup, c.pos, unit == me)
                }
                Cue::EmberSave { unit, .. } => {
                    self.on_ember_event(EmberEvent::Save, c.pos, unit == me)
                }
                Cue::EmberRevive { unit } => {
                    self.on_ember_event(EmberEvent::Rise, c.pos, unit == me)
                }
                Cue::EmberFade { unit } => self.on_ember_event(EmberEvent::Fade, c.pos, unit == me),
                Cue::PearlUse { unit } => self.on_pearl_event(PearlEvent::Drink, c.pos, unit == me),
                Cue::PearlBreak { unit } => {
                    self.on_pearl_event(PearlEvent::Break, c.pos, unit == me)
                }
                Cue::Victory { team } => {
                    let win = team == my_team;
                    self.set_scene(Scene::Silent);
                    {
                        let mut st = self.st.borrow_mut();
                        st.voice.clear();
                        if win && st.hero.is_some() {
                            st.hero_pending = Some((Line::Win, get_time() + 6.));
                        }
                    }
                    self.announce(if win { "vo_victory" } else { "vo_defeat" });
                    self.play_music(if win { "victory" } else { "defeat" });
                }
                _ => {}
            }
        }
        self.counterplay(g, listener, my_team);
        self.jungle(g, listener, my_team);
        self.watch(g, me, heat);
        let want = self.st.borrow_mut().hero_want.take();
        if let Some(line) = want {
            self.hero_say(line, false);
        }
        self.pump_voice();
    }

    /// What our team knows of the jungle this frame: the camps' first fill (the wilds
    /// awaken), a camp near the camera filling with creatures in sight, and Tharvok seen
    /// back in his pit (the sim: nobody hears him rise; up is assumed for camps out of
    /// sight, so only a fill seen is heard).
    fn jungle(&self, g: &Game, listener: Vec2, team: usize) {
        let up: Vec<bool> = (0..g.inner.camps.len())
            .map(|k| g.camp_up(team, k))
            .collect();
        let boss_up = g.boss_known(team).0;
        let (first, filled, back) = {
            let mut st = self.st.borrow_mut();
            if st.camp_up.len() != up.len() {
                st.camp_up = vec![false; up.len()];
            }
            let mut first = false;
            let mut filled = None;
            for (k, &on) in up.iter().enumerate() {
                if on && !st.camp_up[k] {
                    if !st.wilds_awake {
                        st.wilds_awake = true;
                        first = true;
                    }
                    let at = g.inner.camps[k].pos;
                    let seen = (10..g.units.len()).any(|j| {
                        let u = &g.units[j];
                        matches!(u.kind, Kind::Neutral(_))
                            && u.hp > 0.
                            && !g.hidden(j, team)
                            && u.pos.distance(at) < 260.
                    });
                    if seen && at.distance(listener) < CAMP_HEAR_R {
                        filled = Some(at);
                    }
                }
                st.camp_up[k] = on;
            }
            let back = boss_up && !st.boss_known_up && st.in_match;
            st.boss_known_up = boss_up;
            (first, filled, back)
        };
        if first {
            self.on_camp_spawn(Vec2::ZERO, true);
        }
        if let Some(at) = filled {
            self.on_camp_spawn(at, false);
        }
        if back {
            self.on_boss_event(BossEvent::Back, sim::BOSS_PIT, None, team);
        }
    }

    /// Landslide and Deathmark by ear (round 4), from `Game::counterplay` (what our side
    /// may know, so a hidden hero makes no sound): a rumble growing at each third of a
    /// hero's pin count, a low layer under the pin's crack, Deathmark's break when a bind
    /// breaks early (the bound hero got away, or Mortessa fell).
    fn counterplay(&self, g: &Game, listener: Vec2, team: usize) {
        for i in 0..10.min(g.units.len()) {
            let row = g.counterplay(i, team);
            let v = near(g.units[i].pos, listener).max(if i == 0 { 0.35 } else { 0. });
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
                    self.play(clip, 0.55 * v, 0.3);
                }
                self.duck();
            }
            let mut st = self.st.borrow_mut();
            st.pin_step[i] = step;
            st.bind_left[i] = bind;
            st.row_seen[i] = row.is_some();
        }
    }

    /// The first wave's countdown: "thirty seconds" only when the match began with more
    /// than that to go before the opening horn.
    fn pre_horn(&self, left: f32) {
        let say = {
            let mut st = self.st.borrow_mut();
            if st.horn_max < 0. {
                st.horn_max = left;
            }
            let say = st.horn_max > 31. && left <= 30. && !st.said30;
            st.said30 |= say;
            say
        };
        if say {
            self.announce("vo_thirty_seconds");
        }
    }

    fn count_kill(&self, team: usize) {
        let mut st = self.st.borrow_mut();
        if st.clock > st.brawl_end {
            st.brawl = [0; 2];
            st.brawl_before = st.kills;
        }
        st.brawl[team] += 1;
        st.kills[team] += 1;
        st.brawl_end = st.clock + 15.;
    }

    /// Per-frame state: low health, Deathmark binds ending, the comeback, the siege
    /// warning, music fades and the in-match music state.
    fn watch(&self, g: &Game, me: usize, heat: f32) {
        let now = get_time();
        let dt = get_frame_time().min(0.1);
        let my_team = g.units[me].team;
        // low health, once per dip below a quarter
        let u = &g.units[me];
        if u.hp > 0. {
            let mut st = self.st.borrow_mut();
            if u.hp > 0.4 * u.max_hp {
                st.lowhp_armed = true;
            } else if u.hp < 0.25 * u.max_hp && st.lowhp_armed {
                st.lowhp_armed = false;
                drop(st);
                self.want_line(Line::LowHp);
            }
        }
        // a fight that ended in a comeback
        let comeback = {
            let mut st = self.st.borrow_mut();
            if st.brawl_end >= 0. && st.clock > st.brawl_end {
                st.brawl_end = -1.;
                (0..2).any(|w| {
                    st.brawl[w] >= 3
                        && st.brawl[1 - w] <= 1
                        && st.brawl_before[w] + 3 <= st.brawl_before[1 - w]
                })
            } else {
                false
            }
        };
        if comeback {
            self.announce_cd("vo_comeback", 60., 0);
        }
        // enemies on the player's high ground
        let on_mine = (0..10.min(g.units.len())).any(|j| {
            let u = &g.units[j];
            u.team != my_team
                && u.hp > 0.
                && !g.hidden(j, my_team)
                && u.pos.distance(BASES[my_team]) < HIGH_GROUND_R
        });
        let warn = {
            let mut st = self.st.borrow_mut();
            if !on_mine {
                st.hg_since = -1.;
                false
            } else if st.hg_since < 0. {
                st.hg_since = now;
                false
            } else {
                now - st.hg_since > 1.5
            }
        };
        if warn {
            self.announce_cd("vo_highground_siege", 60., 1);
        }
        let mut st = self.st.borrow_mut();
        st.fight_heat = (st.fight_heat + heat - dt * 0.5).max(0.);
        if st.fight_heat >= 4. {
            st.fight_until = now + 8.;
        }
    }

    /// Every frame, in a match or not (paused, results, menu): music fades, the in-match
    /// music state, and the announcer and hero voice queues.
    pub fn update(&self) {
        let now = get_time();
        self.fade_music(get_frame_time().min(0.1));
        let (in_match, eval) = {
            let mut st = self.st.borrow_mut();
            let eval = now >= st.music_eval;
            if eval {
                st.music_eval = now + 0.5;
            }
            (st.in_match, eval)
        };
        if in_match && eval {
            let want = self.music_wanted(now);
            self.music_step(want, now);
        }
        self.pump_voice();
    }

    /// Start the next announcer line once the previous one has finished; the hero's
    /// waiting line (spawn, win) once the announcer is free.
    fn pump_voice(&self) {
        let now = get_time();
        let pending = {
            let st = self.st.borrow();
            match st.hero_pending {
                Some((line, latest))
                    if !st.muted
                        && ((st.voice.is_empty() && now >= st.voice_until) || now > latest) =>
                {
                    Some(line)
                }
                _ => None,
            }
        };
        if let Some(line) = pending {
            self.st.borrow_mut().hero_pending = None;
            self.hero_say(line, true);
        }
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

/// Positional falloff: full inside the view, fading out by ~1.6 screens away.
fn near(p: Vec2, listener: Vec2) -> f32 {
    let d = p.distance(listener);
    (1. - (d - 650.) / 1100.).clamp(0., 1.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ogg_lengths_read_from_the_last_page() {
        let b = include_bytes!("../assets/music/victory.ogg");
        let s = ogg_seconds(b);
        assert!((s - 19.0).abs() < 0.2, "victory stinger is {s} s");
        let line = VOICE[0][0];
        let s = ogg_seconds(line);
        assert!(s > 0.3 && s < 6., "a voice line is {s} s");
    }

    #[test]
    fn every_take_and_voice_line_is_bundled() {
        for (fam, takes) in TAKES {
            for t in takes {
                assert!(
                    OGG_CLIPS.iter().any(|(n, _)| n == t),
                    "{fam}: take {t} missing"
                );
            }
        }
        for h in VOICE {
            for bytes in h {
                assert_eq!(&bytes[0..4], b"OggS");
            }
        }
    }

    /// Each hero's bundled voice bank is the one under its asset key, so renaming a hero
    /// never needs the clips moved. Bramgar and Vespera, made after the renames,
    /// borrow the druid's and the hexer's banks.
    #[test]
    fn voices_are_keyed_by_hero_slug() {
        use eclipse_lanes::contract::{FIRST_NAMED_KEY, HERO_SLUGS};
        assert_eq!(VOICE.len(), HERO_SLUGS.len());
        for (h, slug) in HERO_SLUGS.iter().enumerate() {
            let slug = if h < FIRST_NAMED_KEY {
                slug
            } else {
                ["thorne", "morwen"][h - FIRST_NAMED_KEY]
            };
            for (k, line) in VOICE_LINES.iter().enumerate() {
                let path = format!(
                    "{}/assets/sfx/voice/{slug}/{line}.ogg",
                    env!("CARGO_MANIFEST_DIR")
                );
                let disk = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
                assert!(
                    VOICE[h][k] == disk.as_slice(),
                    "VOICE[{h}][{k}] is not {path}"
                );
            }
        }
    }

    #[test]
    fn every_item_clip_is_bundled() {
        for &k in items::ACTIVE_ITEMS.iter() {
            let n = items::item_sound(k);
            let bundled = CLIPS.iter().chain(OGG_CLIPS).any(|(c, _)| *c == n);
            assert!(
                bundled || TAKES.iter().any(|(f, _)| *f == n),
                "item {k}: clip {n} missing"
            );
        }
    }
}
