//! Headless, deterministic 5v5 lane-battle simulation. No rendering, no global time/random.
use crate::contract::*;
use crate::nav;
use crate::vision::{Eyes, Sight};
use macroquad::prelude::*;

/// (name, short description, mana, cooldown) per hero and slot (Q W E R), in
/// `HEROES` order. Effects scale with the ability's rank (see `Game::learn`);
/// docs/heroes.md lists every number.
pub const SPELLS: [[(&str, &str, f32, f32); 4]; 16] = [
    // ---- Windra, the Gale Ranger
    [
        (
            "Shackleshot",
            "Stun an enemy, and the next enemy behind it",
            80.,
            14.,
        ),
        (
            "Powershot",
            "Arrow in a line that pierces every enemy",
            50.,
            6.,
        ),
        (
            "Windrun",
            "+40% move and attack speed for 3 to 4.5s",
            60.,
            16.,
        ),
        (
            "Focus Volley",
            "Channel 3s: arrows rain on an area, damage and 30% slow",
            120.,
            60.,
        ),
    ],
    // ---- Svardan, the Stormblade Knight
    [
        (
            "Great Cleave",
            "Hit all nearby enemies, heal 10% of the damage",
            40.,
            6.,
        ),
        ("Warcry", "Absorb 120 to 330 damage for 4s", 50., 14.),
        (
            "Storm Hammer",
            "Hurl a hammer at an enemy: damage and a stun around it",
            110.,
            13.,
        ),
        (
            "God's Strength",
            "8s: bonus damage, +15% speed, 20% less damage taken, no slows or roots",
            100.,
            60.,
        ),
    ],
    // ---- Rylith, the Frostheart Maiden
    [
        (
            "Crystal Nova",
            "Blast an area: damage and 25% slow for 1.5s",
            60.,
            5.,
        ),
        (
            "Arcane Mend",
            "Heal yourself and allied heroes within 500",
            70.,
            15.,
        ),
        (
            "Frostbite",
            "Freeze an enemy in place, hurting it while it is held",
            100.,
            10.,
        ),
        (
            "Glacial Comet",
            "After 0.8s a comet crushes a wide area",
            150.,
            75.,
        ),
    ],
    // ---- Tor, the Living Avalanche
    [
        (
            "Avalanche",
            "Hurl a rock at an enemy: damage and 1 to 1.6s stun",
            90.,
            13.,
        ),
        (
            "Craggy Exterior",
            "+8 to 20 armour for 5s; melee attackers take damage",
            60.,
            16.,
        ),
        (
            "Aftershock",
            "Stomp: damage and 40% slow to enemies within 300",
            70.,
            9.,
        ),
        (
            "Landslide",
            "Heavy ground 3s: slows 20% rising to 50%, stuns after 1.5s in it",
            150.,
            80.,
        ),
    ],
    // ---- Mortessa, the Shadowstrike Assassin
    [
        (
            "Phantom Strike",
            "Blink behind an enemy unit and strike it (enemies only)",
            70.,
            9.,
        ),
        (
            "Stifling Dagger",
            "Throw a dagger at an enemy: damage and a 50% slow",
            30.,
            6.,
        ),
        (
            "Venom Edge",
            "For 6s your attacks poison and slow",
            40.,
            12.,
        ),
        (
            "Deathmark",
            "Strike, mark a hero 4s: hits +25-45%, step behind it past 300",
            120.,
            70.,
        ),
    ],
    // ---- Embra, the Ashen Pyromancer
    [
        (
            "Dragonfire",
            "Hurl a fireball that explodes in a 220 radius",
            80.,
            7.,
        ),
        (
            "Ignite",
            "Set an area ablaze for 4s, burning enemies inside",
            90.,
            12.,
        ),
        (
            "Light Strike Array",
            "After 0.5s a pillar of flame stuns an area",
            100.,
            10.,
        ),
        (
            "Inferno",
            "A ring of fire erupts around you: damage and slow",
            160.,
            70.,
        ),
    ],
    // ---- Sylvarch, the Verdant Prophet
    [
        (
            "Sprout",
            "Root an enemy for 1.2 to 2.4s, damaging it while rooted",
            80.,
            11.,
        ),
        (
            "Living Grove",
            "For 5s allied heroes near you regenerate health",
            90.,
            16.,
        ),
        (
            "Nature's Call",
            "Summon a treant guardian that fights for 25s",
            100.,
            30.,
        ),
        (
            "Overgrowth",
            "Root and damage every enemy within 600",
            150.,
            75.,
        ),
    ],
    // ---- Mogrul, the Crimson Berserker
    [
        (
            "Counter Helix",
            "Spin for 2s cutting enemies within 250; no attacks meanwhile",
            90.,
            12.,
        ),
        (
            "Battle Fervor",
            "+50 to 95% attack speed and 30 to 45% lifesteal for 5s",
            50.,
            14.,
        ),
        (
            "Berserker's Call",
            "Taunt enemies within 300 to attack you; gain armour",
            80.,
            12.,
        ),
        (
            "Culling Blade",
            "Execute an enemy below the threshold, else heavy damage",
            100.,
            60.,
        ),
    ],
    // ---- Malvessa, the Hexbound Witch
    [
        (
            "Soul Drain",
            "Bolt at an enemy; heal for half the damage dealt",
            75.,
            7.,
        ),
        (
            "Hex",
            "Turn an enemy into a critter: no attacks, spells or items, slowed",
            100.,
            14.,
        ),
        (
            "Earth Spike",
            "Spikes burst down a line: damage and a stun",
            100.,
            12.,
        ),
        (
            "Wraith Swarm",
            "6s: wraiths strike the nearest enemy every 0.5s",
            150.,
            70.,
        ),
    ],
    // ---- Kardun, the Siege Marksman
    [
        (
            "Scatter Shot",
            "Cone blast: damage, knockback and a silence",
            70.,
            8.,
        ),
        (
            "Clockwork Grenade",
            "Lob a grenade: after 0.5s it stuns an area",
            90.,
            13.,
        ),
        (
            "Shrapnel",
            "Rain shrapnel on a far area for 6s: damage and a slow",
            60.,
            14.,
        ),
        (
            "Big Bertha",
            "Shell a point up to 2500 away; it lands after 1.5s",
            150.,
            70.,
        ),
    ],
    // ---- Shendra, the Vengeful Shrike
    [
        (
            "Magic Missile",
            "A missile at an enemy: damage and a stun",
            100.,
            12.,
        ),
        (
            "Wave of Terror",
            "A wave down a line: damage and a 25% slow for 2s",
            60.,
            8.,
        ),
        (
            "Shrike Cry",
            "Silence enemies within 325 for 1 to 1.75s",
            80.,
            16.,
        ),
        (
            "Nether Swap",
            "Swap places with an enemy hero and daze it",
            120.,
            50.,
        ),
    ],
    // ---- Tresdar, the Dueling Commander
    [
        (
            "Overwhelming Odds",
            "Sweep a 60-degree arc: damage that grows with his attack",
            45.,
            7.,
        ),
        (
            "Press the Attack",
            "Shed slows, roots and silences, heal, and attack faster",
            80.,
            14.,
        ),
        (
            "Whetted Edge",
            "Passive: kills whet the glaive, up to 150 notches of attack damage",
            0.,
            0.,
        ),
        (
            "Duel",
            "Lock an enemy hero in a duel: both must fight; a win whets the glaive",
            100.,
            50.,
        ),
    ],
    // ---- Vitrael, the Prism Disruptor
    [
        (
            "Shardstrike",
            "After 0.5s glass erupts at a point: damage and a root",
            85.,
            10.,
        ),
        (
            "Glass Wall",
            "Raise a 600-long wall her enemies cannot walk through",
            90.,
            16.,
        ),
        (
            "Refraction",
            "Field: enemies inside are slowed and take more damage",
            80.,
            12.,
        ),
        (
            "Kinetic Field",
            "A ring of glass enemies cannot cross; hurts those inside",
            150.,
            80.,
        ),
    ],
    // ---- Dazelle, the Grave Priestess
    [
        (
            "Peal",
            "Ringing wave down a line: damage, a shove and a brief daze",
            70.,
            9.,
        ),
        (
            "Ward Chime",
            "Shield an allied hero (or herself) for 4s",
            75.,
            10.,
        ),
        (
            "Hallowed Grave",
            "An allied hero (or herself) cannot die for a few seconds",
            100.,
            24.,
        ),
        (
            "Choir of Bells",
            "Shield and cleanse herself and allies within 700",
            150.,
            60.,
        ),
    ],
    // ---- Bramgar, the Wildheart Druid
    [
        (
            "Summon Spirit Bear",
            "Summon a lasting Spirit Bear you command; recast to recall it",
            75.,
            BEAR_RECALL_CD,
        ),
        (
            "Spirit Link",
            "Bramgar and his bear attack faster and share their lifesteal",
            50.,
            30.,
        ),
        (
            "Savage Roar",
            "Roar round Bramgar and his bear: damage, enemies flee in fear",
            50.,
            16.,
        ),
        (
            "True Form",
            "Become a great bear: health, armour, melee cleave, entangling claws",
            100.,
            100.,
        ),
    ],
    // ---- Vespera, the Gargoyle Binder
    [
        (
            "Grave Chill",
            "Chill an enemy 5s: steal its move and attack speed for her familiars",
            90.,
            12.,
        ),
        (
            "Soul Assumption",
            "Hero damage near her stores souls; loose a bolt for 80 + 75 a soul",
            110.,
            4.,
        ),
        (
            "Gravekeeper's Cloak",
            "Passive: four stone layers each cut hero damage; a hit strips one",
            0.,
            0.,
        ),
        (
            "Summon Familiars",
            "Two lasting stone familiars you command; Stone Form stuns round them",
            150.,
            110.,
        ),
    ],
];

/// One-word role per hero, in `HEROES` order.
pub const ROLES: [&str; 16] = [
    "Marksman",
    "Vanguard",
    "Frostcaller",
    "Initiator",
    "Assassin",
    "Nuker",
    "Warden",
    "Berserker",
    "Hexer",
    "Sniper",
    "Ganker",
    "Duelist",
    "Controller",
    "Protector",
    "Druid",
    "Binder",
];

/// True for abilities that move the caster. Roots block them. There are only
/// three, and all of them are committed engages onto an enemy (never free
/// ground dashes to run away with): Mortessa's Phantom Strike and Deathmark
/// blink behind an enemy unit, and Shendra's Nether Swap trades places with an
/// enemy hero. `MOBILITY_CAP` holds the roster to it.
pub fn is_mobility(hero: usize, slot: usize) -> bool {
    matches!((hero, slot), (4, 0) | (4, 3) | (10, 3))
}

/// The most heroes that may own a spell that moves them (`is_mobility`): one
/// assassin and one initiator, both enemy-targeted only.
pub const MOBILITY_CAP: usize = 2;

/// True for passive abilities: learned like the others, never cast.
pub fn is_passive(hero: usize, slot: usize) -> bool {
    matches!((hero, slot), (11, 2) | (15, 2))
}

/// True for abilities cast on an allied hero (the one nearest the aim point;
/// Ward Chime and Hallowed Grave fall back on the caster when no ally is near it).
pub fn is_ally_target(hero: usize, slot: usize) -> bool {
    matches!((hero, slot), (13, 1) | (13, 2))
}

/// Ally-target abilities that fall back on the caster (Ward Chime, Hallowed Grave).
pub fn ally_self_ok(hero: usize, slot: usize) -> bool {
    matches!((hero, slot), (13, 1) | (13, 2))
}

/// Cast range of an ally-target ability (see `is_ally_target`).
pub fn ally_range(_hero: usize, _slot: usize) -> f32 {
    750.
}

/// Where a blink, dash or the Wayglass Shard from `from` aimed at `aim` lands:
/// as far toward `aim` as `reach` allows, on the map, then onto the open ground
/// nearest that spot that is still within `reach` of `from`
/// (`nav::Grid::nearest_open_within`), so an aim into trees, rocks or a cliff face
/// never carries the caster past the stated range. Casts, the item, the bots and
/// both clients' aim previews all land here.
pub fn landing(from: Vec2, aim: Vec2, reach: f32) -> Vec2 {
    let to = (from + (aim - from).clamp_length_max(reach))
        .clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
    nav::grid().nearest_open_within(from, to, reach)
}

/// Deathmark: how far the marked hero may get from Mortessa before she steps
/// behind it, the pause between steps, and the distance that snaps the mark.
pub const BIND_LEASH: f32 = 300.;
pub const BIND_STEP_CD: f32 = 0.5;
pub const BIND_BREAK: f32 = 1000.;
/// Landslide: seconds in the heavy ground before it pins (stuns) an enemy,
/// and the slow it starts and ends at.
pub const PIN_TIME: f32 = 1.5;
pub const PIN_SLOW: (f32, f32) = (0.2, 0.5);
/// A hero in flight (`Ex::aloft`): out of reach until it lands, striking the
/// ground around the landing. No hero ability sends one aloft any more (the old
/// glide was a free escape); the state and its landing remain for tests and
/// for any future flight.
pub const SKYFALL_TIME: f32 = 1.;
pub const SKYFALL_RADIUS: f32 = 260.;
/// Shackleshot: how far behind its victim (along the shot) a second enemy is
/// shackled with it, and the half-angle of that cone (degrees).
pub const SHACKLE_REACH: f32 = 400.;
pub const SHACKLE_CONE: f32 = 26.;
/// Storm Hammer: the stun's radius round the struck enemy.
pub const STORM_RADIUS: f32 = 255.;
/// Berserker's Call: its radius.
pub const CALL_RADIUS: f32 = 300.;
/// Duel: notches a won duel whets onto Tresdar's glaive (Whetted Edge).
pub const DUEL_NOTCHES: f32 = 15.;
/// Whetted Edge: notches per creep and per hero takedown, attack damage per
/// notch at each rank, the share of the notches a death keeps, and the most the
/// glaive holds (bots end matches with 25-150; a farming player would not stop).
pub const EDGE_CREEP: f32 = 1.;
pub const EDGE_HERO: f32 = 5.;
pub const EDGE_PER_NOTCH: [f32; 4] = [0.7, 0.95, 1.2, 1.4];
pub const EDGE_KEPT: f32 = 0.75;
pub const EDGE_MAX: f32 = 150.;
/// Tresdar, the one hero whose E is Whetted Edge.
pub const WHETTED_EDGE_HERO: usize = 11;
/// Cleave (`Ex::cleave`): how far around the target an attack cleaves.
pub const CLEAVE_RADIUS: f32 = 225.;
/// Glass walls: length of Glass Wall, half thickness of every wall, and the
/// radius and number of sides of Kinetic Field.
pub const GLASS_WALL: f32 = 600.;
pub const GLASS_THICK: f32 = 20.;
pub const GLASS_CAGE: f32 = 330.;
pub const GLASS_SIDES: usize = 12;

/// The counterplay state of one hero, as one side may know it (`Game::counterplay`):
/// what a player needs to answer Landslide and Deathmark in a fight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Counterplay {
    /// Landslide: seconds stood in enemy heavy ground so far, towards `PIN_TIME`
    /// (0 outside it, and once pinned).
    pub pin: f32,
    /// Deathmark: seconds of the mark left (0 when not marked).
    pub bind: f32,
    /// Steps behind it the binder has left.
    pub steps: u32,
    /// The binder, only while the asking side can see her (else None: a hidden
    /// Mortessa gives nothing away), and how far the bound hero then stands from her (the
    /// leash is `BIND_LEASH`).
    pub binder: Option<usize>,
    pub reach: f32,
}

/// Cast range of an ability that has one: unit-target spells and spells that
/// land on a chosen point. A player's cast beyond it walks into range first
/// (`Order::Cast`). Lines, skillshots, dashes, blinks and self-centred spells
/// have none: they go off at once, a dash or blink as far as it reaches.
pub fn cast_range(hero: usize, slot: usize) -> Option<f32> {
    if is_unit_target(hero, slot) {
        return Some(Game::target_rule(hero, slot).0);
    }
    if is_ally_target(hero, slot) {
        return Some(ally_range(hero, slot));
    }
    match (hero, slot) {
        (0, 3) => Some(1000.),
        (2, 0) | (3, 3) | (12, 0) | (12, 1) | (12, 3) => Some(800.),
        (2, 3) | (5, 0) => Some(900.),
        (5, 1) => Some(700.),
        (5, 2) => Some(LSA_RANGE),
        (6, 2) => Some(400.),
        (9, 1) | (12, 2) => Some(750.),
        (9, 2) => Some(SHRAPNEL_RANGE),
        (9, 3) => Some(2500.),
        _ => None,
    }
}

/// Light Strike Array and Shrapnel: cast ranges.
pub const LSA_RANGE: f32 = 650.;
pub const SHRAPNEL_RANGE: f32 = 1800.;

/// True for abilities cast on an enemy unit (the one nearest the aim point).
/// Such a cast needs an enemy under the cursor: aimed at empty ground it is
/// refused (Phantom Strike can never carry Mortessa off to nowhere).
pub fn is_unit_target(hero: usize, slot: usize) -> bool {
    matches!(
        (hero, slot),
        (0, 0)
            | (1, 2)
            | (2, 2)
            | (3, 0)
            | (4, 0)
            | (4, 1)
            | (4, 3)
            | (6, 0)
            | (7, 3)
            | (8, 0)
            | (8, 1)
            | (10, 0)
            | (10, 3)
            | (11, 3)
            | (15, 0)
            | (15, 1)
    )
}

/// Cast point per hero and slot (Q W E R), in `HEROES` order: seconds between
/// the cast order and the spell's effect. The hero stands and turns to its aim
/// meanwhile; a stun, silence, knockback or (for movement spells) a root cancels
/// the cast without spending mana or cooldown. Every cast point is at least one
/// tick, so a hero starts at most one spell per tick.
pub const CAST_POINT: [[f32; 4]; 16] = [
    [0.15, 0.3, 0.1, 0.35],
    [0.25, 0.1, 0.3, 0.1],
    [0.3, 0.25, 0.3, 0.35],
    [0.3, 0.1, 0.25, 0.35],
    [0.15, 0.15, 0.1, 0.3],
    [0.3, 0.3, 0.35, 0.4],
    [0.3, 0.2, 0.3, 0.4],
    [0.1, 0.1, 0.3, 0.2],
    [0.3, 0.25, 0.3, 0.3],
    [0.3, 0.3, 0.3, 0.5],
    [0.25, 0.2, 0.1, 0.3],
    [0.2, 0.1, 0.1, 0.25],
    [0.3, 0.25, 0.25, 0.35],
    [0.3, 0.15, 0.25, 0.3],
    [0.3, 0.1, 0.2, 0.3],
    [0.3, 0.3, 0.1, 0.3],
];

// The items, their recipes, actives, passives and shops are data in
// `items.rs`; the rules for buying, the stash, the courier and item effects
// live in `economy.rs`.
pub use crate::items::*;

/// Talent trees, level-up rewards and the per-hero stat sum (`Game::hero_stats`).
#[path = "talents.rs"]
pub mod talents;
pub use talents::{Talent, TalentEffect, TalentPair, TALENTS, TALENT_LEVELS};

// ---------------------------------------------------------------- the Watchlight

/// The Watchlight (`items::WATCHLIGHT`): a ward a hero plants (`Order::Plant`,
/// aimed from its inventory slot) up to `WARD_RANGE` away. It stands `WARD_LIFE` seconds as a
/// `Kind::Ward` unit and sees `vision::WARD_SIGHT` around from above (over cliffs
/// and trees). Enemies cannot see it unless one of their heroes stands within
/// `WARD_SPOT` of it or it is inside one of their towers' or core's `TRUE_SIGHT`;
/// then only heroes can attack it, and each hit breaks one of its `WARD_HITS`.
pub const WARD_RANGE: f32 = 500.;
pub const WARD_LIFE: f32 = 360.;
pub const WARD_HITS: f32 = 2.;
/// A hero owns at most this many (inventory, stash and courier together; one
/// slot for the stack).
pub const WARD_CARRY: usize = 2;
/// Each team's shop stock: (at the start, at most, seconds per restock).
pub const WARD_STOCK: (usize, usize, f32) = (2, 4, 90.);
/// An enemy hero this close spots a ward.
pub const WARD_SPOT: f32 = 200.;
/// Towers and cores spot wards this close.
pub const TRUE_SIGHT: f32 = 700.;
/// Gold to the hero who breaks an enemy ward.
pub const WARD_BOUNTY: usize = 40;

/// Where a bot ward goes, relative to a landmark, so the spot moves with it.
#[derive(Clone, Copy, Debug)]
pub enum WardAt {
    /// The Gloamwell's spot `SHRINE_SPOTS[.0]`.
    Shrine(usize),
    /// The river crossing of lane `.0` (`LANES[.0][2]`).
    Bridge(usize),
    /// The top of jungle ledge ramp `layout::tiers::ramps()[.0]`.
    LedgeTop(usize),
    /// Point `.1` of the jungle trail `layout::trails()[.0]`.
    Trail(usize, usize),
    /// A fixed point.
    Point(Vec2),
}

/// A bot ward spot, from Dawn's side of the map (Dusk plants the mirror image):
/// the landmark, an offset from it, and the match time from which it is worth a
/// ward. Bots ward the spots that no live allied ward covers, nearest first. A new
/// objective (a camp, a pit) gets wards by adding a line here.
#[derive(Clone, Copy, Debug)]
pub struct WardSpot {
    pub at: WardAt,
    pub offset: Vec2,
    pub from: f32,
}

pub const WARD_SPOTS: [WardSpot; 9] = [
    // the Gloamwell's two spots, on our bank, clear of the fight in its ring
    WardSpot {
        at: WardAt::Shrine(0),
        offset: vec2(-230., 230.),
        from: 60.,
    },
    WardSpot {
        at: WardAt::Shrine(1),
        offset: vec2(-230., 230.),
        from: 60.,
    },
    // the river beside each crossing, a little upstream of the lane traffic
    WardSpot {
        at: WardAt::Bridge(0),
        offset: vec2(300., 260.),
        from: 0.,
    },
    WardSpot {
        at: WardAt::Bridge(2),
        offset: vec2(-300., -260.),
        from: 0.,
    },
    WardSpot {
        at: WardAt::Bridge(1),
        offset: vec2(-330., -280.),
        from: 150.,
    },
    // the enemy's jungle: its two ledges and the middle of its trails
    WardSpot {
        at: WardAt::LedgeTop(8),
        offset: vec2(0., 0.),
        from: 300.,
    },
    WardSpot {
        at: WardAt::LedgeTop(9),
        offset: vec2(0., 0.),
        from: 300.,
    },
    WardSpot {
        at: WardAt::Trail(2, 2),
        offset: vec2(0., 0.),
        from: 420.,
    },
    WardSpot {
        at: WardAt::Trail(3, 2),
        offset: vec2(0., 0.),
        from: 420.,
    },
];

impl WardSpot {
    /// Where team `team` plants this ward: on open ground.
    pub fn pos(&self, team: usize) -> Vec2 {
        let p = match self.at {
            WardAt::Shrine(k) => SHRINE_SPOTS[k % SHRINE_SPOTS.len()],
            WardAt::Bridge(l) => LANES[l % 3][2],
            WardAt::LedgeTop(r) => {
                let r = &crate::layout::tiers::ramps()[r];
                r.c - r.dir * (r.half_len + 90.)
            }
            WardAt::Trail(t, k) => {
                let t = crate::layout::trails()[t];
                t[k.min(t.len() - 1)]
            }
            WardAt::Point(p) => p,
        } + self.offset;
        let p = if team == 0 {
            p
        } else {
            crate::layout::tiers::mirror(p)
        };
        nav::grid().nearest_open(p.clamp(Vec2::splat(40.), Vec2::splat(SIZE - 40.)))
    }
}

// ---------------------------------------------------------------- the Gloamwell

/// The river shrine: it rises every `SHRINE_PERIOD` seconds from `SHRINE_FIRST`,
/// alternating between these two river spots (north, then south). Both lie on the
/// river, the line every point of which is as far from one base as the other, the
/// same way up and down river from the mid bridge, and the south one well clear of
/// Tharvok's pit (`BOSS_PIT`).
pub const SHRINE_SPOTS: [Vec2; 2] = [vec2(1760., 1760.), vec2(3040., 3040.)];
pub const SHRINE_FIRST: f32 = 120.;
pub const SHRINE_PERIOD: f32 = 120.;
/// Heroes inside this radius claim it...
pub const SHRINE_RADIUS: f32 = 260.;
/// ...after this many seconds with no enemy hero inside (time builds up while
/// one team holds it, freezes while both do, and drains while nobody does).
pub const SHRINE_CLAIM: f32 = 3.;
/// The claiming team's heroes then carry the Gloamwell's Favor this long: their
/// spells hit for 1 + `FAVOR_DAMAGE` times as much and they move `FAVOR_SPEED`
/// faster.
pub const FAVOR_TIME: f32 = 60.;
pub const FAVOR_DAMAGE: f32 = 0.15;
pub const FAVOR_SPEED: f32 = 20.;

/// The Gloamwell's state (see `SHRINE_SPOTS`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Shrine {
    /// Risen and waiting to be claimed.
    pub active: bool,
    /// Where it stands (index into `SHRINE_SPOTS`).
    pub spot: usize,
    /// Sim time of the next rising (while dormant).
    pub next: f32,
    /// Claim time built up by each team.
    pub claim: [f32; 2],
    /// Seconds of the Favor left per team.
    pub favor: [f32; 2],
    /// Risings so far, claims per team, and risings both teams fought over
    /// (heroes of both inside at once).
    pub risen: usize,
    pub claims: [usize; 2],
    pub contested: usize,
    /// Both teams have stood in this rising's ring together.
    pub fought: bool,
}

impl Shrine {
    pub fn pos(&self) -> Vec2 {
        SHRINE_SPOTS[self.spot % 2]
    }
}

// ---------------------------------------------------------------- the jungle

/// A jungle creep's numbers (`Kind::Neutral(n)` is `NEUTRALS[n]`).
#[derive(Clone, Copy, Debug)]
pub struct NeutralStats {
    pub name: &'static str,
    /// Forge model name (`assets/models/<model>.glb`).
    pub model: &'static str,
    pub hp: f32,
    pub damage: f32,
    pub range: f32,
    pub speed: f32,
    /// Seconds between attacks.
    pub period: f32,
    /// Attack point and backswing (seconds); projectile speed (0 = melee).
    pub point: f32,
    pub back: f32,
    pub missile: f32,
    /// Click / reach radius and soft-collision body radius.
    pub radius: f32,
    pub body: f32,
    /// Last-hit gold and experience (shared by the killer's team nearby).
    pub gold: usize,
    pub xp: f32,
}

pub const IMP: usize = 0;
pub const LYNX: usize = 1;
pub const SHAMAN: usize = 2;
pub const WARDEN: usize = 3;
pub const SPRITE: usize = 4;
pub const DRAKE: usize = 5;

const fn neutral(
    name: &'static str,
    model: &'static str,
    hp: f32,
    damage: f32,
    range: f32,
    speed: f32,
    period: f32,
    (point, back, missile): (f32, f32, f32),
    (radius, body): (f32, f32),
    (gold, xp): (usize, f32),
) -> NeutralStats {
    NeutralStats {
        name,
        model,
        hp,
        damage,
        range,
        speed,
        period,
        point,
        back,
        missile,
        radius,
        body,
        gold,
        xp,
    }
}

/// The jungle's creatures. They don't grow with the clock (lane creeps do), so a
/// camp that costs a level-5 hero some health falls to a farmed one in seconds.
/// Bounties sit beside the lane creeps' (22 / 32 gold, 62 experience): a small camp
/// pays about a third of a wave, an elder camp a wave and a bit.
pub const NEUTRALS: [NeutralStats; 6] = [
    neutral(
        "Mire Imp",
        "neutral_imp",
        260.,
        11.,
        80.,
        290.,
        1.0,
        (0.4, 0.4, 0.),
        (17., 15.),
        (13, 50.),
    ),
    neutral(
        "Ridge Lynx",
        "neutral_lynx",
        400.,
        17.,
        80.,
        350.,
        0.95,
        (0.35, 0.35, 0.),
        (20., 17.),
        (20, 70.),
    ),
    neutral(
        "Hollow Shaman",
        "neutral_shaman",
        320.,
        14.,
        450.,
        300.,
        1.2,
        (0.45, 0.4, 900.),
        (18., 15.),
        (26, 90.),
    ),
    neutral(
        "Stone Warden",
        "neutral_warden",
        1000.,
        34.,
        100.,
        280.,
        1.3,
        (0.5, 0.5, 0.),
        (34., 30.),
        (50, 160.),
    ),
    neutral(
        "Shard Sprite",
        "neutral_sprite",
        330.,
        16.,
        420.,
        300.,
        1.1,
        (0.4, 0.4, 950.),
        (16., 14.),
        (20, 70.),
    ),
    neutral(
        "Elder Drake",
        "neutral_drake",
        1150.,
        40.,
        480.,
        280.,
        1.4,
        (0.55, 0.5, 650.),
        (38., 32.),
        (66, 210.),
    ),
];

/// Camp kinds: small, medium, large and the hard ("elder") camp.
pub const CAMP_SMALL: usize = 0;
pub const CAMP_MEDIUM: usize = 1;
pub const CAMP_LARGE: usize = 2;
pub const CAMP_HARD: usize = 3;
pub const CAMP_NAMES: [&str; 4] = ["Small camp", "Medium camp", "Large camp", "Elder camp"];
/// The creatures each camp kind spawns.
pub const CAMP_UNITS: [&[usize]; 4] = [
    &[IMP, IMP, IMP],
    &[LYNX, LYNX, SHAMAN],
    &[WARDEN, SPRITE, SPRITE],
    &[DRAKE, DRAKE],
];
/// Every camp: (centre of its spawn box, kind). The first five lie in Dawn's
/// jungle, the last five in Dusk's, mirrored across the river. All stand on level
/// jungle ground off the lanes and the river: two glades in each side's jungle
/// between its side lane and mid (an elder and a large camp up the top side, two
/// medium camps down the bottom side), and a small pull camp beside the bottom lane.
pub const CAMPS: [(Vec2, usize); 10] = [
    (vec2(1700., 4000.), CAMP_SMALL),
    (vec2(2600., 3150.), CAMP_MEDIUM),
    (vec2(2200., 3550.), CAMP_MEDIUM),
    (vec2(1200., 2650.), CAMP_LARGE),
    (vec2(1600., 2300.), CAMP_HARD),
    (vec2(4000., 1700.), CAMP_SMALL),
    (vec2(3150., 2600.), CAMP_MEDIUM),
    (vec2(3550., 2200.), CAMP_MEDIUM),
    (vec2(2650., 1200.), CAMP_LARGE),
    (vec2(2300., 1600.), CAMP_HARD),
];
/// Half the side of a camp's square spawn box.
pub const CAMP_BOX: f32 = 150.;
/// Camps first fill at 0:30, then on every minute mark when their box is empty
/// (anyone standing in it, a creature of the camp included, blocks it): pulling a
/// camp out just before the minute stacks a second set on it.
pub const CAMP_FIRST: f32 = 30.;
pub const CAMP_PERIOD: f32 = 60.;
/// A creature gives up and walks home once it is this far from its camp...
pub const NEUTRAL_LEASH: f32 = 1300.;
/// ...or after this many seconds unhurt while it chases a target out of reach.
pub const NEUTRAL_CALM: f32 = 4.;
/// Health a creature regains per second (fraction of its maximum) on the way home
/// and once it has stood unhurt at its camp for `NEUTRAL_CALM`.
pub const NEUTRAL_REGEN: f32 = 0.05;
/// Stone Warden slam: (cooldown, radius, damage, stun).
pub const WARDEN_SLAM: (f32, f32, f32, f32) = (9., 210., 45., 0.8);
/// Hollow Shaman mend: (cooldown, fraction of a hurt camp-mate's maximum health).
pub const SHAMAN_MEND: (f32, f32) = (7., 0.22);
/// Elder Drake splash: (radius, fraction of the hit, slow, slow seconds).
pub const DRAKE_SPLASH: (f32, f32, f32, f32) = (170., 0.5, 0.25, 1.5);

/// A jungle camp's state (see `CAMPS`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Camp {
    pub pos: Vec2,
    pub kind: usize,
    /// Whose jungle it lies in (0 Dawn, 1 Dusk).
    pub side: usize,
    /// Sim time of the next spawn check.
    pub next: f32,
    /// Sets spawned, checks a unit in the box blocked, and sets spawned while
    /// creatures of an earlier set still lived (stacks).
    pub spawned: usize,
    pub blocked: usize,
    pub stacked: usize,
    /// Creatures here last-hit by each team's heroes (or their summons), and by
    /// anyone else (lane creeps, towers).
    pub farmed: [usize; 2],
    pub other: usize,
    /// What each team last saw here: (creatures of the camp alive then, sim time).
    pub seen: [(usize, f32); 2],
}

// ---------------------------------------------------------------- Tharvok

/// The boss's name for the kill feed and the inspect panel.
pub const BOSS_NAME: &str = "Tharvok, the Undertide";
/// Forge model name of the boss.
pub const BOSS_MODEL: &str = "boss_tharvok";
/// Centre of Tharvok's pit: on the river, down river of the south Gloamwell, half
/// way between the river's two southern plateaus and the bottom lane's corner.
pub const BOSS_PIT: Vec2 = vec2(3700., 3700.);
/// Tharvok never strays farther than this from the pit's centre.
pub const BOSS_LEASH: f32 = 380.;
/// Health, armour and attack damage: (at 0:00, added per minute of game time).
pub const BOSS_HP: (f32, f32) = (6000., 250.);
pub const BOSS_ARMOR: (f32, f32) = (10., 0.25);
pub const BOSS_DAMAGE: (f32, f32) = (70., 5.);
/// Spell damage taken (its hide shrugs off a quarter).
pub const BOSS_SPELL_TAKEN: f32 = 0.75;
/// Bash on its slam: (chance, stun seconds, bonus damage).
pub const BOSS_BASH: (f32, f32, f32) = (0.15, 1.0, 40.);
/// Shockwave round it while it fights: (cooldown, radius, damage, damage per
/// minute, slow, slow seconds).
pub const BOSS_WAVE: (f32, f32, f32, f32, f32, f32) = (7., 320., 60., 6., 0.4, 2.);
/// Seconds without an attacker in reach before it wades home and heals.
pub const BOSS_CALM: f32 = 3.;
/// Rises again this many seconds after it falls (uniform, the match RNG).
pub const BOSS_RESPAWN: (f32, f32) = (480., 660.);
/// Bounty: gold to every hero of the killing team, more gold for the last hit, and
/// experience shared by that team's heroes near.
pub const BOSS_BOUNTY: (usize, usize, f32) = (150, 150, 500.);

/// Ground items the boss leaves (`Drop::item`).
pub const TIDE_EMBER: usize = 0;
pub const DEEP_PEARL: usize = 1;
pub const DROP_NAMES: [&str; 2] = ["Tide Ember", "Deep Pearl"];
/// The Tide Ember fades this long after Tharvok falls, held or not.
pub const EMBER_LIFE: f32 = 300.;
/// Its holder, on dying, rises where it fell after this long.
pub const EMBER_REVIVE: f32 = 5.;
/// A Deep Pearl heals its user to full over this long; any damage breaks it.
pub const PEARL_TIME: f32 = 5.;
/// A hero picks up a drop from this close.
pub const PICKUP_RANGE: f32 = 110.;

/// Tharvok's state: the unit while it stands, when it rises again, its kills, and
/// what each team last knew of it (only a team that sees the pit knows whether it
/// is up; its fall is public news).
#[derive(Clone, Debug, Default)]
pub struct Boss {
    pub unit: Option<(usize, usize)>,
    pub next: f32,
    /// (sim time, team) of each kill.
    pub slain: Vec<(f32, usize)>,
    /// Per team: (alive when last known, sim time of that knowledge).
    pub known: [(bool, f32); 2],
}

/// An item lying on the ground (see `TIDE_EMBER`, `DEEP_PEARL`).
#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub id: usize,
    pub item: usize,
    pub pos: Vec2,
    /// Sim time it vanishes.
    pub fade: f32,
}

/// Seconds before a hero may buy back again.
pub const BUYBACK_COOLDOWN: f32 = 240.;

/// Level at which the ultimate's first rank can be learned.
pub const R_LEVEL: usize = 6;
/// Hero level required for ultimate ranks 1, 2 and 3.
pub const R_LEVELS: [usize; 3] = [6, 12, 18];
/// Highest rank of each ability slot (Q W E R): 15 points in all.
pub const MAX_RANK: [usize; 4] = [4, 4, 4, 3];
pub const MAX_LEVEL: usize = 30;
/// Levels whose level-up grants an ability point (a hero starts with one at
/// level 1): 2-9, 11-14, 16 and 18, fifteen in all.
pub const POINT_LEVELS: [usize; 14] = [2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 14, 16, 18];
/// Levels whose level-up grants a talent pick instead (`talents::TALENT_LEVELS`).
pub const TALENT_PICK_LEVELS: [usize; 4] = [10, 15, 20, 25];
/// Levels whose level-up grants +`ATTR_BONUS` to each attribute.
pub const ATTR_LEVELS: [usize; 7] = [17, 19, 21, 22, 23, 24, 26];
pub const ATTR_BONUS: usize = 3;
/// Levels 27, 28, 29 and 30 unlock the side of talent tier 0, 1, 2 and 3 a
/// hero passed over: both talents of that tier then apply.
pub const TALENT_UNLOCK_LEVELS: [usize; 4] = [27, 28, 29, 30];
/// Heroes grow by their full per-level stats to this level, and by
/// `LATE_GROWTH` of them per level after it.
pub const FULL_GROWTH_LEVEL: usize = 18;
pub const LATE_GROWTH: f32 = 0.65;
/// The longest respawn the hero's level alone sets (before the late-game clock).
pub const RESPAWN_CAP: f32 = 60.;
pub const WAVE_PERIOD: f32 = 30.;
/// Bots group up as five from this sim time (10:00); the carry joins at `CARRY_GROUP`.
pub const GROUP_TIME: f32 = 600.;
pub const SHOP_RADIUS: f32 = 700.;
/// Allies heal and restore mana this close to their fountain.
pub const FOUNTAIN_RADIUS: f32 = 550.;
/// The fountain burns enemy heroes this close to it. It stops short of the
/// core's outward face, so a winning team can still take the core.
pub const FOUNTAIN_BURN_RADIUS: f32 = 250.;
/// Allied creeps and towers can be attacked (denied) below this fraction of their health.
pub const DENY_FRACTION: f32 = 0.5;
/// Enemy creeps this close to a hero who attacks one of their heroes switch to that hero...
pub const CREEP_AGGRO_RANGE: f32 = 500.;
/// ...for this many seconds.
pub const CREEP_AGGRO_TIME: f32 = 2.3;
/// Hero kills closer together than this chain into a multi-kill.
pub const MULTI_KILL_WINDOW: f32 = 18.;
/// Enemy heroes who hurt or debuffed a hero this many seconds before it died, other
/// than the killer, are credited an assist.
pub const ASSIST_WINDOW: f32 = 15.;
/// "Tower under attack" is announced at most this often per team.
pub const TOWER_ALARM_PERIOD: f32 = 15.;
/// A ranged attack still releases if the target is at most this far beyond attack range.
const RANGE_BUFFER: f32 = 250.;
/// An idle player hero acquires enemies this close (or in attack range, if
/// that is longer) and chases them...
const IDLE_ACQUIRE: f32 = 450.;
/// ...until the target gets this much farther away than that.
const IDLE_LEASH: f32 = 250.;
/// Seconds between fog-of-war updates.
const SIGHT_PERIOD: f32 = 0.2;
/// A unit on high ground that attacks or casts at lower ground is revealed to the other
/// team for this long (it can be seen, and so hit back, from below).
pub const HIGH_GROUND_REVEAL: f32 = 1.0;
/// Chance that a basic attack from lower ground at a target on higher ground misses.
pub const UPHILL_MISS: f32 = 0.25;
/// Lane creeps deal this fraction of their attack damage to towers and cores.
const CREEP_SIEGE: f32 = 0.35;
/// Outer, mid and high-ground towers' health, and the cores'.
pub const TOWER_HP: [f32; 3] = [2800., 4000., 5600.];
pub const CORE_HP: f32 = 20000.;
/// After this many seconds (24:00) creeps deal growing bonus damage to structures.
const STALL_TIME: f32 = 1440.;
/// Respawn times start climbing steeply after this (35:00; see `hero_death`).
const LATE_RESPAWN: f32 = 2100.;
/// Most full bot decisions (`ai`, or a dead bot's shopping) in one tick.
const THINK_BUDGET: usize = 3;
pub const TOWERS_PER_LANE: usize = 3;
pub const STRUCTS_PER_TEAM: usize = 10;
pub const FORTIFY_DURATION: f32 = 5.;
pub const FORTIFY_COOLDOWN: f32 = 300.;
const STRUCT0: usize = 10; // towers/cores start index
const FIRST_MINION: usize = 30;
const LANE_OF_SLOT: [usize; 5] = [1, 0, 0, 2, 2];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Order {
    #[default]
    Idle,
    Move(Vec2),
    Attack(usize, usize), // (index, id)
    AttackMove(Vec2),
    /// Stand still without auto-acquiring targets (bots waiting for a last hit).
    Hold,
    /// Player D, hold position: stand fast and attack only what comes into
    /// attack range, never giving chase.
    HoldPosition,
    /// A cast ordered out of range: walk until the target (or point) is in
    /// cast range, then begin the cast. `tgt` is (index, id) of a unit target.
    Cast {
        slot: usize,
        p: Vec2,
        tgt: Option<(usize, usize)>,
    },
    /// Plant a Watchlight at the point: walk until it is within `WARD_RANGE`.
    Plant(Vec2),
    /// Walk to ground item `Drop::id` and pick it up.
    Pick(usize),
}

/// A basic attack in progress: windup until the attack point, then backswing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swing {
    /// Seconds since the windup began.
    pub t: f32,
    /// (index, id) of the unit being attacked.
    pub tgt: (usize, usize),
    /// True once the attack point has passed (damage dealt or projectile launched).
    pub released: bool,
}

/// A spell in its cast point (see `CAST_POINT`): the effect fires once `t`
/// reaches `point`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Casting {
    pub slot: usize,
    /// Aim point of the cast order.
    pub p: Vec2,
    /// (index, id) of the enemy a unit-target spell locked onto.
    pub tgt: Option<(usize, usize)>,
    /// Seconds since the cast began.
    pub t: f32,
    /// Length of this spell's cast point.
    pub point: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissCause {
    Uphill,
    Evaded,
}

/// A ranged basic attack in flight. It homes on its target and deals `damage` on arrival.
/// If the target dies first it flies on to `target_pos` and fizzles.
#[derive(Clone, Copy, Debug)]
pub struct Projectile {
    pub pos: Vec2,
    /// The target's current position (its last known one once it died).
    pub target_pos: Vec2,
    pub src: usize,
    pub src_id: usize,
    pub tgt: usize,
    pub tgt_id: usize,
    pub team: usize,
    /// Kind of the attacker, to pick the projectile's look.
    pub kind: Kind,
    /// Units per second.
    pub speed: f32,
    pub damage: f32,
    /// The cause fixed at release; it flies home and deals nothing.
    pub miss: Option<MissCause>,
}

#[derive(Clone, Copy, Debug)]
pub struct HasteBuff {
    pub source: usize,
    pub left: f32,
    pub ms: f32,
    pub attack: f32,
}

/// Private per-unit state, parallel to `Game::units`.
#[derive(Clone, Debug, Default)]
pub struct Ex {
    pub order: Order,
    pub target: Option<(usize, usize)>,
    pub atk_cd: f32,
    pub retarget: f32,
    pub lane: usize,
    pub wp: usize, // creep waypoint / tower tier
    pub xp: f32,
    // ---- status effects (seconds left unless noted). Renderers read these.
    /// Cannot move, attack or cast.
    pub stun: f32,
    /// Cannot move or use movement abilities; may still attack and cast.
    pub root: f32,
    /// Cannot cast; may still move and attack.
    pub silence: f32,
    /// Slowed by `slow_pct` (0..1, the strongest active slow).
    pub slow: f32,
    pub slow_pct: f32,
    /// Strongest live speed buffs, retained for HUDs and derived stats.
    pub haste: f32,
    pub haste_ms: f32,
    pub haste_as: f32,
    pub hastes: Vec<HasteBuff>,
    /// Absorbs damage until `shield_t` runs out.
    pub shield: f32,
    pub shield_t: f32,
    /// Bonus armour (cuts basic-attack damage) until `armor_t` runs out; melee
    /// attackers take `thorns` damage per hit meanwhile.
    pub armor: f32,
    pub armor_t: f32,
    pub thorns: f32,
    /// Invisible: enemies cannot acquire or target this unit. Attacking or
    /// casting reveals it; the revealing attack deals `ambush` bonus damage.
    pub invis: f32,
    pub ambush: f32,
    /// Basic attacks poison for `venom_dps` over 3 s while `venom` lasts.
    pub venom: f32,
    pub venom_dps: f32,
    /// Lifesteal fraction on basic attacks while `frenzy` lasts.
    pub frenzy: f32,
    pub lifesteal: f32,
    /// Bonus attack damage, +15% move speed, immune to slows and roots, while `rage` lasts.
    pub rage: f32,
    pub rage_dmg: f32,
    /// Spinning (Counter Helix): no basic attacks.
    pub spin: f32,
    /// Channelling ability `channel_slot` (`TP_SLOT`: a Lodestar Scroll);
    /// moving, stuns and silences end it.
    pub channel: f32,
    pub channel_slot: usize,
    /// Heroes: a Lodestar Scroll teleport under way (its channel is `channel`).
    pub tp: Option<Teleport>,
    /// Deathmark: while `mark` lasts, `mark_src`'s attacks on this hero deal
    /// `mark_amp` more, and whenever it strays past `BIND_LEASH` she steps behind
    /// it and strikes for `mark_base` (`mark_steps` more times, `mark_cd` apart).
    pub mark: f32,
    pub mark_src: usize,
    pub mark_base: f32,
    pub mark_amp: f32,
    pub mark_steps: u32,
    pub mark_cd: f32,
    /// Landslide: seconds this unit has stood in the heavy ground so far, and
    /// when that last counted (stepping out starts the count over).
    pub weight: f32,
    pub weight_t: f32,
    /// Knocked back: displaced by `knock` units per second while `knock_t` lasts.
    pub knock: Vec2,
    pub knock_t: f32,
    /// Longest damage-over-time effect on this unit (see `State::dots`).
    pub dot: f32,
    /// Flight (no spell sends a hero aloft today): seconds left toward `aloft_to`. Meanwhile nothing can
    /// touch the hero and it cannot act; landing deals `aloft_dmg` and stuns
    /// for `aloft_stun` around `aloft_to`.
    pub aloft: f32,
    pub aloft_to: Vec2,
    pub aloft_dmg: f32,
    pub aloft_stun: f32,
    /// Refraction: takes `frail_amp` more damage from everything while `frail` lasts.
    pub frail: f32,
    pub frail_amp: f32,
    /// Cleave (no spell grants it today): basic attacks cleave `cleave_pct` of their damage onto the
    /// other enemies near the target while `cleave` lasts.
    pub cleave: f32,
    pub cleave_pct: f32,
    /// Whetted Edge: notches on Tresdar's glaive (see `EDGE_PER_NOTCH`).
    pub edge: f32,
    /// Summons: the hero that owns this unit, and the sim time it expires.
    pub owner: Option<usize>,
    pub expire: f32,
    pub dmg_by: [f32; 10],
    /// Last time each hero damaged or debuffed this unit (assist credit).
    pub assist_by: [f32; 10],
    /// Last time this hero started a basic attack on an enemy hero.
    pub hero_aggro: f32,
    pub retreat: bool,
    /// Bots: the enemy structure that last shot this hero, and until when the
    /// hero keeps walking home while still near its reach (`ai`, tower danger).
    pub tower_flee: Option<(usize, f32)>,
    pub aggr: f32,
    pub ai_t: f32,
    /// Basic attack animation in progress.
    pub swing: Option<Swing>,
    /// Spell in its cast point.
    pub casting: Option<Casting>,
    /// Creeps: keep the current (hero) target until this sim time.
    pub taunt: f32,
    /// Heroes: learned rank of each ability slot (Q W E R).
    pub ranks: [usize; 4],
    /// Heroes: unspent skill points.
    pub points: usize,
    /// Heroes: kills since the last death.
    pub streak: usize,
    /// Heroes: kills in the current multi-kill chain and the time of the last one.
    pub multi: usize,
    pub last_kill: f32,
    /// Heroes: allied creeps and towers denied.
    pub denies: usize,
    /// Heroes: enemy hero deaths this hero helped with (see `ASSIST_WINDOW`).
    pub assists: usize,
    /// Heroes: sim time from which buyback is available again.
    pub buyback_at: f32,
    /// Heroes: seconds until each active item (`ACTIVE_ITEMS` order) is ready.
    pub item_cd: [f32; ACTIVES],
    /// Item effects on heroes: Stoneshell blocks `block` from each hit while
    /// `block_t` lasts; the Twinlight Mirror lasts `mirror`; the Blood Moon is
    /// toggled on; a flask and a tea restore while they last; Sunflare Powder
    /// keeps an invisible unit seen while `dusted`; a bash waits out `bash_cd`.
    pub block: f32,
    pub block_t: f32,
    pub mirror: f32,
    pub blood: bool,
    pub flask: f32,
    pub tea: f32,
    pub dusted: f32,
    pub bash_cd: f32,
    /// Wyrdwood Staff's Hex: can't attack or cast (a silence comes with it) while
    /// `hex` lasts. Ravenous Sickle's Frenzy lasts `ravage`; Briarhide Cuirass'
    /// Briar Ward lasts `briar`. `banner`: inside an allied Highcrest Banner's
    /// aura this tick.
    pub hex: f32,
    pub ravage: f32,
    pub briar: f32,
    pub banner: bool,
    /// Strongest active item auras affecting this unit this tick.
    pub aura: Aura,
    /// Seconds Blink Dagger remains disabled by damage from an enemy hero or summon.
    pub blink_lock: f32,
    /// Taunted (Berserker's Call, Duel): while `taunt_sec` lasts this unit walks
    /// to `taunt_target` and attacks it whatever its orders, and can't cast, use
    /// items or take new orders (`Game::taunted`). Ends early when the taunter falls.
    pub taunt_sec: f32,
    pub taunt_target: Option<(usize, usize)>,
    /// Hallowed Grave: no damage brings this hero below 1 health while `grave` lasts.
    pub grave: f32,
    /// Bots: a team assignment (gank, defence, push, jungle, boss) and the sim time it lapses.
    pub task: Option<(Task, f32)>,
    /// Heroes: lane role, dealt per team at the start (`deal_roles`).
    pub role: Role,
    /// Bots: the creep (index, id) a bot stands ready to last-hit or deny; it
    /// swings between decisions the moment the hit would land in time
    /// (`watch_last_hit`).
    pub watch: Option<(usize, usize)>,
    /// Bots: sim time until which a bot gives ground from a fight its side is losing.
    pub disengage: f32,
    /// Missing-call caution: stay with the wave and its nearest tower until this time.
    pub caution_until: f32,
    /// How this unit walks to its current goal round trees and cliffs (see `waypoint`).
    pub plan: Plan,
    /// Last visible position of the unit targeted by the current attack order.
    pub chase_last: Option<(usize, usize, Vec2)>,
    /// Sim time until which this unit is revealed to each team (it attacked or cast
    /// down from high ground: `HIGH_GROUND_REVEAL`).
    pub revealed: [f32; 2],
    /// Last time this unit took damage (heroes: breaks a Deep Pearl; neutrals:
    /// keeps them chasing).
    pub hurt_at: f32,
    /// Heroes: holds the Tide Ember until this sim time (0: none).
    pub ember: f32,
    /// Heroes: died holding the Ember; it rises here.
    pub ember_spot: Option<Vec2>,
    /// Heroes: Deep Pearls held, and seconds of a Pearl's heal still to run.
    pub pearls: usize,
    pub pearl_t: f32,
    /// Neutrals: home camp (index into `CAMPS`; None for the boss), the spot it
    /// stands on there, and whether it is walking home (leashed).
    pub camp: Option<usize>,
    pub home: Vec2,
    pub reset: bool,
    /// Neutrals: who hurt it lately, ((index, id), sim time), the cooldown of its
    /// skill (slam, mend, shockwave), and the last time its target stood in reach.
    pub threats: Vec<((usize, usize), f32)>,
    pub skill_cd: f32,
    /// Slam or shockwave winding up at a fixed point (centre, seconds left).
    pub neutral_cast: Option<(Vec2, f32)>,
    pub engaged_at: f32,
    /// Bots: a pull or stack in progress: 0 walk to the camp, 1 strike it, 2 lead it away.
    pub pull_phase: u8,
    /// The player idles in place after a completed move, blink, dash or Wayglass step:
    /// like hold position they attack only what is already in reach and never give chase,
    /// until the next order (see `relocate` and `act_hero`).
    pub calm: bool,
    /// Hero disables taken: stuns, roots and silences that landed on a free hero
    /// (one that only lengthens a disable already on it is not counted), and of
    /// them the roots and silences a Clearwater Charm washes off; when the last
    /// landed; and deaths within `CC_DEATH_WINDOW` of one. Bots shop a cleanse on
    /// these (`bot_active_pick`) and self-play reports them.
    pub disables: u32,
    pub washable: u32,
    pub disabled_t: f32,
    pub cc_deaths: u32,
    /// Bots: the task a ping's call gave this bot (`Game::answer_ping`); while it
    /// is still the bot's task the planner leaves the bot alone (`answering`).
    pub called: Option<(Task, f32)>,
    /// The ping kind behind `called`; distant-flight rechecks apply only to fights.
    pub called_kind: Option<PingKind>,
    /// Bots: sim time of the last ping this bot weighed (it answers each once).
    pub answered: Option<f32>,
    // ---- level 30, talents and the micro heroes
    /// Heroes: talent picks per tier (`talents::TALENT_LEVELS`): 0 none, 1 the
    /// left talent, 2 the right, 3 both (levels 27-30 unlock the passed-over side).
    pub talents: [u8; 4],
    /// Heroes: talent picks earned and not yet spent.
    pub talent_points: usize,
    /// Heroes: points added to each of strength, agility and intelligence by the
    /// attribute levels (`ATTR_LEVELS`).
    pub bonus_attrs: usize,
    /// Summons: what kind of summon this is. Treants, Spirit Bears and Familiars
    /// are `controllable`: their owner's player may order them directly.
    pub summon_kind: Option<SummonKind>,
    pub controllable: bool,
    /// Controllable summons: following an explicit player order (`order`)
    /// rather than their owner, until a Stop (`Game::order_unit_stop`).
    pub manual: bool,
    /// Entangling Claws (Spirit Bear, Bramgar in True Form): seconds until it
    /// can root again.
    pub claws_cd: f32,
    /// Familiars: Stone Form's cooldown, the drop still to fall before the slam,
    /// the seconds of stone left, and the rank it was cast at.
    pub stone_cd: f32,
    pub stone_drop: f32,
    pub stone_form: f32,
    pub stone_rank: usize,
    /// Vespera: soul charges stored, hero damage counted toward the next one,
    /// and the damage of the soul bolt in flight.
    pub soul_charges: usize,
    pub soul_dmg: f32,
    pub soul_bolt: f32,
    /// Vespera: Gravekeeper's Cloak layers up, and seconds until the next returns.
    pub cloak_layers: usize,
    pub cloak_t: f32,
    /// Bramgar: True Form seconds left and the health it adds.
    pub bear_form: f32,
    pub bear_hp: f32,
    /// Spirit Link: seconds left, and the share of attack damage the linked pair
    /// heal each other (Bramgar and his bear both carry it).
    pub link: f32,
    pub link_share: f32,
    /// Feared (Savage Roar): flees from `fear_from` and cannot attack or cast
    /// while `fear` lasts.
    pub fear: f32,
    pub fear_from: Vec2,
    /// Grave Chill: attack speed lost (a fraction) while `chill` lasts.
    pub chill: f32,
    pub chill_as: f32,
    /// Last time an enemy hero (or its summon) or a structure hurt this unit
    /// (0: never): a Spirit Bear struck this lately can't be recalled.
    pub struck_at: f32,
}

/// What a hero's summon is (`Ex::summon_kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SummonKind {
    /// Sylvarch's Nature's Call guardian.
    Treant,
    /// Bramgar's Spirit Bear: lasting, melee, Entangling Claws and Demolish.
    SpiritBear,
    /// Vespera's stone Familiars: lasting, flying, ranged, Stone Form.
    Familiar,
}

/// A hero death this soon after a disable landed counts as a death after a disable.
pub const CC_DEATH_WINDOW: f32 = 3.;

/// A walking plan: the goal it was made for, when, where that goal is on open
/// ground, and the corners still to walk through (none: straight at the goal).
#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub goal: Vec2,
    /// How near the goal the walk ends (an attacker's reach; 0 for a walk to it).
    pub reach: f32,
    pub target: Vec2,
    pub at: f32,
    pub corners: Vec<Vec2>,
    pub made: bool,
    /// Order kind and target identity this route belongs to.
    pub key: (u8, usize, usize),
    /// Last progress sample and the earliest time a stuck replan may be forced.
    pub progress_pos: Vec2,
    pub progress_at: f32,
    pub replan_after: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct CastWalk {
    pub stand: Vec2,
    pub first: Vec2,
}

/// A bot's team assignment, set by the team planner (see `plan_team`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Task {
    /// Leave the lane to catch enemy hero `.0` with the allies sent along.
    Gank(usize),
    /// Stand by allied structure `.0` against a push.
    Defend(usize),
    /// Siege enemy structure `.0` while the team has the numbers after a fight.
    Push(usize),
    /// Claim (or fight for) the Gloamwell in the river.
    Shrine,
    /// Plant a Watchlight at `WARD_SPOTS[.0]`.
    Ward(usize),
    /// Farm jungle camp `.0` (an index into `CAMPS`).
    Jungle(usize),
    /// Pull camp `.0` into the lane wave, or stack it (`stack`: draw it out of its
    /// box just before the minute so a second set spawns).
    Pull { camp: usize, stack: bool },
    /// Take Tharvok with the team.
    Boss,
    /// Pick up ground item `Drop::id`.
    Pick(usize),
    /// Answer a ping (`Game::answer_ping`): go to the spot and fight there, or,
    /// with an enemy hero (`.1`), converge on it while it is in sight.
    Rally(Vec2, Option<usize>),
}

/// A delayed area strike (meteor, artillery shell). Lands after `t`.
pub struct Pending {
    pub t: f32,
    pub src: usize,
    pub pos: Vec2,
    pub r: f32,
    pub dmg: f32,
    /// Stun applied to every enemy hit (0 = none).
    pub stun: f32,
    /// Root applied to every enemy hit (0 = none).
    pub root: f32,
    /// Ability slot that created it.
    pub slot: usize,
    /// Fx kind of the landing burst.
    pub kind: usize,
}

/// An ability projectile in flight (boulder, soul bolt, fireball, grenade). It
/// homes on `tgt` when set, else flies to the ground point `to`, and resolves the
/// spell `(hero, slot)` at `rank` on arrival.
#[derive(Clone, Copy, Debug)]
pub struct Missile {
    pub pos: Vec2,
    pub to: Vec2,
    pub tgt: Option<(usize, usize)>,
    pub speed: f32,
    pub src: usize,
    pub team: usize,
    pub hero: usize,
    pub slot: usize,
    pub rank: usize,
    /// Fx kind to draw it with (see `Fx`).
    pub kind: usize,
}

/// A lasting area: burning ground, a chill field, an aura that follows a hero.
/// Every `period` seconds it pulses: `dmg` to enemies inside (only the nearest one
/// when `single`), `heal` to allied heroes and summons inside, and `slow` (a
/// fraction) on enemies inside. A capsule from `pos` to `to` (equal for circles).
#[derive(Clone, Copy, Debug)]
pub struct Zone {
    pub pos: Vec2,
    pub to: Vec2,
    pub r: f32,
    pub team: usize,
    pub src: usize,
    pub left: f32,
    pub tick: f32,
    pub period: f32,
    pub dmg: f32,
    pub heal: f32,
    pub slow: f32,
    /// Aura: stays centred on this unit and ends when it dies.
    pub follow: Option<usize>,
    /// Ends when `src` stops channelling.
    pub channel: bool,
    pub single: bool,
    /// Landslide: an enemy that stays inside for `PIN_TIME` is stunned for
    /// `pin_stun` and takes `pin_dmg` (both 0 for other zones).
    pub pin_dmg: f32,
    pub pin_stun: f32,
    /// Refraction: enemies inside take this much more damage (see `Ex::frail`).
    pub amp: f32,
    /// A glass wall: the capsule blocks the caster's enemies (see `wall_block`).
    pub wall: bool,
    /// Fx kind to draw it with (see `Fx`).
    pub kind: usize,
    /// Ability slot of `src` that made it (`NO_SLOT` for none).
    pub slot: usize,
}

/// `Zone::slot` and `Dot::slot` of an area or a damage over time no ability made.
pub const NO_SLOT: usize = 9;

/// Damage over time on one unit: `dps` for `left` seconds, ticking every 0.5 s.
#[derive(Clone, Copy, Debug)]
pub struct Dot {
    pub src: usize,
    pub tgt: usize,
    pub tgt_id: usize,
    pub dps: f32,
    pub left: f32,
    pub tick: f32,
    /// Fx kind of the effect (17 poison, 8 thorns).
    pub kind: usize,
    /// Ability slot of `src` that applied it (`NO_SLOT` for none).
    pub slot: usize,
}

/// Gameplay events for the presentation layer (audio, popups, announcer).
/// The sim appends; the frontend reads entries newer than the last one it saw
/// (`State::cue_seq` counts every cue ever pushed, so readers track that).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    /// Basic attack started its windup.
    AttackStart {
        src: usize,
    },
    /// Melee strike landed or ranged projectile launched.
    AttackRelease {
        src: usize,
        tgt: usize,
    },
    /// A projectile (or melee strike) dealt damage.
    AttackHit {
        src: usize,
        tgt: usize,
    },
    /// A basic attack missed: one from lower ground at a target on higher
    /// ground (`UPHILL_MISS`), or one the target dodged (evasion). Clients show
    /// the preserved cause over the target.
    Miss {
        src: usize,
        tgt: usize,
        cause: MissCause,
    },
    /// Hero `src` lost its attack target; the cue is the resolved destination on the
    /// way to its last visible position.
    TargetLost {
        src: usize,
    },
    /// Hero `src` began the cast point of ability `slot` (wind-up animation).
    CastStart {
        src: usize,
        slot: usize,
    },
    /// Hero `src`'s ability `slot` went off (end of its cast point).
    Cast {
        src: usize,
        slot: usize,
    },
    Death {
        unit: usize,
        killer: usize,
    },
    /// Gold awarded to hero `src` for a last hit, kill, assist or tower.
    Bounty {
        src: usize,
        gold: usize,
    },
    Deny {
        src: usize,
        victim: usize,
    },
    LevelUp {
        unit: usize,
    },
    FirstBlood {
        killer: usize,
    },
    /// n = kills in the chain, 2 to 5 (each within `MULTI_KILL_WINDOW` of the last).
    MultiKill {
        killer: usize,
        n: usize,
    },
    /// n = consecutive kills without dying, from 3 (capped at 10).
    Streak {
        killer: usize,
        n: usize,
    },
    /// Hero `victim` died on a streak of `n` (3 or more) kills, which is now over.
    StreakBroken {
        victim: usize,
        n: usize,
    },
    TowerFall {
        team: usize,
    },
    TowerUnderAttack {
        team: usize,
    },
    Fortify {
        team: usize,
    },
    Victory {
        team: usize,
    },
    /// Hero `unit` put a skill point into `slot`.
    Learn {
        unit: usize,
        slot: usize,
    },
    /// Hero `unit` came back at its fountain.
    Respawn {
        unit: usize,
    },
    /// A delayed or travelling ability of hero `src` (slot Q W E R) landed at the
    /// cue position: a missile arrived, a shell fell, a Deathmark step struck.
    SpellImpact {
        src: usize,
        slot: usize,
    },
    /// Hero `src` used active item `slot` (`ACTIVE_ITEMS[slot]`: 0 Clearwater
    /// Charm, 1 Wayglass Shard, 2 Hearthward Lantern, ...) where it stood.
    ItemUse {
        src: usize,
        slot: usize,
    },
    BloodMoon {
        src: usize,
        enabled: bool,
    },
    /// Hero `src` planted a Watchlight at the cue position.
    Plant {
        src: usize,
    },
    /// Hero `src`'s attack on `tgt` was a critical strike (Dawnsplitter).
    Crit {
        src: usize,
        tgt: usize,
    },
    /// Hero `src`'s attack bashed (stunned) `tgt` (Stonefall Maul).
    Bash {
        src: usize,
        tgt: usize,
    },
    /// Hero `unit`'s courier handed it its items.
    Delivered {
        unit: usize,
    },
    /// Hero `src` began reading a Lodestar Scroll. The cue sits where it will
    /// land, so whoever sees that spot sees its marker.
    TeleportStart {
        src: usize,
    },
    /// Hero `src`'s teleport landed at the cue position.
    Teleport {
        src: usize,
    },
    /// Hero `src`'s teleport was broken off (the cue sits at its landing).
    TeleportCancel {
        src: usize,
    },
    /// The Gloamwell rose at `SHRINE_SPOTS[spot]` (public news).
    ShrineRise {
        spot: usize,
    },
    /// Team `team` claimed the Gloamwell and carries its Favor (public news).
    ShrineClaim {
        team: usize,
    },
    /// A jungle creature or the boss used its skill: 0 Stone Warden slam, 1 Hollow
    /// Shaman mend, 2 Tharvok's shockwave, 3 Tharvok's bash.
    NeutralSkill {
        src: usize,
        skill: usize,
    },
    /// Team `team` slew Tharvok (`killer` landed the blow; public news).
    BossSlain {
        team: usize,
        killer: usize,
    },
    /// Hero `unit` picked up `item` (`TIDE_EMBER` is public news, `DEEP_PEARL` not).
    Pickup {
        unit: usize,
        item: usize,
    },
    /// Hero `unit` fell holding the Tide Ember: it rises where it fell in
    /// `EMBER_REVIVE` seconds (no kill, no bounty).
    EmberSave {
        unit: usize,
        killer: usize,
    },
    /// Hero `unit` rose from the Tide Ember where it fell.
    EmberRevive {
        unit: usize,
    },
    /// Hero `unit`'s unused Tide Ember faded.
    EmberFade {
        unit: usize,
    },
    /// Hero `unit` began a Deep Pearl's heal; `PearlBreak`: damage broke it.
    PearlUse {
        unit: usize,
    },
    PearlBreak {
        unit: usize,
    },
    /// Hero `src` pinged the cue position for its team (`kind`: a `PingKind`
    /// index, fight, push, defend or gather). Only its own team perceives it.
    Ping {
        src: usize,
        kind: usize,
    },
    /// Hero `src` fired a tactical chat-wheel directive (`call`: `ChatCall` index 0..5).
    /// Only its own team perceives it.
    ChatWheel {
        src: usize,
        call: usize,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct CueAt {
    pub time: f32,
    pub pos: Vec2,
    pub cue: Cue,
    /// Whether each team perceived the cue where and when it happened (fog of war;
    /// see `Game::cue_seen`). Clients read it through `heard_by`.
    pub seen: [bool; 2],
}

/// How much of a cue a team's client may present.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    /// In sight (or the team's own unit): show it and play it where it happened.
    Seen,
    /// Out of sight but public news: an enemy hero fell in the fog. Announce it
    /// (kill feed, announcer line), but draw and play nothing at its position.
    Announced,
    /// Out of sight: present nothing.
    Hidden,
}

impl CueAt {
    /// What `team`'s client may present of this cue.
    pub fn heard_by(&self, team: usize) -> Heard {
        if self.seen[team.min(1)] {
            Heard::Seen
        } else if matches!(self.cue, Cue::Death { unit, .. } if unit < 10) {
            Heard::Announced
        } else {
            Heard::Hidden
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub time: f32,
    pub source: &'static str,
    pub amount: f32,
    pub origin: Vec2,
}
/// The private columns of a scoreboard row as known to the viewing team.
pub struct ScoreIntel {
    /// The item slots (`Game::item_slots`), as last seen.
    pub slots: [Option<usize>; MAX_ITEMS],
    pub gold: Option<usize>,
    pub dealt: Option<f32>,
}

pub struct State {
    pub practice: bool,
    pub hits: Vec<Hit>,
    /// The death recap's log for every other human seat (`hits` is unit 0's): what
    /// hurt hero `i` in its last eight seconds, kept while seat `i` is human.
    pub seat_hits: [Vec<Hit>; 10],
    pub rng: u64,
    pub ex: Vec<Ex>,
    pub next_wave: f32,
    pub wave: usize,
    /// When true, the player hero (units[0]) is driven by the bot AI too (tests / demo).
    pub autopilot: bool,
    pub pending: Vec<Pending>,
    pub next_id: usize,
    /// Kill feed: (time, text).
    pub events: Vec<(f32, String)>,
    /// Total damage dealt to enemies per hero.
    pub dealt: [f32; 10],
    /// Each hero has just one opposing team. Keep its last sighting even with Tab closed.
    scouted_slots: [[Option<usize>; MAX_ITEMS]; 10],
    pub casts: [usize; 10],
    /// Recent gameplay cues (bounded ring; see `Cue`).
    pub cues: std::collections::VecDeque<CueAt>,
    /// Total cues ever pushed; the newest cue has sequence number `cue_seq - 1`.
    pub cue_seq: u64,
    /// Ranged basic attacks in flight.
    pub projectiles: Vec<Projectile>,
    /// Last "tower under attack" announcement per team.
    pub tower_alarm: [f32; 2],
    pub fortify_left: [f32; 2],
    pub fortify_cd: [f32; 2],
    /// First blood has been drawn.
    pub first_blood: bool,
    /// Ability projectiles in flight.
    pub missiles: Vec<Missile>,
    /// Lasting areas and auras.
    pub zones: Vec<Zone>,
    /// Damage over time effects.
    pub dots: Vec<Dot>,
    /// Items each hero sold and times each hero bought back.
    pub sold: [usize; 10],
    pub buybacks: [usize; 10],
    /// Bot team planner: next defence check and next gank try, per team.
    pub plan_t: [f32; 2],
    pub gank_t: [f32; 2],
    /// What each team sees (fog of war), and when it is next brought up to date.
    pub sight: Sight,
    pub sight_t: f32,
    /// The river shrine and the Favor it grants.
    pub shrine: Shrine,
    /// Damage enemy heroes (and their summons) dealt to each team's heroes, by
    /// spells and by attacks: bots read it to shop against casters.
    pub hero_dmg_taken: [[f32; 2]; 2],
    /// Uses of each active item (`ACTIVE_ITEMS` order), both teams together.
    pub item_uses: [usize; ACTIVES],
    /// Watchlights in each team's shop, and the sim time the next one comes in.
    pub ward_stock: [usize; 2],
    pub ward_restock: [f32; 2],
    /// Watchlights each team planted, and each team's that enemies broke.
    pub wards_planted: [usize; 2],
    pub wards_broken: [usize; 2],
    /// How sharply each team's bots play (see `Difficulty`).
    pub difficulty: [Difficulty; 2],
    /// The match seed: bots derive their small timing errors from it (`Game::jitter`).
    pub seed: u64,
    /// The autopilot setting the lane roles were last dealt for (`deal_roles`).
    pub roles_for: Option<bool>,
    /// Bots' memory, per team, of where each hero of the other side was last
    /// seen and when (the team planner keeps it; `Game::boss_clear`).
    pub bot_seen: [[(Vec2, f32); 10]; 2],
    /// The jungle camps (`CAMPS` order).
    pub camps: Vec<Camp>,
    /// Tharvok, the river boss.
    pub boss: Boss,
    /// Items on the ground, and the next drop id.
    pub drops: Vec<Drop>,
    pub drop_seq: usize,
    /// Pulls and stacks bots made, per team: (pulls, stacks).
    pub pulls: [(usize, usize); 2],
    /// Jungle creatures each hero last-hit (its summons' kills included).
    pub jungle_cs: [usize; 10],
    /// Tide Embers picked up (all, and by a core), Embers burned, Pearls drunk.
    pub relics: [usize; 4],
    /// Bot planner: next boss check and next pull or stack try, per team.
    pub boss_t: [f32; 2],
    pub pull_t: [f32; 2],
    /// Each hero's stash, paid recipes, quick-buy goal, slots and gold ledger.
    pub purse: [Purse; 10],
    /// Player items bought by quick-buy automation, waiting for the client toast.
    pub auto_purchases: Vec<usize>,
    /// The same for every other human seat (`auto_purchases` is unit 0's), so each
    /// online player's client toasts its own automatic buys.
    pub seat_auto_purchases: [Vec<usize>; 10],
    /// Each hero's own courier (`couriers[h]` serves hero `h`).
    pub couriers: Vec<Courier>,
    /// Lodestar Scroll teleports each team's heroes landed.
    pub tp_landed: [usize; 2],
    /// Recent pings (both teams; each team sees only its own, `Game::pings`),
    /// each hero's ping times inside the rate limit's window, when each team's
    /// bots may next ping, and pings made and bot answers given per team.
    pub pings: Vec<Ping>,
    pub ping_log: [Vec<f32>; 10],
    pub bot_ping_t: [f32; 2],
    pub pings_made: [usize; 2],
    pub ping_answers: [usize; 2],
    /// Rate limit, recent team chat-wheel callouts, and allied bots that responded to the latest call.
    pub chat_rate: [Vec<f32>; 10],
    /// When Tharvok last shrugged off hero `i`'s hit from outside his pit (the HUD says
    /// so to that player; nothing in the sim reads it).
    pub pit_blocked: [f32; 10],
    pub chat_log: Vec<ChatMessage>,
    pub last_call_responders: [Vec<usize>; 2],
    /// A Twinlight Mirror's rebound is being dealt (it doesn't rebound again).
    pub rebound: bool,
    /// Hero slots (bit `i` for unit `i`, 0..10) a human plays while `autopilot`
    /// is off; the bots drive every other slot. Single player: `1` (unit 0).
    pub human_mask: u16,
    /// The hero and ability slot whose effect is being resolved now (a cast, a
    /// missile, a delayed strike, a zone or a damage over time): talents that
    /// strengthen one ability read it (`talents.rs`).
    pub spell_ctx: Option<(usize, usize)>,
}

struct Base {
    hp: f32,
    hp_l: f32,
    dmg: f32,
    dmg_l: f32,
    range: f32,
    speed: f32,
    mana: f32,
    mana_l: f32,
    period: f32,
    /// Multiplier on damage taken (sturdy frames take less).
    taken: f32,
}

const fn base(
    hp: f32,
    hp_l: f32,
    dmg: f32,
    dmg_l: f32,
    range: f32,
    speed: f32,
    mana: f32,
    mana_l: f32,
    period: f32,
    taken: f32,
) -> Base {
    Base {
        hp,
        hp_l,
        dmg,
        dmg_l,
        range,
        speed,
        mana,
        mana_l,
        period,
        taken,
    }
}

/// Base stats per hero, in `HEROES` order:
/// hp (+/level), attack damage (+/level), range, move speed, mana (+/level),
/// attack period, damage-taken multiplier.
const HERO_BASE: [Base; 16] = [
    base(495., 78., 45., 4.1, 550., 330., 300., 35., 0.8, 1.),
    base(620., 86., 49., 3.3, 160., 320., 260., 25., 0.9, 0.87),
    base(495., 76., 40., 3., 500., 325., 420., 45., 0.9, 1.02),
    base(740., 96., 58., 3.8, 150., 310., 280., 28., 1.05, 0.8),
    base(640., 100., 63., 5.6, 150., 350., 260., 26., 0.7, 0.95),
    base(595., 96., 43., 3.2, 575., 320., 440., 48., 0.95, 1.1),
    base(660., 98., 52., 3.8, 550., 320., 400., 42., 0.95, 0.74),
    base(780., 120., 70., 6.6, 155., 340., 230., 22., 0.84, 1.),
    base(580., 87., 46., 3.3, 550., 315., 420., 45., 0.95, 0.94),
    base(640., 97., 52., 4.2, 575., 305., 330., 32., 1.0, 0.92),
    base(580., 90., 53., 5., 150., 340., 280., 28., 0.72, 0.81),
    base(760., 115., 66., 6.2, 175., 330., 260., 26., 0.77, 1.02),
    base(600., 92., 46., 3.2, 525., 315., 430., 46., 0.95, 0.79),
    base(700., 100., 52., 3.8, 575., 320., 420., 44., 0.9, 0.79),
    base(720., 98., 60., 4.8, 520., 320., 280., 28., 0.84, 0.86),
    base(610., 88., 50., 3.6, 550., 310., 420., 45., 0.95, 0.88),
];

fn hero_base(h: usize) -> &'static Base {
    &HERO_BASE[h % HERO_BASE.len()]
}

/// The base-stats table of docs/heroes.md (between its `base-table` markers), generated
/// from `HERO_BASE` and `HERO_ATTACK`; the kit test `docs_tables_are_the_sim` keeps the
/// file in step (`ECLIPSE_WRITE_DOCS=1` rewrites it).
pub fn docs_base_table() -> String {
    let n = |v: f32| {
        if (v - v.round()).abs() < 1e-3 {
            format!("{}", v.round() as i64)
        } else {
            format!("{v:.2}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string()
        }
    };
    let mut out = String::from(
        "| # | Hero | Role | HP (+/lvl) | Attack (+/lvl) | Range | Speed | Mana (+/lvl) | Attack period | Attack point / backswing | Projectile | Damage taken |\n\
         | - | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for h in 0..HERO_BASE.len() {
        let b = hero_base(h);
        let (point, back, proj) = HERO_ATTACK[h];
        out += &format!(
            "| {h} | {} | {} | {} (+{}) | {} (+{}) | {} | {} | {} (+{}) | {:.2} s | {point:.2} / {back:.2} | {} | {}% |\n",
            HEROES[h],
            ROLES[h],
            n(b.hp),
            n(b.hp_l),
            n(b.dmg),
            n(b.dmg_l),
            n(b.range),
            n(b.speed),
            n(b.mana),
            n(b.mana_l),
            b.period,
            if proj > 0. { n(proj) } else { "melee".into() },
            n(b.taken * 100.),
        );
    }
    out
}

/// Basic attack timing per hero: (attack point, backswing, projectile speed).
const HERO_ATTACK: [(f32, f32, f32); 16] = [
    (0.3, 0.4, 1200.),
    (0.35, 0.35, 0.),
    (0.45, 0.35, 900.),
    (0.5, 0.45, 0.),
    (0.25, 0.3, 0.),
    (0.4, 0.45, 1000.),
    (0.4, 0.4, 950.),
    (0.35, 0.35, 0.),
    (0.45, 0.4, 900.),
    (0.45, 0.45, 850.),
    (0.3, 0.3, 0.),
    (0.35, 0.35, 0.),
    (0.45, 0.4, 950.),
    (0.4, 0.45, 900.),
    (0.4, 0.4, 1000.),
    (0.45, 0.4, 900.),
];

/// Basic attack timing at normal attack speed: (attack point, backswing, projectile speed).
/// Damage lands (melee) or the projectile launches (ranged) at the attack point.
/// A projectile speed of 0 means melee.
pub fn attack_profile(k: Kind) -> (f32, f32, f32) {
    match k {
        Kind::Hero(h) => HERO_ATTACK[h % HERO_ATTACK.len()],
        Kind::Melee => (0.45, 0.4, 0.),
        Kind::Ranged => (0.45, 0.4, 900.),
        Kind::Tower => (0.25, 0.4, 750.),
        Kind::Core => (0.3, 0.5, 750.),
        Kind::Ward => (0., 0., 0.),
        Kind::Neutral(n) => {
            let s = &NEUTRALS[n % NEUTRALS.len()];
            (s.point, s.back, s.missile)
        }
        Kind::Boss => (0.5, 0.55, 0.),
        Kind::Courier => (0., 0., 0.),
    }
}

fn base_period(k: Kind) -> f32 {
    match k {
        Kind::Hero(h) => hero_base(h).period,
        Kind::Core => 1.2,
        Kind::Neutral(n) => NEUTRALS[n % NEUTRALS.len()].period,
        Kind::Boss => 1.15,
        _ => 1.0,
    }
}

pub fn radius(k: Kind) -> f32 {
    match k {
        Kind::Hero(_) => 28.,
        Kind::Melee => 18.,
        Kind::Ranged => 16.,
        Kind::Tower => 76.,
        Kind::Core => 160.,
        Kind::Ward => 14.,
        Kind::Neutral(n) => NEUTRALS[n % NEUTRALS.len()].radius,
        Kind::Boss => 64.,
        Kind::Courier => 14.,
    }
}

/// Soft-collision body: (radius, mobility). Structures never move; heroes are
/// heavier than creeps so they shoulder through a wave instead of bouncing off it.
fn body(k: Kind) -> (f32, f32) {
    match k {
        Kind::Hero(_) => (24., 0.45),
        Kind::Melee => (17., 1.),
        Kind::Ranged => (15., 1.),
        // the forge models' plinths: a tower's octagon, the core's main tier
        // (its front stairs are left open to walk up to)
        Kind::Tower => (72., 0.),
        Kind::Core => (150., 0.),
        // wards stand among the units without shouldering anyone
        Kind::Ward => (0., 0.),
        // a warden or a drake shoulders lighter creatures aside; nobody shoves the boss
        Kind::Neutral(n) => {
            let b = NEUTRALS[n % NEUTRALS.len()].body;
            (b, if b > 25. { 0.45 } else { 0.9 })
        }
        Kind::Boss => (56., 0.04),
        // light enough to be shouldered aside
        Kind::Courier => (10., 1.),
    }
}
/// Largest sum of two body radii.
const BODY_REACH: f32 = 150. + 56.;

pub fn fountain(team: usize) -> Vec2 {
    crate::contract::fountain(team)
}

pub fn lane_pt(team: usize, lane: usize, k: usize) -> Vec2 {
    if team == 0 {
        LANES[lane][k]
    } else {
        LANES[lane][4 - k]
    }
}

pub fn tower_pos(team: usize, lane: usize, tier: usize) -> Vec2 {
    let p0 = lane_pt(team, lane, 0);
    if lane == 1 {
        let mid = lane_pt(team, 1, 2);
        return p0.lerp(mid, [0.77, 0.52, 0.26][tier.min(2)]);
    }
    let p1 = lane_pt(team, lane, 1);
    let corner = lane_pt(team, lane, 2);
    match tier {
        0 => p1.lerp(corner, 0.60),
        1 => p1,
        _ => p0.lerp(p1, 0.50),
    }
}

fn tower_index(team: usize, lane: usize, tier: usize) -> usize {
    STRUCT0 + team * STRUCTS_PER_TEAM + lane * TOWERS_PER_LANE + tier
}
fn core_index(team: usize) -> usize {
    STRUCT0 + team * STRUCTS_PER_TEAM + 9
}

fn is_struct(k: Kind) -> bool {
    matches!(k, Kind::Tower | Kind::Core)
}
fn is_minion(k: Kind) -> bool {
    matches!(k, Kind::Melee | Kind::Ranged)
}
fn is_hero(k: Kind) -> bool {
    matches!(k, Kind::Hero(_))
}
/// A jungle creature or the boss.
fn is_neutral(k: Kind) -> bool {
    matches!(k, Kind::Neutral(_) | Kind::Boss)
}

fn mk(id: usize, team: usize, kind: Kind, pos: Vec2) -> Unit {
    Unit {
        id,
        team,
        kind,
        pos,
        facing: vec2(1., 0.),
        hp: 1.,
        max_hp: 1.,
        mana: 0.,
        max_mana: 0.,
        range: 0.,
        damage: 0.,
        level: 1,
        gold: 0,
        kills: 0,
        deaths: 0,
        cs: 0,
        respawn: 0.,
        cd: [0.; 4],
        items: [0; ITEM_KINDS],
    }
}

fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    p.distance(seg_closest(p, a, b))
}

/// The point of segment `a`→`b` nearest `p`.
fn seg_closest(p: Vec2, a: Vec2, b: Vec2) -> Vec2 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-3)).clamp(0., 1.);
    a + ab * t
}

impl Game {
    pub fn new(hero: usize) -> Self {
        Self::with_seed(hero, 0xC0FF_EE11 ^ (hero as u64 * 7919))
    }

    pub fn with_seed(hero: usize, seed: u64) -> Self {
        Self::build(seed, |_| Self::deal_heroes(seed, hero))
    }

    /// A match with a fixed lineup: `picks[0..5]` play Dawn (unit 0 is the
    /// player), `picks[5..10]` Dusk. No hero id may appear twice.
    pub fn with_lineup(picks: [usize; 10], seed: u64) -> Self {
        Self::build(seed, |_| picks)
    }

    fn build(seed: u64, lineup: impl FnOnce(&mut Game) -> [usize; 10]) -> Self {
        let mut g = Game {
            units: vec![],
            time: 0.,
            winner: None,
            effects: vec![],
            score: [0; 2],
            inner: State {
                practice: false,
                hits: vec![],
                seat_hits: Default::default(),
                rng: seed | 1,
                ex: vec![],
                next_wave: 8.,
                wave: 0,
                autopilot: false,
                pending: vec![],
                next_id: 0,
                events: vec![],
                dealt: [0.; 10],
                scouted_slots: [[None; MAX_ITEMS]; 10],
                casts: [0; 10],
                cues: std::collections::VecDeque::new(),
                cue_seq: 0,
                projectiles: vec![],
                tower_alarm: [-TOWER_ALARM_PERIOD; 2],
                fortify_left: [0.; 2],
                fortify_cd: [0.; 2],
                first_blood: false,
                missiles: vec![],
                zones: vec![],
                dots: vec![],
                sold: [0; 10],
                buybacks: [0; 10],
                plan_t: [0.; 2],
                gank_t: [0.; 2],
                sight: Sight::default(),
                sight_t: 0.,
                shrine: Shrine {
                    next: SHRINE_FIRST,
                    ..Default::default()
                },
                hero_dmg_taken: [[0.; 2]; 2],
                item_uses: [0; ACTIVES],
                ward_stock: [WARD_STOCK.0; 2],
                ward_restock: [WARD_STOCK.2; 2],
                wards_planted: [0; 2],
                wards_broken: [0; 2],
                difficulty: [Difficulty::Normal; 2],
                seed,
                roles_for: None,
                bot_seen: [[(Vec2::ZERO, f32::NEG_INFINITY); 10]; 2],
                camps: CAMPS
                    .iter()
                    .enumerate()
                    .map(|(k, &(pos, kind))| Camp {
                        pos,
                        kind,
                        side: usize::from(k >= CAMPS.len() / 2),
                        next: CAMP_FIRST,
                        ..Default::default()
                    })
                    .collect(),
                boss: Boss {
                    known: [(true, 0.); 2],
                    ..Default::default()
                },
                drops: vec![],
                drop_seq: 0,
                pulls: [(0, 0); 2],
                jungle_cs: [0; 10],
                relics: [0; 4],
                boss_t: [0.; 2],
                pull_t: [0.; 2],
                purse: [Purse::default(); 10],
                auto_purchases: vec![],
                seat_auto_purchases: Default::default(),
                couriers: vec![],
                tp_landed: [0; 2],
                pings: vec![],
                ping_log: Default::default(),
                bot_ping_t: [0.; 2],
                pings_made: [0; 2],
                ping_answers: [0; 2],
                chat_rate: Default::default(),
                pit_blocked: [-100.; 10],
                chat_log: vec![],
                last_call_responders: [vec![], vec![]],
                rebound: false,
                human_mask: 1,
                spell_ctx: None,
            },
        };
        let picks = lineup(&mut g);
        for team in 0..2 {
            for slot in 0..5 {
                let h = picks[team * 5 + slot];
                let i = g.push(team, Kind::Hero(h), fountain(team));
                // Leave the middle of the fountain free for the player.
                let offset = [
                    Vec2::ZERO,
                    vec2(-52., -115.),
                    vec2(-52., -228.),
                    vec2(115., 52.),
                    vec2(228., 52.),
                ][slot];
                g.units[i].pos += if team == 0 { offset } else { -offset };
                g.recompute(i);
                g.units[i].hp = g.units[i].max_hp;
                g.units[i].mana = g.units[i].max_mana;
                g.inner.ex[i].lane = LANE_OF_SLOT[slot];
                g.inner.ex[i].points = 1;
                let a = 0.85 + 0.4 * g.rand();
                g.inner.ex[i].aggr = a;
                // bots think in turn, a couple a tick, rather than all ten at once
                g.inner.ex[i].ai_t = (team * 5 + slot) as f32 * 0.025;
            }
        }
        // heroes 0..5 team 0, 5..10 team 1
        for team in 0..2 {
            for lane in 0..3 {
                for tier in 0..TOWERS_PER_LANE {
                    let i = g.push(team, Kind::Tower, tower_pos(team, lane, tier));
                    let u = &mut g.units[i];
                    // inner towers hold longer: a lost lane is not a lost base
                    u.max_hp = TOWER_HP[tier];
                    u.hp = u.max_hp;
                    u.damage = 170.;
                    u.range = 620.;
                    g.inner.ex[i].lane = lane;
                    g.inner.ex[i].wp = tier;
                }
            }
            let i = g.push(team, Kind::Core, BASES[team]);
            let u = &mut g.units[i];
            u.max_hp = CORE_HP;
            u.hp = CORE_HP;
            u.damage = 180.;
            u.range = 650.;
        }
        debug_assert_eq!(g.units.len(), FIRST_MINION);
        // the two team planners run half a second apart
        g.inner.plan_t = [0., 0.5];
        g.deal_roles();
        // Tharvok is in his pit from the start (everyone knows it)
        g.spawn_boss();
        g.spawn_couriers();
        // every hero starts with a Lodestar Scroll
        for i in 0..10 {
            g.grant_scroll(i);
        }
        g.update_sight();
        g
    }

    /// Ten of the heroes play in a match: the player's pick on unit 0 and nine
    /// of the others dealt to the bots in a seeded random order (units 1..5 join
    /// the player on Dawn, 5..10 are Dusk). No hero appears twice.
    /// `hero` for the player plus the others shuffled by `seed`, first nine kept.
    fn deal_heroes(seed: u64, hero: usize) -> [usize; 10] {
        let n = HEROES.len();
        let hero = hero % n;
        // splitmix64 spreads even neighbouring seeds over every lineup
        let mut state = seed;
        let mut next = || {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        let mut rest: Vec<usize> = (0..n).filter(|&h| h != hero).collect();
        for k in (1..rest.len()).rev() {
            let j = (next() % (k as u64 + 1)) as usize;
            rest.swap(k, j);
        }
        let mut picks = [hero; 10];
        picks[1..].copy_from_slice(&rest[..9]);
        picks
    }

    /// Hero id of unit `i` (heroes are units 0..10).
    pub fn hero_of(&self, i: usize) -> Option<usize> {
        self.hero_kind(i)
    }

    fn rand(&mut self) -> f32 {
        let mut x = self.inner.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.inner.rng = x;
        (x >> 40) as f32 / (1u64 << 24) as f32
    }

    fn push(&mut self, team: usize, kind: Kind, pos: Vec2) -> usize {
        let id = self.inner.next_id;
        self.inner.next_id += 1;
        let u = mk(id, team, kind, pos);
        // Reuse only a dead slot of exactly the same kind (a creep, creature,
        // ward or courier), so a spawn can never inherit another unit class's
        // stale references.
        if is_minion(kind) || is_neutral(kind) || kind == Kind::Ward || kind == Kind::Courier {
            if let Some(i) = (FIRST_MINION..self.units.len())
                .find(|&i| self.units[i].hp <= 0. && self.units[i].kind == kind)
            {
                self.units[i] = u;
                self.inner.ex[i] = Ex::default();
                return i;
            }
        }
        self.units.push(u);
        self.inner.ex.push(Ex::default());
        self.units.len() - 1
    }

    fn hero_kind(&self, i: usize) -> Option<usize> {
        if let Kind::Hero(h) = self.units[i].kind {
            Some(h)
        } else {
            None
        }
    }

    fn recompute(&mut self, i: usize) {
        let Some(h) = self.hero_kind(i) else { return };
        if self.units[i].items[BLOODMOON_FANG] == 0 {
            self.inner.ex[i].blood = false;
        }
        let b = hero_base(h);
        let it = self.hero_stats(i);
        let u = &mut self.units[i];
        let l = Self::growth_levels(u.level);
        let old = u.max_hp;
        let oldm = u.max_mana;
        let form = self.inner.ex[i].bear_form > 0.;
        let form_hp = if form { self.inner.ex[i].bear_hp } else { 0. };
        u.max_hp = b.hp + b.hp_l * l + it.health + form_hp;
        u.damage = b.dmg + b.dmg_l * l + it.damage;
        u.max_mana = b.mana + b.mana_l * l + it.mana;
        u.range = if form { TRUE_FORM_RANGE } else { b.range };
        if u.hp > 0. && old > 1. {
            u.hp = (u.hp + (u.max_hp - old).max(0.)).min(u.max_hp);
            u.mana = (u.mana + (u.max_mana - oldm).max(0.)).min(u.max_mana);
        }
        self.update_auras();
    }

    pub fn speed(&self, i: usize) -> f32 {
        let u = &self.units[i];
        let e = &self.inner.ex[i];
        let base = match u.kind {
            Kind::Hero(h) => {
                hero_base(h).speed
                    + self.hero_stats(i).speed.min(110.)
                    + self.talent_speed(i)
                    + if self.inner.shrine.favor[u.team] > 0. {
                        FAVOR_SPEED
                    } else {
                        0.
                    }
            }
            Kind::Melee | Kind::Ranged => match e.summon_kind {
                Some(SummonKind::SpiritBear) => BEAR_SPEED[e.stone_rank.clamp(1, 4) - 1],
                Some(SummonKind::Familiar) => FAMILIAR_SPEED,
                _ => 300.,
            },
            Kind::Neutral(n) => NEUTRALS[n % NEUTRALS.len()].speed,
            Kind::Boss => 290.,
            Kind::Courier => COURIER_SPEED,
            _ => 0.,
        };
        let mut s = base;
        if e.haste > 0. {
            s *= 1. + e.haste_ms;
        }
        if e.slow > 0. && e.rage <= 0. {
            s *= 1. - e.slow_pct.clamp(0., 0.9);
        }
        if e.rage > 0. {
            s *= 1.15;
        }
        s
    }

    /// Basic-attack animation phase: -1 when unit `i` is not attacking, otherwise
    /// 0..1 across windup + backswing (0 = windup starts). Damage lands or the
    /// projectile launches at `attack_release(i)`.
    pub fn attack_phase(&self, i: usize) -> f32 {
        match self.inner.ex.get(i).and_then(|e| e.swing) {
            None => -1.,
            Some(s) => {
                let (p, b) = self.swing_times(i);
                (s.t / (p + b)).clamp(0., 0.999)
            }
        }
    }

    /// Fraction of `attack_phase` at which unit `i`'s attack releases.
    pub fn attack_release(&self, i: usize) -> f32 {
        let (p, b) = self.swing_times(i);
        p / (p + b)
    }

    /// Current (attack point, backswing) in seconds, shortened by attack speed.
    fn swing_times(&self, i: usize) -> (f32, f32) {
        let (p, b, _) = self.unit_attack_profile(i);
        let f = self.haste_factor(i);
        (p * f, b * f)
    }

    /// Attack-time multiplier from attack speed: temporary haste plus, for
    /// heroes, items.
    /// Attack time multiplier of unit `i`: items' attack speed and haste buffs
    /// shorten the swing.
    pub fn haste_factor(&self, i: usize) -> f32 {
        let e = &self.inner.ex[i];
        let items = if i < 10 {
            self.hero_stats(i).attack_speed
        } else {
            0.
        };
        let haste = if e.haste > 0. { e.haste_as.max(0.) } else { 0. };
        let frenzy = if e.ravage > 0. { FRENZY.1 } else { 0. };
        let chill = if e.chill > 0. { e.chill_as } else { 0. };
        1. / (1. + items + haste + frenzy + e.aura.ally_attack_speed - chill).max(0.2)
    }

    /// Basic attack damage of unit `i`, including temporary bonuses and the
    /// notches of a whetted edge.
    pub fn attack_damage(&self, i: usize) -> f32 {
        let e = &self.inner.ex[i];
        (self.units[i].damage
            + if e.rage > 0. { e.rage_dmg } else { 0. }
            + if e.blood { BLOOD_MOON.0 } else { 0. }
            + self.edge_damage(i))
            * (1. + e.aura.ally_damage_pct)
    }

    /// Whetted Edge: the attack damage hero `i`'s notches add (0 without the passive).
    pub fn edge_damage(&self, i: usize) -> f32 {
        let Some(h) = self.inner.ex.get(i).and(self.hero_kind(i)) else {
            return 0.;
        };
        let e = &self.inner.ex[i];
        let rank = e.ranks[2];
        if h != WHETTED_EDGE_HERO || rank == 0 {
            return 0.;
        }
        e.edge * EDGE_PER_NOTCH[(rank - 1).min(3)]
    }

    /// Whetted Edge: hero `i` whets its glaive by `n` notches (if it has learned it).
    fn whet(&mut self, i: usize, n: f32) {
        if i < 10 && self.hero_kind(i) == Some(WHETTED_EDGE_HERO) && self.inner.ex[i].ranks[2] > 0 {
            let e = &mut self.inner.ex[i];
            e.edge = (e.edge + n).min(EDGE_MAX);
        }
    }

    /// Unit `j` is hidden from `team`: an enemy that is invisible, or a hero,
    /// creep or summon outside `team`'s sight (fog of war; towers and cores are
    /// landmarks and always seen). Hidden units cannot be acquired, targeted or
    /// shown, and bots don't know about them.
    ///
    /// The jungle (team `NEUTRAL`) has no fog: creatures lose only invisible units.
    pub fn hidden(&self, j: usize, team: usize) -> bool {
        let u = &self.units[j];
        let e = &self.inner.ex[j];
        if u.kind == Kind::Ward {
            return u.team != team && !self.ward_spotted(j, team);
        }
        u.team != team
            && ((e.invis > 0. && e.dusted <= 0.)
                || (team < 2
                    && !is_struct(u.kind)
                    && e.revealed[team.min(1)] <= self.time
                    && !self.inner.sight.sees(team, u.pos)))
    }

    fn legal_enemy_hero(&self, source: usize, j: usize, range: f32) -> bool {
        j < 10
            && self.alive(j)
            && self.units[j].team != self.units[source].team
            && !self.hidden(j, self.units[source].team)
            && self.inner.ex[j].aloft <= 0.
            && self.units[source].pos.distance(self.units[j].pos) <= range
    }

    /// Enemy ward `j` is seen by `team`: in its sight, with one of its heroes
    /// within `WARD_SPOT` or one of its towers or its core within `TRUE_SIGHT`.
    fn ward_spotted(&self, j: usize, team: usize) -> bool {
        let p = self.units[j].pos;
        let near = |k: usize, r: f32| {
            let u = &self.units[k];
            u.team == team && u.hp > 0. && u.pos.distance(p) <= r
        };
        team < 2
            && self.inner.sight.sees(team, p)
            && ((0..10).any(|k| near(k, WARD_SPOT))
                || (STRUCT0..FIRST_MINION).any(|k| near(k, TRUE_SIGHT)))
    }

    /// The height tier unit `i` stands on (`layout::tiers`).
    pub fn tier(&self, i: usize) -> u8 {
        crate::layout::tier_at(self.units[i].pos)
    }

    /// Unit `i`, on higher ground than `at`, attacked or cast down at it: the team
    /// below sees it for a moment (`HIGH_GROUND_REVEAL`). The jungle has no fog, so
    /// nothing is revealed to it.
    fn reveal_downhill(&mut self, i: usize, at: Vec2, to_team: usize) {
        if to_team < 2 && self.tier(i) > crate::layout::tier_at(at) && self.units[i].team != to_team
        {
            let until = self.time + HIGH_GROUND_REVEAL;
            let r = &mut self.inner.ex[i].revealed[to_team.min(1)];
            *r = r.max(until);
        }
    }

    /// What `team` may know of hero `i`'s Landslide and Deathmark state: None while
    /// `i` is hidden from `team`. The pin count is live (it grows between the heavy
    /// ground's pulses while `i` stands inside, and reads 0 outside it); the binder
    /// is named only while `team` sees her.
    pub fn counterplay(&self, i: usize, team: usize) -> Option<Counterplay> {
        if i >= 10 || !self.alive(i) || self.hidden(i, team) {
            return None;
        }
        let e = &self.inner.ex[i];
        let u = &self.units[i];
        let heavy = self.inner.zones.iter().find(|z| {
            z.pin_stun > 0.
                && z.team != u.team
                && seg_dist(u.pos, z.pos, z.to) <= z.r + radius(u.kind)
        });
        let pin = match heavy {
            Some(z) if e.weight < PIN_TIME - 1e-3 => {
                // the count the next pulse would keep, rising smoothly in between
                let since = (self.time - e.weight_t).clamp(0., z.period);
                let held = if self.time - e.weight_t > z.period + 0.05 {
                    0.
                } else {
                    e.weight
                };
                (held + since).min(PIN_TIME)
            }
            _ => 0.,
        };
        let mut c = Counterplay {
            pin,
            ..Default::default()
        };
        if e.mark > 0. {
            c.bind = e.mark;
            c.steps = e.mark_steps;
            let s = e.mark_src;
            if s < 10 && self.alive(s) && !self.hidden(s, team) {
                c.binder = Some(s);
                c.reach = self.units[s].pos.distance(u.pos);
            }
        }
        Some(c)
    }

    /// Recompute both teams' sight from where their units stand now (the tick
    /// does it every `SIGHT_PERIOD`; player orders do it first, so a click sees
    /// what the screen shows).
    pub fn update_sight(&mut self) {
        let Game { units, inner, .. } = self;
        let sight = &mut inner.sight;
        sight.clear(0);
        sight.clear(1);
        for (u, e) in units.iter().zip(&inner.ex).filter(|(u, _)| u.hp > 0.) {
            // the jungle's creatures lend nobody their eyes
            if u.team < 2 {
                let eyes = match u.kind {
                    Kind::Hero(_) => Eyes::Hero,
                    Kind::Melee | Kind::Ranged | Kind::Neutral(_) | Kind::Boss | Kind::Courier => {
                        Eyes::Creep
                    }
                    Kind::Tower => Eyes::Tower,
                    Kind::Core => Eyes::Core,
                    Kind::Ward => Eyes::Ward,
                };
                sight.light(u.team, u.pos, eyes);
            }
            // revealed for attacking down from high ground: the team below sees it
            for t in 0..2 {
                if t != u.team && e.revealed[t] > self.time {
                    sight.light(t, u.pos, Eyes::Reveal);
                }
            }
        }
        self.learn_jungle();
        self.scout_items();
    }

    fn scout_items(&mut self) {
        for i in 0..10 {
            if self.alive(i) && !self.hidden(i, 1 - self.units[i].team) {
                self.inner.scouted_slots[i] = self.item_slots(i);
            }
        }
    }

    /// Hero `i`'s scoreboard row as `team` knows it: an enemy's items as last
    /// seen, its gold and damage only once the match is over.
    pub fn score_intel(&self, i: usize, team: usize) -> ScoreIntel {
        let u = &self.units[i];
        let full = u.team == team || self.winner.is_some();
        let seen = self.alive(i) && !self.hidden(i, team);
        ScoreIntel {
            slots: if full || seen {
                self.item_slots(i)
            } else {
                self.inner.scouted_slots[i]
            },
            gold: full.then_some(u.gold),
            dealt: full.then_some(self.inner.dealt[i]),
        }
    }

    /// Owner of a summoned unit (None for heroes, creeps and structures).
    pub fn summon_owner(&self, i: usize) -> Option<usize> {
        self.inner.ex.get(i).and_then(|e| e.owner)
    }

    fn period(&self, i: usize) -> f32 {
        let base = if self.inner.ex[i].summon_kind == Some(SummonKind::Familiar) {
            FAMILIAR_PERIOD
        } else {
            base_period(self.units[i].kind)
        };
        base * self.haste_factor(i)
    }

    /// What an inventory adds up to: the items' stats summed (only the fastest
    /// boots count, evasion stacks multiplicatively), with the attributes turned
    /// into health, mana, regeneration, armour, attack speed and ability power
    /// (`ATTRIBUTE_*`). The attribute fields keep the raw totals.
    pub fn item_stats(items: &[usize; ITEM_KINDS]) -> ItemStats {
        let mut t = ItemStats::default();
        let mut boots: f32 = 0.;
        let mut dodge = 1.;
        for (k, &n) in items.iter().enumerate() {
            if n == 0 {
                continue;
            }
            let s = &ITEMS[k].stats;
            let n = n as f32;
            t.damage += n * s.damage;
            t.health += n * s.health;
            t.mana += n * s.mana;
            t.cooldown += n * s.cooldown;
            if ITEMS[k].boots {
                boots = boots.max(s.speed);
            } else {
                t.speed += n * s.speed;
            }
            t.lifesteal += n * s.lifesteal;
            t.power += n * s.power;
            t.strength += n * s.strength;
            t.agility += n * s.agility;
            t.intelligence += n * s.intelligence;
            t.armor += n * s.armor;
            t.attack_speed += n * s.attack_speed;
            t.hp_regen += n * s.hp_regen;
            t.mana_regen += n * s.mana_regen;
            dodge *= crate::dmath::powf(1. - s.evasion, n);
        }
        t.speed += boots;
        t.evasion = 1. - dodge;
        t.health += t.strength * ATTRIBUTE_STR.0;
        t.hp_regen += t.strength * ATTRIBUTE_STR.1;
        t.attack_speed += t.agility * ATTRIBUTE_AGI.0;
        t.armor += t.agility * ATTRIBUTE_AGI.1;
        t.mana += t.intelligence * ATTRIBUTE_INT.0;
        t.mana_regen += t.intelligence * ATTRIBUTE_INT.1;
        t.power += t.intelligence * ATTRIBUTE_INT.2;
        t
    }

    /// Items in the six active slots whose backpack activation delay has elapsed.
    /// Backpack and stash items never appear here.
    pub fn effective_items(&self, i: usize) -> [usize; ITEM_KINDS] {
        let mut out = [0; ITEM_KINDS];
        if i >= 10 {
            return out;
        }
        let p = &self.inner.purse[i];
        let slots = self.item_slots(i);
        for s in 0..MAX_ITEMS {
            let Some(k) = slots[s].filter(|_| p.backpack_cd[s] <= 0.) else {
                continue;
            };
            out[k] = if stacks(k) {
                self.units[i].items[k]
            } else {
                out[k] + 1
            };
        }
        out
    }

    fn merge_aura(into: &mut Aura, from: Aura, allied: bool) {
        if allied {
            into.ally_lifesteal = into.ally_lifesteal.max(from.ally_lifesteal);
            into.ally_damage_pct = into.ally_damage_pct.max(from.ally_damage_pct);
            into.ally_mana_regen = into.ally_mana_regen.max(from.ally_mana_regen);
            into.ally_hp_regen = into.ally_hp_regen.max(from.ally_hp_regen);
            into.ally_armor = into.ally_armor.max(from.ally_armor);
            into.ally_attack_speed = into.ally_attack_speed.max(from.ally_attack_speed);
            into.ally_spell_resist = into.ally_spell_resist.max(from.ally_spell_resist);
        } else {
            into.enemy_armor = into.enemy_armor.max(from.enemy_armor);
        }
    }

    /// Recompute non-stacking item auras from living heroes' enabled active slots.
    pub(crate) fn update_auras(&mut self) {
        for e in &mut self.inner.ex {
            e.aura = Aura::NONE;
        }
        for carrier in 0..10.min(self.units.len()) {
            if !self.alive(carrier) {
                continue;
            }
            let items = self.effective_items(carrier);
            let pos = self.units[carrier].pos;
            let team = self.units[carrier].team;
            for k in [OATHBLOOD_OFFERING, SOVEREIGN_CUIRASS, EMBERVEIL_CLOAK] {
                if items[k] == 0 {
                    continue;
                }
                let aura = ITEMS[k].passive.aura;
                for j in 0..self.units.len() {
                    if self.alive(j) && self.units[j].pos.distance(pos) <= AURA_RADIUS {
                        let allied = self.units[j].team == team;
                        Self::merge_aura(&mut self.inner.ex[j].aura, aura, allied);
                    }
                }
            }
        }
    }

    pub fn aura_carrier(&self, i: usize, k: usize) -> bool {
        i < 10 && self.alive(i) && self.effective_items(i)[k] > 0
    }

    /// Armour from enabled items, temporary effects and nearby item auras.
    pub fn armor(&self, i: usize) -> f32 {
        let e = &self.inner.ex[i];
        let items = if i < 10 {
            self.hero_stats(i).armor + if e.banner { BANNER_AURA.1 } else { 0. }
        } else {
            0.
        };
        items + if e.armor_t > 0. { e.armor } else { 0. } + e.aura.ally_armor - e.aura.enemy_armor
    }

    /// Ability power from items (and their intelligence).
    pub fn ap(&self, i: usize) -> f32 {
        self.hero_stats(i).power
    }

    fn cdr(&self, i: usize) -> f32 {
        1. - self.hero_stats(i).cooldown.min(0.4)
    }

    pub fn alive(&self, i: usize) -> bool {
        self.units[i].hp > 0.
    }

    fn valid(&self, t: (usize, usize)) -> bool {
        t.0 < self.units.len() && self.units[t.0].id == t.1 && self.units[t.0].hp > 0.
    }

    fn tag(&self, i: usize) -> (usize, usize) {
        (i, self.units[i].id)
    }

    /// Later tiers sit behind the previous tower; the core sits behind every T3.
    pub fn invulnerable(&self, i: usize) -> bool {
        let u = &self.units[i];
        let fortified = u.team < 2
            && self.inner.fortify_left[u.team] > 0.
            && (is_struct(u.kind) || (is_minion(u.kind) && self.inner.ex[i].owner.is_none()));
        if fortified || self.inner.ex[i].stone_form > 0. {
            return true;
        }
        match u.kind {
            Kind::Tower => {
                let tier = self.inner.ex[i].wp;
                tier > 0 && self.alive(tower_index(u.team, self.inner.ex[i].lane, tier - 1))
            }
            Kind::Core => (0..3).all(|l| self.alive(tower_index(u.team, l, 2))),
            _ => false,
        }
    }

    pub fn fortify_by(&mut self, team: usize) -> bool {
        if team >= 2
            || self.winner.is_some()
            || self.inner.fortify_cd[team] > 0.
            || self.inner.fortify_left[team] > 0.
        {
            return false;
        }
        self.inner.fortify_left[team] = FORTIFY_DURATION;
        self.inner.fortify_cd[team] = FORTIFY_COOLDOWN;
        let at = self.units[core_index(team)].pos;
        self.cue(at, Cue::Fortify { team });
        true
    }

    pub fn fortify(&mut self) -> bool {
        self.fortify_by(self.units[0].team)
    }

    /// An enemy unit `by_team` may hit with attacks and spells. Wards are left
    /// out: only heroes break them, by attacking them (`dewards`).
    fn targetable(&self, j: usize, by_team: usize) -> bool {
        let u = &self.units[j];
        u.hp > 0.
            && u.team != by_team
            && u.kind != Kind::Ward
            && !self.invulnerable(j)
            && self.inner.ex[j].aloft <= 0.
    }

    /// Hero `i` may attack enemy ward `j` (callers check that its team sees it).
    pub fn dewards(&self, i: usize, j: usize) -> bool {
        let (a, b) = (&self.units[i], &self.units[j]);
        i < 10 && b.kind == Kind::Ward && b.team != a.team && b.hp > 0.
    }

    /// Hero `i` may deny allied creep or tower `j`: it is below `DENY_FRACTION` health.
    pub fn deniable(&self, i: usize, j: usize) -> bool {
        let (a, b) = (&self.units[i], &self.units[j]);
        i != j
            && is_hero(a.kind)
            && b.team == a.team
            && b.hp > 0.
            && (is_minion(b.kind) || b.kind == Kind::Tower)
            && self.inner.ex[j].owner.is_none()
            && b.hp < DENY_FRACTION * b.max_hp
            && !self.invulnerable(j)
    }

    /// Unit `i` may basic-attack `j` (an enemy, or an ally it can deny).
    fn can_attack(&self, i: usize, j: usize) -> bool {
        self.targetable(j, self.units[i].team) || self.deniable(i, j) || self.dewards(i, j)
    }

    fn edge(&self, i: usize, j: usize) -> f32 {
        self.units[i].pos.distance(self.units[j].pos) - radius(self.units[j].kind)
    }

    /// Centre distance at which `i` can attack `j`.
    fn attack_reach(&self, i: usize, j: usize) -> f32 {
        self.units[i].range + radius(self.units[j].kind) + radius(self.units[i].kind) * 0.5
    }

    /// Neutral unit `j` minds its own business: idle at its camp (or pit), or
    /// walking home. Nobody acquires it on their own then; it must be struck first.
    /// Structures of `team` leave the jungle's creatures alone unless one strikes
    /// a hero of theirs (so a camp pulled onto a wave near a tower fights the
    /// creeps, not the tower). True for every other unit.
    fn tower_minds(&self, team: usize, j: usize) -> bool {
        !is_neutral(self.units[j].kind)
            || self.inner.ex[j]
                .target
                .is_some_and(|t| t.0 < 10 && self.units[t.0].team == team)
    }

    pub fn neutral_passive(&self, j: usize) -> bool {
        let e = &self.inner.ex[j];
        is_neutral(self.units[j].kind) && (e.reset || e.target.is_none())
    }

    fn nearest(&self, i: usize, r: f32, f: impl Fn(&Unit) -> bool) -> Option<usize> {
        let team = self.units[i].team;
        let mut best = None;
        let mut bd = r;
        // lane creeps and structures leave the boss alone even while it fights
        let me = self.units[i].kind;
        let no_boss = is_struct(me) || (is_minion(me) && self.inner.ex[i].owner.is_none());
        for j in 0..self.units.len() {
            if !self.targetable(j, team) || self.hidden(j, team) || !f(&self.units[j]) {
                continue;
            }
            if self.neutral_passive(j)
                || (no_boss && self.units[j].kind == Kind::Boss)
                || (is_struct(me) && !self.tower_minds(team, j))
            {
                continue;
            }
            let d = self.edge(i, j);
            if d <= bd {
                bd = d;
                best = Some(j);
            }
        }
        best
    }

    fn fx(&mut self, from: Vec2, to: Vec2, radius: f32, team: usize, duration: f32, kind: usize) {
        let s = &self.inner.sight;
        let from_seen = [0, 1].map(|t| t == team || s.sees(t, from));
        let seen = [0, 1].map(|t| from_seen[t] || s.sees(t, to));
        self.effects.push(Fx {
            from,
            to,
            radius,
            team,
            life: duration,
            duration,
            kind,
            seen,
            from_seen,
        });
    }

    fn targeted_fx(&mut self, unit: usize, from: Vec2, to: Vec2, duration: f32, kind: usize) {
        let team = self.units[unit].team;
        let from_seen = [0, 1].map(|t| t == team || (self.sees(t, from) && !self.hidden(unit, t)));
        let seen = [0, 1].map(|t| from_seen[t] || self.sees(t, to));
        self.effects.push(Fx {
            from,
            to,
            radius: 0.,
            team,
            life: duration,
            duration,
            kind,
            seen,
            from_seen,
        });
    }

    fn self_fx(
        &mut self,
        unit: usize,
        from: Vec2,
        to: Vec2,
        radius: f32,
        duration: f32,
        kind: usize,
    ) {
        let team = self.units[unit].team;
        let seen = [0, 1].map(|t| {
            t == team || ((self.sees(t, from) || self.sees(t, to)) && !self.hidden(unit, t))
        });
        self.effects.push(Fx {
            from,
            to,
            radius,
            team,
            life: duration,
            duration,
            kind,
            seen,
            from_seen: seen,
        });
    }

    /// Record a presentation cue at `pos`, noting which teams saw it happen.
    pub fn cue(&mut self, pos: Vec2, cue: Cue) {
        let seen = [0, 1].map(|t| self.cue_seen(t, pos, &cue));
        let c = &mut self.inner;
        if c.cues.len() >= 256 {
            c.cues.pop_front();
        }
        c.cues.push_back(CueAt {
            time: self.time,
            pos,
            cue,
            seen,
        });
        c.cue_seq += 1;
    }

    // ------------------------------------------------------------ fog for clients

    /// `team` sees the point `p` now.
    pub fn sees(&self, team: usize, p: Vec2) -> bool {
        team >= 2 || self.inner.sight.sees(team, p)
    }

    /// Whether `team` perceives cue `c` happening at `pos` now. Its own units'
    /// events always; public news (kill streaks, first blood, tower falls, victory)
    /// always; an alarm only for the tower's owner; anything else only where the
    /// team sees, and a hero's level-up, bounty or skill only while that hero is
    /// not hidden from the team (invisible or in the fog).
    pub fn cue_seen(&self, team: usize, pos: Vec2, c: &Cue) -> bool {
        let sees = self.sees(team, pos);
        let own = |i: usize| self.units.get(i).is_some_and(|u| u.team == team);
        match *c {
            Cue::AttackStart { src }
            | Cue::AttackRelease { src, .. }
            | Cue::AttackHit { src, .. }
            | Cue::CastStart { src, .. }
            | Cue::Cast { src, .. }
            | Cue::SpellImpact { src, .. }
            | Cue::Deny { src, .. } => own(src) || sees,
            Cue::Death { unit, .. } => {
                own(unit) || sees || self.units.get(unit).is_some_and(|u| is_struct(u.kind))
            }
            Cue::LevelUp { unit } | Cue::Learn { unit, .. } | Cue::Bounty { src: unit, .. } => {
                own(unit) || (sees && unit < self.units.len() && !self.hidden(unit, team))
            }
            Cue::Respawn { unit } => own(unit) || sees,
            Cue::ItemUse { src, .. }
            | Cue::BloodMoon { src, .. }
            | Cue::Plant { src }
            | Cue::Crit { src, .. }
            | Cue::Bash { src, .. } => {
                own(src) || (sees && src < self.units.len() && !self.hidden(src, team))
            }
            Cue::Miss { tgt, .. } => {
                own(tgt) || (sees && tgt < self.units.len() && !self.hidden(tgt, team))
            }
            // a delivery is the team's own business, and so is a ping
            Cue::Delivered { unit } => own(unit),
            Cue::TargetLost { src } | Cue::Ping { src, .. } | Cue::ChatWheel { src, .. } => {
                own(src)
            }
            // a teleport's marker shows to whoever sees where it lands
            Cue::TeleportStart { src } | Cue::TeleportCancel { src } => own(src) || sees,
            Cue::Teleport { src } => {
                own(src) || (sees && src < self.units.len() && !self.hidden(src, team))
            }
            Cue::TowerUnderAttack { team: t } | Cue::Fortify { team: t } => t == team || sees,
            Cue::ShrineRise { .. } | Cue::ShrineClaim { .. } => true,
            Cue::NeutralSkill { .. } => sees,
            Cue::BossSlain { .. }
            | Cue::Pickup {
                item: TIDE_EMBER, ..
            } => true,
            Cue::Pickup { unit, .. }
            | Cue::EmberSave { unit, .. }
            | Cue::EmberRevive { unit }
            | Cue::EmberFade { unit }
            | Cue::PearlUse { unit }
            | Cue::PearlBreak { unit } => {
                own(unit) || (sees && unit < self.units.len() && !self.hidden(unit, team))
            }
            Cue::FirstBlood { .. }
            | Cue::MultiKill { .. }
            | Cue::Streak { .. }
            | Cue::StreakBroken { .. }
            | Cue::TowerFall { .. }
            | Cue::Victory { .. } => true,
        }
    }

    /// A ranged attack in flight is drawn for `team`: its own, or where it sees.
    pub fn shows_projectile(&self, team: usize, p: &Projectile) -> bool {
        p.team == team || self.sees(team, p.pos)
    }

    /// An ability missile in flight is drawn for `team`: its own, or where it sees.
    pub fn shows_missile(&self, team: usize, m: &Missile) -> bool {
        m.team == team || self.sees(team, m.pos)
    }

    /// A lasting area is drawn for `team`: its own; an enemy's where either end
    /// is in sight, unless it follows a unit hidden from the team (an aura must
    /// not give away an invisible hero).
    pub fn shows_zone(&self, team: usize, z: &Zone) -> bool {
        if z.team == team {
            return true;
        }
        if z.follow
            .is_some_and(|f| f < self.units.len() && self.hidden(f, team))
        {
            return false;
        }
        self.sees(team, z.pos) || self.sees(team, z.to)
    }

    /// A damage-over-time on unit `d.tgt` is drawn for `team` while it can see that unit.
    pub fn shows_dot(&self, team: usize, d: &Dot) -> bool {
        self.units
            .get(d.tgt)
            .is_some_and(|u| u.id == d.tgt_id && (u.team == team || !self.hidden(d.tgt, team)))
    }

    /// Cues pushed after sequence number `seen` (pass the previous `cue_seq`).
    pub fn cues_since(&self, seen: u64) -> impl Iterator<Item = &CueAt> {
        let c = &self.inner;
        let fresh = (c.cue_seq.saturating_sub(seen) as usize).min(c.cues.len());
        c.cues.iter().skip(c.cues.len() - fresh)
    }

    fn log(&mut self, s: String) {
        self.inner.events.push((self.time, s));
        if self.inner.events.len() > 40 {
            self.inner.events.remove(0);
        }
    }

    // ---------------------------------------------------------------- public API

    /// Ground markers and their hit targets use the same sight and expiry rules.
    pub fn visible_drops(&self, team: usize) -> impl Iterator<Item = &Drop> {
        self.inner
            .drops
            .iter()
            .filter(move |d| d.fade > self.time && self.sees(team, d.pos))
    }

    pub fn drop_at(&self, team: usize, p: Vec2) -> Option<&Drop> {
        self.visible_drops(team)
            .filter(|d| d.pos.distance(p) <= 70.)
            .min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p)))
    }

    /// Player ground order: never re-pick a unit or a pickup at the destination.
    pub fn order_ground(&mut self, p: Vec2, attack_move: bool) {
        self.order_ground_by(0, p, attack_move)
    }

    /// `order_ground` for human hero `i`.
    pub fn order_ground_by(&mut self, i: usize, p: Vec2, attack_move: bool) {
        if i >= 10 {
            return;
        }
        if !self.alive(i) || self.taunted(i) {
            return;
        }
        self.update_sight();
        self.cancel_cast(i);
        self.break_channel(i);
        let ground = self.player_ground(self.units[i].pos, p);
        self.inner.ex[i].order = if attack_move {
            Order::AttackMove(ground)
        } else {
            Order::Move(ground)
        };
        self.inner.ex[i].target = None;
        self.inner.ex[i].plan = Plan::default();
        self.inner.ex[i].chase_last = None;
    }

    /// Player right-click: attack a clicked enemy (or a deniable ally), else move
    /// (or attack-move).
    pub fn order(&mut self, p: Vec2, attack_move: bool) {
        self.order_by(0, p, attack_move)
    }

    /// `order` for human hero `i`.
    pub fn order_by(&mut self, i: usize, p: Vec2, attack_move: bool) {
        if i >= 10 {
            return;
        }
        if !self.alive(i) || self.taunted(i) {
            return;
        }
        self.update_sight();
        self.cancel_cast(i);
        self.break_channel(i);
        let hit = (0..self.units.len())
            .filter(|&j| {
                self.can_attack(i, j) && !self.hidden(j, self.units[i].team) && {
                    let u = &self.units[j];
                    let height = match u.kind {
                        Kind::Hero(_) => 62.,
                        Kind::Core | Kind::Tower => 95.,
                        Kind::Boss => 130.,
                        Kind::Neutral(n) if NEUTRALS[n % NEUTRALS.len()].body > 25. => 60.,
                        _ => 30.,
                    };
                    let d = p - u.pos;
                    vec2(d.x, d.y - d.y.clamp(-height, 0.)).length() <= radius(u.kind) + 5.
                }
            })
            .min_by(|&a, &b| {
                self.units[a]
                    .pos
                    .distance(p)
                    .total_cmp(&self.units[b].pos.distance(p))
            });
        // a ground order into the trees (or onto a cliff) walks to the open ground
        // on this side of them
        let ground = self.player_ground(self.units[i].pos, p);
        // a click on an item lying on the ground (that we see) picks it up
        let drop = self.drop_at(self.units[i].team, p).map(|d| d.id);
        let o = match (hit, drop) {
            (Some(j), _) => Order::Attack(j, self.units[j].id),
            (None, Some(d)) if !attack_move => Order::Pick(d),
            (None, _) if attack_move => Order::AttackMove(ground),
            (None, _) => Order::Move(ground),
        };
        self.inner.ex[i].order = o;
        self.inner.ex[i].target = None;
        self.inner.ex[i].plan = Plan::default();
        self.inner.ex[i].chase_last = None;
    }

    /// Where a ground order at `p` for a unit standing at `from` ends: `p` on open
    /// ground, else the open ground on the unit's side of the trees or cliff `p` is in
    /// (`nav::Grid::reachable_goal`), out of any standing tower or core.
    fn ground(&self, from: Vec2, p: Vec2) -> Vec2 {
        self.clear_of_structures(nav::grid().reachable_goal(from, p))
    }

    fn player_ground(&self, from: Vec2, p: Vec2) -> Vec2 {
        self.clear_of_structures(nav::grid().reachable_goal(from, p))
    }

    /// Where a unit set down at `p` (a teleport's landing) stands: the nearest open
    /// ground, out of any standing tower or core.
    pub(crate) fn landing(&self, p: Vec2) -> Vec2 {
        self.clear_of_structures(nav::grid().nearest_open(p))
    }

    /// Open ground `q` moved out of any standing tower or core's body.
    fn clear_of_structures(&self, mut q: Vec2) -> Vec2 {
        let grid = nav::grid();
        for s in STRUCT0..FIRST_MINION {
            let c = self.units[s].pos;
            let r = body(self.units[s].kind).0 + body(Kind::Hero(0)).0 + 4.;
            if self.alive(s) && q.distance(c) < r {
                let out = (q - c)
                    .try_normalize()
                    .unwrap_or((vec2(SIZE, SIZE) * 0.5 - c).normalize_or_zero());
                q = grid.nearest_open(c + out * r);
            }
        }
        q
    }

    /// Player S, stop: drop the order and cancel an attack windup. The hero then
    /// idles, which acquires and chases enemies that come near (`Order::Idle`).
    pub fn stop(&mut self) {
        self.halt(0, Order::Idle);
    }

    /// `stop` for human hero `i`.
    pub fn stop_by(&mut self, i: usize) {
        self.halt(i, Order::Idle);
    }

    /// `hold` for human hero `i`.
    pub fn hold_by(&mut self, i: usize) {
        self.halt(i, Order::HoldPosition);
    }

    /// Player D, hold position: like stop, but the hero stays put and attacks
    /// only what comes into attack range (`Order::HoldPosition`).
    pub fn hold(&mut self) {
        self.halt(0, Order::HoldPosition);
    }

    fn halt(&mut self, i: usize, o: Order) {
        if i >= 10 || self.taunted(i) {
            return;
        }
        self.interrupt(i);
        self.cancel_cast(i);
        self.break_channel(i);
        self.inner.ex[i].order = o;
        self.inner.ex[i].target = None;
        self.inner.ex[i].calm = false;
    }

    /// Player: cast ability `slot` aimed at `p` (a ground point; unit-target
    /// spells take the enemy nearest to it, and are refused without one). After
    /// Nether Swap the hero stops; Phantom Strike and Deathmark keep attacking
    /// their victim.
    ///
    /// The spell fires at the end of its cast point (`CAST_POINT`). A cast order
    /// is an explicit new order: when it is valid it replaces a cast point in
    /// progress and ends a channel; an invalid one (cooldown, mana, no target)
    /// changes nothing. A target or point beyond the spell's `cast_range` makes
    /// the hero walk into range first (`Order::Cast`); any new order cancels that.
    pub fn cast(&mut self, slot: usize, p: Vec2) -> bool {
        self.cast_order_by(0, slot, p)
    }

    /// `cast` for human hero `i` (bots use `cast_by`, which never walks).
    pub fn cast_order_by(&mut self, i: usize, slot: usize, p: Vec2) -> bool {
        if i >= 10 {
            return false;
        }
        self.update_sight();
        let Some(h) = self.cast_ready(i, slot) else {
            return false;
        };
        let target = if is_unit_target(h, slot) {
            // the unit nearest the aim, wherever it stands: out of range it is walked to
            let (_, heroes) = Self::target_rule(h, slot);
            let Some(t) = self.spell_target(i, p, f32::INFINITY, heroes) else {
                return false;
            };
            Some(t)
        } else if is_ally_target(h, slot) {
            let Some(t) = self.ally_target(i, p, f32::INFINITY, ally_self_ok(h, slot)) else {
                return false;
            };
            Some(t)
        } else {
            None
        };
        self.cancel_cast(i);
        self.break_channel(i);
        if !self.in_cast_range(i, slot, p, target) {
            self.interrupt(i);
            self.inner.ex[i].order = Order::Cast {
                slot,
                p,
                tgt: target.map(|t| self.tag(t)),
            };
            self.inner.ex[i].target = None;
            self.inner.ex[i].plan = Plan::default();
            self.inner.ex[i].chase_last = None;
            return true;
        }
        // a cast in range replaces a walk toward an earlier cast
        let walking = matches!(self.inner.ex[i].order, Order::Cast { .. });
        if walking || (is_mobility(h, slot) && !matches!((h, slot), (4, 0) | (4, 3))) {
            self.inner.ex[i].order = Order::Idle;
            self.inner.ex[i].target = None;
        }
        self.begin_cast(i, slot, p, target);
        true
    }

    /// Player (the Watchlight's slot key, then a click): plant a Watchlight at
    /// `p`, walking until it is within `WARD_RANGE` first. Like a move order it cancels a cast point and ends a
    /// channel. False without a Watchlight or while items are disabled.
    pub fn plant(&mut self, p: Vec2) -> bool {
        self.plant_by(0, p)
    }

    pub fn plant_by(&mut self, i: usize, p: Vec2) -> bool {
        if i >= 10
            || !self.alive(i)
            || self.winner.is_some()
            || self.effective_items(i)[WATCHLIGHT] == 0
            || self.items_disabled(i)
        {
            return false;
        }
        self.cancel_cast(i);
        self.break_channel(i);
        self.interrupt(i);
        let p = p.clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
        self.inner.ex[i].order = Order::Plant(p);
        self.inner.ex[i].target = None;
        true
    }

    /// Hero `i` plants a Watchlight toward `p` (at most `WARD_RANGE` away, on the
    /// nearest open ground).
    fn plant_now(&mut self, i: usize, p: Vec2) {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let to = (pos + (p - pos).clamp_length_max(WARD_RANGE))
            .clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
        let at = nav::grid().nearest_open(to);
        // one charge of the stack used up, booked like any consumable's
        self.units[i].items[WATCHLIGHT] -= 1;
        if i < 10 {
            self.inner.purse[i].ledger.used_worth += SHOP[WATCHLIGHT].2;
            self.sync_slots(i);
        }
        let w = self.push(team, Kind::Ward, at);
        let u = &mut self.units[w];
        u.hp = WARD_HITS;
        u.max_hp = WARD_HITS;
        u.facing = (at - pos).try_normalize().unwrap_or(vec2(1., 0.));
        self.inner.ex[w].expire = self.time + WARD_LIFE;
        self.inner.wards_planted[team] += 1;
        self.cue(at, Cue::Plant { src: i });
    }

    /// Watchlights in `team`'s shop now.
    pub fn ward_stock(&self, team: usize) -> usize {
        self.inner.ward_stock[team.min(1)]
    }

    /// Seconds until `team`'s shop gets its next Watchlight (0 while it is full).
    pub fn ward_restock_in(&self, team: usize) -> f32 {
        if self.ward_stock(team) >= WARD_STOCK.1 {
            0.
        } else {
            (self.inner.ward_restock[team.min(1)] - self.time).max(0.)
        }
    }

    /// Seconds left on ward `i` (0 for anything else).
    pub fn ward_life(&self, i: usize) -> f32 {
        if self
            .units
            .get(i)
            .is_some_and(|u| u.kind == Kind::Ward && u.hp > 0.)
        {
            (self.inner.ex[i].expire - self.time).max(0.)
        } else {
            0.
        }
    }

    /// The shops restock their Watchlights.
    fn tick_ward_stock(&mut self) {
        let (_, most, period) = WARD_STOCK;
        for t in 0..2 {
            if self.inner.ward_stock[t] >= most {
                self.inner.ward_restock[t] = self.time + period;
            } else if self.time >= self.inner.ward_restock[t] {
                self.inner.ward_stock[t] += 1;
                self.inner.ward_restock[t] = self.time + period;
            }
        }
    }

    /// Player H: walk back to the fountain. Like any move order it cancels a
    /// cast point and ends a channel.
    pub fn walk_home(&mut self) {
        self.walk_home_by(0)
    }

    /// `walk_home` for human hero `i`.
    pub fn walk_home_by(&mut self, i: usize) {
        if i >= 10 || !self.alive(i) || self.taunted(i) {
            return;
        }
        self.cancel_cast(i);
        self.break_channel(i);
        self.inner.ex[i].order = Order::Move(fountain(self.units[i].team));
        self.inner.ex[i].target = None;
    }

    /// Hero `i`'s spell in its cast point: (slot, seconds elapsed, cast point length).
    pub fn cast_phase(&self, i: usize) -> Option<(usize, f32, f32)> {
        self.inner
            .ex
            .get(i)
            .and_then(|e| e.casting)
            .map(|c| (c.slot, c.t, c.point))
    }

    pub fn ember_reviving(&self, i: usize) -> bool {
        self.inner.ex[i].ember_spot.is_some()
    }

    pub fn can_shop(&self, i: usize) -> bool {
        (!self.alive(i) && !self.ember_reviving(i))
            || self.units[i].pos.distance(fountain(self.units[i].team)) <= SHOP_RADIUS
    }

    /// Player: buy `ITEMS[k]` (a completed item buys its missing parts and
    /// recipes; see `buy_by`).
    pub fn buy(&mut self, k: usize) -> bool {
        self.buy_by(0, k)
    }

    /// Player: sell one `ITEMS[k]` from the inventory for `SELL_FRACTION` of its price.
    pub fn sell(&mut self, k: usize) -> bool {
        self.sell_by(0, k)
    }

    /// Player: sell one `ITEMS[k]` waiting in the stash (at the base shop).
    pub fn sell_stash(&mut self, k: usize) -> bool {
        self.sell_stash_by(0, k)
    }

    /// Player: pay the recipe of completed item `k`.
    pub fn buy_recipe(&mut self, k: usize) -> bool {
        self.buy_recipe_by(0, k)
    }

    /// Player: take back a paid recipe of item `k` for half its gold.
    pub fn sell_recipe(&mut self, k: usize) -> bool {
        self.sell_recipe_by(0, k)
    }

    /// Player: set (or clear) the quick-buy goal.
    pub fn set_goal(&mut self, k: Option<usize>) -> bool {
        let ok = self.set_goal_by(0, k);
        if ok && k.is_some() {
            self.auto_buy_player();
        }
        ok
    }

    /// Player N: buy the quick-buy goal's next missing part.
    pub fn quick_buy(&mut self) -> bool {
        self.quick_buy_by(0)
    }

    /// Player C: send the hero's courier out with the stash.
    pub fn courier_deliver(&mut self) -> bool {
        self.courier_deliver_by(0)
    }

    pub fn courier_delivery(&mut self) -> Delivery {
        self.courier_delivery_by(0)
    }

    /// Player Shift+C: call the courier home.
    pub fn courier_return(&mut self) -> bool {
        self.courier_return_by(0)
    }

    /// Player T (or the scroll's slot key) and a click: read a Lodestar Scroll
    /// toward `p` (see `teleport_by`).
    pub fn teleport(&mut self, p: Vec2) -> bool {
        self.update_sight();
        self.teleport_by(0, p)
    }

    /// Player 1 to 6: use the item in inventory slot `s` (0 to 5), aimed at `p`.
    pub fn use_slot(&mut self, s: usize, p: Vec2) -> bool {
        self.update_sight();
        self.use_slot_by(0, s, p)
    }

    /// Player: pay `buyback_cost` to come back at the fountain now.
    pub fn buyback(&mut self) -> bool {
        self.buyback_by(0)
    }

    /// Player: use active item `slot` (`ACTIVE_ITEMS` order: 0 Clearwater Charm,
    /// 1 Wayglass Shard, 2 Hearthward Lantern, ...), aimed at `p` (the Shard
    /// steps toward it). Items go off at once, with no cast point, and silences
    /// don't stop them.
    pub fn use_item(&mut self, slot: usize, p: Vec2) -> bool {
        self.update_sight();
        self.use_item_by(0, slot, p)
    }

    /// Seconds until hero `i` may use active item `slot` again.
    pub fn item_cooldown(&self, i: usize, slot: usize) -> f32 {
        self.inner
            .ex
            .get(i)
            .and_then(|e| e.item_cd.get(slot))
            .copied()
            .unwrap_or(0.)
    }

    /// The Gloamwell: rise on schedule, build up claims, grant the Favor.
    fn tick_shrine(&mut self, dt: f32) {
        let now = self.time;
        let sh = &mut self.inner.shrine;
        for f in &mut sh.favor {
            *f = (*f - dt).max(0.);
        }
        if !sh.active {
            if now >= sh.next {
                sh.active = true;
                sh.spot = sh.risen % 2;
                sh.risen += 1;
                sh.claim = [0.; 2];
                sh.fought = false;
                let (p, spot) = (sh.pos(), sh.spot);
                self.cue(p, Cue::ShrineRise { spot });
            }
            return;
        }
        let p = sh.pos();
        let mut inside = [0usize; 2];
        for j in 0..10 {
            if self.alive(j) && self.units[j].pos.distance(p) <= SHRINE_RADIUS {
                inside[self.units[j].team] += 1;
            }
        }
        let sh = &mut self.inner.shrine;
        let holder = match inside {
            [0, 0] => {
                for c in &mut sh.claim {
                    *c = (*c - 0.5 * dt).max(0.);
                }
                None
            }
            [_, 0] => Some(0),
            [0, _] => Some(1),
            _ => {
                sh.fought = true;
                None
            }
        };
        let Some(t) = holder else {
            return;
        };
        sh.claim[t] += dt;
        sh.claim[1 - t] = (sh.claim[1 - t] - dt).max(0.);
        if sh.claim[t] < SHRINE_CLAIM {
            return;
        }
        sh.active = false;
        sh.favor[t] = FAVOR_TIME;
        sh.claims[t] += 1;
        if sh.fought {
            sh.contested += 1;
        }
        sh.next = ((now / SHRINE_PERIOD).floor() + 1.) * SHRINE_PERIOD;
        self.fx(p, p, SHRINE_RADIUS, t, 0.8, 11);
        self.cue(p, Cue::ShrineClaim { team: t });
        let name = ["Dawn", "Dusk"][t];
        self.log(format!("{name} claims the Gloamwell"));
    }

    /// Gold hero `i` pays to buy back: grows with level and game time.
    pub fn buyback_cost(&self, i: usize) -> usize {
        let l = self.units[i].level;
        150 + 8 * l * l + (15. * self.time / 60.) as usize
    }

    /// Seconds until hero `i` may buy back again (0 = ready).
    pub fn buyback_cooldown(&self, i: usize) -> f32 {
        (self.inner.ex[i].buyback_at - self.time).max(0.)
    }

    /// Dead hero `i` can buy back now: gold, cooldown, and the match still on.
    pub fn can_buyback(&self, i: usize) -> bool {
        i < 10
            && !self.alive(i)
            && !self.ember_reviving(i)
            && self.units[i].respawn > 0.
            && self.winner.is_none()
            && self.buyback_cooldown(i) <= 0.
            && self.units[i].gold >= self.buyback_cost(i)
    }

    pub fn buyback_by(&mut self, i: usize) -> bool {
        if !self.can_buyback(i) {
            return false;
        }
        let cost = self.buyback_cost(i);
        self.units[i].gold -= cost;
        self.inner.purse[i].ledger.buyback += cost;
        self.inner.ex[i].buyback_at = self.time + BUYBACK_COOLDOWN;
        self.inner.buybacks[i] += 1;
        let name = HEROES[self.hero_kind(i).unwrap_or(0)];
        let side = ["Dawn", "Dusk"][self.units[i].team];
        self.log(format!("{name} ({side}) bought back"));
        self.revive(i);
        true
    }

    /// Hero `i` comes back at its fountain with full health and mana.
    /// A hero that burned the Tide Ember rises where it fell instead.
    fn revive(&mut self, i: usize) {
        let spot = self.inner.ex[i].ember_spot.take();
        self.recompute(i);
        let u = &mut self.units[i];
        u.respawn = 0.;
        u.pos = spot.unwrap_or(fountain(u.team));
        u.hp = u.max_hp;
        u.mana = u.max_mana;
        let (at, team) = (u.pos, u.team);
        if i == 0 {
            self.inner.hits.clear();
        } else if i < 10 {
            self.inner.seat_hits[i].clear();
        }
        let e = &mut self.inner.ex[i];
        e.order = Order::Idle;
        e.target = None;
        e.swing = None;
        e.plan = Plan::default();
        if spot.is_some() {
            self.fx(at, at, 110., team, 1.0, 11);
            self.cue(at, Cue::EmberRevive { unit: i });
        } else {
            self.cue(at, Cue::Respawn { unit: i });
        }
    }

    pub fn xp(&self, i: usize) -> f32 {
        self.inner.ex[i].xp
    }
    /// Experience to go from `level` to the next: a smooth piecewise curve,
    /// steeper after levels 15 and 25 (it is continuous at both joins).
    pub fn xp_needed(level: usize) -> f32 {
        let l = level as f32;
        if level < 15 {
            180. + 135. * l
        } else if level < 25 {
            2205. + 220. * (l - 15.)
        } else {
            4405. + 450. * (l - 25.)
        }
    }

    /// Levels of stat growth a hero at `level` has: one per level to
    /// `FULL_GROWTH_LEVEL`, then `LATE_GROWTH` per level.
    pub fn growth_levels(level: usize) -> f32 {
        let l = level.max(1);
        if l <= FULL_GROWTH_LEVEL {
            (l - 1) as f32
        } else {
            (FULL_GROWTH_LEVEL - 1) as f32 + LATE_GROWTH * (l - FULL_GROWTH_LEVEL) as f32
        }
    }

    // ---------------------------------------------------------------- skill points

    /// Player: spend a skill point on ability `slot` (0..4 = Q W E R).
    pub fn learn(&mut self, slot: usize) -> bool {
        self.learn_by(0, slot)
    }

    /// Learned rank of hero `i`'s ability `slot` (0 = not learned, cannot be cast).
    pub fn rank(&self, i: usize, slot: usize) -> usize {
        self.inner.ex[i].ranks[slot.min(3)]
    }

    /// Unspent skill points of hero `i`.
    pub fn skill_points(&self, i: usize) -> usize {
        self.inner.ex[i].points
    }

    /// Hero level needed to take ability `slot` from rank `rank` to `rank + 1`:
    /// Q W E ranks at levels 1/3/5/7, R at 6/12/18.
    pub fn rank_level(slot: usize, rank: usize) -> usize {
        if slot == 3 {
            R_LEVELS[rank.min(2)]
        } else {
            2 * rank + 1
        }
    }

    /// Hero `i` has a point and may put it into `slot` now.
    pub fn can_learn(&self, i: usize, slot: usize) -> bool {
        if slot > 3 || self.hero_kind(i).is_none() {
            return false;
        }
        let e = &self.inner.ex[i];
        let r = e.ranks[slot];
        e.points > 0 && r < MAX_RANK[slot] && self.units[i].level >= Self::rank_level(slot, r)
    }

    pub fn learn_by(&mut self, i: usize, slot: usize) -> bool {
        if !self.can_learn(i, slot) {
            return false;
        }
        let e = &mut self.inner.ex[i];
        e.ranks[slot] += 1;
        e.points -= 1;
        if e.ranks[slot] == 1 && self.units[i].kind == Kind::Hero(15) && slot == 2 {
            e.cloak_layers = CLOAK_LAYERS;
        }
        let at = self.units[i].pos;
        self.cue(at, Cue::Learn { unit: i, slot });
        true
    }

    // ---------------------------------------------------------------- abilities

    /// Visible enemy (not a structure) that a unit-target spell of hero `i` aimed
    /// at `p` lands on: the enemy nearest the aim point (heroes caught within 260,
    /// other units within 170), within `range` of the caster. Heroes win only a near
    /// tie (`HERO_AIM_BIAS`), so an aim at a creep's centre takes that creep and not a
    /// hero standing 200 units off.
    fn spell_target(&self, i: usize, p: Vec2, range: f32, heroes_only: bool) -> Option<usize> {
        const HERO_AIM_BIAS: f32 = 50.;
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let fits = |j: usize| {
            let u = &self.units[j];
            let hero = j < 10;
            (hero || !heroes_only)
                && self.targetable(j, team)
                && !self.hidden(j, team)
                && !is_struct(u.kind)
                && pos.distance(u.pos) <= range + radius(u.kind) + 30.
                && u.pos.distance(p) <= if hero { 260. } else { 170. }
        };
        let score =
            |j: usize| self.units[j].pos.distance(p) - if j < 10 { HERO_AIM_BIAS } else { 0. };
        (0..self.units.len())
            .filter(|&j| fits(j))
            .min_by(|&a, &b| score(a).total_cmp(&score(b)))
    }

    /// Cast range of unit-target spells: (range, heroes only).
    fn target_rule(h: usize, slot: usize) -> (f32, bool) {
        match (h, slot) {
            (0, 0) => (750., false),
            (1, 2) => (600., false),
            (2, 2) => (550., false),
            (4, 1) => (800., false),
            (4, 3) => (600., true),
            (6, 0) => (650., false),
            (7, 3) => (200., false),
            (8, 1) => (600., false),
            (10, 0) => (600., false),
            (10, 3) => (900., true),
            (11, 3) => (200., true),
            (15, 0) => (650., false),
            (15, 1) => (900., false),
            _ => (700., false),
        }
    }

    /// Read-only aim preview: the unit that hero `i`'s unit-target ability `slot` would
    /// hit if cast at `p`, walking into range first if it must (None when the ability
    /// targets a point or nothing fits).
    pub fn preview_target(&self, i: usize, slot: usize, p: Vec2) -> Option<usize> {
        let h = self.hero_kind(i)?;
        if slot <= 3 && is_ally_target(h, slot) {
            return self.ally_target(i, p, f32::INFINITY, ally_self_ok(h, slot));
        }
        if slot > 3 || !is_unit_target(h, slot) {
            return None;
        }
        let (_, heroes) = Self::target_rule(h, slot);
        self.spell_target(i, p, f32::INFINITY, heroes)
    }

    /// The allied hero that hero `i`'s ally-target ability aimed at `p` takes: the
    /// one nearest `p` (within 260 of it) and within `range` of `i`, the caster
    /// included when `self_ok`; failing that the caster itself when `self_ok`.
    /// Heroes in flight (`Ex::aloft`) can't be chosen.
    fn ally_target(&self, i: usize, p: Vec2, range: f32, self_ok: bool) -> Option<usize> {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        (0..10)
            .filter(|&j| {
                let u = &self.units[j];
                (j != i || self_ok)
                    && u.team == team
                    && u.hp > 0.
                    && self.inner.ex[j].aloft <= 0.
                    && pos.distance(u.pos) <= range + radius(u.kind) + 30.
                    && u.pos.distance(p) <= 260.
            })
            .min_by(|&a, &b| {
                self.units[a]
                    .pos
                    .distance(p)
                    .total_cmp(&self.units[b].pos.distance(p))
            })
            .or(self_ok.then_some(i))
    }

    /// Bot (and autopilot) cast: begin ability `slot`'s cast point aimed at `p`.
    /// Refused while a cast point or a channel is under way, so a bot never
    /// starts two spells at once or breaks its own channel.
    pub fn cast_by(&mut self, i: usize, slot: usize, p: Vec2) -> bool {
        let e = &self.inner.ex[i];
        if e.casting.is_some() || e.channel > 0. {
            return false;
        }
        let Some(target) = self.cast_check(i, slot, p) else {
            return false;
        };
        self.begin_cast(i, slot, p, target);
        true
    }

    /// Hero `i` may cast `slot` at `p` now (learned, ready, enough mana, not
    /// stunned, silenced, knocked back or rooted for movement spells). Returns the
    /// enemy a unit-target spell would lock onto (None for point spells).
    fn cast_check(&self, i: usize, slot: usize, p: Vec2) -> Option<Option<usize>> {
        let h = self.cast_ready(i, slot)?;
        if is_unit_target(h, slot) {
            let (range, heroes) = Self::target_rule(h, slot);
            return self.spell_target(i, p, range, heroes).map(Some);
        }
        if is_ally_target(h, slot) {
            let range = ally_range(h, slot);
            return self
                .ally_target(i, p, range, ally_self_ok(h, slot))
                .map(Some);
        }
        Some(None)
    }

    /// Hero `i`'s kind when ability `slot` could be cast now, wherever its target:
    /// learned, off cooldown, affordable, and the hero free to cast.
    fn cast_ready(&self, i: usize, slot: usize) -> Option<usize> {
        let h = self.hero_kind(i)?;
        if slot > 3 || !self.alive(i) || self.winner.is_some() {
            return None;
        }
        let e = &self.inner.ex[i];
        if e.stun > 0.
            || e.silence > 0.
            || e.knock_t > 0.
            || e.aloft > 0.
            || e.hex > 0.
            || e.fear > 0.
            || self.taunted(i)
            || is_passive(h, slot)
            || (e.root > 0. && is_mobility(h, slot))
        {
            return None;
        }
        let u = &self.units[i];
        if e.ranks[slot] == 0 || u.cd[slot] > 0. || u.mana < SPELLS[h][slot].2 {
            return None;
        }
        Some(h)
    }

    /// Whether hero `i` stands within `cast_range` of ability `slot`'s target (a
    /// unit, or else the point `p`). Abilities without a cast range always are.
    fn cast_allowance(&self, i: usize, slot: usize, target: Option<usize>) -> Option<f32> {
        let range = self.hero_kind(i).and_then(|h| cast_range(h, slot))?;
        Some(match target {
            Some(t) => range + radius(self.units[t].kind) + 30.,
            None => range - 8.,
        })
    }

    pub fn cast_walk(
        &self,
        i: usize,
        slot: usize,
        p: Vec2,
        target: Option<usize>,
    ) -> Option<CastWalk> {
        let allowance = self.cast_allowance(i, slot, target)?;
        let from = self.units[i].pos;
        let aim = target.map_or(p, |t| self.units[t].pos);
        if self.in_cast_range(i, slot, p, target) {
            return Some(CastWalk {
                stand: from,
                first: from,
            });
        }
        if target.is_none() && from.distance(self.ground(from, aim)) < 24. {
            return Some(CastWalk {
                stand: from,
                first: from,
            });
        }
        let goal = if target.is_some() {
            self.ground(from, aim)
        } else {
            aim
        };
        let grid = nav::grid();
        let stand = grid.nearest_open_within(goal, from, allowance);
        let corners = grid.path(from, stand);
        Some(CastWalk {
            stand,
            first: corners.first().copied().unwrap_or(stand),
        })
    }

    fn in_cast_range(&self, i: usize, slot: usize, p: Vec2, target: Option<usize>) -> bool {
        let Some(range) = self.hero_kind(i).and_then(|h| cast_range(h, slot)) else {
            return true;
        };
        let pos = self.units[i].pos;
        match target {
            // the same reach `spell_target` allows
            Some(t) => pos.distance(self.units[t].pos) <= range + radius(self.units[t].kind) + 30.,
            // a step inside, so a nudge during the cast point doesn't clamp the spell short
            None => pos.distance(p) <= range - 8.,
        }
    }

    /// Start the cast point: drop an attack windup and turn to the aim.
    fn begin_cast(&mut self, i: usize, slot: usize, p: Vec2, target: Option<usize>) {
        let h = self.hero_kind(i).unwrap_or(0);
        self.interrupt(i);
        let pos = self.units[i].pos;
        let aim = target.map_or(p, |t| self.units[t].pos);
        if let Some(f) = (aim - pos).try_normalize() {
            self.units[i].facing = f;
        }
        self.inner.ex[i].casting = Some(Casting {
            slot,
            p,
            tgt: target.map(|t| self.tag(t)),
            t: 0.,
            point: CAST_POINT[h % CAST_POINT.len()][slot].max(1. / 30.),
        });
        self.cue(pos, Cue::CastStart { src: i, slot });
    }

    /// Drop hero `i`'s cast point, if any; nothing is spent.
    fn cancel_cast(&mut self, i: usize) {
        self.inner.ex[i].casting = None;
    }

    /// Advance hero `i`'s cast point and fire the spell at its end.
    fn tick_cast(&mut self, i: usize, dt: f32) {
        let Some(mut c) = self.inner.ex[i].casting else {
            return;
        };
        let h = self.hero_kind(i).unwrap_or(0);
        let e = &self.inner.ex[i];
        let blocked = !self.alive(i)
            || e.stun > 0.
            || e.silence > 0.
            || e.hex > 0.
            || e.fear > 0.
            || self.taunted(i)
            || e.knock_t > 0.
            || (e.root > 0. && is_mobility(h, c.slot));
        // a unit-target spell needs its victim visible and roughly in reach
        let lost = c.tgt.is_some_and(|t| {
            if is_ally_target(h, c.slot) {
                return !self.valid(t)
                    || self.inner.ex[t.0].aloft > 0.
                    || self.units[i].pos.distance(self.units[t.0].pos)
                        > ally_range(h, c.slot) + 300.;
            }
            let (range, _) = Self::target_rule(h, c.slot);
            !self.valid(t)
                || self.hidden(t.0, self.units[i].team)
                || !self.targetable(t.0, self.units[i].team)
                || self.units[i].pos.distance(self.units[t.0].pos) > range + 300.
        });
        if blocked || lost {
            self.cancel_cast(i);
            return;
        }
        if let Some(t) = c.tgt {
            if let Some(f) = (self.units[t.0].pos - self.units[i].pos).try_normalize() {
                self.units[i].facing = f;
            }
        }
        c.t += dt;
        if c.t + 1e-4 < c.point {
            self.inner.ex[i].casting = Some(c);
            return;
        }
        self.inner.ex[i].casting = None;
        if self.fire(i, c.slot, c.p, c.tgt.map(|t| t.0)) && !self.is_human(i) {
            // a bot picks its next move on the following tick
            self.inner.ex[i].ai_t = 0.;
        }
    }

    /// The cast point is over: the spell takes effect and its mana and cooldown are spent.
    fn fire(&mut self, i: usize, slot: usize, p: Vec2, target: Option<usize>) -> bool {
        let Some(h) = self.hero_kind(i) else {
            return false;
        };
        let e = &self.inner.ex[i];
        let rank = e.ranks[slot];
        let (_, _, cost, cool) = SPELLS[h][slot];
        let u = &self.units[i];
        if rank == 0 || u.cd[slot] > 0. || u.mana < cost || self.winner.is_some() {
            return false;
        }
        let ctx = self.inner.spell_ctx.replace((i, slot));
        let fired = self.fire_spell(i, h, slot, rank, cost, cool, p, target);
        self.inner.spell_ctx = ctx;
        fired
    }

    /// `fire`, the spell's checks passed: its effect, then its mana and cooldown.
    #[allow(clippy::too_many_arguments)]
    fn fire_spell(
        &mut self,
        i: usize,
        h: usize,
        slot: usize,
        rank: usize,
        cost: f32,
        cool: f32,
        p: Vec2,
        target: Option<usize>,
    ) -> bool {
        let mut cool = cool;
        let u = &self.units[i];
        let pos = u.pos;
        let team = u.team;
        let dir = (p - pos).try_normalize().unwrap_or(u.facing);
        let ap = self.ap(i);
        let atk = self.attack_damage(i);
        let tgt = target.unwrap_or(i);
        let tp = target.map_or(p, |t| self.units[t].pos);
        let mut face = (tp - pos).try_normalize().unwrap_or(dir);
        // value for the learned rank
        let rv = |v: [f32; 4]| v[(rank - 1).min(3)];
        let reach = |r: f32| {
            (pos + (p - pos).clamp_length_max(r)).clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.))
        };
        // the spell going off ends an attack windup and invisibility (a cast
        // only begins once any channel is over: see `cast` and `cast_by`)
        self.interrupt(i);
        self.reveal(i);
        // Cast down at the spell's actual destination, not the raw cursor. A
        // self-buff has no downhill target to reveal the caster to.
        let ability = crate::kit::ability(h, slot);
        let reveal_at = match ability.aim {
            crate::kit::Aim::SelfCast | crate::kit::Aim::Passive => None,
            crate::kit::Aim::Dash => Some(landing(pos, p, ability.reach[(rank - 1).min(3)])),
            crate::kit::Aim::Point => Some(reach(cast_range(h, slot).unwrap_or(ability.range))),
            crate::kit::Aim::Line | crate::kit::Aim::Cone => Some(pos + dir * ability.range),
            crate::kit::Aim::Unit | crate::kit::Aim::Ally => {
                (target != Some(i) || !ally_self_ok(h, slot)).then_some(tp)
            }
        };
        if let Some(at) = reveal_at {
            self.reveal_downhill(i, at, 1 - team);
        }
        match (h, slot) {
            // ---- Windra
            (0, 0) => {
                // Shackleshot: the victim, and the nearest enemy just behind it
                // along the shot, are bound to each other (both stunned)
                let t = rv([1.0, 1.4, 1.8, 2.2]);
                let away = (tp - pos).try_normalize().unwrap_or(dir);
                let cos = crate::dmath::cos(SHACKLE_CONE.to_radians());
                let partner = self
                    .enemies_where(team, |g, j| {
                        let v = g.units[j].pos - tp;
                        let l = v.length();
                        j != tgt
                            && !is_struct(g.units[j].kind)
                            && !g.hidden(j, team)
                            && l > 1.
                            && l <= SHACKLE_REACH + radius(g.units[j].kind)
                            && v.dot(away) / l >= cos
                    })
                    .into_iter()
                    .min_by(|&a, &b| {
                        self.units[a]
                            .pos
                            .distance(tp)
                            .total_cmp(&self.units[b].pos.distance(tp))
                    });
                self.fx(pos, tp, 40., team, 0.3, 1);
                self.assist_tag(i, tgt);
                self.stun(tgt, t);
                self.fx(tp, tp, 40., team, 0.5, 7);
                if let Some(j) = partner {
                    let q = self.units[j].pos;
                    self.assist_tag(i, j);
                    self.stun(j, t);
                    // the shackle between the two
                    self.fx(tp, q, 30., team, t, 8);
                }
            }
            (0, 1) => {
                let end = pos + dir * 900.;
                let d = rv([110., 170., 230., 290.]) + 0.9 * ap + 0.5 * atk;
                for j in self.enemies_where(team, |g, j| {
                    seg_dist(g.units[j].pos, pos, end) <= 60. + radius(g.units[j].kind)
                }) {
                    self.damage(i, j, d, true);
                }
                self.fx(pos, end, 60., team, 0.35, 2);
            }
            (0, 2) => {
                self.haste(i, i * 4 + slot, rv([3., 3.5, 4., 4.5]), 0.4, 0.4);
                self.fx(pos, pos, 60., team, 4., 3);
            }
            (0, 3) => {
                let c = reach(1000.);
                let e = &mut self.inner.ex[i];
                e.channel = 3.05;
                e.channel_slot = 3;
                let z = self.add_zone(i, c, 300., 3., 0.5, 23);
                z.dmg = rv([75., 110., 145., 145.]) + 0.25 * ap;
                z.slow = 0.3;
                z.channel = true;
                self.fx(pos, c, 300., team, 0.4, 4);
            }
            // ---- Svardan
            (1, 0) => {
                let d = rv([100., 155., 210., 265.]) + 0.8 * ap + 0.5 * atk;
                let mut tot = 0.;
                for j in self.aoe_targets(team, pos, 270.) {
                    tot += self.damage(i, j, d, true);
                }
                self.heal(i, 0.1 * tot);
                self.fx(pos, pos, 270., team, 0.35, 1);
            }
            (1, 1) => {
                let e = &mut self.inner.ex[i];
                e.shield = rv([120., 190., 260., 330.]) + 1.2 * ap;
                e.shield_t = 4.;
                self.fx(pos, pos, 50., team, 4., 2);
            }
            (1, 2) => {
                // Storm Hammer: a hammer flies to the enemy and stuns round it
                self.launch(i, slot, rank, tp, target, 1000., 7);
                self.fx(pos, tp, STORM_RADIUS, team, 0.3, 3);
            }
            (1, 3) => {
                let t = 8. + self.ctx_duration();
                let e = &mut self.inner.ex[i];
                e.rage = t;
                e.rage_dmg = rv([40., 60., 80., 80.]);
                e.slow = 0.;
                e.root = 0.;
                self.fx(pos, pos, 80., team, 0.6, 4);
            }
            // ---- Rylith
            (2, 0) => {
                let c = reach(800.);
                let d = rv([105., 170., 235., 300.]) + 1.1 * ap;
                for j in self.aoe_targets(team, c, 150.) {
                    self.damage(i, j, d, true);
                    self.slow(j, 1.5, 0.25);
                }
                self.fx(pos, c, 150., team, 0.4, 1);
            }
            (2, 1) => {
                let heal = rv([80., 125., 170., 215.]) + ap;
                for j in 0..10 {
                    let u = &self.units[j];
                    if u.team == team && u.hp > 0. && u.pos.distance(pos) <= 500. {
                        self.heal(j, heal);
                        let to = self.units[j].pos;
                        self.fx(to, to, 40., team, 0.6, 5);
                    }
                }
                self.fx(pos, pos, 500., team, 0.5, 2);
            }
            (2, 2) => {
                // Frostbite: frozen in place, hurt while it holds
                let t = rv([1.2, 1.5, 1.8, 2.1]);
                self.assist_tag(i, tgt);
                self.root(tgt, t);
                // it hurts for as long as the root holds, talent included
                let held = t + self.ctx_duration();
                self.add_dot(i, tgt, rv([40., 55., 70., 85.]) + 0.2 * ap, held, 20);
                self.fx(pos, tp, 40., team, 0.4, 3);
                self.fx(tp, tp, 60., team, 0.5, 20);
            }
            (2, 3) => {
                let c = reach(900.);
                let d = rv([280., 420., 560., 560.]) + 2. * ap;
                self.pending(i, 3, c, 320., d, 0., 0.8, 4);
                self.fx(pos, c, 320., team, 0.8, 4);
            }
            // ---- Tor
            (3, 0) => self.launch(i, slot, rank, tp, target, 900., 18),
            (3, 1) => {
                let e = &mut self.inner.ex[i];
                e.armor = rv([8., 12., 16., 20.]);
                e.armor_t = 5.;
                e.thorns = rv([20., 30., 40., 50.]);
                self.fx(pos, pos, 70., team, 0.5, 18);
            }
            (3, 2) => {
                let d = rv([60., 100., 140., 180.]) + 0.6 * ap;
                for j in self.aoe_targets(team, pos, 300.) {
                    self.damage(i, j, d, true);
                    self.slow(j, 2., 0.4);
                }
                self.fx(pos, pos, 300., team, 0.5, 18);
            }
            (3, 3) => {
                let c = reach(800.);
                let z = self.add_zone(i, c, 400., 3., 0.25, 18);
                z.pin_dmg = rv([260., 370., 480., 480.]) + 1.2 * ap;
                z.pin_stun = rv([1.5, 1.75, 2., 2.]);
                self.fx(c, c, 400., team, 0.5, 18);
            }
            // ---- Mortessa
            (4, 0) => {
                // Phantom Strike: only ever onto an enemy unit (`is_unit_target`)
                face = self.step_behind(i, tgt, dir);
                let d = rv([90., 140., 190., 240.]) + 0.8 * ap + 0.6 * atk;
                self.damage(i, tgt, d, true);
                self.attack_on(i, tgt);
            }
            (4, 1) => {
                // Stifling Dagger
                self.launch(i, slot, rank, tp, target, 1200., 0);
                self.fx(pos, tp, 40., team, 0.25, 2);
            }
            (4, 2) => {
                let e = &mut self.inner.ex[i];
                e.venom = 6.;
                e.venom_dps = rv([30., 42., 54., 66.]) + 0.1 * ap;
                self.fx(pos, pos, 50., team, 0.5, 17);
            }
            (4, 3) => {
                face = self.step_behind(i, tgt, dir);
                let e = &mut self.inner.ex[tgt];
                e.mark = 4.;
                e.mark_src = i;
                e.mark_amp = rv([0.25, 0.35, 0.45, 0.45]);
                e.mark_steps = 3;
                e.mark_cd = BIND_STEP_CD;
                e.mark_base = rv([90., 130., 170., 170.]) + 0.4 * ap + 0.6 * atk;
                let d = rv([120., 180., 240., 240.]) + 0.6 * ap + 0.6 * atk;
                self.fx(tp, tp, 0., team, 0.5, 15);
                self.cue(tp, Cue::SpellImpact { src: i, slot: 3 });
                self.damage(i, tgt, d, true);
                self.attack_on(i, tgt);
            }
            // ---- Embra
            (5, 0) => self.launch(i, slot, rank, reach(900.), None, 1100., 10),
            (5, 1) => {
                let c = reach(700.);
                let z = self.add_zone(i, c, 250., 4., 0.5, 10);
                z.dmg = 0.5 * (rv([35., 52., 69., 86.]) + 0.2 * ap);
                self.fx(c, c, 250., team, 0.4, 10);
            }
            (5, 2) => {
                // Light Strike Array: a ring of fire marks the spot, then a pillar
                // of flame stuns everything still standing in it
                let c = reach(LSA_RANGE);
                let d = rv([75., 110., 145., 180.]) + 0.6 * ap;
                let stun = rv([1.0, 1.2, 1.4, 1.6]);
                self.pending(i, 2, c, 225., d, stun, 0.5, 10);
                self.fx(pos, c, 225., team, 0.5, 3);
                self.fx(c, c, 225., team, 0.5, 16);
            }
            (5, 3) => {
                let d = rv([320., 470., 620., 620.]) + 1.5 * ap;
                for j in self.aoe_targets(team, pos, 450.) {
                    self.damage(i, j, d, true);
                    self.slow(j, 2.5, 0.3);
                }
                self.fx(pos, pos, 450., team, 0.7, 10);
            }
            // ---- Sylvarch
            (6, 0) => {
                let t = rv([1.2, 1.6, 2., 2.4]);
                self.assist_tag(i, tgt);
                self.root(tgt, t);
                let held = t + self.ctx_duration();
                self.add_dot(i, tgt, rv([36., 50., 64., 78.]) + 0.2 * ap, held, 8);
                self.fx(pos, tp, 40., team, 0.5, 8);
            }
            (6, 1) => {
                let z = self.add_zone(i, pos, 450., 5., 0.5, 11);
                z.heal = 0.5 * (rv([24., 38., 52., 66.]) + 0.2 * ap);
                z.follow = Some(i);
                self.fx(pos, pos, 450., team, 0.6, 11);
            }
            (6, 2) => {
                let c = reach(400.);
                for j in FIRST_MINION..self.units.len() {
                    if self.inner.ex[j].owner == Some(i) && self.alive(j) {
                        self.unsummon(j);
                    }
                }
                let hp = rv([380., 520., 660., 800.]) + 2. * ap;
                let dmg = rv([22., 32., 42., 52.]) + 0.3 * ap;
                self.summon(i, c, hp, dmg, 25.);
                self.fx(c, c, 60., team, 0.6, 12);
            }
            (6, 3) => {
                let t = rv([1.75, 2.25, 2.75, 2.75]);
                let d = rv([240., 350., 460., 460.]) + 1.2 * ap;
                for j in self.aoe_targets(team, pos, 600.) {
                    self.damage(i, j, d, true);
                    if self.alive(j) && !is_struct(self.units[j].kind) {
                        self.root(j, t);
                        let at = self.units[j].pos;
                        self.fx(at, at, 40., team, 0.6, 8);
                    }
                }
                self.fx(pos, pos, 600., team, 0.8, 11);
            }
            // ---- Mogrul
            (7, 0) => {
                self.inner.ex[i].spin = 2.;
                let z = self.add_zone(i, pos, 250., 2., 0.25, 22);
                z.dmg = rv([22., 33., 44., 55.]) + 0.1 * ap;
                z.follow = Some(i);
            }
            (7, 1) => {
                self.haste(i, i * 4 + slot, 5., 0., rv([0.5, 0.65, 0.8, 0.95]));
                let e = &mut self.inner.ex[i];
                e.frenzy = 5.;
                e.lifesteal = rv([0.3, 0.35, 0.4, 0.45]);
                self.fx(pos, pos, 60., team, 0.5, 2);
            }
            (7, 2) => {
                // Berserker's Call: every enemy (not structures or Tharvok) within
                // reach must come and hit him, and his hide hardens meanwhile
                let t = rv([1.6, 2.0, 2.4, 2.8]);
                for j in self.aoe_targets(team, pos, CALL_RADIUS) {
                    self.taunt(j, i, t);
                }
                // the hide holds as long as the taunt, talent included
                let held = t + self.ctx_duration();
                let e = &mut self.inner.ex[i];
                e.armor = rv([12., 16., 20., 24.]);
                e.armor_t = held;
                e.thorns = 0.;
                self.fx(pos, pos, CALL_RADIUS, team, 0.5, 3);
            }
            (7, 3) => {
                // Culling Blade: a hero (or creep) at or below the threshold dies
                // outright; anyone else takes the blade's damage
                let below = rv([250., 350., 450., 450.]);
                let d = rv([150., 250., 300., 300.]) + ap;
                let k = self.units[tgt].kind;
                let grave = self.inner.ex[tgt].grave > 0.;
                if self.units[tgt].hp <= below && !grave && k != Kind::Boss {
                    self.execute(i, tgt);
                } else {
                    self.damage(i, tgt, d, true);
                }
                self.fx(pos, tp, 60., team, 0.5, 4);
                self.fx(tp, tp, 60., team, 0.5, 15);
            }
            // ---- Malvessa
            (8, 0) => self.launch(i, slot, rank, tp, target, 1000., 19),
            (8, 1) => {
                let t = rv([1.5, 2., 2.5, 3.]);
                self.assist_tag(i, tgt);
                self.hex(tgt, t, 0.5);
                self.fx(pos, tp, 40., team, 0.3, 2);
                self.fx(tp, tp, 40., team, 0.6, 9);
            }
            (8, 2) => {
                // Earth Spike: a line of spikes stuns everything on it
                let end = pos + dir * 800.;
                let d = rv([80., 130., 180., 230.]) + 0.7 * ap;
                let stun = rv([1.0, 1.25, 1.5, 1.75]);
                for j in self.enemies_where(team, |g, j| {
                    seg_dist(g.units[j].pos, pos, end) <= 80. + radius(g.units[j].kind)
                }) {
                    self.damage(i, j, d, true);
                    self.stun(j, stun);
                }
                self.fx(pos, end, 80., team, 0.45, 3);
            }
            (8, 3) => {
                let z = self.add_zone(i, pos, 500., 6., 0.5, 19);
                z.dmg = rv([55., 80., 105., 105.]) + 0.3 * ap;
                z.follow = Some(i);
                z.single = true;
            }
            // ---- Kardun
            (9, 0) => {
                let d = rv([80., 130., 180., 230.]) + 0.8 * ap;
                let hush = rv([1.0, 1.25, 1.5, 1.75]);
                let cos = crate::dmath::cos(30f32.to_radians());
                let hits = self.enemies_where(team, |g, j| {
                    let v = g.units[j].pos - pos;
                    let l = v.length();
                    l <= 500. + radius(g.units[j].kind) && (l < 1. || v.dot(dir) / l >= cos)
                });
                for j in hits {
                    self.damage(i, j, d, true);
                    if self.alive(j) {
                        let away = (self.units[j].pos - pos).try_normalize().unwrap_or(dir);
                        self.knock(j, away, 160.);
                        self.silence(j, hush);
                    }
                }
                self.fx(pos, pos + dir * 500., 500., team, 0.35, 13);
            }
            (9, 1) => {
                let c = reach(750.);
                let speed = pos.distance(c).max(60.) / 0.5;
                self.launch(i, slot, rank, c, None, speed, 10);
                self.fx(c, c, 220., team, 0.5, 16);
            }
            (9, 2) => {
                // Shrapnel: a far area peppered for 6 s
                let c = reach(SHRAPNEL_RANGE);
                let z = self.add_zone(i, c, 300., 6., 0.5, 23);
                z.dmg = 0.5 * (rv([25., 40., 55., 70.]) + 0.2 * ap);
                z.slow = rv([0.15, 0.2, 0.25, 0.3]);
                self.fx(pos, c, 300., team, 0.4, 3);
            }
            (9, 3) => {
                let c = reach(2500.);
                let d = rv([300., 450., 600., 600.]) + 1.5 * ap;
                self.pending(i, 3, c, 300., d, 0., 1.5, 10);
                self.fx(c, c, 300., team, 1.5, 16);
            }
            // ---- Shendra
            (10, 0) => {
                // Magic Missile
                self.launch(i, slot, rank, tp, target, 1250., 7);
                self.fx(pos, tp, 40., team, 0.25, 1);
            }
            (10, 1) => {
                // Wave of Terror
                let end = pos + dir * 800.;
                let d = rv([80., 125., 170., 215.]) + 0.7 * ap;
                for j in self.enemies_where(team, |g, j| {
                    seg_dist(g.units[j].pos, pos, end) <= 55. + radius(g.units[j].kind)
                }) {
                    self.damage(i, j, d, true);
                    if self.alive(j) {
                        self.slow(j, 2., 0.25);
                    }
                }
                self.fx(pos, end, 55., team, 0.35, 2);
            }
            (10, 2) => {
                let t = rv([1., 1.25, 1.5, 1.75]);
                for j in self.aoe_targets(team, pos, 325.) {
                    if !is_struct(self.units[j].kind) {
                        self.assist_tag(i, j);
                        self.silence(j, t);
                        let at = self.units[j].pos;
                        self.fx(at, at, 40., team, 0.6, 9);
                    }
                }
                self.fx(pos, pos, 325., team, 0.5, 3);
            }
            (10, 3) => {
                // Nether Swap: she and the enemy hero trade places; it reels
                let daze = rv([0.6, 0.8, 1.0, 1.0]);
                self.relocate(i, tp, true);
                self.relocate(tgt, pos, true);
                self.interrupt(tgt);
                self.cancel_cast(tgt);
                self.assist_tag(i, tgt);
                self.stun(tgt, daze);
                face = (pos - tp).try_normalize().unwrap_or(-dir);
                self.fx(pos, tp, 60., team, 0.5, 4);
                self.fx(tp, pos, 30., team, 0.4, 21);
            }
            // ---- Tresdar
            (11, 0) => {
                let d = rv([60., 95., 130., 165.]) + 0.4 * ap + 0.7 * atk;
                let cos = crate::dmath::cos(30f32.to_radians());
                let hits = self.enemies_where(team, |g, j| {
                    let v = g.units[j].pos - pos;
                    let l = v.length();
                    l <= 325. + radius(g.units[j].kind) && (l < 1. || v.dot(dir) / l >= cos)
                });
                for j in hits {
                    self.damage(i, j, d, true);
                }
                self.fx(pos, pos + dir * 325., 325., team, 0.3, 13);
            }
            (11, 1) => {
                // Press the Attack: shed the snares, mend, and swing faster
                let t = 4.;
                self.heal(i, rv([80., 120., 160., 200.]) + 0.5 * ap);
                self.haste(i, i * 4 + slot, t, 0., rv([0.4, 0.5, 0.6, 0.7]));
                let e = &mut self.inner.ex[i];
                e.slow = 0.;
                e.slow_pct = 0.;
                e.root = 0.;
                e.silence = 0.;
                self.fx(pos, pos, 60., team, 0.5, 2);
            }
            (11, 3) => {
                // Duel: the two must fight each other until it runs out or one falls
                let t = rv([3., 3.75, 4.5, 4.5]);
                self.taunt(tgt, i, t);
                self.taunt(i, tgt, t);
                self.fx(pos, tp, 0., team, t, 4);
            }
            // ---- Vitrael
            (12, 0) => {
                let c = reach(800.);
                let d = rv([90., 140., 190., 240.]) + 0.8 * ap;
                self.pending(i, 0, c, 175., d, 0., 0.5, 24);
                if let Some(p) = self.inner.pending.last_mut() {
                    p.root = rv([1., 1.2, 1.4, 1.6]);
                }
                self.fx(c, c, 175., team, 0.5, 16);
            }
            (12, 1) => {
                let c = reach(800.);
                let across = dir.perp() * (0.5 * GLASS_WALL);
                let (a, b) = (c - across, c + across);
                let z = self.add_zone(i, a, GLASS_THICK, rv([3., 3.5, 4., 4.5]), 1., 24);
                z.to = b;
                z.wall = true;
                // a burst where it was aimed (first, so the clients tie the cast to that
                // spot), then glass rising along the wall
                self.fx(c, c, 60., team, 0.4, 24);
                self.fx(a, b, GLASS_THICK, team, 0.4, 24);
            }
            (12, 2) => {
                let c = reach(750.);
                let z = self.add_zone(i, c, 275., 4., 0.25, 20);
                z.slow = 0.25;
                z.amp = rv([0.1, 0.14, 0.18, 0.22]);
                self.fx(c, c, 275., team, 0.5, 24);
            }
            (12, 3) => {
                let c = reach(800.);
                let t = rv([2.5, 3., 3.5, 3.5]);
                let d = rv([150., 250., 350., 350.]) + ap;
                for j in self.aoe_targets(team, c, GLASS_CAGE) {
                    self.damage(i, j, d, true);
                }
                let corner = |k: usize| {
                    c + Vec2::from_angle(k as f32 / GLASS_SIDES as f32 * std::f32::consts::TAU)
                        * GLASS_CAGE
                };
                for k in 0..GLASS_SIDES {
                    let z = self.add_zone(i, corner(k), GLASS_THICK, t, 1., 24);
                    z.to = corner(k + 1);
                    z.wall = true;
                }
                self.fx(c, c, GLASS_CAGE, team, 0.6, 24);
            }
            // ---- Dazelle
            (13, 0) => {
                let end = pos + dir * 700.;
                let d = rv([80., 125., 170., 215.]) + 0.8 * ap;
                let daze = rv([0.5, 0.6, 0.7, 0.8]);
                for j in self.enemies_where(team, |g, j| {
                    seg_dist(g.units[j].pos, pos, end) <= 70. + radius(g.units[j].kind)
                }) {
                    self.damage(i, j, d, true);
                    if self.alive(j) {
                        self.knock(j, dir, 140.);
                        self.stun(j, daze);
                    }
                }
                self.fx(pos, end, 70., team, 0.35, 1);
            }
            (13, 1) => {
                let amount = rv([130., 200., 270., 340.]) + ap;
                let e = &mut self.inner.ex[tgt];
                e.shield = e.shield.max(amount);
                e.shield_t = e.shield_t.max(4.);
                self.fx(pos, tp, 40., team, 0.5, 2);
                self.fx(tp, tp, 40., team, 0.6, 5);
            }
            (13, 2) => {
                // Hallowed Grave: the ally can't be brought below 1 health
                let t = rv([2.5, 3., 3.5, 4.]);
                let e = &mut self.inner.ex[tgt];
                e.grave = e.grave.max(t);
                self.fx(pos, tp, 40., team, t, 3);
            }
            (13, 3) => {
                let amount = rv([220., 340., 460., 460.]) + 1.5 * ap;
                for j in 0..10 {
                    let q = self.units[j].pos;
                    if self.units[j].team == team && self.alive(j) && q.distance(pos) <= 700. {
                        let e = &mut self.inner.ex[j];
                        e.shield = e.shield.max(amount);
                        e.shield_t = e.shield_t.max(5.);
                        e.slow = 0.;
                        e.slow_pct = 0.;
                        e.root = 0.;
                        e.silence = 0.;
                        self.fx(q, q, 40., team, 0.6, 5);
                    }
                }
                self.fx(pos, pos, 700., team, 0.7, 4);
            }
            (14, _) | (15, _) => match self.fire_micro(i, h, slot, rank, p, target, ap) {
                Some(c) => cool = c,
                None => return false,
            },
            _ => return false,
        }
        let cdr = self.cdr(i);
        let less = self.talent_cooldown(i, slot);
        let u = &mut self.units[i];
        u.mana -= cost;
        u.cd[slot] = (cool * cdr - less).max(cool.min(1.));
        u.facing = face;
        self.inner.casts[i] += 1;
        self.cue(pos, Cue::Cast { src: i, slot });
        true
    }

    /// A travelling ability of hero `i` arrives (see `Missile`).
    fn missile_hit(&mut self, m: Missile) {
        let i = m.src;
        let rv = |v: [f32; 4]| v[(m.rank.max(1) - 1).min(3)];
        let ap = self.ap(i);
        let team = m.team;
        let at = m.pos;
        self.cue(
            at,
            Cue::SpellImpact {
                src: i,
                slot: m.slot,
            },
        );
        let tgt = m.tgt.filter(|&t| self.valid(t)).map(|t| t.0);
        match (m.hero, m.slot) {
            (3, 0) => {
                if let Some(t) = tgt {
                    self.damage(i, t, rv([80., 140., 200., 260.]) + 0.8 * ap, true);
                    self.stun(t, rv([1.0, 1.2, 1.4, 1.6]));
                    self.fx(at, at, 40., team, 0.6, 7);
                }
            }
            (5, 0) => {
                let d = rv([95., 155., 215., 275.]) + ap;
                for j in self.aoe_targets(team, at, 220.) {
                    self.damage(i, j, d, true);
                }
                self.fx(at, at, 220., team, 0.5, 10);
            }
            (1, 2) => {
                // Storm Hammer: everything round the struck enemy reels
                let d = rv([90., 140., 190., 240.]) + 0.7 * ap;
                let stun = rv([1.0, 1.2, 1.4, 1.6]);
                for j in self.aoe_targets(team, at, STORM_RADIUS) {
                    if is_struct(self.units[j].kind) {
                        continue;
                    }
                    self.damage(i, j, d, true);
                    self.stun(j, stun);
                }
                self.fx(at, at, STORM_RADIUS, team, 0.5, 7);
            }
            (4, 1) => {
                if let Some(t) = tgt {
                    let d = rv([60., 95., 130., 165.]) + 0.5 * ap + 0.5 * self.attack_damage(i);
                    self.damage(i, t, d, true);
                    if self.alive(t) {
                        self.slow(t, rv([1.5, 2., 2.5, 3.]), 0.5);
                    }
                    self.fx(at, at, 40., team, 0.4, 17);
                }
            }
            (10, 0) => {
                if let Some(t) = tgt {
                    self.damage(i, t, rv([100., 160., 220., 280.]) + 0.8 * ap, true);
                    self.stun(t, rv([1.2, 1.3, 1.4, 1.5]));
                    self.fx(at, at, 40., team, 0.6, 7);
                }
            }
            (8, 0) => {
                if let Some(t) = tgt {
                    let dealt = self.damage(i, t, rv([100., 160., 220., 280.]) + 0.9 * ap, true);
                    if self.alive(i) && dealt > 0. {
                        self.heal(i, 0.5 * dealt);
                        let p = self.units[i].pos;
                        self.fx(p, p, 40., team, 0.6, 5);
                    }
                }
            }
            (9, 1) => {
                let d = rv([60., 100., 140., 180.]) + 0.7 * ap;
                let stun = rv([0.7, 0.8, 0.9, 1.0]);
                for j in self.aoe_targets(team, at, 220.) {
                    self.damage(i, j, d, true);
                    self.stun(j, stun);
                }
                self.fx(at, at, 220., team, 0.5, 10);
            }
            (15, 1) => self.micro_missile_hit(&m, tgt),
            _ => {}
        }
    }

    // ---------------------------------------------------------------- status effects

    fn heal(&mut self, j: usize, amount: f32) {
        let u = &mut self.units[j];
        if u.hp > 0. {
            u.hp = (u.hp + amount.max(0.)).min(u.max_hp);
        }
    }

    /// Hero `src` debuffed enemy `tgt` without damaging it: counts toward an assist.
    fn assist_tag(&mut self, src: usize, tgt: usize) {
        if src < 10 && tgt < self.units.len() && self.units[src].team != self.units[tgt].team {
            self.inner.ex[tgt].assist_by[src] = self.time;
        }
    }

    /// A disable is landing on unit `j` (a hero: counted in `Ex::disables`).
    fn note_disable(&mut self, j: usize, washable: bool) {
        if j >= 10 {
            return;
        }
        let now = self.time;
        let e = &mut self.inner.ex[j];
        if e.stun <= 0. && e.root <= 0. && e.silence <= 0. && e.taunt_sec <= 0. && e.hex <= 0. {
            e.disables += 1;
            e.washable += washable as u32;
        }
        e.disabled_t = now;
    }

    fn stun(&mut self, j: usize, t: f32) {
        // Tharvok shrugs off stuns, roots and shoves (slows still bite)
        let k = self.units[j].kind;
        if is_struct(k) || k == Kind::Boss || !self.alive(j) || self.inner.ex[j].aloft > 0. {
            return;
        }
        let t = t + self.ctx_duration();
        self.note_disable(j, false);
        self.inner.ex[j].stun = self.inner.ex[j].stun.max(t);
        self.interrupt(j);
        self.break_channel(j);
    }

    fn root(&mut self, j: usize, t: f32) {
        if is_struct(self.units[j].kind)
            || self.units[j].kind == Kind::Boss
            || self.inner.ex[j].rage > 0.
            || self.inner.ex[j].aloft > 0.
        {
            return;
        }
        let t = t + self.ctx_duration();
        self.note_disable(j, true);
        let e = &mut self.inner.ex[j];
        e.root = e.root.max(t);
    }

    fn silence(&mut self, j: usize, t: f32) {
        if is_struct(self.units[j].kind) || self.inner.ex[j].aloft > 0. {
            return;
        }
        let t = t + self.ctx_duration();
        self.note_disable(j, true);
        self.inner.ex[j].silence = self.inner.ex[j].silence.max(t);
        self.break_channel(j);
    }

    /// Hex unit `j` for `t` seconds (Malvessa's Hex, the Wyrdwood Staff): a
    /// harmless critter that can't attack, cast or use items (a silence comes with
    /// it) and crawls at `pct` slow. Tharvok and structures shrug it off.
    pub(crate) fn hex(&mut self, j: usize, t: f32, pct: f32) {
        let k = self.units[j].kind;
        if is_struct(k) || k == Kind::Boss || !self.alive(j) || self.inner.ex[j].aloft > 0. {
            return;
        }
        // the silence and slow below add the talent's seconds themselves
        let extra = self.ctx_duration();
        self.silence(j, t);
        self.slow(j, t, pct);
        self.interrupt(j);
        self.cancel_cast(j);
        let e = &mut self.inner.ex[j];
        e.hex = e.hex.max(t + extra);
    }

    /// Taunt unit `j` toward `src` for `t` seconds (`Ex::taunt_sec`): it drops
    /// what it was doing (a windup, a cast point, a channel or a teleport) and must
    /// walk to `src` and attack it. A newer taunt takes over from an older one.
    /// Structures, wards, couriers, Tharvok and units in flight are immune.
    pub fn taunt(&mut self, j: usize, src: usize, t: f32) {
        let k = self.units[j].kind;
        if is_struct(k)
            || matches!(k, Kind::Boss | Kind::Ward | Kind::Courier)
            || !self.alive(j)
            || !self.alive(src)
            || self.inner.ex[j].aloft > 0.
        {
            return;
        }
        let t = t + self.ctx_duration();
        self.note_disable(j, false);
        self.interrupt(j);
        self.cancel_cast(j);
        self.break_channel(j);
        let tag = self.tag(src);
        let e = &mut self.inner.ex[j];
        e.taunt_sec = t;
        e.taunt_target = Some(tag);
        e.target = Some(tag);
        if j < 10 {
            e.order = Order::Attack(tag.0, tag.1);
            e.calm = false;
            e.plan = Plan::default();
        }
        self.assist_tag(src, j);
        let at = self.units[j].pos;
        self.cue(at, Cue::SpellImpact { src, slot: 2 });
    }

    /// Unit `i` is held by a taunt: its taunter still stands, so it attacks
    /// nothing else and takes no orders, casts nor items.
    pub fn taunted(&self, i: usize) -> bool {
        let e = &self.inner.ex[i];
        e.taunt_sec > 0. && e.taunt_target.is_some_and(|t| self.valid(t))
    }

    /// Unit `i` under a taunt walks to its taunter and attacks it (before its
    /// own logic, every tick). False once the taunt is over or its taunter fell.
    fn act_taunted(&mut self, i: usize, dt: f32) -> bool {
        if self.inner.ex[i].taunt_sec <= 0. {
            return false;
        }
        let Some(t) = self.inner.ex[i]
            .taunt_target
            .filter(|&t| self.valid(t) && self.inner.ex[t.0].aloft <= 0.)
        else {
            let e = &mut self.inner.ex[i];
            e.taunt_sec = 0.;
            e.taunt_target = None;
            return false;
        };
        let e = &mut self.inner.ex[i];
        e.target = Some(t);
        if i < 10 {
            e.order = Order::Attack(t.0, t.1);
        }
        if self.inner.ex[i].spin > 0. {
            // spinning can't swing: it closes in instead
            let p = self.units[t.0].pos;
            self.move_to(i, p, dt);
            return true;
        }
        self.engage(i, t.0, dt);
        true
    }

    /// Culling Blade: unit `v` dies to hero `i` outright (no damage roll: shields,
    /// armour and blocks don't save it; a Tide Ember still does).
    fn execute(&mut self, i: usize, v: usize) {
        let now = self.time;
        let left = self.units[v].hp;
        if self.units[i].team != self.units[v].team && i < 10 {
            self.inner.dealt[i] += left;
            self.inner.ex[v].dmg_by[i] = now;
            self.inner.ex[v].assist_by[i] = now;
        }
        self.inner.ex[v].shield = 0.;
        self.inner.ex[v].hurt_at = now;
        if v == 0 || (v < 10 && self.is_human(v)) {
            self.record_hit(
                v,
                HEROES[self.hero_kind(i).unwrap_or(0)],
                left,
                self.units[i].pos,
            );
        }
        self.units[v].hp = 0.;
        self.on_death(v, i);
    }

    fn slow(&mut self, j: usize, t: f32, pct: f32) {
        let t = t + self.ctx_duration();
        let e = &mut self.inner.ex[j];
        if is_struct(self.units[j].kind) || e.rage > 0. || e.aloft > 0. {
            return;
        }
        e.slow_pct = if e.slow > 0. {
            e.slow_pct.max(pct)
        } else {
            pct
        };
        e.slow = e.slow.max(t);
    }

    fn sync_haste(e: &mut Ex) {
        e.haste = e.hastes.iter().fold(0., |left, h| left.max(h.left));
        e.haste_ms = e.hastes.iter().fold(0., |ms, h| ms.max(h.ms));
        e.haste_as = e.hastes.iter().fold(0., |attack, h| attack.max(h.attack));
    }

    fn haste(&mut self, i: usize, source: usize, t: f32, ms: f32, attack: f32) {
        let t = t + self.ctx_duration();
        let e = &mut self.inner.ex[i];
        if let Some(h) = e.hastes.iter_mut().find(|h| h.source == source) {
            *h = HasteBuff {
                source,
                left: t,
                ms,
                attack,
            };
        } else {
            e.hastes.push(HasteBuff {
                source,
                left: t,
                ms,
                attack,
            });
        }
        Self::sync_haste(e);
    }

    /// Shove unit `j` `dist` units along `dir` over 0.25 s; it cannot act meanwhile.
    fn knock(&mut self, j: usize, dir: Vec2, dist: f32) {
        if is_struct(self.units[j].kind)
            || self.units[j].kind == Kind::Boss
            || !self.alive(j)
            || self.inner.ex[j].aloft > 0.
        {
            return;
        }
        const T: f32 = 0.25;
        self.stun(j, T);
        let e = &mut self.inner.ex[j];
        e.knock = dir * dist / T;
        e.knock_t = T;
    }

    /// End unit `i`'s channel: an ability's, or a Lodestar Scroll's (called off,
    /// the scroll kept).
    fn break_channel(&mut self, i: usize) {
        self.inner.ex[i].channel = 0.;
        if let Some(t) = self.inner.ex[i].tp.take() {
            self.cue(t.to, Cue::TeleportCancel { src: i });
        }
    }

    /// End invisibility (casting or attacking).
    fn reveal(&mut self, i: usize) {
        let e = &mut self.inner.ex[i];
        if e.invis > 0. {
            e.invis = 0.;
            e.ambush = 0.;
            let (p, team) = (self.units[i].pos, self.units[i].team);
            self.fx(p, p, 50., team, 0.4, 14);
        }
    }

    /// Damage over time from `src` on `tgt`; refreshes the same kind from the same source.
    fn add_dot(&mut self, src: usize, tgt: usize, dps: f32, t: f32, kind: usize) {
        if !self.alive(tgt) || is_struct(self.units[tgt].kind) || self.inner.ex[tgt].aloft > 0. {
            return;
        }
        let id = self.units[tgt].id;
        let e = &mut self.inner.ex[tgt];
        e.dot = e.dot.max(t);
        if let Some(d) = self
            .inner
            .dots
            .iter_mut()
            .find(|d| d.src == src && d.tgt == tgt && d.tgt_id == id && d.kind == kind)
        {
            d.left = d.left.max(t);
            d.dps = d.dps.max(dps);
            return;
        }
        let slot = self.ctx_slot(src);
        self.inner.dots.push(Dot {
            src,
            tgt,
            tgt_id: id,
            dps,
            left: t,
            tick: 0.5,
            kind,
            slot,
        });
    }

    fn add_zone(
        &mut self,
        src: usize,
        pos: Vec2,
        r: f32,
        left: f32,
        period: f32,
        kind: usize,
    ) -> &mut Zone {
        let team = self.units[src].team;
        let slot = self.ctx_slot(src);
        self.inner.zones.push(Zone {
            pos,
            to: pos,
            r,
            team,
            src,
            left,
            tick: period * 0.5,
            period,
            dmg: 0.,
            heal: 0.,
            slow: 0.,
            follow: None,
            channel: false,
            single: false,
            pin_dmg: 0.,
            pin_stun: 0.,
            amp: 0.,
            wall: false,
            kind,
            slot,
        });
        self.inner.zones.last_mut().unwrap()
    }

    #[allow(clippy::too_many_arguments)]
    fn pending(
        &mut self,
        src: usize,
        slot: usize,
        pos: Vec2,
        r: f32,
        dmg: f32,
        stun: f32,
        t: f32,
        kind: usize,
    ) {
        self.inner.pending.push(Pending {
            t,
            src,
            pos,
            r,
            dmg,
            stun,
            root: 0.,
            slot,
            kind,
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn launch(
        &mut self,
        i: usize,
        slot: usize,
        rank: usize,
        to: Vec2,
        tgt: Option<usize>,
        speed: f32,
        kind: usize,
    ) {
        let pos = self.units[i].pos;
        self.inner.missiles.push(Missile {
            pos,
            to,
            tgt: tgt.map(|t| self.tag(t)),
            speed,
            src: i,
            team: self.units[i].team,
            hero: self.hero_kind(i).unwrap_or(0),
            slot,
            rank,
            kind,
        });
    }

    /// Summon a melee guardian for hero `owner` (see `Ex::owner`).
    fn summon(&mut self, owner: usize, pos: Vec2, hp: f32, dmg: f32, life: f32) -> usize {
        self.summon_as(owner, pos, hp, dmg, life, SummonKind::Treant)
    }

    /// Summon a unit of `kind` for hero `owner`: a melee guardian, or a ranged
    /// Familiar; its owner's summon talents add to `hp` and `dmg`.
    fn summon_as(
        &mut self,
        owner: usize,
        pos: Vec2,
        hp: f32,
        dmg: f32,
        life: f32,
        kind: SummonKind,
    ) -> usize {
        let team = self.units[owner].team;
        let body = if kind == SummonKind::Familiar {
            Kind::Ranged
        } else {
            Kind::Melee
        };
        let j = self.push(team, body, pos);
        let facing = self.units[owner].facing;
        let (more_hp, more_dmg) = self.talent_summon(owner);
        let (hp, dmg) = (hp + more_hp, dmg + more_dmg);
        let u = &mut self.units[j];
        u.max_hp = hp;
        u.hp = hp;
        u.damage = dmg;
        u.range = 90.;
        u.facing = facing;
        let e = &mut self.inner.ex[j];
        e.owner = Some(owner);
        e.expire = self.time + life;
        e.lane = 1;
        e.wp = 1;
        e.summon_kind = Some(kind);
        e.controllable = true;
        j
    }

    /// A summon's time runs out (or it is replaced): it vanishes without a bounty.
    fn unsummon(&mut self, j: usize) {
        let (p, team) = (self.units[j].pos, self.units[j].team);
        self.units[j].hp = 0.;
        self.inner.ex[j].swing = None;
        self.fx(p, p, 40., team, 0.6, 12);
        self.cue(p, Cue::Death { unit: j, killer: j });
    }

    /// Drop every timed effect on unit `i` (death).
    fn clear_status(&mut self, i: usize) {
        let e = &mut self.inner.ex[i];
        e.stun = 0.;
        e.root = 0.;
        e.silence = 0.;
        e.slow = 0.;
        e.slow_pct = 0.;
        e.hastes.clear();
        Self::sync_haste(e);
        e.shield = 0.;
        e.shield_t = 0.;
        e.armor = 0.;
        e.armor_t = 0.;
        e.thorns = 0.;
        e.invis = 0.;
        e.ambush = 0.;
        e.venom = 0.;
        e.frenzy = 0.;
        e.rage = 0.;
        e.spin = 0.;
        e.channel = 0.;
        e.tp = None;
        e.casting = None;
        e.mark = 0.;
        e.mark_steps = 0;
        e.weight = 0.;
        e.knock_t = 0.;
        e.dot = 0.;
        e.aloft = 0.;
        e.frail = 0.;
        e.frail_amp = 0.;
        e.cleave = 0.;
        e.block_t = 0.;
        e.mirror = 0.;
        e.blood = false;
        e.flask = 0.;
        e.tea = 0.;
        e.dusted = 0.;
        e.hex = 0.;
        e.ravage = 0.;
        e.briar = 0.;
        e.banner = false;
        e.taunt_sec = 0.;
        e.taunt_target = None;
        e.grave = 0.;
        e.bear_form = 0.;
        e.link = 0.;
        e.fear = 0.;
        e.chill = 0.;
        e.chill_as = 0.;
        e.stone_drop = 0.;
        e.stone_form = 0.;
    }

    fn enemies_where(&self, team: usize, f: impl Fn(&Game, usize) -> bool) -> Vec<usize> {
        (0..self.units.len())
            .filter(|&j| self.targetable(j, team) && f(self, j))
            .collect()
    }

    fn aoe_targets(&self, team: usize, c: Vec2, r: f32) -> Vec<usize> {
        self.enemies_where(team, |g, j| {
            g.units[j].pos.distance(c) <= r + radius(g.units[j].kind)
        })
    }

    // ---------------------------------------------------------------- lasting effects

    /// Advance ability missiles; they resolve on arrival.
    fn fly_missiles(&mut self, dt: f32) {
        let mut flying = std::mem::take(&mut self.inner.missiles);
        let mut landed = vec![];
        flying.retain_mut(|m| {
            if let Some(t) = m.tgt {
                if self.valid(t) {
                    m.to = self.units[t.0].pos;
                }
            }
            let d = m.to - m.pos;
            let len = d.length();
            let step = m.speed * dt;
            if len <= step + 1. {
                m.pos = m.to;
                landed.push(*m);
                false
            } else {
                m.pos += d / len * step;
                true
            }
        });
        self.inner.missiles = flying;
        for m in landed {
            if self.winner.is_some() {
                return;
            }
            let ctx = self.inner.spell_ctx.replace((m.src, m.slot));
            self.missile_hit(m);
            self.inner.spell_ctx = ctx;
        }
    }

    /// Landslide pulse: enemies inside gather weight (stepping out starts it
    /// over); the slow grows with it and at `PIN_TIME` the ground pins them
    /// once: a stun and the zone's damage.
    fn weigh(&mut self, z: &Zone) {
        let inside = |g: &Game, j: usize| {
            !is_struct(g.units[j].kind)
                && seg_dist(g.units[j].pos, z.pos, z.to) <= z.r + radius(g.units[j].kind)
        };
        for j in self.enemies_where(z.team, inside) {
            let now = self.time;
            let e = &mut self.inner.ex[j];
            if now - e.weight_t > z.period + 0.05 {
                e.weight = 0.;
            }
            let was = e.weight;
            e.weight += z.period;
            e.weight_t = now;
            let pinned = was < PIN_TIME - 1e-3 && e.weight >= PIN_TIME - 1e-3;
            let (lo, hi) = PIN_SLOW;
            self.slow(j, z.period + 0.3, lo + (hi - lo) * (was / PIN_TIME).min(1.));
            if pinned {
                let (p, src) = (self.units[j].pos, z.src);
                self.stun(j, z.pin_stun);
                self.fx(p, p, 90., z.team, 0.5, 18);
                self.cue(p, Cue::SpellImpact { src, slot: 3 });
                self.damage(z.src, j, z.pin_dmg, true);
            }
        }
    }

    /// Pulse lasting areas and auras.
    fn tick_zones(&mut self, dt: f32) {
        let mut zones = std::mem::take(&mut self.inner.zones);
        for z in zones.iter_mut() {
            if let Some(f) = z.follow {
                if self.alive(f) {
                    z.pos = self.units[f].pos;
                    z.to = z.pos;
                } else {
                    z.left = 0.;
                    continue;
                }
            }
            if z.channel && self.inner.ex[z.src].channel <= 0. {
                z.left = 0.;
                continue;
            }
            z.left -= dt;
            z.tick -= dt;
            if z.tick <= 1e-4 && z.left > -1e-3 && self.winner.is_none() {
                z.tick += z.period;
                let ctx = self.inner.spell_ctx.replace((z.src, z.slot));
                self.pulse(z);
                self.inner.spell_ctx = ctx;
            }
        }
        zones.retain(|z| z.left > 1e-3);
        zones.append(&mut self.inner.zones);
        self.inner.zones = zones;
    }

    fn pulse(&mut self, z: &Zone) {
        if z.pin_stun > 0. {
            self.weigh(z);
            return;
        }
        let team = z.team;
        let inside = |g: &Game, j: usize| {
            seg_dist(g.units[j].pos, z.pos, z.to) <= z.r + radius(g.units[j].kind)
        };
        if z.single {
            // wraiths: strike the nearest visible enemy, heroes first
            let pick = |heroes: bool| {
                (0..self.units.len())
                    .filter(|&j| {
                        (j < 10) == heroes
                            && self.targetable(j, team)
                            && !self.hidden(j, team)
                            && !is_struct(self.units[j].kind)
                            && inside(self, j)
                    })
                    .min_by(|&a, &b| {
                        self.units[a]
                            .pos
                            .distance(z.pos)
                            .total_cmp(&self.units[b].pos.distance(z.pos))
                    })
            };
            if let Some(j) = pick(true).or_else(|| pick(false)) {
                let at = self.units[j].pos;
                self.damage(z.src, j, z.dmg, true);
                self.fx(z.pos, at, 0., team, 0.3, 19);
            }
            return;
        }
        if z.dmg > 0. || z.slow > 0. || z.amp > 0. {
            for j in self.enemies_where(team, |g, j| !is_struct(g.units[j].kind) && inside(g, j)) {
                if z.dmg > 0. {
                    self.damage(z.src, j, z.dmg, true);
                }
                if z.slow > 0. && self.alive(j) {
                    self.slow(j, z.period + 0.3, z.slow);
                }
                if z.amp > 0. && self.alive(j) {
                    let e = &mut self.inner.ex[j];
                    if e.frail <= 0. {
                        e.frail_amp = 0.;
                    }
                    e.frail_amp = e.frail_amp.max(z.amp);
                    e.frail = e.frail.max(z.period + 0.3);
                }
            }
        }
        if z.heal > 0. {
            for j in 0..self.units.len() {
                let u = &self.units[j];
                if u.team == team
                    && u.hp > 0.
                    && (j < 10 || self.inner.ex[j].owner.is_some())
                    && inside(self, j)
                {
                    self.heal(j, z.heal);
                }
            }
        }
    }

    /// Tick damage over time.
    fn tick_dots(&mut self, dt: f32) {
        let mut dots = std::mem::take(&mut self.inner.dots);
        for d in dots.iter_mut() {
            if !self.valid((d.tgt, d.tgt_id)) || self.winner.is_some() {
                d.left = 0.;
                continue;
            }
            d.left -= dt;
            d.tick -= dt;
            if d.tick <= 1e-4 {
                d.tick += 0.5;
                let ctx = self.inner.spell_ctx.replace((d.src, d.slot));
                self.damage(d.src, d.tgt, 0.5 * d.dps, true);
                self.inner.spell_ctx = ctx;
            }
        }
        dots.retain(|d| d.left > 1e-3);
        dots.append(&mut self.inner.dots);
        self.inner.dots = dots;
    }

    /// Flights, knockback displacement, Deathmark steps and summon expiry.
    fn tick_effects(&mut self, dt: f32) {
        let mut bound = vec![];
        let mut landed = vec![];
        for i in 0..self.units.len() {
            if !self.alive(i) {
                continue;
            }
            let e = &mut self.inner.ex[i];
            if e.aloft > 0. {
                // gliding: straight at the landing, arriving as the flight ends
                let left = e.aloft;
                e.aloft = (left - dt).max(0.);
                let to = e.aloft_to;
                let u = &mut self.units[i];
                if let Some(f) = (to - u.pos).try_normalize() {
                    u.facing = f;
                }
                u.pos += (to - u.pos) * (dt / left).min(1.);
                if e.aloft <= 0. {
                    landed.push(i);
                }
                continue;
            }
            if e.knock_t > 0. {
                let step = dt.min(e.knock_t);
                e.knock_t -= dt;
                let v = e.knock * step;
                let from = self.units[i].pos;
                let to = (from + v).clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
                let to = self.wall_block(i, from, to);
                self.units[i].pos = nav::grid().slide(from, to);
            }
            let e = &mut self.inner.ex[i];
            if e.mark > 0. {
                e.mark -= dt;
                e.mark_cd -= dt;
                if e.mark <= 0. {
                    e.mark = 0.;
                } else {
                    bound.push(i);
                }
            }
            if (e.owner.is_some() || self.units[i].kind == Kind::Ward) && self.time >= e.expire {
                self.unsummon(i);
            }
        }
        for i in landed {
            self.skyfall_land(i);
            if self.winner.is_some() {
                return;
            }
        }
        for j in bound {
            self.bind_step(j);
            if self.winner.is_some() {
                return;
            }
        }
    }

    /// A flight ends: the hero comes down at `aloft_to`, hurting and stunning the
    /// enemies around it.
    fn skyfall_land(&mut self, i: usize) {
        let e = &self.inner.ex[i];
        let (to, dmg, stun) = (e.aloft_to, e.aloft_dmg, e.aloft_stun);
        let from = self.units[i].pos;
        let at = nav::grid().nearest_open(to);
        let buffered = if self.is_human(i) {
            match e.order {
                Order::Move(_) | Order::AttackMove(_) => Some(e.order),
                _ => None,
            }
        } else {
            None
        };
        // like a blink, the landing ends whatever she was doing before she took wing
        self.relocate(i, at, true);
        if let Some(order) = buffered {
            let p = match order {
                Order::Move(p) | Order::AttackMove(p) => p,
                _ => unreachable!(),
            };
            let p = self.ground(at, p);
            let e = &mut self.inner.ex[i];
            e.order = match order {
                Order::Move(_) => Order::Move(p),
                _ => Order::AttackMove(p),
            };
            e.target = None;
            e.chase_last = None;
            e.plan = Plan::default();
        }
        let team = self.units[i].team;
        for j in self.aoe_targets(team, at, SKYFALL_RADIUS) {
            self.damage(i, j, dmg, true);
            if self.alive(j) {
                self.stun(j, stun);
            }
        }
        self.fx(from, at, 30., team, 0.2, 21);
        self.fx(at, at, SKYFALL_RADIUS, team, 0.5, 18);
        self.cue(at, Cue::SpellImpact { src: i, slot: 3 });
    }

    /// Deathmark: when the bound hero strays past the leash, Mortessa steps behind
    /// it and strikes (while she can move and has steps left). The bind snaps
    /// when she dies, it gets out of her side's sight, or it gets too far away.
    fn bind_step(&mut self, j: usize) {
        let s = self.inner.ex[j].mark_src;
        let team = self.units[s].team;
        let d = self.units[s].pos.distance(self.units[j].pos);
        if !self.alive(s) || d > BIND_BREAK || self.hidden(j, team) {
            self.inner.ex[j].mark = 0.;
            return;
        }
        let (e, x) = (&self.inner.ex[j], &self.inner.ex[s]);
        let held = x.stun > 0.
            || x.root > 0.
            || x.knock_t > 0.
            || x.channel > 0.
            || x.casting.is_some()
            || x.aloft > 0.
            || e.aloft > 0.;
        if d <= BIND_LEASH || e.mark_steps == 0 || e.mark_cd > 0. || held {
            return;
        }
        let facing = self.units[s].facing;
        self.units[s].facing = self.step_behind(s, j, facing);
        let e = &mut self.inner.ex[j];
        e.mark_steps -= 1;
        e.mark_cd = BIND_STEP_CD;
        let dmg = e.mark_base;
        let p = self.units[j].pos;
        self.fx(p, p, 0., team, 0.4, 15);
        self.cue(p, Cue::SpellImpact { src: s, slot: 3 });
        // a step's strike is Deathmark's, so its damage talent counts
        let ctx = self.inner.spell_ctx.replace((s, 3));
        self.damage(s, j, dmg, true);
        self.inner.spell_ctx = ctx;
        self.attack_on(s, j);
    }

    fn disjoint(&mut self, i: usize) {
        let id = self.units[i].id;
        self.inner
            .projectiles
            .retain(|p| !(p.tgt == i && p.tgt_id == id));
        self.inner.missiles.retain(|m| m.tgt != Some((i, id)));
    }

    /// Hero `i` blinked, dashed or stepped to `to`. Its walking plan is stale. With
    /// `drop_order`, the order it had ends too: a move, a chase or a cast it was
    /// walking into range for all aim at the place it just left, and carrying on
    /// would walk an escaping hero straight back. The player then idles calmly
    /// (`Ex::calm`: no chasing until the next order); a bot holds until its next
    /// think picks a fresh order from where it stands.
    fn relocate(&mut self, i: usize, to: Vec2, drop_order: bool) {
        // being moved breaks a teleport under way
        if self.inner.ex[i].tp.is_some() {
            self.break_channel(i);
        }
        self.units[i].pos = to;
        let rest = self.rest_order(i);
        let player = self.is_human(i);
        let e = &mut self.inner.ex[i];
        e.plan = Plan::default();
        if drop_order {
            e.order = rest;
            e.target = None;
            e.calm = player;
        }
    }

    /// Blink `i` to just behind `tgt` (as seen from where `i` stood, or along
    /// `dir` if on top of it); returns the way `i` then faces.
    fn step_behind(&mut self, i: usize, tgt: usize, dir: Vec2) -> Vec2 {
        let (pos, tp, team) = (self.units[i].pos, self.units[tgt].pos, self.units[i].team);
        let away = (tp - pos).try_normalize().unwrap_or(dir);
        let gap = radius(self.units[tgt].kind) + 20.;
        let to = (tp + away * gap).clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
        // never past the spot behind it: blocked ground there lands nearer
        let to = landing(pos, to, pos.distance(to));
        // the strike that follows sets the attack order (see `attack_on`)
        self.relocate(i, to, false);
        self.fx(pos, pos, 50., team, 0.4, 14);
        self.fx(pos, to, 30., team, 0.25, 21);
        -away
    }

    /// Order `i` to keep attacking `tgt` if it still stands.
    fn attack_on(&mut self, i: usize, tgt: usize) {
        if self.alive(tgt) {
            let tag = self.tag(tgt);
            self.inner.ex[i].order = Order::Attack(tag.0, tag.1);
            self.inner.ex[i].target = Some(tag);
        }
    }

    // ---------------------------------------------------------------- combat

    /// Log a blow on hero `tgt` for its death recap (unit 0's in `hits`, another
    /// human seat's in `seat_hits`).
    fn record_hit(&mut self, tgt: usize, source: &'static str, amount: f32, origin: Vec2) {
        if amount <= 0. {
            return;
        }
        let now = self.time;
        let log = if tgt == 0 {
            &mut self.inner.hits
        } else {
            &mut self.inner.seat_hits[tgt.min(9)]
        };
        log.retain(|hit| now - hit.time <= 8.);
        log.push(Hit {
            time: now,
            source,
            amount,
            origin,
        });
    }

    /// Apply damage, returns damage actually dealt to health/shield. Abilities only
    /// hurt enemies; basic attacks may also hit a deniable ally.
    pub fn damage(&mut self, src: usize, tgt: usize, amt: f32, ability: bool) -> f32 {
        // a ward takes one hit per attack, from heroes only
        if self.units[tgt].kind == Kind::Ward {
            if ability || !self.dewards(src, tgt) {
                return 0.;
            }
            self.units[tgt].hp -= 1.;
            if self.units[tgt].hp <= 0. {
                self.units[tgt].hp = 0.;
                self.on_death(tgt, src);
            }
            return 1.;
        }
        let st = self.units[src].team;
        let enemy = self.targetable(tgt, st);
        if !enemy && (ability || !self.deniable(src, tgt)) {
            return 0.;
        }
        let sk = self.units[src].kind;
        let tk = self.units[tgt].kind;
        let tt = self.units[tgt].team;
        let mut a = amt;
        if is_struct(tk) {
            if ability {
                a *= 0.5;
            }
            if is_minion(sk) && self.inner.ex[src].owner.is_none() {
                // fortified: lane creeps chip at structures, heroes take them down
                a *= CREEP_SIEGE;
                // late creeps wear structures down so stalled games still end
                if self.time > STALL_TIME {
                    a *= 1. + (self.time - STALL_TIME) / 120.;
                }
            }
            if enemy && self.time - self.inner.tower_alarm[tt] >= TOWER_ALARM_PERIOD {
                self.inner.tower_alarm[tt] = self.time;
                let at = self.units[tgt].pos;
                self.cue(at, Cue::TowerUnderAttack { team: tt });
            }
        }
        // Demolish: the Spirit Bear's claws tear at buildings
        if is_struct(tk)
            && !ability
            && self.inner.ex[src].summon_kind == Some(SummonKind::SpiritBear)
        {
            a *= 1. + DEMOLISH;
        }
        if let Kind::Hero(h) = tk {
            a *= hero_base(h).taken;
        }
        // a raging berserker shrugs off a fifth of every hit
        if self.inner.ex[tgt].rage > 0. {
            a *= 0.8;
        }
        // armour (items, structures' auras, and Craggy Exterior) blunts basic attacks
        let armor = self.armor(tgt);
        if !ability {
            a *= if armor >= 0. {
                1. - 0.06 * armor / (1. + 0.06 * armor)
            } else {
                1. + 0.06 * -armor / (1. + 0.06 * -armor)
            };
        } else if enemy {
            a *= 1. - self.inner.ex[tgt].aura.ally_spell_resist.clamp(0., 0.9);
        }
        // A shot from outside the pit cannot start or sustain a fight by itself.
        // Recheck the tank at impact, including death, invisibility and retreat.
        if tk == Kind::Boss
            && !self.neutral_can_hit(tgt, self.tag(src))
            && self.neutral_target(tgt).is_none()
        {
            if src < 10 {
                // for that player's screen only: nobody else learns who is at the pit
                self.inner.pit_blocked[src] = self.time;
            }
            return 0.;
        }
        // Tharvok's hide: thick armour that grows with the clock, and spells blunted
        if tk == Kind::Boss {
            if ability {
                a *= BOSS_SPELL_TAKEN;
            } else {
                let armor = self.boss_armor();
                a *= 1. - 0.06 * armor / (1. + 0.06 * armor);
            }
        }
        // the Gloamwell's Favor: the heroes' spells hit harder
        let dealer = if src < 10 {
            Some(src)
        } else {
            self.inner.ex[src].owner
        };
        if ability && dealer.is_some() && st < 2 && self.inner.shrine.favor[st] > 0. {
            a *= 1. + FAVOR_DAMAGE;
        }
        // a talent that strengthens the ability being resolved
        if ability {
            if let Some((c, slot)) = self.inner.spell_ctx.filter(|c| c.0 == src) {
                a *= 1. + self.talent_spell_damage(c, slot);
            }
        }
        // Deathmark: the binder's attacks bite deeper
        let e = &self.inner.ex[tgt];
        if !ability && e.mark > 0. && e.mark_src == src {
            a *= 1. + e.mark_amp;
        }
        // Refraction: everything hurts more inside the prism field
        if e.frail > 0. {
            a *= 1. + e.frail_amp;
        }
        // a Ravenous Sickle's Frenzy leaves its wielder open
        if e.ravage > 0. {
            a *= 1. + FRENZY.3;
        }
        if tgt == 0 && self.inner.practice {
            a *= 0.60;
        }
        // Twinlight Mirror: an enemy hero's spell hurts less and half of it
        // rebounds on the caster
        let mut rebound = None;
        if ability && enemy && tgt < 10 && self.inner.ex[tgt].mirror > 0. && !self.inner.rebound {
            if let Some(h) = dealer {
                let (_, cut, share) = TWINLIGHT;
                rebound = Some((h, a * share));
                a *= 1. - cut;
            }
        }
        // Gravekeeper's Cloak: stone layers turn an enemy hero's hits aside
        if enemy && dealer.is_some() {
            a = self.cloak(tgt, a);
        }
        // Stoneshell: every hit is blocked down
        let e = &self.inner.ex[tgt];
        if e.block_t > 0. && enemy {
            a = (a - e.block).max(0.);
        }
        // enemy hero and tower damage ends a flask or a tea
        if tgt < 10 && enemy && a > 0. && (dealer.is_some() || is_struct(sk)) {
            let e = &mut self.inner.ex[tgt];
            e.flask = 0.;
            e.tea = 0.;
        }
        if dealer.is_some() && tgt < 10 && enemy {
            self.inner.hero_dmg_taken[tt][ability as usize] += a;
        }
        let dealt = a;
        let e = &mut self.inner.ex[tgt];
        if e.shield > 0. {
            let s = e.shield.min(a);
            e.shield -= s;
            a -= s;
        }
        if tgt < 10 && enemy && dealer.is_some() && a > 0. {
            self.inner.ex[tgt].blink_lock = BLINK_LOCK;
        }
        if tgt == 0 || (tgt < 10 && self.is_human(tgt)) {
            let summoned = self.inner.ex[src].owner.is_some();
            let source = match sk {
                Kind::Hero(h) => HEROES[h],
                Kind::Melee if summoned => "Treant",
                Kind::Melee => "Melee creeps",
                Kind::Ranged => "Ranged creeps",
                Kind::Tower => "Tower",
                Kind::Core => "Core",
                Kind::Ward => "Watchlight",
                Kind::Neutral(n) => NEUTRALS[n % NEUTRALS.len()].name,
                Kind::Boss => "Tharvok",
                Kind::Courier => "Courier",
            };
            self.record_hit(tgt, source, a.min(self.units[tgt].hp), self.units[src].pos);
        }
        self.units[tgt].hp -= a;
        // Hallowed Grave: the blow lands, but the hero holds on at 1 health
        if tgt < 10 && self.inner.ex[tgt].grave > 0. && self.units[tgt].hp < 1. {
            self.units[tgt].hp = 1.;
        }
        let now = self.time;
        if a > 0. && src != tgt {
            self.inner.ex[tgt].hurt_at = now;
            if enemy && (dealer.is_some() || is_struct(sk)) {
                self.inner.ex[tgt].struck_at = now;
            }
            if tgt < 10 && enemy {
                self.gather_souls(tgt, a);
            }
            // a Deep Pearl's heal breaks on any hurt
            if tgt < 10 && self.inner.ex[tgt].pearl_t > 0. {
                self.inner.ex[tgt].pearl_t = 0.;
                let at = self.units[tgt].pos;
                self.cue(at, Cue::PearlBreak { unit: tgt });
            }
        }
        // the jungle answers whoever strikes it
        if is_neutral(tk) && self.units[tgt].hp > 0. {
            self.provoke(tgt, src);
        }
        // summons fight for their owner: damage and kill credit go to the hero
        let hero = if src < 10 {
            Some(src)
        } else {
            self.inner.ex[src].owner
        };
        if let Some(h) = hero.filter(|_| enemy) {
            self.inner.dealt[h] += dealt;
            self.inner.ex[tgt].dmg_by[h] = now;
            self.inner.ex[tgt].assist_by[h] = now;
        }
        if self.units[tgt].hp <= 0. {
            self.units[tgt].hp = 0.;
            self.on_death(tgt, src);
        }
        if let Some((h, back)) = rebound {
            if self.alive(h) && self.winner.is_none() {
                let (from, to) = (self.units[tgt].pos, self.units[h].pos);
                self.fx(from, to, 0., tt, 0.3, 19);
                self.inner.rebound = true;
                self.damage(tgt, h, back, true);
                self.inner.rebound = false;
            }
        }
        dealt
    }

    fn give_xp(&mut self, i: usize, xp: f32) {
        if self.units[i].level >= MAX_LEVEL {
            return;
        }
        self.inner.ex[i].xp += xp;
        while self.units[i].level < MAX_LEVEL
            && self.inner.ex[i].xp >= Self::xp_needed(self.units[i].level)
        {
            self.inner.ex[i].xp -= Self::xp_needed(self.units[i].level);
            self.units[i].level += 1;
            self.level_reward(i);
            self.recompute(i);
            let at = self.units[i].pos;
            self.cue(at, Cue::LevelUp { unit: i });
        }
    }

    fn share_xp(&mut self, team: usize, at: Vec2, r: f32, total: f32) {
        let near: Vec<usize> = (0..10)
            .filter(|&j| {
                self.units[j].team == team && self.alive(j) && self.units[j].pos.distance(at) <= r
            })
            .collect();
        if near.is_empty() {
            return;
        }
        let each = total * (1. + 0.25 * (near.len() as f32 - 1.)) / near.len() as f32;
        for j in near {
            self.give_xp(j, each);
        }
    }

    fn bounty(&mut self, k: usize, gold: usize) {
        self.earn(k, gold);
        let at = self.units[k].pos;
        self.cue(at, Cue::Bounty { src: k, gold });
    }

    fn on_death(&mut self, v: usize, killer: usize) {
        // the Spirit Bear's and the Familiars' kills are their master's (gold, last hits)
        let killer = self.micro_killer(killer);
        let vp = self.units[v].pos;
        let vt = self.units[v].team;
        // a hero holding the Tide Ember doesn't die: it rises where it fell
        if v < 10 && self.inner.ex[v].ember > self.time {
            self.ember_save(v, killer);
            return;
        }
        self.fx(vp, vp, radius(self.units[v].kind) * 2., vt, 0.8, 6);
        self.inner.ex[v].swing = None;
        self.cue(vp, Cue::Death { unit: v, killer });
        if is_neutral(self.units[v].kind) {
            self.neutral_death(v, killer);
            return;
        }
        let et = 1 - vt;
        let now = self.time;
        let hero_killer = killer < 10 && self.units[killer].team == et;
        let denied = killer < 10 && killer != v && self.units[killer].team == vt;
        // most recent enemy hero who hurt the victim gets credit if a non-hero lands the blow
        let credit = if hero_killer {
            Some(killer)
        } else {
            (0..10)
                .filter(|&j| {
                    self.units[j].team == et
                        && now - self.inner.ex[v].dmg_by[j] < 10.
                        && self.inner.ex[v].dmg_by[j] > 0.
                })
                .max_by(|&a, &b| self.inner.ex[v].dmg_by[a].total_cmp(&self.inner.ex[v].dmg_by[b]))
        };
        if denied {
            self.inner.ex[killer].denies += 1;
            self.cue(
                vp,
                Cue::Deny {
                    src: killer,
                    victim: v,
                },
            );
        }
        match self.units[v].kind {
            Kind::Hero(_) => {
                // a hero the jungle killed with no enemy hero near gives nobody a kill
                let jungle = self.units[killer].team == NEUTRAL && credit.is_none();
                self.hero_death(v, credit);
                if jungle {
                    self.score[et] -= 1;
                }
            }
            Kind::Ward => {
                if hero_killer {
                    self.inner.wards_broken[vt] += 1;
                    self.bounty(killer, WARD_BOUNTY);
                }
            }
            Kind::Melee | Kind::Ranged if self.inner.ex[v].owner.is_some() => {
                let bounty = match self.inner.ex[v].summon_kind {
                    Some(SummonKind::SpiritBear) => BEAR_BOUNTY,
                    Some(SummonKind::Familiar) => FAMILIAR_BOUNTY,
                    _ => 25,
                };
                if hero_killer {
                    self.bounty(killer, bounty);
                }
                self.share_xp(et, vp, 1000., 40.);
                self.summon_died(v);
            }
            Kind::Melee | Kind::Ranged => {
                if hero_killer {
                    let gold = if self.units[v].kind == Kind::Melee {
                        22
                    } else {
                        32
                    };
                    self.bounty(killer, gold);
                    self.units[killer].cs += 1;
                    self.whet(killer, EDGE_CREEP);
                }
                // a denied creep gives the enemy half experience and no gold; one
                // the jungle killed (a pull) gives the enemy nothing
                if self.units[killer].team != NEUTRAL {
                    self.share_xp(et, vp, 1000., if denied { 31. } else { 62. });
                }
            }
            Kind::Tower => {
                if self.inner.ex[v].wp == 0 {
                    self.inner.fortify_cd[vt] = 0.;
                }
                self.cue(vp, Cue::TowerFall { team: vt });
                if denied {
                    self.share_xp(et, vp, 1400., 110.);
                    self.log(format!("{} denied a tower", ["Dawn", "Dusk"][vt]));
                } else {
                    for j in 0..10 {
                        if self.units[j].team == et {
                            let last_hit = if hero_killer && j == killer { 90 } else { 0 };
                            self.bounty(j, 160 + last_hit);
                        }
                    }
                    self.share_xp(et, vp, 1400., 220.);
                    self.log(format!("{} destroyed a tower", ["Dawn", "Dusk"][et]));
                }
            }
            Kind::Neutral(_) | Kind::Boss => {}
            Kind::Courier => self.courier_died(v, killer),
            Kind::Core => {
                self.winner = Some(et);
                self.inner.projectiles.clear();
                self.cue(vp, Cue::Victory { team: et });
                self.log(format!("{} wins!", ["Dawn", "Dusk"][et]));
            }
        }
    }

    fn team_net_worth(&self, team: usize) -> usize {
        (0..10)
            .filter(|&i| self.units[i].team == team)
            .map(|i| self.units[i].gold + self.worth(i))
            .sum()
    }

    fn hero_death(&mut self, v: usize, credit: Option<usize>) {
        let vp = self.units[v].pos;
        let vt = self.units[v].team;
        let et = 1 - vt;
        let now = self.time;
        let lvl = self.units[v].level;
        let streak = self.inner.ex[v].streak;
        // A trailing team earns a bounded comeback bounty for killing into a
        // clear net-worth lead. Read both totals before death costs and grants.
        let (killer_comeback, assist_comeback) = if credit.is_some() {
            let victim_nw = self.team_net_worth(vt);
            let killer_nw = self.team_net_worth(et);
            if victim_nw > killer_nw + 1000 {
                let deficit = victim_nw - killer_nw - 1000;
                ((deficit / 15).min(400), (deficit / 30).min(180))
            } else {
                (0, 0)
            }
        } else {
            (0, 0)
        };
        // Duel: the killer was locked in a duel with this hero (read before the
        // death clears the taunts)
        let locked = |g: &Game, a: usize, b: usize| {
            g.inner.ex[a].taunt_sec > 0. && g.inner.ex[a].taunt_target.is_some_and(|t| t.0 == b)
        };
        let duel_won = credit
            .filter(|&k| locked(self, k, v) && locked(self, v, k) && self.hero_kind(k) == Some(11));
        // Whetted Edge: a death dulls the glaive
        self.inner.ex[v].edge = (self.inner.ex[v].edge * EDGE_KEPT).floor();
        if v < 10 {
            let e = &mut self.inner.ex[v];
            if e.disables > 0 && now - e.disabled_t <= CC_DEATH_WINDOW {
                e.cc_deaths += 1;
            }
        }
        let u = &mut self.units[v];
        u.deaths += 1;
        // the clock term makes a won fight worth more siege time as the game goes on,
        // and past `LATE_RESPAWN` (35 minutes) a lost fight costs much longer, so late
        // games close out
        // past level 15 each level adds half as much, and the level and clock terms
        // together never pass `RESPAWN_CAP`
        let level_term = if lvl <= 15 {
            1.6 * lvl as f32
        } else {
            24. + 0.8 * (lvl - 15) as f32
        };
        u.respawn =
            (5. + level_term + now / 60.).min(RESPAWN_CAP) + ((now - LATE_RESPAWN) / 5.).max(0.);
        let cut = self.talent_respawn(v);
        let u = &mut self.units[v];
        u.respawn = (u.respawn - cut).max(3.);
        // dying costs unreliable gold
        let lost = u.gold.min(30 * lvl);
        u.gold -= lost;
        self.inner.purse[v].ledger.lost += lost;
        let e = &mut self.inner.ex[v];
        e.order = Order::Idle;
        e.target = None;
        e.retreat = false;
        e.streak = 0;
        e.multi = 0;
        self.clear_status(v);
        // each death brings a Lodestar Scroll for the way back
        self.grant_scroll(v);
        self.score[et] += 1;
        if let Some(k) = credit {
            let kp = self.units[k].pos;
            self.units[k].kills += 1;
            let first = !self.inner.first_blood;
            self.inner.first_blood = true;
            // ending a streak pays extra
            let shutdown = if streak >= 3 {
                (60 * (streak - 2)).min(480)
            } else {
                0
            };
            let gold = 200 + 14 * lvl + shutdown + if first { 150 } else { 0 } + killer_comeback;
            if first {
                self.cue(kp, Cue::FirstBlood { killer: k });
            }
            self.bounty(k, gold);
            let e = &mut self.inner.ex[k];
            e.streak += 1;
            e.multi = if e.multi > 0 && now - e.last_kill <= MULTI_KILL_WINDOW {
                e.multi + 1
            } else {
                1
            };
            e.last_kill = now;
            let (multi, streak_k) = (e.multi, e.streak);
            if multi >= 2 {
                self.cue(
                    kp,
                    Cue::MultiKill {
                        killer: k,
                        n: multi.min(5),
                    },
                );
            }
            if streak_k >= 3 {
                self.cue(
                    kp,
                    Cue::Streak {
                        killer: k,
                        n: streak_k.min(10),
                    },
                );
            }
            let kn = HEROES[self.hero_kind(k).unwrap_or(0)];
            let vn = HEROES[self.hero_kind(v).unwrap_or(0)];
            self.log(format!(
                "{kn} ({}) slew {vn} ({})",
                ["Dawn", "Dusk"][et],
                ["Dawn", "Dusk"][vt]
            ));
        } else {
            self.log(format!(
                "{} ({}) fell",
                HEROES[self.hero_kind(v).unwrap_or(0)],
                ["Dawn", "Dusk"][vt]
            ));
        }
        if streak >= 3 {
            self.cue(
                vp,
                Cue::StreakBroken {
                    victim: v,
                    n: streak.min(10),
                },
            );
        }
        let assisters = (0..10)
            .filter(|&j| {
                Some(j) != credit
                    && self.units[j].team == et
                    && self.inner.ex[v].dmg_by[j] > 0.
                    && now - self.inner.ex[v].dmg_by[j] < 10.
            })
            .count();
        let assist_share = assist_comeback / assisters.max(1);
        for j in 0..10 {
            if Some(j) != credit
                && self.units[j].team == et
                && self.inner.ex[v].dmg_by[j] > 0.
                && now - self.inner.ex[v].dmg_by[j] < 10.
            {
                self.bounty(j, 65 + assist_share);
            }
        }
        for j in 0..10 {
            let t = self.inner.ex[v].assist_by[j];
            if Some(j) != credit && self.units[j].team == et && t > 0. && now - t < ASSIST_WINDOW {
                self.inner.ex[j].assists += 1;
                self.whet(j, EDGE_HERO);
            }
        }
        if let Some(k) = credit {
            self.whet(k, EDGE_HERO);
            // Duel: a duellist who fells the hero locked in a duel with him
            // whets his glaive further, and is free at once
            if duel_won == Some(k) {
                self.whet(k, DUEL_NOTCHES);
                let e = &mut self.inner.ex[k];
                e.taunt_sec = 0.;
                e.taunt_target = None;
                let at = self.units[k].pos;
                self.fx(at, at, 80., self.units[k].team, 0.8, 4);
                self.cue(at, Cue::SpellImpact { src: k, slot: 3 });
            }
        }
        self.share_xp(et, vp, 1200., 140. + 45. * lvl as f32);
        self.inner.ex[v].dmg_by = [0.; 10];
        self.inner.ex[v].assist_by = [0.; 10];
    }

    fn move_to(&mut self, i: usize, p: Vec2, dt: f32) {
        self.walk(i, p, 0., dt);
    }

    /// Unit `i` walks on its way to within `reach` of `p` (to `p` itself for 0).
    fn walk(&mut self, i: usize, p: Vec2, reach: f32, dt: f32) {
        let e = &self.inner.ex[i];
        if e.stun > 0. || e.root > 0. || e.channel > 0. {
            return;
        }
        let s = self.speed(i) * dt;
        let pos = self.units[i].pos;
        if self.flies(i) {
            // Familiars fly straight over trees and cliffs
            let d = p - pos;
            let len = d.length();
            if len > reach.max(1e-3) {
                let n = d / len;
                let to = (pos + n * (len - reach).min(s))
                    .clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
                let u = &mut self.units[i];
                u.pos = to;
                u.facing = n;
            }
            return;
        }
        let p = self.waypoint(i, p, reach);
        let d = p - pos;
        let len = d.length();
        if len < 1e-3 {
            return;
        }
        let n = self.steer(i, pos, p, d / len);
        let to = (pos + n * len.min(s)).clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
        let to = self.wall_block(i, pos, to);
        let u = &mut self.units[i];
        u.pos = nav::grid().slide(pos, to);
        u.facing = n;
    }

    /// Where unit `i` stepping from `from` toward `to` may go with glass walls in
    /// the way. A wall (`Zone::wall`) of the other team is a capsule unit `i`'s
    /// body can't enter: a step into it stops at its face on the side `from` is
    /// on (a step along it slides), round its ends it is pushed straight out.
    /// Steps are a few units a tick, far less than a wall is thick, so nothing
    /// tunnels through. Tharvok, who shrugs off roots and shoves, walks through glass.
    fn wall_block(&self, i: usize, from: Vec2, to: Vec2) -> Vec2 {
        let team = self.units[i].team;
        let k = self.units[i].kind;
        if is_struct(k)
            || k == Kind::Boss
            || !self.inner.zones.iter().any(|z| z.wall && z.team != team)
        {
            return to;
        }
        let ru = body(self.units[i].kind).0;
        let mut to = to;
        // twice: stepping out of one side of the cage may step into its neighbour
        for _ in 0..2 {
            for z in self.inner.zones.iter().filter(|z| z.wall && z.team != team) {
                let reach = z.r + ru;
                let c = seg_closest(to, z.pos, z.to);
                if to.distance(c) >= reach {
                    continue;
                }
                let along = z.to - z.pos;
                let n = along.perp().try_normalize().unwrap_or(Vec2::X);
                let side = if (from - z.pos).dot(n) >= 0. { 1. } else { -1. };
                let end = c.distance(z.pos) < 0.5 || c.distance(z.to) < 0.5;
                to = if end {
                    c + (to - c).try_normalize().unwrap_or(n * side) * reach
                } else {
                    c + n * side * reach
                };
            }
        }
        to.clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.))
    }

    /// Glass walls: anyone of the other team left inside one (it rose under
    /// them, or a blink or leap ended there) steps out to the nearer side.
    fn wall_eject(&mut self) {
        if !self.inner.zones.iter().any(|z| z.wall) {
            return;
        }
        let grid = nav::grid();
        for i in 0..self.units.len() {
            if !self.alive(i)
                || is_struct(self.units[i].kind)
                || self.units[i].kind == Kind::Ward
                || self.inner.ex[i].aloft > 0.
            {
                continue;
            }
            let p = self.units[i].pos;
            let to = self.wall_block(i, p, p);
            if to != p {
                self.units[i].pos = grid.nearest_open(to);
            }
        }
    }

    /// The point unit `i` should head for on its way to (within `reach` of) `p`. Plans
    /// are keyed to order/target transitions; corners are skipped only with a clear next
    /// segment, and stalled movement gets a cooldown-gated fresh plan.
    fn waypoint(&mut self, i: usize, p: Vec2, reach: f32) -> Vec2 {
        let grid = nav::grid();
        let pos = self.units[i].pos;
        let now = self.time;
        let e = &self.inner.ex[i];
        let human = self.is_human(i);
        let key = match e.order {
            Order::Move(_) => (1, 0, 0),
            Order::Attack(t, id) => (2, t, id),
            Order::AttackMove(_) => {
                let t = e.target.unwrap_or((0, 0));
                (3, t.0, t.1)
            }
            Order::Cast { slot, tgt, .. } => {
                let t = tgt.unwrap_or((0, 0));
                (4, slot, t.0 ^ (t.1 << 1))
            }
            Order::Pick(id) => (5, id, 0),
            Order::Plant(_) => (6, 0, 0),
            _ => (0, 0, 0),
        };
        let plan = &e.plan;
        let drift = plan.goal.distance(p);
        let sample_due = plan.made && now - plan.progress_at >= 0.5;
        let mobile =
            e.stun <= 0. && e.root <= 0. && e.channel <= 0. && e.casting.is_none() && e.aloft <= 0.;
        let stuck = sample_due
            && mobile
            && pos.distance(p) > reach + 6.
            && pos.distance(plan.progress_pos) < 3.
            && now >= plan.replan_after;
        if !plan.made
            || now - plan.at >= 1.
            || drift > 40f32.max(0.2 * pos.distance(p))
            || plan.reach != reach
            || plan.key != key
            || stuck
            || plan
                .corners
                .first()
                .is_some_and(|&c| !grid.line_clear(pos, c))
            || (plan.corners.is_empty() && !grid.line_clear(pos, plan.target))
            || (plan.corners.is_empty()
                && plan.goal != p
                && matches!(e.order, Order::Attack(..))
                && !grid.line_clear(
                    pos,
                    if human {
                        grid.reachable_goal(pos, p)
                    } else {
                        grid.reachable_bot_goal(pos, p)
                    },
                ))
        {
            let target = if human {
                grid.reachable_goal(pos, p)
            } else {
                grid.reachable_bot_goal(pos, p)
            };
            let corners = if grid.line_clear(pos, target) {
                vec![]
            } else {
                grid.path_within(pos, target, reach)
            };
            self.inner.ex[i].plan = Plan {
                goal: p,
                reach,
                target,
                at: now,
                corners,
                made: true,
                key,
                progress_pos: pos,
                progress_at: now,
                replan_after: if stuck { now + 0.75 } else { plan.replan_after },
            };
        } else if sample_due {
            let plan = &mut self.inner.ex[i].plan;
            plan.progress_pos = pos;
            plan.progress_at = now;
        }
        let plan = &mut self.inner.ex[i].plan;
        while plan.corners.len() > 1
            && pos.distance(plan.corners[0]) < 12.
            && grid.line_clear(pos, plan.corners[1])
        {
            plan.corners.remove(0);
        }
        while plan.corners.len() > 1 && grid.line_clear(pos, plan.corners[1]) {
            plan.corners.remove(0);
        }
        match plan.corners.first() {
            Some(&c) if plan.corners.len() > 1 || pos.distance(c) >= 12. => c,
            _ if grid.walkable(p) => p,
            _ => plan.target,
        }
    }

    /// Walking direction for unit `i` at `pos` heading `n` towards `p`: straight on,
    /// or along the tangent of the nearest structure body in the way, so units walk
    /// round towers and cores instead of grinding into them. A goal inside a body is
    /// left alone (the unit stops at its face).
    fn steer(&self, i: usize, pos: Vec2, p: Vec2, n: Vec2) -> Vec2 {
        const LOOK: f32 = 140.;
        // how far ahead a tangent round a structure must be open ground
        const STEER_PROBE: f32 = 40.;
        let ri = body(self.units[i].kind).0;
        let to_goal = pos.distance(p);
        let mut best: Option<(f32, Vec2)> = None;
        for s in STRUCT0..FIRST_MINION {
            if s == i || !self.alive(s) {
                continue;
            }
            let c = self.units[s].pos;
            let r = body(self.units[s].kind).0 + ri + 3.;
            let to_c = c - pos;
            let along = to_c.dot(n);
            let mut side = n.perp_dot(to_c);
            if along <= 0. || side.abs() >= r || p.distance(c) <= r {
                continue;
            }
            let entry = along - (r * r - side * side).sqrt();
            if entry > LOOK.min(to_goal) || best.is_some_and(|b| entry >= b.0) {
                continue;
            }
            if side.abs() < 1e-3 {
                side = if i % 2 == 0 { 1. } else { -1. };
            }
            let d = to_c.length().max(1e-3);
            let u = to_c / d;
            // pass on the side away from the centre: rotate the bearing by the
            // tangent angle (inside the body, walk straight along its face)
            let a = if d > r {
                crate::dmath::asin(r / d)
            } else {
                std::f32::consts::FRAC_PI_2
            };
            let mut dir = Vec2::from_angle(-crate::dmath::sign(side) * a).rotate(u);
            // Structures are not on the nav grid, so a path can run past a plinth
            // with rocks or a cliff on the near side: when that tangent is blocked
            // within a few steps, pass on the far side instead.
            let grid = nav::grid();
            if !grid.line_clear(pos, pos + dir * STEER_PROBE) {
                let other = Vec2::from_angle(crate::dmath::sign(side) * a).rotate(u);
                if grid.line_clear(pos, pos + other * STEER_PROBE) {
                    dir = other;
                }
            }
            best = Some((entry, dir));
        }
        best.map_or(n, |b| b.1)
    }

    /// Drop the attack in progress. A windup cancelled before its attack point
    /// refunds the attack cooldown (classic animation cancel); a backswing just ends.
    fn interrupt(&mut self, i: usize) {
        let e = &mut self.inner.ex[i];
        if let Some(s) = e.swing.take() {
            if !s.released {
                e.atk_cd = e.atk_cd.min(0.);
            }
        }
    }

    /// Drive a basic attack against `t`. Returns false when `t` is out of reach and
    /// the unit should close in; true while attacking (or rooted in a windup).
    fn attack(&mut self, i: usize, t: usize) -> bool {
        let tag = self.tag(t);
        let reach = self.attack_reach(i, t);
        let d = self.units[i].pos.distance(self.units[t].pos);
        if let Some(s) = self.inner.ex[i].swing {
            if s.tgt == tag {
                if !s.released || d <= reach {
                    return true;
                }
                // the target walked off during the backswing: give chase
                self.inner.ex[i].swing = None;
                return false;
            }
            self.interrupt(i);
        }
        if d > reach {
            return false;
        }
        if self.inner.ex[i].stun > 0. || self.inner.ex[i].hex > 0. {
            return true;
        }
        let (a, b) = (self.units[i].pos, self.units[t].pos);
        self.units[i].facing = (b - a).try_normalize().unwrap_or(vec2(1., 0.));
        if self.inner.ex[i].atk_cd <= 0. {
            self.inner.ex[i].atk_cd = self.period(i);
            self.inner.ex[i].swing = Some(Swing {
                t: 0.,
                tgt: tag,
                released: false,
            });
            self.cue(a, Cue::AttackStart { src: i });
            if i < 10 && t < 10 && self.units[t].team != self.units[i].team {
                self.draw_aggro(i);
            }
        }
        true
    }

    /// Hero `i` started a basic attack on an enemy hero: nearby enemy creeps switch
    /// to it for a moment and enemy towers in range lock onto it.
    fn draw_aggro(&mut self, i: usize) {
        let now = self.time;
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let tag = self.tag(i);
        self.inner.ex[i].hero_aggro = now;
        for c in FIRST_MINION..self.units.len() {
            // creeps and summons answer; wards and couriers have no blows
            if self.units[c].team != team
                && !is_neutral(self.units[c].kind)
                && !matches!(self.units[c].kind, Kind::Ward | Kind::Courier)
                && self.alive(c)
                && self.units[c].pos.distance(pos) <= CREEP_AGGRO_RANGE
            {
                if self.inner.ex[c].target != Some(tag) {
                    self.interrupt(c);
                }
                self.inner.ex[c].target = Some(tag);
                self.inner.ex[c].taunt = now + CREEP_AGGRO_TIME;
            }
        }
        for s in STRUCT0..FIRST_MINION {
            if self.units[s].team != team && self.alive(s) && self.edge(s, i) <= self.units[s].range
            {
                self.struct_target(s, Some(tag));
            }
        }
    }

    /// Advance unit `i`'s attack animation: release at the attack point, finish
    /// after the backswing. Stuns, deaths and invalid targets cancel the windup.
    fn tick_swing(&mut self, i: usize, dt: f32) {
        let Some(mut s) = self.inner.ex[i].swing else {
            return;
        };
        let (point, back) = self.swing_times(i);
        if !s.released
            && (self.inner.ex[i].stun > 0.
                || !self.valid(s.tgt)
                || !self.can_attack(i, s.tgt.0)
                || self.hidden(s.tgt.0, self.units[i].team)
                || self.units[i].pos.distance(self.units[s.tgt.0].pos)
                    > self.attack_reach(i, s.tgt.0) + RANGE_BUFFER)
        {
            self.interrupt(i);
            return;
        }
        s.t += dt;
        if !s.released && s.t >= point {
            s.released = true;
            self.inner.ex[i].swing = Some(s);
            self.release(i, s.tgt.0);
        }
        // the release may have ended the match or the swing
        if self.inner.ex[i].swing.is_none() {
            return;
        }
        self.inner.ex[i].swing = if s.t >= point + back { None } else { Some(s) };
    }

    /// Attack point reached: a fortified tower also shoots three nearby enemies.
    fn release(&mut self, i: usize, t: usize) {
        let fortified =
            self.units[i].kind == Kind::Tower && self.inner.fortify_left[self.units[i].team] > 0.;
        let extra = if fortified {
            let team = self.units[i].team;
            let mut targets: Vec<usize> = (0..self.units.len())
                .filter(|&j| {
                    j != t
                        && self.targetable(j, team)
                        && !self.hidden(j, team)
                        && self.tower_minds(team, j)
                        && self.units[i].pos.distance(self.units[j].pos) <= self.attack_reach(i, j)
                })
                .collect();
            targets.sort_by(|&a, &b| {
                self.units[i]
                    .pos
                    .distance(self.units[a].pos)
                    .total_cmp(&self.units[i].pos.distance(self.units[b].pos))
                    .then(a.cmp(&b))
            });
            targets.truncate(3);
            targets
        } else {
            vec![]
        };
        self.release_one(i, t);
        for j in extra {
            if self.alive(i) && self.alive(j) {
                self.release_one(i, j);
            }
        }
    }

    fn release_one(&mut self, i: usize, t: usize) {
        let (a, b) = (self.units[i].pos, self.units[t].pos);
        let team = self.units[i].team;
        let kind = self.units[i].kind;
        let mut d = self.attack_damage(i);
        if is_struct(kind) && is_minion(self.units[t].kind) {
            d *= 0.6;
        }
        // an attack from invisibility reveals the attacker and ambushes
        if self.inner.ex[i].invis > 0. {
            d += self.inner.ex[i].ambush;
            self.reveal(i);
        }
        // high ground: an attack down at lower ground shows the attacker to the team
        // below; one up at higher ground may miss, and evasion may dodge it
        let tteam = self.units[t].team;
        self.reveal_downhill(i, b, tteam);
        let miss = self.attack_miss_cause(i, t);
        self.cue(a, Cue::AttackRelease { src: i, tgt: t });
        let speed = self.unit_attack_profile(i).2;
        let src_id = self.units[i].id;
        if speed <= 0. {
            self.fx(a, b, 0., team, 0.12, 0);
            if let Some(cause) = miss {
                self.miss(i, src_id, t, cause);
            } else {
                self.land(i, src_id, t, d);
            }
        } else {
            // Legacy streak effect timed to the projectile's flight.
            self.fx(a, b, 0., team, (a.distance(b) / speed).max(0.08), 0);
            self.inner.projectiles.push(Projectile {
                pos: a,
                target_pos: b,
                src: i,
                src_id,
                tgt: t,
                tgt_id: self.units[t].id,
                team,
                kind,
                speed,
                damage: d,
                miss,
            });
        }
    }

    /// A basic attack misses `tgt`: nothing lands; clients show its release cause.
    fn miss(&mut self, src: usize, src_id: usize, tgt: usize, cause: MissCause) {
        if self.units[src].id != src_id || !self.alive(tgt) {
            return;
        }
        let at = self.units[tgt].pos;
        self.cue(at, Cue::Miss { src, tgt, cause });
    }

    /// A basic attack connects with `tgt`.
    fn land(&mut self, src: usize, src_id: usize, tgt: usize, dmg: f32) {
        // the attacker's slot was reused by a new creep: drop the hit
        if self.units[src].id != src_id || !self.alive(tgt) || !self.can_attack(src, tgt) {
            return;
        }
        let at = self.units[tgt].pos;
        let team = self.units[src].team;
        self.cue(at, Cue::AttackHit { src, tgt });
        // a tower's blow lands on a human's hero with a flash (every human seat online)
        if (tgt == 0 || (tgt < 10 && self.is_human(tgt))) && is_struct(self.units[src].kind) {
            self.fx(at, at, 48., team, 0.22, 6);
        }
        // item passives: critical strikes and bashes, then cleave
        let (dmg, bash) = self.attack_passives(src, tgt, dmg);
        let dealt = self.damage(src, tgt, dmg, false);
        if bash > 0. && self.alive(tgt) && self.winner.is_none() {
            self.stun(tgt, bash);
            self.fx(at, at, 40., team, 0.5, 7);
            self.cue(at, Cue::Bash { src, tgt });
        }
        if dealt > 0. && self.winner.is_none() {
            self.cleave(src, tgt, dmg);
        }
        if is_neutral(self.units[src].kind) {
            self.neutral_hit(src, tgt, dmg);
        }
        if self.winner.is_some() || self.units[src].id != src_id {
            return;
        }
        let e = &self.inner.ex[src];
        let ls = self.hero_stats(src).lifesteal
            + e.aura.ally_lifesteal
            + if e.frenzy > 0. { e.lifesteal } else { 0. }
            + if e.blood { BLOOD_MOON.1 } else { 0. }
            + if e.ravage > 0. { FRENZY.2 } else { 0. };
        if ls > 0. {
            self.heal(src, dealt * ls);
        }
        self.micro_on_hit(src, tgt, dealt);
        // Cleave: the swing carries on into the enemies beside the target
        let e = &self.inner.ex[src];
        if e.cleave > 0. && !is_struct(self.units[tgt].kind) {
            let share = dmg * e.cleave_pct;
            for j in self.aoe_targets(team, at, CLEAVE_RADIUS) {
                if j != tgt && !is_struct(self.units[j].kind) {
                    self.damage(src, j, share, false);
                }
            }
        }
        // poisoned blades
        let e = &self.inner.ex[src];
        if e.venom > 0. && self.alive(tgt) && !is_struct(self.units[tgt].kind) {
            let dps = e.venom_dps;
            self.add_dot(src, tgt, dps, 3., 17);
            self.slow(tgt, 3., 0.15);
        }
        // granite skin hurts melee attackers
        let t = &self.inner.ex[tgt];
        if t.armor_t > 0.
            && t.thorns > 0.
            && self.alive(tgt)
            && self.alive(src)
            && self.unit_attack_profile(src).2 <= 0.
        {
            let thorns = t.thorns;
            self.damage(tgt, src, thorns, true);
        }
        // a Briarhide Cuirass' Briar Ward hands a share of the hit back
        if self.inner.ex[tgt].briar > 0.
            && dealt > 0.
            && self.alive(src)
            && !is_struct(self.units[src].kind)
            && self.units[src].id == src_id
        {
            self.damage(tgt, src, dealt * BRIAR.1, true);
        }
    }

    /// Move projectiles; they home on live targets and hit on arrival.
    fn fly(&mut self, dt: f32) {
        let mut k = 0;
        while k < self.inner.projectiles.len() {
            let mut p = self.inner.projectiles[k];
            let live = self.valid((p.tgt, p.tgt_id));
            if live {
                p.target_pos = self.units[p.tgt].pos;
            }
            let to = p.target_pos - p.pos;
            let len = to.length();
            let step = p.speed * dt;
            if len <= step + 1. {
                self.inner.projectiles.remove(k);
                if live && p.miss.is_some() {
                    self.miss(p.src, p.src_id, p.tgt, p.miss.unwrap());
                } else if live {
                    self.land(p.src, p.src_id, p.tgt, p.damage);
                }
                if self.winner.is_some() {
                    return;
                }
            } else {
                p.pos += to / len * step;
                self.inner.projectiles[k] = p;
                k += 1;
            }
        }
    }

    /// Attack `t`, or close in on it: by the shortest way to where it is in reach
    /// (from the near side of a cliff, for a ranged attacker), not to its feet.
    fn engage(&mut self, i: usize, t: usize, dt: f32) {
        if !self.attack(i, t) {
            let p = self.units[t].pos;
            let reach = (self.attack_reach(i, t) - 12.).max(0.);
            self.walk(i, p, reach, dt);
        }
    }

    /// Soft collision: push overlapping heroes and creeps apart (structures stay put).
    fn separate(&mut self) {
        let n = self.units.len();
        let mut order: Vec<usize> = (0..n)
            .filter(|&i| {
                // wards and couriers have no body to shove (nor are shoved)
                self.alive(i)
                    && self.inner.ex[i].aloft <= 0.
                    && !self.flies(i)
                    && !matches!(self.units[i].kind, Kind::Ward | Kind::Courier)
            })
            .collect();
        order.sort_unstable_by(|&a, &b| {
            self.units[a]
                .pos
                .x
                .total_cmp(&self.units[b].pos.x)
                .then(a.cmp(&b))
        });
        let mut push = vec![Vec2::ZERO; n];
        for (k, &a) in order.iter().enumerate() {
            let pa = self.units[a].pos;
            let (ra, ma) = body(self.units[a].kind);
            for &b in &order[k + 1..] {
                let pb = self.units[b].pos;
                if pb.x - pa.x >= BODY_REACH {
                    break;
                }
                let (rb, mb) = body(self.units[b].kind);
                if ma + mb <= 0. {
                    continue;
                }
                let d = pb - pa;
                let min = ra + rb;
                let dist2 = d.length_squared();
                if dist2 >= min * min {
                    continue;
                }
                let dist = dist2.sqrt();
                let dir = if dist > 1e-3 {
                    d / dist
                } else {
                    Vec2::from_angle((a * 7 + b * 13) as f32)
                };
                // resolve half the overlap per tick, split by mobility
                let corr = dir * (min - dist) * 0.5 / (ma + mb);
                push[a] -= corr * ma;
                push[b] += corr * mb;
            }
        }
        let grid = nav::grid();
        for (i, p) in push.into_iter().enumerate() {
            if p != Vec2::ZERO {
                let from = self.units[i].pos;
                let to = (from + p).clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
                let to = self.wall_block(i, from, to);
                self.units[i].pos = grid.slide(from, to);
            }
        }
    }

    /// Anyone left standing in a tree or on a cliff (a summon placed there, a
    /// shove from several sides at once) steps out to the nearest open ground.
    fn unstick(&mut self) {
        let grid = nav::grid();
        for i in 0..self.units.len() {
            let u = &self.units[i];
            if u.hp > 0. && !is_struct(u.kind) && !self.flies(i) && !grid.walkable(u.pos) {
                self.units[i].pos = grid.nearest_open(self.units[i].pos);
            }
        }
    }

    // ---------------------------------------------------------------- stepping

    pub fn step(&mut self, dt: f32) {
        let mut left = dt.clamp(0., 0.25);
        while left > 1e-6 {
            let h = left.min(1. / 30.);
            self.substep(h);
            left -= h;
        }
    }

    fn substep(&mut self, dt: f32) {
        for f in &mut self.effects {
            f.life -= dt;
        }
        self.effects.retain(|f| f.life > 0.);
        if self.winner.is_some() {
            return;
        }
        self.time += dt;
        if self.time >= self.inner.sight_t {
            self.inner.sight_t = self.time + SIGHT_PERIOD;
            self.update_sight();
        }
        if self.time >= self.inner.next_wave {
            self.inner.next_wave += WAVE_PERIOD;
            self.spawn_wave();
        }
        self.update_auras();
        self.timers(dt);
        self.tick_teleports();
        self.tick_shrine(dt);
        self.tick_ward_stock();
        self.tick_camps();
        self.tick_boss();
        self.tick_relics(dt);
        // delayed abilities
        let mut k = 0;
        while k < self.inner.pending.len() && self.winner.is_none() {
            self.inner.pending[k].t -= dt;
            if self.inner.pending[k].t <= 0. {
                let p = self.inner.pending.swap_remove(k);
                let team = self.units[p.src].team;
                let ctx = self.inner.spell_ctx.replace((p.src, p.slot));
                for j in self.aoe_targets(team, p.pos, p.r) {
                    self.damage(p.src, j, p.dmg, true);
                    if p.stun > 0. {
                        self.stun(j, p.stun);
                    }
                    if p.root > 0. && self.alive(j) {
                        self.root(j, p.root);
                    }
                }
                self.inner.spell_ctx = ctx;
                self.fx(p.pos, p.pos, p.r, team, 0.5, p.kind);
                self.cue(
                    p.pos,
                    Cue::SpellImpact {
                        src: p.src,
                        slot: p.slot,
                    },
                );
            } else {
                k += 1;
            }
        }
        if self.winner.is_none() {
            self.tick_effects(dt);
        }
        if self.winner.is_none() {
            self.tick_dots(dt);
        }
        if self.winner.is_none() {
            self.tick_zones(dt);
        }
        if self.winner.is_some() {
            return;
        }
        // A fixed iteration order gives Dawn first strike on simultaneous attacks.
        // Use the match RNG to settle ties reproducibly on each simulation tick.
        let reverse = self.rand() < 0.5;
        // lane roles follow the autopilot setting chosen before the first second
        if self.time < 1. && self.inner.roles_for != Some(self.inner.autopilot) {
            self.deal_roles();
        }
        #[cfg(test)]
        let think0 = think_clock::now();
        for team in 0..2 {
            if self.time >= self.inner.plan_t[team] {
                self.inner.plan_t[team] = self.time + 1.;
                self.plan_team(team);
            }
        }
        // Think budget: at most `THINK_BUDGET` full bot decisions a tick. A bot
        // over it decides on the next tick (its timer stays due); the cheap
        // last-hit watch runs in between.
        let mut budget = THINK_BUDGET;
        for j in 0..10 {
            let i = if reverse { (j + 5) % 10 } else { j };
            if self.is_human(i) {
                continue;
            }
            self.inner.ex[i].ai_t -= dt;
            if self.taunted(i) {
                // a taunted bot has no say: it decides afresh once the taunt ends
                self.inner.ex[i].ai_t = self.inner.ex[i].ai_t.max(0.);
                continue;
            }
            if self.inner.ex[i].ai_t <= 0. && budget > 0 {
                budget -= 1;
                #[cfg(test)]
                think_clock::CALLS.with(|c| c.set(c.get() + 1));
                if self.alive(i) {
                    let next = self.inner.ex[i].ai_t + self.think_period(i);
                    self.inner.ex[i].ai_t = next.max(dt);
                    self.ai(i);
                } else {
                    self.inner.ex[i].ai_t = 1.;
                    self.bot_dead(i);
                }
            } else if self.alive(i) {
                self.watch_last_hit(i);
            }
        }
        #[cfg(test)]
        think_clock::NS.with(|c| c.set(c.get() + think_clock::now().saturating_sub(think0)));
        for j in 0..self.units.len() {
            // Preserve class priority and rotate which side acts first within each class.
            let i = if !reverse {
                j
            } else if j < 10 {
                (j + 5) % 10
            } else if j < FIRST_MINION {
                10 + (j - 10 + STRUCTS_PER_TEAM) % (2 * STRUCTS_PER_TEAM)
            } else {
                self.units.len() - 1 - (j - FIRST_MINION)
            };
            if !self.alive(i) || self.winner.is_some() {
                continue;
            }
            if self.act_feared(i, dt) {
                if self.alive(i) && self.winner.is_none() {
                    self.tick_swing(i, dt);
                }
                continue;
            }
            match self.units[i].kind {
                Kind::Hero(_) => {
                    self.tick_cast(i, dt);
                    if self.alive(i) && self.winner.is_none() && !self.act_taunted(i, dt) {
                        self.act_hero(i, dt);
                    }
                }
                Kind::Melee | Kind::Ranged => {
                    if !self.act_taunted(i, dt) {
                        self.act_minion(i, dt)
                    }
                }
                Kind::Neutral(_) => {
                    if !self.act_taunted(i, dt) {
                        self.act_neutral(i, dt)
                    }
                }
                Kind::Boss => self.act_neutral(i, dt),
                Kind::Ward => {}
                Kind::Courier => self.act_courier(i, dt),
                _ => self.act_struct(i, dt),
            }
            if self.alive(i) && self.winner.is_none() {
                self.tick_swing(i, dt);
            }
        }
        if self.winner.is_none() {
            self.fly(dt);
        }
        if self.winner.is_none() {
            self.fly_missiles(dt);
        }
        if self.winner.is_none() {
            self.separate();
            self.wall_eject();
            self.unstick();
            // Heroes can cross an already-lit cell between sight map refreshes.
            self.scout_items();
        }
        if self.winner.is_none() {
            self.auto_buy_player();
        }
    }

    fn spawn_wave(&mut self) {
        self.inner.wave += 1;
        let f = 1. + self.time / 1000.;
        let extra = if self.time > 480. { 1 } else { 0 };
        for team in 0..2 {
            for lane in 0..3 {
                let start = lane_pt(team, lane, 0).lerp(lane_pt(team, lane, 1), 0.12);
                for n in 0..(5 + extra) {
                    let kind = if n < 3 + extra {
                        Kind::Melee
                    } else {
                        Kind::Ranged
                    };
                    let jit = vec2(self.rand() - 0.5, self.rand() - 0.5) * 50.;
                    // mid's start is a few steps off the core's face: never inside it
                    let at = self.clear_of_structures(start + jit);
                    let i = self.push(team, kind, at);
                    let u = &mut self.units[i];
                    if kind == Kind::Melee {
                        u.max_hp = 420. * f;
                        u.damage = 17. * f;
                        u.range = 70.;
                    } else {
                        u.max_hp = 290. * f;
                        u.damage = 25. * f;
                        u.range = 420.;
                    }
                    u.hp = u.max_hp;
                    let e = &mut self.inner.ex[i];
                    e.lane = lane;
                    e.wp = 1;
                    e.atk_cd = n as f32 * 0.1;
                    e.retarget = n as f32 * 0.05;
                }
            }
        }
    }

    fn timers(&mut self, dt: f32) {
        let now = self.time;
        for team in 0..2 {
            self.inner.fortify_left[team] = (self.inner.fortify_left[team] - dt).max(0.);
            self.inner.fortify_cd[team] = (self.inner.fortify_cd[team] - dt).max(0.);
        }
        for i in 0..self.units.len() {
            self.tick_micro(i, dt);
            let e = &mut self.inner.ex[i];
            e.atk_cd -= dt;
            e.retarget -= dt;
            let tick = |v: &mut f32| *v = (*v - dt).max(0.);
            tick(&mut e.stun);
            tick(&mut e.root);
            tick(&mut e.silence);
            tick(&mut e.slow);
            if e.slow <= 0. {
                e.slow_pct = 0.;
            }
            for h in &mut e.hastes {
                h.left = (h.left - dt).max(0.);
                if h.left < 1e-5 {
                    h.left = 0.;
                }
            }
            e.hastes.retain(|h| h.left > 0.);
            Self::sync_haste(e);
            tick(&mut e.venom);
            tick(&mut e.blink_lock);
            tick(&mut e.frenzy);
            tick(&mut e.rage);
            tick(&mut e.spin);
            tick(&mut e.channel);
            tick(&mut e.dot);
            tick(&mut e.frail);
            if e.frail <= 0. {
                e.frail_amp = 0.;
            }
            tick(&mut e.cleave);
            tick(&mut e.grave);
            tick(&mut e.taunt_sec);
            if e.taunt_sec <= 0. {
                e.taunt_target = None;
            }
            tick(&mut e.invis);
            if e.invis <= 0. {
                e.ambush = 0.;
            }
            e.shield_t -= dt;
            if e.shield_t <= 0. {
                e.shield = 0.;
            }
            e.armor_t -= dt;
            if e.armor_t <= 0. {
                e.armor = 0.;
                e.thorns = 0.;
            }
            if i >= 10 {
                continue;
            }
            for c in &mut e.item_cd {
                *c = (*c - dt).max(0.);
            }
            let mut refresh = false;
            for cd in &mut self.inner.purse[i].backpack_cd {
                let was = *cd;
                *cd = (*cd - dt).max(0.);
                refresh |= was > 0. && *cd == 0.;
            }
            if refresh {
                self.recompute(i);
            }
            let u = &mut self.units[i];
            for c in &mut u.cd {
                *c = (*c - dt).max(0.);
            }
            // passive income, also while dead
            let before = (now - dt) * 2.5;
            let after = now * 2.5;
            let income = (after.floor() - before.floor()).max(0.) as usize;
            let dead = u.hp <= 0.;
            if dead {
                u.respawn -= dt;
            }
            self.earn(i, income);
            if dead {
                if self.units[i].respawn <= 0. {
                    self.revive(i);
                }
                continue;
            }
            let it = self.hero_stats(i);
            let (aura_hp, aura_mana) = (
                self.inner.ex[i].aura.ally_hp_regen,
                self.inner.ex[i].aura.ally_mana_regen,
            );
            let u = &mut self.units[i];
            let in_fountain = u.pos.distance(fountain(u.team)) <= FOUNTAIN_RADIUS;
            let (hr, mr) = if in_fountain {
                (0.14, 0.14)
            } else {
                (0.006, 0.015)
            };
            u.hp = (u.hp + (u.max_hp * hr + it.hp_regen + aura_hp) * dt).min(u.max_hp);
            u.mana = (u.mana + (u.max_mana * mr + it.mana_regen + aura_mana) * dt).min(u.max_mana);
            self.tick_item_effects(i, dt);
            // home with things in the stash: they move into the inventory
            if self.inner.purse[i].stash.iter().any(|&n| n > 0) && self.can_shop(i) {
                self.after_change(i, false);
            }
            self.give_xp(i, 2.0 * dt);
        }
        self.tick_couriers();
        // fountains burn intruding enemy heroes
        for i in 0..10 {
            if self.alive(i)
                && self.units[i].pos.distance(fountain(1 - self.units[i].team))
                    <= FOUNTAIN_BURN_RADIUS
            {
                let burn = if i == 0 && self.inner.practice {
                    200.
                } else {
                    400.
                } * dt;
                if i == 0 || self.is_human(i) {
                    let foe = fountain(1 - self.units[i].team.min(1));
                    self.record_hit(i, "Fountain", burn.min(self.units[i].hp), foe);
                }
                self.units[i].hp -= burn;
                if self.inner.ex[i].grave > 0. {
                    self.units[i].hp = self.units[i].hp.max(1.);
                }
                if self.units[i].hp <= 0. {
                    self.units[i].hp = 0.;
                    let c = core_index(1 - self.units[i].team);
                    self.on_death(i, c);
                }
            }
        }
    }

    /// Bots (and the autopilot player) hold still when out of orders; the player
    /// idles and auto-attacks like a classic hero.
    fn rest_order(&self, i: usize) -> Order {
        if !self.is_human(i) {
            Order::Hold
        } else {
            Order::Idle
        }
    }

    fn act_hero(&mut self, i: usize, dt: f32) {
        let team = self.units[i].team;
        let e = &self.inner.ex[i];
        if e.channel > 0. || e.casting.is_some() || e.aloft > 0. {
            return;
        }
        // invisible heroes never auto-acquire: that would give them away
        let acquire = e.invis <= 0.;
        let spinning = e.spin > 0.;
        let sees = |g: &Game, t: (usize, usize)| g.valid(t) && !g.hidden(t.0, team);
        if spinning {
            // Counter Helix: no basic attacks; chase the order's target instead
            self.interrupt(i);
            let goal = match self.inner.ex[i].order {
                Order::Move(p) | Order::AttackMove(p) => Some(p),
                Order::Attack(t, id) if sees(self, (t, id)) => Some(self.units[t].pos),
                _ => None,
            };
            let near = self
                .nearest(i, 450., |u| is_hero(u.kind))
                .map(|j| self.units[j].pos);
            let goal = match self.inner.ex[i].order {
                Order::AttackMove(_) => near.or(goal),
                _ => goal,
            };
            if let Some(p) = goal {
                self.move_to(i, p, dt);
            }
            return;
        }
        // a new order ends the calm after a blink
        if self.inner.ex[i].order != Order::Idle {
            self.inner.ex[i].calm = false;
        }
        if let Order::Attack(t, id) = self.inner.ex[i].order {
            if sees(self, (t, id)) {
                self.inner.ex[i].chase_last = Some((t, id, self.units[t].pos));
            }
        }
        // orders aimed into the trees or a building (bots pick raw points) end
        // on open ground
        match self.inner.ex[i].order {
            Order::Move(p) | Order::AttackMove(p) if self.ground(self.units[i].pos, p) != p => {
                let q = self.ground(self.units[i].pos, p);
                let e = &mut self.inner.ex[i];
                e.order = match e.order {
                    Order::Move(_) => Order::Move(q),
                    _ => Order::AttackMove(q),
                };
            }
            _ => {}
        }
        match self.inner.ex[i].order {
            Order::Move(p) => {
                self.interrupt(i);
                if self.units[i].pos.distance(p) < 6. {
                    if self.is_human(i) {
                        let e = &mut self.inner.ex[i];
                        e.order = Order::Idle;
                        e.calm = true;
                        e.target = None;
                        e.chase_last = None;
                        e.plan = Plan::default();
                    } else {
                        self.inner.ex[i].order = self.rest_order(i);
                    }
                } else {
                    self.move_to(i, p, dt);
                }
            }
            Order::Attack(t, id) => {
                if sees(self, (t, id)) && self.can_attack(i, t) {
                    self.engage(i, t, dt);
                } else {
                    self.interrupt(i);
                    let last = self.inner.ex[i]
                        .chase_last
                        .filter(|&(unit, unit_id, _)| unit == t && unit_id == id);
                    let disappeared =
                        self.valid((t, id)) && self.hidden(t, team) && self.inner.ex[t].aloft <= 0.;
                    if self.is_human(i) && disappeared {
                        if let Some((_, _, last)) = last {
                            let from = self.units[i].pos;
                            let to = from + (last - from).clamp_length_max(600.);
                            let to = self.player_ground(from, to);
                            self.inner.ex[i].order = Order::Move(to);
                            self.inner.ex[i].plan = Plan::default();
                            self.cue(to, Cue::TargetLost { src: i });
                        } else {
                            self.inner.ex[i].order = self.rest_order(i);
                        }
                    } else {
                        self.inner.ex[i].order = self.rest_order(i);
                    }
                    self.inner.ex[i].chase_last = None;
                }
            }
            Order::AttackMove(p) => {
                let player = self.is_human(i);
                let pos = self.units[i].pos;
                let route = (p - pos).try_normalize().unwrap_or(self.units[i].facing);
                let in_reach =
                    |j: usize| pos.distance(self.units[j].pos) <= self.attack_reach(i, j);
                let in_corridor =
                    |j: usize| !player || in_reach(j) || (self.units[j].pos - pos).dot(route) > 0.;
                let keep = self.inner.ex[i].target.filter(|&t| {
                    sees(self, t)
                        && self.targetable(t.0, team)
                        && self.edge(i, t.0) < 650.
                        && in_corridor(t.0)
                });
                let t = keep.or_else(|| {
                    if acquire {
                        self.nearest(i, 450., |u| {
                            !player
                                || pos.distance(u.pos)
                                    <= self.units[i].range
                                        + radius(u.kind)
                                        + radius(self.units[i].kind) * 0.5
                                || (u.pos - pos).dot(route) > 0.
                        })
                        .map(|j| self.tag(j))
                    } else {
                        None
                    }
                });
                if self.inner.ex[i].target != t {
                    self.inner.ex[i].plan = Plan::default();
                }
                self.inner.ex[i].target = t;
                if let Some((t, _)) = t {
                    self.engage(i, t, dt);
                } else {
                    self.interrupt(i);
                    if self.units[i].pos.distance(p) < 6. {
                        self.inner.ex[i].order = self.rest_order(i);
                    } else {
                        self.move_to(i, p, dt);
                    }
                }
            }
            Order::Idle | Order::HoldPosition => {
                // the idle player acquires what comes near and chases it a little
                // way; hold position (and a bot between orders) takes only what is
                // in attack range, from where the hero stands
                let hold = self.inner.ex[i].order == Order::HoldPosition
                    || self.inner.ex[i].calm
                    || !self.is_human(i);
                let range = self.units[i].range + 30.;
                let (r, leash) = if hold {
                    (range, range)
                } else {
                    let r = range.max(IDLE_ACQUIRE);
                    (r, r + IDLE_LEASH)
                };
                let keep = self.inner.ex[i].target.filter(|&t| {
                    sees(self, t) && self.targetable(t.0, team) && self.edge(i, t.0) <= leash
                });
                let t = keep.or_else(|| {
                    if acquire {
                        self.nearest(i, r, |_| true).map(|j| self.tag(j))
                    } else {
                        None
                    }
                });
                self.inner.ex[i].target = t;
                match t {
                    Some((t, _)) if hold => {
                        self.attack(i, t);
                    }
                    Some((t, _)) => self.engage(i, t, dt),
                    None => self.interrupt(i),
                }
            }
            Order::Hold => self.interrupt(i),
            Order::Pick(id) => {
                self.interrupt(i);
                let Some(d) = self.inner.drops.iter().find(|d| d.id == id).copied() else {
                    // gone: faded, or someone else took it
                    self.inner.ex[i].order = self.rest_order(i);
                    return;
                };
                if self.units[i].pos.distance(d.pos) <= PICKUP_RANGE - 10. {
                    self.pick_up(i, id);
                    self.inner.ex[i].order = self.rest_order(i);
                } else {
                    self.move_to(i, d.pos, dt);
                }
            }
            Order::Cast { slot, p, tgt } => {
                self.interrupt(i);
                let ally = self.hero_kind(i).is_some_and(|h| is_ally_target(h, slot));
                let target = match tgt {
                    Some(t) if ally && self.valid(t) && self.inner.ex[t.0].aloft <= 0. => {
                        Some(Some(t.0))
                    }
                    Some(t) if !ally && sees(self, t) && self.targetable(t.0, team) => {
                        Some(Some(t.0))
                    }
                    Some(_) => None,
                    None => Some(None),
                };
                let (Some(h), Some(target)) = (self.cast_ready(i, slot), target) else {
                    // the target died or vanished, or the spell can't be cast any more
                    self.inner.ex[i].order = self.rest_order(i);
                    return;
                };
                let aim = target.map_or(p, |t| self.units[t].pos);
                // a point deep in the trees can't be walked to: cast from the
                // nearest ground (the spell then lands as far as it reaches)
                let pos = self.units[i].pos;
                let stuck = target.is_none() && pos.distance(self.ground(pos, aim)) < 24.;
                if self.in_cast_range(i, slot, p, target) || stuck {
                    self.inner.ex[i].order = match target {
                        // Phantom Strike and Deathmark keep attacking their victim
                        Some(t) if matches!((h, slot), (4, 0) | (4, 3)) => {
                            Order::Attack(t, self.units[t].id)
                        }
                        _ => self.rest_order(i),
                    };
                    self.begin_cast(i, slot, p, target);
                } else {
                    let reach = self.cast_allowance(i, slot, target).unwrap_or(0.);
                    self.walk(i, aim, reach, dt);
                }
            }
            Order::Plant(p) => {
                self.interrupt(i);
                if self.items_disabled(i) || self.units[i].items[WATCHLIGHT] == 0 {
                    self.inner.ex[i].order = self.rest_order(i);
                } else if self.units[i].pos.distance(p) <= WARD_RANGE
                    || self.units[i]
                        .pos
                        .distance(self.ground(self.units[i].pos, p))
                        < 24.
                {
                    if !self.items_disabled(i) {
                        self.inner.ex[i].order = self.rest_order(i);
                        self.plant_now(i, p);
                    }
                } else {
                    let aim = self.ground(self.units[i].pos, p);
                    self.move_to(i, aim, dt);
                }
            }
        }
    }

    fn act_minion(&mut self, i: usize, dt: f32) {
        if let Some(owner) = self.inner.ex[i].owner {
            self.act_summon(i, owner, dt);
            return;
        }
        let team = self.units[i].team;
        let now = self.time;
        let fits = |g: &Game, t: (usize, usize), r: f32| {
            g.valid(t) && g.targetable(t.0, team) && !g.hidden(t.0, team) && g.edge(i, t.0) < r
        };
        let taunted = self.inner.ex[i].taunt > now
            && self.inner.ex[i].target.is_some_and(|t| fits(self, t, 900.));
        if !taunted && self.inner.ex[i].retarget <= 0. {
            self.inner.ex[i].retarget = 0.3;
            // Creeps prefer the nearest non-hero threat; they only keep chasing a
            // hero while nothing else is around.
            let other = self.nearest(i, 450., |u| !is_hero(u.kind));
            let keep = self.inner.ex[i].target.filter(|&t| {
                fits(self, t, 550.) && (other.is_none() || !is_hero(self.units[t.0].kind))
            });
            let t = keep.or_else(|| {
                other
                    .or_else(|| self.nearest(i, 380., |_| true))
                    .map(|j| self.tag(j))
            });
            self.inner.ex[i].target = t;
        }
        if let Some(t) = self.inner.ex[i]
            .target
            .filter(|&t| self.valid(t) && !self.hidden(t.0, team))
        {
            self.engage(i, t.0, dt);
            return;
        }
        self.interrupt(i);
        let lane = self.inner.ex[i].lane;
        let mut wp = self.inner.ex[i].wp;
        let pos = self.units[i].pos;
        while wp < 4 && Self::passed_waypoint(team, lane, wp, pos) {
            wp += 1;
        }
        self.inner.ex[i].wp = wp;
        self.move_to(i, lane_pt(team, lane, wp), dt);
    }

    /// A creep at `pos` is done with lane waypoint `wp`: it is within
    /// `WAYPOINT_REACH` of it, or past the line through it square to the leg that
    /// leads there. The outer towers stand on waypoint 1 (and 3 for the other
    /// side), so a creep could never reach the point itself.
    fn passed_waypoint(team: usize, lane: usize, wp: usize, pos: Vec2) -> bool {
        const WAYPOINT_REACH: f32 = 120.;
        let w = lane_pt(team, lane, wp);
        if pos.distance(w) < WAYPOINT_REACH {
            return true;
        }
        let leg = (w - lane_pt(team, lane, wp.saturating_sub(1))).normalize_or_zero();
        wp > 0 && (pos - w).dot(leg) >= 0.
    }

    /// A summoned guardian: fights its owner's quarry or whatever comes close, and
    /// otherwise stays at its owner's side.
    fn act_summon(&mut self, i: usize, owner: usize, dt: f32) {
        let e = &self.inner.ex[i];
        if e.stone_drop > 0. || e.stone_form > 0. {
            // a Familiar dropping or set in stone does nothing else
            self.interrupt(i);
            return;
        }
        if e.manual {
            if self.is_human(owner) {
                self.act_manual(i, dt);
                return;
            }
            // its player is gone (the seat went to the bots, or the autopilot
            // took over): the order ends, and it plays on its own
            self.interrupt(i);
            let e = &mut self.inner.ex[i];
            e.manual = false;
            e.order = Order::Idle;
            e.target = None;
            e.plan = Plan::default();
        }
        let team = self.units[i].team;
        let home = self.units[owner].pos;
        let with_owner = self.alive(owner);
        let fits = |g: &Game, t: (usize, usize), r: f32| {
            g.valid(t) && g.targetable(t.0, team) && !g.hidden(t.0, team) && g.edge(i, t.0) < r
        };
        if with_owner && self.units[i].pos.distance(home) > 1100. {
            self.interrupt(i);
            self.inner.ex[i].target = None;
            self.move_to(i, home, dt);
            return;
        }
        if self.inner.ex[i].retarget <= 0. {
            self.inner.ex[i].retarget = 0.3;
            let quarry = match self.inner.ex[owner].order {
                Order::Attack(t, id)
                    if with_owner && self.units[t].team != team && fits(self, (t, id), 800.) =>
                {
                    Some((t, id))
                }
                _ => None,
            };
            let keep = self.inner.ex[i].target.filter(|&t| fits(self, t, 500.));
            let t = quarry
                .or(keep)
                .or_else(|| self.nearest(i, 450., |_| true).map(|j| self.tag(j)));
            if t != self.inner.ex[i].target {
                self.interrupt(i);
            }
            self.inner.ex[i].target = t;
        }
        if let Some(t) = self.inner.ex[i].target.filter(|&t| fits(self, t, 900.)) {
            self.engage(i, t.0, dt);
            return;
        }
        self.interrupt(i);
        if with_owner && self.units[i].pos.distance(home) > 200. {
            let side = vec2(-self.units[owner].facing.y, self.units[owner].facing.x);
            self.move_to(i, home + side * 90., dt);
        }
    }

    pub fn structure_lock(&self) -> Option<usize> {
        self.structure_lock_on(0)
    }

    /// The enemy structure locked onto hero slot `me`, if any (`structure_lock` for
    /// any seat: an online player's own telegraph).
    pub fn structure_lock_on(&self, me: usize) -> Option<usize> {
        let team = self.units[me.min(9)].team;
        (STRUCT0..FIRST_MINION).find(|&i| {
            self.units[i].team != team
                && self.alive(i)
                && self.inner.ex[i].target.is_some_and(|t| t.0 == me)
        })
    }

    /// Point structure `i` at `t`. A fresh lock on the player is telegraphed: the
    /// first shot waits so a retreat can break it. Every human seat gets the warning
    /// (online, the second team's players too); the bots never need it.
    fn struct_target(&mut self, i: usize, t: Option<(usize, usize)>) {
        if self.inner.ex[i].target == t {
            return;
        }
        self.interrupt(i);
        if t.is_some_and(|tag| self.is_human(tag.0)) {
            let delay = if self.inner.practice { 1.15 } else { 0.65 };
            self.inner.ex[i].atk_cd = self.inner.ex[i].atk_cd.max(delay);
        }
        self.inner.ex[i].target = t;
    }

    fn act_struct(&mut self, i: usize, _dt: f32) {
        let team = self.units[i].team;
        let range = self.units[i].range;
        if self.inner.ex[i].retarget <= 0. {
            self.inner.ex[i].retarget = 0.25;
            // Keep the current target until it dies or leaves range; heroes who
            // attack our heroes take the lock in `draw_aggro`.
            let cur = self.inner.ex[i].target.filter(|&t| {
                self.valid(t)
                    && self.targetable(t.0, team)
                    && !self.hidden(t.0, team)
                    && self.edge(i, t.0) <= range
                    && self.tower_minds(team, t.0)
            });
            let t = cur.or_else(|| {
                self.nearest(i, range, |u| is_minion(u.kind))
                    .or_else(|| self.nearest(i, range, |_| true))
                    .map(|j| self.tag(j))
            });
            self.struct_target(i, t);
        }
        match self.inner.ex[i]
            .target
            .filter(|&t| self.valid(t) && !self.hidden(t.0, team))
        {
            Some(t) => {
                if !self.attack(i, t.0) {
                    self.inner.ex[i].target = None;
                }
            }
            None => self.interrupt(i),
        }
    }

    // ---------------------------------------------------------------- the jungle

    /// Tharvok's armour now (it thickens with the clock).
    pub fn boss_armor(&self) -> f32 {
        BOSS_ARMOR.0 + BOSS_ARMOR.1 * self.time / 60.
    }

    /// The boss unit while it stands.
    pub fn boss_unit(&self) -> Option<usize> {
        self.inner.boss.unit.filter(|&t| self.valid(t)).map(|t| t.0)
    }

    /// What `team` knows of Tharvok: (up when last known, sim time of that
    /// knowledge). Seeing the pit tells; its fall is public news; nobody hears it rise.
    pub fn boss_known(&self, team: usize) -> (bool, f32) {
        self.inner.boss.known[team.min(1)]
    }

    /// Living creatures of camp `k`.
    pub fn camp_members(&self, k: usize) -> impl Iterator<Item = usize> + '_ {
        (FIRST_MINION..self.units.len()).filter(move |&j| {
            self.alive(j) && self.inner.ex[j].camp == Some(k) && is_neutral(self.units[j].kind)
        })
    }

    /// Something stands in camp `k`'s spawn box (a hero, creep, summon or creature).
    pub fn camp_box_taken(&self, k: usize) -> bool {
        let c = self.inner.camps[k].pos;
        (0..self.units.len()).any(|j| {
            let d = (self.units[j].pos - c).abs();
            self.alive(j) && !is_struct(self.units[j].kind) && d.x <= CAMP_BOX && d.y <= CAMP_BOX
        })
    }

    /// Where creature `n` of `m` stands in its camp: round the box's middle.
    fn camp_spot(n: usize, m: usize) -> Vec2 {
        if m <= 1 {
            return Vec2::ZERO;
        }
        let a = std::f32::consts::TAU * n as f32 / m as f32 + 0.6;
        crate::dmath::unit(a) * if m == 2 { 48. } else { 62. }
    }

    /// Fill each camp on its schedule: 0:30, then every minute mark, when its box is
    /// empty. A camp whose creatures were drawn out of the box gets a second set.
    fn tick_camps(&mut self) {
        let now = self.time;
        for k in 0..self.inner.camps.len() {
            if now < self.inner.camps[k].next {
                continue;
            }
            self.inner.camps[k].next = ((now / CAMP_PERIOD).floor() + 1.) * CAMP_PERIOD;
            if self.camp_box_taken(k) {
                self.inner.camps[k].blocked += 1;
                continue;
            }
            let earlier = self.camp_members(k).next().is_some();
            let (pos, kind) = (self.inner.camps[k].pos, self.inner.camps[k].kind);
            let units = CAMP_UNITS[kind];
            for (n, &c) in units.iter().enumerate() {
                let off = Self::camp_spot(n, units.len());
                let spot = nav::grid().nearest_open(pos + off);
                let i = self.push(NEUTRAL, Kind::Neutral(c), spot);
                let st = &NEUTRALS[c];
                let u = &mut self.units[i];
                u.max_hp = st.hp;
                u.hp = st.hp;
                u.damage = st.damage;
                u.range = st.range;
                u.facing = off.try_normalize().unwrap_or(vec2(0., 1.));
                let e = &mut self.inner.ex[i];
                e.camp = Some(k);
                e.home = spot;
                e.skill_cd = 2. + n as f32;
                e.atk_cd = n as f32 * 0.15;
            }
            let c = &mut self.inner.camps[k];
            c.spawned += 1;
            if earlier {
                c.stacked += 1;
            }
        }
    }

    /// Tharvok in his pit, as strong as the clock makes him.
    fn spawn_boss(&mut self) {
        let i = self.push(NEUTRAL, Kind::Boss, BOSS_PIT);
        let m = self.time / 60.;
        let u = &mut self.units[i];
        u.max_hp = BOSS_HP.0 + BOSS_HP.1 * m;
        u.hp = u.max_hp;
        u.damage = BOSS_DAMAGE.0 + BOSS_DAMAGE.1 * m;
        u.range = 120.;
        u.level = 1 + (m / 5.) as usize;
        // facing up river, toward mid
        u.facing = vec2(-1., -1.).normalize();
        let e = &mut self.inner.ex[i];
        e.home = BOSS_PIT;
        e.skill_cd = BOSS_WAVE.0 * 0.5;
        let tag = self.tag(i);
        self.inner.boss.unit = Some(tag);
    }

    /// Grow Tharvok with the clock; raise him again when his time comes.
    fn tick_boss(&mut self) {
        let m = self.time / 60.;
        if let Some(i) = self.boss_unit() {
            let hp = BOSS_HP.0 + BOSS_HP.1 * m;
            let u = &mut self.units[i];
            if hp > u.max_hp {
                u.hp += hp - u.max_hp;
                u.max_hp = hp;
            }
            u.damage = BOSS_DAMAGE.0 + BOSS_DAMAGE.1 * m;
            u.level = 1 + (m / 5.) as usize;
        } else if self.inner.boss.unit.is_none() && self.time >= self.inner.boss.next {
            self.spawn_boss();
        }
    }

    /// What each team's eyes tell it about the jungle (called with the fog update).
    fn learn_jungle(&mut self) {
        let now = self.time;
        let up = self.boss_unit().is_some();
        for t in 0..2 {
            if self.inner.sight.sees(t, BOSS_PIT) {
                self.inner.boss.known[t] = (up, now);
            }
        }
        for k in 0..self.inner.camps.len() {
            let c = self.inner.camps[k].pos;
            for t in 0..2 {
                if self.inner.sight.sees(t, c) {
                    let n = self.camp_members(k).count();
                    self.inner.camps[k].seen[t] = (n, now);
                }
            }
        }
    }

    /// Camp `k` likely holds creatures, as far as `team` knows: seen with some since
    /// its last spawn check, or not looked at since (camps fill on a known clock).
    pub fn camp_up(&self, team: usize, k: usize) -> bool {
        let c = &self.inner.camps[k];
        if self.time < CAMP_FIRST {
            return false;
        }
        let last = (c.next - CAMP_PERIOD).max(CAMP_FIRST);
        let (n, at) = c.seen[team.min(1)];
        at < last || n > 0
    }

    /// `src` struck neutral `j`: it, and its camp-mates near, turn on the striker.
    /// A creature walking home turns back only when struck near its camp.
    fn provoke(&mut self, j: usize, src: usize) {
        // towers' shots hurt but don't draw the jungle onto the tower
        if self.units[src].team == NEUTRAL || !self.alive(src) || is_struct(self.units[src].kind) {
            return;
        }
        let now = self.time;
        let tag = self.tag(src);
        let camp = self.inner.ex[j].camp;
        let pos = self.units[j].pos;
        let group: Vec<usize> = if camp.is_some() {
            self.camp_members(camp.unwrap())
                .filter(|&m| self.units[m].pos.distance(pos) < 800.)
                .collect()
        } else {
            vec![j]
        };
        for m in group {
            let far = self.units[m].pos.distance(self.inner.ex[m].home) > 500.;
            let e = &mut self.inner.ex[m];
            if e.reset && far {
                continue;
            }
            e.reset = false;
            e.hurt_at = now;
            match e.threats.iter_mut().find(|t| t.0 == tag) {
                Some(t) => t.1 = now,
                None => {
                    e.threats.push((tag, now));
                    if e.threats.len() > 8 {
                        e.threats.remove(0);
                    }
                }
            }
            if e.target.is_none() {
                e.target = Some(tag);
                e.retarget = 0.;
                e.engaged_at = now;
            }
        }
    }

    /// Neutral `i` may go on fighting `t`: alive, an enemy, not invisible, not a
    /// building (the jungle never fights towers).
    fn neutral_can_hit(&self, i: usize, t: (usize, usize)) -> bool {
        self.valid(t)
            && self.targetable(t.0, NEUTRAL)
            && !self.hidden(t.0, NEUTRAL)
            && !is_struct(self.units[t.0].kind)
            && (self.units[i].kind != Kind::Boss
                || self.units[t.0].pos.distance(self.inner.ex[i].home)
                    <= BOSS_LEASH + self.attack_reach(i, t.0))
    }

    /// Who neutral `i` fights: its target while that keeps striking it; else the
    /// nearest attacker in reach that struck in the last moments (so a pulled camp
    /// turns on the creeps that hit it once the puller stops); else its target
    /// while in reach; else the nearest recent attacker; else its target while the
    /// chase lasts. Tharvok only takes attackers he can reach from his pit.
    fn neutral_target(&self, i: usize) -> Option<(usize, usize)> {
        let now = self.time;
        let pos = self.units[i].pos;
        let e = &self.inner.ex[i];
        let ok = |t| self.neutral_can_hit(i, t);
        let fresh = |t: &((usize, usize), f32)| now - t.1 < 2.5 && ok(t.0);
        let dist = |t: (usize, usize)| self.units[t.0].pos.distance(pos);
        let in_reach = |t: (usize, usize)| dist(t) <= self.attack_reach(i, t.0) + 10.;
        let cur = e.target.filter(|&t| ok(t));
        if let Some(c) = cur {
            if e.threats.iter().any(|t| t.0 == c && fresh(t)) {
                return Some(c);
            }
        }
        let near = |f: &dyn Fn(&((usize, usize), f32)) -> bool| {
            e.threats
                .iter()
                .filter(|t| f(t))
                .min_by(|a, b| dist(a.0).total_cmp(&dist(b.0)))
                .map(|t| t.0)
        };
        near(&|t: &((usize, usize), f32)| fresh(t) && in_reach(t.0))
            .or(cur.filter(|&c| in_reach(c)))
            .or_else(|| near(&fresh))
            .or(cur)
            .or_else(|| near(&|t: &((usize, usize), f32)| ok(t.0)))
    }

    /// Send neutral `i` home: it ignores blows far from its camp and heals on the way.
    fn start_reset(&mut self, i: usize) {
        self.interrupt(i);
        let e = &mut self.inner.ex[i];
        e.reset = true;
        e.neutral_cast = None;
        e.target = None;
        e.threats.clear();
    }

    /// A jungle creature or the boss: stand at home until struck, then fight back,
    /// chase, and leash home with health regen when drawn too far or left unhurt.
    fn act_neutral(&mut self, i: usize, dt: f32) {
        let now = self.time;
        let boss = self.units[i].kind == Kind::Boss;
        let home = self.inner.ex[i].home;
        let pos = self.units[i].pos;
        let e = &mut self.inner.ex[i];
        e.skill_cd = (e.skill_cd - dt).max(0.);
        let calm = now - e.hurt_at;
        let regen = |g: &mut Game| {
            let u = &mut g.units[i];
            u.hp = (u.hp + u.max_hp * NEUTRAL_REGEN * dt).min(u.max_hp);
        };
        if self.inner.ex[i].reset {
            self.interrupt(i);
            regen(self);
            if pos.distance(home) < 14. {
                self.inner.ex[i].reset = false;
                self.inner.ex[i].plan = Plan::default();
                if boss {
                    self.units[i].facing = vec2(-1., -1.).normalize();
                }
            } else {
                self.move_to(i, home, dt);
            }
            return;
        }
        self.inner.ex[i].threats.retain(|t| now - t.1 < 8.);
        if self.inner.ex[i].retarget <= 0. {
            self.inner.ex[i].retarget = 0.3;
            let t = self.neutral_target(i);
            if t != self.inner.ex[i].target {
                self.interrupt(i);
            }
            self.inner.ex[i].target = t;
        }
        let Some(t) = self.inner.ex[i]
            .target
            .filter(|&t| self.neutral_can_hit(i, t))
        else {
            self.inner.ex[i].target = None;
            self.inner.ex[i].neutral_cast = None;
            self.interrupt(i);
            if pos.distance(home) > 40. {
                self.start_reset(i);
            } else if calm > NEUTRAL_CALM {
                regen(self);
            }
            return;
        };
        let d = pos.distance(self.units[t.0].pos);
        if d <= self.attack_reach(i, t.0) + 10. {
            self.inner.ex[i].engaged_at = now;
        }
        let idle = now - self.inner.ex[i].engaged_at;
        let far = pos.distance(home)
            > if boss {
                BOSS_LEASH + 60.
            } else {
                NEUTRAL_LEASH
            };
        // leash: drawn too far from home, or chasing unhurt (the boss: nobody in
        // reach) too long
        if far || (!boss && calm > NEUTRAL_CALM && idle > 0.5) || (boss && idle > BOSS_CALM) {
            self.start_reset(i);
            return;
        }
        if let Some((center, left)) = self.inner.ex[i].neutral_cast {
            if left > dt + 1e-5 {
                self.inner.ex[i].neutral_cast = Some((center, left - dt));
            } else {
                self.inner.ex[i].neutral_cast = None;
                self.release_neutral_skill(i, center);
            }
            return;
        }
        self.neutral_skill(i, t.0);
        if self.inner.ex[i].neutral_cast.is_some() {
            return;
        }
        if boss {
            // stay in the pit: step toward the target only as far as the leash
            if !self.attack(i, t.0) {
                let tp = self.units[t.0].pos;
                let goal = home + (tp - home).clamp_length_max(BOSS_LEASH);
                if pos.distance(goal) > 0.01 {
                    self.move_to(i, goal, dt);
                }
            }
        } else {
            self.engage(i, t.0, dt);
        }
    }

    /// Enemies of the jungle (heroes, creeps, summons) within `r` of `c`.
    fn jungle_victims(&self, c: Vec2, r: f32) -> Vec<usize> {
        self.aoe_targets(NEUTRAL, c, r)
            .into_iter()
            .filter(|&j| !is_struct(self.units[j].kind))
            .collect()
    }

    fn release_neutral_skill(&mut self, i: usize, pos: Vec2) {
        let boss = self.units[i].kind == Kind::Boss;
        let (_, radius, base, per, slow, duration) = BOSS_WAVE;
        let (_, slam_radius, slam_damage, stun) = WARDEN_SLAM;
        let (r, dmg) = if boss {
            (radius, base + per * self.time / 60.)
        } else {
            (slam_radius, slam_damage)
        };
        self.fx(pos, pos, r, NEUTRAL, if boss { 0.7 } else { 0.5 }, 18);
        for j in self.jungle_victims(pos, r) {
            self.damage(i, j, dmg, true);
            if boss {
                self.slow(j, duration, slow);
            } else {
                self.stun(j, stun);
            }
        }
    }

    /// Creature skills, used while fighting `t`: the Stone Warden's slam, the
    /// Hollow Shaman's mend, Tharvok's shockwave.
    fn neutral_skill(&mut self, i: usize, t: usize) {
        if self.inner.ex[i].skill_cd > 0. {
            return;
        }
        let pos = self.units[i].pos;
        match self.units[i].kind {
            Kind::Neutral(WARDEN) | Kind::Boss => {
                // Release frames in neutral_warden.cast and boss_tharvok.shockwave.
                let (cd, r, delay, skill) = if self.units[i].kind == Kind::Boss {
                    if self.jungle_victims(pos, BOSS_WAVE.1).is_empty() {
                        return;
                    }
                    (BOSS_WAVE.0, BOSS_WAVE.1, 0.5, 2)
                } else {
                    if self.units[t].pos.distance(pos) > WARDEN_SLAM.1 + radius(self.units[t].kind)
                    {
                        return;
                    }
                    (WARDEN_SLAM.0, WARDEN_SLAM.1, 8. / 14., 0)
                };
                self.interrupt(i);
                self.inner.ex[i].skill_cd = cd;
                self.inner.ex[i].neutral_cast = Some((pos, delay));
                self.fx(pos, pos, r, NEUTRAL, delay, 16);
                self.cue(pos, Cue::NeutralSkill { src: i, skill });
            }
            Kind::Neutral(SHAMAN) => {
                let (cd, frac) = SHAMAN_MEND;
                let camp = self.inner.ex[i].camp;
                let hurt = (FIRST_MINION..self.units.len())
                    .filter(|&m| {
                        let u = &self.units[m];
                        u.hp > 0.
                            && is_neutral(u.kind)
                            && self.inner.ex[m].camp == camp
                            && u.pos.distance(pos) < 500.
                            && u.hp < 0.7 * u.max_hp
                    })
                    .min_by(|&a, &b| {
                        let f = |m: usize| self.units[m].hp / self.units[m].max_hp;
                        f(a).total_cmp(&f(b))
                    });
                if let Some(m) = hurt {
                    self.inner.ex[i].skill_cd = cd;
                    let amount = frac * self.units[m].max_hp;
                    self.heal(m, amount);
                    let mp = self.units[m].pos;
                    self.fx(pos, mp, 30., NEUTRAL, 0.6, 5);
                    self.cue(mp, Cue::NeutralSkill { src: i, skill: 1 });
                }
            }
            _ => {}
        }
    }

    /// A basic attack of a creature landed: Elder Drake fire splashes and slows,
    /// Tharvok's slam may bash.
    fn neutral_hit(&mut self, src: usize, tgt: usize, dmg: f32) {
        match self.units[src].kind {
            Kind::Neutral(DRAKE) => {
                let (r, frac, slow, t) = DRAKE_SPLASH;
                let at = self.units[tgt].pos;
                self.fx(at, at, r, NEUTRAL, 0.35, 10);
                for j in self.jungle_victims(at, r) {
                    if j != tgt {
                        self.damage(src, j, dmg * frac, false);
                    }
                    self.slow(j, t, slow);
                }
            }
            Kind::Boss => {
                let (chance, stun, bonus) = BOSS_BASH;
                if self.alive(tgt) && self.rand() < chance {
                    let at = self.units[tgt].pos;
                    self.damage(src, tgt, bonus, false);
                    if self.alive(tgt) {
                        self.stun(tgt, stun);
                        self.fx(at, at, 40., NEUTRAL, 0.6, 7);
                        self.cue(at, Cue::NeutralSkill { src, skill: 3 });
                    }
                }
            }
            _ => {}
        }
    }

    /// A jungle creature or the boss fell to `killer`.
    fn neutral_death(&mut self, v: usize, killer: usize) {
        let vp = self.units[v].pos;
        // summons fight for their owner: the bounty goes to the hero
        let hero = if killer < 10 {
            Some(killer)
        } else {
            self.inner.ex[killer].owner
        };
        let team = hero.map_or(self.units[killer].team, |h| self.units[h].team);
        let e = &mut self.inner.ex[v];
        e.neutral_cast = None;
        e.target = None;
        e.threats.clear();
        match self.units[v].kind {
            Kind::Boss => self.boss_death(v, killer, hero, team),
            Kind::Neutral(n) => {
                let st = NEUTRALS[n % NEUTRALS.len()];
                if let Some(c) = self.inner.ex[v].camp {
                    match hero {
                        Some(_) if team < 2 => self.inner.camps[c].farmed[team] += 1,
                        _ => self.inner.camps[c].other += 1,
                    }
                }
                if let Some(h) = hero.filter(|_| team < 2) {
                    self.bounty(h, st.gold);
                    self.units[h].cs += 1;
                    self.inner.jungle_cs[h] += 1;
                }
                // a creature lane creeps or a tower killed still teaches the
                // heroes near (pulls feed the puller)
                if team < 2 {
                    self.share_xp(team, vp, 1000., st.xp);
                }
            }
            _ => {}
        }
    }

    /// Tharvok fell: bounty and experience to the killing team, the kill on the
    /// news, the Tide Ember (and from the second kill a Deep Pearl) on the ground,
    /// and his return set 8 to 11 minutes off.
    fn boss_death(&mut self, v: usize, killer: usize, hero: Option<usize>, team: usize) {
        let vp = self.units[v].pos;
        let now = self.time;
        let wait = BOSS_RESPAWN.0 + (BOSS_RESPAWN.1 - BOSS_RESPAWN.0) * self.rand();
        let b = &mut self.inner.boss;
        b.unit = None;
        b.next = now + wait;
        b.slain.push((now, team));
        b.known = [(false, now); 2];
        let kills = b.slain.len();
        if team < 2 {
            for j in 0..10 {
                if self.units[j].team == team {
                    let last = if Some(j) == hero { BOSS_BOUNTY.1 } else { 0 };
                    self.bounty(j, BOSS_BOUNTY.0 + last);
                }
            }
            self.share_xp(team, vp, 1400., BOSS_BOUNTY.2);
        }
        let grid = nav::grid();
        self.drop_item(
            TIDE_EMBER,
            grid.nearest_open(vp + vec2(-30., -20.)),
            now + EMBER_LIFE,
        );
        if kills >= 2 {
            self.drop_item(
                DEEP_PEARL,
                grid.nearest_open(vp + vec2(35., 25.)),
                now + 2. * EMBER_LIFE,
            );
        }
        self.fx(vp, vp, 260., NEUTRAL, 1.2, 18);
        self.cue(
            vp,
            Cue::BossSlain {
                team,
                killer: hero.unwrap_or(killer),
            },
        );
        let line = match team {
            0 | 1 => format!("{} slew {BOSS_NAME}", ["Dawn", "Dusk"][team]),
            _ => format!("{BOSS_NAME} fell"),
        };
        self.log(line);
    }

    fn drop_item(&mut self, item: usize, pos: Vec2, fade: f32) {
        let id = self.inner.drop_seq;
        self.inner.drop_seq += 1;
        self.inner.drops.push(Drop {
            id,
            item,
            pos,
            fade,
        });
    }

    /// Hero `v` fell holding the Tide Ember: no death, no bounty, no streak lost;
    /// it rises where it fell in `EMBER_REVIVE` seconds.
    fn ember_save(&mut self, v: usize, killer: usize) {
        let vp = self.units[v].pos;
        let vt = self.units[v].team;
        self.fx(vp, vp, 90., vt, 1.0, 11);
        let spot = nav::grid().nearest_open(vp);
        let e = &mut self.inner.ex[v];
        e.ember = 0.;
        e.ember_spot = Some(spot);
        e.order = Order::Idle;
        e.target = None;
        e.retreat = false;
        e.swing = None;
        e.pearl_t = 0.;
        e.dmg_by = [0.; 10];
        e.assist_by = [0.; 10];
        self.clear_status(v);
        self.units[v].respawn = EMBER_REVIVE;
        self.inner.relics[2] += 1;
        self.cue(vp, Cue::EmberSave { unit: v, killer });
        let name = HEROES[self.hero_kind(v).unwrap_or(0)];
        self.log(format!(
            "{name} ({}) burned the Tide Ember",
            ["Dawn", "Dusk"][vt.min(1)]
        ));
    }

    /// Hero `i` takes ground item `id` if it stands in reach (one Ember at a time).
    pub(crate) fn pick_up(&mut self, i: usize, id: usize) -> bool {
        let Some(k) = self.inner.drops.iter().position(|d| d.id == id) else {
            return false;
        };
        let d = self.inner.drops[k];
        if i >= 10 || !self.alive(i) || self.units[i].pos.distance(d.pos) > PICKUP_RANGE {
            return false;
        }
        if d.item == TIDE_EMBER && self.inner.ex[i].ember > 0. {
            return false;
        }
        self.inner.drops.remove(k);
        match d.item {
            TIDE_EMBER => {
                self.inner.ex[i].ember = d.fade;
                self.inner.relics[0] += 1;
                if self.inner.ex[i].role.is_core() {
                    self.inner.relics[1] += 1;
                }
            }
            _ => self.inner.ex[i].pearls += 1,
        }
        let at = self.units[i].pos;
        self.cue(
            at,
            Cue::Pickup {
                unit: i,
                item: d.item,
            },
        );
        if d.item == TIDE_EMBER {
            let name = HEROES[self.hero_kind(i).unwrap_or(0)];
            let side = ["Dawn", "Dusk"][self.units[i].team.min(1)];
            self.log(format!("{name} ({side}) took the Tide Ember"));
        }
        true
    }

    /// Player: use a Deep Pearl (heals to full over `PEARL_TIME`; damage breaks it).
    pub fn use_pearl(&mut self) -> bool {
        self.use_pearl_by(0)
    }

    /// Hero `i` holds a Pearl and may use it now (alive, items enabled, not already healing).
    pub fn pearl_ready(&self, i: usize) -> bool {
        i < 10
            && self.alive(i)
            && self.winner.is_none()
            && self.inner.ex[i].pearls > 0
            && self.inner.ex[i].pearl_t <= 0.
            && !self.items_disabled(i)
    }

    pub fn use_pearl_by(&mut self, i: usize) -> bool {
        if !self.pearl_ready(i) {
            return false;
        }
        self.inner.relics[3] += 1;
        let e = &mut self.inner.ex[i];
        e.pearls -= 1;
        e.pearl_t = PEARL_TIME;
        let at = self.units[i].pos;
        self.self_fx(i, at, at, 60., PEARL_TIME, 11);
        self.cue(at, Cue::PearlUse { unit: i });
        true
    }

    /// Ground items fade; held Embers fade; Pearls heal.
    fn tick_relics(&mut self, dt: f32) {
        let now = self.time;
        self.inner.drops.retain(|d| d.fade > now);
        for i in 0..10 {
            let alive = self.units[i].hp > 0.;
            let e = &mut self.inner.ex[i];
            if e.ember > 0. && now >= e.ember {
                e.ember = 0.;
                let at = self.units[i].pos;
                self.cue(at, Cue::EmberFade { unit: i });
                continue;
            }
            let e = &mut self.inner.ex[i];
            if e.pearl_t > 0. && alive {
                let step = dt.min(e.pearl_t);
                e.pearl_t -= dt;
                let u = &mut self.units[i];
                u.hp = (u.hp + u.max_hp * step / PEARL_TIME).min(u.max_hp);
                u.mana = (u.mana + u.max_mana * step / PEARL_TIME).min(u.max_mana);
            } else if !alive {
                e.pearl_t = 0.;
            }
        }
    }

    // ---------------------------------------------------------------- bot AI
}

include!("economy.rs");
include!("bot_items.rs");

/// Test-only profiling of the bots' brains: CPU nanoseconds this thread spent in
/// the team planners and bot decisions, and how many bot decisions ran. The
/// self-play report takes both after every tick to budget think time. Nothing in
/// the simulation reads them.
#[cfg(test)]
pub(crate) mod think_clock {
    use std::cell::Cell;
    thread_local! {
        pub static NS: Cell<u64> = const { Cell::new(0) };
        pub static CALLS: Cell<u32> = const { Cell::new(0) };
    }
    /// CPU time this thread has used (ns), so other processes on a busy machine
    /// do not count; wall time where that clock is missing.
    pub fn now() -> u64 {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            #[repr(C)]
            struct Timespec {
                sec: i64,
                nsec: i64,
            }
            extern "C" {
                fn clock_gettime(clock: i32, tp: *mut Timespec) -> i32;
            }
            #[cfg(target_os = "macos")]
            const THREAD_CPU: i32 = 16; // CLOCK_THREAD_CPUTIME_ID
            #[cfg(target_os = "linux")]
            const THREAD_CPU: i32 = 3;
            let mut t = Timespec { sec: 0, nsec: 0 };
            // SAFETY: clock_gettime only writes the timespec we pass.
            if unsafe { clock_gettime(THREAD_CPU, &mut t) } == 0 {
                return t.sec as u64 * 1_000_000_000 + t.nsec as u64;
            }
        }
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        START
            .get_or_init(std::time::Instant::now)
            .elapsed()
            .as_nanos() as u64
    }
    /// (nanoseconds, decisions) since the last call.
    pub fn take() -> (u64, u32) {
        (NS.with(|c| c.replace(0)), CALLS.with(|c| c.replace(0)))
    }
}

include!("laning.rs");
include!("pings.rs");
include!("selfplay.rs");
include!("micro.rs");
include!("lockstep.rs");

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// `cast_now(&mut g, slot, p)` with `p` evaluated first (it may read `g`).
    macro_rules! cast_now {
        ($g:ident, $slot:expr, $p:expr) => {{
            let p = $p;
            cast_now(&mut $g, $slot, p)
        }};
    }

    /// Open ground for hand-built fights: the top lane where it runs east-west,
    /// out of both towers' reach and off every creep's path once `quiet` stops the
    /// waves. (The old lab stood in the river at 1600, 1600, with the forest a few
    /// steps east; `at` maps those old coordinates here.)
    const ARENA: Vec2 = vec2(1000., 490.);
    fn at(x: f32, y: f32) -> Vec2 {
        ARENA + vec2(x - 1600., y - 1600.)
    }

    /// Variant name of a cue ("AttackStart", "Bounty", ...).
    fn cue_name(c: &Cue) -> String {
        let s = format!("{c:?}");
        s.split([' ', '{', '(']).next().unwrap().to_string()
    }

    /// Autopilot match; also tallies every cue the match emitted.
    fn run_counting(hero: usize, seed: u64, limit: f32) -> (Game, BTreeMap<String, usize>) {
        let mut g = Game::with_seed(hero, seed);
        g.inner.autopilot = true;
        let mut seen = 0;
        let mut cues = BTreeMap::new();
        while g.winner.is_none() && g.time < limit {
            g.step(0.1);
            for c in g.cues_since(seen) {
                *cues.entry(cue_name(&c.cue)).or_insert(0) += 1;
            }
            seen = g.inner.cue_seq;
        }
        (g, cues)
    }

    /// `run`, also returning how many active items each hero held at 8:00.
    fn run_sampled(hero: usize, seed: u64, limit: f32) -> (Game, [usize; 10]) {
        let mut g = Game::with_seed(hero, seed);
        g.inner.autopilot = true;
        let mut at8 = [0; 10];
        let mut sampled = false;
        while g.winner.is_none() && g.time < limit {
            g.step(0.1);
            if !sampled && g.time >= 480. {
                sampled = true;
                for (i, n) in at8.iter_mut().enumerate() {
                    *n = ACTIVE_ITEMS.iter().map(|&k| g.units[i].items[k]).sum();
                }
            }
        }
        (g, at8)
    }

    fn summary(g: &Game) -> String {
        let towers: Vec<usize> = (0..2)
            .map(|t| {
                (0..9)
                    .filter(|&k| g.units[STRUCT0 + t * STRUCTS_PER_TEAM + k].hp > 0.)
                    .count()
            })
            .collect();
        format!(
            "t={:.0}s winner={:?} score={:?} towers_left={:?} lvls={:?} cs={:?} dn={:?}",
            g.time,
            g.winner,
            g.score,
            towers,
            g.units[..10].iter().map(|u| u.level).collect::<Vec<_>>(),
            g.units[..10].iter().map(|u| u.cs).collect::<Vec<_>>(),
            g.inner.ex[..10]
                .iter()
                .map(|e| e.denies)
                .collect::<Vec<_>>(),
        )
    }

    /// Sim seconds a test match may run before it counts as undecided.
    const MATCH_LIMIT: f32 = 3600.;

    #[test]
    fn matches_complete_in_target_window() {
        let mut all = BTreeMap::new();
        let mut lengths = vec![];
        for seed in 1..=4u64 {
            let (g, cues) = run_counting(seed as usize % 10, seed * 7717, MATCH_LIMIT);
            println!("{}", summary(&g));
            for (k, v) in cues {
                *all.entry(k).or_insert(0) += v;
            }
            assert!(g.winner.is_some(), "no winner: {}", summary(&g));
            // one match may run short or long (about one in eight ends before 20
            // minutes and one in fifty passes 35, docs/balance.md): each must last
            // 15 minutes and be decided before the cap, and their mean is held to
            // the 20-35 minute window below
            assert!(
                g.time > 900. && g.time < MATCH_LIMIT,
                "length out of range: {}",
                summary(&g)
            );
            lengths.push(g.time);
            assert!(g.score[0] + g.score[1] > 0, "no hero kills");
            assert!(
                g.units[..10].iter().all(|u| u.level >= 8),
                "heroes underleveled"
            );
            assert!(
                g.units[..10]
                    .iter()
                    .any(|u| u.items.iter().sum::<usize>() >= 2),
                "no shopping"
            );
            assert!(
                g.units[..10].iter().map(|u| u.cs).sum::<usize>() > 100,
                "bots are not last hitting"
            );
            assert!(
                g.inner.ex[..10].iter().map(|e| e.denies).sum::<usize>() > 0,
                "bots never deny"
            );
            // bots spend every point they can
            for i in 0..10 {
                let e = &g.inner.ex[i];
                assert!(e.ranks[0] >= 1 && e.points <= 1, "hero {i} skills {e:?}");
            }
        }
        let mean = lengths.iter().sum::<f32>() / lengths.len() as f32;
        assert!(
            (1200. ..=2100.).contains(&mean),
            "mean length {mean:.0} of {lengths:?}"
        );
        println!("cues: {all:?}");
        for name in [
            "AttackStart",
            "AttackRelease",
            "AttackHit",
            "Cast",
            "Death",
            "Bounty",
            "Deny",
            "LevelUp",
            "FirstBlood",
            "MultiKill",
            "Streak",
            "TowerFall",
            "TowerUnderAttack",
            "Victory",
            "Learn",
            "Respawn",
        ] {
            assert!(all.get(name).is_some_and(|&n| n > 0), "no {name} cue");
        }
        assert_eq!(all["FirstBlood"], 4, "one first blood per match");
        assert_eq!(all["Victory"], 4, "one victory per match");
    }

    /// Per-hero results over many seeded autopilot matches.
    #[derive(Default, Debug)]
    struct Roster {
        games: usize,
        decided: usize,
        side_wins: [usize; 2],
        lengths: Vec<f32>,
        /// Per hero id: matches played, won, and totals over them.
        played: [usize; HEROES.len()],
        wins: [usize; HEROES.len()],
        dealt: [f32; HEROES.len()],
        kills: [usize; HEROES.len()],
        deaths: [usize; HEROES.len()],
        casts: [usize; HEROES.len()],
        never_cast: usize,
        /// The Gloamwell: risings, claims per side, risings fought over (both
        /// teams in the ring at once), matches with a fight over it, matches where
        /// both sides claimed it, and active item uses.
        risen: usize,
        claims: [usize; 2],
        fought: usize,
        fought_matches: usize,
        both_claimed: usize,
        item_uses: [usize; ACTIVES],
        actives_held: usize,
        /// Active items held at the end, per hero and item.
        active_by_hero: [[usize; ACTIVES]; HEROES.len()],
        /// The jungle: creatures last-hit by heroes and by others (creeps, towers),
        /// stacks, bot pulls and stacks, per-hero jungle last hits, matches where a
        /// hero farmed the jungle; Tharvok's kills (sim time) per match; Embers
        /// taken / by a core / burned, Pearls drunk.
        jungle_hero: usize,
        jungle_other: usize,
        stacked: usize,
        bot_pulls: usize,
        bot_stacks: usize,
        jungle_by_hero: [usize; HEROES.len()],
        boss_kills: Vec<Vec<f32>>,
        relics: [usize; 4],
        /// Heroes holding 0, 1, 2 or 3 active items at 8:00 and at the end.
        actives_at8: [usize; 4],
        actives_end: [usize; 4],
        /// Hero disables landed (and of them washable roots and silences), deaths,
        /// and deaths within `CC_DEATH_WINDOW` of a disable.
        disables: usize,
        washable: usize,
        hero_deaths: usize,
        cc_deaths: usize,
        /// Per side: Watchlights planted and lost, bot pulls and stacks, Tharvok kills.
        wards: [(usize, usize); 2],
        side_pulls: [(usize, usize); 2],
        side_boss: [usize; 2],
        /// Sim time each hero first owned a completed item, per match it did.
        first_done: [Vec<f32>; HEROES.len()],
        /// Completed items owned at the end (an item built into a bigger one
        /// counts too), per item and per hero.
        made: Vec<usize>,
        made_by_hero: Vec<Vec<usize>>,
    }

    /// Heroes that farm first: Marksman, Vanguard, Assassin, Berserker,
    /// Artillery, Duelist.
    const CORES: [usize; 6] = [0, 1, 4, 7, 9, 11];

    /// Count `k` and the completed items inside it into `made`.
    fn count_made(k: usize, n: usize, made: &mut [usize; ITEM_KINDS]) {
        if n == 0 || ITEMS[k].category != Category::Upgrade {
            return;
        }
        made[k] += n;
        for &p in ITEMS[k].parts {
            count_made(p, n, made);
        }
    }

    /// Play `n` matches (player hero `k % HEROES.len()`, the bots dealt at
    /// random) on all cores.
    fn roster(n: usize, salt: u64) -> Roster {
        let threads = std::thread::available_parallelism().map_or(4, |c| c.get());
        let games: Vec<(Game, [usize; 10])> = std::thread::scope(|s| {
            let jobs: Vec<_> = (0..threads)
                .map(|t| {
                    s.spawn(move || {
                        (t..n)
                            .step_by(threads)
                            .map(|k| {
                                let hero = k % HEROES.len();
                                let (g, at8) =
                                    run_sampled(hero, k as u64 * 7919 + salt, MATCH_LIMIT);
                                if g.winner.is_none() {
                                    println!(
                                        "undecided: hero {} seed {}",
                                        hero,
                                        k as u64 * 7919 + salt
                                    );
                                }
                                (g, at8)
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
        });
        let mut r = Roster {
            made: vec![0; ITEM_KINDS],
            made_by_hero: vec![vec![0; ITEM_KINDS]; HEROES.len()],
            ..Roster::default()
        };
        for (g, at8) in &games {
            for i in 0..10 {
                let e = &g.inner.ex[i];
                r.actives_at8[at8[i].min(3)] += 1;
                let end: usize = ACTIVE_ITEMS.iter().map(|&k| g.units[i].items[k]).sum();
                r.actives_end[end.min(3)] += 1;
                r.disables += e.disables as usize;
                r.washable += e.washable as usize;
                r.hero_deaths += g.units[i].deaths;
                r.cc_deaths += e.cc_deaths as usize;
            }
            r.games += 1;
            r.lengths.push(g.time);
            let sh = &g.inner.shrine;
            r.risen += sh.risen;
            r.claims[0] += sh.claims[0];
            r.claims[1] += sh.claims[1];
            r.fought += sh.contested;
            r.fought_matches += (sh.contested > 0) as usize;
            r.both_claimed += (sh.claims[0] > 0 && sh.claims[1] > 0) as usize;
            for k in 0..ACTIVES {
                r.item_uses[k] += g.inner.item_uses[k];
            }
            for i in 0..10 {
                let h = g.hero_of(i).unwrap();
                for (a, &k) in ACTIVE_ITEMS.iter().enumerate() {
                    r.active_by_hero[h][a] += g.units[i].items[k];
                }
                if let Some(t) = g.purse(i).first_done {
                    r.first_done[h].push(t);
                }
                for k in 0..ITEM_KINDS {
                    let mut made = [0; ITEM_KINDS];
                    count_made(k, g.owned(i, k), &mut made);
                    for c in 0..ITEM_KINDS {
                        r.made[c] += made[c];
                        r.made_by_hero[h][c] += made[c];
                    }
                }
            }
            r.actives_held += (0..10)
                .map(|i| {
                    ACTIVE_ITEMS
                        .iter()
                        .map(|&k| g.units[i].items[k])
                        .sum::<usize>()
                })
                .sum::<usize>();
            for c in &g.inner.camps {
                r.jungle_hero += c.farmed[0] + c.farmed[1];
                r.jungle_other += c.other;
                r.stacked += c.stacked;
            }
            for t in 0..2 {
                r.bot_pulls += g.inner.pulls[t].0;
                r.bot_stacks += g.inner.pulls[t].1;
                r.side_pulls[t].0 += g.inner.pulls[t].0;
                r.side_pulls[t].1 += g.inner.pulls[t].1;
                r.wards[t].0 += g.inner.wards_planted[t];
                r.wards[t].1 += g.inner.wards_broken[t];
            }
            for &(_, team) in &g.inner.boss.slain {
                r.side_boss[team.min(1)] += 1;
            }
            for i in 0..10 {
                r.jungle_by_hero[g.hero_of(i).unwrap()] += g.inner.jungle_cs[i];
            }
            r.boss_kills
                .push(g.inner.boss.slain.iter().map(|k| k.0).collect());
            for k in 0..4 {
                r.relics[k] += g.inner.relics[k];
            }
            if let Some(w) = g.winner {
                r.decided += 1;
                r.side_wins[w] += 1;
            }
            for i in 0..10 {
                let h = g.hero_of(i).unwrap();
                r.played[h] += 1;
                if g.winner == Some(g.units[i].team) {
                    r.wins[h] += 1;
                }
                r.dealt[h] += g.inner.dealt[i];
                r.kills[h] += g.units[i].kills;
                r.deaths[h] += g.units[i].deaths;
                r.casts[h] += g.inner.casts[i];
                if g.inner.casts[i] == 0 {
                    r.never_cast += 1;
                }
            }
        }
        r
    }

    fn print_roster(r: &Roster) {
        let n = r.games as f32;
        let avg = r.lengths.iter().sum::<f32>() / n;
        let (lo, hi) = r
            .lengths
            .iter()
            .fold((f32::MAX, 0f32), |(a, b), &t| (a.min(t), b.max(t)));
        let mut sorted = r.lengths.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let pct = |p: f32| sorted[((sorted.len() - 1) as f32 * p) as usize];
        println!(
            "{} matches, {} decided; Dawn {} / Dusk {}; length avg {:.0}s min {:.0}s max {:.0}s (p10 {:.0}s p50 {:.0}s p90 {:.0}s p99 {:.0}s)",
            r.games, r.decided, r.side_wins[0], r.side_wins[1], avg, lo, hi,
            pct(0.1), pct(0.5), pct(0.9), pct(0.99)
        );
        println!(
            "Gloamwell: {:.1} risings / match, claims Dawn {:.2} / Dusk {:.2} per match, {:.1} fought over per match, fought over in {:.0}% of matches, both sides claimed in {:.0}%",
            r.risen as f32 / n,
            r.claims[0] as f32 / n,
            r.claims[1] as f32 / n,
            r.fought as f32 / n,
            100. * r.fought_matches as f32 / n,
            100. * r.both_claimed as f32 / n,
        );
        println!(
            "Active items: {:.1} held at the end / match; uses / match: {}",
            r.actives_held as f32 / n,
            ACTIVE_ITEMS
                .iter()
                .enumerate()
                .map(|(a, &k)| format!("{} {:.1}", SHOP[k].0, r.item_uses[a] as f32 / n))
                .collect::<Vec<_>>()
                .join(", "),
        );
        let kills: Vec<f32> = r.boss_kills.iter().flatten().copied().collect();
        let firsts: Vec<f32> = r
            .boss_kills
            .iter()
            .filter_map(|k| k.first().copied())
            .collect();
        let mut fs = firsts.clone();
        fs.sort_by(|a, b| a.total_cmp(b));
        let mm = |t: f32| format!("{}:{:02}", (t / 60.) as i32, (t % 60.) as i32);
        println!(
            "Jungle: {:.1} creatures last-hit by heroes / match, {:.1} by creeps and towers; {:.2} stacks / match; bot pulls {:.2} / stacks {:.2} per match",
            r.jungle_hero as f32 / n,
            r.jungle_other as f32 / n,
            r.stacked as f32 / n,
            r.bot_pulls as f32 / n,
            r.bot_stacks as f32 / n,
        );
        println!(
            "By side (Dawn / Dusk) per match: Watchlights planted {:.1} / {:.1}, lost {:.1} / {:.1}; bot pulls {:.2} / {:.2}, stacks {:.2} / {:.2}; Tharvok kills {:.2} / {:.2}",
            r.wards[0].0 as f32 / n,
            r.wards[1].0 as f32 / n,
            r.wards[0].1 as f32 / n,
            r.wards[1].1 as f32 / n,
            r.side_pulls[0].0 as f32 / n,
            r.side_pulls[1].0 as f32 / n,
            r.side_pulls[0].1 as f32 / n,
            r.side_pulls[1].1 as f32 / n,
            r.side_boss[0] as f32 / n,
            r.side_boss[1] as f32 / n,
        );
        println!(
            "Heroes by 0/1/2/3 actives held: at 8:00 {:?}, at the end {:?}; per match: {:.1} hero disables ({:.1} roots and silences), {:.1} hero deaths, {:.1} of them within {:.0} s of a disable",
            r.actives_at8,
            r.actives_end,
            r.disables as f32 / n,
            r.washable as f32 / n,
            r.hero_deaths as f32 / n,
            r.cc_deaths as f32 / n,
            CC_DEATH_WINDOW,
        );
        println!(
            "Tharvok: {:.2} kills / match, slain in {:.0}% of matches; first kill p10 {} p50 {} p90 {}; all kills avg {}; Embers taken {:.2} / match ({:.0}% by a core), burned {:.2}; Pearls drunk {:.2}",
            kills.len() as f32 / n,
            100. * firsts.len() as f32 / n,
            fs.get(fs.len() / 10).map_or("-".into(), |&t| mm(t)),
            fs.get(fs.len() / 2).map_or("-".into(), |&t| mm(t)),
            fs.get(fs.len() * 9 / 10).map_or("-".into(), |&t| mm(t)),
            if kills.is_empty() { "-".into() } else { mm(kills.iter().sum::<f32>() / kills.len() as f32) },
            r.relics[0] as f32 / n,
            100. * r.relics[1] as f32 / (r.relics[0].max(1)) as f32,
            r.relics[2] as f32 / n,
            r.relics[3] as f32 / n,
        );
        println!(
            "| Hero | Matches | Win % | Damage / match | Kills / match | Deaths / match | Casts / match | Charm / Shard / Lantern held % | Jungle last hits / match | First item (median, min) | Top items at the end |"
        );
        println!("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
        for h in 0..HEROES.len() {
            // per match the hero played
            let m = r.played[h].max(1) as f32;
            let (median, first) = first_item(r, h);
            let held: Vec<f32> = (0..3)
                .map(|a| 100. * r.active_by_hero[h][a] as f32 / m)
                .collect();
            let mut top: Vec<usize> = (0..ITEM_KINDS)
                .filter(|&k| r.made_by_hero[h][k] > 0)
                .collect();
            top.sort_by_key(|&k| std::cmp::Reverse(r.made_by_hero[h][k]));
            println!(
                "| {} | {} | {:.1} | {:.0} | {:.1} | {:.1} | {:.0} | {:.0} / {:.0} / {:.0} | {:.1} | {:.1} min, {:.1} min | {} |",
                HEROES[h],
                r.played[h],
                100. * r.wins[h] as f32 / m,
                r.dealt[h] / m,
                r.kills[h] as f32 / m,
                r.deaths[h] as f32 / m,
                r.casts[h] as f32 / m,
                held[0],
                held[1],
                held[2],
                r.jungle_by_hero[h] as f32 / m,
                median / 60.,
                first / 60.,
                top.iter()
                    .take(4)
                    .map(|&k| format!("{} {:.0}%", SHOP[k].0, 100. * r.made_by_hero[h][k] as f32 / m))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
        let total: usize = r.made.iter().sum();
        let mut all: Vec<usize> = (0..ITEM_KINDS)
            .filter(|&k| ITEMS[k].category == Category::Upgrade)
            .collect();
        all.sort_by_key(|&k| std::cmp::Reverse(r.made[k]));
        println!(
            "Completed items at the end ({:.1} / hero): {}",
            total as f32 / (10. * n),
            all.iter()
                .map(|&k| format!(
                    "{} {:.1}%",
                    SHOP[k].0,
                    100. * r.made[k] as f32 / total.max(1) as f32
                ))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }

    /// Median and earliest time hero `h` first owned a completed item (seconds;
    /// infinite when it never did).
    fn first_item(r: &Roster, h: usize) -> (f32, f32) {
        let mut t = r.first_done[h].clone();
        // matches it played and never finished one count as the latest
        t.resize(r.played[h].max(t.len()).max(1), f32::INFINITY);
        t.sort_by(|a, b| a.total_cmp(b));
        (t[t.len() / 2], t[0])
    }

    /// Median time cores first owned a completed item, and the largest share
    /// one completed item has of all those held at the end.
    fn item_pace(r: &Roster) -> (f32, f32) {
        let mut t: Vec<f32> = CORES
            .iter()
            .flat_map(|&h| r.first_done[h].iter().copied())
            .collect();
        let played: usize = CORES.iter().map(|&h| r.played[h]).sum();
        let missing = played.saturating_sub(t.len());
        t.extend(std::iter::repeat_n(f32::INFINITY, missing));
        t.sort_by(|a, b| a.total_cmp(b));
        let total: usize = r.made.iter().sum();
        let top = r.made.iter().copied().max().unwrap_or(0);
        (t[t.len() / 2], top as f32 / total.max(1) as f32)
    }

    #[test]
    fn balance_both_teams_can_win() {
        let r = roster(12, 3);
        print_roster(&r);
        assert_eq!(r.decided, r.games, "a match ran out of time");
        assert!(r.side_wins[0] >= 1 && r.side_wins[1] >= 1, "one-sided");
        let avg = r.lengths.iter().sum::<f32>() / r.games as f32;
        assert!((1200. ..=2100.).contains(&avg), "avg length {avg}");
        assert_eq!(r.never_cast, 0, "a hero never cast a spell");
        let (first, top) = item_pace(&r);
        assert!(
            (360. ..=840.).contains(&first),
            "cores' first completed item at {:.1} min",
            first / 60.
        );
        assert!(
            top <= 0.3,
            "one completed item is {:.0}% of all held",
            top * 100.
        );
    }

    /// Every hero against every other over 400 seeded matches: each hero wins
    /// 35–65% of the matches it plays (ten of the fourteen play each match),
    /// sides stay near even, matches last 20–35 minutes on average (the
    /// pacing docs/balance.md tunes for: a median of 22–27), cores' median first completed
    /// item comes at 7.5–12 minutes and no completed item is more than 22% of
    /// those held at the end.
    /// 400 rather than 200 puts the 43–57% side band's edges near three
    /// standard errors out: with 200, an even matchup misses it about one run
    /// in twenty.
    /// Release builds only (it plays 400 full matches).
    #[test]
    #[cfg_attr(debug_assertions, ignore)]
    fn balance_roster() {
        // ECLIPSE_ROSTER=n plays more matches while tuning
        let n = std::env::var("ECLIPSE_ROSTER")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(400);
        let r = roster(n, 0xB417);
        print_roster(&r);
        let n = r.games as f32;
        assert_eq!(r.decided, r.games, "a match ran out of time");
        let dawn = r.side_wins[0] as f32 / n;
        assert!(
            (0.43..=0.57).contains(&dawn),
            "side bias: Dawn wins {dawn:.2}"
        );
        let avg = r.lengths.iter().sum::<f32>() / n;
        assert!((1200. ..=2100.).contains(&avg), "avg length {avg:.0}");
        for h in 0..HEROES.len() {
            let rate = r.wins[h] as f32 / r.played[h].max(1) as f32;
            assert!(
                (0.35..=0.65).contains(&rate),
                "{} wins {:.0}% of its {} matches",
                HEROES[h],
                rate * 100.,
                r.played[h]
            );
        }
        assert_eq!(r.never_cast, 0, "a hero never cast a spell");
        // cores finish a first completed item at about 8 to 12 minutes, and no
        // completed item crowds out the rest
        let (first, top) = item_pace(&r);
        assert!(
            (450. ..=720.).contains(&first),
            "cores' median first completed item at {:.1} min",
            first / 60.
        );
        assert!(
            top <= 0.22,
            "one completed item is {:.0}% of all held",
            top * 100.
        );
    }

    /// Allied creeps (not summons) within 150 of `team`'s outer tower on `lane`.
    pub(crate) fn creeps_at_outer_tower(g: &Game, team: usize, lane: usize) -> usize {
        let tp = tower_pos(team, lane, 0);
        (FIRST_MINION..g.units.len())
            .filter(|&c| {
                g.units[c].team == team
                    && g.alive(c)
                    && g.inner.ex[c].owner.is_none()
                    && g.units[c].pos.distance(tp) < 150.
            })
            .count()
    }

    /// The outer towers stand on lane waypoint 1: creeps must march past them
    /// rather than pile up behind their own tower (round-2 P0).
    #[test]
    fn creeps_march_past_their_own_outer_towers() {
        for (hero, seed) in [(3usize, 2931u64), (7, 11), (0, 0xC0FF_EE11)] {
            let mut g = Game::with_seed(hero, seed);
            g.inner.autopilot = true;
            for t in [180., 360.] {
                while g.time < t && g.winner.is_none() {
                    g.step(1. / 30.);
                }
                for team in 0..2 {
                    for lane in 0..3 {
                        let n = creeps_at_outer_tower(&g, team, lane);
                        assert!(
                            n < 4,
                            "seed {seed} t={t}: {n} team-{team} creeps stuck at the lane-{lane} outer tower"
                        );
                    }
                }
            }
        }
    }

    /// The height tiers never stop a wave: a lone creep walks each lane from its own
    /// base plateau down the ramp, over the river and up the enemy's ramp to both of
    /// the enemy's towers (outer one razed for the second leg); and in autopilot
    /// matches no lane creep stands stalled, out of any fight, at 3 or 6 minutes.
    #[test]
    fn creeps_cross_the_tiers_to_the_towers_and_none_stall() {
        for team in 0..2 {
            for lane in 0..3 {
                let mut g = quiet(0);
                for team in 0..2 {
                    for lane in 0..3 {
                        for tier in 0..TOWERS_PER_LANE {
                            let s = tower_index(team, lane, tier);
                            g.units[s].pos = tower_pos(team, lane, tier);
                        }
                    }
                }
                g.units[0].pos = fountain(0);
                let start = lane_pt(team, lane, 0).lerp(lane_pt(team, lane, 1), 0.12);
                let c = creep(&mut g, team, Kind::Melee, start);
                g.inner.ex[c].lane = lane;
                g.units[c].max_hp = 1e7;
                g.units[c].hp = 1e7;
                let foe = 1 - team;
                let tower = |tier: usize| tower_index(foe, lane, tier);
                let (outer, mid, inner) = (tower(0), tower(1), tower(2));
                let mut reached = [f32::NAN; 2];
                for t in 0..30 * 240 {
                    g.step(1. / 30.);
                    let d0 = g.units[c].pos.distance(g.units[outer].pos);
                    if reached[0].is_nan() && d0 < 700. {
                        reached[0] = g.time;
                        // raze the outer and mid towers: the creep goes to high ground
                        g.units[outer].hp = 0.;
                        g.on_death(outer, c);
                        g.units[mid].hp = 0.;
                        g.on_death(mid, c);
                    }
                    // the inner tower stands up on the base plateau: the creep has
                    // climbed the ramp when it stands beside it on high ground
                    let up = crate::layout::tier_at(g.units[c].pos) == crate::layout::HIGH;
                    if !reached[0].is_nan()
                        && up
                        && g.units[c].pos.distance(g.units[inner].pos) < 300.
                    {
                        reached[1] = g.time;
                        break;
                    }
                    assert!(
                        t < 30 * 240 - 1,
                        "team {team} lane {lane}: creep stalled at {:?} (outer reached {:?})",
                        g.units[c].pos,
                        reached[0]
                    );
                }
                assert!(
                    crate::layout::tier_at(tower_pos(foe, lane, 2)) == crate::layout::HIGH,
                    "the base tower stands on high ground"
                );
                eprintln!(
                    "team {team} lane {lane}: outer tower at {:.0} s, inner at {:.0} s",
                    reached[0], reached[1]
                );
            }
        }
        for (hero, seed) in [(3usize, 2931u64), (7, 11), (0, 0xC0FF_EE11), (5, 77)] {
            let mut g = Game::with_seed(hero, seed);
            g.inner.autopilot = true;
            for t in [180., 360.] {
                while g.time < t - 6. && g.winner.is_none() {
                    g.step(1. / 30.);
                }
                let lane_creep = |g: &Game, i: usize| {
                    matches!(g.units[i].kind, Kind::Melee | Kind::Ranged)
                        && g.alive(i)
                        && g.inner.ex[i].owner.is_none()
                };
                let before: Vec<(usize, Vec2)> = (FIRST_MINION..g.units.len())
                    .filter(|&i| lane_creep(&g, i))
                    .map(|i| (g.units[i].id, g.units[i].pos))
                    .collect();
                while g.time < t && g.winner.is_none() {
                    g.step(1. / 30.);
                }
                let mut stalled = vec![];
                for i in FIRST_MINION..g.units.len() {
                    if !lane_creep(&g, i) {
                        continue;
                    }
                    let Some(&(_, was)) = before.iter().find(|b| b.0 == g.units[i].id) else {
                        continue;
                    };
                    let p = g.units[i].pos;
                    let team = g.units[i].team;
                    let fighting = g.units.iter().enumerate().any(|(j, u)| {
                        u.team != team
                            && g.alive(j)
                            && u.kind != Kind::Ward
                            && u.pos.distance(p) < 900.
                    });
                    if p.distance(was) < 25. && !fighting {
                        stalled.push((i, p));
                    }
                }
                assert!(
                    stalled.is_empty(),
                    "seed {seed} t={t}: lane creeps stalled out of any fight: {stalled:?}"
                );
            }
        }
    }

    /// Each fountain stands on flat, open ground of its own behind its core: a hero
    /// respawning there is clear of the core's plinth, and the burn ward doesn't
    /// reach the core's centre.
    #[test]
    fn fountains_stand_clear_of_their_cores() {
        let grid = nav::grid();
        for team in 0..2 {
            let f = fountain(team);
            let core = BASES[team];
            let gap = f.distance(core) - body(Kind::Core).0 - body(Kind::Hero(0)).0;
            assert!(
                gap >= 80.,
                "team {team}: fountain only {gap:.0} clear of the core"
            );
            assert!(
                FOUNTAIN_BURN_RADIUS < f.distance(core) && FOUNTAIN_BURN_RADIUS < FOUNTAIN_RADIUS
            );
            assert!(grid.walkable(f), "team {team}: fountain in closed ground");
            let h = crate::layout::elevation_at(core);
            for k in 0..8 {
                let q = f + Vec2::from_angle(k as f32 * 0.785) * 100.;
                let e = crate::layout::elevation_at(q);
                assert!(
                    (e - h).abs() < 1. || e > h,
                    "team {team}: terrace dips to {e:.1} at {q:?}"
                );
            }
        }
        // a hero coming back to life is not pushed out of the core
        let mut g = quiet(0);
        g.units[0].hp = 0.;
        g.units[0].respawn = 0.01;
        steps(&mut g, 0.2);
        assert!(g.alive(0) && g.units[0].pos.distance(fountain(0)) < 1.);
    }

    /// Lane creeps and heroes never stand inside a tower's or core's plinth.
    #[test]
    fn nobody_stands_inside_a_plinth() {
        let mut g = Game::with_seed(0, 7);
        g.inner.autopilot = true;
        let mut worst = f32::MAX;
        for t in 0..30 * 300 {
            g.step(1. / 30.);
            if t % 10 != 0 {
                continue;
            }
            for s in STRUCT0..FIRST_MINION {
                if !g.alive(s) {
                    continue;
                }
                for (i, u) in g.units.iter().enumerate() {
                    if is_struct(u.kind) || u.hp <= 0. || g.inner.ex[i].owner.is_some() {
                        continue;
                    }
                    let room =
                        u.pos.distance(g.units[s].pos) - body(g.units[s].kind).0 - body(u.kind).0;
                    worst = worst.min(room);
                }
            }
        }
        // soft collision lets a crowd press a few units in before it pushes back
        assert!(worst > -16., "a unit stood {:.0} deep in a plinth", -worst);
    }

    #[test]
    fn units_walk_round_structures() {
        // a creep sent straight through a tower comes out on the far side
        let mut g = quiet(0);
        let tp = tower_pos(0, 1, 1);
        let from = tp + vec2(-300., 300.);
        let to = tp + vec2(300., -300.);
        let c = creep(&mut g, 1, Kind::Melee, from);
        for _ in 0..90 {
            g.move_to(c, to, 1. / 30.);
            g.separate();
        }
        assert!(
            g.units[c].pos.distance(to) < 30.,
            "creep stuck at {:?} (tower {tp:?})",
            g.units[c].pos
        );
    }

    /// Heroes ordered between open points all over the map get there round the
    /// forest; one dropped inside a grove steps out; orders into the trees end on
    /// the nearest open ground; nobody walks through a tree.
    #[test]
    fn heroes_path_round_the_forest_and_never_stay_stuck() {
        let grid = nav::grid();
        let mut g = quiet(0);
        g.inner.next_wave = f32::INFINITY;
        let mut seed = 0x5EED_u64;
        let mut open_point = || loop {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let p = vec2(
                ((seed >> 33) % 4600) as f32 + 100.,
                ((seed >> 13) % 4600) as f32 + 100.,
            );
            if grid.walkable(p) {
                return p;
            }
        };
        for trial in 0..30 {
            let (a, b) = (open_point(), open_point());
            g.units[0].pos = a;
            g.order(b, false);
            // a point inside a tower or core ends at its face
            let Order::Move(b) = g.inner.ex[0].order else {
                panic!("no move order");
            };
            let mut t = 0.;
            let mut last = a;
            while g.units[0].pos.distance(b) > 8. && t < 60. {
                // towers on the way must not kill the walker
                g.units[0].hp = g.units[0].max_hp;
                g.step(1. / 30.);
                t += 1. / 30.;
                let p = g.units[0].pos;
                assert!(grid.walkable(p), "trial {trial}: hero in a tree at {p:?}");
                last = p;
            }
            assert!(
                g.units[0].pos.distance(b) <= 8.,
                "trial {trial}: {a:?} -> {b:?} stuck at {last:?} after {t:.0}s"
            );
        }
        // dropped in a grove: out within a tick
        let tree = crate::layout::lay()
            .props
            .iter()
            .find(|p| p.2 <= 2 && !grid.walkable(p.0))
            .unwrap()
            .0;
        g.units[0].pos = tree;
        g.step(1. / 30.);
        assert!(grid.walkable(g.units[0].pos));
        assert!(g.units[0].pos.distance(tree) < 120.);
        // a move order into the trees ends at the nearest open ground
        g.order(tree, false);
        let Order::Move(q) = g.inner.ex[0].order else {
            panic!("no move order");
        };
        assert!(grid.walkable(q) && q.distance(tree) < 120.);
    }

    /// In a full bot match nobody stands in a tree after a tick, and no hero
    /// with somewhere to go stands still for long (round-2 P1 walkability).
    #[test]
    fn bots_never_stand_in_trees_or_stall() {
        let grid = nav::grid();
        let mut g = Game::with_seed(4, 99);
        g.inner.autopilot = true;
        let mut since = [0f32; 10];
        let mut anchor: Vec<Vec2> = g.units[..10].iter().map(|u| u.pos).collect();
        while g.winner.is_none() && g.time < 900. {
            g.step(1. / 30.);
            for (k, u) in g.units.iter().enumerate() {
                // Vespera's Familiars fly over the trees
                if u.hp > 0. && !is_struct(u.kind) && !g.flies(k) {
                    assert!(grid.walkable(u.pos), "unit {k} in a tree at {:?}", u.pos);
                }
            }
            for i in 0..10 {
                let e = &g.inner.ex[i];
                let going = match e.order {
                    Order::Move(p) | Order::AttackMove(p) => g.units[i].pos.distance(p) > 50.,
                    _ => false,
                };
                let held = e.stun > 0. || e.root > 0. || e.channel > 0. || e.casting.is_some();
                // a ranged hero trading blows from where it stands is busy, not stuck
                let fighting = e.swing.is_some() || e.atk_cd > 0.;
                if !going
                    || held
                    || fighting
                    || g.units[i].hp <= 0.
                    || g.units[i].pos.distance(anchor[i]) > 30.
                {
                    since[i] = g.time;
                    anchor[i] = g.units[i].pos;
                }
                assert!(
                    g.time - since[i] < 6.,
                    "hero {i} stalled at {:?} with {:?} since {:.0}s",
                    g.units[i].pos,
                    g.inner.ex[i].order,
                    since[i]
                );
            }
        }
    }

    #[test]
    fn escape_cancels_chase_and_ground_clicks_are_precise() {
        let (mut g, j) = duel(0);
        let p = g.units[j].pos;
        g.order(p + vec2(55., 0.), false);
        assert!(matches!(g.inner.ex[0].order, Order::Move(_)));
        g.order(p, false);
        assert!(matches!(g.inner.ex[0].order, Order::Attack(..)));
        // the Wayglass Shard (the one ground escape left) drops the chase
        g.units[0].items[WAYGLASS] = 1;
        assert!(g.use_item_by(0, 1, BASES[0]));
        assert!(!matches!(g.inner.ex[0].order, Order::Attack(..)));
    }

    #[test]
    fn ground_orders_never_repick_units_and_redirects_drop_routes() {
        let (mut g, j) = duel(0);
        let p = g.units[j].pos;
        g.inner.ex[0].plan = Plan {
            goal: p,
            target: p,
            made: true,
            ..Plan::default()
        };
        g.order_ground(p, false);
        assert!(matches!(g.inner.ex[0].order, Order::Move(at) if at == p));
        assert!(!g.inner.ex[0].plan.made);
        g.order_ground(p, true);
        assert!(matches!(g.inner.ex[0].order, Order::AttackMove(at) if at == p));
        g.order(p, false);
        assert!(matches!(g.inner.ex[0].order, Order::Attack(unit, _) if unit == j));
    }

    #[test]
    fn human_moves_finish_calm_and_attack_move_keeps_a_forward_corridor() {
        let dir = vec2(1., -1.).normalize();
        let start = vec2(2200., 2600.);
        let destination = start + dir * 520.;
        let mut g = quiet(10);
        g.units[0].pos = start;
        let rear = creep(
            &mut g,
            1,
            Kind::Melee,
            destination - dir * 280. + dir.perp() * 160.,
        );
        g.inner.ex[rear].stun = 1e6;
        g.order_ground(destination, false);
        for _ in 0..30 * 12 {
            g.step(1. / 30.);
            if matches!(g.inner.ex[0].order, Order::Idle) {
                break;
            }
        }
        assert!(g.units[0].pos.distance(destination) < 8.);
        assert!(g.units[0].pos.distance(g.units[rear].pos) > 250.);
        assert!(g.inner.ex[0].calm && g.inner.ex[0].target.is_none());
        let arrived = g.units[0].pos;
        steps(&mut g, 3.);
        assert!(
            g.units[0].pos.distance(arrived) < 0.01,
            "plain move chased rear creep"
        );
        assert!(
            g.inner.ex[0].target.is_none(),
            "unexpected calm target {:?}, hero {:?}, rear {} at {:?}",
            g.inner.ex[0].target,
            g.units[0].pos,
            rear,
            g.units[rear].pos
        );
        g.stop();
        let before = g.units[0].pos.distance(g.units[rear].pos);
        steps(&mut g, 0.5);
        assert!(!g.inner.ex[0].calm);
        assert!(
            g.units[0].pos.distance(g.units[rear].pos) < before,
            "S did not reactivate idle"
        );
        g.hold();
        g.units[rear].pos = g.units[0].pos + dir * 100.;
        g.update_sight();
        let held = g.units[0].pos;
        steps(&mut g, 0.3);
        assert_eq!(g.units[0].pos, held, "D left hold position");
        assert_eq!(g.inner.ex[0].target, Some(g.tag(rear)));

        let mut front = quiet(10);
        front.units[0].pos = start;
        let foe = creep(&mut front, 1, Kind::Melee, start + dir * 400.);
        front.inner.ex[foe].stun = 1e6;
        front.order_ground(start + dir * 900., true);
        steps(&mut front, 0.1);
        assert_eq!(front.inner.ex[0].target, Some(front.tag(foe)));
        front.units[foe].pos = front.units[0].pos - dir * 320.;
        front.update_sight();
        let before = front.units[0].pos;
        steps(&mut front, 0.1);
        assert!(
            front.inner.ex[0].target.is_none(),
            "circling behind retained a chase"
        );
        assert!((front.units[0].pos - before).dot(dir) > 0.);

        let mut rear_only = quiet(10);
        rear_only.units[0].pos = start;
        let foe = creep(&mut rear_only, 1, Kind::Melee, start - dir * 320.);
        rear_only.inner.ex[foe].stun = 1e6;
        rear_only.order_ground(start + dir * 900., true);
        let before = rear_only.units[0].pos;
        steps(&mut rear_only, 0.3);
        assert!(rear_only.inner.ex[0].target.is_none());
        assert!(
            (rear_only.units[0].pos - before).dot(dir) > 0.,
            "attack-move backed up"
        );

        rear_only.order_ground(rear_only.units[0].pos + dir * 0.1, false);
        rear_only.step(1. / 30.);
        assert!(matches!(rear_only.inner.ex[0].order, Order::Idle));
        assert!(rear_only.inner.ex[0].calm && rear_only.inner.ex[0].target.is_none());

        let grid = nav::grid();
        let a = grid.nearest_open(vec2(700., 3300.));
        let mut pair = None;
        'detour: for reach in [200., 300., 400.] {
            for n in 0..24 {
                let b = grid.nearest_open(
                    a + Vec2::from_angle(n as f32 * std::f32::consts::TAU / 24.) * reach,
                );
                if a.distance(b) < 430. && !grid.line_clear(a, b) {
                    pair = Some(b);
                    break 'detour;
                }
            }
        }
        let b = pair.expect("no short obstructed attack-move route");
        let mut detour = quiet(10);
        detour.units[0].pos = a;
        detour.units[1].pos = b;
        let foe = creep(&mut detour, 1, Kind::Melee, b);
        detour.inner.ex[foe].stun = 1e6;
        detour.order_ground(b + (b - a).normalize() * 300., true);
        detour.step(1. / 30.);
        assert_eq!(detour.inner.ex[0].target, Some(detour.tag(foe)));
        assert!(
            !detour.inner.ex[0].plan.corners.is_empty(),
            "detour fixture has no corner"
        );
    }

    #[test]
    fn protected_structure_discs_still_accept_resolved_ground_goals() {
        let mut g = quiet(0);
        for s in [tower_index(1, 0, 1), core_index(1)] {
            assert!(g.invulnerable(s));
            let c = g.units[s].pos;
            g.units[0].pos = nav::grid().nearest_open(c + vec2(350., 0.));
            g.order_ground(c, false);
            let Order::Move(goal) = g.inner.ex[0].order else {
                panic!("protected ground click became {:?}", g.inner.ex[0].order)
            };
            assert!(nav::grid().walkable(goal));
            assert!(goal.distance(c) >= body(g.units[s].kind).0 + 20.);
            assert!(goal.distance(c) < 250.);
        }
    }

    #[test]
    fn skyfall_honours_a_ground_order_given_after_takeoff() {
        let (mut g, _) = lab(10);
        let spot = g.units[0].pos + vec2(550., 0.);
        {
            let e = &mut g.inner.ex[0];
            e.order = Order::Idle;
            e.aloft = 0.5;
            e.aloft_to = spot;
            e.aloft_dmg = 0.;
            e.aloft_stun = 0.;
        }
        let goal = spot + vec2(300., 0.);
        g.order_ground(goal, false);
        steps(&mut g, 1.1);
        let Order::Move(resolved) = g.inner.ex[0].order else {
            panic!(
                "post-takeoff order lost at landing: {:?}",
                g.inner.ex[0].order
            )
        };
        assert!(resolved.distance(goal) < 1.);
        let landed = g.units[0].pos;
        steps(&mut g, 0.4);
        assert!(g.units[0].pos.distance(landed) > 30.);
    }

    #[test]
    fn cast_walk_uses_reachable_range_stand_points_and_first_corners() {
        let grid = nav::grid();
        let (a, b) = (
            grid.nearest_open(vec2(700., 3300.)),
            grid.nearest_open(vec2(1500., 2600.)),
        );
        let mut g = quiet(12);
        g.units[0].pos = a;
        let route = g.cast_walk(0, 0, b, None).unwrap();
        assert!(grid.walkable(route.stand));
        assert!(grid.walkable(route.first));
        assert!(grid.line_clear(a, route.first));
        assert!(route.stand.distance(b) <= 800. - 8. + nav::CELL);
        assert!(route.first.distance(a) < b.distance(a));

        g.units[5].pos = b;
        let moving = g.cast_walk(0, 0, b, Some(5)).unwrap();
        let allowance = 800. + radius(g.units[5].kind) + 30.;
        assert!(moving.stand.distance(b) <= allowance + nav::CELL);
        g.units[5].pos = grid.nearest_open(b + vec2(150., 0.));
        let moved = g.cast_walk(0, 0, b, Some(5)).unwrap();
        assert_ne!(moving.stand, moved.stand);
    }

    #[test]
    fn cast_walk_measures_the_stand_point_from_the_original_aim_disc() {
        let grid = nav::grid();
        let from = grid.nearest_open(vec2(700., 3300.));
        let mut g = quiet(2);
        g.units[0].pos = from;
        let allowance = 800. - 8.;
        let mut checked = 0;
        for k in 0..96 {
            let aim = from + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 96.) * 805.;
            if grid.walkable(aim) {
                continue;
            }
            let edge = g.ground(from, aim);
            if edge.distance(from) < 700. || edge.distance(from) >= allowance {
                continue;
            }
            let route = g.cast_walk(0, 0, aim, None).unwrap();
            assert!(route.stand.distance(aim) <= allowance + nav::CELL);
            assert!(
                route.stand.distance(from) > 0.,
                "stand point went behind the caster: from={from} aim={aim} edge={edge} route={route:?}"
            );
            assert!(grid.walkable(route.stand));
            checked += 1;
        }
        assert!(checked > 0, "no near-edge tree aim found");
    }

    #[test]
    fn obstructed_straight_segments_replan_and_lost_chases_use_last_sight() {
        let grid = nav::grid();
        let (a, b) = (
            grid.nearest_open(vec2(700., 3300.)),
            grid.nearest_open(vec2(1500., 2600.)),
        );
        let mut g = quiet(0);
        g.units[0].pos = a;
        let _ = g.waypoint(0, b, 0.);
        assert!(!g.inner.ex[0].plan.corners.is_empty());
        g.inner.ex[0].plan.corners.clear();
        g.inner.ex[0].plan.at = g.time;
        let _ = g.waypoint(0, b, 0.);
        assert!(!g.inner.ex[0].plan.corners.is_empty());

        let mut g = quiet(0);
        let last = g.units[0].pos + vec2(300., 0.);
        g.units[5].pos = last;
        g.update_sight();
        g.order(last, false);
        g.step(1. / 30.);
        assert_eq!(g.inner.ex[0].chase_last, Some((5, g.units[5].id, last)));
        g.units[5].pos = fountain(1);
        g.inner.ex[5].invis = 5.;
        g.step(1. / 30.);
        assert!(matches!(g.inner.ex[0].order, Order::Move(to) if to == last));
        assert!(g
            .cues_since(0)
            .any(|c| c.pos == last && matches!(c.cue, Cue::TargetLost { src: 0 })));
    }

    #[test]
    fn lost_target_marks_the_shortened_destination_and_stops_calmly() {
        let mut g = quiet(10);
        let from = vec2(1000., 490.);
        let last = from + vec2(900., 0.);
        g.units[0].pos = from;
        g.units[1].pos = last;
        g.units[5].pos = last;
        g.update_sight();
        assert!(!g.hidden(5, 0));
        g.order(last, false);
        g.step(1. / 30.);
        let chase_from = g.units[0].pos;
        g.units[5].pos = fountain(1);
        g.inner.ex[5].invis = 5.;
        let seq = g.inner.cue_seq;
        g.step(1. / 30.);
        let Order::Move(to) = g.inner.ex[0].order else {
            panic!("lost target did not resolve to a move")
        };
        assert!(
            to.distance(chase_from) <= 600.01,
            "from {chase_from:?}, last {last:?}, resolved {to:?}, distance {}",
            to.distance(chase_from)
        );
        assert!(to.distance(last) >= 250.);
        assert!(g
            .cues_since(seq)
            .any(|c| c.pos == to && matches!(c.cue, Cue::TargetLost { src: 0 })));
        steps(&mut g, 5.);
        assert!(g.units[0].pos.distance(to) < 8.);
        assert!(matches!(g.inner.ex[0].order, Order::Idle));
        assert!(g.inner.ex[0].calm && g.inner.ex[0].target.is_none());
    }

    #[test]
    fn a_small_turn_behind_trees_replans_the_new_endpoint() {
        let grid = nav::grid();
        let a = grid.nearest_open(vec2(700., 3300.));
        let mut pair = None;
        'search: for reach in [180., 260., 340., 480.] {
            for k in 0..48 {
                let b = grid.nearest_open(
                    a + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 48.) * reach,
                );
                if !grid.line_clear(a, b) {
                    continue;
                }
                for j in 0..24 {
                    let c = grid.nearest_open(
                        b + Vec2::from_angle(j as f32 * std::f32::consts::TAU / 24.) * 30.,
                    );
                    if b.distance(c) <= 40. && !grid.line_clear(a, c) {
                        pair = Some((b, c));
                        break 'search;
                    }
                }
            }
        }
        let (b, c) = pair.expect("no small turn behind a tree found");
        let mut g = quiet(0);
        g.units[0].pos = a;
        let _ = g.waypoint(0, b, 0.);
        assert!(g.inner.ex[0].plan.corners.is_empty());
        g.inner.ex[0].plan.at = g.time;
        g.inner.ex[0].order = Order::Attack(5, g.units[5].id);
        let _ = g.waypoint(0, c, 0.);
        assert_eq!(g.inner.ex[0].plan.goal, c);
        assert!(!g.inner.ex[0].plan.corners.is_empty());
    }

    #[test]
    fn corners_require_clear_successors_and_stuck_replans_have_a_cooldown() {
        let grid = nav::grid();
        let dir = vec2(1., -1.).normalize();
        let a = vec2(2200., 2600.);
        let b = a + dir * 400.;
        assert!(grid.line_clear(a, b));
        let mut g = quiet(0);
        g.units[0].pos = a;
        g.inner.ex[0].order = Order::Move(b);
        let _ = g.waypoint(0, b, 0.);
        g.inner.ex[0].plan.corners = vec![a + dir * 4., a + dir * 40., a + dir * 80., b];
        let next = g.waypoint(0, b, 0.);
        assert_eq!(next, b, "visible successive corners were not consumed");

        let mut blocked = None;
        'cells: for k in 0..nav::N * nav::N {
            let p = (vec2((k % nav::N) as f32, (k / nav::N) as f32) + Vec2::splat(0.5)) * nav::CELL;
            if !grid.open_cell(k % nav::N, k / nav::N) {
                continue;
            }
            for d in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
                let first = p + d * 4.;
                let second = p + d * 2. * nav::CELL;
                if grid.walkable(first)
                    && !grid.walkable(p + d * nav::CELL)
                    && grid.walkable(second)
                    && grid.line_clear(p, first)
                {
                    blocked = Some((p, first, second));
                    break 'cells;
                }
            }
        }
        let (p, first, second) = blocked.expect("no blocked successor fixture");
        g.units[0].pos = p;
        g.inner.ex[0].order = Order::Move(b);
        g.inner.ex[0].plan = Plan {
            goal: b,
            target: b,
            at: g.time,
            corners: vec![first, second],
            made: true,
            key: (1, 0, 0),
            progress_pos: p,
            progress_at: g.time,
            ..Plan::default()
        };
        assert_eq!(
            g.waypoint(0, b, 0.),
            first,
            "near corner skipped into a blocked segment"
        );

        g.units[0].pos = a;
        g.inner.ex[0].order = Order::Move(b);
        g.inner.ex[0].plan = Plan {
            goal: b,
            target: b,
            at: g.time,
            made: true,
            key: (1, 0, 0),
            progress_pos: a,
            progress_at: g.time - 0.6,
            ..Plan::default()
        };
        let _ = g.waypoint(0, b, 0.);
        assert_eq!(g.inner.ex[0].plan.at, g.time);
        assert_eq!(g.inner.ex[0].plan.replan_after, g.time + 0.75);
        g.inner.ex[0].plan.at = g.time - 0.1;
        g.inner.ex[0].plan.progress_at = g.time - 0.6;
        let at = g.inner.ex[0].plan.at;
        let _ = g.waypoint(0, b, 0.);
        assert_eq!(
            g.inner.ex[0].plan.at, at,
            "stuck replan ignored its cooldown"
        );
        g.inner.ex[0].root = 1.;
        g.walk(0, b, 0., 1. / 30.);
        assert_eq!(g.inner.ex[0].plan.at, at, "rooted unit replanned");
        g.inner.ex[0].root = 0.;
        let id = g.units[5].id;
        g.inner.ex[0].order = Order::Attack(5, id);
        let _ = g.waypoint(0, b, 0.);
        assert_eq!(g.inner.ex[0].plan.key, (2, 5, id));
    }

    #[test]
    fn kills_denies_and_visible_airborne_targets_never_start_a_lost_sight_chase() {
        for airborne in [false, true] {
            let mut g = quiet(0);
            let last = g.units[0].pos + vec2(300., 0.);
            g.units[5].pos = last;
            g.update_sight();
            g.order(last, false);
            g.step(1. / 30.);
            assert_eq!(g.inner.ex[0].chase_last, Some((5, g.units[5].id, last)));
            if airborne {
                g.inner.ex[5].aloft = 2.;
            } else {
                g.damage(0, 5, 1e7, false);
            }
            let seq = g.inner.cue_seq;
            g.step(1. / 30.);
            assert!(
                !matches!(g.inner.ex[0].order, Order::Move(_)),
                "airborne={airborne}"
            );
            assert!(!g
                .cues_since(seq)
                .any(|c| matches!(c.cue, Cue::TargetLost { src: 0 })));
            assert_eq!(g.inner.ex[0].chase_last, None);
        }

        let mut g = quiet(0);
        let last = g.units[0].pos + vec2(300., 0.);
        let ally = creep(&mut g, 0, Kind::Melee, last);
        g.units[ally].hp = 0.2 * g.units[ally].max_hp;
        g.order(last, false);
        g.step(1. / 30.);
        assert_eq!(
            g.inner.ex[0].chase_last,
            Some((ally, g.units[ally].id, last))
        );
        g.damage(0, ally, 1e7, false);
        let seq = g.inner.cue_seq;
        g.step(1. / 30.);
        assert!(!matches!(g.inner.ex[0].order, Order::Move(_)));
        assert!(!g
            .cues_since(seq)
            .any(|c| matches!(c.cue, Cue::TargetLost { src: 0 })));
    }

    #[test]
    fn tower_warns_before_damage_and_practice_records_actual_loss() {
        let mut g = Game::new(0);
        let tower = tower_index(1, 1, 0);
        g.units[0].pos = g.units[tower].pos + vec2(-400., 0.);
        g.inner.ex[0].order = Order::Hold;
        g.inner.practice = true;
        let hp = g.units[0].hp;
        g.act_struct(tower, 0.03);
        assert_eq!(g.structure_lock(), Some(tower));
        assert_eq!(g.units[0].hp, hp);
        let t0 = g.time;
        while g.inner.hits.is_empty() && g.time - t0 < 5. {
            g.step(1. / 30.);
        }
        // telegraph, attack point and projectile flight all come before the hit
        let delay = g.time - t0;
        assert!(delay > 1.15 + 0.25 + 0.4, "tower hit after {delay:.2}s");
        assert_eq!(g.inner.hits[0].source, "Tower");
        // a 170 tower shot, cut to 60% in practice
        assert!((g.inner.hits[0].amount - 102.).abs() < 0.01);
    }

    fn combat_spot(g: &mut Game) -> Vec2 {
        // Keep the long-open lane used by the combat fixtures clear of the new T1.
        g.units[tower_index(1, 0, 0)].pos = vec2(4300., 4300.);
        vec2(1000., 490.)
    }

    fn duel(hero: usize) -> (Game, usize) {
        let mut g = Game::with_seed(hero, 5);
        let p = combat_spot(&mut g);
        g.units[0].pos = p;
        g.inner.next_wave = f32::INFINITY;
        g.units[0].level = 6;
        g.recompute(0);
        g.units[0].hp = g.units[0].max_hp;
        g.units[0].mana = 10_000.;
        g.inner.ex[0].ranks = [1; 4];
        let e = 5;
        g.units[e].pos = p + vec2(200., 0.);
        (g, e)
    }

    /// The player at `ARENA`, every bot frozen at its fountain, no creep waves.
    fn quiet(hero: usize) -> Game {
        let mut g = Game::with_seed(hero, 5);
        g.units[0].pos = ARENA;
        g.inner.next_wave = f32::INFINITY;
        for i in 1..10 {
            g.inner.ex[i].stun = 1e6;
        }
        g.units[tower_index(1, 0, 0)].pos = vec2(4300., 4300.);
        empty_handed(&mut g);
        g
    }

    /// Take every hero's starting Lodestar Scroll away (and its booking), for
    /// tests that count inventory slots from an empty bag.
    fn empty_handed(g: &mut Game) {
        for i in 0..10 {
            g.units[i].items[LODESTAR] = 0;
            g.inner.purse[i].tp_scrolls = 0;
            g.inner.purse[i].ledger.granted = 0;
            g.sync_slots(i);
        }
    }

    /// A lane creep with wave-one stats.
    fn creep(g: &mut Game, team: usize, kind: Kind, pos: Vec2) -> usize {
        let i = g.push(team, kind, pos);
        let u = &mut g.units[i];
        let (hp, dmg, range) = if kind == Kind::Melee {
            (420., 17., 70.)
        } else {
            (290., 25., 420.)
        };
        u.max_hp = hp;
        u.hp = hp;
        u.damage = dmg;
        u.range = range;
        g.inner.ex[i].lane = 1;
        g.inner.ex[i].wp = 1;
        i
    }

    fn cues(g: &Game) -> Vec<Cue> {
        g.cues_since(0).map(|c| c.cue).collect()
    }

    fn steps(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds * 30.).round() as usize {
            g.step(1. / 30.);
        }
    }

    /// Player cast that also plays out the cast point, so the spell has fired
    /// when it returns true.
    fn cast_now(g: &mut Game, slot: usize, p: Vec2) -> bool {
        if !g.cast(slot, p) {
            return false;
        }
        for _ in 0..30 {
            if g.inner.ex[0].casting.is_none() {
                break;
            }
            g.step(1. / 30.);
        }
        g.inner.ex[0].casting.is_none()
    }

    // ------------------------------------------------------------ high ground

    /// Dawn's top-lane ledge: (a mid point at the ramp's foot on the lane, a high point
    /// on the ledge beyond the ramp's top). No tower covers either.
    fn ledge_spots() -> (Vec2, Vec2) {
        let r = crate::layout::tiers::ramps()[6];
        let foot = r.c + r.dir * (r.half_len + 30.);
        let top = r.c - r.dir * (r.half_len + 60.);
        assert_eq!(crate::layout::tier_at(foot), crate::layout::MID);
        assert_eq!(crate::layout::tier_at(top), crate::layout::HIGH);
        (foot, top)
    }

    #[test]
    fn high_ground_is_dark_from_below_until_a_unit_stands_up_there() {
        let mut g = quiet(0);
        for s in STRUCT0..FIRST_MINION {
            g.units[s].hp = 0.;
        }
        let (foot, top) = ledge_spots();
        let side = vec2(0., 60.);
        g.units[0].pos = foot;
        g.units[5].pos = top;
        g.update_sight();
        assert!(g.hidden(5, 0), "Dawn sees up onto the ledge from the lane");
        assert!(!g.sees(0, top) && g.sees(0, foot));
        // the enemy on the ledge sees down
        assert!(!g.hidden(0, 1), "Dusk can't see down from the ledge");
        // a Dawn hero on the ledge lights it for the whole team
        g.units[1].pos = top + side;
        g.update_sight();
        assert!(!g.hidden(5, 0) && g.sees(0, top));
        g.units[1].pos = fountain(0);
        g.update_sight();
        assert!(g.hidden(5, 0));
        // from the river nobody sees up its banks; from the bank, the river is in view
        let river = vec2(2088., 2136.);
        let across = vec2(0.646, -0.764);
        let bank = (120..300)
            .step_by(8)
            .map(|d| river + across * d as f32)
            .find(|&p| nav::grid().walkable(p) && crate::layout::tier_at(p) == crate::layout::MID)
            .expect("open bank beside the river");
        assert_eq!(crate::layout::tier_at(river), crate::layout::LOW);
        assert_eq!(crate::layout::tier_at(bank), crate::layout::MID);
        g.units[0].pos = river;
        g.units[5].pos = bank;
        g.update_sight();
        assert!(g.hidden(5, 0), "the river sees up its bank");
        assert!(!g.hidden(0, 1), "the bank doesn't see the river");
    }

    #[test]
    fn self_buffs_do_not_reveal_the_caster_downhill() {
        let (mut g, _) = lab(11);
        let (foot, top) = ledge_spots();
        g.units[0].pos = top;
        assert!(g.fire(0, 1, foot, None));
        assert_eq!(g.inner.ex[0].revealed, [0.; 2]);

        let (mut g, _) = lab(13);
        g.units[0].pos = top;
        assert!(g.fire(0, 1, foot, Some(0)));
        assert_eq!(g.inner.ex[0].revealed, [0.; 2]);
    }

    #[test]
    fn attacking_down_from_high_ground_reveals_the_attacker_for_a_moment() {
        let mut g = quiet(0);
        let (foot, top) = ledge_spots();
        g.units[0].pos = fountain(0);
        let below = creep(&mut g, 0, Kind::Melee, foot);
        g.inner.ex[below].stun = 1e6;
        g.units[below].hp = 1e6;
        let above = creep(&mut g, 1, Kind::Ranged, foot.lerp(top, 0.85));
        assert_eq!(g.tier(above), crate::layout::HIGH);
        g.update_sight();
        assert!(g.hidden(above, 0));
        let mut released = None;
        for _ in 0..90 {
            g.step(1. / 30.);
            if g.cues_since(0)
                .any(|c| matches!(c.cue, Cue::AttackRelease { src, .. } if src == above))
            {
                released = Some(g.time);
                break;
            }
        }
        let t0 = released.expect("the creep on the ledge never attacked down");
        assert!(!g.hidden(above, 0), "the attacker stays hidden from below");
        assert!((g.inner.ex[above].revealed[0] - (t0 + HIGH_GROUND_REVEAL)).abs() < 0.05);
        // after the reveal runs out (the attacker held still) it is dark again
        g.inner.ex[above].stun = 1e6;
        steps(&mut g, HIGH_GROUND_REVEAL + 0.3);
        assert!(
            g.hidden(above, 0),
            "still seen {:.1} s after its last attack",
            g.time - t0
        );
        // an attack on the same tier reveals nothing
        g.units[above].pos = foot + vec2(0., -200.);
        g.inner.ex[above].stun = 0.;
        g.inner.ex[above].revealed = [0.; 2];
        steps(&mut g, 2.);
        assert!(g.inner.ex[above].revealed[0] <= 0.);
    }

    /// Basic attacks counted over many swings: (misses, hits).
    fn swing_tally(attacker_at: Vec2, target_at: Vec2, seconds: f32) -> (usize, usize) {
        let mut g = quiet(0);
        g.units[0].pos = fountain(0);
        let target = creep(&mut g, 1, Kind::Melee, target_at);
        g.inner.ex[target].stun = 1e6;
        g.units[target].hp = 1e9;
        g.units[target].max_hp = 1e9;
        // Dawn sees the target wherever it stands (as a ward would show it)
        g.inner.ex[target].revealed[0] = f32::INFINITY;
        let side = vec2(0., 1.);
        let shooters: Vec<usize> = (0..8)
            .map(|k| {
                creep(
                    &mut g,
                    0,
                    Kind::Ranged,
                    attacker_at + side * (k as f32 - 3.5) * 22.,
                )
            })
            .collect();
        let (mut miss, mut hit) = (0, 0);
        let mut seen = g.inner.cue_seq;
        for _ in 0..(seconds * 30.) as usize {
            g.step(1. / 30.);
            for c in g.cues_since(seen) {
                match c.cue {
                    Cue::Miss { src, tgt, .. } if shooters.contains(&src) && tgt == target => {
                        miss += 1
                    }
                    Cue::AttackHit { src, tgt } if shooters.contains(&src) && tgt == target => {
                        hit += 1
                    }
                    _ => {}
                }
            }
            seen = g.inner.cue_seq;
        }
        (miss, hit)
    }

    #[test]
    fn uphill_attacks_miss_a_quarter_of_the_time_and_no_others_do() {
        let (foot, top) = ledge_spots();
        // up the ledge: about one in four misses
        let (m, h) = swing_tally(foot, top, 80.);
        let rate = m as f32 / (m + h) as f32;
        println!(
            "uphill: {m} misses of {} attacks ({:.1}%)",
            m + h,
            rate * 100.
        );
        assert!(m + h > 500, "only {} attacks", m + h);
        assert!(
            (0.21..=0.29).contains(&rate),
            "uphill miss rate {:.1}%",
            rate * 100.
        );
        // flat ground and downhill never miss
        let (m, h) = swing_tally(foot + vec2(0., -150.), foot + vec2(0., 150.), 20.);
        assert!(m == 0 && h > 100, "flat: {m} misses of {}", m + h);
        let (m, h) = swing_tally(top, foot, 20.);
        assert!(m == 0 && h > 100, "downhill: {m} misses of {}", m + h);
    }

    /// Tharvok's pit is low ground: from its rim heroes see him and strike down at him
    /// without a miss, while his blows up at the rim miss about one in four; a hero down
    /// in the pit doesn't see up onto the rim.
    #[test]
    fn tharvok_swings_up_out_of_his_pit_and_is_seen_from_its_rim() {
        let mut g = quiet(0);
        let b = g.boss_unit().expect("Tharvok stands from the start");
        assert_eq!(g.tier(b), crate::layout::LOW);
        let grid = nav::grid();
        // a point on the rim off the pit's gentle ways in, open, on mid ground
        let rim = (0..64)
            .map(|k| {
                BOSS_PIT
                    + Vec2::from_angle(k as f32 / 64. * std::f32::consts::TAU)
                        * (crate::layout::tiers::PIT_R + 40.)
            })
            .find(|&p| {
                grid.walkable(p)
                    && crate::layout::tier_at(p) == crate::layout::MID
                    && crate::layout::tiers::river_soft(p) == 0.
                    && crate::layout::river_dist(p) > 250.
            })
            .expect("no rim spot");
        for i in 1..10 {
            g.inner.ex[i].ai_t = f32::INFINITY;
            g.units[i].pos = fountain(g.units[i].team);
        }
        for s in STRUCT0..FIRST_MINION {
            g.units[s].hp = 0.;
        }
        g.units[0].pos = rim;
        g.units[0].hp = 1e9;
        g.units[0].max_hp = 1e9;
        g.units[b].hp = 1e9;
        g.units[b].max_hp = 1e9;
        g.update_sight();
        assert!(!g.hidden(b, 0), "Tharvok unseen from the rim");
        assert!(g.hidden(b, 1), "Dusk sees the pit from its fountain");
        g.inner.ex[0].order = Order::Attack(b, g.units[b].id);
        let (mut his, mut mine) = ((0, 0), (0, 0));
        let mut seen = g.inner.cue_seq;
        for _ in 0..(150. * 30.) as usize {
            g.units[0].pos = rim;
            g.step(1. / 30.);
            for c in g.cues_since(seen) {
                match c.cue {
                    Cue::Miss { src, tgt: 0, .. } if src == b => his.0 += 1,
                    Cue::AttackHit { src, tgt: 0 } if src == b => his.1 += 1,
                    Cue::Miss { src: 0, tgt, .. } if tgt == b => mine.0 += 1,
                    Cue::AttackHit { src: 0, tgt } if tgt == b => mine.1 += 1,
                    _ => {}
                }
            }
            seen = g.inner.cue_seq;
        }
        let rate = his.0 as f32 / (his.0 + his.1).max(1) as f32;
        println!(
            "Tharvok up at the rim: {} misses of {} blows; the hero down: {:?}",
            his.0,
            his.0 + his.1,
            mine
        );
        assert!(his.0 + his.1 >= 60, "Tharvok swung {} times", his.0 + his.1);
        assert!(
            (0.12..=0.4).contains(&rate),
            "Tharvok's uphill miss rate {:.1}%",
            rate * 100.
        );
        assert!(
            mine.0 == 0 && mine.1 > 60,
            "the hero's blows down: {mine:?}"
        );
        // down in the pit a hero sees the pit but not up onto the rim
        let foe = 5;
        g.units[foe].pos = rim;
        g.units[0].pos = grid.nearest_open(BOSS_PIT + (BOSS_PIT - rim).normalize() * 150.);
        assert_eq!(g.tier(0), crate::layout::LOW);
        g.update_sight();
        assert!(!g.hidden(b, 0));
        assert!(g.hidden(foe, 0), "seen up on the rim from the pit");
    }

    // ------------------------------------------------------------ the Watchlight

    /// The ward a Plant cue announced (the newest live ward of `team`).
    fn newest_ward(g: &Game, team: usize) -> usize {
        (FIRST_MINION..g.units.len())
            .filter(|&w| g.units[w].kind == Kind::Ward && g.units[w].team == team && g.alive(w))
            .max_by_key(|&w| g.units[w].id)
            .expect("no ward")
    }

    #[test]
    fn watchlights_come_from_a_team_stock_and_stack_in_one_slot() {
        let mut g = quiet(0);
        g.units[0].pos = fountain(0);
        g.units[0].gold = 10_000;
        // the bots (the ward carriers among them) stand in their fountains: no shopping
        for i in 1..10 {
            g.inner.ex[i].ai_t = f32::INFINITY;
        }
        assert_eq!(g.ward_stock(0), WARD_STOCK.0);
        for k in 0..4 {
            assert!(g.buy(k));
        }
        let held = g.held(0);
        assert!(g.buy(WATCHLIGHT) && g.buy(WATCHLIGHT));
        assert_eq!(g.units[0].items[WATCHLIGHT], 2);
        assert_eq!(g.held(0), held + 1, "a stack of Watchlights takes one slot");
        assert_eq!(
            (g.ward_stock(0), g.ward_stock(1)),
            (0, WARD_STOCK.0),
            "the stock is per team"
        );
        assert!(!g.can_buy(0, WATCHLIGHT));
        // the shop restocks one at a time, up to its cap
        g.units[0].items[WATCHLIGHT] = 0;
        assert!((g.ward_restock_in(0) - WARD_STOCK.2).abs() < 0.1);
        steps(&mut g, WARD_STOCK.2 + 0.5);
        assert_eq!(g.ward_stock(0), 1);
        assert!(g.buy(WATCHLIGHT));
        steps(&mut g, WARD_STOCK.2 * (WARD_STOCK.1 as f32 + 1.));
        assert_eq!(g.ward_stock(0), WARD_STOCK.1);
        assert_eq!(g.ward_restock_in(0), 0.);
        // a full inventory still takes another Watchlight onto the stack
        g.units[0].items = [0; ITEM_KINDS];
        g.units[0].items[0] = MAX_ITEMS - 1;
        g.units[0].items[WATCHLIGHT] = 1;
        let stock = g.ward_stock(0);
        assert!(g.buy(WATCHLIGHT));
        assert_eq!(
            (g.units[0].items[WATCHLIGHT], g.ward_stock(0)),
            (2, stock - 1)
        );
        // with no active slot for a new stack, the new one waits in the backpack...
        g.units[0].items[WATCHLIGHT] = 0;
        g.units[0].items[0] = MAX_ITEMS;
        assert!(g.buy(WATCHLIGHT));
        assert_eq!(
            (
                g.units[0].items[WATCHLIGHT],
                g.purse(0).backpack_pool[WATCHLIGHT]
            ),
            (0, 1)
        );
        // ...and the limit counts the stash (and the courier) with the inventory
        g.units[0].items[0] = MAX_ITEMS - 1;
        g.units[0].items[WATCHLIGHT] = 1;
        assert_eq!(g.owned(0, WATCHLIGHT), WARD_CARRY);
        assert!(
            g.ward_stock(0) > 0 && !g.can_buy(0, WATCHLIGHT),
            "more than WARD_CARRY"
        );
    }

    #[test]
    fn a_watchlight_sees_up_onto_high_ground_for_six_minutes() {
        let mut g = quiet(0);
        let (foot, top) = ledge_spots();
        g.units[5].pos = top;
        g.units[0].pos = foot;
        g.update_sight();
        assert!(g.hidden(5, 0), "Dawn sees up onto the ledge without a ward");
        // planting from out of range walks into range first
        g.units[0].pos = foot + vec2(0., 750.);
        assert!(!g.plant(foot), "planted without a Watchlight");
        g.units[0].items[WATCHLIGHT] = 1;
        assert!(g.plant(foot));
        let seen = g.inner.cue_seq;
        steps(&mut g, 3.);
        assert!(
            g.cues_since(seen)
                .any(|c| matches!(c.cue, Cue::Plant { src: 0 })),
            "never planted"
        );
        assert_eq!(g.units[0].items[WATCHLIGHT], 0);
        assert!(g.units[0].pos.distance(foot) <= WARD_RANGE + 1.);
        assert!(
            g.units[0].pos.distance(foot) > WARD_RANGE - 40.,
            "walked further than needed"
        );
        let w = newest_ward(&g, 0);
        assert!(g.units[w].pos.distance(foot) < 40.);
        assert_eq!(crate::layout::tier_at(g.units[w].pos), crate::layout::MID);
        // the planter leaves: the ward alone sees up onto the ledge
        g.units[0].pos = fountain(0);
        g.update_sight();
        assert!(!g.hidden(5, 0) && g.sees(0, top), "a ward sees up");
        assert!(g.hidden(w, 1), "Dusk sees the ward from the ledge");
        // six minutes later it fades, and the ledge is dark again
        let left = g.ward_life(w);
        assert!(left > WARD_LIFE - 3.5 && left <= WARD_LIFE);
        steps(&mut g, left - 1.);
        assert!(g.alive(w) && g.ward_life(w) > 0.);
        let seen = g.inner.cue_seq;
        steps(&mut g, 2.);
        assert!(!g.alive(w), "the ward outlived {WARD_LIFE} s");
        assert!(g
            .cues_since(seen)
            .any(|c| matches!(c.cue, Cue::Death { unit, .. } if unit == w)));
        g.update_sight();
        assert!(g.hidden(5, 0));
    }

    #[test]
    fn enemies_see_a_watchlight_only_up_close_and_only_heroes_break_it() {
        let mut g = quiet(0);
        for s in STRUCT0..FIRST_MINION {
            g.units[s].pos = vec2(4300., 4300.);
        }
        let spot = nav::grid().nearest_open(ARENA + vec2(400., 0.));
        g.units[5].pos = spot;
        g.units[5].items[WATCHLIGHT] = 1;
        g.plant_now(5, spot);
        g.units[5].pos = fountain(1);
        let w = newest_ward(&g, 1);
        let at = g.units[w].pos;
        // a Dawn hero 600 away sees the spot but not the ward
        g.units[0].pos = nav::grid().nearest_open(at + vec2(-600., 0.));
        g.update_sight();
        assert!(g.sees(0, at));
        assert!(g.hidden(w, 0), "the ward shows from 600 away");
        // creeps walk past it and spells never touch it
        let c = creep(&mut g, 0, Kind::Melee, at + vec2(30., 0.));
        g.inner.ex[c].stun = 0.;
        steps(&mut g, 3.);
        assert_eq!(g.units[w].hp, WARD_HITS);
        assert!(!g.aoe_targets(0, at, 400.).contains(&w));
        assert_eq!(g.damage(0, w, 500., true), 0.);
        // up close the hero spots it and breaks it, a hit at a time
        g.units[0].pos = nav::grid().nearest_open(at + vec2(-150., 0.));
        g.update_sight();
        assert!(!g.hidden(w, 0), "a hero beside the ward doesn't see it");
        g.order(at, false);
        assert!(matches!(g.inner.ex[0].order, Order::Attack(t, _) if t == w));
        let seen = g.inner.cue_seq;
        steps(&mut g, 6.);
        let hits = g
            .cues_since(seen)
            .filter(|c| matches!(c.cue, Cue::AttackHit { src: 0, tgt } if tgt == w))
            .count();
        assert!(!g.alive(w), "two hits didn't break it");
        assert!(hits >= 1, "the killing hit was not emitted");
        assert!(g
            .cues_since(seen)
            .any(|c| matches!(c.cue, Cue::Bounty { src: 0, gold } if gold == WARD_BOUNTY)));
        assert_eq!(g.inner.wards_broken, [0, 1]);
        // a tower's true sight shows a ward planted near it, and it still doesn't shoot it
        let tower = tower_index(0, 1, 0);
        let near = nav::grid().nearest_open(g.units[tower].pos + vec2(250., -250.));
        g.units[6].items[WATCHLIGHT] = 1;
        g.units[6].pos = near;
        g.plant_now(6, near);
        g.units[6].pos = fountain(1);
        g.units[0].pos = fountain(0);
        let w = newest_ward(&g, 1);
        g.update_sight();
        assert!(!g.hidden(w, 0), "the tower doesn't spot the ward");
        steps(&mut g, 5.);
        assert!(g.alive(w), "the tower shot the ward");
    }

    #[test]
    fn melee_damage_lands_at_the_attack_point() {
        let mut g = quiet(1); // Svardan: 0.35 s attack point, melee
        let c = creep(&mut g, 1, Kind::Melee, at(1720., 1600.));
        g.inner.ex[c].stun = 1e6;
        let hp = g.units[c].hp;
        g.order(g.units[c].pos, false);
        g.step(1. / 30.);
        let phase = g.attack_phase(0);
        assert!((0. ..0.1).contains(&phase), "windup should start: {phase}");
        assert!((g.attack_release(0) - 0.5).abs() < 1e-4);
        assert!(cues(&g).contains(&Cue::AttackStart { src: 0 }));
        steps(&mut g, 0.25);
        assert_eq!(g.units[c].hp, hp, "damage before the attack point");
        assert!(g.attack_phase(0) < g.attack_release(0));
        steps(&mut g, 0.1);
        assert_eq!(g.units[c].hp, hp - g.units[0].damage);
        assert!(g.attack_phase(0) >= g.attack_release(0));
        let cs = cues(&g);
        assert!(cs.contains(&Cue::AttackRelease { src: 0, tgt: c }));
        assert!(cs.contains(&Cue::AttackHit { src: 0, tgt: c }));
        assert!(g.inner.projectiles.is_empty(), "melee attacks do not fly");
        // the backswing ends, then the next attack waits for the cooldown
        steps(&mut g, 0.4);
        assert_eq!(g.attack_phase(0), -1.);
    }

    #[test]
    fn moving_during_windup_cancels_the_attack() {
        let mut g = quiet(1);
        let c = creep(&mut g, 1, Kind::Melee, at(1720., 1600.));
        g.inner.ex[c].stun = 1e6;
        let hp = g.units[c].hp;
        g.order(g.units[c].pos, false);
        steps(&mut g, 0.2);
        assert!(g.attack_phase(0) >= 0.);
        g.order(at(1400., 1600.), false);
        g.step(1. / 30.);
        assert_eq!(g.attack_phase(0), -1.);
        assert!(
            g.inner.ex[0].atk_cd <= 0.,
            "cancelled windup refunds the attack"
        );
        steps(&mut g, 1.);
        assert_eq!(g.units[c].hp, hp, "cancelled attack must not land");
        // stop cancels too
        let mut g = quiet(1);
        let c = creep(&mut g, 1, Kind::Melee, at(1720., 1600.));
        g.inner.ex[c].stun = 1e6;
        g.order(g.units[c].pos, false);
        steps(&mut g, 0.2);
        g.stop();
        assert_eq!(g.attack_phase(0), -1.);
    }

    #[test]
    fn moving_during_backswing_is_immediate() {
        let mut g = quiet(1);
        let c = creep(&mut g, 1, Kind::Melee, at(1720., 1600.));
        g.inner.ex[c].stun = 1e6;
        let hp = g.units[c].hp;
        g.order(g.units[c].pos, false);
        steps(&mut g, 0.45);
        assert!(g.units[c].hp < hp);
        assert!(g.attack_phase(0) > g.attack_release(0));
        let p0 = g.units[0].pos;
        g.order(at(1400., 1600.), false);
        g.step(1. / 30.);
        assert_eq!(g.attack_phase(0), -1.);
        assert!(g.units[0].pos.distance(p0) > 5., "hero should move at once");
        assert!(g.units[c].hp < hp, "a released attack still counts");
    }

    #[test]
    fn ranged_attacks_fly_home_and_land() {
        let mut g = quiet(0); // Windra: 0.3 s attack point, 1200 speed
        let c = creep(&mut g, 1, Kind::Melee, at(2100., 1600.));
        g.inner.ex[c].stun = 1e6;
        let hp = g.units[c].hp;
        g.order(g.units[c].pos, false);
        let mut t = 0.;
        while g.inner.projectiles.is_empty() {
            g.step(1. / 30.);
            t += 1. / 30.;
            assert!(t < 0.5, "no projectile launched");
        }
        assert!(t >= 0.29, "launched before the attack point ({t})");
        let p = g.inner.projectiles[0];
        assert_eq!((p.src, p.team, p.kind, p.tgt), (0, 0, Kind::Hero(0), c));
        assert_eq!(g.units[c].hp, hp, "damage waits for the projectile");
        // it homes on a target that moves
        g.units[c].pos += vec2(0., 120.);
        let mut flight = 0.;
        while !g.inner.projectiles.is_empty() {
            g.step(1. / 30.);
            flight += 1. / 30.;
            assert!(flight < 1., "projectile never arrived");
        }
        assert!(flight > 0.3, "500 units at 1200/s took {flight}");
        assert_eq!(g.units[c].hp, hp - g.units[0].damage);
        assert!(cues(&g).contains(&Cue::AttackHit { src: 0, tgt: c }));

        // a projectile whose target died on the way fizzles
        let mut g = quiet(0);
        let c = creep(&mut g, 1, Kind::Melee, at(2100., 1600.));
        g.inner.ex[c].stun = 1e6;
        g.order(g.units[c].pos, false);
        while g.inner.projectiles.is_empty() {
            g.step(1. / 30.);
        }
        let gold = g.units[0].gold;
        g.units[c].hp = 0.;
        steps(&mut g, 1.);
        assert!(g.inner.projectiles.is_empty());
        assert_eq!(g.units[0].cs, 0);
        assert!(g.units[0].gold <= gold + 3, "no bounty for a dead target");
    }

    #[test]
    fn denies_follow_the_half_health_rule() {
        let mut g = quiet(0);
        let ally = creep(&mut g, 0, Kind::Melee, at(1900., 1600.));
        g.inner.ex[ally].stun = 1e6;
        let max = g.units[ally].max_hp;
        g.units[ally].hp = 0.6 * max;
        assert!(!g.deniable(0, ally));
        g.order(g.units[ally].pos, false);
        assert!(matches!(g.inner.ex[0].order, Order::Move(_)));
        g.order(g.units[ally].pos, true);
        assert!(matches!(g.inner.ex[0].order, Order::AttackMove(_)));
        // auto-acquire never picks an ally, even a deniable one
        g.units[ally].hp = 0.3 * max;
        g.stop();
        steps(&mut g, 1.);
        assert_eq!(g.units[ally].hp, 0.3 * max);
        // a click on a deniable ally attacks it
        g.order(g.units[ally].pos, false);
        assert!(matches!(g.inner.ex[0].order, Order::Attack(j, _) if j == ally));
        // the enemy laner nearby gets half experience and nobody gets gold
        let enemy = 5;
        g.units[enemy].pos = at(2300., 1600.);
        g.units[ally].hp = 10.;
        let (xp, gold) = (g.xp(enemy), g.units[0].gold);
        steps(&mut g, 1.);
        assert_eq!(g.units[ally].hp, 0.);
        assert_eq!(g.inner.ex[0].denies, 1);
        assert_eq!(g.units[0].cs, 0);
        let gained = g.xp(enemy) - xp;
        assert!(
            (31. ..33.).contains(&gained),
            "enemy xp from a deny: {gained}"
        );
        assert!(g.units[0].gold <= gold + 3, "denies pay nothing");
        let cs = cues(&g);
        assert!(cs.contains(&Cue::Deny {
            src: 0,
            victim: ally
        }));
        assert!(!cs.iter().any(|c| matches!(c, Cue::Bounty { .. })));
        // creeps never attack allies, even deniable ones
        let mut g = quiet(0);
        let a = creep(&mut g, 0, Kind::Melee, at(2000., 1600.));
        let b = creep(&mut g, 0, Kind::Ranged, at(2050., 1600.));
        g.units[a].hp = 20.;
        g.inner.ex[0].order = Order::Hold;
        steps(&mut g, 2.);
        assert_eq!(g.units[a].hp, 20., "creep {b} attacked its ally");
    }

    #[test]
    fn only_the_last_hitter_earns_creep_gold() {
        let mut g = quiet(0);
        let foe = creep(&mut g, 1, Kind::Ranged, at(1900., 1600.));
        let mate = creep(&mut g, 0, Kind::Melee, at(1820., 1600.));
        g.inner.ex[foe].stun = 1e6;
        g.inner.ex[0].order = Order::Hold;
        g.units[foe].hp = 10.;
        steps(&mut g, 1.5);
        assert_eq!(g.units[foe].hp, 0., "creep {mate} should finish it");
        assert_eq!(g.units[0].cs, 0);
        assert!(!cues(&g).iter().any(|c| matches!(c, Cue::Bounty { .. })));
        let foe = creep(&mut g, 1, Kind::Ranged, at(2050., 1550.));
        g.inner.ex[foe].stun = 1e6;
        g.units[mate].hp = 0.; // nobody else competes for this one
        g.units[foe].hp = 10.;
        let gold = g.units[0].gold;
        g.order(g.units[foe].pos, false);
        steps(&mut g, 1.);
        assert_eq!(g.units[foe].hp, 0.);
        assert_eq!(g.units[0].cs, 1);
        assert!(g.units[0].gold >= gold + 32);
        assert!(cues(&g).contains(&Cue::Bounty { src: 0, gold: 32 }));
    }

    #[test]
    fn attacking_a_hero_draws_creep_and_tower_aggro() {
        let mut g = quiet(0);
        // the open top lane, where it runs east-west, clear of both towers
        let p = vec2(1300., 486.);
        g.units[0].pos = p;
        let mate = creep(&mut g, 0, Kind::Melee, p + vec2(260., 0.));
        g.inner.ex[mate].stun = 1e6;
        g.units[mate].max_hp = 1e6;
        g.units[mate].hp = 1e6;
        let near = [
            creep(&mut g, 1, Kind::Melee, p + vec2(300., 50.)),
            creep(&mut g, 1, Kind::Ranged, p + vec2(380., -50.)),
        ];
        let far = creep(&mut g, 1, Kind::Ranged, p + vec2(640., 0.));
        for c in near.into_iter().chain([far]) {
            g.inner.ex[c].stun = 1e6;
        }
        let hero = 5;
        g.units[hero].pos = p + vec2(450., 0.);
        g.inner.ex[0].order = Order::Hold;
        steps(&mut g, 0.5);
        for c in near {
            assert_eq!(g.inner.ex[c].target.map(|t| t.0), Some(mate));
        }
        g.order(g.units[hero].pos, false);
        g.step(1. / 30.);
        for c in near {
            assert_eq!(g.inner.ex[c].target.map(|t| t.0), Some(0), "creep {c}");
        }
        assert_eq!(g.inner.ex[far].target.map(|t| t.0), Some(mate));
        g.order(p - vec2(150., 0.), false);
        steps(&mut g, 1.5);
        for c in near {
            assert_eq!(g.inner.ex[c].target.map(|t| t.0), Some(0), "still taunted");
        }
        steps(&mut g, 1.5);
        for c in near {
            assert_eq!(
                g.inner.ex[c].target.map(|t| t.0),
                Some(mate),
                "creeps return to the wave once the aggro wears off"
            );
        }

        // towers drop their creep for a hero who attacks an allied hero
        let mut g = quiet(0);
        let tower = tower_index(1, 1, 0);
        let tp = g.units[tower].pos;
        let bait = creep(&mut g, 0, Kind::Melee, tp + vec2(-200., 150.));
        g.inner.ex[bait].stun = 1e6;
        g.units[0].pos = tp + vec2(-560., 200.);
        g.inner.ex[0].order = Order::Hold;
        g.units[hero].pos = tp + vec2(-250., 300.);
        steps(&mut g, 0.5);
        assert_eq!(g.inner.ex[tower].target.map(|t| t.0), Some(bait));
        assert_eq!(g.structure_lock(), None);
        g.order(g.units[hero].pos, false);
        g.step(1. / 30.);
        assert_eq!(g.structure_lock(), Some(tower));
        // and keep it while the hero stays in range
        g.inner.ex[0].order = Order::Hold;
        steps(&mut g, 2.);
        assert_eq!(g.structure_lock(), Some(tower));
    }

    #[test]
    fn skill_points_unlock_ranks() {
        let mut g = quiet(2);
        assert_eq!((g.skill_points(0), g.rank(0, 0)), (1, 0));
        g.units[0].mana = 1000.;
        assert!(!cast_now!(g, 0, at(1800., 1600.)), "rank 0 cannot be cast");
        assert!(!g.learn(3), "ultimate needs level 6");
        assert!(g.learn(0));
        assert!(!g.learn(0), "no points left");
        assert_eq!((g.skill_points(0), g.rank(0, 0)), (0, 1));
        g.give_xp(0, Game::xp_needed(1));
        assert_eq!((g.units[0].level, g.skill_points(0)), (2, 1));
        assert!(!g.learn(0), "rank 2 needs level 3");
        assert!(g.learn(1));
        while g.units[0].level < 6 {
            let need = Game::xp_needed(g.units[0].level) - g.xp(0);
            g.give_xp(0, need);
        }
        assert_eq!(g.skill_points(0), 4);
        assert!(g.learn(3));
        assert!(!g.learn(3), "rank 2 of the ultimate needs level 12");
        assert!(
            g.learn(0) && g.learn(0) && !g.learn(0),
            "Q rank 4 needs level 7"
        );
        g.give_xp(0, 1e6);
        assert_eq!(g.units[0].level, MAX_LEVEL);
        while (0..4).any(|s| g.learn(s)) {}
        assert_eq!(g.inner.ex[0].ranks, MAX_RANK);
        assert_eq!(g.skill_points(0), 0);
        let cs = cues(&g);
        assert!(cs.contains(&Cue::LevelUp { unit: 0 }));
        assert!(cs.contains(&Cue::Learn { unit: 0, slot: 3 }));

        // values scale with rank
        let hit = |rank: usize| {
            let (mut g, e) = duel(2);
            g.inner.ex[e].stun = 1e6;
            g.inner.ex[0].ranks[0] = rank;
            let hp = g.units[e].hp;
            assert!(cast_now!(g, 0, g.units[e].pos));
            hp - g.units[e].hp
        };
        assert!(
            hit(4) > hit(1) + 150.,
            "rank 4 {} vs rank 1 {}",
            hit(4),
            hit(1)
        );
    }

    /// The numbers in a description, in order ("+50 to 95% ... 5s" -> [50, 95, 5]).
    fn numbers(s: &str) -> Vec<f32> {
        s.split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .filter_map(|w| w.trim_matches('.').parse().ok())
            .collect()
    }

    /// Fire hero 0's ability `slot` at learned rank `rank` (no items, so no ability
    /// power) on a foe 150 away; returns the game and the foe.
    fn fire_at_rank(hero: usize, slot: usize, rank: usize) -> (Game, usize) {
        let (mut g, e) = lab(hero);
        g.units[e].pos = g.units[0].pos + vec2(150., 0.);
        g.inner.ex[0].ranks[slot] = rank;
        assert_eq!(g.ap(0), 0.);
        let p = g.units[e].pos;
        assert!(g.fire(0, slot, p, Some(e).filter(|_| is_unit_target(hero, slot))));
        (g, e)
    }

    /// Tooltips say what the spells do: each checked description's numbers are
    /// measured off `fire` at ranks 1 and 4, so changing either alone fails here.
    #[test]
    fn tooltips_match_what_the_spells_do() {
        let desc = |h: usize, s: usize| numbers(SPELLS[h][s].1);
        let close = |a: f32, b: f32| (a - b).abs() < 1e-3;

        // Svardan Q: heals the stated share of the damage dealt
        let n = desc(1, 0);
        let (mut g, e) = lab(1);
        g.units[e].pos = g.units[0].pos + vec2(150., 0.);
        g.units[0].hp = 100.;
        let foe = g.units[e].hp;
        assert!(g.fire(0, 0, g.units[e].pos, None));
        let dealt = foe - g.units[e].hp;
        let healed = g.units[0].hp - 100.;
        assert!(
            dealt > 0. && close(healed / dealt * 100., n[0]),
            "Q heals {healed} of {dealt}, says {n:?}"
        );

        // Svardan W: shield from the low to the high number, lasting the stated time
        let n = desc(1, 1);
        for (rank, want) in [(1, n[0]), (4, n[1])] {
            let (g, _) = fire_at_rank(1, 1, rank);
            assert!(
                close(g.inner.ex[0].shield, want),
                "W rank {rank}: shield {}, says {n:?}",
                g.inner.ex[0].shield
            );
            assert!(close(g.inner.ex[0].shield_t, n[2]));
        }

        // Rylith Q: the stated slow for the stated time
        let n = desc(2, 0);
        let (g, e) = fire_at_rank(2, 0, 1);
        assert!(
            close(g.inner.ex[e].slow_pct * 100., n[0]),
            "Q slows {}, says {n:?}",
            g.inner.ex[e].slow_pct
        );
        assert!(
            close(g.inner.ex[e].slow, n[1]),
            "Q slows for {}, says {n:?}",
            g.inner.ex[e].slow
        );

        // Mogrul W: attack speed and lifesteal from rank 1 to rank 4, for the stated time
        let n = desc(7, 1);
        for (rank, attack, steal) in [(1, n[0], n[2]), (4, n[1], n[3])] {
            let (g, _) = fire_at_rank(7, 1, rank);
            let x = &g.inner.ex[0];
            assert!(
                close(x.haste_as * 100., attack),
                "W rank {rank}: +{} attack speed, says {n:?}",
                x.haste_as
            );
            assert!(
                close(x.lifesteal * 100., steal),
                "W rank {rank}: {} lifesteal, says {n:?}",
                x.lifesteal
            );
            assert!(close(x.haste, n[4]) && close(x.frenzy, n[4]));
        }

        // Tor R: the ground lasts the stated time, slows from the low to the
        // high number and pins after the stated time inside
        let n = desc(3, 3);
        let (g, _) = fire_at_rank(3, 3, 1);
        let z = g
            .inner
            .zones
            .iter()
            .find(|z| z.pin_stun > 0.)
            .expect("no heavy ground");
        assert!(close(z.left, n[0]), "R lasts {}, says {n:?}", z.left);
        assert!(close(PIN_SLOW.0 * 100., n[1]) && close(PIN_SLOW.1 * 100., n[2]));
        assert!(close(PIN_TIME, n[3]));

        // Mortessa R: binds for the stated time, sharpens her hits from the low to
        // the high share, and steps in past the stated distance
        let n = desc(4, 3);
        for (rank, want) in [(1, n[1]), (4, n[2])] {
            let (g, e) = fire_at_rank(4, 3, rank);
            let x = &g.inner.ex[e];
            assert!(
                close(x.mark, n[0]),
                "R rank {rank}: bound {}, says {n:?}",
                x.mark
            );
            assert!(
                close(x.mark_amp * 100., want),
                "R rank {rank}: +{}, says {n:?}",
                x.mark_amp
            );
        }
        assert!(close(BIND_LEASH, n[3]));
    }

    #[test]
    fn comeback_bounty_is_zero_on_even_teams() {
        for lead in [0, 1000] {
            let mut g = quiet(0);
            g.inner.first_blood = true;
            for i in 0..10 {
                g.units[i].gold = 1000;
            }
            g.units[5].gold += lead;
            let before = g.units[0].gold;
            g.damage(0, 5, 1e5, true);
            assert_eq!(
                g.units[0].gold,
                before + 200 + 14,
                "victim team lead {lead}"
            );
        }
    }

    #[test]
    fn comeback_bounty_rewards_a_trailing_killer_and_assister() {
        let mut g = quiet(0);
        g.time = 100.;
        g.inner.first_blood = true;
        for i in 0..10 {
            g.units[i].gold = if i < 5 { 0 } else { 20_000 };
        }
        g.damage(1, 5, 1., true);
        g.damage(0, 5, 1e5, true);
        assert_eq!(g.units[0].gold, 200 + 14 + 400);
        assert_eq!(g.units[1].gold, 65 + 180);
        assert_eq!(g.inner.ex[1].assists, 1);
    }

    #[test]
    fn comeback_bounty_is_zero_when_the_victim_team_trails() {
        let mut g = quiet(0);
        g.inner.first_blood = true;
        for i in 0..10 {
            g.units[i].gold = if i < 5 { 20_000 } else { 0 };
        }
        g.damage(0, 5, 1e5, true);
        assert_eq!(g.units[0].gold, 20_000 + 200 + 14);
    }

    #[test]
    fn kills_announce_first_blood_multi_kills_and_streaks() {
        let mut g = quiet(0);
        for v in [5, 6, 7] {
            g.damage(0, v, 1e5, true);
            g.time += 5.;
        }
        let cs = cues(&g);
        let has = |c: Cue| cs.contains(&c);
        assert!(has(Cue::FirstBlood { killer: 0 }));
        assert!(has(Cue::Bounty {
            src: 0,
            gold: 200 + 14 + 150
        }));
        assert!(has(Cue::MultiKill { killer: 0, n: 2 }));
        assert!(has(Cue::MultiKill { killer: 0, n: 3 }));
        assert!(has(Cue::Streak { killer: 0, n: 3 }));
        assert!(has(Cue::Death { unit: 7, killer: 0 }));
        assert_eq!(
            cs.iter()
                .filter(|c| matches!(c, Cue::FirstBlood { .. }))
                .count(),
            1
        );
        // a kill outside the window starts a new chain
        g.time += MULTI_KILL_WINDOW + 1.;
        g.damage(0, 8, 1e5, true);
        assert!(!cues(&g).contains(&Cue::MultiKill { killer: 0, n: 4 }));
        assert!(cues(&g).contains(&Cue::Streak { killer: 0, n: 4 }));
        // ending a 4-kill streak pays a bonus; the victim loses unreliable gold
        g.units[0].gold = 100;
        g.damage(9, 0, 1e5, true);
        assert!(cues(&g).contains(&Cue::Bounty {
            src: 9,
            gold: 200 + 14 + 120
        }));
        assert_eq!(g.units[0].gold, 70);
        assert_eq!(g.inner.ex[0].streak, 0);
        assert!(cues(&g).contains(&Cue::StreakBroken { victim: 0, n: 4 }));
        // a death off a streak, or on one under three kills, breaks nothing
        assert!(!cues(&g)
            .iter()
            .any(|c| matches!(c, Cue::StreakBroken { victim, .. } if *victim != 0)));
        // towers: under attack (throttled), fall, victory
        let tower = tower_index(1, 0, 0);
        let before = g.inner.cue_seq;
        g.damage(1, tower, 10., false);
        g.damage(1, tower, 10., false);
        let alarms = |g: &Game, since| {
            g.cues_since(since)
                .filter(|c| c.cue == Cue::TowerUnderAttack { team: 1 })
                .count()
        };
        assert_eq!(alarms(&g, before), 1);
        g.time += TOWER_ALARM_PERIOD;
        g.damage(1, tower, 10., false);
        assert_eq!(alarms(&g, before), 2);
        g.damage(1, tower, 1e5, false);
        assert!(cues(&g).contains(&Cue::TowerFall { team: 1 }));
        assert!(cues(&g).contains(&Cue::Bounty { src: 1, gold: 250 }));
        g.units[core_index(1)].hp = 1.;
        for l in 0..3 {
            for t in 0..TOWERS_PER_LANE {
                g.units[tower_index(1, l, t)].hp = 0.;
            }
        }
        g.damage(1, core_index(1), 10., false);
        assert!(cues(&g).contains(&Cue::Victory { team: 0 }));
    }

    #[test]
    fn units_do_not_stack() {
        let mut g = quiet(0);
        let p = vec2(2600., 2600.);
        let pack: Vec<usize> = (0..6)
            .map(|k| {
                let kind = if k < 4 { Kind::Melee } else { Kind::Ranged };
                let c = creep(&mut g, 0, kind, p);
                g.inner.ex[c].stun = 1e6;
                c
            })
            .collect();
        steps(&mut g, 1.);
        for (n, &a) in pack.iter().enumerate() {
            for &b in &pack[n + 1..] {
                let min = body(g.units[a].kind).0 + body(g.units[b].kind).0;
                let d = g.units[a].pos.distance(g.units[b].pos);
                assert!(d > 0.9 * min, "creeps {a} and {b} overlap: {d:.1}");
            }
        }
        // heroes are pushed out of structures and never move them
        let tower = tower_index(0, 1, 0);
        let tp = g.units[tower].pos;
        g.units[0].pos = tp + vec2(5., 0.);
        g.inner.ex[0].order = Order::Hold;
        steps(&mut g, 1.);
        assert_eq!(g.units[tower].pos, tp);
        assert!(g.units[0].pos.distance(tp) > 0.9 * (44. + 24.));
    }

    #[test]
    fn death_costs_gold_and_respawn_grows_with_level() {
        let mut g = quiet(0);
        g.units[5].gold = 1000;
        g.damage(0, 5, 1e5, true);
        let low = g.units[5].respawn;
        assert_eq!(g.units[5].gold, 1000 - 30);
        g.units[6].level = 10;
        g.units[6].gold = 50;
        g.damage(0, 6, 1e5, true);
        assert!(g.units[6].respawn > low + 10.);
        assert_eq!(g.units[6].gold, 0, "gold never goes negative");
        // passive income keeps flowing while dead
        let gold = g.units[6].gold;
        steps(&mut g, 4.);
        assert!(g.units[6].gold >= gold + 9);
    }

    #[test]
    fn all_abilities_work() {
        for hero in 0..HEROES.len() {
            for slot in 0..4 {
                let (mut g, e) = duel(hero);
                // the bot stays put (no AI) so delayed strikes find it
                g.inner.ex[e].ai_t = 1e6;
                let ehp = g.units[e].hp;
                let mana = g.units[0].mana;
                let p0 = g.units[0].pos;
                g.units[0].hp -= 300.;
                let hp0 = g.units[0].hp;
                // an ally to cast ally-target spells on, standing still a little away
                let ally = 1;
                g.inner.ex[ally].ai_t = 1e6;
                g.units[ally].pos = p0 + vec2(0., 400.);
                let ally0 = g.units[ally].pos;
                let tp = if is_ally_target(hero, slot) {
                    ally0
                } else {
                    g.units[e].pos
                };
                if is_passive(hero, slot) {
                    assert!(!cast_now!(g, slot, tp), "hero {hero} cast its passive");
                    continue;
                }
                assert!(cast_now!(g, slot, tp), "hero {hero} slot {slot} failed");
                assert!(g.units[0].mana < mana && g.units[0].cd[slot] > 0.);
                assert!(!cast_now!(g, slot, tp), "cooldown not enforced");
                assert!(cues(&g).contains(&Cue::Cast { src: 0, slot }));
                for _ in 0..12 {
                    g.step(0.1);
                }
                let moved = g.units[0].pos.distance(p0) > 100.;
                let lifted = g.units[ally].pos.distance(ally0) > 100.;
                let walled = g.inner.zones.iter().any(|z| z.src == 0 && z.wall);
                let (me, foe) = (&g.inner.ex[0], &g.inner.ex[e]);
                let buffed = [me.haste, me.shield, me.armor_t, me.invis, me.venom]
                    .into_iter()
                    .chain([me.frenzy, me.rage, me.spin, me.channel, me.cleave])
                    .any(|t| t > 0.);
                let afflicted = [
                    foe.stun,
                    foe.root,
                    foe.silence,
                    foe.slow,
                    foe.mark,
                    foe.frail,
                ]
                .into_iter()
                .any(|t| t > 0.);
                let summoned = (FIRST_MINION..g.units.len())
                    .any(|j| g.summon_owner(j) == Some(0) && g.alive(j));
                let effect = g.units[e].hp < ehp
                    || buffed
                    || afflicted
                    || summoned
                    || !g.inner.pending.is_empty()
                    || g.units[0].hp > hp0 + 50.
                    || moved
                    || lifted
                    || walled;
                assert!(effect, "hero {hero} slot {slot} had no effect");
            }
            // R is locked before level 6
            let mut g = Game::with_seed(hero, 1);
            g.units[0].mana = 1000.;
            assert!(!g.learn(3));
            assert!(!cast_now!(g, 3, vec2(500., 500.)));
        }
    }

    // ---------------------------------------------------------------- Shendra

    #[test]
    fn wave_of_terror_hits_the_line_and_slows() {
        let (mut g, e) = lab(10);
        let p0 = g.units[0].pos;
        let behind = creep(&mut g, 1, Kind::Melee, p0 - vec2(150., 0.));
        let far = creep(&mut g, 1, Kind::Melee, p0 + vec2(700., 0.));
        for c in [behind, far] {
            g.inner.ex[c].stun = 1e6;
        }
        let hp = [g.units[e].hp, g.units[behind].hp, g.units[far].hp];
        assert!(cast_now!(g, 1, g.units[e].pos));
        assert!(
            g.units[e].hp < hp[0] && g.units[far].hp < hp[2],
            "the line missed"
        );
        assert_eq!(g.units[behind].hp, hp[1], "hit behind her");
        let x = &g.inner.ex[e];
        assert!(
            (x.slow_pct - 0.25).abs() < 1e-6 && x.slow > 1.9,
            "slow {x:?}"
        );
        // a raging berserker shrugs the slow off
        let (mut g, e) = lab(10);
        g.inner.ex[e].rage = 5.;
        assert!(cast_now!(g, 1, g.units[e].pos));
        assert_eq!(g.inner.ex[e].slow, 0.);
    }

    #[test]
    fn shrike_cry_silences_around_her_and_breaks_channels() {
        let (mut g, e) = lab(10);
        g.inner.ex[e].channel = 2.;
        let back = g.units[0].pos - vec2(450., 0.);
        let far = creep(&mut g, 1, Kind::Ranged, back);
        assert!(cast_now!(g, 2, g.units[0].pos));
        assert!(g.inner.ex[e].silence > 0.95);
        assert_eq!(g.inner.ex[e].channel, 0., "the channel survived the cry");
        assert_eq!(g.inner.ex[far].silence, 0., "silenced beyond 325");
        // a silenced hero can't cast
        let (mut g, _) = lab(10);
        g.silence(0, 1.);
        assert!(!cast_now!(g, 0, g.units[0].pos + vec2(300., 0.)));
    }

    // ---------------------------------------------------------------- Tresdar

    #[test]
    fn reaping_arc_cuts_in_front_and_grows_with_his_attack() {
        let cut = |notches: f32| {
            let (mut g, e) = lab(11);
            g.inner.ex[0].ranks[2] = 1;
            g.inner.ex[0].edge = notches;
            let back = g.units[0].pos - vec2(150., 0.);
            let behind = creep(&mut g, 1, Kind::Melee, back);
            g.inner.ex[behind].stun = 1e6;
            let (ehp, bhp) = (g.units[e].hp, g.units[behind].hp);
            assert!(cast_now!(g, 0, g.units[e].pos));
            assert_eq!(g.units[behind].hp, bhp, "cut behind him");
            let taken = hero_base(g.hero_of(e).unwrap()).taken;
            (ehp - g.units[e].hp) / taken
        };
        let plain = cut(0.);
        assert!(plain > 0.);
        let whetted = cut(40.);
        let want = 0.7 * 40. * EDGE_PER_NOTCH[0];
        assert!(
            (whetted - plain - want).abs() < 0.05,
            "{whetted} vs {plain} + {want}"
        );
    }

    #[test]
    fn whetted_edge_grows_with_kills_and_dulls_on_death() {
        let (mut g, e) = lab(11);
        g.inner.ex[0].ranks[2] = 0;
        let dmg0 = g.attack_damage(0);
        let p0 = g.units[0].pos;
        let kill_creep = |g: &mut Game, k: usize| {
            let c = creep(g, 1, Kind::Melee, p0 + vec2(100., 30. * k as f32));
            g.units[c].hp = 1.;
            g.damage(0, c, 50., false);
        };
        // nothing counts before it is learned
        kill_creep(&mut g, 0);
        assert_eq!(g.inner.ex[0].edge, 0.);
        assert!(!g.cast(2, p0), "cast a passive");
        g.inner.ex[0].ranks[2] = 2;
        assert!(!g.cast(2, p0), "cast a passive");
        for k in 1..4 {
            kill_creep(&mut g, k);
        }
        assert_eq!(g.inner.ex[0].edge, 3. * EDGE_CREEP);
        // a hero kill, then an assist
        g.units[e].hp = 1.;
        g.damage(0, e, 50., false);
        assert_eq!(g.inner.ex[0].edge, 3. * EDGE_CREEP + EDGE_HERO);
        // (an assist tagged at time zero doesn't count)
        steps(&mut g, 0.2);
        let other = 7;
        g.damage(0, other, 10., true);
        g.units[other].hp = 1.;
        g.damage(1, other, 50., true);
        let notches = 3. * EDGE_CREEP + 2. * EDGE_HERO;
        assert_eq!(g.inner.ex[0].edge, notches);
        let got = g.attack_damage(0) - dmg0;
        assert!(
            (got - notches * EDGE_PER_NOTCH[1]).abs() < 1e-3,
            "edge adds {got}"
        );
        // a death dulls a quarter of the notches
        g.inner.ex[0].edge = 40.;
        g.units[0].hp = 1.;
        g.damage(6, 0, 100., false);
        assert_eq!(g.inner.ex[0].edge, 30.);
        // the glaive holds at most EDGE_MAX notches
        let (mut g, e) = lab(11);
        g.inner.ex[0].ranks[2] = 1;
        g.inner.ex[0].edge = EDGE_MAX - 2.;
        g.units[e].hp = 1.;
        g.damage(0, e, 50., false);
        assert_eq!(g.inner.ex[0].edge, EDGE_MAX);
    }

    // ---------------------------------------------------------------- Vitrael

    #[test]
    fn shardburst_erupts_after_a_delay_and_roots() {
        let (mut g, e) = lab(12);
        let hp = g.units[e].hp;
        assert!(cast_now!(g, 0, g.units[e].pos));
        assert_eq!(g.units[e].hp, hp, "erupted at once");
        assert_eq!(g.inner.ex[e].root, 0.);
        steps(&mut g, 0.6);
        assert!(g.units[e].hp < hp && g.inner.ex[e].root > 0.5);
        // God's Strength shrugs the root off, not the damage
        let (mut g, e) = lab(12);
        g.inner.ex[e].rage = 5.;
        let hp = g.units[e].hp;
        assert!(cast_now!(g, 0, g.units[e].pos));
        steps(&mut g, 0.6);
        assert!(g.units[e].hp < hp);
        assert_eq!(g.inner.ex[e].root, 0.);
    }

    /// Dusk's wall (unit 5 made a Vitrael) 150 east of Windra, running north-south.
    fn dusk_wall(g: &mut Game, e: usize) -> Vec2 {
        g.units[e].kind = Kind::Hero(12);
        g.inner.ex[e].ranks = [1; 4];
        g.units[e].mana = 1000.;
        let c = g.units[0].pos + vec2(150., 0.);
        g.units[e].pos = g.units[0].pos + vec2(500., 0.);
        assert!(g.fire(e, 1, c, None));
        c
    }

    #[test]
    fn glass_wall_blocks_her_enemies_only() {
        let (mut g, e) = lab(0);
        let p0 = g.units[0].pos;
        // a Dawn creep where it rises steps out to the nearer (west) side
        let caught = creep(&mut g, 0, Kind::Melee, p0 + vec2(146., 40.));
        g.inner.ex[caught].stun = 1e6;
        let c = dusk_wall(&mut g, e);
        let face = c.x - GLASS_THICK;
        steps(&mut g, 0.1);
        assert!(
            g.units[caught].pos.x < face - 10.,
            "caught at {:?}",
            g.units[caught].pos
        );
        // walking into it stops at its face
        g.order(p0 + vec2(400., 0.), false);
        steps(&mut g, 1.5);
        assert!(
            g.units[0].pos.x < face - 20.,
            "walked through to {:?}",
            g.units[0].pos
        );
        // a shove stops there too
        g.knock(0, vec2(1., 0.), 300.);
        steps(&mut g, 0.4);
        assert!(
            g.units[0].pos.x < face - 20.,
            "shoved through to {:?}",
            g.units[0].pos
        );
        // her allies walk through it
        let friend = 6;
        g.inner.ex[friend].stun = 0.;
        g.inner.ex[friend].ai_t = 1e6;
        g.units[friend].pos = c + vec2(100., 60.);
        g.inner.ex[friend].order = Order::Move(c + vec2(-200., 60.));
        // a blink crosses it
        g.units[0].items[WAYGLASS] = 1;
        assert!(g.use_item_by(0, 1, g.units[0].pos + vec2(600., 0.)));
        assert!(
            g.units[0].pos.x > c.x + GLASS_THICK,
            "the blink stopped at {:?}",
            g.units[0].pos
        );
        steps(&mut g, 1.5);
        assert!(
            g.units[friend].pos.x < c.x - GLASS_THICK,
            "her ally was blocked"
        );
        // and it falls after its time
        steps(&mut g, 1.5);
        assert!(
            !g.inner.zones.iter().any(|z| z.wall),
            "the wall outlived its time"
        );
    }

    #[test]
    fn glass_wall_leaves_planted_watchlights_in_place() {
        let (mut g, e) = lab(0);
        let c = dusk_wall(&mut g, e);
        let ward = g.push(0, Kind::Ward, c);
        g.units[ward].max_hp = 100.;
        g.units[ward].hp = 100.;

        g.wall_eject();

        assert_eq!(g.units[ward].pos, c);
    }

    #[test]
    fn refraction_makes_enemies_take_more_damage() {
        let (mut g, e) = lab(12);
        g.inner.ex[0].ranks[2] = 4;
        let hp = g.units[e].hp;
        g.damage(0, e, 100., true);
        let plain = hp - g.units[e].hp;
        assert!(cast_now!(g, 2, g.units[e].pos));
        steps(&mut g, 0.3);
        let x = &g.inner.ex[e];
        assert!(x.frail > 0. && (x.frail_amp - 0.22).abs() < 1e-6 && x.slow > 0.);
        let hp = g.units[e].hp;
        g.damage(0, e, 100., true);
        let amped = hp - g.units[e].hp;
        assert!((amped / plain - 1.22).abs() < 1e-3, "{amped} vs {plain}");
        // basic attacks from anyone, too
        let hp = g.units[e].hp;
        g.damage(1, e, 50., false);
        assert!(hp - g.units[e].hp > 50. * hero_base(g.hero_of(e).unwrap()).taken * 1.2);
        // out of the field it fades
        g.units[e].pos = g.units[0].pos - vec2(400., 0.);
        steps(&mut g, 0.7);
        assert_eq!((g.inner.ex[e].frail, g.inner.ex[e].frail_amp), (0., 0.));
    }

    #[test]
    fn glass_cage_holds_enemies_in_and_out() {
        let (mut g, e) = lab(12);
        g.units[0].damage = 0.;
        g.inner.ex[e].stun = 0.;
        g.inner.ex[e].ai_t = 1e6;
        let c = g.units[e].pos;
        let outside = 6;
        g.inner.ex[outside].stun = 0.;
        g.inner.ex[outside].ai_t = 1e6;
        g.units[outside].pos = c + vec2(500., 0.);
        let hp = g.units[e].hp;
        let ohp = g.units[outside].hp;
        assert!(cast_now!(g, 3, c));
        assert!(g.units[e].hp < hp, "no damage inside");
        assert_eq!(g.units[outside].hp, ohp, "hurt outside the cage");
        assert_eq!(g.inner.zones.iter().filter(|z| z.wall).count(), GLASS_SIDES);
        let hit = g.units[e].hp;
        g.inner.ex[e].order = Order::Move(c + vec2(700., 0.));
        g.inner.ex[outside].order = Order::Move(c);
        // her ally walks in
        let ally = 1;
        g.inner.ex[ally].stun = 0.;
        g.inner.ex[ally].ai_t = 1e6;
        g.units[ally].pos = c - vec2(550., 0.);
        g.inner.ex[ally].order = Order::Move(c);
        steps(&mut g, 2.);
        assert!(
            g.units[e].pos.distance(c) < GLASS_CAGE,
            "walked out to {:?}",
            g.units[e].pos
        );
        assert!(
            g.units[outside].pos.distance(c) > GLASS_CAGE,
            "walked in to {:?}",
            g.units[outside].pos
        );
        assert!(
            g.units[ally].pos.distance(c) < GLASS_CAGE - 50.,
            "her ally was kept out"
        );
        assert!(g.units[e].hp >= hit, "the cage hurt more than once");
        steps(&mut g, 1.);
        assert!(
            !g.inner.zones.iter().any(|z| z.wall),
            "the cage outlived its time"
        );
    }

    // ---------------------------------------------------------------- Dazelle

    #[test]
    fn peal_hurts_shoves_and_dazes_down_the_line() {
        let (mut g, e) = lab(13);
        let p = g.units[e].pos;
        let hp = g.units[e].hp;
        assert!(cast_now!(g, 0, p));
        assert!(g.units[e].hp < hp && g.inner.ex[e].knock_t > 0.);
        assert!(g.inner.ex[e].stun > 0.45, "no daze");
        steps(&mut g, 0.5);
        let pushed = g.units[e].pos - p;
        assert!(pushed.x > 120. && pushed.y.abs() < 30., "pushed {pushed:?}");
    }

    #[test]
    fn ward_chime_shields_the_ally_nearest_the_aim_or_herself() {
        let (mut g, e) = lab(13);
        let ally = 1;
        g.units[ally].pos = g.units[0].pos - vec2(300., 0.);
        assert!(cast_now!(g, 1, g.units[ally].pos));
        assert!(g.inner.ex[ally].shield >= 90. && g.inner.ex[0].shield == 0.);
        assert!(g.inner.ex[ally].shield_t > 3.9);
        // nobody near the aim (an enemy doesn't count): her own shield
        let (mut g, e2) = lab(13);
        assert_eq!(e, e2);
        assert!(cast_now!(g, 1, g.units[e2].pos));
        assert!(g.inner.ex[0].shield >= 90. && g.inner.ex[e2].shield == 0.);
        // a bigger shield already up stays; the time is topped up
        let (mut g, _) = lab(13);
        g.inner.ex[0].shield = 500.;
        g.inner.ex[0].shield_t = 2.;
        assert!(cast_now!(g, 1, g.units[0].pos));
        assert_eq!(g.inner.ex[0].shield, 500.);
        assert!(g.inner.ex[0].shield_t > 3.9);
    }

    #[test]
    fn choir_of_bells_shields_and_cleanses_allies_near_her() {
        let (mut g, _) = lab(13);
        let (near, far) = (1, 2);
        g.units[near].pos = g.units[0].pos - vec2(300., 0.);
        g.units[far].pos = g.units[0].pos - vec2(900., 0.);
        for j in [0, near] {
            g.root(j, 3.);
            g.slow(j, 3., 0.4);
        }
        g.silence(near, 3.);
        assert!(cast_now!(g, 3, g.units[0].pos));
        for j in [0, near] {
            let x = &g.inner.ex[j];
            assert!(x.shield >= 180. && x.shield_t > 4.9, "{j}: {x:?}");
            assert!(x.root + x.slow + x.silence == 0., "{j} not cleansed: {x:?}");
        }
        assert_eq!(g.inner.ex[far].shield, 0., "shielded beyond 700");
        // a stun is not washed off
        let (mut g, _) = lab(13);
        g.stun(near, 3.);
        assert!(g.inner.ex[near].stun > 2.9);
    }

    #[test]
    fn shop_orders_and_structures() {
        let mut g = Game::new(0);
        g.units[0].gold = 1000;
        assert!(g.buy(0));
        assert_eq!(g.units[0].items[0], 1);
        assert_eq!(g.units[0].gold, 1000 - SHOP[0].2);
        // away from every shop a purchase waits in the stash
        g.units[0].pos = ARENA;
        assert_eq!(g.shops_in_reach(0), 0);
        assert!(g.buy(SWIFT_BOOTS));
        assert_eq!(g.units[0].items[SWIFT_BOOTS], 0);
        assert_eq!(g.purse(0).stash[SWIFT_BOOTS], 1);
        // inner tower and core invulnerable at start
        assert!(g.invulnerable(tower_index(1, 1, 1)) && g.invulnerable(core_index(1)));
        assert!(!g.invulnerable(tower_index(1, 1, 0)));
        // clicking an enemy issues an attack order
        g.units[5].pos = at(1700., 1600.);
        g.order(at(1705., 1600.), false);
        assert!(matches!(g.inner.ex[0].order, Order::Attack(5, _)));
        g.order(vec2(900., 900.), false);
        assert!(matches!(g.inner.ex[0].order, Order::Move(_)));
        g.stop();
        assert_eq!(g.inner.ex[0].order, Order::Idle);
        // creeps spawn and march
        for _ in 0..100 {
            g.step(0.1);
        }
        assert!(g.units.len() > FIRST_MINION);
    }

    #[test]
    fn upgrades_charge_only_whats_missing_and_fit_full_slots() {
        // every completed item's shop price is its parts plus the recipe
        for k in 0..ITEM_KINDS {
            if let Some((parts, gold)) = Game::recipe(k) {
                let sum: usize = parts.iter().map(|&c| SHOP[c].2).sum();
                assert_eq!(SHOP[k].2, sum + gold, "{}", SHOP[k].0);
            }
        }
        let mut g = Game::new(0);
        empty_handed(&mut g);
        g.units[0].gold = 10_000;
        let dmg = g.units[0].damage;
        assert!(g.buy(THIRST_FANG) && g.buy(EMBER_BLADE));
        let gold = g.units[0].gold;
        let recipe = ITEMS[GLOAMFANG_SABER].cost;
        assert_eq!(g.price(0, GLOAMFANG_SABER), recipe);
        assert!(g.buy(GLOAMFANG_SABER));
        assert_eq!(g.units[0].gold, gold - recipe, "only the recipe is paid");
        assert_eq!(
            g.units[0].items[THIRST_FANG] + g.units[0].items[EMBER_BLADE],
            0
        );
        assert_eq!(g.units[0].items[GLOAMFANG_SABER], 1);
        assert_eq!(g.units[0].damage, dmg + 30.);
        // missing parts are bought as part of the price, two levels deep
        let want = ITEMS[CAIRN_BELT].cost + ITEMS[BLOODMOON_FANG].cost;
        assert_eq!(g.price(0, BLOODMOON_FANG), want);
        assert!(g.buy(BLOODMOON_FANG));
        assert_eq!(g.held(0), 1);
        // with every slot full, an item made from held parts still fits
        let mut g = Game::new(0);
        empty_handed(&mut g);
        g.units[0].gold = 10_000;
        for k in [
            EMBER_BLADE,
            CAIRN_BELT,
            BASTION_PLATE,
            SWIFT_BOOTS,
            FOCUS_PRISM,
            ASTRAL_ORB,
        ] {
            assert!(g.buy(k));
        }
        assert_eq!(g.held(0), MAX_ITEMS);
        // a seventh item waits in the backpack
        assert!(g.buy(DUSKHIDE_VEST));
        assert_eq!(g.purse(0).backpack_pool[DUSKHIDE_VEST], 1);
        assert!(g.buy(STONEFALL_MAUL), "Belt, Blade and Plate make the Maul");
        // three parts became one, and the backpack vest took the free active slot
        assert_eq!(g.held(0), 5);
        assert_eq!(g.purse(0).backpack_pool[DUSKHIDE_VEST], 0);
        assert_eq!(g.units[0].items[DUSKHIDE_VEST], 1);
        assert!(g.buy(DUSKGLASS_DIADEM));
        assert_eq!(g.held(0), 4);
        assert!(g.buy(GALEBORNE_GREAVES), "boots and a new Plate");
        assert_eq!(g.held(0), 4);
        assert_eq!(g.speed(0), hero_base(0).speed + 70.);
        // a stack of flasks takes one slot
        assert!(g.buy(DAWNMILK_FLASK) && g.buy(DAWNMILK_FLASK));
        assert_eq!(g.held(0), 5);
    }

    #[test]
    fn selling_refunds_half_and_frees_a_slot() {
        let mut g = Game::new(0);
        empty_handed(&mut g);
        g.units[0].gold = 2000;
        assert!(g.buy(1));
        let (hp, gold) = (g.units[0].max_hp, g.units[0].gold);
        assert!(g.sell(1));
        assert_eq!(g.units[0].gold, gold + SHOP[1].2 / 2);
        assert_eq!(g.units[0].max_hp, hp - 220.);
        assert!(g.units[0].hp <= g.units[0].max_hp);
        assert!(!g.sell(1), "sold an item it does not hold");
        assert!(g.buy(0));
        g.units[0].pos = ARENA;
        assert!(!g.sell(0), "sold away from the shop");
        // a completed item sells for half of everything that went into it
        let mut g = Game::new(0);
        empty_handed(&mut g);
        g.units[0].gold = 5000;
        assert!(g.buy(STONEFALL_MAUL));
        let gold = g.units[0].gold;
        assert!(g.sell(STONEFALL_MAUL));
        assert_eq!(g.units[0].gold, gold + SHOP[STONEFALL_MAUL].2 / 2);
        assert_eq!(g.held(0), 0);
    }

    #[test]
    fn buyback_costs_gold_and_has_a_cooldown() {
        let mut g = quiet(0);
        g.units[0].level = 10;
        g.recompute(0);
        g.units[0].gold = 5000;
        assert!(!g.buyback(), "bought back alive");
        g.damage(5, 0, 1e6, true);
        assert!(!g.alive(0) && g.units[0].respawn > 20.);
        let cost = g.buyback_cost(0);
        let gold = g.units[0].gold;
        assert!(cost > 900 && cost < 2000, "cost {cost}");
        assert!(g.buyback());
        assert!(g.alive(0) && g.units[0].pos == fountain(0));
        assert_eq!(g.units[0].gold, gold - cost);
        assert!(cues(&g).contains(&Cue::Respawn { unit: 0 }));
        // the cooldown blocks a second buyback
        g.damage(5, 0, 1e6, true);
        assert!(!g.buyback() && g.buyback_cooldown(0) > 200.);
        // cost grows with level and time
        let mut h = quiet(0);
        h.units[0].level = 15;
        h.time = 1500.;
        assert!(h.buyback_cost(0) > cost + 800);
        // gold short: no buyback
        let mut g = quiet(0);
        g.damage(5, 0, 1e6, true);
        g.units[0].gold = 10;
        assert!(!g.buyback());
    }

    /// P1-9: a bot that keeps being held buys its Charm at once, even mid-opening; a
    /// second active comes only for a pressing need and only ahead of an upgrade it
    /// can't afford yet; there is never a third.
    #[test]
    fn bots_cleanse_early_and_take_a_second_active_only_when_it_pays() {
        let g0 = Game::with_seed(0, 3);
        let bot = (1..10)
            .find(|&i| {
                g0.bot_active_pick(i).is_none() && !matches!(g0.hero_of(i), Some(2 | 6 | 3 | 4 | 7))
            })
            .expect("a bot with no active item planned");
        let setup = |washable: u32, cc_deaths: u32, gold: usize, step: usize| {
            let mut g = Game::with_seed(0, 3);
            g.units[bot].pos = fountain(g.units[bot].team);
            g.units[bot].gold = gold;
            let e = &mut g.inner.ex[bot];
            (e.washable, e.disables, e.cc_deaths) = (washable, washable, cc_deaths);
            if step > 10 {
                g.inner.purse[bot].ledger.used_worth = 2 * SHOP[DAWNMILK_FLASK].2;
            }
            g
        };
        // held twice: not yet; three times: the Charm before the second opening item
        let mut g = setup(2, 0, 1000, 1);
        assert_eq!(g.bot_active_pick(bot), None);
        let mut g3 = setup(3, 0, 1000, 1);
        assert_eq!(g3.bot_active_pick(bot), Some(CLEARWATER));
        assert_eq!(g3.bot_next(bot), Some(CLEARWATER));
        g3.bot_shop(bot);
        assert_eq!(
            g3.units[bot].items[CLEARWATER], 1,
            "no early Charm: {:?}",
            g3.units[bot].items
        );
        g.bot_shop(bot);
        assert_eq!(g.units[bot].items[CLEARWATER], 0);
        // the Charm held, disables still killing it: the Shard, ahead of an upgrade it
        // can't afford yet
        let mut g = setup(3, 3, 1250, 99);
        g.units[bot].items[CLEARWATER] = 1;
        assert_eq!(g.bot_active_pick(bot), Some(WAYGLASS));
        g.bot_shop(bot);
        assert_eq!(
            g.units[bot].items[WAYGLASS], 1,
            "no second active: {:?}",
            g.units[bot].items
        );
        // ...but not when the upgrade is affordable now
        let mut g = setup(3, 3, 5000, 99);
        g.units[bot].items[CLEARWATER] = 1;
        assert_eq!(
            g.bot_active_pick(bot),
            None,
            "a second active over an affordable upgrade"
        );
        // no pressing need: no second active, however rich
        let mut g = setup(0, 0, 1300, 99);
        g.units[bot].items[CLEARWATER] = 1;
        assert_eq!(g.bot_active_pick(bot), None);
        // never a third
        let mut g = setup(9, 9, 5000, 99);
        g.units[bot].items[CLEARWATER] = 1;
        g.units[bot].items[WAYGLASS] = 1;
        assert_eq!(g.bot_active_pick(bot), None);
    }

    #[test]
    fn bots_build_their_items_sell_spares_and_buy_back() {
        // at the fountain with gold, a bot builds the first items of its build
        let mut g = Game::with_seed(0, 3);
        let bot = 1;
        let h = g.hero_of(bot).unwrap();
        let first = g.bot_next_goal(bot).unwrap();
        assert_eq!(first, BUILDS[h][BUILD_EARLY]);
        g.units[bot].gold = 6000;
        for _ in 0..3 {
            g.bot_shop(bot);
        }
        // owned, or already built on into the next boots
        assert!(g.bot_has(bot, first), "no {}", SHOP[first].0);
        assert!(g.units[bot].gold < 6000 - SHOP[first].2 + 1);
        let done = (0..ITEM_KINDS)
            .filter(|&k| ITEMS[k].category == Category::Upgrade && g.units[bot].items[k] > 0)
            .count();
        assert!(done >= 2, "completed: {done}");
        // full of things its build has no use for: sell the cheapest for room
        let mut g = Game::with_seed(0, 3);
        g.units[bot].items = [0; ITEM_KINDS];
        let spare = [
            PENUMBRA_SILK,
            SUNFORGED_CORE,
            EVENTIDE_HEARTSTONE,
            DEWLEAF_SPRIG,
            MOONDEW_BEAD,
            GALEFEATHER_SASH,
        ];
        let keep: Vec<usize> = spare
            .iter()
            .copied()
            .filter(|&k| {
                BUILDS[h].iter().any(|&b| {
                    b == k
                        || ITEMS[b].parts.contains(&k)
                        || ITEMS[b].parts.iter().any(|&p| ITEMS[p].parts.contains(&k))
                })
            })
            .collect();
        for k in spare {
            g.units[bot].items[k] += 1;
        }
        g.recompute(bot);
        g.units[bot].gold = 1000;
        g.bot_shop(bot);
        assert!(
            g.inner.sold[bot] >= 1,
            "nothing sold: {:?}",
            g.units[bot].items
        );
        // a part the build needs stays, or went into the item it builds
        for k in keep {
            let used = (0..ITEM_KINDS).any(|u| ITEMS[u].parts.contains(&k) && g.owned(bot, u) > 0);
            assert!(
                g.owned(bot, k) == 1 || used,
                "sold {} its build needs",
                SHOP[k].0
            );
        }
        // a dead bot buys back when enemies raid its base
        let mut g = quiet(0);
        g.time = 1300.;
        let bot = 2;
        g.units[bot].level = 12;
        g.units[bot].gold = 6000;
        g.damage(5, bot, 1e6, true);
        assert!(g.units[bot].respawn > 20.);
        g.units[6].pos = g.units[core_index(0)].pos + vec2(300., -300.);
        g.bot_dead(bot);
        assert!(g.alive(bot), "no buyback with the core under attack");
        assert!(g.inner.buybacks[bot] == 1);
        // ...but not to sit at home when nothing is going on early
        let mut g = quiet(0);
        g.units[bot].gold = 6000;
        g.damage(5, bot, 1e6, true);
        g.bot_dead(bot);
        assert!(!g.alive(bot));
    }

    #[test]
    fn bots_buy_team_auras_in_support_and_offlane_builds() {
        for (hero, role, aura) in [
            (2, Role::Support, HIGHCREST_BANNER),
            (6, Role::Support, HIGHCREST_BANNER),
            (13, Role::Support, EMBERVEIL_CLOAK),
            (1, Role::Offlane, SOVEREIGN_CUIRASS),
            (3, Role::Offlane, SOVEREIGN_CUIRASS),
            (14, Role::Offlane, OATHBLOOD_OFFERING),
        ] {
            let mut g = quiet(hero);
            g.inner.ex[0].role = role;
            g.units[0].pos = fountain(0);
            g.units[0].gold = 50_000;
            g.inner.purse[0].ledger.used_worth = 1000;
            for _ in 0..20 {
                g.bot_shop(0);
            }
            assert!(
                g.bot_has(0, aura),
                "{} ({role:?}) did not buy {}: {:?}",
                HEROES[hero],
                ITEMS[aura].name,
                g.units[0].items
            );
        }
    }

    #[test]
    fn assists_credit_recent_damage_and_debuffs_but_not_the_killer() {
        let mut g = quiet(0);
        g.time = 100.;
        // Dawn: 1 hits the victim, 3 only debuffs it, 2 hit it too long ago; 0 kills
        assert!((0..5).all(|j| g.units[j].team == 0) && g.units[5].team == 1);
        g.damage(2, 5, 1., true);
        g.time += ASSIST_WINDOW + 1.;
        g.damage(1, 5, 1., true);
        g.assist_tag(3, 5);
        g.time += 2.;
        g.damage(0, 5, 1e5, true);
        let a = |g: &Game, j: usize| g.inner.ex[j].assists;
        assert_eq!(g.units[0].kills, 1);
        assert_eq!((a(&g, 0), a(&g, 1), a(&g, 3), a(&g, 2)), (0, 1, 1, 0));
        // credit is cleared with the death: the next kill needs fresh help
        g.time += 60.;
        g.units[5].hp = g.units[5].max_hp;
        g.damage(0, 5, 1e5, true);
        assert_eq!((a(&g, 1), a(&g, 3)), (1, 1));
        // allies of the victim never earn assists on it
        g.damage(6, 7, 1., true);
        g.damage(0, 7, 1e5, true);
        assert_eq!(a(&g, 6), 0);
    }

    #[test]
    fn hero_death_and_respawn() {
        let (mut g, e) = duel(0);
        g.units[e].hp = 1.;
        // a 1 hp bot would flee; hold it still so the kill is deterministic
        g.inner.ex[e].stun = 2.;
        g.units[0].pos = g.units[e].pos - vec2(300., 0.);
        g.order(g.units[e].pos, false);
        for _ in 0..10 {
            g.step(0.1);
        }
        assert!(g.units[e].hp <= 0.);
        assert_eq!(g.units[0].kills, 1);
        assert_eq!(g.score[0], 1);
        assert!(g.units[e].respawn > 0.);
        // the cue ring keeps only recent cues: watch them as they come
        let mut seen = g.inner.cue_seq;
        let mut respawned = false;
        for _ in 0..400 {
            g.step(0.1);
            respawned |= g
                .cues_since(seen)
                .any(|c| c.cue == Cue::Respawn { unit: e });
            seen = g.inner.cue_seq;
        }
        assert!(g.units[e].hp > 0.);
        assert!(respawned || g.units[e].deaths > 1);
    }

    // ------------------------------------------------------------ hero mechanics

    /// Hero `hero` at level 6 with every rank, alone at (1600, 1600); the enemy
    /// hero 5 is frozen 200 to the east and every other bot at its fountain.
    fn lab(hero: usize) -> (Game, usize) {
        let mut g = quiet(hero);
        g.units[0].pos = combat_spot(&mut g);
        g.units[0].level = 6;
        g.recompute(0);
        g.units[0].hp = g.units[0].max_hp;
        g.units[0].mana = 10_000.;
        g.inner.ex[0].ranks = [1; 4];
        let e = 5;
        g.units[e].pos = g.units[0].pos + vec2(200., 0.);
        (g, e)
    }

    /// Step until hero 0's ability `slot` goes on cooldown; where the hero stood then.
    fn cast_spot(g: &mut Game, slot: usize, seconds: f32) -> Option<Vec2> {
        for _ in 0..(seconds * 30.) as usize {
            g.step(1. / 30.);
            if g.units[0].cd[slot] > 0. {
                return Some(g.units[0].pos);
            }
        }
        None
    }

    #[test]
    fn out_of_range_casts_walk_into_range_then_go_off() {
        // a unit-target spell: Tor's rock at a foe 1000 away (range 700)
        let (mut g, e) = lab(3);
        let start = g.units[0].pos;
        g.units[e].pos = start + vec2(1000., 0.);
        g.update_sight();
        assert!(!g.hidden(e, 0), "the foe must be in sight for the test");
        assert_eq!(
            g.preview_target(0, 0, g.units[e].pos),
            Some(e),
            "the aim preview shows it"
        );
        assert!(
            g.cast(0, g.units[e].pos),
            "an out-of-range target is a valid order"
        );
        assert!(
            matches!(g.inner.ex[0].order, Order::Cast { slot: 0, tgt: Some((t, _)), .. } if t == e),
            "{:?}",
            g.inner.ex[0].order
        );
        assert!(
            g.inner.ex[0].casting.is_none(),
            "no cast point before the hero is in range"
        );
        let at = cast_spot(&mut g, 0, 6.).expect("the rock was never thrown");
        let d = at.distance(g.units[e].pos);
        let reach = cast_range(3, 0).unwrap() + radius(g.units[e].kind) + 30.;
        assert!(
            d <= reach && d > reach - 120.,
            "thrown from {d:.0} away (reach {reach:.0})"
        );
        assert!(
            at.distance(start) > 150.,
            "the hero walked into range first"
        );

        // a point-target spell: Rylith's blast at a spot 1100 away (range 800) lands there
        let (mut g, _) = lab(2);
        let p = g.units[0].pos + vec2(1100., 0.);
        assert!(g.cast(0, p));
        assert!(matches!(
            g.inner.ex[0].order,
            Order::Cast {
                slot: 0,
                tgt: None,
                ..
            }
        ));
        let at = cast_spot(&mut g, 0, 6.).expect("the blast never went off");
        let d = at.distance(p);
        assert!(d <= 800. && d > 650., "cast from {d:.0} away");
        assert!(
            g.effects.iter().any(|f| f.to.distance(p) < 2.),
            "the blast landed on the aimed spot, not clamped short of it"
        );

        // in range, a cast goes off from where the hero stands
        let (mut g, e) = lab(3);
        let start = g.units[0].pos;
        assert!(g.cast(0, g.units[e].pos));
        assert!(g.inner.ex[0].casting.is_some());
        // (the hero may take a step after the spell: idling, it goes for the foe)
        assert!(cast_spot(&mut g, 0, 2.).is_some_and(|at| at.distance(start) < 20.));

        // Phantom Strike needs an enemy to land on: empty ground is refused
        let (mut g, e) = lab(4);
        let start = g.units[0].pos;
        let away = start - (g.units[e].pos - start).normalize_or(vec2(1., 0.)) * 600.;
        assert!(!g.cast(0, away), "Phantom Strike onto empty ground");
        assert_eq!(g.units[0].cd[0], 0.);
        // ...while on an enemy it blinks to its side
        let ep = g.units[e].pos;
        assert!(cast_now!(g, 0, ep));
        assert!(g.units[0].pos.distance(g.units[e].pos) < 150.);
        assert!(g.units[0].cd[0] > 0.);
    }

    #[test]
    fn a_new_order_or_a_lost_target_cancels_a_walking_cast() {
        let (mut g, e) = lab(3);
        g.units[e].pos = g.units[0].pos + vec2(1000., 0.);
        g.update_sight();
        assert!(g.cast(0, g.units[e].pos));
        steps(&mut g, 0.5);
        g.order(g.units[0].pos - vec2(300., 0.), false);
        assert!(matches!(g.inner.ex[0].order, Order::Move(_)));
        assert!(
            cast_spot(&mut g, 0, 4.).is_none(),
            "the move order replaced the cast"
        );

        // the target dies on the way: the hero stops and spends nothing
        let (mut g, e) = lab(3);
        g.units[e].pos = g.units[0].pos + vec2(1000., 0.);
        g.update_sight();
        g.units[0].mana = g.units[0].max_mana;
        assert!(g.cast(0, g.units[e].pos));
        steps(&mut g, 0.3);
        g.units[e].hp = 0.;
        steps(&mut g, 0.2);
        assert!(!matches!(g.inner.ex[0].order, Order::Cast { .. }));
        assert!(cast_spot(&mut g, 0, 3.).is_none());
        assert_eq!(g.units[0].mana, g.units[0].max_mana, "nothing was spent");

        // a second cast in range replaces the walk toward the first
        let (mut g, e) = lab(2);
        assert!(g.cast(0, g.units[0].pos + vec2(1100., 0.)));
        g.units[e].pos = g.units[0].pos + vec2(300., 0.);
        assert!(g.cast(1, g.units[e].pos));
        assert!(!matches!(g.inner.ex[0].order, Order::Cast { .. }));
    }

    #[test]
    fn hold_position_never_chases_and_stop_goes_back_to_idling() {
        // Tor is melee (range 150); a stunned creep stands 320 away
        let mut g = quiet(3);
        let me = g.units[0].pos;
        let c = creep(&mut g, 1, Kind::Melee, me + vec2(320., 0.));
        g.inner.ex[c].stun = 1e6;
        let hp = g.units[c].hp;
        g.hold();
        assert_eq!(g.inner.ex[0].order, Order::HoldPosition);
        steps(&mut g, 2.);
        assert!(g.units[0].pos.distance(me) < 2., "hold position walked off");
        assert_eq!(g.units[c].hp, hp, "hold position attacked out of range");

        // S: stop, then idle, which acquires the creep and walks over to hit it
        g.stop();
        assert_eq!(g.inner.ex[0].order, Order::Idle);
        steps(&mut g, 3.);
        assert!(
            g.units[0].pos.distance(me) > 100.,
            "the idle hero never went for the creep"
        );
        assert!(g.units[c].hp < hp, "the idle hero never hit the creep");

        // holding again, the hero hits what is in reach but lets it go when it leaves
        g.hold();
        let here = g.units[0].pos;
        let hp = g.units[c].hp;
        steps(&mut g, 2.);
        assert!(
            g.units[c].hp < hp,
            "hold position ignores a target in range"
        );
        g.units[c].pos = here + vec2(-300., 0.);
        let hp = g.units[c].hp;
        steps(&mut g, 2.);
        assert!(g.units[0].pos.distance(here) < 25., "hold position chased");
        assert_eq!(g.units[c].hp, hp);

        // an idle hero lets a target go once it gets well away
        g.stop();
        g.units[c].pos = g.units[0].pos + vec2(-900., 0.);
        let here = g.units[0].pos;
        steps(&mut g, 2.);
        assert!(
            g.units[0].pos.distance(here) < 2.,
            "idle chased a creep 900 away"
        );
    }

    #[test]
    fn every_match_fields_ten_different_heroes() {
        let mut fielded = [0usize; HEROES.len()];
        for seed in 0..40u64 {
            for pick in 0..HEROES.len() {
                let g = Game::with_seed(pick, seed);
                let mut heroes: Vec<usize> = (0..10).map(|i| g.hero_of(i).unwrap()).collect();
                assert_eq!(heroes[0], pick, "the player keeps the picked hero");
                assert!((0..10).all(|i| g.units[i].team == usize::from(i >= 5)));
                for &h in &heroes[1..] {
                    fielded[h] += 1;
                }
                heroes.sort();
                heroes.dedup();
                assert_eq!(heroes.len(), 10, "seed {seed}: a hero dealt twice");
                assert!(heroes.iter().all(|&h| h < HEROES.len()));
                let again = Game::with_seed(pick, seed);
                assert!(
                    (0..10).all(|i| again.hero_of(i) == g.hero_of(i)),
                    "not seeded"
                );
            }
        }
        // the bots really are shuffled between seeds
        let lineups: std::collections::BTreeSet<Vec<usize>> = (0..20u64)
            .map(|s| {
                let g = Game::with_seed(0, s);
                (0..10).map(|i| g.hero_of(i).unwrap()).collect()
            })
            .collect();
        assert!(lineups.len() > 10);
        // every hero gets dealt to the bots, about as often as the others
        let (lo, hi) = (fielded.iter().min().unwrap(), fielded.iter().max().unwrap());
        assert!(*lo > 0 && *hi < 2 * *lo, "uneven deal: {fielded:?}");
        let fixed = Game::with_lineup([9, 8, 7, 6, 5, 4, 3, 2, 1, 0], 3);
        assert_eq!(fixed.hero_of(0), Some(9));
        assert_eq!(fixed.hero_of(9), Some(0));
    }

    #[test]
    fn stun_stops_moving_attacking_and_casting() {
        let (mut g, e) = lab(0);
        let p0 = g.units[0].pos;
        let hp = g.units[e].hp;
        g.order(g.units[e].pos, false);
        g.stun(0, 1.5);
        assert!(!cast_now!(g, 0, g.units[e].pos), "cast while stunned");
        steps(&mut g, 1.2);
        assert!(g.units[e].hp >= hp, "attacked while stunned");
        assert_eq!(g.units[0].pos, p0, "moved while stunned");
        g.order(p0 + vec2(0., 400.), false);
        steps(&mut g, 0.2);
        assert_eq!(g.units[0].pos, p0, "walked while stunned");
        steps(&mut g, 0.5);
        assert!(
            g.units[0].pos.distance(p0) > 50.,
            "still frozen after the stun"
        );
        assert!(cast_now!(g, 0, g.units[e].pos));
    }

    #[test]
    fn silence_blocks_casts_but_not_attacks() {
        let (mut g, e) = lab(0);
        g.silence(0, 1.);
        assert!(!cast_now!(g, 0, g.units[e].pos), "cast while silenced");
        let hp = g.units[e].hp;
        g.order(g.units[e].pos, false);
        steps(&mut g, 1.1);
        assert!(g.units[e].hp < hp, "silence must not stop attacks");
        assert!(cast_now!(g, 0, g.units[e].pos), "silence never wore off");
        // Malvessa's Hex silences its target
        let (mut g, e) = lab(8);
        assert!(cast_now!(g, 1, g.units[e].pos));
        assert!(g.inner.ex[e].silence > 1. && g.inner.ex[e].slow > 1.);
    }

    #[test]
    fn root_holds_position_and_blocks_mobility_spells() {
        let (mut g, e) = lab(4);
        g.root(0, 1.);
        let p0 = g.units[0].pos;
        g.order(p0 + vec2(0., 400.), false);
        steps(&mut g, 0.5);
        assert_eq!(g.units[0].pos, p0, "walked while rooted");
        assert!(
            !cast_now!(g, 0, g.units[e].pos),
            "Phantom Strike while rooted"
        );
        assert!(cast_now!(g, 1, g.units[e].pos), "a root is not a silence");
        g.order(p0 + vec2(0., 400.), false);
        steps(&mut g, 0.8);
        assert!(g.units[0].pos.distance(p0) > 50., "still rooted");
        // God's Strength shrugs roots off
        let (mut g, _) = lab(1);
        assert!(cast_now!(g, 3, g.units[0].pos));
        g.root(0, 2.);
        assert_eq!(g.inner.ex[0].root, 0.);
        // Sprout roots its target and hurts over time
        let (mut g, e) = lab(6);
        assert!(cast_now!(g, 0, g.units[e].pos));
        assert!(g.inner.ex[e].root > 1.);
        assert!(g.inner.dots.iter().any(|d| d.tgt == e && d.kind == 8));
    }

    #[test]
    fn scatter_shot_knocks_enemies_back() {
        let (mut g, e) = lab(9);
        // east along the open top lane (a knockback stops at the trees)
        g.units[0].pos = vec2(1000., 497.);
        g.units[e].pos = vec2(1200., 494.);
        let p = g.units[e].pos;
        assert!(cast_now!(g, 0, p));
        assert!(g.inner.ex[e].knock_t > 0.);
        steps(&mut g, 0.5);
        let pushed = g.units[e].pos - p;
        assert!(pushed.x > 120. && pushed.y.abs() < 30., "pushed {pushed:?}");
    }

    #[test]
    fn boulder_toss_flies_then_stuns() {
        let (mut g, e) = lab(3);
        g.inner.ex[e].stun = 0.;
        // keep the bot's brain off so it stands where the boulder lands
        g.inner.ex[e].ai_t = 1e6;
        let seen = g.inner.cue_seq;
        assert!(cast_now!(g, 0, g.units[e].pos));
        assert_eq!(g.inner.missiles.len(), 1);
        assert_eq!(g.inner.ex[e].stun, 0., "stunned before the boulder landed");
        steps(&mut g, 0.4);
        assert!(g.inner.missiles.is_empty());
        assert!(g.inner.ex[e].stun > 0.5);
        assert!(g
            .cues_since(seen)
            .any(|c| c.cue == Cue::SpellImpact { src: 0, slot: 0 }));
    }

    #[test]
    fn invisibility_breaks_acquisition_until_the_ambush() {
        // a ranged creep beside Mortessa shoots her unless she is invisible (no
        // hero spell grants it any more; the mechanic stays for the sim)
        let hit = |vanish: bool| {
            let (mut g, _) = lab(4);
            let p = g.units[0].pos;
            let c = creep(&mut g, 1, Kind::Ranged, p + vec2(200., 0.));
            g.inner.ex[c].stun = 0.;
            if vanish {
                g.inner.ex[0].invis = 4.;
                g.inner.ex[0].ambush = 80.;
                g.update_sight();
                assert!(g.hidden(0, 1) && !g.hidden(0, 0));
            }
            let hp = g.units[0].hp;
            steps(&mut g, 1.5);
            let was_hit = g.units[0].hp < hp;
            (g, c, was_hit)
        };
        assert!(hit(false).2, "control: the creep never fired");
        let (mut g, c, was_hit) = hit(true);
        assert!(!was_hit, "a creep shot an invisible hero");
        assert!(g.inner.ex[c].target.is_none_or(|t| t.0 != 0));
        // the first attack out of hiding reveals and adds the ambush damage
        let ambush = g.inner.ex[0].ambush;
        assert!(ambush > 0. && g.inner.ex[0].invis > 1.);
        g.units[c].pos = g.units[0].pos + vec2(100., 0.);
        g.inner.ex[c].stun = 1e6;
        let chp = g.units[c].hp;
        g.order(g.units[c].pos, false);
        for _ in 0..60 {
            g.step(1. / 30.);
            if g.units[c].hp < chp {
                break;
            }
        }
        assert!(chp - g.units[c].hp > g.attack_damage(0) + 0.5 * ambush);
        assert_eq!(g.inner.ex[0].invis, 0., "attacking did not reveal");
        // clicking where an invisible enemy stands only walks there
        let (mut g, e) = lab(0);
        g.inner.ex[e].invis = 3.;
        g.order(g.units[e].pos, false);
        assert!(matches!(g.inner.ex[0].order, Order::Move(_)));
    }

    #[test]
    fn knockbacks_and_blinks_stop_at_the_trees() {
        let grid = nav::grid();
        // in the river where it runs north-west, the forest a few steps east
        // (clear of the hidden shops' clearings)
        let river = vec2(1300., 1300.);
        let (mut g, e) = lab(9);
        g.units[0].pos = river;
        g.units[e].pos = grid.nearest_open(river + vec2(60., 0.));
        // shoved east into the forest: it stops at the edge
        let p = g.units[e].pos;
        assert!(cast_now!(g, 0, p));
        for _ in 0..15 {
            g.step(1. / 30.);
            assert!(grid.walkable(g.units[e].pos), "shoved into a tree");
        }
        assert!(
            g.units[e].pos.x > p.x + 10.,
            "{:?} from {p:?}",
            g.units[e].pos
        );
        assert!(g.units[e].pos.x < p.x + 120.);
        // a blink (the Wayglass Shard) aimed into a grove lands on open ground
        let (mut g, _) = lab(0);
        g.units[0].pos = river;
        let tree = river + vec2(400., 0.);
        assert!(!grid.walkable(tree));
        g.units[0].items[WAYGLASS] = 1;
        assert!(g.use_item_by(0, 1, tree));
        assert!(grid.walkable(g.units[0].pos));
        assert!(g.units[0].pos.distance(river) > 100.);
    }

    #[test]
    fn grove_sentinel_fights_for_its_owner_then_expires() {
        let (mut g, _) = lab(6);
        let at = g.units[0].pos + vec2(0., -200.);
        assert!(cast_now!(g, 2, at));
        let s = (FIRST_MINION..g.units.len())
            .find(|&j| g.summon_owner(j) == Some(0))
            .expect("no sentinel");
        let seen = g.inner.cue_seq;
        steps(&mut g, 24.);
        assert!(g.alive(s), "the sentinel died early");
        steps(&mut g, 1.5);
        assert!(!g.alive(s), "the sentinel outlived its 25 s");
        assert!(g
            .cues_since(seen)
            .any(|c| c.cue == Cue::Death { unit: s, killer: s }));
        // recasting replaces the old sentinel
        let (mut g, _) = lab(6);
        assert!(cast_now!(g, 2, at));
        g.units[0].cd[2] = 0.;
        assert!(cast_now!(g, 2, at));
        let alive = (FIRST_MINION..g.units.len())
            .filter(|&j| g.summon_owner(j) == Some(0) && g.alive(j))
            .count();
        assert_eq!(alive, 1);
    }

    #[test]
    fn damage_over_time_ticks_then_ends() {
        let (mut g, _) = lab(4);
        let c = creep(&mut g, 1, Kind::Melee, at(1900., 1600.));
        g.inner.ex[c].stun = 1e6;
        let hp = g.units[c].hp;
        g.add_dot(0, c, 40., 3., 17);
        steps(&mut g, 0.6);
        let first = hp - g.units[c].hp;
        assert!((15. ..=25.).contains(&first), "first tick {first}");
        steps(&mut g, 3.);
        let total = hp - g.units[c].hp;
        assert!((110. ..=130.).contains(&total), "total {total}");
        assert!(g.inner.dots.is_empty());
        // Venom: Mortessa's attacks poison
        let (mut g, _) = lab(4);
        let at = g.units[0].pos + vec2(0., 120.);
        let c = creep(&mut g, 1, Kind::Melee, at);
        g.inner.ex[c].stun = 1e6;
        assert!(cast_now!(g, 2, g.units[0].pos));
        g.order(g.units[c].pos, false);
        steps(&mut g, 1.);
        assert!(g.inner.dots.iter().any(|d| d.tgt == c && d.kind == 17));
    }

    #[test]
    fn channels_break_on_orders_and_stuns() {
        let (mut g, e) = lab(0);
        let tp = g.units[e].pos;
        assert!(cast_now!(g, 3, tp));
        assert!(g.inner.ex[0].channel > 0. && g.inner.zones.iter().any(|z| z.channel));
        let hp = g.units[e].hp;
        steps(&mut g, 1.);
        assert!(g.units[e].hp < hp, "the barrage did nothing");
        g.order(g.units[0].pos + vec2(0., 300.), false);
        assert_eq!(g.inner.ex[0].channel, 0.);
        steps(&mut g, 0.1);
        assert!(g.inner.zones.is_empty(), "the barrage outlived its channel");
        // a stun breaks it too, and a channelling hero stands still
        let (mut g, e) = lab(0);
        assert!(cast_now!(g, 3, g.units[e].pos));
        let p0 = g.units[0].pos;
        steps(&mut g, 0.5);
        assert_eq!(g.units[0].pos, p0);
        g.stun(0, 0.5);
        assert_eq!(g.inner.ex[0].channel, 0.);
        steps(&mut g, 0.1);
        assert!(g.inner.zones.is_empty());
    }

    #[test]
    fn spells_fire_at_the_end_of_their_cast_point() {
        let (mut g, e) = lab(2); // Rylith: Crystal Nova, 0.3 s cast point
        g.inner.ex[e].ai_t = 1e6;
        let (mana, hp) = (g.units[0].mana, g.units[e].hp);
        let seen = g.inner.cue_seq;
        assert!(g.cast(0, g.units[e].pos));
        // the order is taken, nothing is spent or hit yet
        assert_eq!(g.cast_phase(0).map(|c| c.0), Some(0));
        assert_eq!(g.units[0].mana, mana);
        assert_eq!(g.units[0].cd[0], 0.);
        assert!(g
            .cues_since(seen)
            .any(|c| c.cue == Cue::CastStart { src: 0, slot: 0 }));
        assert!(!g
            .cues_since(seen)
            .any(|c| matches!(c.cue, Cue::Cast { .. })));
        steps(&mut g, CAST_POINT[2][0] - 0.05);
        assert_eq!(g.units[e].hp, hp, "the lance hit before its cast point");
        assert!(g.cast_phase(0).is_some());
        steps(&mut g, 0.1);
        assert!(g.cast_phase(0).is_none());
        assert!(g.units[e].hp < hp && g.units[0].mana < mana && g.units[0].cd[0] > 0.);
        assert!(g
            .cues_since(seen)
            .any(|c| c.cue == Cue::Cast { src: 0, slot: 0 }));
        // every spell of every hero takes at least one tick
        assert!(CAST_POINT.iter().flatten().all(|&t| t >= 1. / 30.));
    }

    #[test]
    fn a_hero_casts_one_spell_at_a_time() {
        let (mut g, e) = lab(1); // Svardan
        g.inner.autopilot = true;
        let tp = g.units[e].pos;
        assert!(g.cast_by(0, 0, tp));
        for slot in 1..4 {
            assert!(
                !g.cast_by(0, slot, tp),
                "slot {slot} began during a cast point"
            );
        }
        // a player cast order replaces the spell being wound up
        assert!(g.cast(1, tp));
        assert_eq!(g.cast_phase(0).map(|c| c.0), Some(1));
        let mut seen = g.inner.cue_seq;
        let mut fired = 0;
        for _ in 0..60 {
            g.step(1. / 30.);
            let n = g
                .cues_since(seen)
                .filter(|c| matches!(c.cue, Cue::Cast { src: 0, .. }))
                .count();
            assert!(n <= 1, "{n} spells went off on one tick");
            fired += n;
            seen = g.inner.cue_seq;
            let _ = g.cast_by(0, 0, tp) || g.cast_by(0, 2, tp) || g.cast_by(0, 3, tp);
        }
        assert!(fired >= 3, "only {fired} spells fired");
        assert!(g.units[0].cd[1] > 0., "the replacing cast never fired");
    }

    #[test]
    fn orders_and_stuns_cancel_a_cast_point_for_free() {
        let (mut g, e) = lab(5); // Embra: Dragonfire, 0.3 s
        g.units[0].max_mana = g.units[0].mana;
        let mana = g.units[0].mana;
        assert!(g.cast(0, g.units[e].pos));
        g.order(g.units[0].pos + vec2(0., 200.), false);
        assert!(g.cast_phase(0).is_none());
        steps(&mut g, 0.5);
        assert_eq!(g.units[0].mana, mana);
        assert_eq!(g.units[0].cd[0], 0.);
        assert!(g.inner.missiles.is_empty());
        assert!(g.cast(0, g.units[e].pos));
        g.stun(0, 0.2);
        steps(&mut g, 0.5);
        assert!(g.cast_phase(0).is_none() && g.units[0].cd[0] == 0.);
        assert!(g.inner.missiles.is_empty(), "a stunned cast still fired");
        // standing still while casting
        assert!(g.cast(0, g.units[e].pos));
        let p0 = g.units[0].pos;
        g.inner.ex[0].order = Order::Move(p0 + vec2(400., 0.));
        steps(&mut g, 0.2);
        assert_eq!(g.units[0].pos, p0, "walked during the cast point");
    }

    #[test]
    fn bots_never_break_their_own_channel() {
        let (mut g, e) = lab(0); // Windra: Focus Volley
        g.inner.autopilot = true;
        g.inner.ex[e].ai_t = 1e6;
        assert!(g.cast_by(0, 3, g.units[e].pos));
        steps(&mut g, 0.5);
        assert!(g.inner.ex[0].channel > 2., "the barrage did not start");
        let tp = g.units[e].pos;
        for slot in 0..3 {
            assert!(!g.cast_by(0, slot, tp), "slot {slot} cut the channel");
        }
        // even badly hurt, the bot holds the channel to the end
        g.units[0].hp = 0.1 * g.units[0].max_hp;
        let left = g.inner.ex[0].channel;
        g.ai(0);
        steps(&mut g, 1.);
        assert!(g.inner.ex[0].channel > left - 1.2 && g.inner.ex[0].channel > 0.);
    }

    #[test]
    fn players_break_a_channel_only_with_a_new_order() {
        let (mut g, e) = lab(0);
        g.inner.ex[e].ai_t = 1e6;
        assert!(cast_now!(g, 3, g.units[e].pos));
        assert!(g.inner.ex[0].channel > 2.);
        // a new cast order ends it
        assert!(cast_now!(g, 0, g.units[e].pos));
        assert_eq!(
            g.inner.ex[0].channel, 0.,
            "a new cast order ends the channel"
        );
        // a refused order leaves it running; walking home is an order too
        let (mut g, e) = lab(0);
        assert!(cast_now!(g, 3, g.units[e].pos));
        g.units[0].cd[0] = 5.;
        assert!(!g.cast(0, g.units[e].pos));
        assert!(
            g.inner.ex[0].channel > 2.,
            "a refused cast broke the channel"
        );
        g.walk_home();
        assert_eq!(g.inner.ex[0].channel, 0.);
        assert!(matches!(g.inner.ex[0].order, Order::Move(_)));
    }

    #[test]
    fn stoneweight_pins_only_enemies_that_stay_in_it() {
        let (mut g, e) = lab(3);
        let other = 6;
        let c = g.units[e].pos;
        g.units[other].pos = c + vec2(0., 150.);
        for j in [e, other] {
            let x = &mut g.inner.ex[j];
            x.stun = 0.;
            x.root = 1e6;
            x.silence = 1e6;
            g.units[j].max_hp = 5000.;
            g.units[j].hp = 5000.;
        }
        let seen = g.inner.cue_seq;
        assert!(cast_now!(g, 3, c));
        // the slow starts light and grows while they stand in it
        steps(&mut g, 0.3);
        let early = g.inner.ex[e].slow_pct;
        assert!((early - PIN_SLOW.0).abs() < 0.06, "early slow {early}");
        steps(&mut g, 0.5);
        // `other` steps out for a moment: its count starts over
        let back = g.units[other].pos;
        g.units[other].pos = c + vec2(0., 900.);
        steps(&mut g, 0.4);
        g.units[other].pos = back;
        assert!(g.inner.ex[e].slow_pct > early + 0.1, "slow did not grow");
        assert_eq!(g.inner.ex[e].stun, 0., "pinned too soon");
        let hp = g.units[e].hp;
        steps(&mut g, 0.5);
        assert!(
            g.inner.ex[e].stun > 1.,
            "not pinned after {PIN_TIME}s inside"
        );
        let taken = hero_base(g.hero_of(e).unwrap()).taken;
        let hit = hp - g.units[e].hp;
        assert!(hit > 0.9 * 260. * taken, "pin dealt {hit}");
        assert!(g
            .cues_since(seen)
            .any(|c| c.cue == Cue::SpellImpact { src: 0, slot: 3 }));
        // it pins once: no second stun or blow while the ground lasts
        g.inner.ex[e].stun = 0.;
        let hp = g.units[e].hp;
        steps(&mut g, 0.6);
        assert_eq!(g.inner.ex[e].stun, 0.);
        assert!(hp - g.units[e].hp < 0.1 * 260. * taken);
        // `other` has been back inside for 1.1 s (1.6 s counting before it left):
        // stepping out started its count over, so it is pinned only later
        assert_eq!(
            g.inner.ex[other].stun, 0.,
            "stepping out did not reset the count"
        );
        steps(&mut g, 0.5);
        assert!(
            g.inner.ex[other].stun > 0.,
            "a full {PIN_TIME}s inside did not pin"
        );
    }

    #[test]
    fn nightbound_strikes_sharpens_her_hits_and_follows_a_fleeing_hero() {
        let (mut g, e) = lab(4);
        g.units[e].max_hp = 8000.;
        g.units[e].hp = 8000.;
        let seen = g.inner.cue_seq;
        let hp = g.units[e].hp;
        assert!(cast_now!(g, 3, g.units[e].pos));
        let x = &g.inner.ex[e];
        assert!(x.mark > 3.5 && x.mark_src == 0 && x.mark_steps == 3);
        assert!(
            g.units[0].pos.distance(g.units[e].pos) < 100.,
            "did not step in"
        );
        assert!(hp - g.units[e].hp > 100., "no opening strike");
        // her attacks on the bound hero hit harder; spells and allies' attacks don't
        let amp = g.inner.ex[e].mark_amp;
        let spell = g.damage(0, e, 100., true);
        let hit = g.damage(0, e, 100., false);
        let ally = g.damage(1, e, 100., false);
        assert!((hit / spell - (1. + amp)).abs() < 1e-3, "{hit} vs {spell}");
        assert!((ally / spell - 1.).abs() < 1e-3);
        // it flees past the leash: she steps behind it and strikes
        steps(&mut g, 0.6);
        let away = g.units[0].pos + vec2(500., 0.);
        g.units[e].pos = away;
        let hp = g.units[e].hp;
        steps(&mut g, 0.1);
        assert!(g.units[0].pos.distance(away) < 100., "did not follow");
        assert_eq!(g.inner.ex[e].mark_steps, 2);
        assert!(hp - g.units[e].hp > 100., "no strike on the step");
        assert!(g
            .cues_since(seen)
            .any(|c| c.cue == Cue::SpellImpact { src: 0, slot: 3 }));
        // a root holds her
        g.inner.ex[0].root = 2.;
        g.units[e].pos = g.units[0].pos + vec2(500., 0.);
        steps(&mut g, 0.7);
        assert_eq!(g.inner.ex[e].mark_steps, 2, "stepped while rooted");
        // too far: the bind snaps
        g.inner.ex[0].root = 0.;
        g.units[e].pos = g.units[0].pos + vec2(BIND_BREAK + 200., 0.);
        steps(&mut g, 0.1);
        assert_eq!(g.inner.ex[e].mark, 0.);
    }

    /// The "+30% Deathmark Dmg" talent reaches the strikes of the steps behind a
    /// fleeing hero, not only the first one.
    #[test]
    fn deathmark_steps_take_the_damage_talent() {
        let strike = |talent: bool| -> f32 {
            let mut g = quiet(4);
            if talent {
                g.inner.ex[0].talents[3] = 1;
            }
            let v = 5;
            g.inner.ex[v].stun = 1e6;
            g.units[v].pos = g.units[0].pos + vec2(BIND_LEASH + 60., 0.);
            g.units[v].max_hp = 1e6;
            g.units[v].hp = 1e6;
            g.update_sight();
            let e = &mut g.inner.ex[v];
            (e.mark, e.mark_src, e.mark_amp) = (4., 0, 0.25);
            (e.mark_steps, e.mark_cd, e.mark_base) = (3, 0., 100.);
            let before = g.units[v].hp;
            g.bind_step(v);
            assert_eq!(g.inner.ex[v].mark_steps, 2, "no step");
            before - g.units[v].hp
        };
        let (plain, talented) = (strike(false), strike(true));
        assert!(
            plain > 0. && talented > plain * 1.25,
            "{plain} vs {talented}"
        );
    }

    /// The counterplay readout: the pin count rises in step with the heavy ground's own
    /// count while the enemy stands in it (0 outside, 0 once pinned); the bind shows
    /// its time, steps and the binder while she is in sight, and a hidden binder is
    /// never named (nor how far she is).
    #[test]
    fn counterplay_reads_the_pin_and_the_bind_and_hides_a_hidden_binder() {
        let (mut g, e) = lab(3);
        let foe_team = g.units[0].team;
        let c = g.units[e].pos;
        let x = &mut g.inner.ex[e];
        (x.stun, x.root, x.silence) = (0., 1e6, 1e6);
        g.units[e].max_hp = 5000.;
        g.units[e].hp = 5000.;
        g.update_sight();
        assert_eq!(g.counterplay(e, foe_team).unwrap().pin, 0.);
        assert!(cast_now!(g, 3, c));
        let mut last = 0.;
        let mut rose = 0;
        for _ in 0..90 {
            g.step(1. / 30.);
            if g.inner.ex[e].stun > 0. {
                break;
            }
            let pin = g.counterplay(e, foe_team).unwrap().pin;
            assert!(
                pin + 1e-4 >= last,
                "the pin count fell from {last} to {pin}"
            );
            assert!(pin <= PIN_TIME);
            assert!(
                (pin - g.inner.ex[e].weight).abs() <= 0.5 + 0.06,
                "readout {pin}, sim {}",
                g.inner.ex[e].weight
            );
            rose += (pin > last) as usize;
            last = pin;
        }
        assert!(
            g.inner.ex[e].stun > 0. && last > 1.2 && rose > 20,
            "pinned at {last} after {rose} rises"
        );
        assert_eq!(
            g.counterplay(e, foe_team).unwrap().pin,
            0.,
            "the meter outlived the pin"
        );
        // outside the heavy ground: nothing
        let (mut g, e) = lab(3);
        g.update_sight();
        assert!(cast_now!(g, 3, g.units[e].pos + vec2(900., 0.)));
        steps(&mut g, 0.6);
        assert_eq!(g.counterplay(e, foe_team).unwrap().pin, 0.);

        // Deathmark, as the bound side sees it
        let (mut g, e) = lab(4);
        let bound_team = g.units[e].team;
        g.units[e].max_hp = 8000.;
        g.units[e].hp = 8000.;
        assert!(cast_now!(g, 3, g.units[e].pos));
        g.update_sight();
        let seen = g.counterplay(e, bound_team).unwrap();
        assert!(
            seen.bind > 3.5 && seen.steps == 3 && seen.binder == Some(0),
            "{seen:?}"
        );
        assert!((seen.reach - g.units[0].pos.distance(g.units[e].pos)).abs() < 0.01);
        // she vanishes: the bound side keeps its timer and steps, and learns nothing of her
        g.inner.ex[0].invis = 3.;
        let hid = g.counterplay(e, bound_team).unwrap();
        assert!(g.hidden(0, bound_team));
        assert_eq!(
            (hid.binder, hid.reach),
            (None, 0.),
            "a hidden binder was named: {hid:?}"
        );
        assert_eq!((hid.bind, hid.steps), (seen.bind, seen.steps));
        // and a hero the asking side can't see gives nothing at all
        assert_eq!(g.counterplay(0, bound_team), None);
    }

    #[test]
    fn granite_skin_blunts_attacks_not_spells() {
        let (mut g, e) = lab(0);
        let plain = g.damage(e, 0, 100., false);
        let (mut g, e) = lab(3);
        let p = g.units[0].pos;
        assert!(cast_now!(g, 1, p));
        let attack = g.damage(e, 0, 100., false);
        let spell = g.damage(e, 0, 100., true);
        let k = hero_base(3).taken / hero_base(0).taken;
        assert!(attack < 0.7 * plain * k, "armour {attack} vs {plain}");
        assert!(spell > 0.95 * plain * k, "armour reduced a spell");
    }

    #[test]
    fn auras_heal_allies_over_time() {
        let hurt = |grove: bool| {
            let (mut g, _) = lab(6);
            let ally = 1;
            g.inner.ex[ally].stun = 1e6;
            g.units[ally].pos = g.units[0].pos + vec2(150., 0.);
            g.units[ally].hp = 200.;
            if grove {
                let p = g.units[0].pos;
                assert!(cast_now!(g, 1, p));
            }
            steps(&mut g, 3.);
            g.units[ally].hp
        };
        assert!(hurt(true) > hurt(false) + 60.);
    }

    // ------------------------------------------------------------ fog for clients

    #[test]
    fn fog_hides_unseen_level_ups_denies_deaths_and_effects() {
        let mut g = quiet(0);
        g.update_sight();
        // Dusk's fountain lies in Dawn's fog; the player's spot is in Dawn's sight
        let dark = fountain(1);
        let lit = g.units[0].pos;
        assert!(!g.sees(0, dark) && g.sees(0, lit) && g.sees(1, dark));
        let enemy = 5;
        g.units[enemy].pos = dark;
        let foe_creep = creep(&mut g, 1, Kind::Melee, dark);
        let heard = |g: &Game, team: usize| {
            g.cues_since(g.inner.cue_seq - 1)
                .last()
                .unwrap()
                .heard_by(team)
        };
        let hidden_from_dawn = [
            Cue::LevelUp { unit: enemy },
            Cue::Deny {
                src: enemy,
                victim: foe_creep,
            },
            Cue::Death {
                unit: foe_creep,
                killer: enemy,
            },
            Cue::Bounty {
                src: enemy,
                gold: 40,
            },
            Cue::Learn {
                unit: enemy,
                slot: 1,
            },
            Cue::Cast {
                src: enemy,
                slot: 0,
            },
            Cue::CastStart {
                src: enemy,
                slot: 0,
            },
            Cue::SpellImpact {
                src: enemy,
                slot: 3,
            },
            Cue::AttackHit {
                src: enemy,
                tgt: foe_creep,
            },
            Cue::Respawn { unit: enemy },
        ];
        for c in hidden_from_dawn {
            g.cue(dark, c);
            assert_eq!(
                heard(&g, 0),
                Heard::Hidden,
                "{c:?} leaked through Dawn's fog"
            );
            assert_eq!(heard(&g, 1), Heard::Seen, "{c:?} hidden from its own team");
        }
        // an enemy hero falling in the fog is public news, but nothing to see there
        g.cue(
            dark,
            Cue::Death {
                unit: enemy,
                killer: 0,
            },
        );
        assert_eq!(heard(&g, 0), Heard::Announced);
        // the team's own units, and public announcements, always reach it
        for c in [
            Cue::LevelUp { unit: 0 },
            Cue::Death {
                unit: 1,
                killer: enemy,
            },
            Cue::Death {
                unit: STRUCT0 + 7,
                killer: enemy,
            },
            Cue::FirstBlood { killer: enemy },
            Cue::MultiKill {
                killer: enemy,
                n: 2,
            },
            Cue::Streak {
                killer: enemy,
                n: 3,
            },
            Cue::StreakBroken {
                victim: enemy,
                n: 3,
            },
            Cue::TowerFall { team: 1 },
            Cue::TowerUnderAttack { team: 0 },
            Cue::Victory { team: 1 },
        ] {
            g.cue(dark, c);
            assert_eq!(heard(&g, 0), Heard::Seen, "{c:?} kept from Dawn");
        }
        // an alarm is the owner's news only
        g.cue(lit, Cue::TowerUnderAttack { team: 1 });
        assert_eq!(heard(&g, 0), Heard::Seen, "in sight");
        g.cue(dark, Cue::TowerUnderAttack { team: 1 });
        assert_eq!(heard(&g, 0), Heard::Hidden);
        // in sight but invisible: a level-up must not give the hero away
        g.units[enemy].pos = lit;
        g.inner.ex[enemy].invis = 5.;
        g.cue(lit, Cue::LevelUp { unit: enemy });
        assert_eq!(heard(&g, 0), Heard::Hidden, "invisible hero's level-up");
        g.inner.ex[enemy].invis = 0.;
        g.cue(lit, Cue::LevelUp { unit: enemy });
        assert_eq!(heard(&g, 0), Heard::Seen);
        // effects remember who saw them go off
        g.fx(dark, dark, 120., 1, 0.5, 4);
        assert_eq!(g.effects.last().unwrap().seen, [false, true]);
        g.fx(dark, lit, 40., 1, 0.5, 21);
        assert_eq!(
            g.effects.last().unwrap().seen,
            [true, true],
            "a dash into sight"
        );
        g.fx(dark, dark, 120., 0, 0.5, 4);
        assert_eq!(
            g.effects.last().unwrap().seen,
            [true, true],
            "own effect in the fog"
        );
        // missiles, zones and auras
        let m = Missile {
            pos: dark,
            to: lit,
            tgt: None,
            speed: 900.,
            src: enemy,
            team: 1,
            hero: 0,
            slot: 0,
            rank: 1,
            kind: 10,
        };
        assert!(!g.shows_missile(0, &m) && g.shows_missile(1, &m));
        let mut z = Zone {
            pos: dark,
            to: dark,
            r: 200.,
            team: 1,
            src: enemy,
            left: 3.,
            tick: 0.,
            slot: NO_SLOT,
            period: 0.5,
            dmg: 10.,
            heal: 0.,
            slow: 0.,
            follow: None,
            channel: false,
            single: false,
            pin_dmg: 0.,
            pin_stun: 0.,
            amp: 0.,
            wall: false,
            kind: 10,
        };
        assert!(!g.shows_zone(0, &z));
        z.pos = lit;
        z.to = lit;
        assert!(g.shows_zone(0, &z));
        z.follow = Some(enemy);
        g.inner.ex[enemy].invis = 5.;
        assert!(!g.shows_zone(0, &z), "an aura gave an invisible hero away");
    }

    #[test]
    fn concealed_item_origins_stay_hidden_while_public_impacts_remain() {
        let mut g = quiet(0);
        let enemy = 5;
        g.units[enemy].pos = g.units[0].pos + vec2(120., 0.);
        g.inner.ex[enemy].stun = 0.;
        g.inner.ex[enemy].invis = 5.;
        g.inner.ex[enemy].pearls = 1;
        g.update_sight();
        assert!(g.sees(0, g.units[enemy].pos) && g.hidden(enemy, 0));
        assert!(g.use_pearl_by(enemy));
        let bloom = g.effects.last().unwrap();
        assert_eq!(bloom.kind, 11);
        assert_eq!(bloom.seen, [false, true]);
        assert_eq!(bloom.from_seen, [false, true]);

        for k in [HUSHFALL_SCEPTER, WYRDWOOD_STAFF, ARCFLARE_WAND] {
            let mut g = quiet(0);
            let enemy = 5;
            g.units[0].pos = ARENA;
            g.units[enemy].pos = ARENA + vec2(220., 0.);
            g.units[enemy].items[k] = 1;
            g.inner.ex[enemy].stun = 0.;
            g.inner.ex[enemy].invis = 5.;
            g.update_sight();
            assert!(g.sees(0, g.units[enemy].pos) && g.hidden(enemy, 0));
            let first = g.effects.len();
            let slot = active_slot(k).unwrap();
            assert!(
                g.use_item_by(enemy, slot, g.units[0].pos),
                "{} failed",
                SHOP[k].0
            );
            let beam = g.effects[first..]
                .iter()
                .find(|e| e.kind == 19 && e.from != e.to)
                .unwrap();
            assert!(beam.seen[0], "{} hid its visible impact", SHOP[k].0);
            assert!(!beam.from_seen[0], "{} disclosed its caster", SHOP[k].0);
            assert!(beam.seen[1] && beam.from_seen[1]);
        }
    }

    #[test]
    fn misses_do_not_reveal_a_target_hidden_from_the_viewer() {
        let mut g = quiet(0);
        let enemy = 5;
        g.units[enemy].pos = g.units[0].pos + vec2(200., 0.);
        g.inner.ex[enemy].invis = 5.;
        g.update_sight();
        assert!(g.hidden(enemy, 0));
        let src_id = g.units[0].id;
        g.miss(0, src_id, enemy, MissCause::Evaded);
        let cue = g.cues_since(g.inner.cue_seq - 1).last().unwrap();
        assert_eq!(cue.heard_by(0), Heard::Hidden);
        assert_eq!(cue.heard_by(1), Heard::Seen);
        g.inner.ex[enemy].invis = 0.;
        g.miss(0, src_id, enemy, MissCause::Evaded);
        let cue = g.cues_since(g.inner.cue_seq - 1).last().unwrap();
        assert_eq!(cue.heard_by(0), Heard::Seen);
    }

    /// The critic's round-3 measurement (player hero 8, seed 7, bots on both sides):
    /// every enemy level-up, deny, creep or summon death and spell effect in a cell
    /// Dawn can't see must stay hidden from Dawn's client.
    #[test]
    fn fog_leaks_nothing_over_a_whole_match() {
        let mut g = Game::with_seed(8, 7);
        g.inner.autopilot = true;
        // Dawn plants no Watchlights, so its fog has room for Dusk's creeps to die
        // in; Dusk's wards are planted and broken in Dawn's fog
        g.inner.ward_stock[0] = 0;
        g.inner.ward_restock[0] = f32::INFINITY;
        // Guarantee a hidden creep death even if every lane kill is in sight.
        // The summon expires on the first tick, before the first wave reuses its slot.
        let fixture = g.summon(5, fountain(1), 100., 10., 1. / 30.);
        assert!(g.hidden(fixture, 0));
        let mut fixture_death = false;
        let mut seen = g.inner.cue_seq;
        let (mut fogged, mut leaked) = ([0usize; 5], [0usize; 5]);
        let mut fx_leaks = 0;
        let mut announced = 0;
        while g.winner.is_none() && g.time < 1500. {
            g.step(1. / 30.);
            for c in g.cues_since(seen) {
                // (its first death; a later summon may take over the slot)
                if !fixture_death
                    && c.cue
                        == (Cue::Death {
                            unit: fixture,
                            killer: fixture,
                        })
                {
                    assert!(!g.sees(0, c.pos), "the fixture died in Dawn's sight");
                    assert_eq!(c.heard_by(0), Heard::Hidden, "the fixture death leaked");
                    fixture_death = true;
                }
                let (k, unit) = match c.cue {
                    Cue::LevelUp { unit } => (0, unit),
                    Cue::Deny { src, .. } => (1, src),
                    Cue::Death { unit, .. } if unit >= FIRST_MINION => (2, unit),
                    Cue::Death { unit, .. } if unit < 10 => (3, unit),
                    Cue::Plant { src } => (4, src),
                    _ => continue,
                };
                if g.units[unit].team != 1 || g.sees(0, c.pos) {
                    continue;
                }
                fogged[k] += 1;
                match c.heard_by(0) {
                    Heard::Hidden => {}
                    Heard::Announced if k == 3 => announced += 1,
                    _ => leaked[k] += 1,
                }
            }
            seen = g.inner.cue_seq;
            for e in g
                .effects
                .iter()
                .filter(|e| e.life >= e.duration && e.team == 1)
            {
                if !g.sees(0, e.from) && !g.sees(0, e.to) && e.seen[0] {
                    fx_leaks += 1;
                }
            }
        }
        eprintln!(
            "fog over {:.0} s: fogged level-ups/denies/deaths/hero deaths/ward plants {fogged:?}, leaked {leaked:?}, effects leaked {fx_leaks}, hero deaths announced {announced}",
            g.time
        );
        assert_eq!(leaked, [0; 5]);
        assert_eq!(fx_leaks, 0);
        assert!(fixture_death, "the hidden summon never expired");
        assert!(
            fogged[0] > 0 && fogged[2] > 0,
            "the match never tested the fog: {fogged:?}"
        );
    }

    // ------------------------------------------------------- active items and the Gloamwell

    /// Run `g` for `seconds` of sim time.
    fn advance(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds * 30.).round() as usize {
            g.step(1. / 30.);
        }
    }

    /// `quiet(hero)` with the player holding active item `SHOP[k]`.
    fn holding(hero: usize, k: usize) -> Game {
        let mut g = quiet(hero);
        g.units[0].items[k] = 1;
        g.recompute(0);
        g
    }

    #[test]
    fn active_items_are_bought_once_each() {
        let mut g = quiet(0);
        g.units[0].pos = fountain(0);
        g.units[0].gold = 5000;
        assert!(g.buy(CLEARWATER));
        assert!(!g.can_buy(0, CLEARWATER), "a second Charm");
        assert!(g.buy(WAYGLASS) && g.buy(HEARTHWARD));
        for (slot, &k) in ACTIVE_ITEMS.iter().enumerate().take(3) {
            assert_eq!(active_slot(k), Some(slot));
            assert!(g.item_ready(0, slot), "slot {slot} not ready after buying");
        }
        assert_eq!(active_slot(0), None);
        // a stun stops every item; a hero without the item has nothing to use
        g.inner.ex[0].stun = 1.;
        assert!((0..3).all(|s| !g.item_ready(0, s)));
        assert!(!quiet(0).use_item(0, ARENA));
    }

    #[test]
    fn quick_buy_and_auto_combine_keep_active_items_unique() {
        let mut g = holding(0, CLEARWATER);
        g.units[0].gold = 5_000;
        assert!(
            !g.set_goal(Some(CLEARWATER)),
            "a second Charm became the goal"
        );
        assert!(!g.buy_recipe(CLEARWATER), "a second Charm recipe was paid");

        g.inner.purse[0].goal = Some(CLEARWATER);
        g.inner.purse[0].stash[DEWLEAF_SPRIG] = 1;
        g.inner.purse[0].stash[CAIRN_BELT] = 1;
        let gold = g.units[0].gold;
        assert!(!g.pay_goal_recipe(0), "goal auto-pay bypassed uniqueness");
        assert_eq!(g.units[0].gold, gold);

        g.inner.purse[0].recipes[CLEARWATER] = 1;
        g.after_change(0, false);
        assert_eq!(g.owned(0, CLEARWATER), 1);
        assert_eq!(g.inner.purse[0].recipes[CLEARWATER], 1);
        assert_eq!(g.inner.purse[0].stash[DEWLEAF_SPRIG], 1);
        assert_eq!(g.inner.purse[0].stash[CAIRN_BELT], 1);
    }

    #[test]
    fn clearwater_charm_washes_off_disables_then_waits_out_its_cooldown() {
        let mut g = holding(0, CLEARWATER);
        let p = g.units[0].pos;
        let id = g.units[0].id;
        let e = &mut g.inner.ex[0];
        (e.root, e.silence, e.slow, e.slow_pct, e.dot) = (3., 3., 3., 0.4, 3.);
        g.inner.dots.push(Dot {
            src: 5,
            tgt: 0,
            tgt_id: id,
            dps: 30.,
            left: 3.,
            tick: 0.,
            kind: 17,
            slot: NO_SLOT,
        });
        let slowed = g.speed(0);
        // a silence does not stop an item
        assert!(g.use_item(0, p));
        let e = &g.inner.ex[0];
        assert_eq!((e.root, e.silence, e.slow, e.dot), (0., 0., 0., 0.));
        assert!(
            !g.inner.dots.iter().any(|d| d.tgt == 0),
            "the poison stayed"
        );
        assert!(g.speed(0) > slowed);
        assert!(cues(&g).contains(&Cue::ItemUse { src: 0, slot: 0 }));
        assert_eq!(g.item_cooldown(0, 0), ITEM_COOLDOWN[0]);
        assert!(!g.use_item(0, p), "used twice");
        advance(&mut g, ITEM_COOLDOWN[0] - 1.);
        assert!(!g.item_ready(0, 0), "ready early");
        advance(&mut g, 1.2);
        assert!(g.item_ready(0, 0), "cooldown never ran out");
    }

    #[test]
    fn wayglass_shard_steps_at_most_its_range_and_a_root_holds_it() {
        let mut g = holding(0, WAYGLASS);
        let p = g.units[0].pos;
        let far = p + vec2(2000., 0.);
        g.inner.ex[0].root = 2.;
        assert!(!g.use_item(1, far), "stepped while rooted");
        g.inner.ex[0].root = 0.;
        g.inner.ex[0].silence = 2.;
        assert!(g.use_item(1, far), "a silence stopped the Shard");
        let q = g.units[0].pos;
        assert!(
            q.distance(p) <= WAYGLASS_RANGE + 40.,
            "stepped {:.0}",
            q.distance(p)
        );
        assert!(
            q.x - p.x > 0.6 * WAYGLASS_RANGE,
            "stepped the wrong way: {q:?}"
        );
        assert_eq!(nav::grid().nearest_open(q), q, "landed off open ground");
        // a short aim steps short
        advance(&mut g, ITEM_COOLDOWN[1] + 0.5);
        let p = g.units[0].pos;
        assert!(g.use_item(1, p + vec2(0., 150.)));
        assert!(g.units[0].pos.distance(p) < 200.);
    }

    /// The critic's seed-7 reproduction: Rylith orders Crystal Nova out of range (she
    /// starts walking toward it), then steps away with the Wayglass Shard. The walk
    /// and the cast belong to the spot she left: six seconds with no input after the
    /// step must see no movement back and no Crystal Nova spent.
    #[test]
    fn wayglass_escape_drops_the_pending_cast_and_walk() {
        let mut g = Game::with_seed(2, 7);
        g.inner.next_wave = f32::INFINITY;
        for i in 1..10 {
            g.inner.ex[i].ai_t = 1e6;
        }
        g.units[0].items[WAYGLASS] = 1;
        g.recompute(0);
        g.inner.ex[0].ranks = [1, 0, 4, 0];
        g.units[0].mana = g.units[0].max_mana;
        g.units[0].pos = vec2(2200., 2600.);
        g.hold();
        assert!(g.cast(0, vec2(3150., 1650.)), "Crystal Nova refused");
        assert!(matches!(g.inner.ex[0].order, Order::Cast { slot: 0, .. }));
        steps(&mut g, 0.2);
        assert!(g.use_item(1, vec2(1500., 3300.)), "the Shard refused");
        // The new mid T1 may resolve a small body overlap over the first ticks.
        steps(&mut g, 0.5);
        let landed = g.units[0].pos;
        let mana = g.units[0].mana;
        assert!(
            landed.distance(vec2(2200., 2600.)) > 300.,
            "the Shard barely moved: {landed:?}"
        );
        assert!(
            !matches!(g.inner.ex[0].order, Order::Cast { .. }),
            "the cast order survived the step"
        );
        assert_eq!(g.inner.ex[0].target, None);
        for t in 0..180 {
            g.step(1. / 30.);
            assert!(
                g.units[0].pos.distance(landed) < 0.01,
                "walked back {:.1} by tick {t}: landed {landed:?}, now {:?}, order {:?}, calm {}",
                g.units[0].pos.distance(landed),
                g.units[0].pos,
                g.inner.ex[0].order,
                g.inner.ex[0].calm
            );
        }
        assert_eq!(g.units[0].cd[0], 0., "Crystal Nova went off with no input");
        assert!(g.units[0].mana >= mana, "mana spent with no input");
        // the next order is obeyed as usual
        g.order(landed + vec2(200., 0.), false);
        steps(&mut g, 0.5);
        assert!(g.units[0].pos.distance(landed) > 50.);
    }

    /// Every blink and dash used as an escape: a move order and an out-of-range cast
    /// in progress, an enemy hero standing 400 from the landing spot (an idle hero
    /// would chase it), then the escape. Six seconds without input: no step back,
    /// no chase, nothing cast. A bot's order ends too (it holds until it thinks).
    #[test]
    fn every_escape_drops_the_old_order_and_never_walks_back() {
        // no hero carries a ground dash any more: the Wayglass Shard is the one
        // point-targeted escape, and it must drop the old order
        let dashes: Vec<(usize, usize)> = (0..HEROES.len())
            .flat_map(|h| (0..4).map(move |s| (h, s)))
            .filter(|&(h, s)| crate::kit::ability(h, s).aim == crate::kit::Aim::Dash)
            .collect();
        assert!(dashes.is_empty(), "{dashes:?}");
        // a bot that steps away holds where it lands until its next think
        let mut g = quiet(0);
        let b = 3;
        g.units[b].items[WAYGLASS] = 1;
        g.inner.ex[b].stun = 0.;
        g.inner.ex[b].ai_t = 1e6;
        g.units[b].pos = vec2(2000., 2800.);
        g.inner.ex[b].order = Order::Move(vec2(2600., 2200.));
        assert!(g.use_item_by(b, 1, vec2(1500., 3300.)));
        assert_eq!(g.inner.ex[b].order, Order::Hold);
        let landed = g.units[b].pos;
        steps(&mut g, 1.);
        assert!(g.units[b].pos.distance(landed) < 0.01);
    }

    /// Mobility range after terrain: from open ground all over the map (lanes past
    /// groves, base corners, the rim), every dash at every rank and the Wayglass
    /// Shard, aimed 900 out in 24 directions, land on open ground, exactly where the
    /// shared `landing` (the aim preview) says, never past their reach.
    #[test]
    fn dashes_and_the_shard_land_in_reach_on_open_ground_as_previewed() {
        let grid = nav::grid();
        let mut kinds: Vec<(usize, Option<usize>)> = vec![(0, None)];
        for h in 0..HEROES.len() {
            for s in 0..4 {
                if crate::kit::ability(h, s).aim == crate::kit::Aim::Dash {
                    kinds.push((h, Some(s)));
                }
            }
        }
        let origins: Vec<Vec2> = (0..12)
            .flat_map(|j| {
                (0..12).map(move |i| vec2(150. + i as f32 * 410., 150. + j as f32 * 410.))
            })
            .chain([
                vec2(2000., 2800.),
                vec2(120., 2400.),
                vec2(4680., 2400.),
                vec2(2400., 4680.),
            ])
            .map(|p| grid.nearest_open(p))
            .collect();
        let (mut n, mut snapped, mut worst) = (0, 0, 0f32);
        for &(h, slot) in &kinds {
            let mut g = Game::with_seed(h, 3);
            g.inner.next_wave = f32::INFINITY;
            for i in 1..10 {
                g.inner.ex[i].stun = 1e6;
                g.units[i].pos = BASES[g.units[i].team];
            }
            g.units[0].items[WAYGLASS] = 1;
            g.recompute(0);
            // hundreds of dashes hit whatever stands near the origins: keep the
            // buildings (and so the match) standing throughout
            for j in 0..g.units.len() {
                if is_struct(g.units[j].kind) {
                    g.units[j].hp = 1e9;
                }
            }
            let ranks = if slot.is_some() { 1..=4 } else { 1..=1 };
            for rank in ranks {
                if let Some(s) = slot {
                    g.inner.ex[0].ranks[s] = rank;
                }
                let reach = slot.map_or(WAYGLASS_RANGE, |s| {
                    crate::kit::ability(h, s).reach[rank - 1]
                });
                for &from in &origins {
                    for k in 0..24 {
                        let aim =
                            from + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 24.) * 900.;
                        g.units[0].pos = from;
                        g.units[0].mana = 10_000.;
                        g.units[0].cd = [0.; 4];
                        g.inner.ex[0].item_cd = [0.; ACTIVES];
                        let want = landing(from, aim, reach);
                        match slot {
                            Some(s) => assert!(g.fire(0, s, aim, None)),
                            None => assert!(g.use_item_by(0, 1, aim)),
                        }
                        let q = g.units[0].pos;
                        n += 1;
                        let what = slot.map_or("Wayglass Shard", |s| SPELLS[h][s].0);
                        assert!(
                            grid.walkable(q),
                            "{what} r{rank} {from:?} -> {aim:?}: closed ground {q:?}"
                        );
                        assert!(
                            q.distance(want) < 0.01,
                            "{what} r{rank}: landed {q:?}, preview {want:?}"
                        );
                        let d = q.distance(from);
                        worst = worst.max(d - reach);
                        assert!(
                            d <= reach + 0.01,
                            "{what} r{rank} {from:?} -> {aim:?}: {d:.2} > {reach}"
                        );
                        let straight = from + (aim - from).normalize() * reach;
                        if q.distance(straight) > 1. {
                            snapped += 1;
                        }
                    }
                }
            }
        }
        assert!(
            snapped > 200,
            "only {snapped} of {n} landings met trees, rocks or the rim"
        );
        assert!(worst <= 0.01, "overshoot {worst}");
    }

    #[test]
    fn hearthward_lantern_shields_allied_heroes_in_reach_only() {
        let mut g = holding(0, HEARTHWARD);
        let p = g.units[0].pos;
        let (r, base, per, t) = HEARTHWARD_SHIELD;
        let (near, far, foe) = (1, 2, 5);
        assert_eq!(
            [g.units[near].team, g.units[far].team, g.units[foe].team],
            [0, 0, 1]
        );
        g.units[near].pos = p + vec2(r - 100., 0.);
        g.units[far].pos = p + vec2(r + 200., 0.);
        g.units[foe].pos = p + vec2(0., 200.);
        assert!(g.use_item(2, p));
        let want = base + per * g.units[0].level as f32;
        for (j, shielded) in [(0, true), (near, true), (far, false), (foe, false)] {
            let e = &g.inner.ex[j];
            assert_eq!(e.shield > 0., shielded, "hero {j}");
            if shielded {
                assert!((e.shield - want).abs() < 0.01 && (e.shield_t - t).abs() < 0.01);
            }
        }
        // the shield soaks a hit
        let hp = g.units[near].hp;
        g.damage(foe, near, 50., true);
        assert_eq!(g.units[near].hp, hp);
        assert!(g.inner.ex[near].shield < want);
    }

    /// `quiet(hero)` with the player holding `ITEMS[k]`, and its `ACTIVE_ITEMS` slot.
    fn using(hero: usize, k: usize) -> (Game, usize) {
        (holding(hero, k), active_slot(k).unwrap())
    }

    /// A creep of `team` at `pos` that soaks any number of hits (its health is
    /// set back before each one by the tests).
    fn dummy(g: &mut Game, team: usize, pos: Vec2) -> usize {
        let c = creep(g, team, Kind::Melee, pos);
        g.units[c].max_hp = 10_000.;
        g.units[c].hp = 10_000.;
        c
    }

    #[test]
    fn every_item_active_waits_out_its_cooldown() {
        for (slot, &k) in ACTIVE_ITEMS.iter().enumerate() {
            // the Lodestar Scroll is a channel, spent and cooled down only on landing
            // (a_lodestar_scroll_lands_beside_the_tower_after_its_channel)
            if k == LODESTAR {
                continue;
            }
            let name = SHOP[k].0;
            let mut g = holding(0, k);
            if stacks(k) {
                g.units[0].items[k] = 2;
            }
            // an enemy hero in reach, for the Scepter to silence
            let p = g.units[0].pos;
            g.units[5].pos = p + vec2(300., 0.);
            assert!(g.use_item(slot, p + vec2(300., 0.)), "{name} refused");
            assert!(
                cues(&g).contains(&Cue::ItemUse { src: 0, slot }),
                "{name}: no cue"
            );
            assert_eq!(g.item_cooldown(0, slot), ITEM_COOLDOWN[slot], "{name}");
            let q = g.units[0].pos;
            assert!(!g.use_item(slot, q), "{name} used twice");
            advance(&mut g, ITEM_COOLDOWN[slot] - 0.5);
            assert!(!g.item_ready(0, slot), "{name} ready early");
            advance(&mut g, 0.7);
            assert!(g.item_ready(0, slot), "{name} never came back");
            if stacks(k) {
                assert_eq!(g.units[0].items[k], 1, "{name}: one charge used");
                assert_eq!(g.ledger(0).used_worth, SHOP[k].2, "{name}");
            }
        }
    }

    #[test]
    fn dawnchime_censer_heals_allied_heroes_in_reach_only() {
        let (mut g, slot) = using(0, DAWNCHIME_CENSER);
        let p = g.units[0].pos;
        let (r, base, per) = CENSER_HEAL;
        let (near, far, foe) = (1, 2, 5);
        g.units[near].pos = p + vec2(r - 100., 0.);
        g.units[far].pos = p + vec2(r + 200., 0.);
        g.units[foe].pos = p + vec2(0., 200.);
        for j in [0, near, far, foe] {
            g.units[j].hp = 100.;
        }
        assert!(g.use_item(slot, p));
        let heal = base + per * g.units[0].level as f32;
        for (j, healed) in [(0, true), (near, true), (far, false), (foe, false)] {
            let want = if healed { 100. + heal } else { 100. };
            assert!(
                (g.units[j].hp - want).abs() < 0.01,
                "hero {j}: {}",
                g.units[j].hp
            );
        }
    }

    #[test]
    fn stoneshell_blocks_every_hit_and_twinlight_turns_spells_back() {
        // Cairnstone Mantle: every enemy hit is `STONESHELL.0` lower while it lasts
        let (mut g, slot) = using(0, CAIRNSTONE_MANTLE);
        let foe = 5;
        let (block, t) = STONESHELL;
        let hit = |g: &mut Game, ability: bool| {
            let hp = g.units[0].hp;
            g.damage(foe, 0, 120., ability);
            hp - g.units[0].hp
        };
        let plain = hit(&mut g, false);
        assert!(plain > block + 20.);
        let p = g.units[0].pos;
        assert!(g.use_item(slot, p));
        assert!((hit(&mut g, false) - (plain - block)).abs() < 0.01);
        advance(&mut g, t + 0.2);
        assert!(
            (hit(&mut g, false) - plain).abs() < 0.01,
            "the block outlasted {t} s"
        );
        // Twinlight Mirror: an enemy hero's spell hurts less and part of it rebounds
        let (mut g, slot) = using(0, TWINLIGHT_MIRROR);
        let (secs, cut, _) = TWINLIGHT;
        let plain = hit(&mut g, true);
        let p = g.units[0].pos;
        assert!(g.use_item(slot, p));
        let foe_hp = g.units[foe].hp;
        let taken = hit(&mut g, true);
        assert!(
            (taken - plain * (1. - cut)).abs() < 0.01,
            "took {taken} of {plain}"
        );
        assert!(g.units[foe].hp < foe_hp, "nothing rebounded");
        // a creep's hit is no spell: it doesn't rebound
        let c = dummy(&mut g, 1, p + vec2(60., 0.));
        let hp = g.units[c].hp;
        g.damage(c, 0, 50., false);
        assert_eq!(g.units[c].hp, hp);
        advance(&mut g, secs + 0.2);
        assert!(
            (hit(&mut g, true) - plain).abs() < 0.01,
            "the mirror outlasted {secs} s"
        );
    }

    #[test]
    fn hushfall_silences_the_enemy_hero_nearest_the_aim_in_reach() {
        let (mut g, slot) = using(0, HUSHFALL_SCEPTER);
        let p = g.units[0].pos;
        let (r, t) = HUSH;
        // nobody in reach: nothing happens and the Scepter stays ready
        g.units[5].pos = p + vec2(r + 150., 0.);
        assert!(!g.use_item(slot, p + vec2(r + 150., 0.)));
        assert!(g.item_ready(0, slot));
        // two in reach: the one nearer the aim
        g.units[5].pos = p + vec2(300., 0.);
        g.units[6].pos = p + vec2(-300., 0.);
        assert!(g.use_item(slot, p + vec2(-350., 0.)));
        assert!((g.inner.ex[6].silence - t).abs() < 0.01);
        assert_eq!(g.inner.ex[5].silence, 0.);
    }

    #[test]
    fn hushfall_and_hex_refuse_airborne_heroes_without_cost() {
        for k in [HUSHFALL_SCEPTER, WYRDWOOD_STAFF] {
            let (mut g, slot) = using(0, k);
            let p = g.units[0].pos;
            g.units[5].kind = Kind::Hero(10);
            g.units[5].pos = p + vec2(150., 0.);
            g.inner.ex[5].aloft = SKYFALL_TIME;
            g.inner.ex[5].assist_by[0] = -1.;
            let uses = g.inner.item_uses[slot];
            assert!(
                !g.use_item(slot, g.units[5].pos),
                "{} targeted a hero in flight",
                SHOP[k].0
            );
            assert!(g.item_ready(0, slot));
            assert_eq!(g.inner.ex[0].item_cd[slot], 0.);
            assert_eq!(g.inner.item_uses[slot], uses);
            assert_eq!(g.inner.ex[5].assist_by[0], -1.);
            assert_eq!(g.inner.ex[5].silence, 0.);

            g.inner.ex[5].aloft = 0.;
            assert!(g.use_item(slot, g.units[5].pos));
            assert!(g.inner.ex[5].silence > 0.);
            assert_eq!(g.inner.ex[5].assist_by[0], g.time);
        }
    }

    #[test]
    fn frostveil_halo_hurts_and_slows_enemies_in_its_ring_only() {
        let (mut g, slot) = using(0, FROSTVEIL_HALO);
        let p = g.units[0].pos;
        let (r, _, _, pct, t) = FROST_RING;
        let (near, far, ally) = (5, 6, 1);
        g.units[near].pos = p + vec2(r - 150., 0.);
        g.units[far].pos = p + vec2(r + 150., 0.);
        g.units[ally].pos = p + vec2(0., 200.);
        let c = creep(&mut g, 1, Kind::Melee, p + vec2(0., 100. - r));
        let tower = tower_index(1, 0, 0);
        let hp: Vec<f32> = g.units.iter().map(|u| u.hp).collect();
        assert!(g.use_item(slot, p));
        for j in [near, c] {
            assert!(g.units[j].hp < hp[j], "unit {j} unhurt");
            let e = &g.inner.ex[j];
            assert!(
                (e.slow - t).abs() < 0.01 && (e.slow_pct - pct).abs() < 0.01,
                "unit {j} not slowed"
            );
        }
        for j in [0, ally, far, tower] {
            assert_eq!(g.units[j].hp, hp[j], "unit {j} hurt");
            assert_eq!(g.inner.ex[j].slow, 0., "unit {j} slowed");
        }
    }

    #[test]
    fn boots_finals_sprint_replenish_and_brace() {
        // Rushgale Striders: a burst of move and attack speed
        let (mut g, slot) = using(0, RUSHGALE_STRIDERS);
        let p = g.units[0].pos;
        let (speed, period) = (g.speed(0), g.haste_factor(0));
        assert!(g.use_item(slot, p));
        let (t, ms, _) = SPRINT;
        assert!((g.inner.ex[0].haste - t).abs() < 0.01);
        assert!(
            (g.speed(0) - speed * (1. + ms)).abs() < 0.5,
            "{speed} -> {}",
            g.speed(0)
        );
        assert!(g.haste_factor(0) < period);
        advance(&mut g, t + 0.2);
        assert!(
            (g.speed(0) - speed).abs() < 0.5,
            "the sprint outlasted {t} s"
        );
        // Wellspring Sabatons: mana for allied heroes in reach only
        let (mut g, slot) = using(0, WELLSPRING_SABATONS);
        let p = g.units[0].pos;
        let (r, base, per) = REPLENISH;
        let (near, far, foe) = (1, 2, 5);
        g.units[near].pos = p + vec2(r - 100., 0.);
        g.units[far].pos = p + vec2(r + 200., 0.);
        g.units[foe].pos = p + vec2(0., 200.);
        for j in [0, near, far, foe] {
            g.units[j].mana = 0.;
        }
        assert!(g.use_item(slot, p));
        let mana = base + per * g.units[0].level as f32;
        for (j, filled) in [(0, true), (near, true), (far, false), (foe, false)] {
            let want = if filled {
                mana.min(g.units[j].max_mana)
            } else {
                0.
            };
            assert!(
                (g.units[j].mana - want).abs() < 0.01,
                "hero {j}: {}",
                g.units[j].mana
            );
        }
        // Rampart Greaves: shed the slow, take the shield
        let (mut g, slot) = using(0, RAMPART_GREAVES);
        let p = g.units[0].pos;
        g.inner.ex[0].slow = 3.;
        g.inner.ex[0].slow_pct = 0.5;
        assert!(g.use_item(slot, p));
        let (base, per, t) = BRACE;
        let e = &g.inner.ex[0];
        assert_eq!(e.slow, 0.);
        assert!((e.shield - (base + per * g.units[0].level as f32)).abs() < 0.01);
        assert!((e.shield_t - t).abs() < 0.01);
        let hp = g.units[0].hp;
        g.damage(5, 0, 50., true);
        assert_eq!(g.units[0].hp, hp, "the shield let a small hit through");
    }

    #[test]
    fn haste_sources_keep_their_own_magnitudes_and_expirations() {
        for ultimate_first in [false, true] {
            for seconds in [3., 5.] {
                let (mut g, sprint) = using(11, RUSHGALE_STRIDERS);
                // Press the Attack: +40% attack speed for 4 s at rank 1
                g.inner.ex[0].ranks[1] = 1;
                let p = g.units[0].pos;
                let speed = g.speed(0);
                let items = Game::item_stats(&g.units[0].items).attack_speed;
                if ultimate_first {
                    assert!(g.fire(0, 1, p, Some(0)));
                    assert!(g.use_item(sprint, p));
                } else {
                    assert!(g.use_item(sprint, p));
                    assert!(g.fire(0, 1, p, Some(0)));
                }
                assert_eq!(g.inner.ex[0].hastes.len(), 2);
                assert!((g.inner.ex[0].haste_ms - SPRINT.1).abs() < 1e-5);
                assert!((g.inner.ex[0].haste_as - 0.4).abs() < 1e-5);
                advance(&mut g, seconds);
                let e = &g.inner.ex[0];
                if seconds < 4. {
                    assert!((e.haste_as - 0.4).abs() < 1e-5);
                    assert_eq!(e.haste_ms, 0.);
                    assert!((g.speed(0) - speed).abs() < 0.01);
                    let want = 1. / (1. + items + 0.4);
                    assert!((g.haste_factor(0) - want).abs() < 0.001);
                } else {
                    assert!(e.hastes.is_empty());
                    assert_eq!((e.haste, e.haste_ms, e.haste_as), (0., 0., 0.));
                    assert!((g.speed(0) - speed).abs() < 0.01);
                }
            }
        }
    }

    #[test]
    fn mid_tier_boots_quickstep_welltap_and_steadfast() {
        let (mut g, slot) = using(0, HASTEWEAVE_BOOTS);
        let p = g.units[0].pos;
        let speed = g.speed(0);
        assert!(g.use_item(slot, p));
        let (t, ms, attack) = QUICKSTEP;
        assert!((g.inner.ex[0].haste - t).abs() < 0.01);
        assert!((g.speed(0) - speed * (1. + ms)).abs() < 0.5);
        assert_eq!(g.inner.ex[0].haste_as, attack);
        assert_eq!(g.inner.ex[0].item_cd[slot], 24.);
        assert!(!g.use_item(slot, p), "Quickstep ignored its cooldown");
        advance(&mut g, t + 0.2);
        assert!((g.speed(0) - speed).abs() < 0.5);

        let (mut g, slot) = using(0, SUNSTRIDE_SABATONS);
        let p = g.units[0].pos;
        let (r, base, per) = WELLTAP;
        let (near, far, foe) = (1, 2, 5);
        g.units[near].pos = p + vec2(r - 100., 0.);
        g.units[far].pos = p + vec2(r + 200., 0.);
        g.units[foe].pos = p + vec2(0., 200.);
        for j in [0, near, far, foe] {
            g.units[j].mana = 0.;
        }
        assert!(g.use_item(slot, p));
        let mana = base + per * g.units[0].level as f32;
        for (j, filled) in [(0, true), (near, true), (far, false), (foe, false)] {
            let want = if filled {
                mana.min(g.units[j].max_mana)
            } else {
                0.
            };
            assert!((g.units[j].mana - want).abs() < 0.01, "hero {j}");
        }
        assert_eq!(g.inner.ex[0].item_cd[slot], 48.);

        let (mut g, slot) = using(0, GALEBORNE_GREAVES);
        let p = g.units[0].pos;
        g.inner.ex[0].slow = 3.;
        g.inner.ex[0].slow_pct = 0.5;
        assert!(g.use_item(slot, p));
        let (base, per, t) = STEADFAST;
        let e = &g.inner.ex[0];
        assert_eq!((e.slow, e.slow_pct), (0., 0.));
        assert!((e.shield - (base + per * g.units[0].level as f32)).abs() < 0.01);
        assert!((e.shield_t - t).abs() < 0.01);
        assert_eq!(e.item_cd[slot], 34.);
        let hp = g.units[0].hp;
        g.damage(5, 0, 50., true);
        assert_eq!(g.units[0].hp, hp, "Steadfast let a small hit through");
    }

    #[test]
    fn mid_tier_boots_activate_from_human_inventory_slots() {
        for boots in [HASTEWEAVE_BOOTS, SUNSTRIDE_SABATONS, GALEBORNE_GREAVES] {
            let (mut g, active) = using(0, boots);
            let inventory = g
                .item_slots(0)
                .iter()
                .position(|&k| k == Some(boots))
                .unwrap();
            let p = g.units[0].pos;
            assert!(g.use_slot_by(0, inventory, p), "{}", ITEMS[boots].name);
            assert_eq!(g.inner.ex[0].item_cd[active], ITEM_COOLDOWN[active]);
            assert_eq!(g.inner.item_uses[active], 1);
            assert!(cues(&g).contains(&Cue::ItemUse {
                src: 0,
                slot: active
            }));
        }
    }

    #[test]
    fn bots_use_mid_tier_boot_actives_and_keep_them_as_upgrades() {
        for boots in [HASTEWEAVE_BOOTS, SUNSTRIDE_SABATONS, GALEBORNE_GREAVES] {
            let (mut g, slot) = using(0, boots);
            let p = g.units[0].pos;
            g.units[0].hp = 0.3 * g.units[0].max_hp;
            g.units[0].mana = 0.2 * g.units[0].max_mana;
            g.units[5].pos = p + vec2(200., 0.);
            g.update_sight();
            g.ai_final_items(0);
            assert!(
                g.inner.ex[0].item_cd[slot] > 0.,
                "bot did not use {}",
                ITEMS[boots].name
            );

            let mut g = holding(0, boots);
            g.units[0].pos = fountain(0);
            g.units[0].items[PENUMBRA_SILK] = 5;
            g.recompute(0);
            assert!(g.bot_sell_spare(0));
            assert_eq!(g.units[0].items[boots], 1);
            assert_eq!(g.units[0].items[PENUMBRA_SILK], 4);
        }
    }

    #[test]
    fn skyrift_dash_slows_where_it_lands_and_a_root_holds_it() {
        let (mut g, slot) = using(0, SKYRIFT_SHARD);
        let p = g.units[0].pos;
        let (reach, r, pct, t) = RIFT_DASH;
        let aim = p + vec2(2000., 0.);
        let (near, far) = (5, 6);
        g.units[near].pos = p + vec2(reach, 60.);
        g.units[far].pos = p + vec2(-400., 0.);
        g.inner.ex[0].root = 2.;
        assert!(!g.use_item(slot, aim), "dashed while rooted");
        g.inner.ex[0].root = 0.;
        assert!(g.use_item(slot, aim));
        let q = g.units[0].pos;
        assert!(q.distance(p) <= reach + 40., "dashed {:.0}", q.distance(p));
        assert!(q.x - p.x > reach - 200., "fell short: {q:?}");
        assert!(g.units[near].pos.distance(q) <= r);
        let e = &g.inner.ex[near];
        assert!(
            (e.slow - t).abs() < 0.01 && (e.slow_pct - pct).abs() < 0.01,
            "not slowed"
        );
        assert_eq!(g.inner.ex[far].slow, 0., "slowed far from the landing");
    }

    #[test]
    fn highcrest_banner_shelters_allies_near_and_rallies_them() {
        let (mut g, slot) = using(0, HIGHCREST_BANNER);
        let p = g.units[0].pos;
        let (r, armor, _) = BANNER_AURA;
        let (near, far, foe) = (1, 2, 5);
        g.units[near].pos = p + vec2(r - 100., 0.);
        g.units[far].pos = p + vec2(r + 300., 0.);
        g.units[foe].pos = p + vec2(0., 200.);
        advance(&mut g, 0.1);
        for (j, inside) in [(0, true), (near, true), (far, false), (foe, false)] {
            assert_eq!(g.inner.ex[j].banner, inside, "hero {j}");
        }
        // the aura's armour blunts basic attacks on the ally inside it
        let hit = |g: &mut Game, j: usize| {
            g.units[j].hp = g.units[j].max_hp;
            g.damage(foe, j, 100., false);
            g.units[j].max_hp - g.units[j].hp
        };
        let sheltered = hit(&mut g, near);
        g.inner.ex[near].banner = false;
        let bare = hit(&mut g, near);
        let cut = |a: f32| 1. - 0.06 * a / (1. + 0.06 * a);
        assert!(sheltered < bare, "{sheltered} vs {bare}");
        assert!(
            (sheltered / bare - cut(armor)).abs() < 0.02,
            "{sheltered} / {bare}"
        );
        // Rally hastes the allied heroes in reach only
        assert!(g.use_item(slot, p));
        let (_, t, ms, attack) = RALLY;
        for (j, hasted) in [(0, true), (near, true), (far, false), (foe, false)] {
            let e = &g.inner.ex[j];
            assert_eq!(e.haste > 0., hasted, "hero {j}");
            if hasted {
                assert!((e.haste - t).abs() < 0.01 && e.haste_ms == ms && e.haste_as == attack);
            }
        }
    }

    #[test]
    fn hex_refuses_watchlight_orders_and_cancels_a_walk_to_plant() {
        let mut g = holding(0, WATCHLIGHT);
        let p = g.units[0].pos;
        g.inner.ex[0].hex = 2.;
        assert!(!g.plant(p + vec2(100., 0.)));
        assert_eq!(g.units[0].items[WATCHLIGHT], 1);
        assert_eq!(g.inner.wards_planted[0], 0);

        g.inner.ex[0].hex = 0.;
        let far = p + vec2(WARD_RANGE + 400., 0.);
        assert!(g.plant(far));
        assert!(matches!(g.inner.ex[0].order, Order::Plant(_)));
        g.inner.ex[0].hex = 2.;
        g.step(1. / 30.);
        assert!(!matches!(g.inner.ex[0].order, Order::Plant(_)));
        assert_eq!(g.units[0].items[WATCHLIGHT], 1);
        assert_eq!(g.inner.wards_planted[0], 0);

        g.inner.ex[0].hex = 0.;
        assert!(g.plant(p + vec2(100., 0.)));
        g.step(1. / 30.);
        assert_eq!(g.units[0].items[WATCHLIGHT], 0);
        assert_eq!(g.inner.wards_planted[0], 1);
    }

    #[test]
    fn wyrdwood_hex_stops_attacks_spells_and_items() {
        let (mut g, slot) = using(0, WYRDWOOD_STAFF);
        let p = g.units[0].pos;
        let (r, t, pct) = HEX;
        let foe = 5;
        g.units[foe].pos = p + vec2(r + 150., 0.);
        assert!(!g.use_item(slot, g.units[foe].pos), "hexed out of reach");
        g.units[foe].pos = p + vec2(150., 0.);
        g.inner.ex[foe].stun = 0.;
        g.units[foe].items[CLEARWATER] = 1;
        let charm = active_slot(CLEARWATER).unwrap();
        assert!(g.item_ready(foe, charm));
        assert!(g.use_item(slot, p + vec2(150., 0.)));
        let e = &g.inner.ex[foe];
        assert!((e.hex - t).abs() < 0.01 && (e.silence - t).abs() < 0.01);
        assert!((e.slow_pct - pct).abs() < 0.01);
        assert!(!g.item_ready(foe, charm), "a hexed hero used an item");
        assert!(g.attack(foe, 0));
        assert!(g.inner.ex[foe].swing.is_none(), "a hexed hero swung");
        // held still meanwhile (the bot would walk off)
        g.inner.ex[foe].stun = 1e6;
        advance(&mut g, t + 0.1);
        assert_eq!(g.inner.ex[foe].hex, 0.);
        g.inner.ex[foe].stun = 0.;
        assert!(g.item_ready(foe, charm));
        g.units[foe].pos = p + vec2(150., 0.);
        g.inner.ex[foe].atk_cd = 0.;
        g.inner.ex[foe].swing = None;
        assert!(g.attack(foe, 0));
        assert!(
            g.inner.ex[foe].swing.is_some(),
            "still disarmed after the hex"
        );
    }

    #[test]
    fn ravenous_frenzy_and_briar_ward() {
        // Ravenous Sickle: faster swings and more lifesteal, more damage taken
        let (mut g, slot) = using(7, RAVENOUS_SICKLE);
        let p = g.units[0].pos;
        let c = dummy(&mut g, 1, p + vec2(80., 0.));
        let id = g.units[0].id;
        let steal = |g: &mut Game| {
            g.units[0].hp = 200.;
            g.units[c].hp = 10_000.;
            g.land(0, id, c, 100.);
            (g.units[0].hp - 200.) / (10_000. - g.units[c].hp)
        };
        let hurt = |g: &mut Game| {
            g.units[0].hp = g.units[0].max_hp;
            g.damage(5, 0, 100., true);
            g.units[0].max_hp - g.units[0].hp
        };
        let (plain, period, taken) = (steal(&mut g), g.haste_factor(0), hurt(&mut g));
        assert!(g.use_item(slot, p));
        let (secs, attack, ls, more) = FRENZY;
        assert!((steal(&mut g) - plain - ls).abs() < 0.01);
        let items = Game::item_stats(&g.units[0].items).attack_speed;
        assert!((g.haste_factor(0) - 1. / (1. + items + attack)).abs() < 0.001);
        assert!(g.haste_factor(0) < period);
        assert!((hurt(&mut g) - taken * (1. + more)).abs() < 0.5);
        advance(&mut g, secs + 0.2);
        assert!(
            (g.haste_factor(0) - period).abs() < 0.001,
            "the frenzy outlasted {secs} s"
        );
        // Briarhide Cuirass: a hit that lands on the wearer hurts its attacker
        let (mut g, slot) = using(1, BRIARHIDE_CUIRASS);
        let p = g.units[0].pos;
        let foe = 5;
        g.units[foe].pos = p + vec2(120., 0.);
        let fid = g.units[foe].id;
        let swing = |g: &mut Game| {
            g.units[0].hp = g.units[0].max_hp;
            g.units[foe].hp = g.units[foe].max_hp;
            g.land(foe, fid, 0, 100.);
            (
                g.units[0].max_hp - g.units[0].hp,
                g.units[foe].max_hp - g.units[foe].hp,
            )
        };
        let (_, back) = swing(&mut g);
        assert_eq!(back, 0., "hurt the attacker before the ward");
        assert!(g.use_item(slot, p));
        let (dealt, back) = swing(&mut g);
        assert!(
            dealt > 0. && back > 0.5 * dealt * BRIAR.1,
            "{dealt} -> {back}"
        );
        advance(&mut g, BRIAR.0 + 0.2);
        let (_, back) = swing(&mut g);
        assert_eq!(back, 0., "the ward outlasted {} s", BRIAR.0);
    }

    #[test]
    fn arcflare_bursts_the_enemy_nearest_the_aim_and_splashes_round_it() {
        let (mut g, slot) = using(5, ARCFLARE_WAND);
        let p = g.units[0].pos;
        let (r, base, per, share, splash, part) = ARC_BURST;
        // nobody in reach: nothing happens and the Wand stays ready
        assert!(!g.use_item(slot, p + vec2(r + 300., 0.)));
        assert!(g.item_ready(0, slot));
        let at = p + vec2(500., 0.);
        let target = dummy(&mut g, 1, at);
        let near = dummy(&mut g, 1, at + vec2(splash - 60., 0.));
        let far = dummy(&mut g, 1, at + vec2(0., splash + 200.));
        let ally = dummy(&mut g, 0, at + vec2(0., 80.));
        assert!(g.use_item(slot, at));
        let d = base + per * g.units[0].level as f32 + share * g.ap(0);
        let lost = |g: &Game, j: usize| 10_000. - g.units[j].hp;
        assert!(
            (lost(&g, target) - d).abs() < 0.5,
            "{} of {d}",
            lost(&g, target)
        );
        assert!((lost(&g, near) - d * part).abs() < 0.5);
        assert_eq!(lost(&g, far), 0.);
        assert_eq!(lost(&g, ally), 0.);
    }

    #[test]
    fn bloodmoon_toggle_cues_and_flashes_distinguish_direction() {
        let (mut g, slot) = using(0, BLOODMOON_FANG);
        let p = g.units[0].pos;
        assert!(g.use_item(slot, p));
        assert!(g.inner.ex[0].blood);
        assert_eq!(g.effects.last().unwrap().kind, 15);
        advance(&mut g, 1.1);
        assert!(g.use_item(slot, p));
        assert!(!g.inner.ex[0].blood);
        assert_eq!(g.effects.last().unwrap().kind, 20);
        let states: Vec<bool> = g
            .cues_since(0)
            .filter_map(|c| match c.cue {
                Cue::BloodMoon { src: 0, enabled } => Some(enabled),
                _ => None,
            })
            .collect();
        assert_eq!(states, [true, false]);
    }

    #[test]
    fn bloodmoon_trades_health_for_damage_and_lifesteal_until_toggled_off() {
        let (mut g, slot) = using(1, BLOODMOON_FANG);
        let p = g.units[0].pos;
        let c = dummy(&mut g, 1, p + vec2(80., 0.));
        let id = g.units[0].id;
        // lifesteal per point of damage dealt, with and without the Blood Moon
        let steal = |g: &mut Game| {
            g.units[0].hp = 200.;
            g.units[c].hp = 10_000.;
            g.land(0, id, c, 100.);
            (g.units[0].hp - 200.) / (10_000. - g.units[c].hp)
        };
        let plain = steal(&mut g);
        assert!(
            (plain - ITEMS[BLOODMOON_FANG].stats.lifesteal).abs() < 0.01,
            "{plain}"
        );
        let dmg = g.attack_damage(0);
        assert!(g.use_item(slot, p));
        assert!(g.inner.ex[0].blood);
        assert_eq!(g.attack_damage(0), dmg + BLOOD_MOON.0);
        assert!((steal(&mut g) - plain - BLOOD_MOON.1).abs() < 0.01);
        // it drains health, never below 1
        g.units[0].hp = g.units[0].max_hp;
        let hp = g.units[0].hp;
        advance(&mut g, 2.);
        assert!(
            g.units[0].hp < hp - 20.,
            "no drain: {hp} -> {}",
            g.units[0].hp
        );
        g.units[0].hp = 5.;
        advance(&mut g, 2.);
        assert!(g.units[0].hp >= 1., "{}", g.units[0].hp);
        // toggled off: back to normal
        assert!(g.use_item(slot, p));
        assert!(!g.inner.ex[0].blood);
        assert_eq!(g.attack_damage(0), dmg);

        g.inner.ex[0].item_cd[slot] = 0.;
        assert!(g.use_item(slot, p));
        g.units[0].pos = fountain(0);
        assert!(g.sell(BLOODMOON_FANG));
        assert!(!g.inner.ex[0].blood, "the sold Fang kept its toggle");
        assert_eq!(g.attack_damage(0), g.units[0].damage);
        let hp = g.units[0].hp;
        g.tick_item_effects(0, 2.);
        assert_eq!(g.units[0].hp, hp, "the sold Fang kept draining health");
        assert!(
            steal(&mut g).abs() < 0.001,
            "the sold Fang kept its toggle lifesteal"
        );
    }

    #[test]
    fn flask_and_tea_restore_over_time_until_an_enemy_hero_or_tower_hits() {
        // a twin without the item shows what regeneration alone gives
        let (mut g, slot) = using(0, DAWNMILK_FLASK);
        g.units[0].items[DAWNMILK_FLASK] = 2;
        let mut twin = quiet(0);
        g.units[0].hp = 200.;
        twin.units[0].hp = 200.;
        let p = g.units[0].pos;
        assert!(g.use_item(slot, p));
        assert_eq!(g.units[0].items[DAWNMILK_FLASK], 1, "a charge used");
        advance(&mut g, 4.);
        advance(&mut twin, 4.);
        let (total, secs) = FLASK;
        let gained = g.units[0].hp - twin.units[0].hp;
        assert!((gained - total * 4. / secs).abs() < 2., "gained {gained}");
        // a creep's hit leaves it running; an enemy hero's ends it
        let c = dummy(&mut g, 1, p + vec2(60., 0.));
        g.damage(c, 0, 20., false);
        assert!(g.inner.ex[0].flask > 0., "a creep broke the flask");
        g.damage(5, 0, 20., false);
        assert_eq!(g.inner.ex[0].flask, 0.);
        // Duskberry Tea: mana the same way; a tower's shot ends it
        let (mut g, slot) = using(0, DUSKBERRY_TEA);
        let mut twin = quiet(0);
        g.units[0].mana = 0.;
        twin.units[0].mana = 0.;
        assert!(g.use_item(slot, p));
        assert_eq!(g.units[0].items[DUSKBERRY_TEA], 0, "the last charge went");
        advance(&mut g, 10.);
        advance(&mut twin, 10.);
        let (total, secs) = TEA;
        let gained = g.units[0].mana - twin.units[0].mana;
        assert!((gained - total * 10. / secs).abs() < 2., "gained {gained}");
        g.damage(tower_index(1, 0, 0), 0, 20., false);
        assert_eq!(g.inner.ex[0].tea, 0.);
    }

    #[test]
    fn private_item_effects_follow_unit_visibility_on_lit_ground() {
        let mut g = quiet(0);
        let p = g.units[0].pos;
        g.units[5].pos = p + vec2(100., 0.);
        g.units[5].items[DAWNMILK_FLASK] = 2;
        g.units[5].items[BLOODMOON_FANG] = 1;
        g.inner.ex[5].stun = 0.;
        g.inner.ex[5].invis = 30.;
        g.update_sight();
        assert!(g.sees(0, g.units[5].pos));
        assert!(g.hidden(5, 0));

        g.effects.clear();
        assert!(g.use_item_by(5, active_slot(DAWNMILK_FLASK).unwrap(), g.units[5].pos));
        let flask = g.effects.last().unwrap();
        assert!(!flask.seen[0], "the hidden enemy's Flask was visible");
        assert!(flask.seen[1], "the caster's ally could not see its Flask");

        g.inner.ex[5].dusted = 10.;
        assert!(!g.hidden(5, 0));
        assert!(g.use_item_by(5, active_slot(BLOODMOON_FANG).unwrap(), g.units[5].pos));
        let fang = g.effects.last().unwrap();
        assert!(fang.seen[0], "the dusted enemy's Fang stayed hidden");
        assert!(fang.seen[1]);
    }

    #[test]
    fn sunflare_powder_shows_and_slows_invisible_enemies_near() {
        let (mut g, slot) = using(0, SUNFLARE_POWDER);
        let p = g.units[0].pos;
        let (r, t, pct) = POWDER;
        let (near, far) = (5, 6);
        g.units[near].pos = p + vec2(500., 0.);
        g.units[far].pos = p + vec2(0., r + 200.);
        for j in [near, far] {
            g.inner.ex[j].invis = 30.;
        }
        g.update_sight();
        assert!(g.hidden(near, 0));
        assert!(g.use_item(slot, p));
        g.update_sight();
        assert!(!g.hidden(near, 0), "the dust showed nothing");
        let e = &g.inner.ex[near];
        assert!((e.dusted - t).abs() < 0.01 && (e.slow_pct - pct).abs() < 0.01);
        assert_eq!(g.inner.ex[far].dusted, 0.);
        assert_eq!(g.inner.ex[far].slow, 0.);
        // the dust wears off; the invisibility doesn't (the player, stunned,
        // doesn't shoot the shown hero down meanwhile)
        g.inner.ex[0].stun = t + 1.;
        advance(&mut g, t + 0.5);
        g.update_sight();
        assert!(g.hidden(near, 0));
    }

    #[test]
    fn crits_and_bashes_land_at_their_rates_and_bashes_wait_their_lockout() {
        let rate = |n: usize, of: usize| n as f32 / of as f32;
        // Dawnsplitter: one attack in five lands for double
        let mut g = holding(0, DAWNSPLITTER);
        let p = g.units[0].pos;
        let c = dummy(&mut g, 1, p + vec2(300., 0.));
        let (chance, mult) = ITEMS[DAWNSPLITTER].passive.crit;
        let mut crits = 0;
        for _ in 0..2000 {
            let (d, stun) = g.attack_passives(0, c, 100.);
            assert_eq!(stun, 0.);
            if d > 100. {
                assert_eq!(d, 100. * mult);
                crits += 1;
            }
        }
        assert!(
            (rate(crits, 2000) - chance).abs() < 0.04,
            "crit {crits} of 2000"
        );
        assert!(cues(&g)
            .iter()
            .any(|c| matches!(c, Cue::Crit { src: 0, .. })));
        // Stonefall Maul: melee attacks bash one in five (ranged one in ten)
        for (hero, melee) in [(1, true), (0, false)] {
            let mut g = holding(hero, STONEFALL_MAUL);
            assert_eq!(attack_profile(g.units[0].kind).2 <= 0., melee);
            let p = g.units[0].pos;
            let c = dummy(&mut g, 1, p + vec2(100., 0.));
            let (m, r, secs, bonus) = ITEMS[STONEFALL_MAUL].passive.bash;
            let mut bashes = 0;
            for _ in 0..2000 {
                g.inner.ex[0].bash_cd = 0.;
                let (d, stun) = g.attack_passives(0, c, 100.);
                if stun > 0. {
                    assert_eq!((d, stun), (100. + bonus, secs));
                    bashes += 1;
                }
            }
            let want = if melee { m } else { r };
            assert!(
                (rate(bashes, 2000) - want).abs() < 0.04,
                "hero {hero}: {bashes} bashes"
            );
            // after a bash, none until the lockout runs out
            g.inner.ex[0].bash_cd = 0.;
            while g.attack_passives(0, c, 100.).1 == 0. {}
            assert_eq!(g.inner.ex[0].bash_cd, BASH_LOCKOUT);
            assert!((0..200).all(|_| g.attack_passives(0, c, 100.).1 == 0.));
            // never a structure
            g.inner.ex[0].bash_cd = 0.;
            let tower = tower_index(1, 0, 0);
            assert!((0..200).all(|_| g.attack_passives(0, tower, 100.).1 == 0.));
        }
        // a landed bash stuns
        let mut g = holding(1, STONEFALL_MAUL);
        let p = g.units[0].pos;
        let c = dummy(&mut g, 1, p + vec2(80., 0.));
        let id = g.units[0].id;
        while g.inner.ex[c].stun <= 0. {
            g.inner.ex[0].bash_cd = 0.;
            g.units[c].hp = 10_000.;
            g.land(0, id, c, 100.);
        }
        assert!(cues(&g).contains(&Cue::Bash { src: 0, tgt: c }));
    }

    #[test]
    fn cleave_splashes_melee_attacks_onto_enemies_round_the_target() {
        let (frac, r) = ITEMS[BRIGHTIRON_CLEAVER].passive.cleave;
        for (hero, melee) in [(1, true), (0, false)] {
            let mut g = holding(hero, BRIGHTIRON_CLEAVER);
            let p = g.units[0].pos;
            let tgt = dummy(&mut g, 1, p + vec2(100., 0.));
            let tp = g.units[tgt].pos;
            let near = [
                dummy(&mut g, 1, tp + vec2(r - 60., 0.)),
                dummy(&mut g, 1, tp + vec2(0., 60. - r)),
            ];
            let far = dummy(&mut g, 1, tp + vec2(r + 120., 0.));
            let ally = dummy(&mut g, 0, tp + vec2(0., 80.));
            let hp: Vec<f32> = g.units.iter().map(|u| u.hp).collect();
            let id = g.units[0].id;
            g.land(0, id, tgt, 100.);
            let lost = |j: usize| hp[j] - g.units[j].hp;
            let main = lost(tgt);
            assert!(main > 0.);
            for j in near {
                let want = if melee { main * frac } else { 0. };
                assert!(
                    (lost(j) - want).abs() < 0.01,
                    "hero {hero}: unit {j} lost {}",
                    lost(j)
                );
            }
            assert_eq!((lost(far), lost(ally)), (0., 0.), "hero {hero}");
        }
    }

    #[test]
    fn evasion_dodges_its_share_and_a_true_strike_never_misses() {
        let mut g = quiet(0);
        let foe = 5;
        // on the attacker's ground (an uphill blow would miss on top of the dodge)
        g.units[foe].pos = ARENA + vec2(120., 0.);
        assert_eq!(g.tier(0), g.tier(foe));
        g.units[foe].items[WRAITHSILK_CLOAK] = 1;
        g.recompute(foe);
        let ev = g.evasion(foe);
        assert!((ev - ITEMS[WRAITHSILK_CLOAK].stats.evasion).abs() < 1e-6);
        let misses = (0..4000).filter(|_| g.attack_misses(0, foe)).count();
        assert!(
            (misses as f32 / 4000. - ev).abs() < 0.03,
            "missed {misses} of 4000"
        );
        // a miss lands nothing and the clients see it
        let (hp, id) = (g.units[foe].hp, g.units[0].id);
        g.miss(0, id, foe, MissCause::Evaded);
        assert_eq!(g.units[foe].hp, hp);
        assert!(cues(&g).contains(&Cue::Miss {
            src: 0,
            tgt: foe,
            cause: MissCause::Evaded,
        }));
        // the Horizon Glaive's true strike
        g.units[0].items[HORIZON_GLAIVE] = 1;
        g.recompute(0);
        assert!((0..1000).all(|_| !g.attack_misses(0, foe)));
    }

    #[test]
    fn projectiles_keep_the_miss_cause_fixed_at_release() {
        let (foot, top) = ledge_spots();
        let mut g = quiet(0);
        g.units[0].pos = foot;
        let target = creep(&mut g, 1, Kind::Melee, top);
        g.inner.ex[target].stun = 1e6;
        for _ in 0..100 {
            g.release(0, target);
            if g.inner
                .projectiles
                .last()
                .is_some_and(|p| p.miss == Some(MissCause::Uphill))
            {
                break;
            }
            g.inner.projectiles.clear();
        }
        assert_eq!(
            g.inner.projectiles.last().unwrap().miss,
            Some(MissCause::Uphill)
        );
        g.units[0].pos = top;
        g.units[target].items[WRAITHSILK_CLOAK] = 1;
        g.fly(10.);
        assert!(g.cues_since(0).any(|c| matches!(
            c.cue,
            Cue::Miss {
                cause: MissCause::Uphill,
                ..
            }
        )));

        let mut g = quiet(0);
        let target = 5;
        g.units[target].pos = g.units[0].pos + vec2(300., 0.);
        g.units[target].items[WRAITHSILK_CLOAK] = 1;
        for _ in 0..100 {
            g.release(0, target);
            if g.inner
                .projectiles
                .last()
                .is_some_and(|p| p.miss == Some(MissCause::Evaded))
            {
                break;
            }
            g.inner.projectiles.clear();
        }
        assert_eq!(
            g.inner.projectiles.last().unwrap().miss,
            Some(MissCause::Evaded)
        );
        g.units[target].items[WRAITHSILK_CLOAK] = 0;
        g.fly(10.);
        assert!(g.cues_since(0).any(|c| matches!(
            c.cue,
            Cue::Miss {
                cause: MissCause::Evaded,
                ..
            }
        )));
    }

    // ------------------------------------------------------------ walking and clicks

    /// Cliffs with open ground running straight up to their foot, away from every ramp
    /// and from the enemy base's towers: (a point 180 or 250 below the cliff, the point
    /// on its face, the direction up it).
    fn cliffs_from_below() -> Vec<(Vec2, Vec2, Vec2)> {
        use crate::layout::tiers::{cliff_exact, high_sd, ramps};
        let grid = nav::grid();
        let mut out = vec![];
        for j in 0..nav::N {
            for i in 0..nav::N {
                let p = (vec2(i as f32, j as f32) + Vec2::splat(0.5)) * nav::CELL;
                if !cliff_exact(p)
                    || high_sd(p).abs() > 16.
                    || ramps().iter().any(|r| r.c.distance(p) < 250.)
                {
                    continue;
                }
                let e = vec2(4., 0.);
                let up = -vec2(
                    high_sd(p + e) - high_sd(p - e),
                    high_sd(p + e.perp()) - high_sd(p - e.perp()),
                )
                .normalize_or_zero();
                for d in [180., 250.] {
                    let from = p - up * d;
                    if grid.walkable(from)
                        && crate::layout::tier_at(from) == crate::layout::MID
                        && grid.line_clear(from, p - up * 50.)
                        && BASES[1].distance(p) > 1500.
                    {
                        out.push((from, p, up));
                    }
                }
            }
        }
        out
    }

    /// Step until hero 0 starts an attack (true) or `seconds` pass, checking each tick
    /// that it never steps away from unit `t` (nor, with `keep_tier`, off its tier).
    fn closes_in(g: &mut Game, t: usize, seconds: f32, keep_tier: bool) -> bool {
        let tier = g.tier(0);
        let mut d = g.units[0].pos.distance(g.units[t].pos);
        for _ in 0..(seconds * 30.) as usize {
            let from = g.units[0].pos;
            g.step(1. / 30.);
            let now = g.units[0].pos.distance(g.units[t].pos);
            assert!(
                now <= d + 0.5,
                "stepped away from {:?}: {from:?} to {:?}",
                g.units[t].pos,
                g.units[0].pos
            );
            assert!(
                !keep_tier || g.tier(0) == tier,
                "climbed to {:?}",
                g.units[0].pos
            );
            d = now;
            if cues(g).contains(&Cue::AttackStart { src: 0 }) {
                return true;
            }
        }
        false
    }

    /// An attack order walks straight at its target and swings once in reach, for
    /// melee and ranged heroes, from every side: never a step back first.
    #[test]
    fn attack_orders_close_in_without_backing_off() {
        for (hero, gap) in [(1, 450.), (0, 850.)] {
            for k in 0..8 {
                let mut g = quiet(hero);
                let e = 5;
                let dir = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4);
                g.units[e].pos = nav::grid().nearest_open(ARENA + dir * gap);
                // an ally beyond it keeps it in sight
                g.units[1].pos = nav::grid().nearest_open(g.units[e].pos + dir * 80.);
                g.update_sight();
                assert!(!g.hidden(e, 0));
                g.order(g.units[e].pos, false);
                assert!(matches!(g.inner.ex[0].order, Order::Attack(t, _) if t == e));
                assert!(
                    closes_in(&mut g, e, 4., false),
                    "hero {hero} never swung at {dir:?}"
                );
            }
        }
    }

    /// A melee hero told to attack an enemy standing just up a cliff walks straight to
    /// the cliff's foot and swings from below (uphill), rather than round by a ramp.
    #[test]
    fn attacks_up_a_cliff_swing_from_its_foot() {
        let spots = cliffs_from_below();
        let mut tried = 0;
        for &(from, p, up) in spots.iter().take(40) {
            let top = (0..20).map(|k| p + up * (40. + 4. * k as f32)).find(|&q| {
                nav::grid().walkable(q) && crate::layout::tier_at(q) == crate::layout::HIGH
            });
            let Some(top) = top else { continue };
            tried += 1;
            let mut g = quiet(1);
            g.units[0].pos = from;
            let e = 5;
            g.units[e].pos = top;
            // an ally beside it lights the high ground
            g.units[1].pos = top + up * 40.;
            g.update_sight();
            assert!(!g.hidden(e, 0), "{top:?} unseen");
            g.order(top, false);
            assert!(matches!(g.inner.ex[0].order, Order::Attack(t, _) if t == e));
            assert!(
                closes_in(&mut g, e, 4., true),
                "never swung at {top:?} from {from:?}"
            );
        }
        assert!(tried >= 4, "only {tried} of {} cliffs tried", spots.len());
    }

    /// A right click on a cliff face walks to its foot on the hero's side, straight
    /// there, and stops: never up and round by a ramp to its top.
    #[test]
    fn a_click_on_a_cliff_walks_to_its_foot() {
        let spots = cliffs_from_below();
        assert!(spots.len() >= 6, "{} cliffs to try", spots.len());
        for &(from, p, up) in spots.iter().take(40) {
            // up the face, nearer its top than its foot
            let p = p + up * 12.;
            assert!(!nav::grid().walkable(p));
            let mut g = quiet(1);
            g.units[0].pos = from;
            g.order(p, false);
            let Order::Move(goal) = g.inner.ex[0].order else {
                panic!("{:?}", g.inner.ex[0].order)
            };
            assert_eq!(
                crate::layout::tier_at(goal),
                crate::layout::MID,
                "sent up to {goal:?}"
            );
            assert!(
                goal.distance(p) < 80.,
                "stops {:.0} short",
                goal.distance(p)
            );
            let mut d = from.distance(p);
            for _ in 0..120 {
                g.step(1. / 30.);
                let now = g.units[0].pos.distance(p);
                assert!(now <= d + 0.5, "stepped back at {:?}", g.units[0].pos);
                assert_eq!(g.tier(0), crate::layout::MID);
                d = now;
            }
            assert!(
                g.units[0].pos.distance(goal) < 12.,
                "stopped at {:?}",
                g.units[0].pos
            );
        }
    }

    /// The hero walks from the river beside the mid bridge (and from the Gloamwell's
    /// pool) to the top lane by about the straight line: over the jungle ledge and its
    /// ramps, or along the open river.
    #[test]
    fn the_hero_walks_from_the_mid_river_to_the_top_lane_straight() {
        for (from, to) in [
            (vec2(2234., 2260.), vec2(450., 1990.)),
            (vec2(2234., 2260.), vec2(510., 600.)),
            (vec2(1760., 1760.), vec2(450., 1990.)),
            (vec2(1300., 1250.), vec2(450., 1700.)),
        ] {
            let mut g = quiet(1);
            g.units[0].pos = nav::grid().nearest_open(from);
            let start = g.units[0].pos;
            g.order(to, false);
            let mut walked = 0.;
            for _ in 0..(20. * 30.) as usize {
                let at = g.units[0].pos;
                g.step(1. / 30.);
                walked += at.distance(g.units[0].pos);
                if g.units[0].pos.distance(to) < 8. {
                    break;
                }
            }
            assert!(
                g.units[0].pos.distance(to) < 8.,
                "{from:?} to {to:?}: stuck at {:?}",
                g.units[0].pos
            );
            let ratio = walked / start.distance(to);
            assert!(
                ratio < 1.3,
                "{from:?} to {to:?}: walked {ratio:.2}x the straight line"
            );
        }
    }

    #[test]
    fn packed_allied_waves_cross_bridge_ramp_and_plinths() {
        let mid = vec2(1., -1.).normalize();
        let tower = tower_pos(1, 1, 0);
        let ramp = crate::layout::tiers::ramps()[12];
        let ramp_foot = ramp.c + ramp.dir * (ramp.half_len + 50.);
        let ramp_top = ramp.c - ramp.dir * (ramp.half_len + 50.);
        for (name, start, goal, destroy_plinth) in [
            ("bridge", vec2(2200., 2600.), vec2(2600., 2200.), false),
            ("Dusk ramp", ramp_foot, ramp_top, false),
            (
                "living plinth",
                tower - mid * 280.,
                tower + mid * 280.,
                false,
            ),
            (
                "destroyed plinth",
                tower - mid * 280.,
                tower + mid * 280.,
                true,
            ),
        ] {
            let mut g = quiet(0);
            if destroy_plinth {
                let s = tower_index(1, 1, 0);
                g.units[s].hp = 0.;
            }
            let forward = (goal - start).normalize();
            let side = forward.perp();
            let mut wave = vec![];
            for n in 0..8 {
                let p = start - forward * (n / 3) as f32 * 38. + side * (n % 3) as f32 * 34.;
                let p = nav::grid().nearest_open(p);
                wave.push(creep(&mut g, 0, Kind::Melee, p));
            }
            let distance = start.distance(goal);
            let dt = 1. / 30.;
            let mut intended = 0.;
            let mut resolved = 0.;
            for _ in 0..30 * 15 {
                let before: Vec<Vec2> = wave.iter().map(|&i| g.units[i].pos).collect();
                for &i in &wave {
                    let old = g.units[i].pos;
                    g.move_to(i, goal, dt);
                    intended += old.distance(g.units[i].pos);
                }
                g.separate();
                g.unstick();
                for (&i, old) in wave.iter().zip(before) {
                    assert!(nav::grid().walkable(g.units[i].pos));
                    resolved += old.distance(g.units[i].pos);
                }
                g.time += dt;
            }
            let progress: Vec<f32> = wave
                .iter()
                .map(|&i| (g.units[i].pos - start).dot(forward) / distance)
                .collect();
            assert!(
                progress.iter().all(|&p| p > 0.75),
                "{name}: wave did not cross: {progress:?}"
            );
            assert!(intended > 0. && resolved > 0.);
        }
    }

    // ------------------------------------------------------- shops, stash and courier

    #[test]
    fn shop_sites_are_open_and_clear() {
        let grid = nav::grid();
        let lay = crate::layout::lay();
        let of = |kind: Site| -> Vec<Vec2> {
            SHOP_SITES
                .iter()
                .filter(|s| s.0 == kind)
                .map(|s| s.1)
                .collect()
        };
        let (side, hidden) = (of(Site::Side), of(Site::Hidden));
        assert_eq!((side.len(), hidden.len()), (2, 2));
        for &(site, p) in &SHOP_SITES {
            // open ground at the stall and over most of its reach
            assert!(grid.walkable(p), "{site:?} at {p:?} on closed ground");
            let (mut open, mut all) = (0, 0);
            for j in -24..=24 {
                for i in -24..=24 {
                    let q = p + vec2(i as f32, j as f32) * 15.;
                    if q.distance(p) <= SITE_RADIUS {
                        all += 1;
                        open += grid.walkable(q) as usize;
                    }
                }
            }
            assert!(open * 2 > all, "{site:?} at {p:?}: {open} of {all} open");
            // the stall's clearing: no tree, rock or shrub
            assert!(
                lay.props.iter().all(|&(q, ..)| q.distance(p) >= 180.),
                "{site:?} at {p:?}: a prop in its clearing"
            );
            assert!(crate::layout::forest_fill()
                .iter()
                .filter(|f| f.inside)
                .all(|f| f.pos.distance(p) >= 180.));
            // clear of the towers, bases, the Gloamwell's spots, and far enough
            // from the lab arena that no test fighting there stands in a shop
            for k in 0..20 {
                let t = tower_pos(k / 10, k / 3 % 3, k % 3);
                assert!(t.distance(p) > 450., "{site:?} at {p:?} by a tower");
            }
            assert!(BASES.iter().all(|b| b.distance(p) > 1200.));
            assert!(SHRINE_SPOTS.iter().all(|s| s.distance(p) > 250.));
            assert!(ARENA.distance(p) > SITE_RADIUS + 150.);
        }
        // each side shop: on the river line, so both teams walk as far; its reach
        // covers its side lane's bend; off the bridge deck
        for &p in &side {
            assert!((p.distance(fountain(0)) - p.distance(fountain(1))).abs() < 1.);
            let bend = [LANES[0][2], LANES[2][2]]
                .into_iter()
                .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
                .unwrap();
            let d = p.distance(bend);
            assert!(
                d > 150. && d < SITE_RADIUS - 100.,
                "side shop {p:?} {d:.0} from its bend"
            );
        }
        assert!(side[0].distance(side[1]) > 4000., "both by one lane");
        // the hidden shops: a mirrored pair deep in the jungle on flat ground
        assert_eq!(hidden[0], vec2(hidden[1].y, hidden[1].x));
        for &p in &hidden {
            assert!(crate::layout::lane_dist(p) > 800.);
            assert!(crate::layout::river_dist(p) > 200.);
            // off the camp clearings and their footpaths
            assert!(
                crate::layout::camp_dist(p) > 40.,
                "hidden shop {p:?} on a camp's ground"
            );
            // the stall (about 130 by 90) and the ground round it
            let flat = (0..32).all(|k| {
                let a = k as f32 * std::f32::consts::TAU / 32.;
                (1..=4).all(|r| {
                    let q = p + vec2(a.cos(), a.sin()) * 40. * r as f32;
                    crate::layout::elevation_at(q) == 0.
                })
            });
            assert!(
                flat && crate::layout::elevation_at(p) == 0.,
                "hidden shop {p:?} not on flat ground"
            );
            for &(c, radii, _) in &lay.plateaus {
                assert!(
                    ((p - c) / radii).length() > 1.4,
                    "hidden shop {p:?} by the plateau at {c:?}"
                );
            }
        }
    }

    #[test]
    fn side_and_hidden_shops_sell_their_wares_in_person() {
        let mut g = quiet(0);
        g.units[0].gold = 10_000;
        let site = |kind: Site| SHOP_SITES.iter().find(|s| s.0 == kind).unwrap().1;
        // The original rare-part flag remains, but base stock makes it buyable
        // from anywhere into the stash.
        assert_eq!(ITEMS[PENUMBRA_SILK].sold, AT_HIDDEN);
        assert!(g.can_buy(0, PENUMBRA_SILK));
        assert!(g.price_now(0, WRAITHSILK_CLOAK).is_some());
        g.units[0].pos = site(Site::Side);
        assert_eq!(g.shops_in_reach(0), AT_SIDE);
        assert!(g.can_buy(0, PENUMBRA_SILK));
        // a side-shop ware lands in the inventory; a base-only item waits in the stash
        assert!(ITEMS[SWIFT_BOOTS].sold & AT_SIDE != 0 && g.buy(SWIFT_BOOTS));
        assert_eq!(g.units[0].items[SWIFT_BOOTS], 1);
        assert_eq!(ITEMS[THIRST_FANG].sold, AT_BASE);
        assert!(g.buy(THIRST_FANG));
        assert_eq!(g.purse(0).stash[THIRST_FANG], 1);
        // anything sells back at a side shop, for half
        let gold = g.units[0].gold;
        assert!(g.sell(SWIFT_BOOTS));
        assert_eq!(g.units[0].gold, gold + Game::sell_value(SWIFT_BOOTS));
        // the hidden shop: its rare part into the inventory; for a completed item
        // the rest waits in the stash with the recipe paid, and it forms where
        // the parts meet
        g.units[0].pos = site(Site::Hidden);
        assert_eq!(g.shops_in_reach(0), AT_HIDDEN);
        assert!(g.buy(WRAITHSILK_CLOAK));
        assert_eq!(g.units[0].items[PENUMBRA_SILK], 1);
        assert_eq!(g.purse(0).stash[GALEFEATHER_SASH], 1);
        assert_eq!(g.purse(0).recipes[WRAITHSILK_CLOAK], 1);
        assert!(g.courier_deliver());
        for _ in 0..60 * 30 {
            g.step(1. / 30.);
            if g.units[0].items[WRAITHSILK_CLOAK] == 1 {
                break;
            }
        }
        assert_eq!(g.units[0].items[WRAITHSILK_CLOAK], 1, "never formed");
        assert_eq!(g.purse(0).recipes[WRAITHSILK_CLOAK], 0);
        assert_eq!(
            g.units[0].items[PENUMBRA_SILK] + g.units[0].items[GALEFEATHER_SASH],
            0
        );
    }

    #[test]
    fn buying_the_last_part_of_the_goal_completes_it_even_in_the_stash() {
        let mut g = quiet(0);
        g.units[0].gold = 10_000;
        g.set_auto_buy(false);
        assert!(!g.set_goal(Some(EMBER_BLADE)), "a basic item is no goal");
        assert!(g.set_goal(Some(BLOODMOON_FANG)));
        // quick-buy walks the tree part by part, into the stash away from a shop
        let mut bought = vec![];
        while g.purse(0).goal.is_some() {
            let next = g.quick_buy_next(0).unwrap();
            assert!(g.quick_buy(), "quick-buy of {} refused", SHOP[next].0);
            bought.push(next);
            assert!(bought.len() < 6, "{bought:?}");
        }
        assert_eq!(bought, [THIRST_FANG, EMBER_BLADE, CAIRN_BELT]);
        // the last part paid both recipes: the Saber formed, then the Fang
        assert_eq!(g.purse(0).stash[BLOODMOON_FANG], 1);
        assert_eq!(slots_used(&g.purse(0).stash), 1);
        assert_eq!(g.purse(0).recipes, [0; ITEM_KINDS]);
        assert_eq!(g.quick_buy_next(0), None);
        assert!(!g.quick_buy(), "a second Fang started");
        assert_eq!(g.ledger(0).spent, SHOP[BLOODMOON_FANG].2);
        assert_eq!(g.units[0].gold, 10_000 - SHOP[BLOODMOON_FANG].2);
        // a recipe paid by hand sells back for half
        assert!(g.buy_recipe(GLOAMFANG_SABER));
        let gold = g.units[0].gold;
        assert!(g.sell_recipe(GLOAMFANG_SABER));
        assert_eq!(g.units[0].gold, gold + ITEMS[GLOAMFANG_SABER].cost / 2);
    }

    #[test]
    fn auto_buy_walks_a_multi_component_goal_as_gold_arrives() {
        let mut g = quiet(0);
        assert!(g.purse(0).auto_buy, "auto-buy defaults on");
        g.units[0].gold = ITEMS[SUNFORGED_CORE].cost - 1;
        assert!(g.set_goal(Some(DAWNSPLITTER)));
        assert_eq!(
            g.purse(0).stash[SUNFORGED_CORE],
            0,
            "bought before it was affordable"
        );

        for (part, cost, next) in [
            (SUNFORGED_CORE, 1, EMBER_BLADE),
            (EMBER_BLADE, ITEMS[EMBER_BLADE].cost, GALEFEATHER_SASH),
            (GALEFEATHER_SASH, ITEMS[GALEFEATHER_SASH].cost, DAWNSPLITTER),
        ] {
            g.earn(0, cost);
            g.step(1. / 30.);
            assert_eq!(
                g.purse(0).stash[part],
                1,
                "{} was not auto-bought",
                SHOP[part].0
            );
            assert_eq!(g.quick_buy_next(0), Some(next));
        }
        assert_eq!(
            g.purse(0).recipes[DAWNSPLITTER],
            0,
            "recipe paid before its gold arrived"
        );
        g.earn(0, ITEMS[DAWNSPLITTER].cost);
        g.step(1. / 30.);
        assert_eq!(g.purse(0).stash[DAWNSPLITTER], 1);
        assert_eq!(g.purse(0).goal, None);
        assert_eq!(
            g.take_auto_purchases(),
            [SUNFORGED_CORE, EMBER_BLADE, GALEFEATHER_SASH, DAWNSPLITTER]
        );
        assert_eq!(g.ledger(0).spent, SHOP[DAWNSPLITTER].2);

        g.units[0].gold = 10_000;
        g.set_auto_buy(false);
        assert!(g.set_goal(Some(GALEBORNE_GREAVES)));
        g.step(1. / 30.);
        assert_eq!(g.purse(0).stash[GALEBORNE_GREAVES], 0);
        assert_eq!(g.purse(0).goal, Some(GALEBORNE_GREAVES));
    }

    #[test]
    fn quick_buy_combines_the_last_part_and_recipe_in_its_plan() {
        let mut g = quiet(0);
        g.units[0].pos = fountain(0);
        g.units[0].items[SWIFT_BOOTS] = 1;
        g.units[0].gold = 1050;
        g.set_auto_buy(false);
        assert!(g.set_goal(Some(GALEBORNE_GREAVES)));
        assert_eq!(g.quick_buy_next(0), Some(BASTION_PLATE));
        let plan = g.quick_buy_completion(0).unwrap();
        assert_eq!(plan.gold, 1050);
        assert!(plan.formed.contains(&GALEBORNE_GREAVES));
        assert_eq!(g.quick_buy_price(0), Some(1050));
        assert!(g.quick_buy());
        assert_eq!(g.units[0].gold, 0);
        assert_eq!(g.units[0].items[GALEBORNE_GREAVES], 1);
        assert_eq!(g.purse(0).goal, None);
    }

    #[test]
    fn every_item_is_buyable_at_the_base_shop() {
        for k in 0..ITEM_KINDS {
            let mut g = quiet(0);
            g.units[0].pos = fountain(0);
            g.units[0].gold = 100_000;
            assert_ne!(shop_stock(k) & AT_BASE, 0, "{} lacks base stock", SHOP[k].0);
            assert!(g.can_buy(0, k), "{} cannot be bought at base", SHOP[k].0);
            assert!(g.buy(k), "{} purchase failed at base", SHOP[k].0);
            assert!(g.owned(0, k) > 0, "{} did not reach the buyer", SHOP[k].0);
        }
    }

    #[test]
    fn quick_buy_counts_courier_cargo_without_buying_it_twice() {
        let mut g = quiet(0);
        g.units[0].gold = 10_000;
        g.set_auto_buy(false);
        assert!(g.set_goal(Some(GALEBORNE_GREAVES)));
        assert!(g.buy(SWIFT_BOOTS));
        assert!(g.courier_deliver());
        advance(&mut g, 4.);
        assert_eq!(g.courier(0).carry[SWIFT_BOOTS], 1);
        assert!(g.buy(BASTION_PLATE));
        assert_eq!(g.quick_buy_next(0), Some(GALEBORNE_GREAVES));
        assert_eq!(
            g.price_now(0, GALEBORNE_GREAVES),
            Some(ITEMS[GALEBORNE_GREAVES].cost)
        );

        let gold = g.units[0].gold;
        assert!(g.quick_buy());
        assert_eq!(gold - g.units[0].gold, ITEMS[GALEBORNE_GREAVES].cost);
        assert_eq!(g.courier(0).carry[SWIFT_BOOTS], 1);
        assert_eq!(g.purse(0).stash[SWIFT_BOOTS], 0);
        assert_eq!(g.owned(0, SWIFT_BOOTS), 1);
        assert_eq!(g.purse(0).recipes[GALEBORNE_GREAVES], 1);
    }

    #[test]
    fn courier_handover_clears_completed_goals_before_auto_buy_repeats() {
        for (goal, worn) in [
            (GALEBORNE_GREAVES, SWIFT_BOOTS),
            (RAMPART_GREAVES, GALEBORNE_GREAVES),
            (BRIGHTIRON_CLEAVER, EMBER_BLADE),
        ] {
            let mut g = quiet(0);
            g.units[0].items[worn] = 1;
            g.units[0].gold = 20_000;
            assert!(g.set_goal(Some(goal)), "goal {}", SHOP[goal].0);
            assert_eq!(g.quick_buy_state(0), QuickBuy::Waiting(goal));
            let spent = g.ledger(0).spent;
            let events = g.take_auto_purchases();
            assert!(!events.is_empty() && events.len() <= ITEM_KINDS);
            assert!(g.courier_deliver(), "dispatch {}", SHOP[goal].0);
            for _ in 0..90 * 30 {
                g.step(1. / 30.);
                if g.owned(0, goal) > 0 {
                    break;
                }
            }
            assert_eq!(g.owned(0, goal), 1, "delivery {}", SHOP[goal].0);
            assert_eq!(g.purse(0).goal, None, "live goal {}", SHOP[goal].0);
            for _ in 0..10 * 30 {
                g.step(1. / 30.);
            }
            assert_eq!(g.owned(0, goal), 1, "duplicate {}", SHOP[goal].0);
            assert_eq!(g.ledger(0).spent, spent);
            assert!(g.take_auto_purchases().len() <= 32);
        }
    }

    #[test]
    fn paid_goal_waits_with_parts_split_across_bag_stash_and_courier() {
        let mut g = quiet(0);
        g.units[0].items[SWIFT_BOOTS] = 1;
        g.units[0].gold = 10_000;
        g.set_auto_buy(false);
        assert!(g.set_goal(Some(GALEBORNE_GREAVES)));
        assert!(g.buy(BASTION_PLATE));
        assert!(g.quick_buy());
        assert!(g.courier_deliver());
        advance(&mut g, 4.);
        assert_eq!(g.quick_buy_state(0), QuickBuy::Waiting(GALEBORNE_GREAVES));
        let spent = g.ledger(0).spent;
        g.set_auto_buy(true);
        for _ in 0..300 {
            g.step(1. / 30.);
        }
        assert_eq!(g.ledger(0).spent, spent);
        assert!(g.take_auto_purchases().is_empty());
        assert_eq!(g.owned(0, GALEBORNE_GREAVES), 1);
        assert_eq!(g.purse(0).goal, None);
    }

    #[test]
    fn courier_combines_a_prepaid_recipe_into_a_full_inventory() {
        let mut g = quiet(0);
        g.units[0].items[SWIFT_BOOTS] = 1;
        g.units[0].items[EMBER_BLADE] = 5;
        g.inner.purse[0].recipes[GALEBORNE_GREAVES] = 1;
        g.inner.couriers[0].carry[BASTION_PLATE] = 1;
        assert_eq!(g.held(0), MAX_ITEMS);

        g.hand_over(0);

        assert_eq!(g.units[0].items[GALEBORNE_GREAVES], 1);
        assert_eq!(g.units[0].items[SWIFT_BOOTS], 0);
        assert_eq!(g.purse(0).recipes[GALEBORNE_GREAVES], 0);
        assert_eq!(g.courier(0).carry[BASTION_PLATE], 0);
        assert_eq!(g.held(0), MAX_ITEMS);

        g.units[0].items = [0; ITEM_KINDS];
        g.units[0].items[EMBER_BLADE] = MAX_ITEMS;
        g.inner.purse[0].backpack_pool[BASTION_PLATE] = 1;
        g.inner.purse[0].backpack_pool[FOCUS_PRISM] = 1;
        g.inner.purse[0].backpack_pool[THIRST_FANG] = 1;
        g.inner.purse[0].stash[BASTION_PLATE] = 1;
        assert!(
            !g.courier_deliver(),
            "an undeliverable order was queued again"
        );
        assert!(!g.courier(0).called);
    }

    #[test]
    fn courier_combines_three_component_and_nested_recipes_into_six_slots() {
        for reverse in [false, true] {
            let mut g = quiet(0);
            g.units[0].items[EMBER_BLADE] = 1;
            for k in [
                THIRST_FANG,
                ASTRAL_ORB,
                FOCUS_PRISM,
                PENUMBRA_SILK,
                MOONDEW_BEAD,
            ] {
                g.units[0].items[k] = 1;
            }
            let parts = if reverse {
                [QUICKTHORN_GLOVES, CAIRN_BELT]
            } else {
                [CAIRN_BELT, QUICKTHORN_GLOVES]
            };
            for k in parts {
                g.inner.couriers[0].carry[k] = 1;
            }
            g.inner.purse[0].recipes[BRIGHTIRON_CLEAVER] = 1;
            assert_eq!(g.held(0), MAX_ITEMS);
            g.hand_over(0);
            assert_eq!(g.units[0].items[BRIGHTIRON_CLEAVER], 1, "reverse={reverse}");
            assert_eq!(g.held(0), MAX_ITEMS, "reverse={reverse}");
            assert_eq!(g.courier(0).carry[CAIRN_BELT], 0);
            assert_eq!(g.courier(0).carry[QUICKTHORN_GLOVES], 0);
        }

        let mut g = quiet(0);
        g.units[0].items[EMBER_BLADE] = 1;
        for k in [
            ASTRAL_ORB,
            FOCUS_PRISM,
            PENUMBRA_SILK,
            MOONDEW_BEAD,
            SWIFT_BOOTS,
        ] {
            g.units[0].items[k] = 1;
        }
        for k in [THIRST_FANG, CAIRN_BELT] {
            g.inner.couriers[0].carry[k] = 1;
        }
        g.inner.purse[0].recipes[GLOAMFANG_SABER] = 1;
        g.inner.purse[0].recipes[BLOODMOON_FANG] = 1;
        g.hand_over(0);
        assert_eq!(g.units[0].items[BLOODMOON_FANG], 1);
        assert_eq!(g.units[0].items[GLOAMFANG_SABER], 0);
        assert_eq!(g.held(0), MAX_ITEMS);
    }

    #[test]
    fn returned_cargo_cannot_strand_a_paid_cleaver() {
        let mut g = quiet(2);
        for k in [
            EMBER_BLADE,
            THIRST_FANG,
            ASTRAL_ORB,
            PENUMBRA_SILK,
            SWIFT_BOOTS,
        ] {
            g.units[0].items[k] = 1;
        }
        g.units[0].gold = 20_000;
        g.set_auto_buy(false);
        for _ in 0..2 {
            assert!(g.buy(FOCUS_PRISM));
        }
        assert_eq!(g.courier_delivery(), Delivery::Queued);
        advance(&mut g, 4.);
        assert_eq!(g.courier(0).carry[FOCUS_PRISM], 2);

        for _ in 0..4 {
            assert!(g.buy(FOCUS_PRISM));
        }
        assert!(g.buy(CAIRN_BELT));
        assert!(g.buy(QUICKTHORN_GLOVES));
        assert!(g.buy_recipe(BRIGHTIRON_CLEAVER));
        assert_eq!(g.courier_delivery(), Delivery::AlreadyQueued);
        for _ in 0..90 * 30 {
            g.step(1. / 30.);
            if g.units[0].items[BRIGHTIRON_CLEAVER] > 0 {
                break;
            }
        }
        assert_eq!(g.units[0].items[BRIGHTIRON_CLEAVER], 1);
        assert_eq!(g.units[0].items[EMBER_BLADE], 0);
        assert_eq!(g.purse(0).recipes[BRIGHTIRON_CLEAVER], 0);
        assert_eq!(g.courier(0).carry[CAIRN_BELT], 0);
        assert_eq!(g.courier(0).carry[QUICKTHORN_GLOVES], 0);
    }

    #[test]
    fn second_courier_call_queues_a_return_and_fetch_for_new_stock() {
        let mut g = quiet(0);
        g.units[0].gold = 10_000;
        assert!(g.buy(SWIFT_BOOTS));
        assert_eq!(g.courier_delivery(), Delivery::Queued);
        advance(&mut g, 4.);
        assert_eq!(g.courier(0).carry[SWIFT_BOOTS], 1);
        assert!(g.buy(BASTION_PLATE));
        assert_eq!(g.courier_delivery(), Delivery::AlreadyQueued);
        assert!(g.courier(0).refetch);
        for _ in 0..90 * 30 {
            g.step(1. / 30.);
            if g.units[0].items[BASTION_PLATE] > 0 {
                break;
            }
        }
        assert_eq!(g.units[0].items[SWIFT_BOOTS], 1);
        assert_eq!(g.units[0].items[BASTION_PLATE], 1);
        assert!(g.courier(0).deliveries >= 2);
        assert!(!g.courier(0).refetch);
    }

    #[test]
    fn purchase_plans_report_real_destinations_formations_and_refusals() {
        let mut g = quiet(0);
        g.units[0].pos = fountain(0);
        g.units[0].gold = 20_000;
        for k in [
            SWIFT_BOOTS,
            BASTION_PLATE,
            FOCUS_PRISM,
            THIRST_FANG,
            ASTRAL_ORB,
            CAIRN_BELT,
        ] {
            g.units[0].items[k] = 1;
        }
        let plan = g.purchase_plan(0, EMBER_BLADE).unwrap();
        assert_eq!(plan.destination, Destination::Backpack);
        assert!(!plan.pending && plan.formed.is_empty());
        assert!(g.buy(EMBER_BLADE));
        assert_eq!(g.purse(0).backpack_pool[EMBER_BLADE], 1);
        g.inner.purse[0].backpack_pool[EMBER_BLADE] = 1;
        g.inner.purse[0].backpack_pool[BASTION_PLATE] = 1;
        g.inner.purse[0].backpack_pool[FOCUS_PRISM] = 1;
        g.inner.purse[0].stash[THIRST_FANG] = STASH_SLOTS;
        assert_eq!(
            g.purchase_plan(0, DAWNMILK_FLASK),
            Err(PurchaseRefusal::NoSpace)
        );

        let mut g = quiet(0);
        g.units[0].items[SWIFT_BOOTS] = 1;
        g.units[0].gold = 10_000;
        let plan = g.purchase_plan(0, GALEBORNE_GREAVES).unwrap();
        assert!(plan.pending);
        assert_eq!(plan.destination, Destination::Stash);
        assert!(g.buy(GALEBORNE_GREAVES));
        assert_eq!(
            g.purchase_plan(0, GALEBORNE_GREAVES),
            Err(PurchaseRefusal::Waiting)
        );

        let mut g = quiet(0);
        g.units[0].pos = fountain(0);
        g.units[0].gold = 10_000;
        g.units[0].items[SWIFT_BOOTS] = 1;
        g.units[0].items[BASTION_PLATE] = 1;
        let plan = g.purchase_plan(0, GALEBORNE_GREAVES).unwrap();
        assert_eq!(plan.formed, [GALEBORNE_GREAVES]);
        assert_eq!(plan.destination, Destination::Bag);
        assert!(!plan.pending);
    }

    /// Parts in the stash meet the parts a hero carries only at the base shop:
    /// a recipe paid in lane (with the item, by hand, or by the quick-buy goal)
    /// waits for the courier or the trip home.
    #[test]
    fn stash_parts_meet_carried_parts_only_at_the_base() {
        for how in ["buy", "recipe", "goal"] {
            let mut g = quiet(0);
            g.set_auto_buy(how == "goal");
            g.units[0].items[SWIFT_BOOTS] = 1;
            g.sync_slots(0);
            g.units[0].gold = 10_000;
            assert_eq!(g.shops_in_reach(0), 0);
            match how {
                "buy" => assert!(g.buy(GALEBORNE_GREAVES)),
                "recipe" => {
                    g.inner.purse[0].stash[BASTION_PLATE] = 1;
                    assert!(g.buy_recipe(GALEBORNE_GREAVES));
                }
                _ => assert!(g.set_goal(Some(GALEBORNE_GREAVES))),
            }
            assert_eq!(
                g.units[0].items[GALEBORNE_GREAVES], 0,
                "{how}: the Greaves formed in lane"
            );
            assert_eq!(g.units[0].items[SWIFT_BOOTS], 1, "{how}");
            assert_eq!(g.purse(0).stash[BASTION_PLATE], 1, "{how}");
            assert_eq!(g.purse(0).recipes[GALEBORNE_GREAVES], 1, "{how}");
            // home, they meet
            g.units[0].pos = fountain(0);
            steps(&mut g, 0.1);
            assert_eq!(
                g.units[0].items[GALEBORNE_GREAVES], 1,
                "{how}: never formed"
            );
            assert_eq!(g.purse(0).recipes[GALEBORNE_GREAVES], 0, "{how}");
        }
    }

    /// A consumable joining a full bag waits in the backpack: it never benches an
    /// item already in an active slot, bought at the fountain or handed over.
    #[test]
    fn a_consumable_does_not_bench_an_active_item() {
        let blink = active_slot(BLINK_DAGGER).unwrap();
        for courier in [false, true] {
            let mut g = quiet(0);
            g.set_auto_buy(false);
            for k in [
                EMBER_BLADE,
                BASTION_PLATE,
                FOCUS_PRISM,
                SWIFT_BOOTS,
                THIRST_FANG,
                BLINK_DAGGER,
            ] {
                g.units[0].items[k] = 1;
            }
            g.sync_slots(0);
            g.recompute(0);
            if courier {
                g.inner.couriers[0].carry[DAWNMILK_FLASK] = 1;
                g.hand_over(0);
            } else {
                g.units[0].pos = fountain(0);
                g.units[0].gold = 10_000;
                let plan = g.purchase_plan(0, DAWNMILK_FLASK).unwrap();
                assert_eq!(plan.destination, Destination::Backpack);
                assert!(g.buy(DAWNMILK_FLASK));
            }
            assert_eq!(
                g.units[0].items[BLINK_DAGGER], 1,
                "courier={courier}: the Flask benched the Blink Dagger"
            );
            assert_eq!(
                g.purse(0).backpack_pool[DAWNMILK_FLASK],
                1,
                "courier={courier}"
            );
            assert!(g.item_ready(0, blink), "courier={courier}");
        }
    }

    /// An item completed in a full bag takes the slot its part leaves, before a
    /// cheaper part from the backpack: bought at the fountain, or formed from a
    /// courier delivery in lane.
    #[test]
    fn a_completed_item_takes_a_free_slot_before_a_backpacked_part() {
        for courier in [false, true] {
            let mut g = quiet(0);
            g.set_auto_buy(false);
            for k in [
                EMBER_BLADE,
                BASTION_PLATE,
                SWIFT_BOOTS,
                THIRST_FANG,
                ASTRAL_ORB,
                PENUMBRA_SILK,
            ] {
                g.units[0].items[k] = 1;
            }
            g.inner.purse[0].backpack_pool[FOCUS_PRISM] = 1;
            g.sync_slots(0);
            g.recompute(0);
            g.units[0].gold = 10_000;
            if courier {
                g.inner.couriers[0].carry[CAIRN_BELT] = 1;
                g.inner.couriers[0].carry[QUICKTHORN_GLOVES] = 1;
                assert!(g.buy_recipe(BRIGHTIRON_CLEAVER));
                g.hand_over(0);
            } else {
                // the held Blade, a new Belt and Gloves, and the recipe
                g.units[0].pos = fountain(0);
                assert!(g.buy(BRIGHTIRON_CLEAVER));
            }
            assert_eq!(
                g.units[0].items[BRIGHTIRON_CLEAVER], 1,
                "courier={courier}: the new Cleaver went to the backpack"
            );
            assert_eq!(
                g.purse(0).backpack_pool[FOCUS_PRISM],
                1,
                "courier={courier}"
            );
            assert_eq!(
                g.effective_items(0)[BRIGHTIRON_CLEAVER],
                1,
                "courier={courier}"
            );
        }
    }

    /// Away from the base, an item a re-sort brings out of the backpack (a goal
    /// set, a purchase, a delivery) waits out the backpack delay like one moved
    /// by hand: no use and no stats until it ends.
    #[test]
    fn an_item_a_resort_unpacks_away_from_base_keeps_its_delay() {
        let blink = active_slot(BLINK_DAGGER).unwrap();
        for how in ["goal", "buy", "courier"] {
            let mut g = quiet(0);
            g.set_auto_buy(false);
            g.units[0].items[EMBER_BLADE] = 1;
            g.units[0].items[BLINK_DAGGER] = 1;
            g.sync_slots(0);
            g.recompute(0);
            g.units[0].gold = 1000;
            let armed = g.units[0].damage;
            // both into the backpack, in lane
            assert!(g.move_item_slot(0, 0, 1, 0));
            assert!(g.move_item_slot(0, 1, 1, 1));
            assert_eq!(g.held(0), 0);
            let bare = g.units[0].damage;
            assert!(bare < armed);
            match how {
                "goal" => assert!(g.set_goal(Some(GALEBORNE_GREAVES))),
                "buy" => assert!(g.buy(DAWNMILK_FLASK)),
                _ => {
                    g.inner.couriers[0].carry[DAWNMILK_FLASK] = 1;
                    g.hand_over(0);
                }
            }
            assert_eq!(
                g.units[0].items[EMBER_BLADE] + g.units[0].items[BLINK_DAGGER],
                2,
                "{how}"
            );
            assert!(!g.item_ready(0, blink), "{how}: the Blink came out ready");
            assert_eq!(g.units[0].damage, bare, "{how}: the Blade hit at once");
            steps(&mut g, BACKPACK_CD + 0.1);
            assert!(g.item_ready(0, blink), "{how}");
            assert_eq!(g.units[0].damage, armed, "{how}");
        }
    }

    /// Only the base waives the backpack delay: an item moved out of the
    /// backpack at a side or hidden shop waits as it would in lane.
    #[test]
    fn only_the_base_waives_the_backpack_delay() {
        let blink = active_slot(BLINK_DAGGER).unwrap();
        for site in [Site::Side, Site::Hidden] {
            let mut g = holding(0, BLINK_DAGGER);
            g.sync_slots(0);
            g.set_auto_buy(false);
            assert!(g.move_item_slot(0, 0, 1, 0));
            g.units[0].pos = SHOP_SITES.iter().find(|s| s.0 == site).unwrap().1;
            let reach = g.shops_in_reach(0);
            assert!(reach != 0 && reach & AT_BASE == 0, "{site:?}");
            assert!(g.move_item_slot(1, 0, 0, 0));
            assert_eq!(g.purse(0).backpack_cd[0], BACKPACK_CD, "{site:?}");
            assert!(!g.item_ready(0, blink), "{site:?}");
            // at the base it comes out ready
            assert!(g.move_item_slot(0, 0, 1, 0));
            g.units[0].pos = fountain(0);
            assert!(g.move_item_slot(1, 0, 0, 0));
            assert_eq!(g.purse(0).backpack_cd[0], 0.);
            assert!(g.item_ready(0, blink));
        }
    }

    /// The quick-buy goal's recipe is paid once its parts are carried, a part in
    /// the backpack included.
    #[test]
    fn the_goal_recipe_counts_a_backpacked_part() {
        let mut g = quiet(0);
        g.set_auto_buy(false);
        for k in [
            EMBER_BLADE,
            FOCUS_PRISM,
            THIRST_FANG,
            ASTRAL_ORB,
            CAIRN_BELT,
            BASTION_PLATE,
        ] {
            g.units[0].items[k] = 1;
        }
        g.inner.purse[0].backpack_pool[SWIFT_BOOTS] = 1;
        g.sync_slots(0);
        g.units[0].gold = 10_000;
        assert!(g.set_goal(Some(GALEBORNE_GREAVES)));
        assert_eq!(
            g.owned(0, GALEBORNE_GREAVES),
            1,
            "the recipe was never paid"
        );
        assert_eq!(g.units[0].gold, 10_000 - ITEMS[GALEBORNE_GREAVES].cost);
        assert_eq!(g.purse(0).goal, None);
    }

    #[test]
    fn the_courier_brings_the_stash_out_and_a_trip_home_empties_it() {
        let mut g = quiet(0);
        g.units[0].gold = 3000;
        assert!(!g.courier_deliver(), "nothing to send");
        // away from every shop, purchases wait in the stash
        assert!(g.buy(EMBER_BLADE) && g.buy(DAWNMILK_FLASK));
        assert_eq!(g.held(0), 0);
        assert_eq!(slots_used(&g.purse(0).stash), 2);
        assert!(g.courier_deliver());
        let c = g.courier(0).unit;
        let start = g.time;
        while g.units[0].items[EMBER_BLADE] == 0 && g.time - start < 90. {
            g.step(1. / 30.);
        }
        assert_eq!(
            g.units[0].items[EMBER_BLADE],
            1,
            "courier at {:?}: {:?}",
            g.units[c].pos,
            g.courier(0).errand
        );
        assert_eq!(g.units[0].items[DAWNMILK_FLASK], 1);
        assert!(g.units[c].pos.distance(g.units[0].pos) <= COURIER_REACH + 5.);
        assert_eq!(slots_used(&g.purse(0).stash), 0);
        assert!(cues(&g).contains(&Cue::Delivered { unit: 0 }));
        assert_eq!(g.courier(0).deliveries, 1);
        assert_eq!(g.courier(0).errand, Errand::Return);
        // then it walks home and waits there
        let start = g.time;
        while g.courier(0).errand != Errand::Idle && g.time - start < 90. {
            g.step(1. / 30.);
        }
        assert_eq!(g.courier(0).errand, Errand::Idle);
        assert!(g.units[c].pos.distance(courier_home(0)) <= 40.);
        // called home mid-way, it puts the load back in the stash
        assert!(g.buy(BASTION_PLATE));
        assert!(g.courier_deliver());
        advance(&mut g, 4.);
        assert_eq!(g.courier(0).errand, Errand::Deliver(0));
        assert_eq!(g.courier(0).carry[BASTION_PLATE], 1);
        assert_eq!(
            g.owned(0, BASTION_PLATE),
            1,
            "carried items are still owned"
        );
        assert!(g.courier_return());
        let start = g.time;
        while g.courier(0).errand != Errand::Idle && g.time - start < 90. {
            g.step(1. / 30.);
        }
        assert_eq!(g.purse(0).stash[BASTION_PLATE], 1);
        // a trip home empties the stash into the inventory
        g.units[0].pos = fountain(0);
        g.step(1. / 30.);
        assert_eq!(g.units[0].items[BASTION_PLATE], 1);
        assert_eq!(slots_used(&g.purse(0).stash), 0);
    }

    #[test]
    fn a_slain_courier_returns_its_load_pays_its_killer_and_comes_back() {
        let mut g = quiet(0);
        g.units[0].gold = 3000;
        assert!(g.buy(EMBER_BLADE) && g.courier_deliver());
        advance(&mut g, 4.);
        let c = g.courier(0).unit;
        assert_eq!(g.courier(0).carry[EMBER_BLADE], 1);
        let worth = g.worth(0);
        let killer = 5;
        let gold = g.units[killer].gold;
        g.damage(killer, c, 1e6, false);
        assert!(!g.alive(c));
        assert_eq!(
            g.purse(0).stash[EMBER_BLADE],
            1,
            "the load went back to the stash"
        );
        assert_eq!(g.worth(0), worth);
        assert_eq!(g.units[killer].gold, gold + COURIER_BOUNTY);
        assert!(cues(&g).contains(&Cue::Bounty {
            src: killer,
            gold: COURIER_BOUNTY
        }));
        assert_eq!(g.courier(0).deaths, 1);
        // an order while it is dead waits for it to come back
        assert!(g.courier_deliver());
        advance(&mut g, COURIER_RESPAWN - 1.);
        assert!(!g.alive(c), "back early");
        advance(&mut g, 1.5);
        assert!(g.alive(c));
        assert_eq!(g.units[c].hp, COURIER_HP);
        assert!(g.units[c].pos.distance(courier_home(0)) < 300.);
        let start = g.time;
        while g.units[0].items[EMBER_BLADE] == 0 && g.time - start < 90. {
            g.step(1. / 30.);
        }
        assert_eq!(g.units[0].items[EMBER_BLADE], 1, "never delivered");
    }

    #[test]
    fn every_hero_has_its_own_courier_for_its_own_stash() {
        let mut g = quiet(0);
        // the bots keep still and don't shop: only the orders here move couriers
        for i in 1..10 {
            g.inner.ex[i].ai_t = 1e9;
        }
        assert_eq!(g.inner.couriers.len(), 10);
        for h in 0..10 {
            let c = g.courier(h);
            assert_eq!(c.hero, h);
            let u = &g.units[c.unit];
            assert_eq!((u.kind, u.team), (Kind::Courier, g.units[h].team));
            // home: open ground by its own fountain, apart from its teammates'
            // couriers, off the core's plinth and the heroes' start spots
            let home = courier_home(h);
            assert!(nav::grid().walkable(home), "courier {h} at {home:?}");
            assert!(u.pos.distance(home) < 1.);
            let team = u.team;
            assert!(home.distance(fountain(team)) < SHOP_RADIUS);
            assert!(home.distance(BASES[team]) > body(Kind::Core).0 + 40.);
            for k in 0..10 {
                if k != h && g.units[k].team == team {
                    assert!(
                        home.distance(courier_home(k)) >= 35.,
                        "couriers {h} and {k} crowd"
                    );
                }
            }
            let fresh = Game::with_seed(0, 5);
            for k in 0..10 {
                assert!(
                    home.distance(fresh.units[k].pos) > 60.,
                    "courier {h} on hero {k}'s start spot"
                );
            }
            // mirrored across the map
            if h < 5 {
                let other = courier_home(h + 5);
                assert!(
                    (home + other - Vec2::splat(SIZE)).length() < 30.,
                    "{home:?} vs {other:?}"
                );
            }
        }
        // the player's order sends only the player's courier, with only its stash
        g.units[0].gold = 3000;
        g.units[1].gold = 3000;
        g.units[1].pos = ARENA;
        assert!(g.buy(EMBER_BLADE));
        assert!(g.buy_by(1, BASTION_PLATE));
        assert_eq!(g.purse(1).stash[BASTION_PLATE], 1);
        assert!(g.courier_deliver());
        advance(&mut g, 4.);
        assert_eq!(g.courier(0).errand, Errand::Deliver(0));
        assert_eq!(
            (
                g.courier(0).carry[EMBER_BLADE],
                g.courier(0).carry[BASTION_PLATE]
            ),
            (1, 0)
        );
        assert_eq!(g.courier(1).errand, Errand::Idle);
        assert!(g.units[g.courier(1).unit].pos.distance(courier_home(1)) < 40.);
        assert_eq!(
            g.purse(1).stash[BASTION_PLATE],
            1,
            "the player's courier took an ally's stash"
        );
        // the ally's own courier serves the ally meanwhile
        assert!(g.courier_deliver_by(1));
        advance(&mut g, 4.);
        assert_eq!(g.courier(1).errand, Errand::Deliver(1));
        assert_eq!(g.courier(1).carry[BASTION_PLATE], 1);
        // Shift+C calls only the player's courier home
        assert!(g.courier_return());
        advance(&mut g, 1.);
        assert_eq!(g.courier(0).errand, Errand::Return);
        assert_eq!(g.courier(1).errand, Errand::Deliver(1));
        let start = g.time;
        while g.units[1].items[BASTION_PLATE] == 0 && g.time - start < 90. {
            g.step(1. / 30.);
        }
        assert_eq!(
            g.units[1].items[BASTION_PLATE], 1,
            "the ally's courier never arrived"
        );
        assert_eq!(
            g.units[0].items[BASTION_PLATE] + g.units[1].items[EMBER_BLADE],
            0
        );
        // a slain courier gives its load back to its own hero only, and its
        // enemy is paid; the other couriers carry on
        let start = g.time;
        while g.courier(0).errand != Errand::Idle && g.time - start < 90. {
            g.step(1. / 30.);
        }
        assert_eq!(g.purse(0).stash[EMBER_BLADE], 1);
        assert!(g.courier_deliver());
        advance(&mut g, 4.);
        assert_eq!(g.courier(0).carry[EMBER_BLADE], 1);
        let killer = 6;
        let gold = g.units[killer].gold;
        g.damage(killer, g.courier(0).unit, 1e6, false);
        assert_eq!(g.purse(0).stash[EMBER_BLADE], 1);
        assert_eq!(g.purse(1).stash, [0; ITEM_KINDS]);
        assert_eq!(g.units[killer].gold, gold + COURIER_BOUNTY);
        assert_eq!((g.courier(0).deaths, g.courier(1).deaths), (1, 0));
        assert!(g.alive(g.courier(1).unit));
    }

    #[test]
    fn lodestar_scrolls_come_at_the_start_on_each_death_and_from_the_shop() {
        let g = Game::with_seed(0, 5);
        for i in 0..10 {
            assert_eq!(g.purse(i).tp_scrolls, 1, "hero {i} starts without a scroll");
            assert_eq!(g.ledger(i).granted, SHOP[LODESTAR].2);
            assert_eq!(g.ledger(i).spent, 0);
            assert_eq!(g.worth(i), SHOP[LODESTAR].2);
            assert!(!g.purse(i).slots.contains(&Some(LODESTAR)));
        }
        let price = SHOP[LODESTAR].2;
        assert!((90..=110).contains(&price));
        assert!(stacks(LODESTAR) && ITEMS[LODESTAR].sold & AT_BASE != 0);
        let mut g = quiet(0);
        assert_eq!(g.units[0].items[LODESTAR], 0);
        g.units[0].gold = 1000;
        g.units[0].pos = fountain(0);
        assert!(g.buy(LODESTAR));
        assert!(g.buy(LODESTAR));
        assert_eq!(g.purse(0).tp_scrolls, 2);
        assert_eq!(g.held(0), 0, "the dedicated slot takes no inventory space");
        assert_eq!(g.units[0].gold, 1000 - 2 * price);
        assert_eq!(g.ledger(0).spent, 2 * price);
        // never sold back (the free ones would mint gold)
        assert!(!g.sell(LODESTAR));
        assert_eq!(g.purse(0).tp_scrolls, 2);
        // each death brings one more into the dedicated slot
        g.units[0].pos = ARENA;
        g.damage(5, 0, 1e7, false);
        assert!(!g.alive(0));
        assert_eq!(g.purse(0).tp_scrolls, 3);
        assert_eq!(g.held(0), 0);
        let l = g.ledger(0);
        assert_eq!(l.granted, price);
        assert_eq!(
            g.worth(0),
            l.spent + l.granted - l.sold_worth - l.used_worth
        );
        // even a full bag, backpack and stash cannot block the death's scroll
        let mut g = quiet(1);
        for k in [
            EMBER_BLADE,
            BASTION_PLATE,
            FOCUS_PRISM,
            THIRST_FANG,
            ASTRAL_ORB,
            CAIRN_BELT,
        ] {
            g.units[0].items[k] = 1;
        }
        g.sync_slots(0);
        g.damage(5, 0, 1e7, false);
        assert_eq!(g.units[0].items[LODESTAR], 0);
        assert_eq!(g.purse(0).stash[LODESTAR], 0);
        assert_eq!(g.purse(0).tp_scrolls, 1);
        assert_eq!(g.ledger(0).granted, price);
    }

    /// A scroll bought where no shop sells it waits in the stash like any item.
    /// The courier, or the trip home, puts it in the scroll slot, never in a bag
    /// slot, however full the bag and backpack are.
    #[test]
    fn a_scroll_bought_away_from_its_shops_waits_in_the_stash() {
        let mut g = quiet(0);
        g.set_auto_buy(false);
        for k in [
            EMBER_BLADE,
            BASTION_PLATE,
            FOCUS_PRISM,
            SWIFT_BOOTS,
            THIRST_FANG,
            ASTRAL_ORB,
        ] {
            g.units[0].items[k] = 1;
        }
        for k in [CAIRN_BELT, PENUMBRA_SILK, MOONDEW_BEAD] {
            g.inner.purse[0].backpack_pool[k] = 1;
        }
        g.sync_slots(0);
        g.recompute(0);
        g.units[0].gold = 1000;
        assert_eq!(g.shops_in_reach(0), 0);
        let plan = g.purchase_plan(0, LODESTAR).unwrap();
        assert_eq!(plan.destination, Destination::Stash);
        assert!(g.buy(LODESTAR));
        assert_eq!(
            g.purse(0).tp_scrolls,
            0,
            "a scroll bought in lane is in the slot"
        );
        assert_eq!(g.purse(0).stash[LODESTAR], 1);
        assert!(!g.teleport(fountain(0)), "read a scroll still in the stash");
        // the courier hands it over into the scroll slot, the bag full or not
        assert_eq!(g.courier_delivery(), Delivery::Queued);
        for _ in 0..90 * 30 {
            g.step(1. / 30.);
            if g.purse(0).tp_scrolls > 0 {
                break;
            }
        }
        assert_eq!(g.purse(0).tp_scrolls, 1, "never handed over");
        assert_eq!(
            g.units[0].items[LODESTAR] + g.purse(0).backpack_pool[LODESTAR],
            0
        );
        assert_eq!(g.courier(0).carry[LODESTAR], 0);
        assert_eq!(g.held(0), MAX_ITEMS);
        // a side shop sells it in person: straight into the slot
        g.units[0].pos = SHOP_SITES.iter().find(|s| s.0 == Site::Side).unwrap().1;
        assert!(g.buy(LODESTAR));
        assert_eq!(g.purse(0).tp_scrolls, 2);
        // one bought in lane goes into the slot once the hero is home
        g.units[0].pos = ARENA;
        assert!(g.buy(LODESTAR));
        assert_eq!(g.purse(0).stash[LODESTAR], 1);
        g.units[0].pos = fountain(0);
        steps(&mut g, 0.1);
        assert_eq!(g.purse(0).tp_scrolls, 3);
        assert_eq!(g.purse(0).stash[LODESTAR], 0);
        assert_eq!(g.held(0), MAX_ITEMS);
    }

    /// A lab game with one Lodestar Scroll in the player's bag.
    fn with_scroll(hero: usize) -> Game {
        let mut g = quiet(hero);
        g.grant_scroll(0);
        g
    }

    #[test]
    fn a_lodestar_scroll_lands_beside_the_tower_after_its_channel() {
        let mut g = with_scroll(0);
        let slot = active_slot(LODESTAR).unwrap();
        let tower = tower_index(0, 1, 0);
        let c = g.units[tower].pos;
        let from = g.units[0].pos;
        let aim = c + vec2(220., -120.);
        let (dest, to) = g.tp_target(0, aim);
        assert_eq!(dest, Some(tower));
        // the dedicated TP hotkey needs no inventory slot
        assert!(g.teleport(aim));
        assert_eq!(g.inner.ex[0].channel, TP_CHANNEL);
        assert_eq!(g.inner.ex[0].channel_slot, TP_SLOT);
        assert_eq!(g.teleports(0), vec![(0, to, TP_CHANNEL)]);
        assert!(cues(&g).contains(&Cue::TeleportStart { src: 0 }));
        let start = g
            .cues_since(0)
            .find(|q| q.cue == Cue::TeleportStart { src: 0 })
            .unwrap();
        assert_eq!(start.pos, to, "the marker sits where it lands");
        // standing still through the channel; the scroll is still there
        steps(&mut g, TP_CHANNEL - 0.1);
        assert_eq!(g.units[0].pos, from, "moved during the channel");
        assert_eq!(g.purse(0).tp_scrolls, 1, "spent before landing");
        steps(&mut g, 0.2);
        assert_eq!(g.units[0].pos, to);
        assert!(g.inner.ex[0].tp.is_none() && g.teleports(0).is_empty());
        // beside the tower, never inside its body
        let d = to.distance(c);
        assert!(
            d >= body(Kind::Tower).0 + body(Kind::Hero(0)).0,
            "landed {d:.0} from the tower's centre"
        );
        assert!(d <= TP_SPREAD + 40., "landed {d:.0} away");
        // spent, booked, cooled down
        assert_eq!(g.purse(0).tp_scrolls, 0);
        assert_eq!(g.ledger(0).used_worth, SHOP[LODESTAR].2);
        assert!(cues(&g).contains(&Cue::Teleport { src: 0 }));
        assert_eq!(g.inner.tp_landed, [1, 0]);
        assert!(g.item_cooldown(0, slot) > ITEM_COOLDOWN[slot] - 0.5);
        assert!((60. ..=80.).contains(&ITEM_COOLDOWN[slot]));
        // the next scroll waits out the shared cooldown
        g.grant_scroll(0);
        assert!(!g.teleport(fountain(0)), "read on cooldown");
        advance(&mut g, ITEM_COOLDOWN[slot] + 0.1);
        g.units[0].pos = from;
        g.units[0].hp = g.units[0].max_hp;
        assert!(
            g.teleport(fountain(0)),
            "scrolls={} cd={} ready={} pos={:?} target={:?}",
            g.purse(0).tp_scrolls,
            g.item_cooldown(0, slot),
            g.tp_ready(0),
            g.units[0].pos,
            g.tp_target(0, fountain(0))
        );
        steps(&mut g, TP_CHANNEL + 0.1);
        assert!(g.units[0].pos.distance(fountain(0)) <= 260.);
        assert_eq!(g.inner.tp_landed, [2, 0]);
        // a trip shorter than `TP_MIN` is refused
        g.grant_scroll(0);
        advance(&mut g, ITEM_COOLDOWN[slot] + 0.1);
        assert!(!g.teleport(fountain(0)));
        assert!(g.inner.ex[0].tp.is_none());
    }

    #[test]
    fn a_teleport_breaks_on_a_stun_a_silence_an_order_or_its_tower_and_keeps_the_scroll() {
        let mut g = with_scroll(0);
        let slot = active_slot(LODESTAR).unwrap();
        let from = g.units[0].pos;
        let home = fountain(0);
        let kept = |g: &Game| {
            g.inner.ex[0].tp.is_none()
                && g.purse(0).tp_scrolls == 1
                && g.item_cooldown(0, slot) == 0.
                && g.ledger(0).used_worth == 0
                && g.teleports(0).is_empty()
        };
        // a stun
        assert!(g.teleport(home));
        steps(&mut g, 1.);
        g.stun(0, 0.5);
        assert!(kept(&g), "a stun did not break it");
        assert_eq!(g.inner.ex[0].channel, 0.);
        assert!(cues(&g).contains(&Cue::TeleportCancel { src: 0 }));
        assert!(!g.teleport(home), "read while stunned");
        steps(&mut g, TP_CHANNEL);
        assert_eq!(g.units[0].pos, from);
        // a silence, which also keeps a new one from starting
        assert!(
            g.teleport(home),
            "scrolls={} ready={} hp={} pos={:?} cd={}",
            g.purse(0).tp_scrolls,
            g.tp_ready(0),
            g.units[0].hp,
            g.units[0].pos,
            g.item_cooldown(0, slot)
        );
        steps(&mut g, 1.);
        g.silence(0, 1.);
        assert!(kept(&g), "a silence did not break it");
        assert!(!g.teleport(home), "read while silenced");
        steps(&mut g, 1.1);
        // an order (moving away)
        assert!(g.teleport(home));
        steps(&mut g, 1.);
        g.order(from + vec2(150., 0.), false);
        assert!(kept(&g), "an order did not break it");
        steps(&mut g, TP_CHANNEL);
        assert!(g.units[0].pos.distance(home) > 1000.);
        // a cast order, a stop
        assert!(g.teleport(home));
        g.stop();
        assert!(kept(&g), "a stop did not break it");
        // the tower falling calls it off
        let tower = tower_index(0, 1, 0);
        assert!(g.teleport(g.units[tower].pos + vec2(160., 0.)));
        assert_eq!(g.inner.ex[0].tp.unwrap().dest, Some(tower));
        steps(&mut g, 1.);
        g.damage(5, tower, 1e7, false);
        assert!(!g.alive(tower));
        steps(&mut g, 0.1);
        assert!(kept(&g), "its tower fell and it went on");
        // and death
        assert!(g.teleport(home));
        steps(&mut g, 1.);
        g.damage(5, 0, 1e7, false);
        assert!(g.inner.ex[0].tp.is_none() && g.teleports(0).is_empty());
        assert_eq!(g.inner.tp_landed, [0, 0]);
    }

    #[test]
    fn teleports_go_to_the_allied_tower_nearest_the_aim_or_the_fountain() {
        let g = Game::with_seed(0, 5);
        let grid = nav::grid();
        for team in 0..2 {
            let i = team * 5;
            for lane in 0..3 {
                for tier in 0..TOWERS_PER_LANE {
                    let s = tower_index(team, lane, tier);
                    let c = g.units[s].pos;
                    for aim in [
                        c,
                        c + vec2(250., 0.),
                        c + vec2(0., -250.),
                        c + vec2(-80., 60.),
                    ] {
                        let (dest, to) = g.tp_target(i, aim);
                        assert_eq!(dest, Some(s), "aim {aim:?} by tower {s}");
                        let d = to.distance(c);
                        assert!(
                            d >= body(Kind::Tower).0 + body(Kind::Hero(0)).0,
                            "{d:.0} from tower {s}"
                        );
                        assert!(d <= TP_SPREAD + 60., "{d:.0} from tower {s}");
                        assert!(grid.walkable(to), "tower {s}: {to:?} closed");
                    }
                }
            }
            let (dest, to) = g.tp_target(i, fountain(team));
            assert_eq!(dest, None);
            assert!(to.distance(fountain(team)) <= 260. && grid.walkable(to));
            // an enemy structure is never a destination
            for s in STRUCT0..FIRST_MINION {
                let (dest, _) = g.tp_target(i, g.units[s].pos);
                assert!(dest.map_or(true, |d| g.units[d].team == team
                    && g.units[d].kind == Kind::Tower));
            }
        }
    }

    #[test]
    fn an_enemy_sees_a_teleport_marker_only_where_it_has_vision() {
        let mut g = with_scroll(0);
        let tower = tower_index(0, 1, 0);
        assert!(g.teleport(g.units[tower].pos + vec2(160., 0.)));
        let at = g.inner.ex[0].tp.unwrap().to;
        let c = *g
            .cues_since(0)
            .find(|q| q.cue == Cue::TeleportStart { src: 0 })
            .unwrap();
        assert!(c.seen[0]);
        assert!(!g.sees(1, at), "Dusk sees Dawn's tower from the start");
        assert!(!c.seen[1] && g.teleports(1).is_empty());
        // a Dusk hero near the landing sees the marker
        g.units[5].pos = at + vec2(150., 0.);
        g.update_sight();
        assert!(g.sees(1, at));
        assert_eq!(g.teleports(1), vec![(0, at, TP_CHANNEL)]);
    }

    #[test]
    fn bots_read_lodestar_scrolls_in_a_match() {
        let mut g = Game::with_seed(2, 11);
        g.inner.autopilot = true;
        while g.winner.is_none() && g.time < 1500. {
            advance(&mut g, 10.);
        }
        let landed = g.inner.tp_landed;
        assert!(
            landed[0] + landed[1] >= 4,
            "{landed:?} teleports by {:.0} s",
            g.time
        );
        assert!(landed[0] > 0 && landed[1] > 0, "{landed:?}");
    }

    #[test]
    fn every_heros_gold_and_items_balance_its_ledger_through_a_bot_match() {
        /// Both balances of `Ledger` for every hero, and the slot limits.
        fn books(g: &Game) {
            for i in 0..10 {
                let l = g.ledger(i);
                let books = l.earned as i64 + l.refunded as i64
                    - l.spent as i64
                    - l.lost as i64
                    - l.buyback as i64;
                assert_eq!(
                    g.units[i].gold as i64, books,
                    "hero {i} at {:.0} s: {l:?}",
                    g.time
                );
                let kept =
                    l.spent as i64 + l.granted as i64 - l.sold_worth as i64 - l.used_worth as i64;
                assert_eq!(
                    g.worth(i) as i64,
                    kept,
                    "hero {i} at {:.0} s: {l:?}",
                    g.time
                );
                assert!(g.held(i) <= MAX_ITEMS && slots_used(&g.purse(i).stash) <= STASH_SLOTS);
                // its own courier, of its own team, carrying only what fits
                let c = g.courier(i);
                assert_eq!(c.hero, i);
                assert_eq!(g.units[c.unit].team, g.units[i].team);
                assert!(slots_used(&c.carry) <= MAX_ITEMS);
            }
        }
        let mut g = Game::with_seed(3, 17);
        g.inner.autopilot = true;
        let mut checks = 0;
        while g.winner.is_none() && g.time < 1500. {
            advance(&mut g, 20.);
            books(&g);
            checks += 1;
        }
        assert!(checks >= 20, "{checks} checks");
        // a sale keeps the books too
        let k = (0..ITEM_KINDS).find(|&k| g.units[0].items[k] > 0).unwrap();
        g.units[0].pos = fountain(0);
        assert!(g.sell_by(0, k));
        books(&g);
        // the books saw every kind of entry
        let all = |f: fn(&Ledger) -> usize| (0..10).map(|i| f(&g.ledger(i))).sum::<usize>();
        let seen = [
            all(|l| l.spent),
            all(|l| l.sold_worth),
            all(|l| l.used_worth),
            all(|l| l.lost),
        ];
        assert!(
            seen.iter().all(|&n| n > 0),
            "spent, sold, used, lost: {seen:?}"
        );
    }

    #[test]
    fn the_gloamwell_rises_on_schedule_and_favors_whoever_claims_it() {
        let mut g = quiet(0);
        let base_speed = g.speed(0);
        advance(&mut g, SHRINE_FIRST - 0.5);
        assert!(!g.inner.shrine.active, "rose early");
        advance(&mut g, 1.);
        let sh = g.inner.shrine;
        assert!(sh.active && sh.spot == 0 && sh.risen == 1);
        assert!(cues(&g).contains(&Cue::ShrineRise { spot: 0 }));
        // nobody stands in it: it waits
        advance(&mut g, 2. * SHRINE_CLAIM);
        assert!(g.inner.shrine.active);
        g.units[0].pos = g.inner.shrine.pos();
        advance(&mut g, SHRINE_CLAIM - 0.5);
        assert!(g.inner.shrine.active, "claimed too soon");
        advance(&mut g, 1.);
        let sh = g.inner.shrine;
        assert!(!sh.active, "never claimed");
        assert_eq!((sh.claims, sh.contested), ([1, 0], 0));
        assert!(sh.favor[0] > FAVOR_TIME - 1. && sh.favor[1] == 0.);
        assert!(cues(&g).contains(&Cue::ShrineClaim { team: 0 }));
        assert!((g.speed(0) - base_speed - FAVOR_SPEED).abs() < 0.01);
        // the next rising: the next whole period, at the other spot
        assert_eq!(sh.next, 2. * SHRINE_PERIOD);
        advance(&mut g, FAVOR_TIME);
        assert_eq!(g.inner.shrine.favor[0], 0.);
        assert!(
            (g.speed(0) - base_speed).abs() < 0.01,
            "the Favor never ran out"
        );
        while g.time < 2. * SHRINE_PERIOD + 0.5 {
            g.step(1. / 30.);
        }
        let sh = g.inner.shrine;
        assert!(sh.active && sh.spot == 1 && sh.risen == 2);
        assert_eq!(sh.claims, [1, 0], "claimed from the other spot");
    }

    #[test]
    fn a_contested_gloamwell_waits_for_one_side_to_leave() {
        let mut g = quiet(0);
        g.inner.shrine.next = 0.;
        g.step(1. / 30.);
        assert!(g.inner.shrine.active);
        let p = g.inner.shrine.pos();
        let foe = 5;
        // both heroes stunned in the ring, so neither fights
        g.inner.ex[0].stun = 1e6;
        g.units[0].pos = p;
        g.units[foe].pos = p + vec2(120., 0.);
        advance(&mut g, 3. * SHRINE_CLAIM);
        let sh = g.inner.shrine;
        assert!(sh.active && sh.fought && sh.claims == [0, 0]);
        // Dawn alone builds a claim that drains when it leaves
        g.units[foe].pos = fountain(1);
        advance(&mut g, 2.);
        let built = g.inner.shrine.claim[0];
        assert!(built > 1.8, "claim {built}");
        g.units[0].pos = ARENA;
        advance(&mut g, 2.);
        let left = g.inner.shrine.claim[0];
        assert!(left < built - 0.8 && left > 0., "claim {built} -> {left}");
        // back in: claimed, and counted as fought over
        g.units[0].pos = p;
        advance(&mut g, SHRINE_CLAIM);
        let sh = g.inner.shrine;
        assert_eq!((sh.claims, sh.contested), ([1, 0], 1));
    }

    #[test]
    fn favor_sharpens_spells_not_attacks() {
        let (mut g, e) = lab(0);
        let spell = g.damage(0, e, 100., true);
        let attack = g.damage(0, e, 100., false);
        g.inner.shrine.favor[0] = 10.;
        let favored = g.damage(0, e, 100., true);
        assert!(
            (favored - spell * (1. + FAVOR_DAMAGE)).abs() < 0.01,
            "{favored} vs {spell}"
        );
        assert!((g.damage(0, e, 100., false) - attack).abs() < 0.01);
        // the other team's Favor does nothing for us
        g.inner.shrine.favor = [0., 10.];
        assert!((g.damage(0, e, 100., true) - spell).abs() < 0.01);
    }

    #[test]
    fn shrine_news_is_public_and_unseen_item_use_is_not() {
        let mut g = quiet(0);
        g.update_sight();
        let enemy = 5;
        let dark = fountain(1);
        assert!(!g.sees(0, dark));
        g.units[enemy].pos = dark;
        g.units[enemy].items[CLEARWATER] = 1;
        g.inner.ex[enemy].stun = 0.;
        assert!(g.use_item_by(enemy, 0, dark));
        let last = |g: &Game| *g.cues_since(g.inner.cue_seq - 1).last().unwrap();
        let used = last(&g);
        assert_eq!(
            used.cue,
            Cue::ItemUse {
                src: enemy,
                slot: 0
            }
        );
        assert_eq!(used.heard_by(0), Heard::Hidden);
        assert_eq!(used.heard_by(1), Heard::Seen);
        // the Gloamwell's rising and its claim reach both teams wherever they are
        g.inner.shrine.next = 0.;
        g.step(1. / 30.);
        let rise = g
            .cues_since(0)
            .find(|c| matches!(c.cue, Cue::ShrineRise { .. }))
            .copied()
            .unwrap();
        assert_eq!(
            (rise.heard_by(0), rise.heard_by(1)),
            (Heard::Seen, Heard::Seen)
        );
    }

    // ------------------------------------------------------- the jungle and Tharvok

    /// Kill unit `j` outright, credited to `by`.
    fn slay(g: &mut Game, by: usize, j: usize) {
        g.damage(by, j, 1e7, false);
        assert!(g.units[j].hp <= 0. || j < 10, "{j} survived");
    }

    /// Walking length of the nav path from `a` to `b`.
    fn walk_len(a: Vec2, b: Vec2) -> f32 {
        let path = nav::grid().path(a, b);
        let mut at = a;
        let mut len = 0.;
        for q in path {
            len += at.distance(q);
            at = q;
        }
        len + at.distance(b)
    }

    #[test]
    fn camps_and_the_pit_stand_in_open_reachable_ground() {
        let grid = nav::grid();
        for (k, &(c, kind)) in CAMPS.iter().enumerate() {
            assert!(grid.walkable(c), "camp {k} in the trees");
            assert!(crate::layout::river_dist(c) > 300., "camp {k} on the river");
            assert!(crate::layout::lane_dist(c) > 350., "camp {k} on a lane");
            assert!(crate::layout::elevation_at(c) < 1., "camp {k} on a plateau");
            let n = CAMP_UNITS[kind].len();
            for m in 0..n {
                let want = c + Game::camp_spot(m, n);
                let got = grid.nearest_open(want);
                assert!(
                    got.distance(want) < 40.,
                    "camp {k}: creature {m} has no room"
                );
            }
            for team in 0..2 {
                let from = grid.nearest_open(fountain(team));
                let path = grid.path(from, c);
                let end = path.last().copied().unwrap_or(from);
                assert!(
                    end.distance(c) < 60. || grid.line_clear(from, c),
                    "camp {k} unreachable from team {team}'s fountain"
                );
            }
            let own = walk_len(grid.nearest_open(fountain(k / 5)), c);
            let straight = fountain(k / 5).distance(c);
            eprintln!("camp {k}: walk {own:.0} from its side's fountain (straight {straight:.0})");
            assert!(
                own < 1.45 * straight + 500.,
                "camp {k}: a long way round ({own:.0})"
            );
        }
        assert!(grid.walkable(BOSS_PIT));
        for r in [150., 300.] {
            let open = (0..16)
                .filter(|&a| {
                    let a = a as f32 / 16. * std::f32::consts::TAU;
                    grid.walkable(BOSS_PIT + vec2(a.cos(), a.sin()) * r)
                })
                .count();
            assert!(open >= 12, "the pit is cramped at {r}: {open}/16 open");
        }
        for team in 0..2 {
            let from = grid.nearest_open(fountain(team));
            let d = walk_len(from, BOSS_PIT);
            eprintln!("pit: walk {d:.0} from team {team}");
            assert!(d < 7000.);
        }
        // the Gloamwell's two spots stay clear of the pit
        for s in SHRINE_SPOTS {
            assert!(s.distance(BOSS_PIT) > BOSS_LEASH + 450.);
        }
    }

    #[test]
    fn camps_fill_at_half_a_minute_then_each_minute_their_box_is_empty() {
        let mut g = quiet(0);
        advance(&mut g, CAMP_FIRST - 0.5);
        assert!(
            (FIRST_MINION..g.units.len())
                .all(|j| !g.alive(j) || !matches!(g.units[j].kind, Kind::Neutral(_))),
            "camps filled early"
        );
        advance(&mut g, 1.);
        for k in 0..CAMPS.len() {
            assert_eq!(
                g.camp_members(k).count(),
                CAMP_UNITS[CAMPS[k].1].len(),
                "camp {k}"
            );
            assert_eq!(g.inner.camps[k].spawned, 1);
        }
        // untouched camps block their own box: no second set at 1:00
        advance(&mut g, 30.);
        for k in 0..CAMPS.len() {
            assert_eq!(
                g.camp_members(k).count(),
                CAMP_UNITS[CAMPS[k].1].len(),
                "camp {k}"
            );
            assert_eq!((g.inner.camps[k].spawned, g.inner.camps[k].blocked), (1, 1));
        }
        // a cleared camp fills again on the next minute, not before
        let members: Vec<usize> = g.camp_members(0).collect();
        for m in members {
            slay(&mut g, 0, m);
        }
        let wait = 2. * CAMP_PERIOD - 0.5 - g.time;
        advance(&mut g, wait);
        assert_eq!(g.camp_members(0).count(), 0);
        advance(&mut g, 1.);
        assert_eq!(g.camp_members(0).count(), CAMP_UNITS[CAMP_SMALL].len());
        // a hero standing in the box keeps it empty
        let members: Vec<usize> = g.camp_members(0).collect();
        for m in members {
            slay(&mut g, 0, m);
        }
        g.units[0].pos = nav::grid().nearest_open(CAMPS[0].0 + vec2(60., 0.));
        g.inner.ex[0].order = Order::Hold;
        advance(&mut g, 60.);
        assert_eq!(g.camp_members(0).count(), 0, "spawned on top of a hero");
    }

    /// The player, level 6 with a full purse of health, beside camp `k` just
    /// before `t` on the clock, every other hero frozen and no waves.
    fn at_camp(hero: usize, k: usize, t: f32) -> Game {
        let mut g = quiet(hero);
        g.units[0].level = 6;
        g.recompute(0);
        g.units[0].hp = g.units[0].max_hp;
        advance(&mut g, CAMP_FIRST + 0.5);
        let c = CAMPS[k].0;
        // on the camp's far side from its own base (away from its towers)
        let side = (fountain(1 - k / 5) - c).normalize();
        g.units[0].pos = nav::grid().nearest_open(c + side * 380.);
        g.inner.ex[0].order = Order::Idle;
        g.update_sight();
        while g.time < t {
            g.step(1. / 30.);
        }
        g
    }

    #[test]
    fn pulling_a_camp_out_at_53_stacks_a_second_set() {
        let k = 0;
        let mut g = at_camp(1, k, 52.8);
        // into the jungle, out of every tower's reach
        let away = nav::grid().nearest_open(vec2(2400., 3450.));
        let imp = g.camp_members(k).next().unwrap();
        g.inner.ex[0].order = Order::Attack(imp, g.units[imp].id);
        let mut struck = false;
        while g.time < 61. {
            g.step(1. / 30.);
            if !struck && g.inner.ex[imp].target.is_some_and(|t| t.0 == 0) {
                struck = true;
                g.inner.ex[0].order = Order::Move(away);
                // the stacker only draws them out; it doesn't fight them
                g.units[0].damage = 0.;
            }
        }
        assert!(struck, "the imps never turned on the hero");
        assert_eq!(
            g.inner.camps[k].stacked, 1,
            "no stack: {:?}",
            g.inner.camps[k]
        );
        // the second set, plus the first one's survivors walking home
        assert!(g.camp_members(k).count() >= CAMP_UNITS[CAMP_SMALL].len() + 2);
        // a camp left alone at :53 isn't stacked
        let g = at_camp(1, 1, 61.);
        assert_eq!(g.inner.camps[1].stacked, 0);
    }

    #[test]
    fn neutrals_chase_then_leash_home_and_heal() {
        let k = 3; // the large camp: a Stone Warden and two Shard Sprites
        let mut g = at_camp(1, k, 34.);
        let warden = g
            .camp_members(k)
            .find(|&m| g.units[m].kind == Kind::Neutral(WARDEN))
            .unwrap();
        g.inner.ex[0].order = Order::Attack(warden, g.units[warden].id);
        while g.units[warden].hp > 0.8 * g.units[warden].max_hp && g.time < 50. {
            g.step(1. / 30.);
        }
        assert!(g.units[warden].hp < g.units[warden].max_hp, "never hurt it");
        // run for it (down the footpath to the river, clear of the towers): they
        // chase a while, give up and walk home, healing
        let away = nav::grid().nearest_open(vec2(2600., 2200.));
        g.inner.ex[0].order = Order::Move(away);
        g.units[0].damage = 0.;
        let mut chased = 0f32;
        for _ in 0..(14. * 30.) as usize {
            g.step(1. / 30.);
            chased = chased.max(g.units[warden].pos.distance(g.inner.ex[warden].home));
        }
        assert!(chased > 150., "they never chased");
        assert!(
            chased < NEUTRAL_LEASH + 80.,
            "chased {chased:.0} past the leash"
        );
        advance(&mut g, 16.);
        for m in g.camp_members(k).collect::<Vec<_>>() {
            let (u, e) = (&g.units[m], &g.inner.ex[m]);
            assert!(u.pos.distance(e.home) < 40., "{m} never went home");
            assert!(
                u.hp > 0.97 * u.max_hp,
                "{m} never healed: {:.0}/{:.0}",
                u.hp,
                u.max_hp
            );
            assert!(e.target.is_none() && !e.reset);
        }
        // and the player was in no danger once out of reach
        assert!(g.alive(0));
    }

    #[test]
    fn a_pulled_camp_fights_the_lane_wave() {
        // the Dawn small camp sits beside the bottom lane: pull it onto our creeps
        let k = 0;
        let mut g = at_camp(1, k, 40.);
        let c = CAMPS[k].0;
        let lane = vec2(c.x + 40., 4380.);
        // our wave walks up the bottom lane from the inner tower
        let creeps: Vec<usize> = (0..3)
            .map(|n| {
                let p = nav::grid().nearest_open(vec2(1100. - n as f32 * 50., 4430.));
                creep(&mut g, 0, Kind::Melee, p)
            })
            .collect();
        for &m in &creeps {
            g.inner.ex[m].lane = 2;
            g.inner.ex[m].wp = 1;
        }
        g.units[0].pos = nav::grid().nearest_open(c + vec2(0., 260.));
        g.update_sight();
        let imp = g.camp_members(k).next().unwrap();
        g.inner.ex[0].order = Order::Attack(imp, g.units[imp].id);
        let xp0 = g.xp(0) + g.units[0].level as f32 * 1000.;
        let away_from_imps = nav::grid().nearest_open(vec2(2400., 3450.));
        let mut on_creeps = false;
        let mut pulled = false;
        for _ in 0..(25. * 30.) as usize {
            g.step(1. / 30.);
            if !pulled && g.inner.ex[imp].target.is_some_and(|t| t.0 == 0) {
                pulled = true;
                // lead them to the creeps' path, then step aside once the creeps
                // take them on (and leave the kills to the creeps)
                g.inner.ex[0].order =
                    Order::Move(nav::grid().nearest_open(lane + vec2(40., -230.)));
                g.units[0].damage = 0.;
            }
            let fought = creeps.iter().any(|&m| {
                g.inner.ex[m]
                    .target
                    .is_some_and(|t| is_neutral(g.units[t.0].kind))
            });
            if fought && g.inner.ex[0].order != Order::Move(away_from_imps) {
                g.inner.ex[0].order = Order::Move(away_from_imps);
            }
            on_creeps |= g
                .camp_members(k)
                .any(|m| g.inner.ex[m].target.is_some_and(|t| creeps.contains(&t.0)));
        }
        assert!(pulled && on_creeps, "the imps never fought the creeps");
        let c = g.inner.camps[k];
        assert!(c.other > 0, "the creeps killed no imp: {c:?}");
        assert_eq!(c.farmed, [0, 0]);
        // the creeps' kills still teach the hero standing near
        assert!(
            g.xp(0) + g.units[0].level as f32 * 1000. > xp0,
            "no experience from the pull"
        );
    }

    #[test]
    fn jungle_windups_resample_victims_at_release_and_cancel_on_reset_or_death() {
        for (boss, ticks) in [(true, 15), (false, 18)] {
            for action in ["stay", "escape", "reset", "die"] {
                let mut g = quiet(0);
                let i = g.boss_unit().unwrap();
                let r = if boss {
                    BOSS_WAVE.1
                } else {
                    g.units[i].kind = Kind::Neutral(WARDEN);
                    WARDEN_SLAM.1
                };
                let dir = -Vec2::ONE.normalize();
                g.units[0].pos = BOSS_PIT + dir * (r - 30.);
                g.inner.ex[i].skill_cd = 0.;
                g.damage(0, i, 10., false);
                g.step(1. / 30.);
                let hp = g.units[0].hp;
                assert_eq!(hp, g.units[0].max_hp);
                assert!(g.inner.ex[i].neutral_cast.is_some());
                assert!(g.effects.iter().any(|f| f.kind == 16 && f.radius == r));
                match action {
                    "escape" => g.inner.ex[0].order = Order::Move(BOSS_PIT + dir * 520.),
                    "reset" => g.start_reset(i),
                    "die" => slay(&mut g, 0, i),
                    _ => {}
                }
                let hp = g.units[0].hp; // slaying the boss can level up the hero
                advance(&mut g, (ticks - 1) as f32 / 30.);
                assert_eq!(g.units[0].hp, hp);
                assert_eq!((g.inner.ex[0].slow, g.inner.ex[0].stun), (0., 0.));
                g.step(1. / 30.);
                assert!(g.inner.ex[i].neutral_cast.is_none());
                assert_eq!(g.units[0].hp < hp, action == "stay", "{boss} {action}");
                assert_eq!(g.inner.ex[0].slow > 0., boss && action == "stay");
                assert_eq!(g.inner.ex[0].stun > 0., !boss && action == "stay");
            }
        }
    }

    #[test]
    fn neutral_last_hits_pay_bounty_and_count() {
        let mut g = at_camp(0, 4, 35.);
        let (gold, cs, lvl_xp) = (g.units[0].gold, g.units[0].cs, g.xp(0));
        let drake = g.camp_members(4).next().unwrap();
        g.units[0].pos = nav::grid().nearest_open(g.units[drake].pos + vec2(-120., 60.));
        g.update_sight();
        slay(&mut g, 0, drake);
        assert_eq!(g.units[0].gold, gold + NEUTRALS[DRAKE].gold);
        assert_eq!(g.units[0].cs, cs + 1);
        assert!(g.xp(0) > lvl_xp || g.units[0].level > 6);
        assert_eq!(g.inner.camps[4].farmed, [1, 0]);
        // 2015 proportions: a camp pays between a third of a wave and a wave and a half
        let wave = 3. * 22. + 2. * 32.;
        for kind in 0..4 {
            let gold: usize = CAMP_UNITS[kind].iter().map(|&n| NEUTRALS[n].gold).sum();
            assert!(
                (0.25 * wave..1.3 * wave).contains(&(gold as f32)),
                "camp kind {kind}: {gold}"
            );
        }
    }

    #[test]
    fn scoreboard_keeps_the_last_scouted_loadout_until_reveal_or_results() {
        let mut g = quiet(0);
        g.units[5].gold = 5000;
        g.inner.dealt[5] = 123.;
        // the filled item slots Dawn's scoreboard shows for hero 5, in order
        let shown = |g: &Game| {
            g.score_intel(5, 0)
                .slots
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
        };
        assert!(g.buy_by(5, 0));
        g.update_sight();
        assert!(shown(&g).is_empty());
        assert_eq!(g.score_intel(5, 1).gold, Some(g.units[5].gold));
        g.units[5].pos = ARENA;
        g.update_sight();
        assert_eq!(shown(&g), [0]);
        assert_eq!(g.score_intel(5, 0).gold, None);
        assert_eq!(g.score_intel(5, 0).dealt, None);
        g.units[5].pos = fountain(1);
        g.update_sight();
        assert!(g.buy_by(5, 1) && g.sell_by(5, 0));
        g.update_sight();
        assert_eq!(shown(&g), [0]);
        g.units[5].pos = ARENA;
        g.inner.ex[5].invis = 1.;
        g.update_sight();
        assert_eq!(shown(&g), [0]);
        g.inner.ex[5].invis = 0.;
        g.update_sight();
        assert_eq!(shown(&g), [1]);
        g.units[5].hp = 0.;
        assert!(g.buy_by(5, 0));
        g.update_sight();
        assert_eq!(shown(&g), [1]);
        g.winner = Some(0);
        let row = g.score_intel(5, 0);
        assert_eq!(row.slots, g.item_slots(5));
        assert_eq!(row.gold, Some(g.units[5].gold));
        assert_eq!(row.dealt, Some(123.));
    }

    #[test]
    fn neutrals_and_tharvok_hide_in_the_fog() {
        let mut g = quiet(0);
        advance(&mut g, CAMP_FIRST + 1.);
        g.update_sight();
        let boss = g.boss_unit().unwrap();
        let mut hidden = 0;
        for k in 5..CAMPS.len() {
            for m in g.camp_members(k).collect::<Vec<_>>() {
                assert!(
                    g.hidden(m, 0),
                    "Dusk camp {k} creature {m} shows through the fog"
                );
                hidden += 1;
            }
        }
        assert!(hidden > 0);
        if !g.inner.sight.sees(0, BOSS_PIT) {
            assert!(g.hidden(boss, 0));
        }
        let c = CAMPS[5].0;
        // walk up and they show
        g.units[0].pos = nav::grid().nearest_open(c + vec2(250., -250.));
        g.update_sight();
        assert!(g.camp_members(5).all(|m| !g.hidden(m, 0)));
        // a neutral's slam out of sight reaches nobody
        let warden = g
            .camp_members(8)
            .find(|&m| g.units[m].kind == Kind::Neutral(WARDEN))
            .unwrap();
        assert!(!g.cue_seen(
            0,
            CAMPS[8].0,
            &Cue::NeutralSkill {
                src: warden,
                skill: 0
            }
        ));
        assert!(g.cue_seen(
            0,
            CAMPS[5].0,
            &Cue::NeutralSkill {
                src: warden,
                skill: 0
            }
        ));
        // Tharvok's fall is news everywhere
        assert!(g.cue_seen(0, BOSS_PIT, &Cue::BossSlain { team: 1, killer: 5 }));
    }

    #[test]
    fn tharvok_bash_cue_only_plays_when_the_victim_is_stunned() {
        let mut g = quiet(0);
        let b = g.boss_unit().unwrap();
        let mut stuns = 0;
        for _ in 0..100 {
            let seq = g.inner.cue_seq;
            g.units[0].hp = g.units[0].max_hp;
            g.inner.ex[0].stun = 0.;
            g.neutral_hit(b, 0, 70.);
            let bash = g
                .cues_since(seq)
                .any(|c| c.cue == Cue::NeutralSkill { src: b, skill: 3 });
            assert_eq!(bash, g.inner.ex[0].stun > 0.);
            stuns += bash as usize;
        }
        assert!((1..100).contains(&stuns));
        g.units[0].hp = 1.;
        g.inner.rng = 1; // the next roll procs the bonus damage
        let seq = g.inner.cue_seq;
        g.neutral_hit(b, 0, 70.);
        assert!(!g.alive(0));
        assert!(!g
            .cues_since(seq)
            .any(|c| matches!(c.cue, Cue::NeutralSkill { skill: 3, .. })));
    }

    #[test]
    fn tharvok_requires_a_reachable_attacker_even_for_spells_and_summons() {
        let at = |d| BOSS_PIT - Vec2::splat(d / 2f32.sqrt());
        for d in [500., 580., 610., 720.] {
            let mut g = quiet(0);
            let b = g.boss_unit().unwrap();
            g.units[0].pos = at(d);
            g.update_sight();
            let hp = g.units[b].hp;
            let hurt = g.inner.ex[b].hurt_at;
            for spell in [false, true] {
                assert_eq!(g.damage(0, b, 100., spell) > 0., d == 500., "{d}");
            }
            if d == 500. {
                advance(&mut g, 3.);
                assert!(g.units[0].hp < g.units[0].max_hp);
            } else {
                assert_eq!(g.units[b].hp, hp);
                assert_eq!(g.inner.ex[b].hurt_at, hurt);
                // told to the attacker alone, never in the feed everyone reads
                assert!(g.inner.events.is_empty());
                assert_eq!(g.inner.pit_blocked[0], g.time);
                assert!(g.inner.pit_blocked[1..].iter().all(|&t| t < 0.));
                assert!(g.neutral_target(b).is_none());
            }
        }
        let mut g = quiet(0);
        let b = g.boss_unit().unwrap();
        g.units[0].pos = at(610.);
        let pet = g.summon(0, at(720.), 500., 20., 10.);
        assert_eq!(g.damage(pet, b, 100., false), 0.);
        g.units[pet].pos = at(150.);
        assert!(g.damage(pet, b, 100., false) > 0.);
        assert!(g.damage(0, b, 100., true) > 0.);
        g.units[pet].hp = 0.;
        assert_eq!(g.damage(0, b, 1e7, false), 0.);
        g.units[1].pos = at(200.);
        g.damage(1, b, 100., false);
        assert!(g.damage(0, b, 100., false) > 0.);
        g.units[1].pos = at(720.);
        let hp = g.units[b].hp;
        for _ in 0..10 {
            assert_eq!(g.damage(0, b, 1e7, true), 0.);
            advance(&mut g, 1.);
        }
        assert!(g.units[b].hp > hp);
        g.units[1].pos = at(200.);
        g.damage(1, b, 100., false);
        g.units[5].pos = at(720.);
        slay(&mut g, 5, b);
        assert_eq!(g.inner.boss.slain[0].1, 1);
    }

    #[test]
    fn tharvok_grows_with_the_clock_and_leashes_to_his_pit() {
        let mut g = quiet(1);
        let b = g.boss_unit().expect("Tharvok stands from the start");
        assert_eq!(g.units[b].max_hp, BOSS_HP.0);
        assert_eq!(g.units[b].kind, Kind::Boss);
        g.time = 600.;
        g.step(1. / 30.);
        let u = &g.units[b];
        assert!(
            (u.max_hp - (BOSS_HP.0 + 10. * BOSS_HP.1)).abs() < 2.,
            "{}",
            u.max_hp
        );
        assert!((u.damage - (BOSS_DAMAGE.0 + 10. * BOSS_DAMAGE.1)).abs() < 0.1);
        assert!((g.boss_armor() - (BOSS_ARMOR.0 + 10. * BOSS_ARMOR.1)).abs() < 0.1);
        // strike him, then back off: he stays in his pit and heals
        g.units[0].level = 10;
        g.recompute(0);
        g.units[0].hp = g.units[0].max_hp;
        g.units[0].pos = nav::grid().nearest_open(BOSS_PIT + vec2(-300., -300.));
        g.update_sight();
        g.inner.ex[0].order = Order::Attack(b, g.units[b].id);
        let mut far = 0f32;
        while g.units[b].hp > g.units[b].max_hp - 300. && g.time < 640. {
            g.step(1. / 30.);
        }
        assert!(g.units[b].hp < g.units[b].max_hp, "never hurt him");
        g.inner.ex[0].order =
            Order::Move(nav::grid().nearest_open(BOSS_PIT + vec2(-1500., -1500.)));
        for _ in 0..(20. * 30.) as usize {
            g.step(1. / 30.);
            far = far.max(g.units[b].pos.distance(BOSS_PIT));
        }
        assert!(far <= BOSS_LEASH + 70., "left the pit: {far:.0}");
        advance(&mut g, 20.);
        assert!(g.units[b].pos.distance(BOSS_PIT) < 20.);
        assert!(g.units[b].hp > 0.99 * g.units[b].max_hp, "never healed");
        // spells bite less on his hide when cast inside the pit
        g.units[0].pos = BOSS_PIT;
        let hp = g.units[b].hp;
        g.damage(0, b, 100., true);
        assert!((hp - g.units[b].hp - 100. * BOSS_SPELL_TAKEN).abs() < 1.);
    }

    #[test]
    fn tharvok_falls_drops_the_ember_and_returns_in_his_window() {
        let mut g = quiet(1);
        let b = g.boss_unit().unwrap();
        let gold: Vec<usize> = (0..10).map(|j| g.units[j].gold).collect();
        g.time = 900.;
        g.units[0].pos = nav::grid().nearest_open(BOSS_PIT + vec2(-200., -200.));
        g.update_sight();
        slay(&mut g, 0, b);
        assert!(g.boss_unit().is_none());
        assert!(cues(&g).contains(&Cue::BossSlain { team: 0, killer: 0 }));
        for j in 0..10 {
            let want = match (g.units[j].team, j) {
                (0, 0) => BOSS_BOUNTY.0 + BOSS_BOUNTY.1,
                (0, _) => BOSS_BOUNTY.0,
                _ => 0,
            };
            assert_eq!(g.units[j].gold - gold[j], want, "hero {j}");
        }
        let wait = g.inner.boss.next - g.time;
        assert!((BOSS_RESPAWN.0..=BOSS_RESPAWN.1).contains(&wait), "{wait}");
        // both teams hear he fell
        assert_eq!(g.boss_known(0), (false, g.time));
        assert_eq!(g.boss_known(1), (false, g.time));
        assert!(g.inner.events.iter().any(|l| l.1.contains("slew Tharvok")));
        // one Ember, no Pearl on the first kill
        assert_eq!(g.inner.drops.len(), 1);
        let ember = g.inner.drops[0];
        assert_eq!(ember.item, TIDE_EMBER);
        // pick it up by walking to it
        g.inner.ex[0].order = Order::Pick(ember.id);
        advance(&mut g, 3.);
        assert!(g.inner.drops.is_empty(), "never picked it up");
        assert!(g.inner.ex[0].ember > g.time);
        // he rises again inside his window, as strong as the clock says
        while g.boss_unit().is_none() && g.time < 900. + BOSS_RESPAWN.1 + 1. {
            g.step(0.25);
        }
        let b2 = g.boss_unit().expect("never rose again");
        assert!(g.time >= 900. + BOSS_RESPAWN.0);
        assert!(g.units[b2].max_hp > BOSS_HP.0 + 20. * BOSS_HP.1);
        // the second kill also drops a Deep Pearl
        g.units[5].pos = BOSS_PIT;
        slay(&mut g, 5, b2);
        let items: Vec<usize> = g.inner.drops.iter().map(|d| d.item).collect();
        assert_eq!(items, vec![TIDE_EMBER, DEEP_PEARL]);
        // the waits differ from seed to seed, all inside the window
        let waits: Vec<f32> = (0..6)
            .map(|s| {
                let mut g = Game::with_seed(0, 100 + s);
                let b = g.boss_unit().unwrap();
                g.units[0].pos = BOSS_PIT;
                slay(&mut g, 0, b);
                g.inner.boss.next - g.time
            })
            .collect();
        assert!(waits
            .iter()
            .all(|w| (BOSS_RESPAWN.0..=BOSS_RESPAWN.1).contains(w)));
        assert!(
            waits.iter().any(|&w| (w - waits[0]).abs() > 1.),
            "{waits:?}"
        );
    }

    #[test]
    fn second_kill_relic_markers_have_separate_visible_pick_targets() {
        let mut g = quiet(0);
        for s in STRUCT0..FIRST_MINION {
            g.units[s].hp = 0.;
        }
        g.inner.boss.slain.push((0., 1));
        let b = g.boss_unit().unwrap();
        g.units[0].pos = BOSS_PIT;
        slay(&mut g, 0, b);
        g.update_sight();
        let drops: Vec<_> = g.visible_drops(0).copied().collect();
        assert_eq!(drops.len(), 2);
        assert!(drops[0].pos.distance(drops[1].pos) > 50.);
        for (item, d) in drops.iter().enumerate() {
            assert_eq!(g.drop_at(0, d.pos).unwrap().item, item);
            g.order(d.pos, false);
            assert_eq!(g.inner.ex[0].order, Order::Pick(d.id));
        }
        g.units[0].pos = fountain(0);
        g.update_sight();
        assert_eq!(g.visible_drops(0).count(), 0);
        assert!(g.drop_at(0, drops[0].pos).is_none());
        g.units[0].pos = BOSS_PIT;
        g.update_sight();
        g.time = drops[0].fade;
        assert_eq!(g.visible_drops(0).next().unwrap().item, DEEP_PEARL);
        g.time = drops[1].fade;
        assert_eq!(g.visible_drops(0).count(), 0);
    }

    #[test]
    fn ember_locks_remote_trade_and_buyback_until_the_one_free_revive() {
        for i in [0, 1] {
            let mut g = quiet(0);
            g.units[i].pos = ARENA;
            g.units[i].gold = 5000;
            g.units[i].items[0] = 1;
            g.inner.ex[i].ember = EMBER_LIFE;
            slay(&mut g, 5, i);
            for delay in [0., 4.9] {
                advance(&mut g, delay);
                let gold = g.units[i].gold;
                let items = g.units[i].items;
                assert!(g.ember_reviving(i) && !g.alive(i));
                // no fountain shop from the grave while the Ember waits: nothing
                // sells, and a purchase waits in the stash as one away from a shop
                // does (the courier brings it)
                assert!(!g.can_shop(i) && !g.can_buyback(i) && g.shops_in_reach(i) == 0);
                if i == 0 {
                    let stashed = g.inner.purse[0].stash[0];
                    assert!(!g.buyback() && !g.sell(0) && g.buy(0));
                    assert_eq!(g.inner.purse[0].stash[0], stashed + 1);
                    assert_eq!(g.units[0].gold, gold - SHOP[0].2);
                } else {
                    g.bot_dead(i);
                    assert!(!g.buyback_by(i));
                }
                assert_eq!(g.units[i].items, items, "something reached the bag");
            }
            advance(&mut g, 0.2);
            assert!(g.alive(i) && !g.ember_reviving(i));
            assert_eq!(g.inner.ex[i].buyback_at, 0.);
            assert_eq!(g.inner.buybacks[i], 0);
            assert_eq!(
                cues(&g)
                    .iter()
                    .filter(|&&c| c == Cue::EmberRevive { unit: i })
                    .count(),
                1
            );
            slay(&mut g, 5, i);
            g.units[i].gold = 5000;
            assert!(g.can_shop(i) && g.buyback_by(i));
            assert_eq!(g.units[i].pos, fountain(0));
        }
        let mut g = quiet(0);
        g.units[0].pos = fountain(0);
        g.units[0].gold = 5000;
        g.inner.ex[0].ember = EMBER_LIFE;
        slay(&mut g, 5, 0);
        assert!(g.buy(0) && g.sell(0) && !g.buyback());
    }

    #[test]
    fn the_tide_ember_revives_once_where_its_holder_fell_then_fades_unused() {
        let mut g = quiet(1);
        g.inner.ex[0].ember = g.time + EMBER_LIFE;
        g.units[0].pos = at(1500., 1600.);
        let spot = g.units[0].pos;
        let score = g.score;
        g.inner.ex[5].stun = 0.;
        slay(&mut g, 5, 0);
        assert!(g.units[0].hp <= 0.);
        assert_eq!(g.inner.ex[0].ember, 0., "the Ember is spent");
        assert_eq!(g.score, score, "a saved hero is no kill");
        assert!(cues(&g)
            .iter()
            .any(|c| matches!(c, Cue::EmberSave { unit: 0, .. })));
        assert!(!cues(&g)
            .iter()
            .any(|c| matches!(c, Cue::Death { unit: 0, .. })));
        g.inner.ex[5].stun = 1e6;
        advance(&mut g, EMBER_REVIVE - 0.3);
        assert!(g.units[0].hp <= 0., "rose early");
        advance(&mut g, 0.6);
        assert!(g.units[0].hp >= g.units[0].max_hp * 0.99, "never rose");
        assert!(
            g.units[0].pos.distance(spot) < 40.,
            "rose away from where it fell"
        );
        assert!(cues(&g).contains(&Cue::EmberRevive { unit: 0 }));
        // only once: the next death is a death
        slay(&mut g, 5, 0);
        assert_eq!(g.score[1], score[1] + 1);
        // an unused Ember fades
        let mut g = quiet(1);
        g.inner.ex[0].ember = g.time + 10.;
        advance(&mut g, 10.5);
        assert_eq!(g.inner.ex[0].ember, 0.);
        assert!(cues(&g).contains(&Cue::EmberFade { unit: 0 }));
        // a dropped one on the ground too
        let mut g = quiet(1);
        g.drop_item(TIDE_EMBER, at(1700., 1600.), g.time + 5.);
        advance(&mut g, 5.5);
        assert!(g.inner.drops.is_empty());
    }

    #[test]
    fn deep_pearl_uses_the_shared_item_lockout() {
        for disable in 0..4 {
            let mut g = quiet(0);
            g.inner.ex[0].pearls = 1;
            let e = &mut g.inner.ex[0];
            match disable {
                0 => e.stun = 2.,
                1 => e.hex = 2.,
                2 => e.knock_t = 2.,
                _ => e.aloft = 2.,
            }
            assert!(!g.pearl_ready(0), "disable {disable}");
            assert!(!g.use_pearl(), "disable {disable}");
            assert_eq!(g.inner.ex[0].pearls, 1, "disable {disable}");
        }
        let mut g = quiet(0);
        g.inner.ex[0].pearls = 1;
        g.inner.ex[0].silence = 2.;
        assert!(g.use_pearl(), "silence does not disable items");
    }

    #[test]
    fn a_deep_pearl_heals_over_five_seconds_unless_struck() {
        let mut g = quiet(1);
        g.inner.ex[0].pearls = 2;
        g.units[0].hp = 0.2 * g.units[0].max_hp;
        assert!(g.use_pearl());
        assert_eq!(g.inner.ex[0].pearls, 1);
        advance(&mut g, PEARL_TIME / 2.);
        let hp = g.units[0].hp / g.units[0].max_hp;
        assert!((0.6..0.8).contains(&hp), "{hp}");
        advance(&mut g, PEARL_TIME / 2. + 0.2);
        assert!(g.units[0].hp >= 0.999 * g.units[0].max_hp);
        // the second one, broken by a blow
        g.units[0].hp = 0.2 * g.units[0].max_hp;
        assert!(g.use_pearl());
        advance(&mut g, 1.);
        g.damage(5, 0, 10., false);
        let hp = g.units[0].hp;
        advance(&mut g, 2.);
        assert!(
            g.units[0].hp < hp + 0.05 * g.units[0].max_hp,
            "kept healing"
        );
        assert!(cues(&g).contains(&Cue::PearlBreak { unit: 0 }));
        assert!(!g.use_pearl(), "none left");
    }

    // ------------------------------------------------------------ 2015 homage: disables

    /// Unit `j` at `p`, awake (the lab freezes bots with a long stun) but thinking
    /// nothing of its own.
    fn wake(g: &mut Game, j: usize, p: Vec2) {
        g.units[j].pos = p;
        g.inner.ex[j].stun = 0.;
        g.inner.ex[j].ai_t = 1e6;
        g.update_sight();
    }

    #[test]
    fn taunt_forces_attacks_on_the_taunter_and_blocks_casts_orders_and_items() {
        let (mut g, e) = lab(2);
        let p = g.units[0].pos;
        wake(&mut g, e, p + vec2(250., 0.));
        g.units[0].items[WAYGLASS] = 1;
        g.taunt(0, e, 2.);
        assert!(g.taunted(0));
        assert!(!g.cast(0, g.units[e].pos), "cast while taunted");
        assert!(
            !g.use_item_by(0, 1, p + vec2(-500., 0.)),
            "item while taunted"
        );
        g.order(p + vec2(-600., 0.), false);
        g.order_ground(p + vec2(-600., 0.), false);
        g.walk_home();
        let tag = g.tag(e);
        assert!(matches!(g.inner.ex[0].order, Order::Attack(a, b) if (a, b) == tag));
        let hp = g.units[e].hp;
        steps(&mut g, 1.5);
        assert!(g.units[e].hp < hp, "the taunted hero never hit its taunter");
        assert!(g.units[0].pos.x >= p.x - 1., "walked away while taunted");
        // the taunt lapses: orders and casts work again
        steps(&mut g, 0.7);
        assert!(!g.taunted(0));
        assert!(cast_now!(g, 0, g.units[e].pos));
        // the taunter falls: the taunt ends at once
        let (mut g, e) = lab(2);
        let p = g.units[0].pos;
        wake(&mut g, e, p + vec2(250., 0.));
        g.taunt(0, e, 5.);
        g.execute(1, e);
        steps(&mut g, 0.1);
        assert!(!g.taunted(0) && g.inner.ex[0].taunt_sec == 0.);
        // structures, wards, couriers and Tharvok are immune
        for k in [Kind::Tower, Kind::Core, Kind::Courier, Kind::Boss] {
            if let Some(j) = (0..g.units.len()).find(|&j| g.units[j].kind == k && g.alive(j)) {
                g.taunt(j, 0, 3.);
                assert_eq!(g.inner.ex[j].taunt_sec, 0., "{k:?} was taunted");
            }
        }
    }

    #[test]
    fn berserkers_call_taunts_every_enemy_in_reach_and_hardens_him() {
        let (mut g, e) = lab(7);
        let p = g.units[0].pos;
        wake(&mut g, e, p + vec2(200., 0.));
        wake(&mut g, 6, p + vec2(0., CALL_RADIUS + 200.));
        assert!(cast_now!(g, 2, p));
        assert!(g.taunted(e) && g.inner.ex[e].taunt_target == Some(g.tag(0)));
        assert!(!g.taunted(6), "a foe out of reach was taunted");
        assert!(g.inner.ex[0].armor_t > 1. && g.inner.ex[0].armor >= 12.);
        let hp = g.units[0].hp;
        steps(&mut g, 1.5);
        assert!(g.units[0].hp < hp, "the taunted foe never swung at Mogrul");
    }

    #[test]
    fn stun_hex_taunt_and_silence_each_cancel_a_cast_point_for_free() {
        for how in ["stun", "hex", "taunt", "silence"] {
            let (mut g, e) = lab(5); // Embra: Dragonfire, 0.3 s
            g.units[0].max_mana = g.units[0].mana;
            let mana = g.units[0].mana;
            assert!(g.cast(0, g.units[e].pos));
            match how {
                "stun" => g.stun(0, 0.5),
                "hex" => g.hex(0, 0.5, 0.5),
                "taunt" => {
                    let q = g.units[e].pos;
                    wake(&mut g, e, q);
                    g.taunt(0, e, 0.5)
                }
                _ => g.silence(0, 0.5),
            }
            steps(&mut g, 0.4);
            assert!(g.cast_phase(0).is_none(), "{how}: still casting");
            assert_eq!(g.units[0].mana, mana, "{how}: mana spent");
            assert_eq!(g.units[0].cd[0], 0., "{how}: cooldown spent");
            assert!(g.inner.missiles.is_empty(), "{how}: the fireball flew");
        }
    }

    #[test]
    fn hex_blocks_attacks_casts_and_items() {
        let (mut g, e) = lab(0);
        g.units[0].items[WAYGLASS] = 1;
        g.hex(0, 1.5, 0.5);
        assert!(g.inner.ex[0].hex > 0. && g.inner.ex[0].silence > 0.);
        assert!(!cast_now!(g, 0, g.units[e].pos), "cast while hexed");
        assert!(!g.use_item_by(0, 1, g.units[0].pos + vec2(-400., 0.)));
        let hp = g.units[e].hp;
        g.order(g.units[e].pos, false);
        steps(&mut g, 1.2);
        assert!(g.units[e].hp >= hp, "attacked while hexed");
        // Tharvok and structures shrug it off
        for k in [Kind::Tower, Kind::Boss] {
            if let Some(j) = (0..g.units.len()).find(|&j| g.units[j].kind == k && g.alive(j)) {
                g.hex(j, 3., 0.5);
                assert_eq!(g.inner.ex[j].hex, 0., "{k:?} was hexed");
            }
        }
    }

    #[test]
    fn shackleshot_binds_the_next_enemy_behind_its_victim() {
        let (mut g, e) = lab(0);
        let p = g.units[0].pos;
        wake(&mut g, e, p + vec2(300., 0.));
        wake(&mut g, 6, p + vec2(300. + SHACKLE_REACH - 60., 0.));
        wake(&mut g, 7, p + vec2(300., SHACKLE_REACH - 60.));
        assert!(cast_now!(g, 0, g.units[e].pos));
        assert!(g.inner.ex[e].stun > 0.9, "the victim was not stunned");
        assert!(g.inner.ex[6].stun > 0.9, "the enemy behind was not bound");
        assert_eq!(g.inner.ex[7].stun, 0., "an enemy off the line was bound");
    }

    #[test]
    fn storm_hammer_stuns_round_the_struck_enemy() {
        let (mut g, e) = lab(1);
        let p = g.units[0].pos;
        wake(&mut g, e, p + vec2(400., 0.));
        wake(&mut g, 6, p + vec2(400., STORM_RADIUS - 60.));
        wake(&mut g, 7, p + vec2(400., STORM_RADIUS + 200.));
        let hp = g.units[e].hp;
        assert!(cast_now!(g, 2, g.units[e].pos));
        steps(&mut g, 0.6);
        assert!(g.units[e].hp < hp);
        assert!(g.inner.ex[e].stun > 0. && g.inner.ex[6].stun > 0.);
        assert_eq!(g.inner.ex[7].stun, 0., "stunned beyond the radius");
    }

    #[test]
    fn frostbite_roots_and_hurts_while_it_holds() {
        let (mut g, e) = lab(2);
        let p = g.units[0].pos;
        wake(&mut g, e, p + vec2(300., 0.));
        let hp = g.units[e].hp;
        assert!(cast_now!(g, 2, g.units[e].pos));
        assert!(g.inner.ex[e].root > 1.);
        assert_eq!(g.inner.ex[e].stun, 0.);
        steps(&mut g, 1.);
        assert!(g.units[e].hp < hp, "no frost damage");
    }

    #[test]
    fn light_strike_array_stuns_only_after_its_delay() {
        let (mut g, e) = lab(5);
        let p = g.units[0].pos;
        wake(&mut g, e, p + vec2(400., 0.));
        assert!(cast_now!(g, 2, g.units[e].pos));
        assert_eq!(g.inner.ex[e].stun, 0., "stunned before the pillar rose");
        steps(&mut g, 0.6);
        assert!(g.inner.ex[e].stun > 0.5, "the pillar never stunned");
    }

    #[test]
    fn culling_blade_executes_below_the_threshold_but_not_through_a_grave() {
        // below the threshold: dead outright
        let (mut g, e) = lab(7);
        g.units[e].hp = 200.;
        g.inner.ex[e].shield = 500.;
        g.inner.ex[e].shield_t = 5.;
        assert!(cast_now!(g, 3, g.units[e].pos));
        assert!(!g.alive(e), "not executed");
        // above it: the blade's damage only
        let (mut g, e) = lab(7);
        g.units[e].hp = 1000.;
        assert!(cast_now!(g, 3, g.units[e].pos));
        assert!(g.alive(e) && g.units[e].hp < 1000.);
        // a Hallowed Grave holds: hurt, never below 1
        let (mut g, e) = lab(7);
        g.units[e].hp = 200.;
        g.inner.ex[e].grave = 3.;
        assert!(cast_now!(g, 3, g.units[e].pos));
        assert!(g.alive(e) && g.units[e].hp >= 1.);
    }

    #[test]
    fn hallowed_grave_keeps_an_ally_at_one_health_until_it_ends() {
        let (mut g, e) = lab(13);
        let p = g.units[0].pos;
        assert!(cast_now!(g, 2, p));
        assert!(g.inner.ex[0].grave > 2.);
        g.damage(e, 0, 1e5, true);
        assert!(g.alive(0) && g.units[0].hp >= 1.);
        steps(&mut g, 3.);
        g.damage(e, 0, 1e5, true);
        assert!(!g.alive(0), "the grave outlasted itself");
    }

    #[test]
    fn earth_spike_stuns_everything_on_its_line() {
        let (mut g, e) = lab(8);
        let p = g.units[0].pos;
        wake(&mut g, e, p + vec2(300., 0.));
        wake(&mut g, 6, p + vec2(650., 0.));
        wake(&mut g, 7, p + vec2(300., 300.));
        assert!(cast_now!(g, 2, g.units[e].pos));
        assert!(g.inner.ex[e].stun > 0.9 && g.inner.ex[6].stun > 0.9);
        assert_eq!(g.inner.ex[7].stun, 0., "stunned off the line");
    }

    #[test]
    fn shrapnel_peppers_a_far_area_and_slows() {
        let (mut g, e) = lab(9);
        let p = g.units[0].pos;
        wake(&mut g, e, p + vec2(1200., 0.));
        g.inner.ex[e].dusted = 10.;
        let hp = g.units[e].hp;
        assert!(cast_now!(g, 2, g.units[e].pos));
        steps(&mut g, 1.5);
        assert!(g.units[e].hp < hp, "no shrapnel damage at 1200");
        assert!(g.inner.ex[e].slow > 0. && g.inner.ex[e].slow_pct >= 0.15);
    }

    #[test]
    fn magic_missile_flies_then_stuns() {
        let (mut g, e) = lab(10);
        let p = g.units[0].pos;
        wake(&mut g, e, p + vec2(450., 0.));
        let hp = g.units[e].hp;
        assert!(cast_now!(g, 0, g.units[e].pos));
        steps(&mut g, 0.6);
        assert!(g.units[e].hp < hp && g.inner.ex[e].stun > 0.5);
    }

    #[test]
    fn nether_swap_trades_places_with_an_enemy_hero_only() {
        let (mut g, e) = lab(10);
        let p = g.units[0].pos;
        let q = p + vec2(600., 0.);
        wake(&mut g, e, q);
        assert!(
            !cast_now!(g, 3, p + vec2(0., 600.)),
            "swapped with empty ground"
        );
        assert!(cast_now!(g, 3, q));
        assert!(g.units[0].pos.distance(q) < 40., "she did not arrive");
        assert!(g.units[e].pos.distance(p) < 40., "the foe did not go back");
        assert!(g.inner.ex[e].stun > 0.5, "no daze");
        // a creep is not a hero: no swap
        let (mut g, e) = lab(10);
        let p = g.units[0].pos;
        g.units[e].pos = p + vec2(0., 2000.);
        let c = creep(&mut g, 1, Kind::Melee, p + vec2(400., 0.));
        g.update_sight();
        assert!(!cast_now!(g, 3, g.units[c].pos));
    }

    #[test]
    fn press_the_attack_sheds_snares_and_hastes() {
        let (mut g, _) = lab(11);
        let p = g.units[0].pos;
        g.root(0, 2.);
        g.slow(0, 2., 0.4);
        g.units[0].hp = 0.5 * g.units[0].max_hp;
        let hp = g.units[0].hp;
        assert!(cast_now!(g, 1, p));
        let e = &g.inner.ex[0];
        assert_eq!((e.root, e.slow), (0., 0.));
        assert!(e.haste > 0. && g.units[0].hp > hp);
    }

    #[test]
    fn duel_locks_both_heroes_and_a_win_whets_the_glaive() {
        let (mut g, e) = lab(11);
        g.inner.ex[0].ranks = [1, 1, 1, 1];
        let p = g.units[0].pos;
        wake(&mut g, e, p + vec2(150., 0.));
        assert!(cast_now!(g, 3, g.units[e].pos));
        assert!(g.taunted(0) && g.taunted(e));
        assert_eq!(g.inner.ex[0].taunt_target, Some(g.tag(e)));
        assert_eq!(g.inner.ex[e].taunt_target, Some(g.tag(0)));
        // he fells it inside the duel: notches and freedom at once
        let edge = g.inner.ex[0].edge;
        g.units[e].hp = 1.;
        let mut won = false;
        for _ in 0..90 {
            g.step(1. / 30.);
            if !g.alive(e) {
                won = true;
                break;
            }
        }
        assert!(won, "the duel never ended in a kill");
        assert!(g.inner.ex[0].edge >= edge + DUEL_NOTCHES, "no duel notches");
        assert!(!g.taunted(0) && g.inner.ex[0].taunt_sec == 0.);
    }

    #[test]
    fn mobility_is_two_enemy_targeted_engagers_and_never_ground() {
        let mut heroes = Vec::new();
        for h in 0..HEROES.len() {
            for s in 0..4 {
                if is_mobility(h, s) {
                    assert!(
                        is_unit_target(h, s),
                        "{} {} moves onto ground",
                        HEROES[h],
                        SPELLS[h][s].0
                    );
                    if !heroes.contains(&h) {
                        heroes.push(h);
                    }
                }
                assert!(
                    crate::kit::ABILITIES[h][s].aim != crate::kit::Aim::Dash,
                    "{} {} is a dash",
                    HEROES[h],
                    SPELLS[h][s].0
                );
            }
        }
        assert!(heroes.len() <= MOBILITY_CAP, "movers: {heroes:?}");
        assert_eq!(SPELLS[4][0].0, "Phantom Strike");
        assert_eq!(SPELLS[10][3].0, "Nether Swap");
        // Phantom Strike: refused on empty ground (no cost), lands beside an enemy unit
        let (mut g, _) = lab(4);
        let p = g.units[0].pos;
        assert!(!g.cast(0, p + vec2(-500., 300.)));
        assert_eq!(g.units[0].cd[0], 0.);
        let c = creep(&mut g, 1, Kind::Melee, p + vec2(450., 0.));
        g.update_sight();
        assert!(cast_now!(g, 0, g.units[c].pos));
        assert!(g.units[0].pos.distance(g.units[c].pos) < 120.);
    }

    #[test]
    fn hero_slugs_key_every_asset_and_never_show() {
        use crate::contract::{FIRST_NAMED_KEY, HERO_SLUGS, TITLES};
        assert_eq!(HERO_SLUGS.len(), HEROES.len());
        assert_eq!(TITLES.len(), HEROES.len());
        for (h, slug) in HERO_SLUGS.iter().enumerate() {
            assert!(slug.chars().all(|c| c.is_ascii_lowercase()), "{slug}");
            assert_eq!(
                HERO_SLUGS.iter().filter(|s| *s == slug).count(),
                1,
                "{slug} twice"
            );
            // the heroes made after the renames (Bramgar, Vespera) carry their own
            // name as their key
            if h < FIRST_NAMED_KEY {
                assert_ne!(
                    HEROES[h].to_lowercase(),
                    *slug,
                    "{} shows its asset key",
                    HEROES[h]
                );
            } else {
                assert_eq!(HEROES[h].to_lowercase(), *slug);
            }
            assert!(TITLES[h].starts_with("the "), "{}", TITLES[h]);
            let root = env!("CARGO_MANIFEST_DIR");
            // Bramgar and Vespera borrow the druid's and the hexer's voices
            // (`sound::VOICE`, the Godot client's `Sfx.VOICES`)
            let voice = if h < FIRST_NAMED_KEY {
                slug
            } else {
                ["thorne", "morwen"][h - FIRST_NAMED_KEY]
            };
            for f in [
                format!("assets/art/{slug}.jpg"),
                format!("assets/icons/spells/{slug}.png"),
                format!("assets/sfx/voice/{voice}/spawn1.ogg"),
            ] {
                assert!(
                    std::path::Path::new(root).join(&f).exists(),
                    "{} has no {f}",
                    HEROES[h]
                );
            }
        }
        // none of the old names is a display name any more
        for (h, name) in HEROES.iter().enumerate() {
            assert!(
                !HERO_SLUGS[..FIRST_NAMED_KEY]
                    .iter()
                    .any(|s| name.to_lowercase() == *s),
                "hero {h} still shows an old name"
            );
        }
    }

    #[test]
    fn wave1_windra_qwe_reorder_is_consistent() {
        assert_eq!(SPELLS[0][0].0, "Shackleshot");
        assert_eq!(SPELLS[0][1].0, "Powershot");
        assert_eq!(SPELLS[0][2].0, "Windrun");
        assert!(is_unit_target(0, 0));
        assert!(!is_unit_target(0, 1));
        assert_eq!(Game::target_rule(0, 0).0, 750.);
        assert_eq!(CAST_POINT[0], [0.15, 0.3, 0.1, 0.35]);
        assert_eq!(crate::kit::ABILITIES[0][0].aim, crate::kit::Aim::Unit);
        assert_eq!(crate::kit::ABILITIES[0][1].aim, crate::kit::Aim::Line);
        assert_eq!(crate::kit::ABILITIES[0][2].aim, crate::kit::Aim::SelfCast);
    }

    #[test]
    fn wave1_aura_items_buff_allies_and_structures_without_stacking() {
        let mut g = quiet(0);
        let p = g.units[0].pos;
        g.units[1].pos = p + vec2(200., 0.);
        g.units[5].pos = p + vec2(-200., 0.);
        for k in [OATHBLOOD_OFFERING, SOVEREIGN_CUIRASS, EMBERVEIL_CLOAK] {
            g.units[0].items[k] = 1;
            g.units[1].items[k] = 1;
        }
        let allied_tower = tower_index(0, 1, 0);
        let enemy_tower = tower_index(1, 1, 0);
        g.units[allied_tower].pos = p + vec2(0., 300.);
        g.units[enemy_tower].pos = p + vec2(0., -300.);
        let base_damage = g.units[1].damage;
        let allied_armor = g.armor(allied_tower);
        let enemy_armor = g.armor(enemy_tower);
        g.recompute(0);
        g.recompute(1);
        g.update_auras();
        assert!((g.attack_damage(1) - base_damage * 1.18).abs() < 1e-3);
        let a = g.inner.ex[1].aura;
        assert_eq!(a.ally_lifesteal, 0.15);
        assert_eq!(a.ally_mana_regen, 2.);
        assert_eq!(a.ally_hp_regen, 4.);
        assert_eq!(a.ally_armor, 5.);
        assert_eq!(a.ally_attack_speed, 0.25);
        assert_eq!(a.ally_spell_resist, 0.15);
        assert_eq!(g.inner.ex[5].aura.enemy_armor, 5.);
        assert_eq!(g.armor(allied_tower), allied_armor + 5.);
        assert_eq!(g.armor(enemy_tower), enemy_armor - 5.);
        let hp = g.units[1].hp;
        g.damage(5, 1, 100., true);
        let resisted = hp - g.units[1].hp;
        g.inner.ex[1].aura = Aura::NONE;
        g.units[1].hp = hp;
        g.damage(5, 1, 100., true);
        let plain = hp - g.units[1].hp;
        assert!((resisted / plain - 0.85).abs() < 1e-3);
        assert!(g.aura_carrier(0, OATHBLOOD_OFFERING));
        assert!(g.aura_carrier(1, SOVEREIGN_CUIRASS));
    }

    #[test]
    fn wave1_blink_dagger_disjoints_and_locks_only_on_enemy_hero_damage() {
        let (mut g, e) = duel(0);
        // the enemy hero hurts the player only when the test says so
        g.inner.ex[e].stun = 1e6;
        g.units[0].items[BLINK_DAGGER] = 1;
        g.recompute(0);
        let shooter_pos = g.units[0].pos + vec2(300., 0.);
        let shooter = creep(&mut g, 1, Kind::Ranged, shooter_pos);
        g.attack_on(shooter, 0);
        g.release(shooter, 0);
        assert!(!g.inner.projectiles.is_empty());
        let from = g.units[0].pos;
        let slot = active_slot(BLINK_DAGGER).unwrap();
        assert!(g.use_item_by(0, slot, from + vec2(2000., 0.)));
        assert!(g.inner.projectiles.is_empty());
        assert!(g.units[0].pos.distance(from) <= BLINK_RANGE + 40.);
        g.inner.ex[0].item_cd[slot] = 0.;
        let creep_pos = g.units[0].pos + vec2(100., 0.);
        let c = creep(&mut g, 1, Kind::Melee, creep_pos);
        g.damage(c, 0, 10., false);
        assert_eq!(g.inner.ex[0].blink_lock, 0.);
        g.damage(e, 0, 10., false);
        assert!(g.inner.ex[0].blink_lock > 2.9);
        assert!(!g.item_ready(0, slot));
        steps(&mut g, BLINK_LOCK + 0.1);
        assert!(g.item_ready(0, slot));
    }

    #[test]
    fn bots_use_blink_dagger_to_initiate_on_enemies() {
        let (mut g, slot) = using(3, BLINK_DAGGER);
        let from = g.units[0].pos;
        let enemy = 5;
        g.units[enemy].pos = from + vec2(800., 0.);
        let reach = g.units[0].range + 150.;
        assert!(from.distance(g.units[enemy].pos) > reach);
        g.ai_blink_at(0, enemy, 1.5);
        assert!(g.units[0].pos.distance(g.units[enemy].pos) <= reach);
        assert!(g.units[0].pos.distance(from) > 400.);
        assert_eq!(g.inner.ex[0].item_cd[slot], ITEM_COOLDOWN[slot]);
        assert_eq!(g.inner.item_uses[slot], 1);
    }

    #[test]
    fn bots_use_blink_dagger_to_escape_when_damage_allows() {
        let (mut g, slot) = using(0, BLINK_DAGGER);
        let from = g.units[0].pos;
        let chaser = 5;
        g.units[0].hp = 0.2 * g.units[0].max_hp;
        g.units[chaser].pos = from + vec2(250., 0.);
        let chaser_pos = g.units[chaser].pos;
        let before = from.distance(chaser_pos);
        g.inner.ex[0].blink_lock = BLINK_LOCK;
        g.ai_escape(0, chaser);
        assert_eq!(g.units[0].pos, from, "damage-locked Blink still fired");
        assert_eq!(g.inner.ex[0].item_cd[slot], 0.);

        g.inner.ex[0].blink_lock = 0.;
        g.ai_escape(0, chaser);
        assert!(g.units[0].pos.distance(chaser_pos) > before + 150.);
        assert_eq!(g.inner.ex[0].item_cd[slot], ITEM_COOLDOWN[slot]);
        assert_eq!(g.inner.item_uses[slot], 1);
    }

    #[test]
    fn wave1_backpack_tp_and_zone_moves_preserve_stats_and_ledger() {
        let mut g = quiet(0);
        g.units[0].pos = fountain(0);
        g.units[0].gold = 50_000;
        for k in [
            EMBER_BLADE,
            BASTION_PLATE,
            FOCUS_PRISM,
            THIRST_FANG,
            ASTRAL_ORB,
            CAIRN_BELT,
        ] {
            assert!(g.buy(k));
        }
        assert!(g.buy(DUSKHIDE_VEST));
        assert_eq!(g.purse(0).backpack_pool[DUSKHIDE_VEST], 1);
        assert_eq!(g.effective_items(0)[DUSKHIDE_VEST], 0);
        g.units[0].pos = ARENA;
        assert!(g.move_item_slot(1, 0, 0, 0));
        assert_eq!(g.purse(0).backpack_cd[0], BACKPACK_CD);
        assert_eq!(g.effective_items(0)[DUSKHIDE_VEST], 0);
        assert_eq!(g.purse(0).backpack_pool[EMBER_BLADE], 1);
        steps(&mut g, BACKPACK_CD + 0.1);
        assert_eq!(g.effective_items(0)[DUSKHIDE_VEST], 1);
        g.units[0].pos = fountain(0);
        g.inner.purse[0].stash[SWIFT_BOOTS] = 1;
        g.sync_slots(0);
        assert!(g.move_item_slot(2, 0, 1, 0));
        assert_eq!(g.purse(0).backpack_pool[SWIFT_BOOTS], 1);
        assert!(g.move_item_slot(1, 0, 0, 1));
        assert_eq!(g.purse(0).backpack_cd[1], 0.);
        for k in [PENUMBRA_SILK, GALEFEATHER_SASH, SUNFORGED_CORE] {
            g.inner.purse[0].backpack_pool[k] = 1;
        }
        for k in [
            WRAITHSILK_CLOAK,
            HORIZON_GLAIVE,
            DAWNSPLITTER,
            STONEFALL_MAUL,
            ARCFLARE_WAND,
            WYRDWOOD_STAFF,
        ] {
            g.inner.purse[0].stash[k] = 1;
        }
        let before = g.worth(0) + g.units[0].gold;
        assert!(g.buy(LODESTAR));
        assert_eq!(g.purse(0).tp_scrolls, 1);
        assert_eq!(g.worth(0) + g.units[0].gold, before);
        assert!(g.sell_backpack(PENUMBRA_SILK));
    }

    #[test]
    fn wave1_three_tower_layout_and_protection_match_the_lane_plan() {
        let g = Game::with_seed(0, 5);
        assert_eq!(FIRST_MINION, 30);
        assert_eq!(TOWER_HP, [2800., 4000., 5600.]);
        for team in 0..2 {
            for lane in 0..3 {
                for tier in 0..TOWERS_PER_LANE {
                    let s = tower_index(team, lane, tier);
                    assert_eq!(g.units[s].pos, tower_pos(team, lane, tier));
                    assert_eq!(g.units[s].max_hp, TOWER_HP[tier]);
                }
                assert!(!g.invulnerable(tower_index(team, lane, 0)));
                assert!(g.invulnerable(tower_index(team, lane, 1)));
                assert!(g.invulnerable(tower_index(team, lane, 2)));
            }
            assert_eq!(core_index(team), STRUCT0 + team * 10 + 9);
            assert!(g.invulnerable(core_index(team)));
            assert_eq!(
                tower_pos(team, 1, 0),
                lane_pt(team, 1, 0).lerp(lane_pt(team, 1, 2), 0.77)
            );
            assert_eq!(
                tower_pos(team, 1, 1),
                lane_pt(team, 1, 0).lerp(lane_pt(team, 1, 2), 0.52)
            );
            assert_eq!(
                tower_pos(team, 1, 2),
                lane_pt(team, 1, 0).lerp(lane_pt(team, 1, 2), 0.26)
            );
            for lane in [0, 2] {
                assert_eq!(
                    tower_pos(team, lane, 0),
                    lane_pt(team, lane, 1).lerp(lane_pt(team, lane, 2), 0.60)
                );
                assert_eq!(tower_pos(team, lane, 1), lane_pt(team, lane, 1));
                assert_eq!(
                    tower_pos(team, lane, 2),
                    lane_pt(team, lane, 0).lerp(lane_pt(team, lane, 1), 0.50)
                );
            }
        }
        let mut g = quiet(0);
        g.units[tower_index(0, 1, 0)].hp = 0.;
        assert!(!g.invulnerable(tower_index(0, 1, 1)));
        g.units[tower_index(0, 1, 1)].hp = 0.;
        assert!(!g.invulnerable(tower_index(0, 1, 2)));
        g.units[tower_index(0, 1, 2)].hp = 0.;
        assert!(!g.invulnerable(core_index(0)));
    }

    #[test]
    fn wave1_fortify_protects_multishoots_and_resets_on_t1_fall() {
        let mut g = quiet(0);
        let tower = tower_index(0, 1, 0);
        assert!(g.fortify());
        assert!(!g.fortify());
        assert!(g.invulnerable(tower));
        assert!(g.invulnerable(core_index(0)));
        let tower_pos = g.units[tower].pos;
        let allied_creep = creep(&mut g, 0, Kind::Melee, tower_pos + vec2(100., 0.));
        assert!(g.invulnerable(allied_creep));
        let mut victims = vec![];
        for k in 0..4 {
            let c = creep(
                &mut g,
                1,
                Kind::Melee,
                tower_pos + vec2(150. + 30. * k as f32, 0.),
            );
            g.inner.ex[c].stun = 1e6;
            victims.push(c);
        }
        let seen = g.inner.cue_seq;
        g.release(tower, victims[0]);
        let shots = g
            .cues_since(seen)
            .filter(|c| matches!(c.cue, Cue::AttackRelease { src, .. } if src == tower))
            .count();
        assert_eq!(shots, 4);
        assert!(cues(&g).contains(&Cue::Fortify { team: 0 }));
        steps(&mut g, FORTIFY_DURATION + 0.1);
        assert!(!g.invulnerable(tower));
        assert!(g.inner.fortify_cd[0] > FORTIFY_COOLDOWN - 10.);
        g.units[tower].hp = 0.;
        g.on_death(tower, 5);
        assert_eq!(g.inner.fortify_cd[0], 0.);
        assert!(g.fortify());
    }

    #[test]
    fn bots_fortify_weak_tower_as_enemy_heroes_close_in() {
        let mut g = quiet(0);
        let tower = tower_index(0, 1, 0);
        let at = g.units[tower].pos;
        g.units[tower].hp = 0.39 * g.units[tower].max_hp;
        g.bot_fortify(0);
        assert_eq!(g.inner.fortify_left[0], 0., "fortified without a siege");

        let enemy = 5;
        g.units[enemy].pos = at + vec2(500., 0.);
        g.inner.ex[enemy].order = Order::AttackMove(at);
        g.update_sight();
        g.units[tower].hp = 0.8 * g.units[tower].max_hp;
        g.bot_fortify(0);
        assert_eq!(g.inner.fortify_left[0], 0., "fortified a healthy tower");

        g.units[tower].hp = 0.39 * g.units[tower].max_hp;
        // two players on the team: the key is theirs alone
        g.inner.human_mask = 0b101;
        g.bot_fortify(0);
        assert_eq!(g.inner.fortify_left[0], 0., "spent the players' fortify");
        g.inner.human_mask = 1;
        g.bot_fortify(0);
        assert!(g.inner.fortify_left[0] > 0.);
        assert!(cues(&g).contains(&Cue::Fortify { team: 0 }));
    }

    #[test]
    fn bots_fortify_tower_under_creep_siege() {
        let mut g = quiet(0);
        let tower = tower_index(0, 1, 0);
        let at = g.units[tower].pos;
        g.units[tower].hp = 0.2 * g.units[tower].max_hp;
        for k in 0..2 {
            creep(&mut g, 1, Kind::Melee, at + vec2(150. + 50. * k as f32, 0.));
        }
        g.update_sight();
        g.bot_fortify(0);
        assert_eq!(g.inner.fortify_left[0], 0., "two creeps wasted fortify");

        creep(&mut g, 1, Kind::Melee, at + vec2(250., 0.));
        g.update_sight();
        g.bot_fortify(0);
        assert!(g.inner.fortify_left[0] > 0.);
        assert!(cues(&g).contains(&Cue::Fortify { team: 0 }));
    }

    #[test]
    fn wave1_second_chat_wheel_drives_all_six_calls() {
        assert_eq!(CHAT_CALLS.len(), 12);
        for (k, &label) in CHAT_CALLS.iter().enumerate() {
            assert_eq!(ChatCall::from_index(k).unwrap().label(), label);
        }
        let mut g = Game::with_seed(0, 5);
        g.inner.next_wave = f32::INFINITY;
        for j in 1..5 {
            g.inner.ex[j].stun = 0.;
            g.inner.ex[j].task = Some((Task::Boss, g.time + 30.));
        }
        assert_eq!(g.chat_wheel(ChatCall::SplitFarm, ARENA), Some(4));
        assert!((1..5).all(|j| matches!(
            g.inner.ex[j].task,
            Some((Task::Defend(_) | Task::Jungle(_), _))
        )));
        g.inner.chat_rate[0].clear();
        assert_eq!(g.chat_wheel(ChatCall::HelpMe, ARENA), Some(4));
        assert!((1..5).all(|j| matches!(g.inner.ex[j].task, Some((Task::Rally(_, _), _)))));
        let before = g.inner.ex[1].task;
        g.inner.chat_rate[0].clear();
        assert_eq!(g.chat_wheel(ChatCall::GoodJob, ARENA), Some(4));
        assert_eq!(g.inner.ex[1].task, before);
        assert!(g.chat_log(0).count() >= 2);
        g.inner.chat_rate[0].clear();
        assert!(g.chat_wheel(ChatCall::Missing, ARENA).is_some());
        assert!((1..5).any(|j| g.inner.ex[j].caution_until >= g.time + 11.));
        g.inner.chat_rate[0].clear();
        let pings = g.inner.pings_made[0];
        assert!(g.chat_wheel(ChatCall::OnMyWay, ARENA).is_some());
        assert!(g.inner.pings_made[0] > pings);
        g.inner.chat_rate[0].clear();
        for j in 0..5 {
            g.units[j].gold = 1000;
        }
        assert!(g.chat_wheel(ChatCall::NeedWards, ARENA).is_some());
        assert!((1..5).any(|j| g.owned(j, WATCHLIGHT) > 0
            || matches!(g.inner.ex[j].task, Some((Task::Ward(_), _)))));
    }
}

/// How much of the map Watchlights light up: run with
/// `cargo test --release ward_vision_report -- --ignored --nocapture` after tuning
/// `vision::WARD_SIGHT` or the bots' warding.
#[cfg(test)]
mod ward_vision_report {
    use super::*;
    #[test]
    #[ignore]
    fn ward_vision_report() {
        let mut out = vec![];
        for seed in [7u64, 8, 9] {
            let mut g = Game::with_seed(8, seed);
            g.inner.autopilot = true;
            let n = crate::vision::N;
            let (mut seen, mut samples) = (0usize, 0usize);
            let mut seq = g.inner.cue_seq;
            let (mut fog_deaths, mut deaths) = (0, 0);
            while g.winner.is_none() && g.time < 1200. {
                g.step(0.5);
                if g.time > 300. && (g.time * 2.) as usize % 20 == 0 {
                    samples += 1;
                    seen += (0..n * n)
                        .filter(|&k| g.inner.sight.cell(0, k % n, k / n))
                        .count();
                }
                for c in g.cues_since(seq) {
                    if let Cue::Death { unit, .. } = c.cue {
                        if unit >= FIRST_MINION
                            && g.units[unit].team == 1
                            && g.units[unit].kind != Kind::Ward
                        {
                            deaths += 1;
                            if !g.sees(0, c.pos) {
                                fog_deaths += 1;
                            }
                        }
                    }
                }
                seq = g.inner.cue_seq;
            }
            out.push(format!(
                "seed {seed}: Dawn sees {:.1}% of the map after 5:00; Dusk creep deaths in the fog {fog_deaths}/{deaths}; wards {:?} broken {:?}",
                100. * seen as f32 / (samples * n * n).max(1) as f32,
                g.inner.wards_planted, g.inner.wards_broken
            ));
        }
        for l in out {
            eprintln!("WARDS {l}");
        }
    }
}

#[cfg(test)]
mod regression_tests {
    include!("regression_tests.rs");
}
