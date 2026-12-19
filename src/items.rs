//! The item economy in one table: every item's name, price, recipe, stats,
//! active and passive, the shops that sell it, where those shops stand, and the
//! builds each hero is recommended. `docs/items.md` documents the same tree.
//!
//! `Unit::items[k]` counts copies of `ITEMS[k]` in a hero's inventory. A basic
//! item (a component) is bought outright. A completed item is made from its
//! `parts` (components, or other completed items) plus `cost` recipe gold: the
//! recipe is paid once (`Game::buy_recipe`, or automatically while the item is
//! the hero's quick-buy goal) and the parts combine the moment they are all in
//! one place (see `Game::combine`). Consumables stack in one slot and are used
//! up one charge at a time.
use crate::contract::ITEM_KINDS;
use macroquad::prelude::*;

/// Shop tab an item is listed under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    /// Components, bought outright.
    Basic,
    /// Completed items, built from parts plus recipe gold.
    Upgrade,
    /// Used up on use; stack in one slot.
    Consumable,
}

/// Which shops sell an item (bit flags, see `Item::sold`).
pub const AT_BASE: u8 = 1;
pub const AT_SIDE: u8 = 2;
pub const AT_HIDDEN: u8 = 4;

/// Keep the exclusive-shop rules available without gating the current base shop.
pub const EXCLUSIVE_SHOP_STOCK: bool = false;

/// Where `ITEMS[k]` can currently be bought. The original `Item::sold` flags stay
/// intact so exclusive side and hidden stock can be restored with the flag above.
pub fn shop_stock(k: usize) -> u8 {
    if EXCLUSIVE_SHOP_STOCK {
        ITEMS[k].sold
    } else {
        ITEMS[k].sold | AT_BASE
    }
}

/// What an item adds to its holder. Attributes convert as `ATTRIBUTE_*` say;
/// `Game::item_stats` folds them into health, mana, regeneration, armour, attack
/// speed and ability power.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ItemStats {
    pub damage: f32,
    pub health: f32,
    pub mana: f32,
    /// Fraction cut from ability cooldowns (all items together cap at 40%).
    pub cooldown: f32,
    /// Move speed. Only the fastest boots count; all items together cap at +110.
    pub speed: f32,
    /// Fraction of basic-attack damage healed.
    pub lifesteal: f32,
    pub power: f32,
    pub strength: f32,
    pub agility: f32,
    pub intelligence: f32,
    /// Permanent armour: cuts basic-attack damage taken.
    pub armor: f32,
    /// Attack speed (fraction: 0.2 = attacks come 20% faster).
    pub attack_speed: f32,
    /// Health and mana restored per second.
    pub hp_regen: f32,
    pub mana_regen: f32,
    /// Chance to dodge a basic attack. Several sources stack multiplicatively.
    pub evasion: f32,
}

impl ItemStats {
    pub const ZERO: ItemStats = ItemStats {
        damage: 0.,
        health: 0.,
        mana: 0.,
        cooldown: 0.,
        speed: 0.,
        lifesteal: 0.,
        power: 0.,
        strength: 0.,
        agility: 0.,
        intelligence: 0.,
        armor: 0.,
        attack_speed: 0.,
        hp_regen: 0.,
        mana_regen: 0.,
        evasion: 0.,
    };
}

/// Each point of strength: +20 max health, +0.08 health per second.
pub const ATTRIBUTE_STR: (f32, f32) = (20., 0.08);
/// Each point of agility: +1% attack speed, +0.2 armour.
pub const ATTRIBUTE_AGI: (f32, f32) = (0.01, 0.2);
/// Each point of intelligence: +12 max mana, +0.06 mana per second, +1 ability power.
pub const ATTRIBUTE_INT: (f32, f32, f32) = (12., 0.06, 1.);

/// Non-stacking bonuses shared with nearby units. Each field takes the strongest
/// active carrier's value; allied and enemy effects are computed separately.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aura {
    pub ally_lifesteal: f32,
    pub ally_damage_pct: f32,
    pub ally_mana_regen: f32,
    pub ally_hp_regen: f32,
    pub ally_armor: f32,
    pub ally_attack_speed: f32,
    pub ally_spell_resist: f32,
    pub enemy_armor: f32,
}

impl Aura {
    pub const NONE: Aura = Aura {
        ally_lifesteal: 0.,
        ally_damage_pct: 0.,
        ally_mana_regen: 0.,
        ally_hp_regen: 0.,
        ally_armor: 0.,
        ally_attack_speed: 0.,
        ally_spell_resist: 0.,
        enemy_armor: 0.,
    };
}

pub const AURA_RADIUS: f32 = 900.;

/// A unique passive: the strongest copy counts, copies don't add up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Passive {
    /// Critical strike: chance per attack and damage multiplier.
    pub crit: (f32, f32),
    /// Bash: chance per attack (melee, ranged), stun seconds, bonus damage.
    /// Not against structures; `BASH_LOCKOUT` seconds between bashes.
    pub bash: (f32, f32, f32, f32),
    /// Cleave (melee only): this fraction of each attack hits the other enemies
    /// within `.1` of the target.
    pub cleave: (f32, f32),
    /// Attacks can't miss: they ignore evasion (and uphill misses).
    pub true_strike: bool,
    pub aura: Aura,
}

impl Passive {
    pub const NONE: Passive = Passive {
        crit: (0., 0.),
        bash: (0., 0., 0., 0.),
        cleave: (0., 0.),
        true_strike: false,
        aura: Aura::NONE,
    };
}

/// Seconds between two bashes by the same hero.
pub const BASH_LOCKOUT: f32 = 2.;

/// What an item's active does (see `Game::use_item_kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// Clearwater Charm: shed roots, silences, slows and poisons.
    Cleanse,
    /// Wayglass Shard: step through space toward the point.
    Blink,
    /// Hearthward Lantern: shield allied heroes near.
    TeamShield,
    /// Dawnchime Censer: heal allied heroes near.
    HealPulse,
    /// Cairnstone Mantle: every hit taken is blocked down for a few seconds.
    Stoneshell,
    /// Hushfall Scepter: silence the enemy hero nearest the point.
    Silence,
    /// Frostveil Halo: frost ring that hurts and slows enemies near.
    FrostRing,
    /// Twinlight Mirror: enemy spells hurt less and rebound on their caster.
    Mirror,
    /// Bloodmoon Fang: toggle more damage and lifesteal at a cost in health.
    BloodMoon,
    /// Dawnmilk Flask: health over time, broken by enemy hero or tower damage.
    Flask,
    /// Duskberry Tea: mana over time, broken the same way.
    Tea,
    /// Sunflare Powder: reveal and slow invisible enemies near.
    Powder,
    /// Lodestar Scroll: channel, then step out beside an allied tower or at the
    /// fountain (the rules are in `sim.rs`: `TP_CHANNEL`, `Game::teleport_by`).
    Teleport,
    /// Hasteweave Boots: a short burst of move speed.
    Quickstep,
    /// Rushgale Striders: a short burst of move and attack speed.
    Sprint,
    /// Sunstride Sabatons: mana for you and allied heroes near.
    Welltap,
    /// Wellspring Sabatons: mana for you and allied heroes near.
    Replenish,
    /// Galeborne Greaves: shed slows and take a shield.
    Steadfast,
    /// Rampart Greaves: shed slows and take a shield.
    Brace,
    /// Skyrift Shard: a longer step that slows enemies where you land.
    RiftDash,
    /// Highcrest Banner: move and attack speed for allied heroes near.
    Rally,
    /// Wyrdwood Staff: the enemy hero nearest the point can't attack or cast
    /// and is slowed.
    Hex,
    /// Ravenous Sickle: attack speed and lifesteal, at the cost of taking more
    /// damage.
    Frenzy,
    /// Arcflare Wand: a magic burst on the enemy nearest the point, half of it
    /// splashing round.
    ArcBurst,
    /// Briarhide Cuirass: basic attacks that hit you hurt their attacker.
    BriarWard,
    /// Emberveil Cloak: shield nearby allied heroes and lane creeps.
    Barrier,
    /// Blink Dagger: a long step that disjoints attacks aimed at the caster.
    BlinkDagger,
}

