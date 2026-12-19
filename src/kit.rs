//! Every ability's numbers, per hero and slot (in `HEROES` and Q W E R order), as data
//! the clients can show: how it is aimed (the aim preview), its cast range, dash reach
//! and area, and the values its tooltip lists (per rank, with ability power and attack
//! damage scaling).
//!
//! `Game::fire` and friends in `sim.rs` run the abilities. The tests at the bottom cast
//! every ability at every rank in a quiet sim and check each number here against what
//! the sim then does (damage dealt, status timers, zones, summons, distances), so a
//! tooltip can't drift from the game: change a number in `sim.rs` and those tests name
//! the row to update.

/// How an ability is aimed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    /// A line from the caster toward the cursor, `range` long, `radius` half-wide.
    Line,
    /// A 60 degree cone toward the cursor, `range` long.
    Cone,
    /// Lands on the aimed point. Beyond `range` the caster walks into range first.
    Point,
    /// Moves the caster toward the cursor, as far as `reach` allows (no walking).
    Dash,
    /// Cast on the enemy nearest the aim point. Beyond `range` the caster walks first.
    Unit,
    /// Goes off at once around (or on) the caster; `radius` 0 for a buff.
    SelfCast,
    /// Cast on the allied hero nearest the aim point (see `sim::is_ally_target`).
    /// Beyond `range` the caster walks first.
    Ally,
    /// Never cast: learned ranks strengthen an always-on effect (`sim::is_passive`).
    Passive,
}

/// What a value measures, for formatting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Measure {
    Flat,
    Seconds,
    /// A fraction (0.25 shows as 25%).
    Percent,
    Distance,
}

/// Which part of the sim a value describes (the tests read it there).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    /// Damage to an enemy caught by the ability (on impact for missiles and delayed strikes).
    Hit,
    Stun,
    Root,
    Silence,
    /// Slow fraction and duration on an enemy caught by it.
    Slow,
    SlowTime,
    /// The lasting area it leaves: damage per pulse, damage or healing per second, slow
    /// fraction, seconds it lasts.
    ZonePulse,
    ZoneRate,
    ZoneHealRate,
    ZoneSlow,
    ZoneTime,
    /// Damage per second of the damage over time it applies.
    DotRate,
    /// Health restored to the caster (and allied heroes nearby).
    Heal,
    /// Fraction of the damage dealt the caster heals.
    HealShare,
    Shield,
    ShieldTime,
    /// Haste: seconds, move speed fraction, attack speed fraction.
    Haste,
    HasteMove,
    HasteAttack,
    Armor,
    ArmorTime,
    Thorns,
    Invis,
    Ambush,
    Venom,
    VenomRate,
    Frenzy,
    Lifesteal,
    Rage,
    RageDamage,
    /// Seconds before a delayed strike or a lobbed missile lands.
    Delay,
    /// Seconds until a mark detonates, and its base damage.
    Mark,
    MarkBase,
    /// How much more the caster's attacks deal to the marked enemy (a fraction).
    MarkAmp,
    SummonHealth,
    SummonDamage,
    SummonTime,
    /// How far it shoves an enemy.
    Knock,
    /// How far the caster travels.
    Reach,
    /// Extra damage an enemy takes from everything (Refraction), as a fraction.
    Amp,
    /// Cleave: seconds, and the share of each attack that cleaves.
    CleaveTime,
    Cleave,
    /// Seconds before an ally is lifted to the caster (no ability lifts an ally today).
    Lift,
    /// Whetted Edge: attack damage per notch.
    Edge,
    /// Seconds the enemy is taunted (Berserker's Call, Duel).
    Taunt,
    /// Seconds the enemy is hexed: no attacks, spells or items.
    Hex,
    /// Seconds the ally can't die (Hallowed Grave).
    Grave,
    /// Health at or below which an enemy is executed outright (Culling Blade).
    Execute,
    /// Seconds the enemy is feared: it runs from the caster (Savage Roar).
    Fear,
    /// Attack speed fraction taken from the enemy (Grave Chill).
    AttackSlow,
    /// Health the caster gains in its new form (True Form).
    FormHealth,
    /// Damage each stored soul adds (Soul Assumption), and the most it stores.
    SoulDamage,
    SoulCap,
    /// Gravekeeper's Cloak: damage each layer cuts, and seconds for one to return.
    CloakCut,
    CloakRecharge,
}

impl Probe {
    /// Damage the Gloamwell's Favor raises by `sim::FAVOR_DAMAGE` while the caster's team
    /// holds it: everything the spell itself deals (hits, areas, damage over time, the
    /// bind's step strikes, thorns), not what rides on basic attacks (an ambush, rage
    /// damage) or what a summon's own attacks deal. The test
    /// `favor_raises_exactly_the_favored_damage` checks this against the sim.
    pub fn favored(self) -> bool {
        matches!(
            self,
            Hit | ZonePulse | ZoneRate | DotRate | VenomRate | MarkBase | Thorns
        )
    }
}

/// One tooltip value: `base[rank - 1] + ap * ability power + atk * attack damage`.
#[derive(Clone, Copy, Debug)]
pub struct Stat {
    pub label: &'static str,
    pub probe: Probe,
    pub measure: Measure,
    pub base: [f32; 4],
    pub ap: f32,
    pub atk: f32,
}

impl Stat {
    /// The value at `rank` (1-based; 0 reads as 1) for a hero with this ability power and
    /// attack damage.
    pub fn at(&self, rank: usize, ap: f32, atk: f32) -> f32 {
        self.base[rank.clamp(1, 4) - 1] + self.ap * ap + self.atk * atk
    }
}

/// One ability's aiming and tooltip numbers.
#[derive(Clone, Copy, Debug)]
pub struct Ability {
    pub aim: Aim,
    /// Cast range (`Point`, `Unit`: equals `sim::cast_range`) or length (`Line`, `Cone`);
    /// 0 for the others.
    pub range: f32,
    /// How far a `Dash` carries the caster, per rank (0 otherwise).
    pub reach: [f32; 4],
    /// Area radius where it lands (or round the caster); a line's half width.
    pub radius: f32,
    pub stats: &'static [Stat],
}

use Measure::*;
use Probe::*;

const fn st(label: &'static str, probe: Probe, measure: Measure, base: [f32; 4]) -> Stat {
    Stat {
        label,
        probe,
        measure,
        base,
        ap: 0.,
        atk: 0.,
    }
}

const fn sc(label: &'static str, probe: Probe, base: [f32; 4], ap: f32, atk: f32) -> Stat {
    Stat {
        label,
        probe,
        measure: Flat,
        base,
        ap,
        atk,
    }
}

const fn ab(aim: Aim, range: f32, radius: f32, stats: &'static [Stat]) -> Ability {
    Ability {
        aim,
        range,
        reach: [0.; 4],
        radius,
        stats,
    }
}

const fn passive(stats: &'static [Stat]) -> Ability {
    Ability {
        aim: Aim::Passive,
        range: 0.,
        reach: [0.; 4],
        radius: 0.,
        stats,
    }
}

