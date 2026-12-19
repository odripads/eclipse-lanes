use macroquad::prelude::*;
pub const SIZE: f32 = 4800.;
/// Entries in `items::ITEMS` (the length of `Unit::items`).
pub const ITEM_KINDS: usize = 54;
pub const BASES: [Vec2; 2] = [vec2(320., 4480.), vec2(4480., 320.)];
/// How far behind its core, toward its corner, each team's fountain stands: clear
/// of the core's plinth, on a terrace of its own (`terrain.rs`).
pub const FOUNTAIN_BACK: f32 = 290.;
/// Team `team`'s fountain (respawn, shop, healing and the burn ward).
pub fn fountain(team: usize) -> Vec2 {
    let c = vec2(SIZE / 2., SIZE / 2.);
    BASES[team] - (c - BASES[team]).normalize() * FOUNTAIN_BACK
}
pub const LANES: [[Vec2; 5]; 3] = [
    [
        BASES[0],
        vec2(450., 2475.),
        vec2(510., 510.),
        vec2(2475., 450.),
        BASES[1],
    ],
    [
        BASES[0],
        vec2(1360., 3440.),
        vec2(2400., 2400.),
        vec2(3440., 1360.),
        BASES[1],
    ],
    [
        BASES[0],
        vec2(2325., 4350.),
        vec2(4290., 4290.),
        vec2(4350., 2325.),
        BASES[1],
    ],
];
/// Hero names in id order (`Kind::Hero(id)`), as players see them; docs/heroes.md
/// describes each kit. Every hero is a homage to a classic 2015 arena hero.
pub const HEROES: [&str; 16] = [
    "Windra", "Svardan", "Rylith", "Tor", "Mortessa", "Embra", "Sylvarch", "Mogrul", "Malvessa",
    "Kardun", "Shendra", "Tresdar", "Vitrael", "Dazelle", "Bramgar", "Vespera",
];
/// Each hero's title, shown after its name ("Windra, the Gale Ranger").
pub const TITLES: [&str; 16] = [
    "the Gale Ranger",
    "the Stormblade Knight",
    "the Frostheart Maiden",
    "the Living Avalanche",
    "the Shadowstrike Assassin",
    "the Ashen Pyromancer",
    "the Verdant Prophet",
    "the Crimson Berserker",
    "the Hexbound Witch",
    "the Siege Marksman",
    "the Vengeful Shrike",
    "the Dueling Commander",
    "the Prism Disruptor",
    "the Grave Priestess",
    "the Wildheart Druid",
    "the Gargoyle Binder",
];
/// The asset key of each hero, in id order: the name its files were made under
/// and still carry (`assets/art/<slug>.jpg`, `assets/icons/spells/<slug>.png`,
/// `assets/sfx/voice/<slug>/`, the portraits and models by index). Never shown to
/// players; `HEROES` is the name on screen. Keep these when renaming a hero.
/// Heroes from this id on were made after the renames: their key is their name.
pub const FIRST_NAMED_KEY: usize = 14;
pub const HERO_SLUGS: [&str; 16] = [
    "veyra", "mordren", "aethra", "grothak", "sable", "pyra", "thorne", "grimjaw", "morwen",
    "brannoc", "kessa", "haldor", "yselle", "wenna", "bramgar", "vespera",
];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Hero(usize),
    Melee,
    Ranged,
    Tower,
    Core,
    /// A planted Watchlight (`sim::WATCHLIGHT`): a hidden eye that only heroes can
    /// break, a hit at a time.
    Ward,
    /// A jungle creep, `sim::NEUTRALS[n]` (team `NEUTRAL`).
    Neutral(usize),
    /// Tharvok, the Undertide: the river boss (team `NEUTRAL`).
    Boss,
    /// A team's courier (`sim::Courier`): ferries stash items out to heroes.
    Courier,
}
/// The jungle's team: camps and the river boss belong to neither side and fight
/// whoever hits them.
pub const NEUTRAL: usize = 2;
#[derive(Clone, Debug)]
pub struct Unit {
    pub id: usize,
    pub team: usize,
    pub kind: Kind,
    pub pos: Vec2,
    pub facing: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub mana: f32,
    pub max_mana: f32,
    pub range: f32,
    pub damage: f32,
    pub level: usize,
    pub gold: usize,
    pub kills: usize,
    pub deaths: usize,
    pub cs: usize,
    pub respawn: f32,
    pub cd: [f32; 4],
    /// Copies of each `items::ITEMS` entry in the inventory (heroes; the stash,
    /// paid recipes and slot order are in `sim::Purse`).
    pub items: [usize; ITEM_KINDS],
    // simulation may use parallel private state in Game.inner
}
/// A short-lived visual. `kind` picks the look:
///
/// | kind | meaning |
/// | --- | --- |
/// | 0 | basic attack streak |
/// | 1..4 | generic Q W E R burst (line `from`→`to`, ring of `radius` at `to`) |
/// | 5 | heal sparkle on a unit |
/// | 6 | death / structure hit flash |
/// | 7 | stun impact (stars) at `to` |
/// | 8 | root: vines burst at `to` |
/// | 9 | silence / hex mark at `to` |
/// | 10 | fire explosion at `to` (`radius`) |
/// | 11 | nature / healing bloom at `to` (`radius`) |
/// | 12 | summon appears at `to` |
/// | 13 | cone blast from `from` toward `to` (`radius` = length, 60° wide) |
/// | 14 | smoke puff: a hero vanishes or reappears at `to` |
/// | 15 | Deathmark strike (or Culling Blade) on a unit at `to` |
/// | 16 | telegraph: a delayed strike lands at `to` (`radius`) when the effect ends |
/// | 17 | poison splash at `to` |
/// | 18 | earth / stone shockwave at `to` (`radius`); as a zone, Landslide ground |
/// | 19 | soul streak `from`→`to` (drain bolt, wraith strike) |
/// | 20 | frost / chill burst at `to` (`radius`) |
/// | 21 | dash or leap trail `from`→`to` |
/// | 22 | whirling blades around a unit (`radius`) |
/// | 23 | arrow rain falling on `to` (`radius`) |
/// | 24 | glass: shards burst at `to` (`radius`); as a zone, a glass wall `from`→`to` |
///
/// The same numbers name the look of the lasting spell objects in
/// `Game.inner`: `zones[..].kind` (10 burning ground, 11 healing grove,
/// 19 wraith swarm, 20 chill field, 22 whirlwind, 23 arrow rain, 24 glass
/// wall),
/// `missiles[..].kind` (10 fireball / grenade, 18 boulder, 19 soul bolt) and
/// `dots[..].kind` (8 entangling thorns, 17 venom).
pub struct Fx {
    pub from: Vec2,
    pub to: Vec2,
    pub radius: f32,
    pub team: usize,
    pub life: f32,
    pub duration: f32,
    pub kind: usize,
    /// Whether each team saw it go off (its own team always does; the other only
    /// when either end was in its sight at that moment). Clients draw an effect
    /// only for a team that saw it.
    pub seen: [bool; 2],
    /// Whether each team may see the origin. A visible impact can remain public
    /// while a concealed caster's beam origin stays masked.
    pub from_seen: [bool; 2],
}
pub struct Game {
    pub units: Vec<Unit>,
    pub time: f32,
    pub winner: Option<usize>,
    pub effects: Vec<Fx>,
    pub score: [usize; 2],
    pub inner: crate::sim::State,
}