impl Use {
    /// The active's short name, as the shop's cards and tooltips show it.
    pub const fn name(self) -> &'static str {
        match self {
            Use::Cleanse => "Cleanse",
            Use::Blink => "Blink",
            Use::TeamShield => "Team Shield",
            Use::HealPulse => "Healing Chime",
            Use::Stoneshell => "Stoneshell",
            Use::Silence => "Silence",
            Use::FrostRing => "Frost Ring",
            Use::Mirror => "Rebound",
            Use::BloodMoon => "Blood Moon",
            Use::Flask => "Drink",
            Use::Tea => "Sip",
            Use::Powder => "Reveal",
            Use::Teleport => "Teleport",
            Use::Quickstep => "Quickstep",
            Use::Sprint => "Sprint",
            Use::Welltap => "Welltap",
            Use::Replenish => "Replenish",
            Use::Steadfast => "Steadfast",
            Use::Brace => "Brace",
            Use::RiftDash => "Rift Dash",
            Use::Rally => "Rally",
            Use::Hex => "Hex",
            Use::Frenzy => "Frenzy",
            Use::ArcBurst => "Arc Burst",
            Use::BriarWard => "Briar Ward",
            Use::Barrier => "Barrier",
            Use::BlinkDagger => "Blink Dagger",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub name: &'static str,
    /// One-line description of what it gives and does.
    pub text: &'static str,
    pub category: Category,
    /// Bought outright: the price. Completed: the recipe gold on top of the parts.
    pub cost: usize,
    /// Parts of a completed item (`ITEMS` indices; empty for the rest).
    pub parts: &'static [usize],
    /// Shops that sell it (`AT_BASE | AT_SIDE | AT_HIDDEN`). Base-shop items can
    /// also be bought from anywhere into the stash.
    pub sold: u8,
    pub stats: ItemStats,
    pub passive: Passive,
    pub active: Option<Use>,
    /// Movement boots: only the fastest pair counts.
    pub boots: bool,
}

const fn basic(
    name: &'static str,
    text: &'static str,
    cost: usize,
    sold: u8,
    stats: ItemStats,
) -> Item {
    Item {
        name,
        text,
        category: Category::Basic,
        cost,
        parts: &[],
        sold,
        stats,
        passive: Passive::NONE,
        active: None,
        boots: false,
    }
}

const fn upgrade(
    name: &'static str,
    text: &'static str,
    parts: &'static [usize],
    recipe: usize,
    stats: ItemStats,
) -> Item {
    Item {
        name,
        text,
        category: Category::Upgrade,
        cost: recipe,
        parts,
        sold: AT_BASE,
        stats,
        passive: Passive::NONE,
        active: None,
        boots: false,
    }
}

const fn consumable(
    name: &'static str,
    text: &'static str,
    cost: usize,
    sold: u8,
    active: Use,
) -> Item {
    Item {
        name,
        text,
        category: Category::Consumable,
        cost,
        parts: &[],
        sold,
        stats: ItemStats::ZERO,
        passive: Passive::NONE,
        active: Some(active),
        boots: false,
    }
}

const fn with_active(mut it: Item, u: Use) -> Item {
    it.active = Some(u);
    it
}

const fn with_passive(mut it: Item, p: Passive) -> Item {
    it.passive = p;
    it
}

const fn as_boots(mut it: Item) -> Item {
    it.boots = true;
    it
}

const Z: ItemStats = ItemStats::ZERO;
const BASE_SIDE: u8 = AT_BASE | AT_SIDE;

// Item indices. The first fifteen keep the numbers they had before the recipe
// tree (other code and saved notes refer to them).
pub const EMBER_BLADE: usize = 0;
pub const BASTION_PLATE: usize = 1;
pub const FOCUS_PRISM: usize = 2;
pub const SWIFT_BOOTS: usize = 3;
pub const THIRST_FANG: usize = 4;
pub const ASTRAL_ORB: usize = 5;
pub const BRIGHTIRON_CLEAVER: usize = 6;
pub const CAIRNSTONE_MANTLE: usize = 7;
pub const DUSKGLASS_DIADEM: usize = 8;
pub const GALEBORNE_GREAVES: usize = 9;
pub const GLOAMFANG_SABER: usize = 10;
pub const STARWELL_ORB: usize = 11;
/// Clearwater Charm: a self-cleanse.
pub const CLEARWATER: usize = 12;
/// Wayglass Shard: a short step through space.
pub const WAYGLASS: usize = 13;
/// Hearthward Lantern: a shield for the nearby team.
pub const HEARTHWARD: usize = 14;
pub const CAIRN_BELT: usize = 15;
pub const GALEFEATHER_SASH: usize = 16;
pub const STARLIT_TORC: usize = 17;
pub const DUSKHIDE_VEST: usize = 18;
pub const DEWLEAF_SPRIG: usize = 19;
pub const MOONDEW_BEAD: usize = 20;
pub const QUICKTHORN_GLOVES: usize = 21;
pub const PENUMBRA_SILK: usize = 22;
pub const SUNFORGED_CORE: usize = 23;
pub const EVENTIDE_HEARTSTONE: usize = 24;
pub const HASTEWEAVE_BOOTS: usize = 25;
pub const SUNSTRIDE_SABATONS: usize = 26;
pub const DAWNCHIME_CENSER: usize = 27;
pub const HUSHFALL_SCEPTER: usize = 28;
pub const FROSTVEIL_HALO: usize = 29;
pub const TWINLIGHT_MIRROR: usize = 30;
pub const BLOODMOON_FANG: usize = 31;
pub const DAWNSPLITTER: usize = 32;
pub const STONEFALL_MAUL: usize = 33;
pub const WRAITHSILK_CLOAK: usize = 34;
pub const HORIZON_GLAIVE: usize = 35;
pub const DAWNMILK_FLASK: usize = 36;
pub const DUSKBERRY_TEA: usize = 37;
pub const SUNFLARE_POWDER: usize = 38;
/// The Watchlight: a ward from the team's limited stock, planted from its
/// inventory slot (the rules are in `sim.rs`: `WARD_STOCK`, `WARD_CARRY`,
/// `Game::plant`).
pub const WATCHLIGHT: usize = 39;
/// The Lodestar Scroll: a teleport to an allied tower or the fountain. Every
/// hero starts with one and gets another on each death (`sim.rs`: `TP_CHANNEL`,
/// `Game::teleport_by`, `Game::grant_scroll`).
pub const LODESTAR: usize = 40;
// 41: the finals, each with an active. The three boots branch from Swift Boots'
// upgrades: speed and attack, mana for the team, toughness.
pub const RUSHGALE_STRIDERS: usize = 41;
pub const WELLSPRING_SABATONS: usize = 42;
pub const RAMPART_GREAVES: usize = 43;
pub const SKYRIFT_SHARD: usize = 44;
pub const HIGHCREST_BANNER: usize = 45;
pub const WYRDWOOD_STAFF: usize = 46;
pub const RAVENOUS_SICKLE: usize = 47;
pub const ARCFLARE_WAND: usize = 48;
pub const BRIARHIDE_CUIRASS: usize = 49;
pub const OATHBLOOD_OFFERING: usize = 50;
pub const SOVEREIGN_CUIRASS: usize = 51;
pub const EMBERVEIL_CLOAK: usize = 52;
pub const BLINK_DAGGER: usize = 53;

/// Every item, by index.
pub const ITEMS: [Item; ITEM_KINDS] = [
    // 0
    basic("Ember Blade", "+16 attack damage", 450, AT_BASE, ItemStats { damage: 16., ..Z }),
    basic("Bastion Plate", "+220 max health", 500, AT_BASE, ItemStats { health: 220., ..Z }),
    basic(
        "Focus Prism",
        "+120 mana, -10% ability cooldowns",
        450,
        AT_BASE,
        ItemStats { mana: 120., cooldown: 0.1, ..Z },
    ),
    as_boots(basic("Swift Boots", "+40 move speed", 400, BASE_SIDE, ItemStats { speed: 40., ..Z })),
    basic("Thirst Fang", "+12% lifesteal on attacks", 550, AT_BASE, ItemStats { lifesteal: 0.12, ..Z }),
    basic("Astral Orb", "+35 ability power", 500, AT_BASE, ItemStats { power: 35., ..Z }),
    // 6
    with_passive(
        upgrade(
            "Brightiron Cleaver",
            "+30 attack damage, +10 strength, +25% attack speed. Cleave: melee attacks hit enemies within 200 of the target for 40%",
            &[EMBER_BLADE, CAIRN_BELT, QUICKTHORN_GLOVES],
            800,
            ItemStats { damage: 30., strength: 10., attack_speed: 0.25, ..Z },
        ),
        Passive { cleave: (0.4, 200.), ..Passive::NONE },
    ),
    with_active(
        upgrade(
            "Cairnstone Mantle",
            "+300 max health, +4 armour, +10 strength. Use, Stoneshell: for 6 s every hit you take is 40 lower (30 s cooldown)",
            &[BASTION_PLATE, DUSKHIDE_VEST, CAIRN_BELT],
            550,
            ItemStats { health: 300., armor: 4., strength: 10., ..Z },
        ),
        Use::Stoneshell,
    ),
    upgrade(
        "Duskglass Diadem",
        "+250 mana, -20% ability cooldowns, +95 ability power",
        &[FOCUS_PRISM, ASTRAL_ORB],
        600,
        ItemStats { mana: 250., cooldown: 0.2, power: 95., ..Z },
    ),
    with_active(
        as_boots(upgrade(
            "Galeborne Greaves",
            "+70 move speed, +250 max health. Use, Steadfast: shed slows and gain a 100 + 8 per level shield for 3 s (34 s cooldown)",
            &[SWIFT_BOOTS, BASTION_PLATE],
            550,
            ItemStats { speed: 70., health: 250., ..Z },
        )),
        Use::Steadfast,
    ),
    upgrade(
        "Gloamfang Saber",
        "+30 attack damage, +15% lifesteal",
        &[THIRST_FANG, EMBER_BLADE],
        500,
        ItemStats { damage: 30., lifesteal: 0.15, ..Z },
    ),
    upgrade(
        "Starwell Orb",
        "+350 mana, -25% ability cooldowns, +110 ability power, +14 to every attribute",
        &[DUSKGLASS_DIADEM, EVENTIDE_HEARTSTONE],
        800,
        ItemStats { mana: 350., cooldown: 0.25, power: 110., strength: 14., agility: 14., intelligence: 14., ..Z },
    ),
    // 12
    with_active(
        upgrade(
            "Clearwater Charm",
            "+10 strength, +4 health regen. Use: wash off roots, silences, slows and poisons (32 s cooldown)",
            &[DEWLEAF_SPRIG, CAIRN_BELT],
            350,
            ItemStats { strength: 10., hp_regen: 4., ..Z },
        ),
        Use::Cleanse,
    ),
    with_active(
        upgrade(
            "Wayglass Shard",
            "+10 agility, +150 mana, +20 move speed. Use: step up to 550 toward the point; roots block it (18 s cooldown)",
            &[GALEFEATHER_SASH, FOCUS_PRISM],
            450,
            ItemStats { agility: 10., mana: 150., speed: 20., cooldown: 0.1, ..Z },
        ),
        Use::Blink,
    ),
    with_active(
        upgrade(
            "Hearthward Lantern",
            "+250 max health, +10 intelligence. Use: you and allied heroes within 700 gain a 120 + 12 per level shield for 5 s (45 s cooldown)",
            &[BASTION_PLATE, STARLIT_TORC],
            400,
            ItemStats { health: 250., intelligence: 10., ..Z },
        ),
        Use::TeamShield,
    ),
    // 15: the newer components
    basic("Cairn Belt", "+8 strength", 300, BASE_SIDE, ItemStats { strength: 8., ..Z }),
    basic("Galefeather Sash", "+8 agility", 300, BASE_SIDE, ItemStats { agility: 8., ..Z }),
    basic("Starlit Torc", "+8 intelligence", 300, BASE_SIDE, ItemStats { intelligence: 8., ..Z }),
    basic("Duskhide Vest", "+4 armour", 400, BASE_SIDE, ItemStats { armor: 4., ..Z }),
    basic("Dewleaf Sprig", "+3 health regen", 250, BASE_SIDE, ItemStats { hp_regen: 3., ..Z }),
    basic("Moondew Bead", "+2 mana regen", 200, BASE_SIDE, ItemStats { mana_regen: 2., ..Z }),
    basic("Quickthorn Gloves", "+20% attack speed", 450, BASE_SIDE, ItemStats { attack_speed: 0.2, ..Z }),
    // 22: sold only at the hidden jungle shops
    basic("Penumbra Silk", "+15% evasion", 900, AT_HIDDEN, ItemStats { evasion: 0.15, ..Z }),
    basic("Sunforged Core", "+40 attack damage", 1300, AT_HIDDEN, ItemStats { damage: 40., ..Z }),
    basic(
        "Eventide Heartstone",
        "+10 to every attribute",
        1400,
        AT_HIDDEN,
        ItemStats { strength: 10., agility: 10., intelligence: 10., ..Z },
    ),
    // 25: the newer completed items
    with_active(
        as_boots(upgrade(
            "Hasteweave Boots",
            "+60 move speed, +30% attack speed. Use, Quickstep: +22% move speed for 2.5 s (24 s cooldown)",
            &[SWIFT_BOOTS, QUICKTHORN_GLOVES],
            600,
            ItemStats { speed: 60., attack_speed: 0.3, ..Z },
        )),
        Use::Quickstep,
    ),
    with_active(
        as_boots(upgrade(
            "Sunstride Sabatons",
            "+60 move speed, +12 intelligence, +2.5 mana regen. Use, Welltap: you and allied heroes within 600 regain 90 + 3 per level mana (48 s cooldown)",
            &[SWIFT_BOOTS, STARLIT_TORC, MOONDEW_BEAD],
            400,
            ItemStats { speed: 60., intelligence: 12., mana_regen: 2.5, ..Z },
        )),
        Use::Welltap,
    ),
    with_active(
        upgrade(
            "Dawnchime Censer",
            "+4 health regen, +5 armour, +2.5 mana regen. Use: allied heroes within 650 heal 150 + 10 per level (45 s cooldown)",
            &[DEWLEAF_SPRIG, DUSKHIDE_VEST, MOONDEW_BEAD],
            450,
            ItemStats { hp_regen: 4., armor: 5., mana_regen: 2.5, ..Z },
        ),
        Use::HealPulse,
    ),
    with_active(
        upgrade(
            "Hushfall Scepter",
            "+12 intelligence, +65 ability power, +2.5 mana regen. Use: silence the enemy hero nearest the point, within 700, for 3 s (24 s cooldown)",
            &[STARLIT_TORC, ASTRAL_ORB, MOONDEW_BEAD],
            650,
            ItemStats { intelligence: 12., power: 65., mana_regen: 2.5, ..Z },
        ),
        Use::Silence,
    ),
    with_active(
        upgrade(
            "Frostveil Halo",
            "+5 armour, +10 intelligence, +4 health regen. Use: a frost ring hits enemies within 600 for 120 + 5 per level and slows them 40% for 3 s (26 s cooldown)",
            &[DUSKHIDE_VEST, STARLIT_TORC, DEWLEAF_SPRIG],
            600,
            ItemStats { armor: 5., intelligence: 10., hp_regen: 4., ..Z },
        ),
        Use::FrostRing,
    ),
    with_active(
        upgrade(
            "Twinlight Mirror",
            "+150 mana, -10% ability cooldowns, +5 armour, +12 intelligence. Use: for 4 s enemy spells hurt you 25% less and half their damage rebounds on the caster (35 s cooldown)",
            &[FOCUS_PRISM, DUSKHIDE_VEST, STARLIT_TORC],
            750,
            ItemStats { mana: 150., cooldown: 0.1, armor: 5., intelligence: 12., ..Z },
        ),
        Use::Mirror,
    ),
    with_active(
        upgrade(
            "Bloodmoon Fang",
            "+40 attack damage, +20% lifesteal, +12 strength. Use (toggle), Blood Moon: +25 attack damage and +15% lifesteal, but lose 20 health a second (never below 1)",
            &[GLOAMFANG_SABER, CAIRN_BELT],
            550,
            ItemStats { damage: 40., lifesteal: 0.2, strength: 12., ..Z },
        ),
        Use::BloodMoon,
    ),
    with_passive(
        upgrade(
            "Dawnsplitter",
            "+60 attack damage, +10 agility. Critical strike: 20% of attacks deal double damage",
            &[SUNFORGED_CORE, EMBER_BLADE, GALEFEATHER_SASH],
            700,
            ItemStats { damage: 60., agility: 10., ..Z },
        ),
        Passive { crit: (0.2, 2.), ..Passive::NONE },
    ),
    with_passive(
        upgrade(
            "Stonefall Maul",
            "+25 attack damage, +12 strength, +250 max health. Bash: 20% of melee attacks (10% ranged) stun for 0.9 s and deal 50 more; 2 s between bashes",
            &[CAIRN_BELT, EMBER_BLADE, BASTION_PLATE],
            700,
            ItemStats { damage: 25., strength: 12., health: 250., ..Z },
        ),
        Passive { bash: (0.2, 0.1, 0.9, 50.), ..Passive::NONE },
    ),
    upgrade(
        "Wraithsilk Cloak",
        "+25% evasion, +12 agility",
        &[PENUMBRA_SILK, GALEFEATHER_SASH],
        600,
        ItemStats { evasion: 0.25, agility: 12., ..Z },
    ),
    with_passive(
        upgrade(
            "Horizon Glaive",
            "+45 attack damage, +35% attack speed. True strike: your attacks can't miss",
            &[QUICKTHORN_GLOVES, SUNFORGED_CORE],
            650,
            ItemStats { damage: 45., attack_speed: 0.35, ..Z },
        ),
        Passive { true_strike: true, ..Passive::NONE },
    ),
    // 36: consumables
    consumable(
        "Dawnmilk Flask",
        "Use: restore 250 health over 8 s; enemy hero or tower damage ends it. Stacks in one slot",
        90,
        BASE_SIDE,
        Use::Flask,
    ),
    consumable(
        "Duskberry Tea",
        "Use: restore 120 mana over 20 s; enemy hero or tower damage ends it. Stacks in one slot",
        60,
        BASE_SIDE,
        Use::Tea,
    ),
    consumable(
        "Sunflare Powder",
        "Use: invisible enemies within 1000 are revealed and slowed 20% for 12 s. Stacks in one slot",
        80,
        BASE_SIDE,
        Use::Powder,
    ),
    // 39: the Watchlight, planted where its slot key aims it (an order of its
    // own, `Game::plant`) rather than used at once, so it has no active
    Item {
        name: "Watchlight",
        text: "Plant within 500 (its slot key, then click): a hidden eye that sees 1600 around, high ground included, for 6 min. Stacks in one slot, two at most; limited team stock",
        category: Category::Consumable,
        cost: 75,
        parts: &[],
        sold: AT_BASE,
        stats: Z,
        passive: Passive::NONE,
        active: None,
        boots: false,
    },
    // 40: the teleport
    consumable(
        "Lodestar Scroll",
        "Use (T or its slot key, then click): channel 3 s, then appear beside the allied tower nearest the click, or at the fountain. Stun, silence or any order breaks it; only a finished teleport uses the scroll. You start with one and get one each death. Stacks in one slot; can't be sold",
        100,
        BASE_SIDE,
        Use::Teleport,
    ),
    // 41: boots finals, one per role
    with_active(
        as_boots(upgrade(
            "Rushgale Striders",
            "+70 move speed, +35% attack speed, +12 agility. Use, Sprint: +35% move speed and +20% attack speed for 3 s (20 s cooldown)",
            &[HASTEWEAVE_BOOTS, GALEFEATHER_SASH],
            450,
            ItemStats { speed: 70., attack_speed: 0.35, agility: 12., ..Z },
        )),
        Use::Sprint,
    ),
    with_active(
        as_boots(upgrade(
            "Wellspring Sabatons",
            "+65 move speed, +14 intelligence, +3 mana regen, +150 mana, -10% ability cooldowns. Use, Replenish: you and allied heroes within 750 regain 150 + 5 per level mana (45 s cooldown)",
            &[SUNSTRIDE_SABATONS, FOCUS_PRISM],
            400,
            ItemStats { speed: 65., intelligence: 14., mana_regen: 3., mana: 150., cooldown: 0.1, ..Z },
        )),
        Use::Replenish,
    ),
    with_active(
        as_boots(upgrade(
            "Rampart Greaves",
            "+75 move speed, +300 max health, +5 armour. Use, Brace: shed slows and gain a 180 + 14 per level shield for 4 s (30 s cooldown)",
            &[GALEBORNE_GREAVES, DUSKHIDE_VEST],
            450,
            ItemStats { speed: 75., health: 300., armor: 5., ..Z },
        )),
        Use::Brace,
    ),
    // 44: the other finals
    with_active(
        upgrade(
            "Skyrift Shard",
            "+18 agility, +200 mana, +25 move speed, -10% ability cooldowns. Use, Rift Dash: step up to 800 toward the point; enemies within 260 of where you land are slowed 35% for 2 s; roots block it (16 s cooldown)",
            &[WAYGLASS, GALEFEATHER_SASH],
            500,
            ItemStats { agility: 18., mana: 200., speed: 25., cooldown: 0.1, ..Z },
        ),
        Use::RiftDash,
    ),
    with_active(
        upgrade(
            "Highcrest Banner",
            "+6 armour, +5 health regen, +250 max health. Aura: allied heroes within 900 get +3 armour and +2.5 health regen. Use, Rally: you and allied heroes within 900 gain 20% move speed and 25% attack speed for 5 s (45 s cooldown)",
            &[DUSKHIDE_VEST, DEWLEAF_SPRIG, BASTION_PLATE],
            450,
            ItemStats { armor: 6., hp_regen: 5., health: 250., ..Z },
        ),
        Use::Rally,
    ),
    with_active(
        upgrade(
            "Wyrdwood Staff",
            "+16 intelligence, +80 ability power, +3 mana regen, +200 mana, -10% ability cooldowns. Use, Hex: the enemy hero nearest the point, within 700, can't attack or cast and is slowed 60% for 2.5 s (28 s cooldown)",
            &[HUSHFALL_SCEPTER, FOCUS_PRISM],
            700,
            ItemStats { intelligence: 16., power: 80., mana_regen: 3., mana: 200., cooldown: 0.1, ..Z },
        ),
        Use::Hex,
    ),
    with_active(
        upgrade(
            "Ravenous Sickle",
            "+35 attack damage, +18% lifesteal, +30% attack speed. Use, Frenzy: +60% attack speed and +25% lifesteal for 5 s, but you take 15% more damage (25 s cooldown)",
            &[GLOAMFANG_SABER, QUICKTHORN_GLOVES],
            550,
            ItemStats { damage: 35., lifesteal: 0.18, attack_speed: 0.3, ..Z },
        ),
        Use::Frenzy,
    ),
    with_active(
        upgrade(
            "Arcflare Wand",
            "+300 mana, -20% ability cooldowns, +105 ability power, +10 intelligence. Use, Arc Burst: the enemy nearest the point, within 800, takes 140 + 8 per level + half your ability power as magic damage, and enemies within 260 of it take half that (22 s cooldown)",
            &[DUSKGLASS_DIADEM, STARLIT_TORC],
            600,
            ItemStats { mana: 300., cooldown: 0.2, power: 105., intelligence: 10., ..Z },
        ),
        Use::ArcBurst,
    ),
    with_active(
        upgrade(
            "Briarhide Cuirass",
            "+7 armour, +12 strength, +20% attack speed. Use, Briar Ward: for 5 s every basic attack that hits you returns 60% of its damage to the attacker (30 s cooldown)",
            &[DUSKHIDE_VEST, CAIRN_BELT, QUICKTHORN_GLOVES],
            550,
            ItemStats { armor: 7., strength: 12., attack_speed: 0.2, ..Z },
        ),
        Use::BriarWard,
    ),
    // 50: team auras and the dedicated long blink
    with_passive(
        upgrade(
            "Oathblood Offering",
            "+2 to every attribute. Aura: allies within 900 gain 15% lifesteal, 18% attack damage, +3 armour and +2 mana regen",
            &[THIRST_FANG, DUSKHIDE_VEST, MOONDEW_BEAD],
            450,
            ItemStats { strength: 2., agility: 2., intelligence: 2., ..Z },
        ),
        Passive {
            aura: Aura {
                ally_lifesteal: 0.15,
                ally_damage_pct: 0.18,
                ally_armor: 3.,
                ally_mana_regen: 2.,
                ..Aura::NONE
            },
            ..Passive::NONE
        },
    ),
    with_passive(
        upgrade(
            "Sovereign Cuirass",
            "+10 armour, +35% attack speed. Aura: allies and allied structures within 900 gain +5 armour and 25% attack speed; enemies and enemy structures within 900 lose 5 armour",
            &[DUSKHIDE_VEST, QUICKTHORN_GLOVES, BASTION_PLATE],
            1350,
            ItemStats { armor: 10., attack_speed: 0.35, ..Z },
        ),
        Passive {
            aura: Aura {
                ally_armor: 5.,
                ally_attack_speed: 0.25,
                enemy_armor: 5.,
                ..Aura::NONE
            },
            ..Passive::NONE
        },
    ),
    with_active(
        with_passive(
            upgrade(
                "Emberveil Cloak",
                "+8 health regen, +250 max health, +5 armour. Aura: allies within 900 gain +4 health regen and 15% spell resistance. Use, Barrier: allied heroes and creeps within 900 gain a 260 + 12 per level shield for 8 s (50 mana, 50 s cooldown)",
                &[DEWLEAF_SPRIG, BASTION_PLATE, MOONDEW_BEAD],
                850,
                ItemStats { hp_regen: 8., health: 250., armor: 5., ..Z },
            ),
            Passive {
                aura: Aura {
                    ally_hp_regen: 4.,
                    ally_spell_resist: 0.15,
                    ..Aura::NONE
                },
                ..Passive::NONE
            },
        ),
        Use::Barrier,
    ),
    with_active(
        basic("Blink Dagger", "Use, Blink Dagger: step up to 1200 toward the point and disjoint incoming projectiles; disabled for 3 s after taking damage from an enemy hero or summon (15 s cooldown)", 2250, BASE_SIDE, ItemStats::ZERO),
        Use::BlinkDagger,
    ),
];

/// Full price of `ITEMS[k]`: its own cost plus, for a completed item, every
/// part's full price.
pub const fn full_cost(k: usize) -> usize {
    let it = &ITEMS[k];
    let mut c = it.cost;
    let mut n = 0;
    while n < it.parts.len() {
        c += full_cost(it.parts[n]);
        n += 1;
    }
    c
}

const fn shop_table() -> [(&'static str, &'static str, usize); ITEM_KINDS] {
    let mut t = [("", "", 0); ITEM_KINDS];
    let mut k = 0;
    while k < ITEM_KINDS {
        t[k] = (ITEMS[k].name, ITEMS[k].text, full_cost(k));
        k += 1;
    }
    t
}

/// (name, description, full price) per item: the shop list both clients show.
pub const SHOP: [(&str, &str, usize); ITEM_KINDS] = shop_table();

const fn active_count() -> usize {
    let mut n = 0;
    let mut k = 0;
    while k < ITEM_KINDS {
        if ITEMS[k].active.is_some() {
            n += 1;
        }
        k += 1;
    }
    n
}

/// Number of items with an active.
pub const ACTIVES: usize = active_count();

const fn active_table() -> [usize; ACTIVES] {
    // the three oldest actives keep their places at the front
    let mut t = [CLEARWATER; ACTIVES];
    t[1] = WAYGLASS;
    t[2] = HEARTHWARD;
    let mut n = 3;
    let mut k = 0;
    while k < ITEM_KINDS {
        if ITEMS[k].active.is_some() && k != CLEARWATER && k != WAYGLASS && k != HEARTHWARD {
            t[n] = k;
            n += 1;
        }
        k += 1;
    }
    t
}

/// The items with an active, as `ITEMS` indices. Cooldowns, use counts and
/// `Cue::ItemUse::slot` are indexed by position in this list.
pub const ACTIVE_ITEMS: [usize; ACTIVES] = active_table();

/// The position of `ITEMS[k]` in `ACTIVE_ITEMS`, if it has an active.
pub fn active_slot(k: usize) -> Option<usize> {
    ACTIVE_ITEMS.iter().position(|&a| a == k)
}

/// Cooldown of each active (seconds, `ACTIVE_ITEMS` order). Item cooldowns are
/// not cut by cooldown reduction.
pub const ITEM_COOLDOWN: [f32; ACTIVES] = cooldowns();

pub const fn item_mana(k: usize) -> f32 {
    match ITEMS[k].active {
        Some(Use::Barrier) => 50.,
        _ => 0.,
    }
}

const fn cooldown_of(u: Use) -> f32 {
    match u {
        Use::Cleanse => 32.,
        Use::Blink => 18.,
        Use::TeamShield => 45.,
        Use::HealPulse => 45.,
        Use::Stoneshell => 30.,
        Use::Silence => 24.,
        Use::FrostRing => 26.,
        Use::Mirror => 35.,
        Use::BloodMoon => 1.,
        Use::Flask => 1.,
        Use::Tea => 1.,
        Use::Powder => 1.,
        Use::Teleport => 70.,
        Use::Quickstep => 24.,
        Use::Sprint => 20.,
        Use::Welltap => 48.,
        Use::Replenish => 45.,
        Use::Steadfast => 34.,
        Use::Brace => 30.,
        Use::RiftDash => 16.,
        Use::Rally => 45.,
        Use::Hex => 28.,
        Use::Frenzy => 25.,
        Use::ArcBurst => 22.,
        Use::BriarWard => 30.,
        Use::Barrier => 50.,
        Use::BlinkDagger => 15.,
    }
}

const fn cooldowns() -> [f32; ACTIVES] {
    let mut t = [0.; ACTIVES];
    let mut n = 0;
    while n < ACTIVES {
        if let Some(u) = ITEMS[ACTIVE_ITEMS[n]].active {
            t[n] = cooldown_of(u);
        }
        n += 1;
    }
    t
}

/// Wayglass Shard: longest step.
pub const WAYGLASS_RANGE: f32 = 550.;
pub const BLINK_RANGE: f32 = 1200.;
pub const BLINK_LOCK: f32 = 3.;
/// Emberveil Barrier: base shield, shield per level and duration.
pub const BARRIER: (f32, f32, f32) = (260., 12., 8.);
/// Hearthward Lantern: reach, and shield = base + per level, lasting `.3` s.
pub const HEARTHWARD_SHIELD: (f32, f32, f32, f32) = (700., 120., 12., 5.);
/// Dawnchime Censer: reach, heal = base + per level.
pub const CENSER_HEAL: (f32, f32, f32) = (650., 150., 10.);
/// Cairnstone Mantle: damage blocked from every hit, for this many seconds.
pub const STONESHELL: (f32, f32) = (40., 6.);
/// Hushfall Scepter: reach and silence.
pub const HUSH: (f32, f32) = (700., 3.);
/// Frostveil Halo: radius, damage = base + per level, slow and its length.
pub const FROST_RING: (f32, f32, f32, f32, f32) = (600., 120., 5., 0.4, 3.);
/// Twinlight Mirror: seconds, damage cut, and the share that rebounds.
pub const TWINLIGHT: (f32, f32, f32) = (4., 0.25, 0.5);
/// Bloodmoon Fang's Blood Moon: bonus damage, bonus lifesteal, health per second.
pub const BLOOD_MOON: (f32, f32, f32) = (25., 0.15, 20.);
/// Dawnmilk Flask: health over seconds.
pub const FLASK: (f32, f32) = (250., 8.);
/// Duskberry Tea: mana over seconds.
pub const TEA: (f32, f32) = (120., 20.);
/// Sunflare Powder: radius, seconds, slow.
pub const POWDER: (f32, f32, f32) = (1000., 12., 0.2);
/// Hasteweave Boots' Quickstep: seconds, move speed and attack speed (fractions).
pub const QUICKSTEP: (f32, f32, f32) = (2.5, 0.22, 0.);
/// Rushgale Striders' Sprint: seconds, move speed and attack speed (fractions).
pub const SPRINT: (f32, f32, f32) = (3., 0.35, 0.2);
/// Sunstride Sabatons' Welltap: reach, mana = base + per level.
pub const WELLTAP: (f32, f32, f32) = (600., 90., 3.);
/// Wellspring Sabatons' Replenish: reach, mana = base + per level.
pub const REPLENISH: (f32, f32, f32) = (750., 150., 5.);
/// Galeborne Greaves' Steadfast: shield = base + per level, lasting `.2` s.
pub const STEADFAST: (f32, f32, f32) = (100., 8., 3.);
/// Rampart Greaves' Brace: shield = base + per level, lasting `.2` s.
pub const BRACE: (f32, f32, f32) = (180., 14., 4.);
/// Skyrift Shard's Rift Dash: longest step, slow radius round the landing,
/// slow and its length.
pub const RIFT_DASH: (f32, f32, f32, f32) = (800., 260., 0.35, 2.);
/// Highcrest Banner's aura: reach, armour and health regen for allied heroes.
pub const BANNER_AURA: (f32, f32, f32) = (900., 3., 2.5);
/// Highcrest Banner's Rally: reach, seconds, move speed and attack speed.
pub const RALLY: (f32, f32, f32, f32) = (900., 5., 0.2, 0.25);
/// Wyrdwood Staff's Hex: reach, seconds, slow.
pub const HEX: (f32, f32, f32) = (700., 2.5, 0.6);
/// Ravenous Sickle's Frenzy: seconds, attack speed, lifesteal, and the extra
/// share of damage taken meanwhile.
pub const FRENZY: (f32, f32, f32, f32) = (5., 0.6, 0.25, 0.15);
/// Arcflare Wand's Arc Burst: reach, damage = base + per level + share of
/// ability power, splash radius and the splash's share.
pub const ARC_BURST: (f32, f32, f32, f32, f32, f32) = (800., 140., 8., 0.5, 260., 0.5);
/// Briarhide Cuirass' Briar Ward: seconds, and the share of each basic attack's
/// damage returned to the attacker.
pub const BRIAR: (f32, f32) = (5., 0.6);

/// Selling an item refunds this fraction of its full price.
pub const SELL_FRACTION: f32 = 0.5;
/// Inventory slots, and stash slots.
pub const MAX_ITEMS: usize = 6;
pub const BACKPACK_SLOTS: usize = 3;
pub const BACKPACK_CD: f32 = 6.;
pub const STASH_SLOTS: usize = 6;

/// Whether `ITEMS[k]` stacks in one slot.
pub const fn stacks(k: usize) -> bool {
    matches!(ITEMS[k].category, Category::Consumable)
}

/// The recipe of completed item `k`: its parts and recipe gold.
pub fn recipe_of(k: usize) -> Option<(&'static [usize], usize)> {
    let it = ITEMS.get(k)?;
    (it.category == Category::Upgrade).then_some((it.parts, it.cost))
}

/// Completed items that use `ITEMS[k]` as a part (what it builds into).
pub fn builds_into(k: usize) -> impl Iterator<Item = usize> {
    (0..ITEM_KINDS).filter(move |&u| ITEMS[u].parts.contains(&k))
}

/// `ITEMS[k]` goes into `ITEMS[u]`, directly or inside one of its parts.
pub fn contains(u: usize, k: usize) -> bool {
    ITEMS[u].parts.iter().any(|&p| p == k || contains(p, k))
}

/// How deep `ITEMS[k]`'s recipe tree goes: 0 for a basic, 1 for an item made of
/// basics, 2 when a part is itself completed.
pub const fn depth(k: usize) -> usize {
    let it = &ITEMS[k];
    let mut d = 0;
    let mut n = 0;
    while n < it.parts.len() {
        let p = depth(it.parts[n]) + 1;
        if p > d {
            d = p;
        }
        n += 1;
    }
    d
}

/// The clip each active plays (both clients look the name up, and have every one).
pub fn item_sound(k: usize) -> &'static str {
    match ITEMS.get(k).and_then(|it| it.active) {
        Some(Use::Cleanse) => "charm",
        Some(Use::Blink) => "wayglass",
        Some(Use::TeamShield) => "lantern",
        Some(Use::HealPulse) => "heal",
        Some(Use::Stoneshell) => "shield",
        Some(Use::Silence) => "hex",
        Some(Use::FrostRing) => "frost",
        Some(Use::Mirror) => "magic_cast",
        Some(Use::BloodMoon) => "roar",
        Some(Use::Flask) | Some(Use::Tea) => "heal",
        Some(Use::Powder) => "magic_hit",
        Some(Use::Teleport) => "magic_cast",
        Some(Use::Quickstep) | Some(Use::Sprint) => "dash",
        Some(Use::Welltap) | Some(Use::Replenish) => "pearl",
        Some(Use::Steadfast) | Some(Use::Brace) => "shield",
        Some(Use::RiftDash) => "blink",
        Some(Use::Rally) => "horn",
        Some(Use::Hex) => "hex",
        Some(Use::Frenzy) => "roar",
        Some(Use::ArcBurst) => "magic_hit",
        Some(Use::BriarWard) => "roots",
        Some(Use::Barrier) => "lantern",
        Some(Use::BlinkDagger) => "blink",
        None => "buy",
    }
}