/// Every hero's four abilities (see `sim::SPELLS` for names and descriptions).
pub const ABILITIES: [[Ability; 4]; 16] = [
    // ---- Windra
    [
        ab(
            Aim::Unit,
            750.,
            40.,
            &[st("Stun", Stun, Seconds, [1.0, 1.4, 1.8, 2.2])],
        ),
        ab(
            Aim::Line,
            900.,
            60.,
            &[sc("Damage", Hit, [110., 170., 230., 290.], 0.9, 0.5)],
        ),
        ab(
            Aim::SelfCast,
            0.,
            0.,
            &[
                st("Duration", Haste, Seconds, [3., 3.5, 4., 4.5]),
                st("Move speed", HasteMove, Percent, [0.4; 4]),
                st("Attack speed", HasteAttack, Percent, [0.4; 4]),
            ],
        ),
        ab(
            Aim::Point,
            1000.,
            300.,
            &[
                sc(
                    "Damage per 0.5 s",
                    ZonePulse,
                    [75., 110., 145., 145.],
                    0.25,
                    0.,
                ),
                st("Slow", ZoneSlow, Percent, [0.3; 4]),
                st("Channel", ZoneTime, Seconds, [3.; 4]),
            ],
        ),
    ],
    // ---- Svardan
    [
        ab(
            Aim::SelfCast,
            0.,
            270.,
            &[
                sc("Damage", Hit, [100., 155., 210., 265.], 0.8, 0.5),
                st("Heals for", HealShare, Percent, [0.1; 4]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            0.,
            &[
                sc("Shield", Shield, [120., 190., 260., 330.], 1.2, 0.),
                st("Duration", ShieldTime, Seconds, [4.; 4]),
            ],
        ),
        ab(
            Aim::Unit,
            600.,
            crate::sim::STORM_RADIUS,
            &[
                sc("Damage", Hit, [90., 140., 190., 240.], 0.7, 0.),
                st("Stun", Stun, Seconds, [1.0, 1.2, 1.4, 1.6]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            0.,
            &[
                st("Bonus damage", RageDamage, Flat, [40., 60., 80., 80.]),
                st("Duration", Rage, Seconds, [8.; 4]),
            ],
        ),
    ],
    // ---- Rylith
    [
        ab(
            Aim::Point,
            800.,
            150.,
            &[
                sc("Damage", Hit, [105., 170., 235., 300.], 1.1, 0.),
                st("Slow", Slow, Percent, [0.25; 4]),
                st("Slow duration", SlowTime, Seconds, [1.5; 4]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            500.,
            &[sc("Heal", Heal, [80., 125., 170., 215.], 1.0, 0.)],
        ),
        ab(
            Aim::Unit,
            550.,
            40.,
            &[
                st("Root", Root, Seconds, [1.2, 1.5, 1.8, 2.1]),
                sc("Damage per second", DotRate, [40., 55., 70., 85.], 0.2, 0.),
            ],
        ),
        ab(
            Aim::Point,
            900.,
            320.,
            &[
                sc("Damage", Hit, [280., 420., 560., 560.], 2.0, 0.),
                st("Delay", Delay, Seconds, [0.8; 4]),
            ],
        ),
    ],
    // ---- Tor
    [
        ab(
            Aim::Unit,
            700.,
            40.,
            &[
                sc("Damage", Hit, [80., 140., 200., 260.], 0.8, 0.),
                st("Stun", Stun, Seconds, [1.0, 1.2, 1.4, 1.6]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            0.,
            &[
                st("Armour", Armor, Flat, [8., 12., 16., 20.]),
                st("Thorns", Thorns, Flat, [20., 30., 40., 50.]),
                st("Duration", ArmorTime, Seconds, [5.; 4]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            300.,
            &[
                sc("Damage", Hit, [60., 100., 140., 180.], 0.6, 0.),
                st("Slow", Slow, Percent, [0.4; 4]),
                st("Slow duration", SlowTime, Seconds, [2.; 4]),
            ],
        ),
        ab(
            Aim::Point,
            800.,
            400.,
            &[
                sc("Pin damage", Hit, [260., 370., 480., 480.], 1.2, 0.),
                st("Pin stun", Stun, Seconds, [1.5, 1.75, 2., 2.]),
                st("Heavy ground", ZoneTime, Seconds, [3.; 4]),
            ],
        ),
    ],
    // ---- Mortessa
    [
        ab(
            Aim::Unit,
            700.,
            40.,
            &[sc("Damage", Hit, [90., 140., 190., 240.], 0.8, 0.6)],
        ),
        ab(
            Aim::Unit,
            800.,
            40.,
            &[
                sc("Damage", Hit, [60., 95., 130., 165.], 0.5, 0.5),
                st("Slow", Slow, Percent, [0.5; 4]),
                st("Slow duration", SlowTime, Seconds, [1.5, 2., 2.5, 3.]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            0.,
            &[
                sc(
                    "Poison per second",
                    VenomRate,
                    [30., 42., 54., 66.],
                    0.1,
                    0.,
                ),
                st("Duration", Venom, Seconds, [6.; 4]),
            ],
        ),
        ab(
            Aim::Unit,
            600.,
            40.,
            &[
                sc("Damage", Hit, [120., 180., 240., 240.], 0.6, 0.6),
                sc("Step strike", MarkBase, [90., 130., 170., 170.], 0.4, 0.6),
                st(
                    "Her attacks on it",
                    MarkAmp,
                    Percent,
                    [0.25, 0.35, 0.45, 0.45],
                ),
                st("Mark", Mark, Seconds, [4.; 4]),
            ],
        ),
    ],
    // ---- Embra
    [
        ab(
            Aim::Point,
            900.,
            220.,
            &[sc("Damage", Hit, [95., 155., 215., 275.], 1.0, 0.)],
        ),
        ab(
            Aim::Point,
            700.,
            250.,
            &[
                sc("Burn per second", ZoneRate, [35., 52., 69., 86.], 0.2, 0.),
                st("Duration", ZoneTime, Seconds, [4.; 4]),
            ],
        ),
        ab(
            Aim::Point,
            crate::sim::LSA_RANGE,
            225.,
            &[
                sc("Damage", Hit, [75., 110., 145., 180.], 0.6, 0.),
                st("Stun", Stun, Seconds, [1.0, 1.2, 1.4, 1.6]),
                st("Delay", Delay, Seconds, [0.5; 4]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            450.,
            &[
                sc("Damage", Hit, [320., 470., 620., 620.], 1.5, 0.),
                st("Slow", Slow, Percent, [0.3; 4]),
                st("Slow duration", SlowTime, Seconds, [2.5; 4]),
            ],
        ),
    ],
    // ---- Sylvarch
    [
        ab(
            Aim::Unit,
            650.,
            40.,
            &[
                st("Root", Root, Seconds, [1.2, 1.6, 2., 2.4]),
                sc("Damage per second", DotRate, [36., 50., 64., 78.], 0.2, 0.),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            450.,
            &[
                sc(
                    "Heal per second",
                    ZoneHealRate,
                    [24., 38., 52., 66.],
                    0.2,
                    0.,
                ),
                st("Duration", ZoneTime, Seconds, [5.; 4]),
            ],
        ),
        ab(
            Aim::Point,
            400.,
            60.,
            &[
                sc(
                    "Treant health",
                    SummonHealth,
                    [380., 520., 660., 800.],
                    2.0,
                    0.,
                ),
                sc("Treant damage", SummonDamage, [22., 32., 42., 52.], 0.3, 0.),
                st("Lasts", SummonTime, Seconds, [25.; 4]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            600.,
            &[
                sc("Damage", Hit, [240., 350., 460., 460.], 1.2, 0.),
                st("Root", Root, Seconds, [1.75, 2.25, 2.75, 2.75]),
            ],
        ),
    ],
    // ---- Mogrul
    [
        ab(
            Aim::SelfCast,
            0.,
            250.,
            &[
                sc(
                    "Damage per second",
                    ZoneRate,
                    [88., 132., 176., 220.],
                    0.4,
                    0.,
                ),
                st("Duration", ZoneTime, Seconds, [2.; 4]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            0.,
            &[
                st("Attack speed", HasteAttack, Percent, [0.5, 0.65, 0.8, 0.95]),
                st("Lifesteal", Lifesteal, Percent, [0.3, 0.35, 0.4, 0.45]),
                st("Duration", Frenzy, Seconds, [5.; 4]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            crate::sim::CALL_RADIUS,
            &[
                st("Taunt", Taunt, Seconds, [1.6, 2.0, 2.4, 2.8]),
                st("Armour", Armor, Flat, [12., 16., 20., 24.]),
            ],
        ),
        ab(
            Aim::Unit,
            200.,
            40.,
            &[
                st(
                    "Executes at or below",
                    Execute,
                    Flat,
                    [250., 350., 450., 450.],
                ),
                sc("Damage", Hit, [150., 250., 300., 300.], 1., 0.),
            ],
        ),
    ],
    // ---- Malvessa
    [
        ab(
            Aim::Unit,
            700.,
            40.,
            &[
                sc("Damage", Hit, [100., 160., 220., 280.], 0.9, 0.),
                st("Heals for", HealShare, Percent, [0.5; 4]),
            ],
        ),
        ab(
            Aim::Unit,
            600.,
            40.,
            &[
                st("Hex", Hex, Seconds, [1.5, 2., 2.5, 3.]),
                st("Slow", Slow, Percent, [0.5; 4]),
            ],
        ),
        ab(
            Aim::Line,
            800.,
            80.,
            &[
                sc("Damage", Hit, [80., 130., 180., 230.], 0.7, 0.),
                st("Stun", Stun, Seconds, [1.0, 1.25, 1.5, 1.75]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            500.,
            &[
                sc(
                    "Damage per strike",
                    ZonePulse,
                    [55., 80., 105., 105.],
                    0.3,
                    0.,
                ),
                st("Duration", ZoneTime, Seconds, [6.; 4]),
            ],
        ),
    ],
    // ---- Kardun
    [
        ab(
            Aim::Cone,
            500.,
            60.,
            &[
                sc("Damage", Hit, [80., 130., 180., 230.], 0.8, 0.),
                st("Knockback", Knock, Distance, [160.; 4]),
                st("Silence", Silence, Seconds, [1.0, 1.25, 1.5, 1.75]),
            ],
        ),
        ab(
            Aim::Point,
            750.,
            220.,
            &[
                sc("Damage", Hit, [60., 100., 140., 180.], 0.7, 0.),
                st("Stun", Stun, Seconds, [0.7, 0.8, 0.9, 1.0]),
                st("Delay", Delay, Seconds, [0.5; 4]),
            ],
        ),
        ab(
            Aim::Point,
            crate::sim::SHRAPNEL_RANGE,
            300.,
            &[
                sc("Damage per second", ZoneRate, [25., 40., 55., 70.], 0.2, 0.),
                st("Slow", ZoneSlow, Percent, [0.15, 0.2, 0.25, 0.3]),
                st("Duration", ZoneTime, Seconds, [6.; 4]),
            ],
        ),
        ab(
            Aim::Point,
            2500.,
            300.,
            &[
                sc("Damage", Hit, [300., 450., 600., 600.], 1.5, 0.),
                st("Delay", Delay, Seconds, [1.5; 4]),
            ],
        ),
    ],
    // ---- Shendra
    [
        ab(
            Aim::Unit,
            600.,
            40.,
            &[
                sc("Damage", Hit, [100., 160., 220., 280.], 0.8, 0.),
                st("Stun", Stun, Seconds, [1.2, 1.3, 1.4, 1.5]),
            ],
        ),
        ab(
            Aim::Line,
            800.,
            55.,
            &[
                sc("Damage", Hit, [80., 125., 170., 215.], 0.7, 0.),
                st("Slow", Slow, Percent, [0.25; 4]),
                st("Slow duration", SlowTime, Seconds, [2.; 4]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            325.,
            &[st("Silence", Silence, Seconds, [1., 1.25, 1.5, 1.75])],
        ),
        ab(
            Aim::Unit,
            900.,
            40.,
            &[st("Daze", Stun, Seconds, [0.6, 0.8, 1.0, 1.0])],
        ),
    ],
    // ---- Tresdar
    [
        ab(
            Aim::Cone,
            325.,
            0.,
            &[sc("Damage", Hit, [60., 95., 130., 165.], 0.4, 0.7)],
        ),
        ab(
            Aim::SelfCast,
            0.,
            0.,
            &[
                sc("Heal", Heal, [80., 120., 160., 200.], 0.5, 0.),
                st("Attack speed", HasteAttack, Percent, [0.4, 0.5, 0.6, 0.7]),
                st("Duration", Haste, Seconds, [4.; 4]),
            ],
        ),
        passive(&[st(
            "Attack damage per notch",
            Edge,
            Flat,
            [0.7, 0.95, 1.2, 1.4],
        )]),
        ab(
            Aim::Unit,
            200.,
            40.,
            &[st("Duel", Taunt, Seconds, [3., 3.75, 4.5, 4.5])],
        ),
    ],
    // ---- Vitrael
    [
        ab(
            Aim::Point,
            800.,
            175.,
            &[
                sc("Damage", Hit, [90., 140., 190., 240.], 0.8, 0.),
                st("Root", Root, Seconds, [1., 1.2, 1.4, 1.6]),
                st("Delay", Delay, Seconds, [0.5; 4]),
            ],
        ),
        ab(
            Aim::Point,
            800.,
            0.,
            &[st("Duration", ZoneTime, Seconds, [3., 3.5, 4., 4.5])],
        ),
        ab(
            Aim::Point,
            750.,
            275.,
            &[
                st("Slow", ZoneSlow, Percent, [0.25; 4]),
                st("Damage taken", Amp, Percent, [0.1, 0.14, 0.18, 0.22]),
                st("Duration", ZoneTime, Seconds, [4.; 4]),
            ],
        ),
        ab(
            Aim::Point,
            800.,
            330.,
            &[
                sc("Damage", Hit, [150., 250., 350., 350.], 1., 0.),
                st("Duration", ZoneTime, Seconds, [2.5, 3., 3.5, 3.5]),
            ],
        ),
    ],
    // ---- Dazelle
    [
        ab(
            Aim::Line,
            700.,
            70.,
            &[
                sc("Damage", Hit, [80., 125., 170., 215.], 0.8, 0.),
                st("Shove", Knock, Distance, [140.; 4]),
                st("Daze", Stun, Seconds, [0.5, 0.6, 0.7, 0.8]),
            ],
        ),
        ab(
            Aim::Ally,
            750.,
            40.,
            &[
                sc("Shield", Shield, [130., 200., 270., 340.], 1., 0.),
                st("Duration", ShieldTime, Seconds, [4.; 4]),
            ],
        ),
        ab(
            Aim::Ally,
            750.,
            40.,
            &[st("Can't die for", Grave, Seconds, [2.5, 3., 3.5, 4.])],
        ),
        ab(
            Aim::SelfCast,
            0.,
            700.,
            &[
                sc("Shield", Shield, [220., 340., 460., 460.], 1.5, 0.),
                st("Duration", ShieldTime, Seconds, [5.; 4]),
            ],
        ),
    ],
    // ---- Bramgar
    [
        ab(
            Aim::SelfCast,
            0.,
            0.,
            &[
                st("Bear health", SummonHealth, Flat, crate::sim::BEAR_HP),
                st("Bear damage", SummonDamage, Flat, crate::sim::BEAR_DAMAGE),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            0.,
            &[
                st("Attack speed", HasteAttack, Percent, crate::sim::LINK_AS),
                st("Lifesteal", Lifesteal, Percent, crate::sim::LINK_STEAL),
                st("Duration", Haste, Seconds, crate::sim::LINK_TIME),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            crate::sim::ROAR_RADIUS,
            &[
                sc("Damage", Hit, crate::sim::ROAR_DAMAGE, 0.5, 0.),
                st("Fear", Fear, Seconds, crate::sim::ROAR_FEAR),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            0.,
            &[
                st("Bonus health", FormHealth, Flat, crate::sim::TRUE_FORM_HP),
                st("Armor", Armor, Flat, crate::sim::TRUE_FORM_ARMOR),
                st("Cleave", Cleave, Percent, [crate::sim::TRUE_FORM_CLEAVE; 4]),
                st("Duration", ArmorTime, Seconds, crate::sim::TRUE_FORM_TIME),
            ],
        ),
    ],
    // ---- Vespera
    [
        ab(
            Aim::Unit,
            650.,
            40.,
            &[
                st("Slow", Slow, Percent, crate::sim::CHILL_SLOW),
                st("Attack slow", AttackSlow, Percent, crate::sim::CHILL_AS),
                st("Duration", SlowTime, Seconds, [crate::sim::CHILL_TIME; 4]),
                st("Speed stolen", HasteMove, Percent, crate::sim::CHILL_SLOW),
            ],
        ),
        ab(
            Aim::Unit,
            900.,
            40.,
            &[
                sc(
                    "Damage",
                    Hit,
                    [crate::sim::SOUL_BASE; 4],
                    crate::sim::SOUL_AP,
                    0.,
                ),
                st("Per soul", SoulDamage, Flat, [crate::sim::SOUL_PER; 4]),
                st("Souls", SoulCap, Flat, [3., 4., 5., 6.]),
            ],
        ),
        passive(&[
            st("Cut per layer", CloakCut, Percent, crate::sim::CLOAK_CUT),
            st(
                "Layer returns",
                CloakRecharge,
                Seconds,
                crate::sim::CLOAK_RECHARGE,
            ),
        ]),
        ab(
            Aim::SelfCast,
            0.,
            0.,
            &[
                st(
                    "Familiar health",
                    SummonHealth,
                    Flat,
                    crate::sim::FAMILIAR_HP,
                ),
                st(
                    "Familiar damage",
                    SummonDamage,
                    Flat,
                    crate::sim::FAMILIAR_DAMAGE,
                ),
            ],
        ),
    ],
];

/// Hero `h`'s ability `slot` (clamped into the table).
pub fn ability(h: usize, slot: usize) -> &'static Ability {
    &ABILITIES[h.min(ABILITIES.len() - 1)][slot.min(3)]
}

/// A number as the docs write it: whole numbers bare, others with up to two decimals.
fn num(v: f32) -> String {
    if (v - v.round()).abs() < 1e-3 {
        format!("{}", v.round() as i64)
    } else {
        let t = format!("{v:.2}");
        t.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

impl Stat {
    /// Its per-rank values as the docs write them, ranks 1 to `ranks` ("95/155/215/275";
    /// one value when every rank shares it), percentages as whole percents, without a
    /// unit.
    pub fn ranks_text(&self, ranks: usize) -> String {
        let k = if self.measure == Percent { 100. } else { 1. };
        let vals: Vec<String> = self.base[..ranks].iter().map(|&v| num(v * k)).collect();
        if vals.iter().all(|v| *v == vals[0]) {
            vals[0].clone()
        } else {
            vals.join("/")
        }
    }

    /// The whole value for the docs: per-rank values, unit, and scaling.
    fn docs_text(&self, ranks: usize) -> String {
        let unit = match self.measure {
            Seconds => " s",
            Percent => "%",
            _ => "",
        };
        let mut t = format!("{} {}{unit}", self.label, self.ranks_text(ranks));
        if self.ap != 0. {
            t += &format!(" + {} AP", num(self.ap));
        }
        if self.atk != 0. {
            t += &format!(" + {} ATK", num(self.atk));
        }
        t
    }
}

/// The spell table of docs/heroes.md (between its `spell-table` markers), generated from
/// `sim::SPELLS` and `ABILITIES`: the test `docs_tables_are_the_sim` keeps the file in
/// step (`ECLIPSE_WRITE_DOCS=1` rewrites it).
pub fn docs_spell_table() -> String {
    let mut out = String::from(
        "| Hero | Key | Spell | Mana | Cooldown | Aim | Range | Radius | Values (rank 1 → 4, R 1 → 3) |\n\
         | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for h in 0..ABILITIES.len() {
        for slot in 0..4 {
            let (name, _, mana, cd) = crate::sim::SPELLS[h][slot];
            let a = ability(h, slot);
            let ranks = crate::sim::MAX_RANK[slot];
            let aim = match a.aim {
                Aim::Line => "line",
                Aim::Cone => "cone",
                Aim::Point => "point",
                Aim::Dash => "dash",
                Aim::Unit => "unit",
                Aim::Ally => "ally",
                Aim::SelfCast => "self",
                Aim::Passive => "passive",
            };
            // a passive is never cast: no mana, no cooldown
            let (mana, cd) = if a.aim == Aim::Passive {
                ("–".to_string(), "–".to_string())
            } else {
                (num(mana), format!("{} s", num(cd)))
            };
            let range = if a.aim == Aim::Dash {
                let r: Vec<String> = a.reach[..ranks].iter().map(|&v| num(v)).collect();
                if r.iter().all(|v| *v == r[0]) {
                    r[0].clone()
                } else {
                    r.join("/")
                }
            } else if a.range > 0. {
                num(a.range)
            } else {
                "–".into()
            };
            let radius = if a.radius > 0. {
                num(a.radius)
            } else {
                "–".into()
            };
            let values: Vec<String> = a.stats.iter().map(|s| s.docs_text(ranks)).collect();
            out += &format!(
                "| {} | {} | {name} | {mana} | {cd} | {aim} | {range} | {radius} | {} |\n",
                crate::contract::HEROES[h],
                ["Q", "W", "E", "R"][slot],
                values.join("; "),
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim;

    /// The aim kinds and ranges here are the sim's: unit-target spells, point spells and
    /// their cast ranges (`sim::cast_range`, the walk-into-range distance), movement
    /// spells (`sim::is_mobility`).
    #[test]
    fn aim_and_ranges_match_the_sim() {
        assert_eq!(ABILITIES.len(), sim::SPELLS.len());
        for h in 0..ABILITIES.len() {
            for s in 0..4 {
                let a = ability(h, s);
                let what = format!("{} ({h}, {s})", sim::SPELLS[h][s].0);
                assert_eq!(
                    a.aim == Aim::Unit,
                    sim::is_unit_target(h, s),
                    "{what}: unit target"
                );
                assert_eq!(
                    a.aim == Aim::Ally,
                    sim::is_ally_target(h, s),
                    "{what}: ally target"
                );
                assert_eq!(
                    a.aim == Aim::Passive,
                    sim::is_passive(h, s),
                    "{what}: passive"
                );
                match a.aim {
                    Aim::Point | Aim::Unit | Aim::Ally => {
                        assert_eq!(sim::cast_range(h, s), Some(a.range), "{what}: cast range")
                    }
                    _ => assert_eq!(sim::cast_range(h, s), None, "{what}: has no cast range"),
                }
                // Phantom Strike and Deathmark blink onto their victim, Nether Swap
                // trades places with it: no hero has a free dash any more
                let moves = a.aim == Aim::Dash || matches!((h, s), (4, 0) | (4, 3) | (10, 3));
                assert_eq!(moves, sim::is_mobility(h, s), "{what}: moves the caster");
                assert_eq!(a.reach != [0.; 4], a.aim == Aim::Dash, "{what}: dash reach");
            }
        }
    }

    use crate::contract::{Game, Kind, SIZE};
    use crate::nav;
    use crate::sim::Order;
    use macroquad::prelude::{vec2, Vec2};

    const DT: f32 = 1. / 30.;
    /// The enemy every ability is cast at: hero row 5, made a Windra (her frame takes
    /// damage unscaled) with health to spare, no attack and no thoughts of its own.
    const DUMMY: usize = 5;
    /// The ally an ally-target ability is cast on (hero row 1, on the caster's side).
    const ALLY: usize = 1;

    /// Open ground for the trials: walkable 900 units along `dir` (and beside that line),
    /// clear of towers and cores (their shots are zeroed anyway).
    fn arena(g: &Game, dir: Vec2) -> Vec2 {
        let open = |p: Vec2| nav::grid().walkable(p);
        let side = vec2(-dir.y, dir.x);
        let mut y = 1000.;
        while y < SIZE - 1000. {
            let mut x = 1000.;
            while x < SIZE - 1000. {
                let c = vec2(x, y);
                let clear = (0..=18).all(|k| {
                    let p = c + dir * (k as f32 * 50.);
                    open(p) && open(p + side * 80.) && open(p - side * 80.)
                });
                let far = g
                    .units
                    .iter()
                    .filter(|u| matches!(u.kind, Kind::Tower | Kind::Core))
                    .all(|u| u.pos.distance(c) > 650. && u.pos.distance(c + dir * 900.) > 650.);
                if clear && far {
                    return c;
                }
                x += 50.;
            }
            y += 50.;
        }
        panic!("no open ground for the ability trials");
    }

    /// What one cast did, read from the sim tick by tick.
    #[derive(Default, Debug)]
    struct Seen {
        fired: bool,
        /// Ability power and attack damage when it went off.
        ap: f32,
        atk: f32,
        /// The dummy's first health loss after the cast went off (the ability, not a
        /// basic attack that may follow), the seconds it took, and the caster's healing
        /// on that tick (regeneration taken out).
        hit: Option<(f32, f32, f32)>,
        /// Health the caster gained on the tick the cast went off (regeneration out).
        heal_now: f32,
        moved: f32,
        pushed: f32,
        stun: f32,
        root: f32,
        silence: f32,
        slow: f32,
        slow_pct: f32,
        mark: f32,
        mark_base: f32,
        mark_amp: f32,
        buff: [f32; 16],
        zone: Option<(f32, f32, f32, f32)>,
        zone_left: f32,
        dot: f32,
        summon: Option<(f32, f32)>,
        summon_life: f32,
        /// Refraction: the most extra damage the dummy was set to take.
        amp: f32,
        /// Cleave seconds and share on the caster.
        cleave: (f32, f32),
        /// Seconds from the cast until the ally was lifted (no ability lifts an ally today).
        lift: Option<f32>,
        /// The longest taunt and hex the dummy was put under, the longest grave
        /// on the one who gets a buff, and whether the dummy died.
        taunt: f32,
        hex: f32,
        grave: f32,
        died: bool,
        /// The dummy's longest fear and attack slow; the caster's form health.
        fear: f32,
        chill_as: f32,
        form_hp: f32,
    }

    /// Cast hero `h`'s ability `slot` at `rank` in a quiet match, with `ap` ability power
    /// (items) and `atk` attack damage, at an enemy placed where the ability lands.
    fn trial(h: usize, slot: usize, rank: usize, power: [usize; 2], atk: f32) -> Seen {
        trial_with(h, slot, rank, power, atk, false)
    }

    /// `trial`, with the caster's team holding the Gloamwell's Favor when `favor`.
    fn trial_with(
        h: usize,
        slot: usize,
        rank: usize,
        power: [usize; 2],
        atk: f32,
        favor: bool,
    ) -> Seen {
        trial_full(h, slot, rank, power, atk, favor, 1e6, 0)
    }

    /// `trial_with`, the dummy starting at `dummy_hp` health and the caster holding
    /// `souls` soul charges.
    #[allow(clippy::too_many_arguments)]
    fn trial_full(
        h: usize,
        slot: usize,
        rank: usize,
        power: [usize; 2],
        atk: f32,
        favor: bool,
        dummy_hp: f32,
        souls: usize,
    ) -> Seen {
        let mut g = Game::with_seed(h, 7);
        if favor {
            g.inner.shrine.favor[0] = 1e6;
        }
        g.inner.next_wave = f32::INFINITY;
        for i in 1..10 {
            g.inner.ex[i].ai_t = 1e6;
        }
        for u in g.units.iter_mut() {
            if matches!(u.kind, Kind::Tower | Kind::Core) {
                u.damage = 0.;
            }
        }
        let dir = vec2(1., -1.).normalize();
        let c = arena(&g, dir);
        let a = ability(h, slot);
        // the caster (the player, no autopilot: nothing picks its next move) holds its
        // ground and can't reach anything with a swing, so only the ability lands
        g.inner.ex[0].order = Order::Hold;
        let me = &mut g.units[0];
        me.pos = c;
        me.range = 1.;
        me.damage = atk;
        me.max_hp = 1e5;
        me.hp = 500.;
        me.max_mana = 1e4;
        me.mana = 1e4;
        me.cd = [0.; 4];
        me.items[5] = power[0];
        me.items[11] = power[1];
        g.inner.ex[0].ranks[slot] = rank;
        g.inner.ex[0].soul_charges = souls;
        let near = match a.aim {
            Aim::Line | Aim::Cone | Aim::SelfCast | Aim::Passive => 200.,
            Aim::Point | Aim::Unit | Aim::Ally => (a.range * 0.6).min(500.),
            Aim::Dash => a.reach[rank - 1],
        };
        let aim = c + dir
            * if a.aim == Aim::Dash {
                near + 300.
            } else {
                near
            };
        for (k, u) in g.units.iter_mut().enumerate() {
            if k >= 1 && k < 10 && k != DUMMY {
                // everyone else far away, by their fountains
                u.pos = if u.team == 0 {
                    vec2(500., 4300.)
                } else {
                    vec2(4300., 500.)
                };
            }
        }
        // beside a dash's landing, not on it (units shove each other apart), still inside
        // its area; well clear of an ally an ally-target spell is cast on
        let beside = match a.aim {
            Aim::Dash => vec2(-dir.y, dir.x) * 100.,
            Aim::Ally => vec2(-dir.y, dir.x) * 300.,
            _ => Vec2::ZERO,
        };
        if a.aim == Aim::Ally {
            let f = &mut g.units[ALLY];
            f.pos = c + dir * near;
            f.damage = 0.;
            f.range = 1.;
            g.inner.ex[ALLY].order = Order::Hold;
        }
        // the one who gets a buff: the ally for ally-target spells, else the caster
        let ben = if a.aim == Aim::Ally { ALLY } else { 0 };
        let ally_at = g.units[ALLY].pos;
        let d = &mut g.units[DUMMY];
        d.kind = Kind::Hero(0);
        d.pos = c + dir * near + beside;
        // a low-health dummy (an execute reading) gets an ordinary pool, so its
        // regeneration stays a trickle
        d.max_hp = if dummy_hp < 1e4 { 2000. } else { 1e6 };
        d.hp = dummy_hp;
        d.damage = 0.;
        d.range = 1.;
        g.update_sight();
        let ex0 = g.units[DUMMY].pos;
        assert!(
            g.cast_by(0, slot, aim),
            "{} rank {rank}: cast refused",
            sim::SPELLS[h][slot].0
        );
        let mut s = Seen::default();
        let mut fired_at = 0.;
        let (mut hp, mut my_hp) = (g.units[DUMMY].hp, g.units[0].hp);
        let mut regen = 0.;
        let casts = g.inner.casts[0];
        for _ in 0..(6.0 / DT) as usize {
            let before = g.units[0].pos;
            g.step(DT);
            let gain = g.units[0].hp - my_hp;
            my_hp = g.units[0].hp;
            let lost = hp - g.units[DUMMY].hp;
            hp = g.units[DUMMY].hp;
            if !s.fired {
                if g.inner.casts[0] == casts {
                    regen = gain;
                    continue;
                }
                s.fired = true;
                fired_at = g.time;
                s.ap = g.ap(0);
                s.atk = g.attack_damage(0);
                s.heal_now = gain - regen;
                s.moved = g.units[0].pos.distance(before);
            }
            if s.hit.is_none() && lost > 0. {
                s.hit = Some((lost, g.time - fired_at, gain - regen));
            }
            let e = &g.inner.ex[DUMMY];
            s.pushed = s.pushed.max(g.units[DUMMY].pos.distance(ex0));
            s.stun = s.stun.max(e.stun);
            s.root = s.root.max(e.root);
            s.silence = s.silence.max(e.silence);
            s.slow = s.slow.max(e.slow);
            s.slow_pct = s.slow_pct.max(e.slow_pct);
            s.mark = s.mark.max(e.mark);
            s.mark_base = s.mark_base.max(e.mark_base);
            s.mark_amp = s.mark_amp.max(e.mark_amp);
            s.amp = s.amp.max(e.frail_amp);
            s.taunt = s.taunt.max(e.taunt_sec);
            s.hex = s.hex.max(e.hex);
            s.died |= g.units[DUMMY].hp <= 0.;
            s.fear = s.fear.max(e.fear);
            s.chill_as = s.chill_as.max(e.chill_as);
            s.form_hp = s.form_hp.max(g.inner.ex[0].bear_hp);
            s.grave = s.grave.max(g.inner.ex[ben].grave);
            if s.lift.is_none() && g.units[ALLY].pos.distance(ally_at) > 30. {
                s.lift = Some(g.time - fired_at);
            }
            let c = &g.inner.ex[0];
            s.cleave = (s.cleave.0.max(c.cleave), s.cleave.1.max(c.cleave_pct));
            let m = &g.inner.ex[ben];
            let buffs = [
                m.haste,
                m.haste_ms,
                m.haste_as,
                m.shield,
                m.shield_t,
                m.armor,
                m.armor_t,
                m.thorns,
                m.invis,
                m.ambush,
                m.venom,
                m.venom_dps,
                m.frenzy,
                m.lifesteal,
                m.rage,
                m.rage_dmg,
            ];
            for (k, v) in buffs.iter().enumerate() {
                s.buff[k] = s.buff[k].max(*v);
            }
            for z in g.inner.zones.iter().filter(|z| z.src == 0) {
                s.zone.get_or_insert((z.dmg, z.heal, z.slow, z.period));
                s.zone_left = s.zone_left.max(z.left);
            }
            for t in g.inner.dots.iter().filter(|t| t.src == 0) {
                s.dot = s.dot.max(t.dps);
            }
            for j in 10..g.units.len() {
                if g.summon_owner(j) == Some(0) && g.units[j].hp > 0. {
                    s.summon
                        .get_or_insert((g.units[j].max_hp, g.units[j].damage));
                    s.summon_life = s.summon_life.max(g.inner.ex[j].expire - g.time);
                }
            }
            if g.time - fired_at > 3.6 {
                break;
            }
        }
        s
    }

    /// Culling Blade's threshold read off the sim: `want` when a dummy just under it
    /// dies to the cast and one just over it lives through it (taking the blade's
    /// damage instead); else -1. (The margin covers the dummy's regeneration
    /// during the cast point.)
    fn execute_reading(h: usize, slot: usize, rank: usize, want: f32) -> f32 {
        let dies = |hp: f32| trial_full(h, slot, rank, [0, 0], 60., false, hp, 0).died;
        if dies(want - 5.) && !dies(want + 5.) {
            want
        } else {
            -1.
        }
    }

    /// Soul Assumption's damage per stored soul: the bolt with two souls against the
    /// bolt with none.
    fn soul_reading(h: usize, slot: usize, rank: usize) -> f32 {
        let hit = |souls| {
            trial_full(h, slot, rank, [0, 0], 60., false, 1e6, souls)
                .hit
                .map_or(0., |x| x.0)
        };
        (hit(2) - hit(0)) / 2.
    }

    /// The most souls Soul Assumption stores: an enemy hero beside the caster takes
    /// far more damage than that many souls take.
    fn soul_cap_reading(h: usize, rank: usize) -> f32 {
        let mut g = Game::with_seed(h, 7);
        g.inner.ex[0].ranks[1] = rank;
        g.units[DUMMY].pos = g.units[0].pos + vec2(200., 0.);
        for _ in 0..40 {
            g.gather_souls(DUMMY, 100.);
        }
        g.inner.ex[0].soul_charges as f32
    }

    /// A passive's value at `rank`, read off the sim: Whetted Edge's attack damage per
    /// notch (a hundred notches set by hand; `sim` tests cover how they are earned);
    /// Gravekeeper's Cloak's cut per layer (a hit taken with every layer, against the
    /// same hit with none) and the seconds a stripped layer takes to grow back.
    fn passive_value(h: usize, slot: usize, rank: usize, probe: Probe) -> f32 {
        let mut g = Game::with_seed(h, 7);
        g.inner.ex[0].ranks[slot] = rank;
        match probe {
            Probe::Edge => {
                let plain = g.attack_damage(0);
                g.inner.ex[0].edge = 100.;
                (g.attack_damage(0) - plain) / 100.
            }
            Probe::CloakCut => {
                g.inner.ex[0].cloak_layers = 0;
                let bare = g.cloak(0, 1000.);
                g.inner.ex[0].cloak_layers = sim::CLOAK_LAYERS;
                let cloaked = g.cloak(0, 1000.);
                (bare - cloaked) / bare / sim::CLOAK_LAYERS as f32
            }
            Probe::CloakRecharge => {
                // a hit strips a layer; step until it is back
                g.inner.next_wave = f32::INFINITY;
                g.inner.ex[0].cloak_layers = sim::CLOAK_LAYERS;
                g.cloak(0, 1000.);
                let dt = 1. / 200.;
                let mut t = 0.;
                while g.inner.ex[0].cloak_layers < sim::CLOAK_LAYERS && t < 30. {
                    g.step(dt);
                    t += dt;
                }
                t
            }
            _ => panic!("no passive reading for {probe:?}"),
        }
    }

    /// Every number a tooltip shows is what the sim does: each ability is cast at each
    /// rank (and at its top rank again with ability power and more attack damage), and
    /// each `Stat` is read back from the sim: the damage the enemy takes, the status
    /// timers and strengths, zones, damage over time, summons, distances and delays.
    #[test]
    fn tooltip_numbers_match_the_sim() {
        let mut bad = Vec::new();
        let mut checked = 0;
        // KIT_ONLY=h,slot checks one ability
        let only: Option<(usize, usize)> = std::env::var("KIT_ONLY").ok().map(|v| {
            let mut it = v.split(',').map(|x| x.parse().unwrap());
            (it.next().unwrap(), it.next().unwrap())
        });
        for h in 0..ABILITIES.len() {
            for slot in 0..4 {
                if only.is_some_and(|o| o != (h, slot)) {
                    continue;
                }
                let a = ability(h, slot);
                let top = sim::MAX_RANK[slot];
                if a.aim == Aim::Passive {
                    for rank in 1..=top {
                        for st in a.stats {
                            let want = st.at(rank, 0., 0.);
                            let got = passive_value(h, slot, rank, st.probe);
                            checked += 1;
                            if (got - want).abs() > 0.005 * want.abs() + 0.001 {
                                bad.push(format!(
                                    "{} ({h}, {slot}) rank {rank}: {} shows {want:.3}, the sim did {got:.3}",
                                    sim::SPELLS[h][slot].0, st.label
                                ));
                            }
                        }
                    }
                    continue;
                }
                let mut runs: Vec<(usize, [usize; 2], f32)> =
                    (1..=top).map(|r| (r, [0, 0], 60.)).collect();
                runs.push((top, [1, 1], 140.));
                for (rank, power, atk) in runs {
                    let s = trial(h, slot, rank, power, atk);
                    let name = sim::SPELLS[h][slot].0;
                    assert!(s.fired, "{name} rank {rank}: never went off");
                    for st in a.stats {
                        let want = st.at(rank, s.ap, s.atk);
                        let hit = s.hit.unwrap_or((0., 0., 0.));
                        let got = match st.probe {
                            Probe::Hit => hit.0,
                            Probe::Delay => hit.1,
                            Probe::Stun => s.stun,
                            Probe::Root => s.root,
                            Probe::Silence => s.silence,
                            Probe::Slow => s.slow_pct,
                            Probe::SlowTime => s.slow,
                            Probe::ZonePulse => s.zone.map_or(0., |z| z.0),
                            Probe::ZoneRate => s.zone.map_or(0., |z| z.0 / z.3),
                            Probe::ZoneHealRate => s.zone.map_or(0., |z| z.1 / z.3),
                            Probe::ZoneSlow => s.zone.map_or(0., |z| z.2),
                            Probe::ZoneTime => s.zone_left,
                            Probe::DotRate => s.dot,
                            Probe::Heal => s.heal_now,
                            Probe::HealShare => {
                                // healed on the tick the damage landed
                                if hit.0 > 0. {
                                    hit.2 / hit.0
                                } else {
                                    0.
                                }
                            }
                            Probe::Haste => s.buff[0],
                            Probe::HasteMove => s.buff[1],
                            Probe::HasteAttack => s.buff[2],
                            Probe::Shield => s.buff[3],
                            Probe::ShieldTime => s.buff[4],
                            Probe::Armor => s.buff[5],
                            Probe::ArmorTime => s.buff[6],
                            Probe::Thorns => s.buff[7],
                            Probe::Invis => s.buff[8],
                            Probe::Ambush => s.buff[9],
                            Probe::Venom => s.buff[10],
                            Probe::VenomRate => s.buff[11],
                            Probe::Frenzy => s.buff[12],
                            Probe::Lifesteal => s.buff[13],
                            Probe::Rage => s.buff[14],
                            Probe::RageDamage => s.buff[15],
                            Probe::Mark => s.mark,
                            Probe::MarkBase => s.mark_base,
                            Probe::MarkAmp => s.mark_amp,
                            Probe::SummonHealth => s.summon.map_or(0., |m| m.0),
                            Probe::SummonDamage => s.summon.map_or(0., |m| m.1),
                            Probe::SummonTime => s.summon_life,
                            Probe::Knock => s.pushed,
                            Probe::Reach => s.moved,
                            Probe::Amp => s.amp,
                            Probe::CleaveTime => s.cleave.0,
                            Probe::Cleave => s.cleave.1,
                            Probe::Lift => s.lift.unwrap_or(0.),
                            Probe::Edge => 0.,
                            Probe::Taunt => s.taunt,
                            Probe::Hex => s.hex,
                            Probe::Grave => s.grave,
                            Probe::Execute => execute_reading(h, slot, rank, want),
                            Probe::Fear => s.fear,
                            Probe::AttackSlow => s.chill_as,
                            Probe::FormHealth => s.form_hp,
                            Probe::SoulDamage => soul_reading(h, slot, rank),
                            Probe::SoulCap => soul_cap_reading(h, rank),
                            Probe::CloakCut | Probe::CloakRecharge => 0.,
                        };
                        // timers are read a tick after they start (or land a tick apart)
                        let ok = match st.measure {
                            Measure::Seconds => {
                                got <= want + DT + 0.002 && got >= want - DT - 0.002
                            }
                            Measure::Percent => (got - want).abs() <= 0.002,
                            Measure::Distance => (got - want).abs() <= 2.,
                            Measure::Flat => (got - want).abs() <= 0.005 * want.abs() + 0.05,
                        };
                        checked += 1;
                        if !ok {
                            bad.push(format!(
                                "{name} ({h}, {slot}) rank {rank} ap {} atk {}: {} shows {want:.3}, the sim did {got:.3}",
                                s.ap, s.atk, st.label
                            ));
                        }
                    }
                }
            }
        }
        assert!(
            bad.is_empty(),
            "{} of {checked} tooltip numbers differ from the sim:\n{}",
            bad.len(),
            bad.join("\n")
        );
        assert!(checked > 300, "only {checked} numbers checked");
    }

    /// The tooltips' Favor rows are right: with the Favor, the first damage an ability
    /// deals the dummy is `1 + FAVOR_DAMAGE` times what it deals without, exactly for
    /// the abilities whose damage stats `Probe::favored` marks (a summon's swing, for
    /// one, stays as it was).
    #[test]
    fn favor_raises_exactly_the_favored_damage() {
        let mut checked = 0;
        let mut bad = Vec::new();
        for h in 0..ABILITIES.len() {
            for slot in 0..4 {
                let a = ability(h, slot);
                if a.aim == Aim::Passive {
                    continue; // never cast (Whetted Edge rides on basic attacks)
                }
                let plain = trial_with(h, slot, 1, [0, 0], 60., false);
                let favored = trial_with(h, slot, 1, [0, 0], 60., true);
                let (Some(p), Some(f)) = (plain.hit, favored.hit) else {
                    continue;
                };
                let name = sim::SPELLS[h][slot].0;
                let marked = a.stats.iter().any(|s| s.probe.favored());
                let want = if marked { 1. + sim::FAVOR_DAMAGE } else { 1. };
                checked += 1;
                if (f.0 / p.0 - want).abs() > 0.002 {
                    bad.push(format!(
                        "{name}: {:.2} with the Favor vs {:.2} without (x{want})",
                        f.0, p.0
                    ));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert!(checked >= 25, "only {checked} abilities dealt damage");
    }

    const DOCS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/heroes.md");

    /// docs/heroes.md carries the base-stats table `sim::docs_base_table` builds and the
    /// spell table `docs_spell_table` builds from the kit, and docs/items.md the item
    /// tables `items::docs_item_tables` builds from `ITEMS`, each between its markers
    /// ("<!-- base-table ... -->" to "<!-- /base-table -->"), so their numbers are the
    /// sim's. `ECLIPSE_WRITE_DOCS=1` rewrites stale tables in place.
    #[test]
    fn docs_tables_are_the_sim() {
        const ITEM_DOCS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/items.md");
        let write = std::env::var("ECLIPSE_WRITE_DOCS").is_ok();
        let mut stale = Vec::new();
        for (path, tables) in [
            (
                DOCS,
                vec![
                    ("base-table", sim::docs_base_table()),
                    ("spell-table", docs_spell_table()),
                ],
            ),
            (ITEM_DOCS, crate::items::docs_item_tables()),
        ] {
            let file = path.rsplit('/').next().unwrap_or(path);
            // a Windows checkout may hold CRLF line endings
            let mut doc = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
            let mut changed = false;
            for (tag, want) in tables {
                let begin = format!(
                    "<!-- {tag}: generated by cargo test docs_tables_are_the_sim, do not edit -->\n"
                );
                let end = format!("<!-- /{tag} -->");
                let (Some(a), Some(b)) = (doc.find(&begin), doc.find(&end)) else {
                    panic!("docs/{file} has no {tag} markers");
                };
                let start = a + begin.len();
                if doc[start..b] != want {
                    stale.push(format!("docs/{file} {tag}:\n{want}"));
                    doc = format!("{}{want}{}", &doc[..start], &doc[b..]);
                    changed = true;
                }
            }
            if changed && write {
                std::fs::write(path, doc).unwrap();
            }
        }
        if !stale.is_empty() && !write {
            panic!(
                "the docs are stale; rerun with ECLIPSE_WRITE_DOCS=1:\n{}",
                stale.join("\n")
            );
        }
    }

    /// Every number the hero sections of docs/heroes.md give per rank ("95/155/215/275")
    /// is one of that ability's kit values, and each spell line's name, mana and
    /// cooldown ("**Q Crystal Nova** (60 / 5 s)") are the sim's.
    #[test]
    fn docs_hero_sections_quote_the_kit() {
        let doc = std::fs::read_to_string(DOCS).unwrap().replace("\r\n", "\n");
        let mut bad = Vec::new();
        let mut checked = 0;
        let mut hero: Option<usize> = None;
        let lines: Vec<&str> = doc.lines().collect();
        let mut k = 0;
        while k < lines.len() {
            let line = lines[k];
            k += 1;
            if let Some(rest) = line.strip_prefix("## ") {
                hero = crate::contract::HEROES
                    .iter()
                    .position(|n| rest.split(" · ").nth(1).is_some_and(|t| t.starts_with(n)));
                continue;
            }
            let Some(h) = hero else { continue };
            let Some(rest) = line.strip_prefix("- **") else {
                continue;
            };
            let Some(slot) = ["Q ", "W ", "E ", "R "]
                .iter()
                .position(|p| rest.starts_with(p))
            else {
                continue;
            };
            // the bullet and its indented continuation lines
            let mut text = rest.to_string();
            while k < lines.len()
                && lines[k].starts_with("  ")
                && !lines[k].trim_start().starts_with("- ")
            {
                text += " ";
                text += lines[k].trim();
                k += 1;
            }
            let (name, _, mana, cd) = crate::sim::SPELLS[h][slot];
            let head = if crate::sim::is_passive(h, slot) {
                format!("{} {name}** (passive)", ["Q", "W", "E", "R"][slot])
            } else {
                format!(
                    "{} {name}** ({} / {} s)",
                    ["Q", "W", "E", "R"][slot],
                    num(mana),
                    num(cd)
                )
            };
            if !text.starts_with(&head) {
                bad.push(format!(
                    "{}: expected \"{head}\" in \"{}\"",
                    crate::contract::HEROES[h],
                    &text[..text.len().min(60)]
                ));
            }
            let a = ability(h, slot);
            let ranks = crate::sim::MAX_RANK[slot];
            let known: Vec<String> = a
                .stats
                .iter()
                .map(|s| s.ranks_text(ranks))
                .chain(std::iter::once({
                    let r: Vec<String> = a.reach[..ranks].iter().map(|&v| num(v)).collect();
                    r.join("/")
                }))
                .collect();
            for word in text.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '/')) {
                let word = word.trim_matches(|c| c == '.' || c == '/');
                if !word.contains('/') || !word.split('/').all(|p| p.parse::<f32>().is_ok()) {
                    continue;
                }
                checked += 1;
                if !known.iter().any(|v| v == word) {
                    bad.push(format!(
                        "{} {name}: \"{word}\" is not one of {known:?}",
                        crate::contract::HEROES[h]
                    ));
                }
            }
        }
        assert!(
            bad.is_empty(),
            "docs/heroes.md disagrees with the kit:\n{}",
            bad.join("\n")
        );
        assert!(checked >= 40, "only {checked} per-rank numbers found");
    }
}
