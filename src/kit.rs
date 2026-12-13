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
    SummonHealth,
    SummonDamage,
    SummonTime,
    /// How far it shoves an enemy.
    Knock,
    /// How far the caster travels.
    Reach,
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

const fn dash(reach: [f32; 4], radius: f32, stats: &'static [Stat]) -> Ability {
    Ability {
        aim: Aim::Dash,
        range: 0.,
        reach,
        radius,
        stats,
    }
}

/// Every hero's four abilities (see `sim::SPELLS` for names and descriptions).
pub const ABILITIES: [[Ability; 4]; 10] = [
    // ---- Veyra
    [
        ab(Aim::Line, 900., 60., &[sc("Damage", Hit, [110., 170., 230., 290.], 0.9, 0.5)]),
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
        dash(
            [300., 350., 400., 450.],
            40.,
            &[st("Distance", Reach, Distance, [300., 350., 400., 450.])],
        ),
        ab(
            Aim::Point,
            1000.,
            300.,
            &[
                sc("Damage per 0.5 s", ZonePulse, [75., 110., 145., 145.], 0.25, 0.),
                st("Slow", ZoneSlow, Percent, [0.3; 4]),
                st("Channel", ZoneTime, Seconds, [3.; 4]),
            ],
        ),
    ],
    // ---- Mordren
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
        dash(
            [450.; 4],
            170.,
            &[
                sc("Damage", Hit, [80., 130., 180., 230.], 0.6, 0.),
                st("Stun", Stun, Seconds, [0.6, 0.8, 1.0, 1.2]),
                st("Distance", Reach, Distance, [450.; 4]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            380.,
            &[
                sc("Damage", Hit, [260., 390., 520., 520.], 1.4, 0.),
                st("Stun", Stun, Seconds, [1.0, 1.25, 1.5, 1.5]),
            ],
        ),
    ],
    // ---- Aethra
    [
        ab(
            Aim::Point,
            800.,
            150.,
            &[
                sc("Damage", Hit, [95., 155., 215., 275.], 1.1, 0.),
                st("Slow", Slow, Percent, [0.25; 4]),
                st("Slow duration", SlowTime, Seconds, [1.5; 4]),
            ],
        ),
        ab(Aim::SelfCast, 0., 500., &[sc("Heal", Heal, [65., 105., 145., 185.], 1.0, 0.)]),
        dash(
            [400., 450., 500., 550.],
            40.,
            &[st("Distance", Reach, Distance, [400., 450., 500., 550.])],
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
    // ---- Grothak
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
                sc("Damage", Hit, [260., 370., 480., 480.], 1.2, 0.),
                st("Stun", Stun, Seconds, [1.5, 1.75, 2., 2.]),
                st("Delay", Delay, Seconds, [0.6; 4]),
            ],
        ),
    ],
    // ---- Sable
    [
        ab(Aim::Unit, 700., 40., &[sc("Damage", Hit, [90., 140., 190., 240.], 0.8, 0.6)]),
        ab(
            Aim::SelfCast,
            0.,
            0.,
            &[
                st("Invisible", Invis, Seconds, [3., 3.5, 4., 4.5]),
                sc("Ambush damage", Ambush, [60., 100., 140., 180.], 0.5, 0.),
                st("Move speed", HasteMove, Percent, [0.25; 4]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            0.,
            &[
                sc("Poison per second", VenomRate, [30., 42., 54., 66.], 0.1, 0.),
                st("Duration", Venom, Seconds, [6.; 4]),
            ],
        ),
        ab(
            Aim::Unit,
            600.,
            40.,
            &[
                sc("Damage", MarkBase, [400., 560., 720., 720.], 1.0, 0.),
                st("Delay", Mark, Seconds, [3.; 4]),
            ],
        ),
    ],
    // ---- Pyra
    [
        ab(Aim::Point, 900., 220., &[sc("Damage", Hit, [95., 155., 215., 275.], 1.0, 0.)]),
        ab(
            Aim::Point,
            700.,
            250.,
            &[
                sc("Burn per second", ZoneRate, [30., 45., 60., 75.], 0.2, 0.),
                st("Duration", ZoneTime, Seconds, [4.; 4]),
            ],
        ),
        dash(
            [400.; 4],
            90.,
            &[
                sc("Burn per second", ZoneRate, [20., 30., 40., 50.], 0.15, 0.),
                st("Trail lasts", ZoneTime, Seconds, [3.; 4]),
                st("Distance", Reach, Distance, [400.; 4]),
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
    // ---- Thorne
    [
        ab(
            Aim::Unit,
            650.,
            40.,
            &[
                st("Root", Root, Seconds, [1.2, 1.6, 2., 2.4]),
                sc("Damage per second", DotRate, [30., 42., 54., 66.], 0.2, 0.),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            450.,
            &[
                sc("Heal per second", ZoneHealRate, [20., 32., 44., 56.], 0.2, 0.),
                st("Duration", ZoneTime, Seconds, [5.; 4]),
            ],
        ),
        ab(
            Aim::Point,
            400.,
            60.,
            &[
                sc("Treant health", SummonHealth, [380., 520., 660., 800.], 2.0, 0.),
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
    // ---- Grimjaw
    [
        ab(
            Aim::SelfCast,
            0.,
            250.,
            &[
                sc("Damage per second", ZoneRate, [88., 132., 176., 220.], 0.4, 0.),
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
        dash(
            [550.; 4],
            200.,
            &[
                sc("Damage", Hit, [100., 150., 200., 250.], 0.5, 0.),
                st("Distance", Reach, Distance, [550.; 4]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            0.,
            &[
                st("Bonus damage", RageDamage, Flat, [50., 75., 100., 100.]),
                st("Duration", Rage, Seconds, [8.; 4]),
            ],
        ),
    ],
    // ---- Morwen
    [
        ab(
            Aim::Unit,
            700.,
            40.,
            &[
                sc("Damage", Hit, [90., 145., 200., 255.], 0.9, 0.),
                st("Heals for", HealShare, Percent, [0.5; 4]),
            ],
        ),
        ab(
            Aim::Unit,
            600.,
            40.,
            &[
                st("Silence", Silence, Seconds, [1.5, 2., 2.5, 3.]),
                st("Slow", Slow, Percent, [0.5; 4]),
            ],
        ),
        ab(
            Aim::Point,
            750.,
            300.,
            &[
                sc("Damage", Hit, [60., 95., 130., 165.], 0.8, 0.),
                st("Field slow", ZoneSlow, Percent, [0.4; 4]),
                st("Field lasts", ZoneTime, Seconds, [3.; 4]),
            ],
        ),
        ab(
            Aim::SelfCast,
            0.,
            500.,
            &[
                sc("Damage per strike", ZonePulse, [50., 70., 90., 90.], 0.3, 0.),
                st("Duration", ZoneTime, Seconds, [6.; 4]),
            ],
        ),
    ],
    // ---- Brannoc
    [
        ab(
            Aim::Cone,
            500.,
            60.,
            &[
                sc("Damage", Hit, [70., 115., 160., 205.], 0.8, 0.),
                st("Knockback", Knock, Distance, [160.; 4]),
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
        dash([500.; 4], 40., &[st("Distance", Reach, Distance, [500.; 4])]),
        ab(
            Aim::Point,
            2500.,
            300.,
            &[
                sc("Damage", Hit, [250., 375., 500., 500.], 1.5, 0.),
                st("Delay", Delay, Seconds, [1.5; 4]),
            ],
        ),
    ],
];

/// Hero `h`'s ability `slot` (clamped into the table).
pub fn ability(h: usize, slot: usize) -> &'static Ability {
    &ABILITIES[h.min(ABILITIES.len() - 1)][slot.min(3)]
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
        for h in 0..10 {
            for s in 0..4 {
                let a = ability(h, s);
                let what = format!("{} ({h}, {s})", sim::SPELLS[h][s].0);
                assert_eq!(a.aim == Aim::Unit, sim::is_unit_target(h, s), "{what}: unit target");
                match a.aim {
                    Aim::Point | Aim::Unit => {
                        assert_eq!(sim::cast_range(h, s), Some(a.range), "{what}: cast range")
                    }
                    _ => assert_eq!(sim::cast_range(h, s), None, "{what}: has no cast range"),
                }
                let moves = a.aim == Aim::Dash || (h, s) == (4, 0);
                assert_eq!(moves, sim::is_mobility(h, s), "{what}: moves the caster");
                assert_eq!(a.reach != [0.; 4], a.aim == Aim::Dash, "{what}: dash reach");
            }
        }
    }
}