// ---------------------------------------------------------------- the shop's shelves

/// Where an item sits in the upgrade tree, as the shop's rows show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// A component, bought outright.
    Basic,
    /// A completed item that builds into something bigger.
    Upgrade,
    /// A completed item nothing builds from.
    Final,
    /// Used up on use.
    Consumable,
}

/// `ITEMS[k]`'s place in the tree.
pub const fn tier(k: usize) -> Tier {
    match ITEMS[k].category {
        Category::Basic => Tier::Basic,
        Category::Consumable => Tier::Consumable,
        Category::Upgrade => {
            let mut u = 0;
            while u < ITEM_KINDS {
                let parts = ITEMS[u].parts;
                let mut n = 0;
                while n < parts.len() {
                    if parts[n] == k {
                        return Tier::Upgrade;
                    }
                    n += 1;
                }
                u += 1;
            }
            Tier::Final
        }
    }
}

/// The shop's tabs, by what an item is for.
pub const SHELF_NAMES: [&str; 6] = [
    "Boots",
    "Attack",
    "Defence",
    "Magic",
    "Support",
    "Consumables",
];

/// Every item on its shelf (`SHELF_NAMES` order), each shelf listed basics
/// first, then upgrades, then finals, each row in the order that puts an item
/// under the ones it builds from.
pub const SHELVES: [&[usize]; 6] = [
    &[
        SWIFT_BOOTS,
        HASTEWEAVE_BOOTS,
        SUNSTRIDE_SABATONS,
        GALEBORNE_GREAVES,
        RUSHGALE_STRIDERS,
        WELLSPRING_SABATONS,
        RAMPART_GREAVES,
    ],
    &[
        EMBER_BLADE,
        THIRST_FANG,
        QUICKTHORN_GLOVES,
        GALEFEATHER_SASH,
        SUNFORGED_CORE,
        BLINK_DAGGER,
        GLOAMFANG_SABER,
        BLOODMOON_FANG,
        RAVENOUS_SICKLE,
        BRIGHTIRON_CLEAVER,
        STONEFALL_MAUL,
        HORIZON_GLAIVE,
        DAWNSPLITTER,
        OATHBLOOD_OFFERING,
    ],
    &[
        BASTION_PLATE,
        DUSKHIDE_VEST,
        CAIRN_BELT,
        PENUMBRA_SILK,
        CAIRNSTONE_MANTLE,
        BRIARHIDE_CUIRASS,
        CLEARWATER,
        TWINLIGHT_MIRROR,
        WRAITHSILK_CLOAK,
        SOVEREIGN_CUIRASS,
        EMBERVEIL_CLOAK,
    ],
    &[
        FOCUS_PRISM,
        ASTRAL_ORB,
        STARLIT_TORC,
        EVENTIDE_HEARTSTONE,
        WAYGLASS,
        DUSKGLASS_DIADEM,
        HUSHFALL_SCEPTER,
        SKYRIFT_SHARD,
        STARWELL_ORB,
        ARCFLARE_WAND,
        WYRDWOOD_STAFF,
    ],
    &[
        DEWLEAF_SPRIG,
        MOONDEW_BEAD,
        HEARTHWARD,
        DAWNCHIME_CENSER,
        FROSTVEIL_HALO,
        HIGHCREST_BANNER,
    ],
    &[
        DAWNMILK_FLASK,
        DUSKBERRY_TEA,
        SUNFLARE_POWDER,
        WATCHLIGHT,
        LODESTAR,
    ],
];

/// The shelf `ITEMS[k]` is on (`SHELF_NAMES` order).
pub fn shelf(k: usize) -> usize {
    SHELVES
        .iter()
        .position(|s| s.contains(&k))
        .unwrap_or(SHELVES.len() - 1)
}

/// What `ITEMS[k]` gives, in one line: its description up to the first full stop
/// (the active or passive, named by `Use::name` and `passive_name`, follows it).
pub fn brief(k: usize) -> &'static str {
    let t = ITEMS[k].text;
    t.split(". ").next().unwrap_or(t)
}

/// The name of `ITEMS[k]`'s passive or aura, if it has one.
pub fn passive_name(k: usize) -> Option<&'static str> {
    let p = ITEMS[k].passive;
    if k == HIGHCREST_BANNER || p.aura != Aura::NONE {
        Some("Aura")
    } else if p.crit.0 > 0. {
        Some("Critical strike")
    } else if p.bash.0 > 0. {
        Some("Bash")
    } else if p.cleave.0 > 0. {
        Some("Cleave")
    } else if p.true_strike {
        Some("True strike")
    } else if ITEMS[k].stats.evasion > 0. {
        Some("Evasion")
    } else {
        None
    }
}

// ---------------------------------------------------------------- shops

/// The kinds of shop on the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    /// Each team's fountain shop (sells every `AT_BASE` item; its own team only).
    Base,
    /// A small lane-side shop either team may use (`AT_SIDE` items).
    Side,
    /// A shop deep in the jungle, either team (`AT_HIDDEN` items).
    Hidden,
}

/// Reach of a side or hidden shop (the base shop's is `sim::SHOP_RADIUS`).
pub const SITE_RADIUS: f32 = 360.;

/// The shops away from the fountains: (kind, where).
///
/// The two side shops are barges moored on the river line just past the top and
/// bottom lanes' bridges, toward the map corner: on the line itself, so either
/// team walks exactly as far to them; within reach of the lane's bend but off the
/// bridge deck; far from the river boss's pit (3700, 3700) in the bottom river.
///
/// The hidden shops are a mirrored pair (x and y swapped), one deep in each
/// team's top jungle, over 800 from every lane, between its hard and large camps
/// (about 300 from each camp's centre, so its reach just touches their clearings;
/// creatures only fight back when struck, so shopping never wakes them): on flat
/// ground at the lanes' level, clear of the jungle plateaus and their cliffs, the
/// river's low ground and the Gloamwell's pool and its banks (the pool's slope
/// covers the first spot, (1500, 1880), so the stall moved here), and off the
/// camp clearings and footpaths. Trees keep a clearing round every site
/// (`terrain.rs`). `shop_sites_are_open_and_clear` checks all of this that the
/// map here knows.
pub const SHOP_SITES: [(Site, Vec2); 4] = [
    (Site::Side, vec2(360., 360.)),
    (Site::Side, vec2(4440., 4440.)),
    (Site::Hidden, vec2(1275., 2350.)),
    (Site::Hidden, vec2(2350., 1275.)),
];

/// The shops a client marks on the map: every site plus both fountains.
pub fn sites() -> impl Iterator<Item = (Site, Vec2)> {
    [
        (Site::Base, crate::contract::fountain(0)),
        (Site::Base, crate::contract::fountain(1)),
    ]
    .into_iter()
    .chain(SHOP_SITES)
}

/// Bit for `Item::sold` of a site.
pub const fn site_bit(s: Site) -> u8 {
    match s {
        Site::Base => AT_BASE,
        Site::Side => AT_SIDE,
        Site::Hidden => AT_HIDDEN,
    }
}

// ---------------------------------------------------------------- builds

/// Entries of a `BUILDS` row before the boots: the starting consumable and
/// two early components.
pub const BUILD_EARLY: usize = 3;

/// Recommended items per hero (`HEROES` order), in buying order: the starting
/// consumable, two early components for the lane (each goes into a later
/// item), the boots, then the completed items. The shop shows them; bots
/// build them (see `bot_items.rs`).
pub const BUILDS: [[usize; 8]; 16] = [
    // Windra: ranged agility carry
    [
        DAWNMILK_FLASK,
        THIRST_FANG,
        GALEFEATHER_SASH,
        HASTEWEAVE_BOOTS,
        GLOAMFANG_SABER,
        RUSHGALE_STRIDERS,
        DAWNSPLITTER,
        HORIZON_GLAIVE,
    ],
    // Svardan: melee strength tank
    [
        DAWNMILK_FLASK,
        QUICKTHORN_GLOVES,
        DUSKHIDE_VEST,
        GALEBORNE_GREAVES,
        CAIRNSTONE_MANTLE,
        RAMPART_GREAVES,
        BRIGHTIRON_CLEAVER,
        SOVEREIGN_CUIRASS,
    ],
    // Rylith: caster support with a team-fight aura
    [
        DAWNMILK_FLASK,
        ASTRAL_ORB,
        MOONDEW_BEAD,
        SUNSTRIDE_SABATONS,
        DUSKGLASS_DIADEM,
        HIGHCREST_BANNER,
        WELLSPRING_SABATONS,
        DAWNCHIME_CENSER,
    ],
    // Tor: initiator with an aura for the siege
    [
        DAWNMILK_FLASK,
        CAIRN_BELT,
        DUSKHIDE_VEST,
        GALEBORNE_GREAVES,
        CAIRNSTONE_MANTLE,
        BLINK_DAGGER,
        RAMPART_GREAVES,
        SOVEREIGN_CUIRASS,
    ],
    // Mortessa: assassin
    [
        DAWNMILK_FLASK,
        EMBER_BLADE,
        GALEFEATHER_SASH,
        HASTEWEAVE_BOOTS,
        GLOAMFANG_SABER,
        WAYGLASS,
        RUSHGALE_STRIDERS,
        BLOODMOON_FANG,
    ],
    // Embra: nuker
    [
        DAWNMILK_FLASK,
        ASTRAL_ORB,
        MOONDEW_BEAD,
        SUNSTRIDE_SABATONS,
        DUSKGLASS_DIADEM,
        WAYGLASS,
        ARCFLARE_WAND,
        WELLSPRING_SABATONS,
    ],
    // Sylvarch: support
    [
        DAWNMILK_FLASK,
        DEWLEAF_SPRIG,
        DUSKHIDE_VEST,
        SUNSTRIDE_SABATONS,
        HEARTHWARD,
        HIGHCREST_BANNER,
        WELLSPRING_SABATONS,
        FROSTVEIL_HALO,
    ],
    // Mogrul: melee carry
    [
        DAWNMILK_FLASK,
        THIRST_FANG,
        DUSKHIDE_VEST,
        HASTEWEAVE_BOOTS,
        GLOAMFANG_SABER,
        BRIGHTIRON_CLEAVER,
        OATHBLOOD_OFFERING,
        STONEFALL_MAUL,
    ],
    // Malvessa: disabler
    [
        DAWNMILK_FLASK,
        ASTRAL_ORB,
        MOONDEW_BEAD,
        SUNSTRIDE_SABATONS,
        HUSHFALL_SCEPTER,
        TWINLIGHT_MIRROR,
        WYRDWOOD_STAFF,
        WELLSPRING_SABATONS,
    ],
    // Kardun: artillery
    [
        DAWNMILK_FLASK,
        DEWLEAF_SPRIG,
        CAIRN_BELT,
        GALEBORNE_GREAVES,
        CLEARWATER,
        HUSHFALL_SCEPTER,
        HORIZON_GLAIVE,
        RAMPART_GREAVES,
    ],
    // Shendra: ganker, her spells scale with ability power
    [
        DAWNMILK_FLASK,
        FOCUS_PRISM,
        ASTRAL_ORB,
        HASTEWEAVE_BOOTS,
        DUSKGLASS_DIADEM,
        WAYGLASS,
        CAIRNSTONE_MANTLE,
        ARCFLARE_WAND,
    ],
    // Tresdar: melee carry (Duel wins whet the glaive)
    [
        DAWNMILK_FLASK,
        THIRST_FANG,
        QUICKTHORN_GLOVES,
        HASTEWEAVE_BOOTS,
        GLOAMFANG_SABER,
        HORIZON_GLAIVE,
        RUSHGALE_STRIDERS,
        DAWNSPLITTER,
    ],
    // Vitrael: controller
    [
        DAWNMILK_FLASK,
        FOCUS_PRISM,
        STARLIT_TORC,
        SUNSTRIDE_SABATONS,
        WAYGLASS,
        DUSKGLASS_DIADEM,
        FROSTVEIL_HALO,
        WELLSPRING_SABATONS,
    ],
    // Dazelle: save support
    [
        DAWNMILK_FLASK,
        DEWLEAF_SPRIG,
        BASTION_PLATE,
        SUNSTRIDE_SABATONS,
        CLEARWATER,
        DAWNCHIME_CENSER,
        EMBERVEIL_CLOAK,
        WELLSPRING_SABATONS,
    ],
    // Bramgar: melee carry, his bear splits the lanes
    [
        DAWNMILK_FLASK,
        THIRST_FANG,
        QUICKTHORN_GLOVES,
        HASTEWEAVE_BOOTS,
        GLOAMFANG_SABER,
        STONEFALL_MAUL,
        OATHBLOOD_OFFERING,
        BRIGHTIRON_CLEAVER,
    ],
    // Vespera: caster, her Familiars hold the ground
    [
        DAWNMILK_FLASK,
        ASTRAL_ORB,
        MOONDEW_BEAD,
        SUNSTRIDE_SABATONS,
        DUSKGLASS_DIADEM,
        TWINLIGHT_MIRROR,
        ARCFLARE_WAND,
        WELLSPRING_SABATONS,
    ],
];

// ---------------------------------------------------------------- docs

/// The item tables of docs/items.md, built from `ITEMS` and `BUILDS`: (marker tag,
/// table). The test `docs_tables_are_the_sim` keeps the file in step
/// (`ECLIPSE_WRITE_DOCS=1` rewrites it).
pub fn docs_item_tables() -> Vec<(&'static str, String)> {
    let name = |k: usize| ITEMS[k].name;
    let names = |ks: &mut dyn Iterator<Item = usize>| ks.map(name).collect::<Vec<_>>().join(", ");
    let tier_name = |k: usize| match tier(k) {
        Tier::Basic => "basic",
        Tier::Upgrade => "upgrade",
        Tier::Final => "final",
        Tier::Consumable => "consumable",
    };
    // completed items, cheapest first
    let mut done: Vec<usize> = (0..ITEM_KINDS)
        .filter(|&k| ITEMS[k].category == Category::Upgrade)
        .collect();
    done.sort_by_key(|&k| (full_cost(k), k));

    let mut basics = String::from(
        "| Item | Shelf | Cost | Gives | Builds into |\n| --- | --- | ---: | --- | --- |\n",
    );
    for k in (0..ITEM_KINDS).filter(|&k| ITEMS[k].category == Category::Basic) {
        basics += &format!(
            "| {} | {} | {} | {} | {} |\n",
            name(k),
            SHELF_NAMES[shelf(k)],
            ITEMS[k].cost,
            ITEMS[k].text,
            names(&mut builds_into(k)),
        );
    }

    let mut completed =
        String::from("| Item | Shelf | Tier | Total | Recipe | Parts | Gives |\n| --- | --- | --- | ---: | ---: | --- | --- |\n");
    for &k in &done {
        let parts: Vec<&str> = ITEMS[k].parts.iter().map(|&p| name(p)).collect();
        completed += &format!(
            "| {} | {} | {} | {} | {} | {} | {} |\n",
            name(k),
            SHELF_NAMES[shelf(k)],
            tier_name(k),
            full_cost(k),
            ITEMS[k].cost,
            parts.join(" + "),
            ITEMS[k].text,
        );
    }

    let mut consumables = String::from("| Item | Cost | Does |\n| --- | ---: | --- |\n");
    for k in (0..ITEM_KINDS).filter(|&k| ITEMS[k].category == Category::Consumable) {
        consumables += &format!("| {} | {} | {} |\n", name(k), ITEMS[k].cost, ITEMS[k].text);
    }

    fn tree(k: usize, depth: usize, out: &mut String) {
        let pad = "  ".repeat(depth);
        let it = &ITEMS[k];
        if it.parts.is_empty() {
            *out += &format!("{pad}- {} ({} g)\n", it.name, it.cost);
            return;
        }
        *out += &format!("{pad}- **{}** ({} g in all)\n", it.name, full_cost(k));
        for &p in it.parts {
            tree(p, depth + 1, out);
        }
        *out += &format!("{pad}  - recipe {} g\n", it.cost);
    }
    let mut recipes = String::new();
    for &k in &done {
        tree(k, 0, &mut recipes);
    }

    let mut actives =
        String::from("| Item | Active | Cooldown | Sound |\n| --- | --- | ---: | --- |\n");
    for (n, &k) in ACTIVE_ITEMS.iter().enumerate() {
        let act = ITEMS[k].active.map_or("", |u| u.name());
        actives += &format!(
            "| {} | {act} | {} s | `{}` |\n",
            name(k),
            ITEM_COOLDOWN[n],
            item_sound(k)
        );
    }

    let mut builds = String::from(
        "| Hero | Start | Early parts | Boots | Then |\n| --- | --- | --- | --- | --- |\n",
    );
    for (h, b) in BUILDS.iter().enumerate() {
        builds += &format!(
            "| {} | {} | {} | {} | {} |\n",
            crate::contract::HEROES[h],
            name(b[0]),
            names(&mut b[1..BUILD_EARLY].iter().copied()),
            name(b[BUILD_EARLY]),
            names(&mut b[BUILD_EARLY + 1..].iter().copied()),
        );
    }

    vec![
        ("item-basics", basics),
        ("item-completed", completed),
        ("item-consumables", consumables),
        ("item-recipes", recipes),
        ("item-actives", actives),
        ("item-builds", builds),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_sits_on_one_shelf_in_tree_order() {
        for k in 0..ITEM_KINDS {
            let on = SHELVES.iter().filter(|s| s.contains(&k)).count();
            assert_eq!(on, 1, "{} is on {on} shelves", ITEMS[k].name);
        }
        let rank = |k: usize| match tier(k) {
            Tier::Basic => 0,
            Tier::Upgrade => 1,
            Tier::Final => 2,
            Tier::Consumable => 3,
        };
        for (s, items) in SHELVES.iter().enumerate() {
            assert!(
                items.windows(2).all(|w| rank(w[0]) <= rank(w[1])),
                "the {} shelf mixes its tiers",
                SHELF_NAMES[s]
            );
        }
        // the boots branch: every upgrade of Swift Boots is boots, and each of
        // them leads on to a final pair with an active
        let first: Vec<usize> = builds_into(SWIFT_BOOTS).collect();
        assert!(first.len() >= 3);
        let finals: Vec<usize> = first.iter().flat_map(|&b| builds_into(b)).collect();
        assert!(finals.len() >= 3, "{} boots finals", finals.len());
        for &k in first.iter().chain(&finals) {
            assert!(ITEMS[k].boots && shelf(k) == 0, "{}", ITEMS[k].name);
        }
        for &k in &finals {
            assert_eq!(tier(k), Tier::Final);
            assert!(ITEMS[k].active.is_some(), "{} has no active", ITEMS[k].name);
        }
        // three boots finals with three different actives
        let mut acts: Vec<&str> = finals
            .iter()
            .filter_map(|&k| ITEMS[k].active)
            .map(Use::name)
            .collect();
        acts.dedup();
        assert!(acts.len() >= 3);
        // every completed item says what it does in one line
        for k in 0..ITEM_KINDS {
            assert!(!brief(k).is_empty() && brief(k).len() <= ITEMS[k].text.len());
        }
    }

    fn multiset(parts: &[usize]) -> [usize; ITEM_KINDS] {
        let mut m = [0; ITEM_KINDS];
        for &p in parts {
            m[p] += 1;
        }
        m
    }

    #[test]
    fn the_tree_has_2015_depth() {
        let count = |c: Category| ITEMS.iter().filter(|it| it.category == c).count();
        let basics = ITEMS
            .iter()
            .filter(|it| it.category == Category::Basic && it.sold & AT_HIDDEN == 0)
            .count();
        assert!(basics >= 12, "{basics} basic components");
        assert!(
            count(Category::Upgrade) >= 20,
            "{} completed items",
            count(Category::Upgrade)
        );
        let actives = ITEMS
            .iter()
            .filter(|it| it.category == Category::Upgrade && it.active.is_some())
            .count();
        assert!(actives >= 8, "{actives} completed items with an active");
        assert!(count(Category::Consumable) >= 3);
        // names are unique
        for a in 0..ITEM_KINDS {
            for b in a + 1..ITEM_KINDS {
                assert_ne!(ITEMS[a].name, ITEMS[b].name);
            }
        }
    }

    #[test]
    fn recipes_are_well_formed() {
        for k in 0..ITEM_KINDS {
            let it = &ITEMS[k];
            match it.category {
                Category::Upgrade => {
                    assert!(
                        (2..=3).contains(&it.parts.len()),
                        "{} has {} parts",
                        it.name,
                        it.parts.len()
                    );
                    assert!(it
                        .parts
                        .iter()
                        .all(|&p| p != k && ITEMS[p].category != Category::Consumable));
                    assert!(depth(k) <= 2, "{} is too deep", it.name);
                    // a completed item gives at least what its parts give
                    let mut sum = ItemStats::ZERO;
                    for &p in it.parts {
                        let s = ITEMS[p].stats;
                        sum.damage += s.damage;
                        sum.health += s.health;
                        sum.mana += s.mana;
                        sum.power += s.power;
                        sum.strength += s.strength;
                        sum.agility += s.agility;
                        sum.intelligence += s.intelligence;
                        sum.armor += s.armor;
                        sum.attack_speed += s.attack_speed;
                        sum.hp_regen += s.hp_regen;
                        sum.mana_regen += s.mana_regen;
                        sum.lifesteal += s.lifesteal;
                        sum.evasion += s.evasion;
                        sum.speed = sum.speed.max(s.speed);
                    }
                    let s = it.stats;
                    let pairs = [
                        (s.damage, sum.damage),
                        (s.health, sum.health),
                        (s.mana, sum.mana),
                        (s.power, sum.power),
                        (s.strength, sum.strength),
                        (s.agility, sum.agility),
                        (s.intelligence, sum.intelligence),
                        (s.armor, sum.armor),
                        (s.attack_speed, sum.attack_speed),
                        (s.hp_regen, sum.hp_regen),
                        (s.mana_regen, sum.mana_regen),
                        (s.lifesteal, sum.lifesteal),
                        (s.evasion, sum.evasion),
                        (s.speed, sum.speed),
                    ];
                    // stats may move into an attribute (Plate's health into
                    // strength) but the item must be worth at least its parts
                    let worth = |s: &ItemStats| {
                        s.damage * 30.
                            + s.health * 2.
                            + s.mana * 1.5
                            + s.power * 12.
                            + (s.strength + s.agility + s.intelligence) * 38.
                            + s.armor * 100.
                            + s.attack_speed * 1500.
                            + s.hp_regen * 90.
                            + s.mana_regen * 100.
                            + s.lifesteal * 3500.
                            + s.evasion * 5000.
                            + s.speed * 8.
                            + s.cooldown * 3000.
                    };
                    let mut parts_cd = 0.;
                    for &p in it.parts {
                        parts_cd += ITEMS[p].stats.cooldown;
                    }
                    sum.cooldown = parts_cd;
                    let a = it.passive.aura;
                    let aura_worth = a.ally_damage_pct * 5000.
                        + a.ally_lifesteal * 3500.
                        + a.ally_mana_regen * 100.
                        + a.ally_hp_regen * 90.
                        + a.ally_armor * 100.
                        + a.ally_attack_speed * 1500.
                        + a.ally_spell_resist * 3000.
                        + a.enemy_armor * 100.;
                    assert!(
                        worth(&s) + aura_worth >= worth(&sum),
                        "{} gives less than its parts ({:?})",
                        it.name,
                        pairs
                    );
                }
                _ => assert!(it.parts.is_empty()),
            }
            assert!(full_cost(k) > 0);
        }
    }

    #[test]
    fn no_recipe_hides_inside_another() {
        // a recipe whose parts are a sub-multiset of another's would let one
        // build steal the other's parts
        for a in 0..ITEM_KINDS {
            for b in 0..ITEM_KINDS {
                if a == b || ITEMS[a].parts.is_empty() || ITEMS[b].parts.is_empty() {
                    continue;
                }
                let (ma, mb) = (multiset(ITEMS[a].parts), multiset(ITEMS[b].parts));
                let inside = (0..ITEM_KINDS).all(|k| ma[k] <= mb[k]);
                assert!(!inside, "{} sits inside {}", ITEMS[a].name, ITEMS[b].name);
            }
        }
    }

    #[test]
    fn actives_have_cooldowns_and_sounds() {
        assert_eq!(ACTIVE_ITEMS[..3], [CLEARWATER, WAYGLASS, HEARTHWARD]);
        for (n, &k) in ACTIVE_ITEMS.iter().enumerate() {
            assert!(ITEMS[k].active.is_some());
            assert!(ITEM_COOLDOWN[n] > 0.);
            assert_eq!(active_slot(k), Some(n));
            assert!(!item_sound(k).is_empty());
        }
    }

    #[test]
    fn mid_tier_boot_actives_feed_their_final_upgrades() {
        for (mid, upgrade, active, cooldown, sound) in [
            (
                HASTEWEAVE_BOOTS,
                RUSHGALE_STRIDERS,
                Use::Quickstep,
                24.,
                "dash",
            ),
            (
                SUNSTRIDE_SABATONS,
                WELLSPRING_SABATONS,
                Use::Welltap,
                48.,
                "pearl",
            ),
            (
                GALEBORNE_GREAVES,
                RAMPART_GREAVES,
                Use::Steadfast,
                34.,
                "shield",
            ),
        ] {
            assert_eq!(ITEMS[mid].active, Some(active));
            assert_eq!(ITEMS[mid].active.map(Use::name), Some(active.name()));
            assert!(ITEMS[upgrade].parts.contains(&mid));
            assert_eq!(ITEM_COOLDOWN[active_slot(mid).unwrap()], cooldown);
            assert_eq!(item_sound(mid), sound);
        }
    }

    #[test]
    fn builds_are_buyable() {
        for b in BUILDS {
            assert_eq!(ITEMS[b[0]].category, Category::Consumable);
            // each early component goes into a later item of the same build
            for &e in &b[1..BUILD_EARLY] {
                assert_eq!(ITEMS[e].category, Category::Basic);
                let later = &b[BUILD_EARLY..];
                assert!(
                    later.iter().any(|&u| contains(u, e)),
                    "{} goes nowhere",
                    ITEMS[e].name
                );
            }
            assert!(ITEMS[b[BUILD_EARLY]].boots);
            for &k in &b[BUILD_EARLY..] {
                assert!(
                    ITEMS[k].category == Category::Upgrade || k == BLINK_DAGGER,
                    "{}",
                    ITEMS[k].name
                );
            }
        }
    }
}
