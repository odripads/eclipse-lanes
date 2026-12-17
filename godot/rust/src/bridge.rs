//! `SimBridge`: owns one `Game`, steps it at the fixed 30 Hz tick and hands Godot packed
//! snapshots (units, projectiles, effects, cues) plus every player order the 2D client has.
use eclipse_lanes::contract::{Game, Kind, Unit, HEROES, HERO_SLUGS, SIZE, TITLES};
use eclipse_lanes::items::{self, Category, ITEMS};
use eclipse_lanes::kit::{self, Aim, Measure};
use eclipse_lanes::nav;
use eclipse_lanes::sim::{
    self, cmd, Command, Cue, Difficulty, Errand, Heard, Issued, Order, Outcome, SummonKind, Turn,
    CHAT_CALLS, DIFFICULTY_NAMES, LOCKSTEP_VERSION, ROLES, ROLE_NAMES, SHOP, SPELLS,
};
use eclipse_lanes::vision;
use glam::{vec2, Vec2};
use godot::prelude::*;

/// Floats per unit in `units()`. Keep in sync with `godot/scripts/defs.gd` (U_*).
pub const UNIT_STRIDE: usize = 33;
/// Floats per projectile in `projectiles()`.
pub const PROJ_STRIDE: usize = 10;
/// Floats per effect in `effects()` and `take_spawned()`.
pub const FX_STRIDE: usize = 13;
/// Floats per cue in `take_cues()`.
pub const CUE_STRIDE: usize = 8;
/// Floats per travelling spell in `missiles()`.
pub const MISSILE_STRIDE: usize = 10;
/// Floats per lasting area in `zones()`.
pub const ZONE_STRIDE: usize = 12;
/// Floats per damage-over-time in `dots()`.
pub const DOT_STRIDE: usize = 4;
/// Floats per hero in `counterplay()`.
pub const COUNTER_STRIDE: usize = 6;
/// One simulation tick.
pub const TICK: f32 = 1. / 30.;
/// Most floats a team's unread cue buffer keeps (4096 cues): a team no client reads
/// (an online guest's foes) mustn't grow without end.
const CUE_CAP: usize = CUE_STRIDE * 4096;
/// The sim's source fingerprint (build.rs): peers must match it to play together.
const SIM_SOURCE_HASH: &str = env!("ECLIPSE_SIM_HASH");

fn kind_code(k: Kind) -> (f32, f32) {
    match k {
        Kind::Hero(h) => (0., h as f32),
        Kind::Melee => (1., -1.),
        Kind::Ranged => (2., -1.),
        Kind::Tower => (3., -1.),
        Kind::Core => (4., -1.),
        // jungle creatures carry their `sim::NEUTRALS` row in the hero slot
        Kind::Neutral(n) => (5., n as f32),
        Kind::Boss => (6., -1.),
        Kind::Courier => (7., -1.),
        Kind::Ward => (8., -1.),
    }
}

fn cue_code(c: &Cue) -> (f32, f32, f32) {
    match *c {
        Cue::AttackStart { src } => (0., src as f32, -1.),
        Cue::AttackRelease { src, tgt } => (1., src as f32, tgt as f32),
        Cue::AttackHit { src, tgt } => (2., src as f32, tgt as f32),
        Cue::Cast { src, slot } => (3., src as f32, slot as f32),
        Cue::Death { unit, killer } => (4., unit as f32, killer as f32),
        Cue::Bounty { src, gold } => (5., src as f32, gold as f32),
        Cue::Deny { src, victim } => (6., src as f32, victim as f32),
        Cue::LevelUp { unit } => (7., unit as f32, -1.),
        Cue::FirstBlood { killer } => (8., killer as f32, -1.),
        Cue::MultiKill { killer, n } => (9., killer as f32, n as f32),
        Cue::Streak { killer, n } => (10., killer as f32, n as f32),
        Cue::TowerFall { team } => (11., team as f32, -1.),
        Cue::TowerUnderAttack { team } => (12., team as f32, -1.),
        Cue::Fortify { team } => (51., team as f32, -1.),
        Cue::Victory { team } => (13., team as f32, -1.),
        Cue::Learn { unit, slot } => (14., unit as f32, slot as f32),
        Cue::Respawn { unit } => (15., unit as f32, -1.),
        Cue::SpellImpact { src, slot } => (16., src as f32, slot as f32),
        Cue::CastStart { src, slot } => (17., src as f32, slot as f32),
        Cue::StreakBroken { victim, n } => (18., victim as f32, n as f32),
        Cue::ItemUse { src, slot } => (19., src as f32, slot as f32),
        Cue::ShrineRise { spot } => (20., -1., spot as f32),
        Cue::ShrineClaim { team } => (21., -1., team as f32),
        Cue::Miss { src, tgt, .. } => (22., src as f32, tgt as f32),
        Cue::NeutralSkill { src, skill } => (30., src as f32, skill as f32),
        Cue::BossSlain { team, killer } => (31., killer as f32, team as f32),
        Cue::Pickup { unit, item } => (32., unit as f32, item as f32),
        Cue::EmberSave { unit, killer } => (33., unit as f32, killer as f32),
        Cue::EmberRevive { unit } => (34., unit as f32, -1.),
        Cue::EmberFade { unit } => (35., unit as f32, -1.),
        Cue::PearlUse { unit } => (36., unit as f32, -1.),
        Cue::PearlBreak { unit } => (37., unit as f32, -1.),
        Cue::Crit { src, tgt } => (40., src as f32, tgt as f32),
        Cue::Bash { src, tgt } => (41., src as f32, tgt as f32),
        Cue::Delivered { unit } => (42., unit as f32, -1.),
        Cue::Plant { src } => (43., src as f32, -1.),
        // a Lodestar Scroll: begun (at the landing), landed, broken off
        Cue::TeleportStart { src } => (44., src as f32, -1.),
        Cue::Teleport { src } => (45., src as f32, -1.),
        Cue::TeleportCancel { src } => (46., src as f32, -1.),
        // a ping (a = the hero, b = its kind: 0 fight, 1 push, 2 defend, 3 gather)
        Cue::Ping { src, kind } => (47., src as f32, kind as f32),
        Cue::TargetLost { src } => (48., src as f32, -1.),
        Cue::BloodMoon { src, enabled } => (49., src as f32, if enabled { 1. } else { 0. }),
        // radial chat wheel (a = the hero, b = ChatCall index 0..5)
        Cue::ChatWheel { src, call } => (50., src as f32, call as f32),
    }
}

/// A seed for a new default match: the clock mixed with a per-process counter,
/// so back-to-back matches in one frame still differ.
fn fresh_seed() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    nanos
        ^ COUNT
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// A simulation match exposed to GDScript.
#[derive(GodotClass)]
#[class(base=RefCounted, init)]
pub struct SimBridge {
    g: Option<Game>,
    hero: usize,
    seen: u64,
    /// Cues gathered for each team (0 Dawn, 1 Dusk) since its last read: `take_cues`
    /// reads the viewing seat's team, `cues_for_team` either.
    cues: [Vec<f32>; 2],
    /// The hero slot this client plays and sees the match through: 0 offline, an
    /// online player's own seat. Every read of "the player's" state means this seat.
    view: usize,
    /// Ticks stepped since the match began (online turns are numbered by them).
    ticks: u32,
    /// Effects spawned since the last `take_spawned`, tagged with caster hero and slot.
    spawned: Vec<f32>,
    base: Base<RefCounted>,
}

impl SimBridge {
    fn game(&self) -> &Game {
        self.g.as_ref().expect("SimBridge: call new_match first")
    }
    fn game_mut(&mut self) -> &mut Game {
        self.g.as_mut().expect("SimBridge: call new_match first")
    }
    fn pt(x: f32, y: f32) -> Vec2 {
        vec2(x, y).clamp(Vec2::ZERO, Vec2::splat(SIZE))
    }
    /// A hero slot from GDScript (0-9).
    fn seat(slot: i64) -> usize {
        slot.clamp(0, 9) as usize
    }
    /// A team from GDScript (0 Dawn, 1 Dusk).
    fn side(team: i64) -> usize {
        team.clamp(0, 1) as usize
    }
    /// The viewing seat's team (0 before a match).
    fn vt(&self) -> usize {
        self.g
            .as_ref()
            .map_or(0, |g| g.units[self.view].team.min(1))
    }
    /// An integer argument from GDScript as a command field: saturated to `i32`,
    /// which `Game::apply_command` clamps the way these calls always have.
    fn arg(v: i64) -> i32 {
        v.clamp(i32::MIN as i64, i32::MAX as i64) as i32
    }
    /// Apply `c` for hero slot `seat` now (`Game::apply_command`: the one path every
    /// order takes, offline or online). Like the order calls always did, a cast, item,
    /// ping or other command that spawns a visual has its cues and effects collected
    /// at once (see `harvest`).
    fn run(&mut self, seat: usize, c: Command) -> Outcome {
        let first = self.game().effects.len();
        let out = self.game_mut().apply_command(seat.min(9), &c);
        if c.harvests() {
            self.harvest(Some(first));
        }
        out
    }
    /// A command's outcome as the old order call returned it: nothing, a bool, an int,
    /// a ground order's `{ok, goal}` (or `{ok: false, reason: "dead"}`), or the courier
    /// call's result name.
    fn outcome_variant(o: Outcome) -> Variant {
        match o {
            Outcome::Done => Variant::nil(),
            Outcome::Flag(b) => b.to_variant(),
            Outcome::Code(n) => n.to_variant(),
            Outcome::Ground(goal) => {
                let mut d = VarDictionary::new();
                match goal {
                    Some(p) => {
                        d.set("ok", true);
                        d.set("goal", Vector2::new(p.x, p.y));
                    }
                    None => {
                        d.set("ok", false);
                        d.set("reason", "dead");
                    }
                }
                d.to_variant()
            }
            Outcome::Delivery(d) => GString::from(Self::delivery_name(d)).to_variant(),
        }
    }
    fn delivery_name(d: sim::Delivery) -> &'static str {
        match d {
            sim::Delivery::Queued => "queued",
            sim::Delivery::AlreadyQueued => "already_queued",
            sim::Delivery::Empty => "empty",
            sim::Delivery::NoSpace => "no_space",
            sim::Delivery::Unavailable => "unavailable",
        }
    }
    fn flag(o: Outcome) -> bool {
        matches!(o, Outcome::Flag(true))
    }
    fn code(o: Outcome) -> i64 {
        match o {
            Outcome::Code(n) => n,
            _ => -1,
        }
    }
    /// A new match's presentation state: nothing gathered yet, seen through slot 0
    /// (an online client names its own seat next), no ticks stepped.
    fn reset_presentation(&mut self) {
        for c in &mut self.cues {
            c.clear();
        }
        self.spawned.clear();
        self.view = 0;
        self.ticks = 0;
    }
    /// `units()` as hero slot `seat` of team `team` sees them.
    fn units_seen(&self, team: usize, seat: usize) -> PackedFloat32Array {
        let g = self.game();
        let mut out = Vec::with_capacity(g.units.len() * UNIT_STRIDE);
        for i in 0..g.units.len() {
            Self::write_unit(g, i, team, seat, &mut out);
        }
        PackedFloat32Array::from(out)
    }
    /// A summon's kind as the client names it ("" for anything else).
    fn summon_name(k: Option<SummonKind>) -> &'static str {
        match k {
            Some(SummonKind::SpiritBear) => "bear",
            Some(SummonKind::Familiar) => "familiar",
            Some(SummonKind::Treant) => "treant",
            None => "",
        }
    }

    /// Gather cues and freshly spawned effects.
    ///
    /// After a tick (`fresh_from` None) an effect is new when its life is untouched
    /// (life == duration): `Game::substep` ages every effect first, then the tick's casts,
    /// landings and deaths spawn theirs. A player order is applied at once, between ticks,
    /// so the effect it spawns would already be aged when the next tick is harvested; the
    /// order methods (`cast`) harvest right away instead, taking the effects pushed since
    /// index `fresh_from`. The next tick ages those, so nothing is reported twice.
    fn harvest(&mut self, fresh_from: Option<usize>) {
        let g = self.g.as_ref().unwrap();
        // the viewing seat's team: the effects it saw spawn
        let vt = g.units[self.view].team.min(1);
        // casts and spell landings this tick: (cue position, caster, slot, is_cast)
        let mut casts: Vec<(Vec2, usize, usize, bool)> = vec![];
        for c in g.cues_since(self.seen) {
            match c.cue {
                Cue::Cast { src, slot } => casts.push((c.pos, src, slot, true)),
                Cue::SpellImpact { src, slot } => casts.push((c.pos, src, slot, false)),
                _ => {}
            }
            // fog of war: each team gets only what it saw happen; an enemy hero
            // falling in the fog is still public news (flag 1)
            let news_for = |team: usize| match c.heard_by(team) {
                Heard::Seen => Some(0.),
                Heard::Announced => Some(1.),
                Heard::Hidden => None,
            };
            let (dawn, dusk) = (news_for(0), news_for(1));
            if dawn.is_none() && dusk.is_none() {
                continue;
            }
            let (t, a, b) = cue_code(&c.cue);
            let id = match c.cue {
                Cue::Miss {
                    cause: sim::MissCause::Uphill,
                    ..
                } => 0.,
                Cue::Miss {
                    cause: sim::MissCause::Evaded,
                    ..
                } => 1.,
                _ => g.units.get(a.max(0.) as usize).map_or(-1., |u| u.id as f32),
            };
            if let Some(news) = dawn {
                self.cues[0].extend_from_slice(&[t, c.time, c.pos.x, c.pos.y, a, b, id, news]);
            }
            if let Some(news) = dusk {
                self.cues[1].extend_from_slice(&[t, c.time, c.pos.x, c.pos.y, a, b, id, news]);
            }
        }
        for buf in &mut self.cues {
            if buf.len() > CUE_CAP {
                buf.drain(..buf.len() - CUE_CAP / 2);
            }
        }
        self.seen = g.inner.cue_seq;
        let hero_of = |s: usize| match g.units[s].kind {
            Kind::Hero(h) => h as f32,
            _ => -1.,
        };
        for (k, e) in g.effects.iter().enumerate() {
            let fresh = match fresh_from {
                Some(first) => k >= first,
                None => e.life >= e.duration,
            };
            if !fresh || (e.kind == 0 && e.radius <= 0.) {
                continue;
            }
            // an enemy spell going off in the fog stays unseen
            if !e.seen[vt] {
                continue;
            }
            let mut hero = -1.;
            let mut slot = -1.;
            let mut src = -1.;
            if e.team < 2 && (1..=4).contains(&e.kind) {
                if let Some(&(_, s, sl, _)) = casts.iter().find(|(p, s, sl, cast)| {
                    *cast
                        && *sl + 1 == e.kind
                        && p.distance(e.from) < 1.
                        && g.units[*s].team == e.team
                }) {
                    hero = hero_of(s);
                    slot = sl as f32;
                    src = s as f32;
                } else if e.kind == 4 {
                    // Delayed ability landing (Glacial Comet): not tied to a cast this tick.
                    slot = 3.;
                    hero = -2.;
                }
            } else if e.team < 2 && e.kind == 5 {
                // heal sparks are spawned by the same cast
                if let Some(&(_, s, sl, _)) = casts
                    .iter()
                    .find(|(_, s, sl, c)| *c && *sl == 1 && g.units[*s].team == e.team)
                {
                    hero = hero_of(s);
                    slot = sl as f32;
                    src = s as f32;
                }
            } else if e.team < 2 && e.kind >= 7 {
                // the same-side cast or landing nearest either end of the effect
                let near = casts
                    .iter()
                    .filter(|(_, s, _, _)| g.units[*s].team == e.team)
                    .min_by(|a, b| {
                        let da = a.0.distance(e.from).min(a.0.distance(e.to));
                        let db = b.0.distance(e.from).min(b.0.distance(e.to));
                        da.total_cmp(&db)
                    });
                if let Some(&(_, s, sl, _)) = near {
                    hero = hero_of(s);
                    slot = sl as f32;
                    src = s as f32;
                }
            }
            self.spawned.extend_from_slice(&[
                e.kind as f32,
                e.team as f32,
                e.from.x,
                e.from.y,
                e.to.x,
                e.to.y,
                e.radius,
                e.life,
                e.duration,
                hero,
                slot,
                src,
                e.from_seen[vt] as u8 as f32,
            ]);
        }
    }

    fn unit_flags(g: &Game, i: usize, team: usize, seat: usize) -> f32 {
        let u = &g.units[i];
        let e = &g.inner.ex[i];
        let mut f = 0u32;
        if u.hp > 0. && g.invulnerable(i) {
            f |= 1;
        }
        if e.stun > 0. {
            f |= 2;
        }
        if e.shield > 0. {
            f |= 4;
        }
        if e.haste > 0. {
            f |= 8;
        }
        if e.slow > 0. {
            f |= 16;
        }
        if g.units[seat].hp > 0. && u.hp > 0. && g.deniable(seat, i) {
            f |= 32;
        }
        if u.hp > 0. {
            f |= 64;
        }
        let bits = [
            (e.root > 0., 128),
            (e.silence > 0., 256),
            (e.channel > 0., 512),
            (e.invis > 0., 1024),
            (g.hidden(i, team), 2048),
            (e.owner.is_some(), 4096),
            (e.rage > 0., 8192),
            (e.spin > 0., 16384),
            (e.mark > 0., 32768),
            (e.dot > 0., 65536),
            (e.armor_t > 0., 131072),
            (e.venom > 0., 262144),
            (e.frenzy > 0., 524288),
            (e.knock_t > 0., 1048576),
            // the last bits an f32 holds exactly
            (e.aloft > 0., 2097152),
            (e.frail > 0., 4194304),
            (e.cleave > 0., 8388608),
        ];
        for (on, b) in bits {
            if on {
                f |= b;
            }
        }
        f as f32
    }

    fn aim_name(a: Aim) -> &'static str {
        match a {
            Aim::Line => "line",
            Aim::Cone => "cone",
            Aim::Point => "point",
            Aim::Dash => "dash",
            Aim::Unit => "unit",
            Aim::SelfCast => "self",
            Aim::Ally => "ally",
            Aim::Passive => "passive",
        }
    }

    /// Attack speed as a multiple of the unit's base rate (items and haste raise it).
    fn attack_speed(g: &Game, i: usize) -> f32 {
        1. / g.haste_factor(i)
    }

    fn write_unit(g: &Game, i: usize, team: usize, seat: usize, out: &mut Vec<f32>) {
        let u: &Unit = &g.units[i];
        let e = &g.inner.ex[i];
        let (k, h) = kind_code(u.kind);
        let (p, b, _) = g.unit_attack_profile(i);
        // items' attack speed and haste buffs shorten the swing
        let haste = g.haste_factor(i);
        let target = match e.order {
            Order::Attack(t, id) if g.units.get(t).is_some_and(|v| v.id == id) => t as f32,
            _ => e.target.map_or(-1., |t| t.0 as f32),
        };
        let level_xp = if h >= 0. {
            g.xp(i) / Game::xp_needed(u.level)
        } else {
            0.
        };
        out.extend_from_slice(&[
            u.id as f32,
            u.team as f32,
            k,
            h,
            u.pos.x,
            u.pos.y,
            u.facing.x,
            u.facing.y,
            u.hp,
            u.max_hp,
            u.mana,
            u.max_mana,
            u.level as f32,
            g.attack_phase(i),
            g.attack_release(i),
            p * haste,
            b * haste,
            Self::unit_flags(g, i, team, seat),
            u.range,
            sim::radius(u.kind),
            u.respawn,
            target,
            e.shield,
            g.speed(i),
            e.wp as f32,
            e.lane as f32,
            u.gold as f32,
            level_xp,
            // a summon's owner; a courier's hero (whose stash it carries)
            if u.kind == Kind::Courier {
                g.inner
                    .couriers
                    .iter()
                    .find(|c| c.unit == i)
                    .map_or(-1., |c| c.hero as f32)
            } else {
                e.owner.map_or(-1., |o| o as f32)
            },
            e.channel,
            if e.channel > 0. {
                e.channel_slot as f32
            } else {
                -1.
            },
            e.stun.max(e.knock_t),
            Self::cc_flags(g, i),
        ]);
    }

    /// The second flags word (`Defs.U_CC`; the first is full): 1 taunted, 2 hexed,
    /// 4 under a grave.
    fn cc_flags(g: &Game, i: usize) -> f32 {
        let e = &g.inner.ex[i];
        let mut f = 0u32;
        let fortified = g.units[i].team < 2
            && g.inner.fortify_left[g.units[i].team] > 0.
            && (matches!(g.units[i].kind, Kind::Tower | Kind::Core)
                || (matches!(g.units[i].kind, Kind::Melee | Kind::Ranged) && e.owner.is_none()));
        for (on, b) in [
            (e.taunt_sec > 0., 1),
            (e.hex > 0., 2),
            (e.grave > 0., 4),
            (fortified, 8),
            // controllable summons and the micro heroes' forms (`Defs.CC_*`)
            (e.controllable && e.owner.is_some(), 16),
            (e.bear_form > 0., 32),
            (e.summon_kind == Some(SummonKind::SpiritBear), 64),
            (e.summon_kind == Some(SummonKind::Familiar), 128),
            (e.stone_form > 0. || e.stone_drop > 0., 256),
        ] {
            if on {
                f |= b;
            }
        }
        let a = e.aura;
        for (on, b) in [
            (a.ally_damage_pct > 0. || a.ally_lifesteal > 0., 512),
            (a.ally_attack_speed > 0., 1024),
            (a.enemy_armor > 0., 2048),
            (a.ally_spell_resist > 0., 4096),
            (g.aura_carrier(i, sim::OATHBLOOD_OFFERING), 8192),
            (g.aura_carrier(i, sim::SOVEREIGN_CUIRASS), 16384),
            (g.aura_carrier(i, sim::EMBERVEIL_CLOAK), 32768),
            (e.blink_lock > 0., 65536),
        ] {
            if on {
                f |= b;
            }
        }
        f as f32
    }
}

#[godot_api]
impl SimBridge {
    #[constant]
    const UNIT_STRIDE: i32 = UNIT_STRIDE as i32;
    #[constant]
    const PROJ_STRIDE: i32 = PROJ_STRIDE as i32;
    #[constant]
    const FX_STRIDE: i32 = FX_STRIDE as i32;
    #[constant]
    const CUE_STRIDE: i32 = CUE_STRIDE as i32;
    #[constant]
    const MISSILE_STRIDE: i32 = MISSILE_STRIDE as i32;
    #[constant]
    const ZONE_STRIDE: i32 = ZONE_STRIDE as i32;
    #[constant]
    const DOT_STRIDE: i32 = DOT_STRIDE as i32;
    #[constant]
    const COUNTER_STRIDE: i32 = COUNTER_STRIDE as i32;
    /// `units()` U_CC bits for summons and forms (see `cc_flags`).
    #[constant]
    const CC_CONTROLLABLE: i32 = 16;
    #[constant]
    const CC_BEAR_FORM: i32 = 32;
    #[constant]
    const CC_SUMMON_BEAR: i32 = 64;
    #[constant]
    const CC_SUMMON_FAMILIAR: i32 = 128;
    #[constant]
    const CC_STONE_FORM: i32 = 256;

    /// Start a match. `seed` < 0 deals a fresh seed from the clock, so the bots'
    /// lineup and the match differ every time; a seed >= 0 replays exactly.
    /// The player always plays `hero`.
    #[func]
    fn new_match(&mut self, hero: i64, practice: bool, seed: i64) {
        let h = hero.clamp(0, HEROES.len() as i64 - 1) as usize;
        let seed = if seed < 0 { fresh_seed() } else { seed as u64 };
        let mut g = Game::with_seed(h, seed);
        g.inner.practice = practice;
        self.seen = g.inner.cue_seq;
        self.g = Some(g);
        self.hero = h;
        self.reset_presentation();
    }

    #[func]
    fn has_match(&self) -> bool {
        self.g.is_some()
    }

    /// Advance exactly one 30 Hz tick and collect its cues and new effects.
    #[func]
    fn tick(&mut self) {
        self.game_mut().step(TICK);
        self.ticks += 1;
        self.harvest(None);
    }

    /// Advance `n` ticks without collecting anything for presentation (fast-forward).
    #[func]
    fn fast_forward(&mut self, n: i64) {
        for _ in 0..n.max(0) {
            if self.game().winner.is_some() {
                break;
            }
            self.game_mut().step(TICK);
            self.ticks += 1;
        }
        let g = self.g.as_ref().unwrap();
        self.seen = g.inner.cue_seq;
        for c in &mut self.cues {
            c.clear();
        }
        self.spawned.clear();
    }

    #[func]
    fn set_autopilot(&mut self, on: bool) {
        self.game_mut().inner.autopilot = on;
    }
    #[func]
    fn autopilot(&self) -> bool {
        self.game().inner.autopilot
    }
    #[func]
    fn practice(&self) -> bool {
        self.game().inner.practice
    }
    /// How sharply team `team`'s bots play: 0 easy, 1 normal, 2 hard (reaction
    /// time, last-hit timing and teamwork; no level changes a stat).
    #[func]
    fn set_difficulty(&mut self, team: i64, level: i64) {
        let d = Difficulty::from_index(level.clamp(0, 2) as usize);
        self.game_mut().set_difficulty(team.clamp(0, 1) as usize, d);
    }
    #[func]
    fn difficulty(&self, team: i64) -> i64 {
        self.game().inner.difficulty[team.clamp(0, 1) as usize] as i64
    }
    /// Names of the difficulty levels, in `set_difficulty` order.
    #[func]
    fn difficulty_names() -> PackedStringArray {
        DIFFICULTY_NAMES.iter().map(|s| GString::from(*s)).collect()
    }
    #[func]
    fn set_practice(&mut self, on: bool) {
        self.game_mut().inner.practice = on;
    }
    #[func]
    fn time(&self) -> f32 {
        self.game().time
    }
    /// -1 while the match runs, else the winning team.
    #[func]
    fn winner(&self) -> i64 {
        self.game().winner.map_or(-1, |w| w as i64)
    }
    #[func]
    fn score(&self) -> PackedInt32Array {
        let s = self.game().score;
        PackedInt32Array::from(&[s[0] as i32, s[1] as i32])
    }
    #[func]
    fn wave(&self) -> i64 {
        self.game().inner.wave as i64
    }
    /// Sim time of the next lane wave (the opening horn while `wave()` is 0).
    #[func]
    fn next_wave(&self) -> f32 {
        self.game().inner.next_wave
    }
    #[func]
    fn unit_count(&self) -> i64 {
        self.game().units.len() as i64
    }
    #[func]
    fn hero(&self) -> i64 {
        self.g
            .as_ref()
            .and_then(|g| g.hero_of(self.view))
            .unwrap_or(self.hero) as i64
    }

    /// All units as the viewing seat sees them, `UNIT_STRIDE` floats each (see
    /// `sim_layout.gd`).
    #[func]
    fn units(&self) -> PackedFloat32Array {
        self.units_seen(self.vt(), self.view)
    }
    /// `units()` as team `team` sees them (its fog, its denies): for a second human seat.
    #[func]
    fn units_for_team(&self, team: i64) -> PackedFloat32Array {
        let team = Self::side(team);
        self.units_seen(team, self.game().seat_of_team(team))
    }

    /// Ranged basic attacks in flight: x, y, target x, target y, team, kind, hero, speed, src, tgt.
    #[func]
    fn projectiles(&self) -> PackedFloat32Array {
        self.projectiles_for_team(self.vt() as i64)
    }
    /// `projectiles()` as team `team` sees them.
    #[func]
    fn projectiles_for_team(&self, team: i64) -> PackedFloat32Array {
        let g = self.game();
        let team = Self::side(team);
        let mut out = Vec::with_capacity(g.inner.projectiles.len() * PROJ_STRIDE);
        for p in g.inner.projectiles.iter() {
            if !g.shows_projectile(team, p) {
                continue;
            }
            let (k, h) = kind_code(p.kind);
            out.extend_from_slice(&[
                p.pos.x,
                p.pos.y,
                p.target_pos.x,
                p.target_pos.y,
                p.team as f32,
                k,
                h,
                p.speed,
                p.src as f32,
                p.tgt as f32,
            ]);
        }
        PackedFloat32Array::from(out)
    }

    /// Live spell effects (legacy basic-attack streaks are skipped):
    /// kind, team, from x/y, to x/y, radius, life, duration, -1, -1, -1, origin visible.
    #[func]
    fn effects(&self) -> PackedFloat32Array {
        self.effects_for_team(self.vt() as i64)
    }
    /// `effects()` as team `team` sees them.
    #[func]
    fn effects_for_team(&self, team: i64) -> PackedFloat32Array {
        let g = self.game();
        let team = Self::side(team);
        let mut out = vec![];
        for e in &g.effects {
            if (e.kind == 0 && e.radius <= 0.) || !e.seen[team] {
                continue;
            }
            out.extend_from_slice(&[
                e.kind as f32,
                e.team as f32,
                e.from.x,
                e.from.y,
                e.to.x,
                e.to.y,
                e.radius,
                e.life,
                e.duration,
                -1.,
                -1.,
                -1.,
                e.from_seen[team] as u8 as f32,
            ]);
        }
        PackedFloat32Array::from(out)
    }

    /// Travelling spells (boulder, fireball, soul bolt, grenade): x, y, destination x/y
    /// (the target's position when homing), team, Fx kind, caster hero, slot, speed, caster.
    #[func]
    fn missiles(&self) -> PackedFloat32Array {
        let g = self.game();
        let vt = self.vt();
        let mut out = Vec::with_capacity(g.inner.missiles.len() * MISSILE_STRIDE);
        for m in g.inner.missiles.iter() {
            if !g.shows_missile(vt, m) {
                continue;
            }
            let to = match m.tgt {
                Some((t, id)) if g.units.get(t).is_some_and(|v| v.id == id) => g.units[t].pos,
                _ => m.to,
            };
            out.extend_from_slice(&[
                m.pos.x,
                m.pos.y,
                to.x,
                to.y,
                m.team as f32,
                m.kind as f32,
                m.hero as f32,
                m.slot as f32,
                m.speed,
                m.src as f32,
            ]);
        }
        PackedFloat32Array::from(out)
    }

    /// Lasting areas (burning ground, groves, chill fields, whirlwinds, arrow rain):
    /// x, y, end x/y (a capsule; equal for circles), radius, team, Fx kind, seconds left,
    /// caster, followed unit (-1 when fixed), channelled (0/1), caster hero.
    #[func]
    fn zones(&self) -> PackedFloat32Array {
        let g = self.game();
        let vt = self.vt();
        let mut out = Vec::with_capacity(g.inner.zones.len() * ZONE_STRIDE);
        for z in g.inner.zones.iter() {
            if !g.shows_zone(vt, z) {
                continue;
            }
            let hero = match g.units.get(z.src).map(|u| u.kind) {
                Some(Kind::Hero(h)) => h as f32,
                _ => -1.,
            };
            out.extend_from_slice(&[
                z.pos.x,
                z.pos.y,
                z.to.x,
                z.to.y,
                z.r,
                z.team as f32,
                z.kind as f32,
                z.left,
                z.src as f32,
                z.follow.map_or(-1., |f| f as f32),
                z.channel as i32 as f32,
                hero,
            ]);
        }
        PackedFloat32Array::from(out)
    }

    /// Damage over time: target unit, Fx kind (17 venom, 8 thorns), seconds left, source.
    #[func]
    fn dots(&self) -> PackedFloat32Array {
        let g = self.game();
        let vt = self.vt();
        let mut out = Vec::with_capacity(g.inner.dots.len() * DOT_STRIDE);
        for d in &g.inner.dots {
            if g.shows_dot(vt, d) {
                out.extend_from_slice(&[d.tgt as f32, d.kind as f32, d.left, d.src as f32]);
            }
        }
        PackedFloat32Array::from(out)
    }

    /// The player's team's sight (fog of war): `vision_size()`² bytes, row by row from
    /// the map's (0, 0) corner, 255 where Dawn sees now and 0 in the fog. Each cell is
    /// `vision_cell()` sim units across. Enemies in the fog carry `F_HIDDEN`.
    #[func]
    fn vision_grid(&self) -> PackedByteArray {
        self.vision_for_team(self.vt() as i64)
    }
    /// `vision_grid()` for team `team`'s sight.
    #[func]
    fn vision_for_team(&self, team: i64) -> PackedByteArray {
        let s = &self.game().inner.sight;
        let team = Self::side(team);
        let n = vision::N;
        let out: Vec<u8> = (0..n * n)
            .map(|k| if s.cell(team, k % n, k / n) { 255 } else { 0 })
            .collect();
        PackedByteArray::from(out.as_slice())
    }

    /// The same grid as an `Image.FORMAT_LA8` fog mask: two bytes per cell, alpha 255
    /// in the fog and 0 where Dawn sees, so the client can draw it straight over the
    /// minimap or sample it in a shader. Luminance is 255 where Dawn's eyes on high
    /// ground or flying (wards) see the cell, else 0 (always 0 in the fog): the 3D fog
    /// darkens the high ground inside a cell Dawn sees only from below.
    #[func]
    fn vision_fog_la8(&self) -> PackedByteArray {
        self.vision_fog_la8_for_team(self.vt() as i64)
    }
    /// `vision_fog_la8()` for team `team`'s sight.
    #[func]
    fn vision_fog_la8_for_team(&self, team: i64) -> PackedByteArray {
        let s = &self.game().inner.sight;
        let team = Self::side(team);
        let n = vision::N;
        let high = &s.up[team][1];
        let mut out = vec![0u8; n * n * 2];
        for k in 0..n * n {
            let seen = s.cell(team, k % n, k / n);
            out[2 * k] = if seen && high[k / 64] >> (k % 64) & 1 != 0 {
                255
            } else {
                0
            };
            out[2 * k + 1] = if seen { 0 } else { 255 };
        }
        PackedByteArray::from(out.as_slice())
    }

    /// Cells per side of `vision_grid()`.
    #[func]
    fn vision_size() -> i64 {
        vision::N as i64
    }

    /// Sim units per `vision_grid()` cell.
    #[func]
    fn vision_cell() -> f32 {
        vision::CELL
    }

    /// Effects created since the last call, with the caster's hero index and slot when
    /// known (hero -2 marks a delayed landing such as Glacial Comet).
    #[func]
    fn take_spawned(&mut self) -> PackedFloat32Array {
        PackedFloat32Array::from(std::mem::take(&mut self.spawned))
    }

    /// Cues since the last call: type, time, x, y, a, b, id of unit a (miss cause for
    /// Miss: 0 uphill, 1 evaded), news. Only what the player's team saw happen arrives; `news` is 1
    /// for an enemy hero's death in the fog, which the client announces but must not
    /// show or play at its position, else 0.
    #[func]
    fn take_cues(&mut self) -> PackedFloat32Array {
        let vt = self.vt();
        PackedFloat32Array::from(std::mem::take(&mut self.cues[vt]))
    }
    /// `take_cues()` for team `team` (the viewing seat's team shares `take_cues`'
    /// buffer): what that team saw happen since its last call.
    #[func]
    fn cues_for_team(&mut self, team: i64) -> PackedFloat32Array {
        PackedFloat32Array::from(std::mem::take(&mut self.cues[Self::side(team)]))
    }

    // ------------------------------------------------------------ player orders

    /// Right click / A-click. Returns false when the click hit a protected enemy
    /// structure (the 2D client shows a toast instead of ordering).
    #[func]
    fn order(&mut self, x: f32, y: f32, attack_move: bool) -> bool {
        self.order_for(self.view as i64, x, y, attack_move)
    }
    /// `order` for hero slot `slot` (a human seat).
    #[func]
    fn order_for(&mut self, slot: i64, x: f32, y: f32, attack_move: bool) -> bool {
        let i = Self::seat(slot);
        let target = vec2(x, y);
        let g = self.game_mut();
        let team = g.units[i].team;
        let blocked = g.units.iter().enumerate().any(|(j, v)| {
            v.team != team
                && v.team < 2
                && v.hp > 0.
                && g.invulnerable(j)
                && v.pos.distance(target) < sim::radius(v.kind) + 35.
        });
        if blocked {
            return false;
        }
        g.order_by(i, Self::pt(x, y), attack_move);
        true
    }
    /// Explicit ground-only right click / A-click. The Godot client has already
    /// resolved unit and pickup targets, so this never performs a second pick.
    /// Returns the accepted, terrain- and structure-resolved destination, or a
    /// `dead` rejection when the player cannot receive orders.
    #[func]
    fn ground_order(&mut self, x: f32, y: f32, attack_move: bool) -> VarDictionary {
        self.ground_order_for(self.view as i64, x, y, attack_move)
    }
    /// `ground_order` for hero slot `slot`.
    #[func]
    fn ground_order_for(&mut self, slot: i64, x: f32, y: f32, attack_move: bool) -> VarDictionary {
        let o = self.run(
            Self::seat(slot),
            Command::Ground {
                x,
                y,
                attack: attack_move,
            },
        );
        Self::outcome_variant(o).to::<VarDictionary>()
    }
    /// Right click (or A-click) on a unit the client picked on screen: attack unit `i` by
    /// its sim id, so the order goes to the unit the player clicked and not to whoever
    /// stands nearest that spot. Returns 0 when ordered; 1 for a protected enemy
    /// structure (nothing ordered); 2 when unit `i` is no longer sim id `id`, is dead or
    /// hidden, or is an ally the player can't deny (order the ground instead).
    #[func]
    fn attack_unit(&mut self, i: i64, id: i64) -> i64 {
        self.attack_unit_for(self.view as i64, i, id)
    }
    /// `attack_unit` for hero slot `slot`.
    #[func]
    fn attack_unit_for(&mut self, slot: i64, i: i64, id: i64) -> i64 {
        let unit = Self::arg(i);
        let id = Self::arg(id);
        Self::code(self.run(Self::seat(slot), Command::Attack { unit, id }))
    }
    /// Where the player's move (or attack-move) order now ends, for an order just given
    /// at sim point (x, y): (x, y) itself on open ground, else the open ground on the
    /// hero's side of the trees or cliff clicked (`Game::order`). (x, y) when the order
    /// is something else (an attack, a pick-up).
    #[func]
    fn move_goal(&self, x: f32, y: f32) -> Vector2 {
        match self.game().inner.ex[self.view].order {
            Order::Move(p) | Order::AttackMove(p) => Vector2::new(p.x, p.y),
            _ => Vector2::new(x, y),
        }
    }
    /// Units can stand at sim point (x, y) (the walkability grid: not in the trees, on a
    /// cliff face or past the map's rim).
    #[func]
    fn walkable(&self, x: f32, y: f32) -> bool {
        nav::grid().walkable(Self::pt(x, y))
    }
    /// S: stop, then idle (acquires and chases enemies that come near).
    #[func]
    fn stop(&mut self) {
        self.stop_for(self.view as i64);
    }
    #[func]
    fn stop_for(&mut self, slot: i64) {
        self.run(Self::seat(slot), Command::Stop);
    }
    /// D: hold position (attacks only what comes into range, never chases).
    #[func]
    fn hold(&mut self) {
        self.hold_for(self.view as i64);
    }
    #[func]
    fn hold_for(&mut self, slot: i64) {
        self.run(Self::seat(slot), Command::Hold);
    }
    /// Cast the player's ability `slot` at (x, y). The cue and any effect it spawns are
    /// collected at once (see `harvest`), so the next `take_spawned` has the cast's visual.
    #[func]
    fn cast(&mut self, slot: i64, x: f32, y: f32) -> bool {
        self.cast_for(self.view as i64, slot, x, y)
    }
    /// `cast` for hero slot `seat`.
    #[func]
    fn cast_for(&mut self, seat: i64, slot: i64, x: f32, y: f32) -> bool {
        let slot = Self::arg(slot);
        Self::flag(self.run(Self::seat(seat), Command::Cast { slot, x, y }))
    }
    /// Use active item `slot` (an index into `active_items()`) aimed at (x, y).
    /// Like `cast`, the cue and the effects it spawns are collected at once.
    #[func]
    fn use_item(&mut self, slot: i64, x: f32, y: f32) -> bool {
        self.use_item_for(self.view as i64, slot, x, y)
    }
    #[func]
    fn use_item_for(&mut self, seat: i64, slot: i64, x: f32, y: f32) -> bool {
        let slot = Self::arg(slot);
        Self::flag(self.run(Self::seat(seat), Command::UseItem { slot, x, y }))
    }
    /// Where the player's Wayglass Shard aimed at sim point (x, y) would land now: the
    /// same `sim::landing` the item uses (open ground nearest the aim, never past
    /// `WAYGLASS_RANGE` from the hero).
    #[func]
    fn item_landing(&self, x: f32, y: f32) -> Vector2 {
        let g = self.game();
        let q = sim::landing(g.units[self.view].pos, Self::pt(x, y), sim::WAYGLASS_RANGE);
        Vector2::new(q.x, q.y)
    }
    /// Counterplay per hero (rows 0-9, `COUNTER_STRIDE` floats each), as Dawn may know
    /// it (`Game::counterplay`): Landslide pin count in seconds (of `pin_time()`), bind
    /// seconds left, the binder's steps left, the binder's unit index while Dawn sees her
    /// (else -1), the bound hero's distance from her (0 when unseen), and 1 when the row
    /// holds anything (0 for a hero Dawn can't see: nothing about it is told).
    #[func]
    fn counterplay(&self) -> PackedFloat32Array {
        let g = self.game();
        let vt = self.vt();
        let mut out = Vec::with_capacity(10 * COUNTER_STRIDE);
        for i in 0..10 {
            match g.counterplay(i, vt) {
                Some(c) => out.extend_from_slice(&[
                    c.pin,
                    c.bind,
                    c.steps as f32,
                    c.binder.map_or(-1., |s| s as f32),
                    c.reach,
                    1.,
                ]),
                None => out.extend_from_slice(&[0., 0., 0., -1., 0., 0.]),
            }
        }
        PackedFloat32Array::from(out)
    }
    /// Landslide: seconds in the heavy ground before it pins.
    #[func]
    fn pin_time() -> f32 {
        sim::PIN_TIME
    }
    /// Deathmark: the leash past which Mortessa steps behind the bound hero.
    #[func]
    fn bind_leash() -> f32 {
        sim::BIND_LEASH
    }
    /// The Watchlight's slot key, then a click: plant a Watchlight at (x, y),
    /// walking into `ward_info()["range"]` first. False without one or while items are disabled.
    #[func]
    fn plant(&mut self, x: f32, y: f32) -> bool {
        self.plant_for(self.view as i64, x, y)
    }
    #[func]
    fn plant_for(&mut self, slot: i64, x: f32, y: f32) -> bool {
        Self::flag(self.run(Self::seat(slot), Command::Plant { x, y }))
    }
    /// The Watchlight as the player's shop and HUD show it: `shop()` index
    /// (`item`), price, Dawn's stock and the seconds to its next restock (0 while
    /// full), the stock's cap, how many the player carries and may carry, plant
    /// range, sight radius and lifetime. `held` counts the inventory's, `owned`
    /// the stash's and the courier's too (the carry limit counts them all).
    #[func]
    fn ward_info(&self) -> VarDictionary {
        let g = self.game();
        let (me, vt) = (self.view, self.vt());
        let mut d = VarDictionary::new();
        d.set("item", sim::WATCHLIGHT as i64);
        d.set("price", SHOP[sim::WATCHLIGHT].2 as i64);
        d.set("stock", g.ward_stock(vt) as i64);
        d.set("restock", g.ward_restock_in(vt));
        d.set("stock_max", sim::WARD_STOCK.1 as i64);
        d.set("held", g.units[me].items[sim::WATCHLIGHT] as i64);
        d.set("owned", g.owned(me, sim::WATCHLIGHT) as i64);
        d.set("carry", sim::WARD_CARRY as i64);
        d.set("range", sim::WARD_RANGE);
        d.set("sight", vision::WARD_SIGHT);
        d.set("life", sim::WARD_LIFE);
        d.set("disabled", g.items_disabled(me));
        d
    }
    /// `shop()` index of the Watchlight: its stack fills one inventory slot.
    #[func]
    fn ward_item() -> i64 {
        sim::WATCHLIGHT as i64
    }
    #[func]
    fn bloodmoon_item() -> i64 {
        sim::BLOODMOON_FANG as i64
    }
    /// The aim preview for planting a Watchlight at (x, y), in `aim_plan`'s shape:
    /// aim "point", the plant range as the ring, the ward's spot as `dest`, and where
    /// the hero will walk to first (`walk`, `stand`) when the spot is out of range.
    #[func]
    fn ward_plan(&self, x: f32, y: f32) -> VarDictionary {
        let g = self.game();
        let me = self.view;
        let from = g.units[me].pos;
        let p = vec2(x, y).clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
        let walk = from.distance(p) > sim::WARD_RANGE;
        let stand = if walk {
            p + (from - p).normalize_or_zero() * (sim::WARD_RANGE - 4.)
        } else {
            from
        };
        let dest = nav::grid().nearest_open(p);
        let v = |q: Vec2| Vector2::new(q.x, q.y);
        let mut d = VarDictionary::new();
        d.set("slot", -1i64);
        d.set("rank", 1i64);
        d.set("aim", "point");
        d.set("at", v(p));
        d.set("from", v(from));
        d.set("dest", v(dest));
        d.set("range", sim::WARD_RANGE);
        d.set("radius", 70.0f32);
        d.set("walk", walk);
        d.set("stand", v(stand));
        d.set("target", -1i64);
        d.set(
            "ready",
            g.units[me].hp > 0. && g.units[me].items[sim::WATCHLIGHT] > 0 && !g.items_disabled(me),
        );
        d
    }
    /// T (or the scroll's slot key), then a click: read a Lodestar Scroll toward
    /// (x, y). The player stands channelling `tp_info()["channel"]` seconds, then
    /// appears beside the allied tower nearest the click (or at the fountain). A
    /// stun, silence or any order breaks it. False when it can't start now.
    #[func]
    fn teleport(&mut self, x: f32, y: f32) -> bool {
        self.teleport_for(self.view as i64, x, y)
    }
    #[func]
    fn teleport_for(&mut self, slot: i64, x: f32, y: f32) -> bool {
        Self::flag(self.run(Self::seat(slot), Command::Teleport { x, y }))
    }
    /// Alt + left click (on the field or the minimap): ping sim point (x, y) for
    /// the player's team. Returns the ping's kind (0 fight, 1 push, 2 defend, 3
    /// gather: what lies there, `Game::ping_kind`), or -1 when the rate limit
    /// refuses it. Allied bots answer the call.
    #[func]
    fn ping(&mut self, x: f32, y: f32) -> i64 {
        self.ping_for(self.view as i64, x, y)
    }
    /// `ping` for hero slot `slot`. Like `cast`, the ping's cue is collected at once,
    /// so its sound and minimap rings come on the click's frame.
    #[func]
    fn ping_for(&mut self, slot: i64, x: f32, y: f32) -> i64 {
        Self::code(self.run(Self::seat(slot), Command::Ping { x, y }))
    }
    /// The sim-resolved unit for the newest matching team ping: unit index and id,
    /// or an empty array for a gathering with no unit target.
    #[func]
    fn ping_target(&self, x: f32, y: f32, kind: i64, src: i64) -> PackedInt32Array {
        let g = self.game();
        let target = g
            .pings(self.vt())
            .filter(|q| {
                q.src == src.max(0) as usize
                    && q.kind.index() == kind.clamp(0, 3) as usize
                    && q.pos.distance(Self::pt(x, y)) < 1.
            })
            .last();
        target
            .and_then(|q| q.on)
            .map(|(unit, id)| PackedInt32Array::from([unit as i32, id as i32].as_slice()))
            .unwrap_or_default()
    }

    /// The pings the player's team sees now (its own and its bots'), 5 floats each:
    /// x, y, kind (as `ping`), age in seconds, the pinging hero's unit index.
    #[func]
    fn pings(&self) -> PackedFloat32Array {
        self.pings_for_team(self.vt() as i64)
    }
    /// `pings()` for team `team`.
    #[func]
    fn pings_for_team(&self, team: i64) -> PackedFloat32Array {
        let g = self.game();
        let mut out = Vec::new();
        for q in g.pings(Self::side(team)) {
            out.extend_from_slice(&[
                q.pos.x,
                q.pos.y,
                q.kind.index() as f32,
                g.time - q.time,
                q.src as f32,
            ]);
        }
        PackedFloat32Array::from(out.as_slice())
    }
    /// The player's allied bots now on a ping's call (their unit indices).
    #[func]
    fn ping_answering(&self) -> PackedInt32Array {
        let g = self.game();
        let first = self.vt() * 5;
        (first..first + 5)
            .filter(|&j| j != self.view && g.answering(j))
            .map(|j| j as i32)
            .collect()
    }
    /// Seconds a ping's marker shows.
    #[func]
    fn ping_life() -> f32 {
        sim::PING_LIFE
    }
    /// Names of the ping kinds, in `ping`'s order.
    #[func]
    fn ping_names() -> PackedStringArray {
        sim::PING_NAMES.iter().map(|s| GString::from(*s)).collect()
    }
    /// Allied bot indices that responded to the latest player ping or chat-wheel directive.
    #[func]
    fn last_call_responders(&self) -> PackedInt32Array {
        self.game()
            .last_call_responders(self.vt())
            .iter()
            .map(|&j| j as i32)
            .collect()
    }
    /// `Y`/`U` radial chat-wheel directive (`call`: 0..11) aimed at sim point (x, y).
    /// Returns the number of allied bots responding, or -1 if invalid or rate-limited.
    #[func]
    fn chat_wheel(&mut self, call: i64, x: f32, y: f32) -> i64 {
        self.chat_wheel_for(self.view as i64, call, x, y)
    }
    #[func]
    fn chat_wheel_for(&mut self, slot: i64, call: i64, x: f32, y: f32) -> i64 {
        let call = Self::arg(call);
        Self::code(self.run(Self::seat(slot), Command::Chat { call, x, y }))
    }
    /// Labels of the 12 radial chat-wheel options, in `chat_wheel` order.
    #[func]
    fn chat_wheel_names() -> PackedStringArray {
        CHAT_CALLS.iter().map(|s| GString::from(*s)).collect()
    }
    #[func]
    fn chat_calls() -> PackedStringArray {
        Self::chat_wheel_names()
    }
    /// Activate Dawn's five-second tower and lane-creep Fortification.
    #[func]
    fn fortify(&mut self) -> bool {
        self.fortify_for(self.view as i64)
    }
    /// Fortify the team of hero slot `slot`.
    #[func]
    fn fortify_for(&mut self, slot: i64) -> bool {
        Self::flag(self.run(Self::seat(slot), Command::Fortify))
    }

    #[func]
    fn fortify_state(&self) -> VarDictionary {
        let g = self.game();
        let vt = self.vt();
        let mut d = VarDictionary::new();
        d.set("left", g.inner.fortify_left[vt]);
        d.set("cd", g.inner.fortify_cd[vt]);
        d.set("enemy_left", g.inner.fortify_left[1 - vt]);
        d.set("duration", sim::FORTIFY_DURATION);
        d.set("cooldown", sim::FORTIFY_COOLDOWN);
        d
    }

    /// Hides or restores the macOS Dock and menu bar during true borderless fullscreen.
    #[func]
    fn set_macos_fullscreen_chrome(hidden: bool) -> bool {
        crate::macos_window::set_kiosk_chrome_hidden(hidden)
    }
    /// Active macOS `NSApplication.presentationOptions` bitmask (0 on non-macOS).
    #[func]
    fn macos_presentation_options() -> i64 {
        crate::macos_window::presentation_options() as i64
    }
    /// Recent team-only chat callouts for Dawn: [[time, src, call, text], ...] oldest first.
    #[func]
    fn chat_messages(&self) -> VarArray {
        let mut a = VarArray::new();
        for m in self.game().chat_log(self.vt()) {
            a.push(
                &varray![m.time, m.src as i64, m.call.index() as i64, m.text.as_str()].to_variant(),
            );
        }
        a
    }
    /// The Lodestar Scroll as the HUD shows it: `shop()` index (`item`), price,
    /// channel seconds, cooldown (`cooldown`, and `cd` left now), the scrolls in
    /// the player's bag (`held`), owned anywhere (`owned`) and on the courier (`cargo`), whether one may be
    /// read now (`ready`), and whether the player is reading one (`reading`, with
    /// `left` seconds of channel).
    #[func]
    fn tp_info(&self) -> VarDictionary {
        let g = self.game();
        let k = items::LODESTAR;
        let slot = items::active_slot(k).unwrap_or(0);
        let me = self.view;
        let e = &g.inner.ex[me];
        let mut d = VarDictionary::new();
        d.set("item", k as i64);
        d.set("price", SHOP[k].2 as i64);
        d.set("channel", sim::TP_CHANNEL);
        d.set("cooldown", items::ITEM_COOLDOWN[slot]);
        d.set("cd", g.item_cooldown(me, slot));
        d.set(
            "held",
            (g.purse(me).tp_scrolls + g.units[me].items[k]) as i64,
        );
        d.set("owned", g.owned(me, k) as i64);
        d.set("cargo", g.courier(me).carry[k] as i64);
        d.set("ready", g.tp_ready(me));
        d.set("reading", e.tp.is_some());
        d.set("left", if e.tp.is_some() { e.channel } else { 0. });
        d.set("min", sim::TP_MIN);
        d
    }
    /// The aim preview for a Lodestar Scroll aimed at (x, y), in `aim_plan`'s
    /// shape: aim "point", the landing as `dest` (beside the allied tower nearest
    /// the aim, or at the fountain), `structure` the tower's unit index (-1 the
    /// fountain), `range` 0 (any distance), `too_close` when the landing is under
    /// `tp_info()["min"]` away, and `ready` when it would start now.
    #[func]
    fn tp_plan(&self, x: f32, y: f32) -> VarDictionary {
        let g = self.game();
        let me = self.view;
        let from = g.units[me].pos;
        let p = vec2(x, y).clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
        let (dest, to) = g.tp_target(me, p);
        let close = from.distance(to) < sim::TP_MIN;
        let v = |q: Vec2| Vector2::new(q.x, q.y);
        let mut d = VarDictionary::new();
        d.set("slot", -1i64);
        d.set("rank", 1i64);
        d.set("aim", "point");
        d.set("at", v(p));
        d.set("from", v(from));
        d.set("dest", v(to));
        d.set("structure", dest.map_or(-1, |s| s as i64));
        d.set("range", 0.0f32);
        d.set("radius", 90.0f32);
        d.set("walk", false);
        d.set("stand", v(from));
        d.set("target", -1i64);
        d.set("too_close", close);
        d.set("ready", g.tp_ready(me) && !close);
        d
    }
    /// Teleports under way that Dawn sees (its own heroes' always, an enemy's
    /// where Dawn sees the landing), 5 floats each: hero unit index, its team,
    /// landing x and y, seconds of channel left.
    #[func]
    fn teleports(&self) -> PackedFloat32Array {
        self.teleports_for_team(self.vt() as i64)
    }
    /// `teleports()` as team `team` sees them.
    #[func]
    fn teleports_for_team(&self, team: i64) -> PackedFloat32Array {
        let g = self.game();
        let mut out = Vec::new();
        for (i, at, left) in g.teleports(Self::side(team)) {
            out.extend_from_slice(&[i as f32, g.units[i].team as f32, at.x, at.y, left]);
        }
        PackedFloat32Array::from(out.as_slice())
    }
    /// Where each hero's courier waits at its fountain, by hero index (10 points).
    #[func]
    fn courier_homes() -> PackedVector2Array {
        let v: Vec<Vector2> = (0..10)
            .map(|h| {
                let p = sim::courier_home(h);
                Vector2::new(p.x, p.y)
            })
            .collect();
        PackedVector2Array::from(v.as_slice())
    }
    /// Lodestar Scroll teleports each team's heroes have landed: [Dawn, Dusk].
    #[func]
    fn tp_landed(&self) -> PackedInt32Array {
        let g = self.game();
        PackedInt32Array::from(&g.inner.tp_landed.map(|n| n as i32))
    }
    /// Height tier at sim point (x, y): 0 river (low ground), 1 lanes and jungle,
    /// 2 base plateaus and jungle ledges (`layout::tiers`).
    #[func]
    fn tier_at(x: f32, y: f32) -> i64 {
        eclipse_lanes::layout::tier_at(vec2(x, y)) as i64
    }
    /// The tiers as an `Image.FORMAT_L8` map, `res`² bytes row by row from the map's
    /// (0, 0) corner: 0 low, 128 mid, 255 high. The fog shader reads it to keep
    /// unseen high ground darker than the ground below it.
    #[func]
    fn tier_map(res: i64) -> PackedByteArray {
        let n = res.clamp(16, 2048) as usize;
        let cell = SIZE / n as f32;
        let tiers = &eclipse_lanes::layout::tiers::ramps();
        let out: Vec<u8> = (0..n * n)
            .map(|k| {
                let p = vec2(((k % n) as f32 + 0.5) * cell, ((k / n) as f32 + 0.5) * cell);
                // up a ramp the tier turns from mid to high half way (the sim's rule):
                // fade it over the middle of the ramp so the fog doesn't step there
                if let Some(r) = tiers
                    .iter()
                    .find(|r| r.on(p) && r.upper == 2 && r.lower == 1)
                {
                    let (t, _) = r.local(p);
                    let up = 1. - ((t / r.half_len + 1.) * 0.5 - 0.35).clamp(0., 0.3) / 0.3;
                    return (128. + 127. * up * up * (3. - 2. * up)) as u8;
                }
                [0u8, 128, 255][eclipse_lanes::layout::tier_at(p) as usize]
            })
            .collect();
        PackedByteArray::from(out.as_slice())
    }
    /// Keys 1 to 6: use the item in inventory slot `s` (0-5, as in
    /// `hero_state()["slots"]`) aimed at (x, y). False for an empty slot or an
    /// item without a use.
    #[func]
    fn use_slot(&mut self, s: i64, x: f32, y: f32) -> bool {
        self.use_slot_for(self.view as i64, s, x, y)
    }
    #[func]
    fn use_slot_for(&mut self, slot: i64, s: i64, x: f32, y: f32) -> bool {
        let s = Self::arg(s);
        Self::flag(self.run(Self::seat(slot), Command::UseSlot { slot: s, x, y }))
    }
    /// `shop()` index of each item with a use, in `item_cd` order.
    #[func]
    fn active_items() -> PackedInt32Array {
        PackedInt32Array::from(&sim::ACTIVE_ITEMS.map(|k| k as i32))
    }
    /// The Gloamwell, as Dawn may know it: whether it stands (`active`), where it
    /// stands or rises next (`x`, `y`, `spot`), seconds to the next rising (`next`,
    /// 0 while it stands), its ring (`radius`), Dawn's claim so far and the time a
    /// claim takes (`claim`, `claim_time`), the enemy's claim only while Dawn sees
    /// the ring (`enemy_claim`, else -1), whether both sides visibly stand in the ring
    /// now (`contested`), each team's Favor seconds (`favor`), and the Favor's reward:
    /// `favor_time` seconds of +`favor_damage` spell damage and +`favor_speed` speed.
    #[func]
    fn shrine(&self) -> VarDictionary {
        let g = self.game();
        let sh = &g.inner.shrine;
        let vt = self.vt();
        let p = g.shrine_target();
        let mut d = VarDictionary::new();
        d.set("active", sh.active);
        d.set("x", p.x);
        d.set("y", p.y);
        let spot = if sh.active { sh.spot } else { sh.risen % 2 };
        let next = if sh.active {
            0.
        } else {
            (sh.next - g.time).max(0.)
        };
        d.set("spot", spot as i64);
        d.set("next", next);
        d.set("radius", sim::SHRINE_RADIUS);
        d.set("claim", sh.claim[vt]);
        d.set("claim_time", sim::SHRINE_CLAIM);
        let enemy_claim = if sh.active && g.sees(vt, p) {
            sh.claim[1 - vt]
        } else {
            -1.
        };
        d.set("enemy_claim", enemy_claim);
        // both sides stand in the ring now (the claim freezes), as far as Dawn can see:
        // an enemy hidden by fog or invisibility doesn't count
        let inside = |t: usize| {
            (0..10).any(|j| {
                g.units[j].team == t
                    && g.units[j].hp > 0.
                    && g.units[j].pos.distance(p) <= sim::SHRINE_RADIUS
                    && !g.hidden(j, vt)
            })
        };
        d.set("contested", sh.active && inside(0) && inside(1));
        d.set("favor", &PackedFloat32Array::from(&sh.favor));
        d.set("favor_time", sim::FAVOR_TIME);
        d.set("favor_damage", sim::FAVOR_DAMAGE);
        d.set("favor_speed", sim::FAVOR_SPEED);
        d
    }
    /// The jungle as Dawn may know it: `camps` (x, y, kind, side, likely up for Dawn,
    /// 5 floats each), `pit` (Tharvok's pit), `boss_up` / `boss_seen` (what Dawn last
    /// knew of him and when: seeing the pit tells; his fall is public), `boss_visible`
    /// (Dawn sees the pit now), `boss` (his unit index while Dawn sees him, else -1),
    /// `drops` (id, item, x, y, seconds left, 5 floats each, ground items Dawn sees),
    /// `embers` (each hero's Tide Ember seconds left, 0 = none: the holder is public),
    /// `slain` (time, team per kill).
    #[func]
    fn jungle(&self) -> VarDictionary {
        self.jungle_for_team(self.vt() as i64)
    }
    /// `jungle()` as team `team` knows it.
    #[func]
    fn jungle_for_team(&self, team: i64) -> VarDictionary {
        let g = self.game();
        let team = Self::side(team);
        let mut d = VarDictionary::new();
        let mut camps = Vec::with_capacity(g.inner.camps.len() * 5);
        for (k, c) in g.inner.camps.iter().enumerate() {
            camps.extend_from_slice(&[
                c.pos.x,
                c.pos.y,
                c.kind as f32,
                c.side as f32,
                g.camp_up(team, k) as i32 as f32,
            ]);
        }
        d.set("camps", &PackedFloat32Array::from(camps));
        d.set("pit", Vector2::new(sim::BOSS_PIT.x, sim::BOSS_PIT.y));
        let (up, at) = g.boss_known(team);
        d.set("boss_up", up);
        d.set("boss_seen", at);
        d.set("boss_visible", g.sees(team, sim::BOSS_PIT));
        let boss = g.boss_unit().filter(|&b| !g.hidden(b, team));
        d.set("boss", boss.map_or(-1, |b| b as i64));
        let mut drops = vec![];
        for x in &g.inner.drops {
            if g.sees(team, x.pos) {
                drops.extend_from_slice(&[
                    x.id as f32,
                    x.item as f32,
                    x.pos.x,
                    x.pos.y,
                    (x.fade - g.time).max(0.),
                ]);
            }
        }
        d.set("drops", &PackedFloat32Array::from(drops));
        let embers: Vec<f32> = (0..10)
            .map(|j| (g.inner.ex[j].ember - g.time).max(0.))
            .collect();
        d.set("embers", &PackedFloat32Array::from(embers));
        let slain: Vec<f32> = g
            .inner
            .boss
            .slain
            .iter()
            .flat_map(|&(t, team)| [t, team as f32])
            .collect();
        d.set("slain", &PackedFloat32Array::from(slain));
        d
    }
    /// Names of the jungle creatures (`units()` kind 5 carries the index in its hero slot),
    /// then the camp kinds, the boss and the ground items.
    #[func]
    fn neutral_names() -> PackedStringArray {
        sim::NEUTRALS
            .iter()
            .map(|n| GString::from(n.name))
            .collect()
    }
    #[func]
    fn neutral_models() -> PackedStringArray {
        sim::NEUTRALS
            .iter()
            .map(|n| GString::from(n.model))
            .collect()
    }
    #[func]
    fn camp_names() -> PackedStringArray {
        sim::CAMP_NAMES.iter().map(|n| GString::from(*n)).collect()
    }
    #[func]
    fn boss_name() -> GString {
        GString::from(sim::BOSS_NAME)
    }
    #[func]
    fn drop_names() -> PackedStringArray {
        sim::DROP_NAMES.iter().map(|n| GString::from(*n)).collect()
    }
    /// Tharvok's relics in seconds: how long the Tide Ember lasts after his fall, how soon
    /// its holder rises after dying, how long a Deep Pearl heals.
    #[func]
    fn relic_times() -> PackedFloat32Array {
        PackedFloat32Array::from(vec![sim::EMBER_LIFE, sim::EMBER_REVIVE, sim::PEARL_TIME])
    }
    /// Half the side of a camp's spawn box, and Tharvok's leash round his pit.
    #[func]
    fn camp_box() -> f32 {
        sim::CAMP_BOX
    }
    #[func]
    fn boss_leash() -> f32 {
        sim::BOSS_LEASH
    }
    /// V: drink a Deep Pearl (heals to full over five seconds; a blow breaks it).
    #[func]
    fn use_pearl(&mut self) -> bool {
        self.use_pearl_for(self.view as i64)
    }
    #[func]
    fn use_pearl_for(&mut self, slot: i64) -> bool {
        Self::flag(self.run(Self::seat(slot), Command::Pearl))
    }
    /// Walk to ground item `id` (from `jungle()["drops"]`) and pick it up.
    #[func]
    fn pick_up(&mut self, id: i64) -> bool {
        self.pick_up_for(self.view as i64, id)
    }
    #[func]
    fn pick_up_for(&mut self, slot: i64, id: i64) -> bool {
        let id = Self::arg(id);
        Self::flag(self.run(Self::seat(slot), Command::PickUp { id }))
    }
    #[func]
    fn learn(&mut self, slot: i64) -> bool {
        self.learn_for(self.view as i64, slot)
    }
    /// `learn` for hero slot `seat`.
    #[func]
    fn learn_for(&mut self, seat: i64, slot: i64) -> bool {
        let slot = Self::arg(slot);
        Self::flag(self.run(Self::seat(seat), Command::Learn { slot }))
    }
    /// Buy `shop()[slot]`. A completed item buys whatever parts and recipes are
    /// missing (owned parts count) and forms at once where its parts meet. At a
    /// shop selling it, it lands in the inventory; away from one, base-shop items
    /// go to the stash for the courier. The Watchlight (`ward_item()`) comes from
    /// the team's stock, two at most.
    #[func]
    fn buy(&mut self, slot: i64) -> bool {
        self.buy_for(self.view as i64, slot)
    }
    #[func]
    fn buy_for(&mut self, seat: i64, slot: i64) -> bool {
        let item = Self::arg(slot);
        Self::flag(self.run(Self::seat(seat), Command::Buy { item }))
    }
    /// Whether `shop()[slot]` can be sold at all (the Lodestar Scroll can't).
    #[func]
    fn sellable(slot: i64) -> bool {
        Game::sellable(slot.clamp(0, SHOP.len() as i64 - 1) as usize)
    }
    /// Sell one `shop()[slot]` from the inventory for half its price (at any shop).
    #[func]
    fn sell(&mut self, slot: i64) -> bool {
        self.sell_for(self.view as i64, slot)
    }
    #[func]
    fn sell_for(&mut self, seat: i64, slot: i64) -> bool {
        let item = Self::arg(slot);
        Self::flag(self.run(Self::seat(seat), Command::Sell { item }))
    }
    /// Sell one `shop()[slot]` waiting in the stash (at the base shop).
    #[func]
    fn sell_stash(&mut self, slot: i64) -> bool {
        self.sell_stash_for(self.view as i64, slot)
    }
    #[func]
    fn sell_stash_for(&mut self, seat: i64, slot: i64) -> bool {
        let item = Self::arg(slot);
        Self::flag(self.run(Self::seat(seat), Command::SellStash { item }))
    }
    /// Sell one `shop()[slot]` from the backpack at any shop in reach.
    #[func]
    fn sell_backpack(&mut self, kind_or_slot: i64) -> bool {
        self.sell_backpack_for(self.view as i64, kind_or_slot)
    }
    #[func]
    fn sell_backpack_for(&mut self, seat: i64, kind_or_slot: i64) -> bool {
        let item = Self::arg(kind_or_slot);
        Self::flag(self.run(Self::seat(seat), Command::SellBackpack { item }))
    }
    /// Move or swap active inventory, backpack and ordered stash slots.
    #[func]
    fn move_item_slot(&mut self, from_zone: i64, from_idx: i64, to_zone: i64, to_idx: i64) -> bool {
        self.move_item_slot_for(self.view as i64, from_zone, from_idx, to_zone, to_idx)
    }
    #[func]
    fn move_item_slot_for(
        &mut self,
        seat: i64,
        from_zone: i64,
        from_idx: i64,
        to_zone: i64,
        to_idx: i64,
    ) -> bool {
        let c = Command::MoveItem {
            from_zone: Self::arg(from_zone),
            from_idx: Self::arg(from_idx),
            to_zone: Self::arg(to_zone),
            to_idx: Self::arg(to_idx),
        };
        Self::flag(self.run(Self::seat(seat), c))
    }
    /// Why an active item cannot be used, or an empty string when it is ready.
    #[func]
    fn item_refusal(&self, slot: i64) -> GString {
        let g = self.game();
        let me = self.view;
        let Some(&k) = sim::ACTIVE_ITEMS.get(slot.max(0) as usize) else {
            return GString::from("unavailable");
        };
        let reason = if k == sim::BLINK_DAGGER && g.inner.ex[me].blink_lock > 0. {
            "blink_locked"
        } else if g.item_cooldown(me, slot as usize) > 0. {
            "cooldown"
        } else if g.units[me].mana < sim::item_mana(k) {
            "no_mana"
        } else if k != sim::LODESTAR && g.effective_items(me)[k] == 0 {
            "inactive"
        } else if !g.item_ready(me, slot as usize) {
            "disabled"
        } else {
            ""
        };
        GString::from(reason)
    }
    /// Pay the recipe of completed item `shop()[slot]` (from anywhere).
    #[func]
    fn buy_recipe(&mut self, slot: i64) -> bool {
        self.buy_recipe_for(self.view as i64, slot)
    }
    #[func]
    fn buy_recipe_for(&mut self, seat: i64, slot: i64) -> bool {
        self.game_mut().buy_recipe_by(
            Self::seat(seat),
            slot.clamp(0, SHOP.len() as i64 - 1) as usize,
        )
    }
    /// Set the quick-buy goal to completed item `shop()[slot]` (-1 clears it).
    #[func]
    fn set_goal(&mut self, slot: i64) -> bool {
        self.set_goal_for(self.view as i64, slot)
    }
    #[func]
    fn set_goal_for(&mut self, seat: i64, slot: i64) -> bool {
        let item = Self::arg(slot);
        Self::flag(self.run(Self::seat(seat), Command::Goal { item }))
    }
    /// N: buy the quick-buy goal's next missing part (the goal itself once only
    /// its recipe is missing).
    #[func]
    fn quick_buy(&mut self) -> bool {
        self.quick_buy_for(self.view as i64)
    }
    #[func]
    fn quick_buy_for(&mut self, seat: i64) -> bool {
        self.game_mut().quick_buy_by(Self::seat(seat))
    }
    /// Toggle automatic purchases of the player's quick-buy goal (default on).
    #[func]
    fn set_auto_buy(&mut self, enabled: bool) {
        self.set_auto_buy_for(self.view as i64, enabled);
    }
    #[func]
    fn set_auto_buy_for(&mut self, seat: i64, enabled: bool) {
        self.run(Self::seat(seat), Command::AutoBuy { on: enabled });
    }
    /// The viewing seat's auto-purchased shop indices since the previous read, for HUD
    /// toasts.
    #[func]
    fn take_auto_purchases(&mut self) -> PackedInt32Array {
        let me = self.view;
        PackedInt32Array::from(
            self.game_mut()
                .take_auto_purchases_for(me)
                .into_iter()
                .map(|k| k as i32)
                .collect::<Vec<_>>(),
        )
    }
    /// C: send the player's own courier out with the stash.
    #[func]
    fn courier_deliver(&mut self) -> bool {
        self.courier_deliver_for(self.view as i64)
    }
    #[func]
    fn courier_deliver_for(&mut self, seat: i64) -> bool {
        self.game_mut().courier_deliver_by(Self::seat(seat))
    }
    /// The courier call's explicit outcome: queued, already_queued, empty,
    /// no_space, or unavailable.
    #[func]
    fn courier_deliver_result(&mut self) -> String {
        match self.run(self.view, Command::Deliver) {
            Outcome::Delivery(d) => Self::delivery_name(d),
            _ => "unavailable",
        }
        .to_string()
    }
    /// Shift + C: call the player's courier home.
    #[func]
    fn courier_return(&mut self) -> bool {
        self.courier_return_for(self.view as i64)
    }
    #[func]
    fn courier_return_for(&mut self, seat: i64) -> bool {
        Self::flag(self.run(Self::seat(seat), Command::Recall))
    }
    /// Hero `hero`'s own courier (every hero has one; 0 is the player's): its
    /// unit index, the hero it serves, errand ("idle", "deliver", "return",
    /// "dead"), whether it was called and is on its way to fetch the stash,
    /// seconds until it is back after dying, deliveries made and times killed.
    #[func]
    fn courier(&self, hero: i64) -> VarDictionary {
        let g = self.game();
        let c = g.courier(hero.clamp(0, 9) as usize);
        let mut d = VarDictionary::new();
        let dead = !g.alive(c.unit);
        d.set("unit", c.unit as i64);
        d.set("hero", c.hero as i64);
        let errand = match c.errand {
            _ if dead => "dead",
            Errand::Idle if c.called => "fetch",
            Errand::Idle => "idle",
            Errand::Deliver(_) => "deliver",
            Errand::Return => "return",
        };
        d.set("errand", errand);
        d.set("called", c.called);
        d.set("refetch", c.refetch);
        d.set(
            "cargo",
            &PackedInt32Array::from(c.carry.iter().map(|&n| n as i32).collect::<Vec<_>>()),
        );
        d.set(
            "back_in",
            if dead {
                (c.back_at - g.time).max(0.)
            } else {
                0.
            },
        );
        d.set("deliveries", c.deliveries as i64);
        d.set("deaths", c.deaths as i64);
        d
    }
    /// Dead: pay `hero_state(0)["buyback_cost"]` to come back at the fountain now.
    #[func]
    fn buyback(&mut self) -> bool {
        self.buyback_for(self.view as i64)
    }
    #[func]
    fn buyback_for(&mut self, seat: i64) -> bool {
        Self::flag(self.run(Self::seat(seat), Command::Buyback))
    }
    /// Gold back for selling one `shop()[slot]`.
    #[func]
    fn sell_value(slot: i64) -> i64 {
        Game::sell_value(slot.clamp(0, SHOP.len() as i64 - 1) as usize) as i64
    }
    /// What `shop()[slot]` costs the player now (owned parts and paid recipes
    /// count); its full price when it can't be bought here and now.
    #[func]
    fn price(&self, slot: i64) -> i64 {
        self.game()
            .price(self.view, slot.clamp(0, SHOP.len() as i64 - 1) as usize) as i64
    }
    /// What `shop()[slot]` costs the player now, or -1 when it can't be bought
    /// here and now (sold only elsewhere, no room, one already).
    #[func]
    fn price_now(&self, slot: i64) -> i64 {
        self.game()
            .price_now(self.view, slot.clamp(0, SHOP.len() as i64 - 1) as usize)
            .map_or(-1, |c| c as i64)
    }
    /// The simulated transaction for `shop()[slot]`: price, bag/stash/mixed
    /// destination, completed items formed, pending combination, and refusal.
    #[func]
    fn purchase_plan(&self, slot: i64) -> VarDictionary {
        let k = slot.clamp(0, SHOP.len() as i64 - 1) as usize;
        let mut d = VarDictionary::new();
        match self.game().purchase_plan(self.view, k) {
            Ok(plan) => {
                d.set("ok", true);
                d.set("price", plan.gold as i64);
                d.set(
                    "destination",
                    match plan.destination {
                        sim::Destination::Bag => "bag",
                        sim::Destination::Backpack => "backpack",
                        sim::Destination::Stash => "stash",
                        sim::Destination::Mixed => "mixed",
                    },
                );
                d.set(
                    "formed",
                    &PackedInt32Array::from(
                        plan.formed
                            .into_iter()
                            .map(|k| k as i32)
                            .collect::<Vec<_>>(),
                    ),
                );
                d.set("pending", plan.pending);
                d.set("reason", "");
            }
            Err(reason) => {
                d.set("ok", false);
                d.set("price", -1i64);
                d.set("destination", "");
                d.set("formed", &PackedInt32Array::new());
                d.set("pending", false);
                d.set(
                    "reason",
                    match reason {
                        sim::PurchaseRefusal::Waiting => "waiting",
                        sim::PurchaseRefusal::NoSpace => "no_space",
                        sim::PurchaseRefusal::Unavailable => "unavailable",
                        sim::PurchaseRefusal::Owned => "owned",
                        sim::PurchaseRefusal::Stock => "stock",
                    },
                );
            }
        }
        d
    }
    /// H: walk back to the fountain.
    #[func]
    fn walk_home(&mut self) {
        self.walk_home_for(self.view as i64);
    }
    #[func]
    fn walk_home_for(&mut self, seat: i64) {
        self.run(Self::seat(seat), Command::Home);
    }
    #[func]
    fn can_shop(&self) -> bool {
        self.game().can_shop(self.view)
    }
    #[func]
    fn can_learn(&self, slot: i64) -> bool {
        self.game().can_learn(self.view, slot.clamp(0, 3) as usize)
    }
    #[func]
    fn rank(&self, unit: i64, slot: i64) -> i64 {
        self.game()
            .rank(unit.max(0) as usize, slot.clamp(0, 3) as usize) as i64
    }
    #[func]
    fn skill_points(&self, unit: i64) -> i64 {
        self.game().skill_points(unit.max(0) as usize) as i64
    }
    /// Hero level needed to take `slot` from `rank` to `rank + 1`.
    #[func]
    fn rank_level(slot: i64, rank: i64) -> i64 {
        Game::rank_level(slot.clamp(0, 3) as usize, rank.max(0) as usize) as i64
    }
    #[func]
    fn max_rank(slot: i64) -> i64 {
        sim::MAX_RANK[slot.clamp(0, 3) as usize] as i64
    }
    /// Enemy structure index locked onto the player, else -1.
    #[func]
    fn structure_lock(&self) -> i64 {
        self.game()
            .structure_lock_on(self.view)
            .map_or(-1, |i| i as i64)
    }
    /// Seconds until structure `i` may fire again (drives the lock telegraph).
    #[func]
    fn attack_cooldown(&self, i: i64) -> f32 {
        self.game().inner.ex[i.max(0) as usize].atk_cd
    }

    /// Tab and results share this view. Enemy gold and damage stay private until victory.
    #[func]
    fn score_row(&self, i: i64) -> VarDictionary {
        let g = self.game();
        let i = i.clamp(0, 9) as usize;
        let u = &g.units[i];
        let intel = g.score_intel(i, self.vt());
        let mut d = VarDictionary::new();
        d.set("hero", g.hero_of(i).unwrap_or(0) as i64);
        d.set("team", u.team as i64);
        d.set("level", u.level as i64);
        d.set("kills", u.kills as i64);
        d.set("deaths", u.deaths as i64);
        d.set("assists", g.inner.ex[i].assists as i64);
        d.set("cs", u.cs as i64);
        d.set("denies", g.inner.ex[i].denies as i64);
        d.set("respawn", u.respawn);
        if let (Some(gold), Some(dealt)) = (intel.gold, intel.dealt) {
            d.set("gold", gold as i64);
            d.set("dealt", dealt as i64);
        }
        // item slots 1-6 as last seen (shop index, -1 empty)
        let slots: Vec<i32> = intel
            .slots
            .iter()
            .map(|s| s.map_or(-1, |k| k as i32))
            .collect();
        d.set("slots", &PackedInt32Array::from(slots));
        d
    }

    /// Everything the HUD shows about hero `i` (the player is 0).
    #[func]
    fn hero_state(&self, i: i64) -> VarDictionary {
        let g = self.game();
        let i = (i.max(0) as usize).min(9);
        let u = &g.units[i];
        let e = &g.inner.ex[i];
        let mut d = VarDictionary::new();
        d.set("level", u.level as i64);
        d.set("hp", u.hp);
        d.set("max_hp", u.max_hp);
        d.set("mana", u.mana);
        d.set("max_mana", u.max_mana);
        d.set("gold", u.gold as i64);
        d.set("kills", u.kills as i64);
        d.set("deaths", u.deaths as i64);
        d.set("cs", u.cs as i64);
        d.set("denies", e.denies as i64);
        d.set("assists", e.assists as i64);
        d.set("respawn", u.respawn);
        // what a basic attack deals now (God's Strength included); "damage_base" without
        // temporary bonuses, "ambush" the next hit's bonus while invisible
        d.set("damage", g.attack_damage(i));
        d.set("damage_base", u.damage);
        d.set("ambush", if e.invis > 0. { e.ambush } else { 0. });
        d.set("range", u.range);
        d.set("speed", g.speed(i));
        d.set("xp", g.xp(i));
        d.set("xp_needed", Game::xp_needed(u.level));
        d.set("points", e.points as i64);
        // talents: per tier 0 none, 1 left, 2 right, 3 both (levels 27-30 open the
        // other side); picks waiting; +attribute levels past 16; the micro heroes
        let talents: Vec<i32> = e.talents.iter().map(|&t| t as i32).collect();
        d.set("talents", &PackedInt32Array::from(talents));
        d.set("talent_points", e.talent_points as i64);
        d.set("bonus_attrs", e.bonus_attrs as i64);
        d.set("bear_form", e.bear_form);
        d.set("soul_charges", e.soul_charges as i64);
        d.set("soul_cap", g.soul_cap(i) as i64);
        d.set("cloak_layers", e.cloak_layers as i64);
        d.set(
            "controllables",
            &PackedInt32Array::from(
                g.owned_controllables(i)
                    .into_iter()
                    .map(|j| j as i32)
                    .collect::<Vec<_>>(),
            ),
        );
        d.set(
            "cd",
            &PackedFloat32Array::from(&[u.cd[0], u.cd[1], u.cd[2], u.cd[3]]),
        );
        d.set(
            "ranks",
            &PackedInt32Array::from(&[
                e.ranks[0] as i32,
                e.ranks[1] as i32,
                e.ranks[2] as i32,
                e.ranks[3] as i32,
            ]),
        );
        let learn: Vec<i32> = (0..4).map(|s| g.can_learn(i, s) as i32).collect();
        d.set("can_learn", &PackedInt32Array::from(learn));
        let items: Vec<i32> = u.items.iter().map(|&n| n as i32).collect();
        d.set("items", &PackedInt32Array::from(items));
        // inventory slots 1-6 (shop index, -1 empty), the stash, paid recipes
        let slots: Vec<i32> = g
            .item_slots(i)
            .iter()
            .map(|s| s.map_or(-1, |k| k as i32))
            .collect();
        d.set("slots", &PackedInt32Array::from(slots));
        let p = g.purse(i);
        d.set("tp_scrolls", p.tp_scrolls as i64);
        d.set("blink_lock", e.blink_lock);
        d.set(
            "backpack",
            &PackedInt32Array::from(
                g.backpack_slots(i)
                    .iter()
                    .map(|s| s.map_or(-1, |k| k as i32))
                    .collect::<Vec<_>>(),
            ),
        );
        d.set("backpack_cd", &PackedFloat32Array::from(&p.backpack_cd));
        d.set(
            "stash_slots",
            &PackedInt32Array::from(
                g.ordered_stash_slots(i)
                    .iter()
                    .map(|s| s.map_or(-1, |k| k as i32))
                    .collect::<Vec<_>>(),
            ),
        );
        d.set(
            "stash",
            &PackedInt32Array::from(p.stash.iter().map(|&n| n as i32).collect::<Vec<_>>()),
        );
        d.set(
            "recipes",
            &PackedInt32Array::from(p.recipes.iter().map(|&n| n as i32).collect::<Vec<_>>()),
        );
        d.set(
            "owned",
            &PackedInt32Array::from(
                (0..SHOP.len())
                    .map(|k| g.owned(i, k) as i32)
                    .collect::<Vec<_>>(),
            ),
        );
        // quick-buy: the goal, its next part and that part's price now (-1 none)
        d.set("goal", p.goal.map_or(-1, |k| k as i64));
        d.set("auto_buy", p.auto_buy);
        d.set("pit_blocked", g.inner.pit_blocked[i]);
        let next = g.quick_buy_next(i);
        d.set("quick_next", next.map_or(-1, |k| k as i64));
        d.set("quick_price", g.quick_buy_price(i).map_or(-1, |c| c as i64));
        d.set(
            "quick_forms",
            g.quick_buy_completion(i)
                .and(p.goal)
                .map_or(-1, |k| k as i64),
        );
        d.set(
            "quick_waiting",
            match g.quick_buy_state(i) {
                sim::QuickBuy::Waiting(k) => k as i64,
                _ => -1,
            },
        );
        // shops in reach (1 base, 2 side, 4 hidden) and net worth
        d.set("reach", g.shops_in_reach(i) as i64);
        d.set("worth", (g.worth(i) + u.gold) as i64);
        // items with a use (`active_items()` order): seconds of cooldown left, full
        // cooldown, usable now
        let icd: Vec<f32> = (0..sim::ACTIVES).map(|s| g.item_cooldown(i, s)).collect();
        d.set("item_cd", &PackedFloat32Array::from(icd));
        let icd_total = PackedFloat32Array::from(&sim::ITEM_COOLDOWN);
        d.set("item_cd_total", &icd_total);
        let ready: Vec<i32> = (0..sim::ACTIVES)
            .map(|s| g.item_ready(i, s) as i32)
            .collect();
        d.set("item_ready", &PackedInt32Array::from(ready));
        d.set("favor", g.inner.shrine.favor[u.team]);
        // the Tide Ember (seconds before it fades, 0 when not held) and Deep Pearls
        d.set(
            "ember",
            if e.ember > g.time {
                e.ember - g.time
            } else {
                0.
            },
        );
        d.set("pearls", e.pearls as i64);
        d.set("pearl_heal", e.pearl_t.max(0.));
        d.set("pearl_ready", g.pearl_ready(i));
        d.set("buyback_cost", g.buyback_cost(i) as i64);
        d.set("buyback_cd", g.buyback_cooldown(i));
        d.set("can_buyback", g.can_buyback(i));
        d.set("ember_reviving", g.ember_reviving(i));
        d.set("team", u.team as i64);
        if let Kind::Hero(h) = u.kind {
            d.set("hero", h as i64);
            d.set("name", HEROES[h]);
        }
        d.set("can_shop", g.can_shop(i));
        d.set("dealt", g.inner.dealt[i]);
        // item and buff stats for the console
        let it = g.hero_stats(i);
        let cdr = it.cooldown.min(0.4);
        d.set("ap", it.power);
        d.set("cdr", cdr);
        d.set(
            "lifesteal",
            it.lifesteal
                + e.aura.ally_lifesteal
                + if e.frenzy > 0. { e.lifesteal } else { 0. }
                + if e.blood { sim::BLOOD_MOON.1 } else { 0. },
        );
        d.set("attack_speed", Self::attack_speed(g, i));
        d.set("armor", g.armor(i));
        d.set("evasion", it.evasion);
        d.set("bloodmoon", e.blood);
        // cooldown totals as the sim set them (cooldown x (1 - CDR)), for the sweeps
        let h = g.hero_of(i).unwrap_or(0).min(SPELLS.len() - 1);
        let totals: Vec<f32> = (0..4).map(|s| SPELLS[h][s].3 * (1. - cdr)).collect();
        d.set("cd_total", &PackedFloat32Array::from(totals));
        // status timers (seconds left) for the console chips and the channel bar
        let mut st = VarDictionary::new();
        st.set("stun", e.stun.max(e.knock_t));
        st.set("silence", e.silence);
        st.set("root", if e.rage > 0. { 0. } else { e.root });
        st.set("slow", if e.rage > 0. { 0. } else { e.slow });
        st.set("slow_pct", e.slow_pct);
        st.set("dot", e.dot);
        st.set("mark", e.mark);
        st.set("shield", if e.shield_t > 0. { e.shield } else { 0. });
        st.set("haste", e.haste);
        st.set("armor_t", e.armor_t);
        st.set("armor", e.armor);
        st.set("invis", e.invis);
        st.set("venom", e.venom);
        st.set("frenzy", e.frenzy);
        st.set("rage", e.rage);
        st.set("spin", e.spin);
        st.set("frail", e.frail);
        st.set("cleave", e.cleave);
        st.set("hex", e.hex);
        st.set("taunt", e.taunt_sec);
        st.set("grave", e.grave);
        st.set("ravage", e.ravage);
        st.set("briar", e.briar);
        st.set("banner", if e.banner { 1. } else { 0. });
        st.set("bloodmoon", if e.blood { 1. } else { 0. });
        st.set("block_t", e.block_t);
        st.set("mirror", e.mirror);
        st.set(
            "aura_vlad",
            if e.aura.ally_damage_pct > 0. { 1. } else { 0. },
        );
        st.set(
            "aura_cuirass",
            if e.aura.ally_attack_speed > 0. {
                1.
            } else {
                0.
            },
        );
        st.set(
            "aura_cuirass_debuff",
            if e.aura.enemy_armor > 0. { 1. } else { 0. },
        );
        st.set(
            "aura_cloak",
            if e.aura.ally_spell_resist > 0. {
                1.
            } else {
                0.
            },
        );
        // Whetted Edge: notches on the glaive and the attack damage they add
        st.set("edge", if g.edge_damage(i) > 0. { e.edge } else { 0. });
        st.set("edge_dmg", g.edge_damage(i));
        st.set("channel", e.channel);
        st.set("channel_slot", e.channel_slot as i64);
        // cast point in progress: seconds left and slot (-1 when not casting)
        let (cast_slot, cast_left) = g
            .cast_phase(i)
            .map_or((-1, 0.), |(s, t, p)| (s as i64, (p - t).max(0.)));
        st.set("cast", cast_left);
        st.set("cast_slot", cast_slot);
        d.set("status", &st);
        d
    }

    /// What the inspect panel shows about any unit `i` (hero, creep, summon or
    /// structure): kind and hero codes as in `units()`, team, level, health, mana,
    /// attack damage, range, move speed, attack speed, armour, respawn, tower tier, the
    /// owner of a summon, and the same status timers as `hero_state()["status"]`.
    #[func]
    fn unit_info(&self, i: i64) -> VarDictionary {
        let g = self.game();
        let mut d = VarDictionary::new();
        let Some(u) = g.units.get(i.max(0) as usize) else {
            return d;
        };
        let i = i.max(0) as usize;
        let e = &g.inner.ex[i];
        let (k, h) = kind_code(u.kind);
        d.set("id", u.id as i64);
        d.set("kind", k as i64);
        d.set("hero", h as i64);
        d.set("team", u.team as i64);
        d.set("level", u.level as i64);
        d.set("hp", u.hp);
        d.set("max_hp", u.max_hp);
        d.set("mana", u.mana);
        d.set("max_mana", u.max_mana);
        d.set("damage", g.attack_damage(i));
        d.set("range", u.range);
        d.set("speed", g.speed(i));
        d.set("attack_speed", Self::attack_speed(g, i));
        d.set("armor", g.armor(i));
        d.set("respawn", u.respawn);
        d.set("tier", e.wp as i64);
        d.set("lane", e.lane as i64);
        if i < 10 {
            // lane role: carry, mid, offlane, roamer or support
            d.set("role", ROLE_NAMES[e.role as usize]);
        }
        d.set("owner", e.owner.map_or(-1, |o| o as i64));
        // a summon: its kind ("bear", "familiar", "treant"), whether its owner's
        // player commands it, and a Familiar's Stone Form
        d.set("summon_kind", Self::summon_name(e.summon_kind));
        d.set("controllable", e.controllable && e.owner.is_some());
        d.set("manual", e.manual);
        d.set("stone_cd", e.stone_cd);
        d.set("stone_form", e.stone_form.max(e.stone_drop));
        // a courier: the hero it serves
        d.set(
            "courier_of",
            if u.kind == Kind::Courier {
                g.inner
                    .couriers
                    .iter()
                    .find(|c| c.unit == i)
                    .map_or(-1, |c| c.hero as i64)
            } else {
                -1
            },
        );
        d.set("invulnerable", u.hp > 0. && g.invulnerable(i));
        d.set("ward_life", g.ward_life(i));
        match u.kind {
            Kind::Neutral(n) => {
                let st = &sim::NEUTRALS[n.min(sim::NEUTRALS.len() - 1)];
                d.set("name", st.name);
                d.set("bounty", st.gold as i64);
                d.set(
                    "camp",
                    e.camp
                        .map_or("", |c| sim::CAMP_NAMES[g.inner.camps[c].kind]),
                );
                d.set(
                    "skill",
                    match n {
                        sim::SHAMAN => "Mends a hurt camp-mate",
                        sim::WARDEN => "Slams the ground, stunning those near",
                        sim::DRAKE => "Fire splashes and slows",
                        _ => "",
                    },
                );
            }
            Kind::Boss => {
                d.set("name", sim::BOSS_NAME);
                d.set("armor", g.boss_armor());
                // gold to every hero of the killing team; the last hit earns `bounty_last` more
                d.set("bounty", sim::BOSS_BOUNTY.0 as i64);
                d.set("bounty_last", sim::BOSS_BOUNTY.1 as i64);
                d.set("skill", "Bashes, sends shockwaves; drops the Tide Ember");
            }
            _ => {}
        }
        let mut st = VarDictionary::new();
        st.set("stun", e.stun.max(e.knock_t));
        st.set("silence", e.silence);
        st.set("root", if e.rage > 0. { 0. } else { e.root });
        st.set("slow", if e.rage > 0. { 0. } else { e.slow });
        st.set("slow_pct", e.slow_pct);
        st.set("dot", e.dot);
        st.set("mark", e.mark);
        st.set("shield", if e.shield_t > 0. { e.shield } else { 0. });
        st.set("haste", e.haste);
        st.set("invis", e.invis);
        st.set("rage", e.rage);
        st.set("hex", e.hex);
        st.set("taunt", e.taunt_sec);
        st.set("grave", e.grave);
        st.set(
            "aura_vlad",
            if e.aura.ally_damage_pct > 0. { 1. } else { 0. },
        );
        st.set(
            "aura_cuirass",
            if e.aura.ally_attack_speed > 0. {
                1.
            } else {
                0.
            },
        );
        st.set(
            "aura_cuirass_debuff",
            if e.aura.enemy_armor > 0. { 1. } else { 0. },
        );
        st.set(
            "aura_cloak",
            if e.aura.ally_spell_resist > 0. {
                1.
            } else {
                0.
            },
        );
        st.set("channel", e.channel);
        d.set("status", &st);
        d
    }

    /// Spell wind-ups of the ten heroes, 3 floats each: slot (-1 when not casting),
    /// seconds into the cast point, and the cast point's length. Read once a frame to
    /// sync cast animations (cue 17 marks a wind-up starting, cue 3 the spell going off).
    #[func]
    fn cast_phases(&self) -> PackedFloat32Array {
        let g = self.game();
        let mut out = Vec::with_capacity(30);
        for i in 0..10 {
            match g.cast_phase(i) {
                Some((s, t, p)) => out.extend_from_slice(&[s as f32, t, p]),
                None => out.extend_from_slice(&[-1., 0., 0.]),
            }
        }
        PackedFloat32Array::from(out)
    }

    /// Kill feed: [[time, text], ...] oldest first.
    #[func]
    fn events(&self) -> VarArray {
        let mut a = VarArray::new();
        for (t, s) in &self.game().inner.events {
            a.push(&varray![*t, s.as_str()].to_variant());
        }
        a
    }

    /// Changes whenever the kill feed does, so the HUD rebuilds `events()` only then.
    #[func]
    fn event_stamp(&self) -> i64 {
        use std::hash::{Hash, Hasher};
        let ev = &self.game().inner.events;
        let mut h = std::collections::hash_map::DefaultHasher::new();
        ev.len().hash(&mut h);
        if let Some((t, s)) = ev.last() {
            t.to_bits().hash(&mut h);
            s.hash(&mut h);
        }
        h.finish() as i64
    }

    /// Damage the player took in the last 8 seconds: [[time, source, amount], ...].
    #[func]
    fn recent_hits(&self) -> VarArray {
        let mut a = VarArray::new();
        let g = self.game();
        let hits = if self.view == 0 {
            &g.inner.hits
        } else {
            &g.inner.seat_hits[self.view]
        };
        for h in hits {
            a.push(&varray![h.time, h.source, h.amount].to_variant());
        }
        a
    }

    // ------------------------------------------------------------ static game data

    #[func]
    fn map_size() -> f32 {
        SIZE
    }
    #[func]
    fn hero_names() -> PackedStringArray {
        HEROES.iter().map(|s| GString::from(*s)).collect()
    }
    /// Stable asset keys per hero (`contract::HERO_SLUGS`): file names, never shown.
    #[func]
    fn hero_slugs() -> PackedStringArray {
        HERO_SLUGS.iter().map(|s| GString::from(*s)).collect()
    }
    /// Hero titles ("the Gale Ranger"), in `HEROES` order.
    #[func]
    fn hero_titles() -> PackedStringArray {
        TITLES.iter().map(|s| GString::from(*s)).collect()
    }
    /// Heroes whose kits exist in the sim (playable now).
    #[func]
    fn playable_heroes() -> i64 {
        SPELLS.len() as i64
    }
    /// [[name, description, mana, cooldown] x4] for hero `h`.
    #[func]
    fn spells(h: i64) -> VarArray {
        let mut a = VarArray::new();
        let h = h.clamp(0, SPELLS.len() as i64 - 1) as usize;
        for (n, d, m, c) in SPELLS[h] {
            a.push(&varray![n, d, m, c].to_variant());
        }
        a
    }
    /// Every item (`items::ITEMS`): [name, description, full price, category
    /// (0 basic, 1 completed, 2 consumable), parts (shop indices), recipe gold
    /// (0 for a basic), where it is sold (1 base, 2 side shops, 4 hidden shops),
    /// index into `active_items()` (-1 none), boots, stacks].
    #[func]
    fn shop() -> VarArray {
        let mut a = VarArray::new();
        for (k, (n, d, c)) in SHOP.iter().enumerate() {
            let it = &ITEMS[k];
            let cat = match it.category {
                Category::Basic => 0,
                Category::Upgrade => 1,
                Category::Consumable => 2,
            };
            let parts =
                PackedInt32Array::from(it.parts.iter().map(|&p| p as i32).collect::<Vec<_>>());
            let recipe = if it.category == Category::Upgrade {
                it.cost as i64
            } else {
                0
            };
            let active = items::active_slot(k).map_or(-1, |s| s as i64);
            a.push(
                &varray![
                    *n,
                    *d,
                    *c as i64,
                    cat,
                    &parts.to_variant(),
                    recipe,
                    items::shop_stock(k) as i64,
                    active,
                    it.boots,
                    items::stacks(k)
                ]
                .to_variant(),
            );
        }
        a
    }
    /// The process's voluntary and involuntary context switches so far (getrusage), or
    /// [-1, -1] where unsupported. The hitch recorder logs their change over a slow frame:
    /// a hint at scheduling, never proof (they count every thread of the process).
    #[func]
    fn context_switches() -> PackedInt64Array {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            // struct rusage: two timevals, then 14 longs ending in nvcsw, nivcsw
            #[repr(C)]
            struct Rusage {
                times: [i64; 4],
                longs: [i64; 14],
            }
            extern "C" {
                fn getrusage(who: i32, usage: *mut Rusage) -> i32;
            }
            let mut r = Rusage {
                times: [0; 4],
                longs: [0; 14],
            };
            // SAFETY: getrusage(RUSAGE_SELF) only writes the struct we pass, whose layout
            // matches the 64-bit macOS and Linux struct rusage.
            if unsafe { getrusage(0, &mut r) } == 0 {
                return PackedInt64Array::from(&[r.longs[12], r.longs[13]]);
            }
        }
        PackedInt64Array::from(&[-1, -1])
    }

    /// The shop's shelves, in tab order (`items::SHELF_NAMES`).
    #[func]
    fn shelf_names() -> PackedStringArray {
        items::SHELF_NAMES
            .iter()
            .map(|s| GString::from(*s))
            .collect()
    }
    /// The items on shelf `s` (`items::SHELVES`): basics, then upgrades, then finals,
    /// each row ordered to sit under what it builds from.
    #[func]
    fn shelf_items(s: i64) -> PackedInt32Array {
        let shelf = items::SHELVES
            .get(s.max(0) as usize)
            .copied()
            .unwrap_or(&[]);
        PackedInt32Array::from(shelf.iter().map(|&k| k as i32).collect::<Vec<_>>())
    }
    /// The upgrade tree per item (`ITEMS` order): [shelf, tier (0 basic, 1 upgrade:
    /// builds into something, 2 final, 3 consumable), active name ("" for none),
    /// passive or aura name ("" for none), what it gives in one line].
    #[func]
    fn shop_tree() -> VarArray {
        let mut a = VarArray::new();
        for k in 0..ITEMS.len() {
            let tier = match items::tier(k) {
                items::Tier::Basic => 0,
                items::Tier::Upgrade => 1,
                items::Tier::Final => 2,
                items::Tier::Consumable => 3,
            };
            let active = ITEMS[k].active.map_or("", |u| u.name());
            let passive = items::passive_name(k).unwrap_or("");
            a.push(
                &varray![
                    items::shelf(k) as i64,
                    tier as i64,
                    active,
                    passive,
                    items::brief(k)
                ]
                .to_variant(),
            );
        }
        a
    }

    /// Hero `h`'s recommended items in buying order (`items::BUILDS`); the first
    /// `build_early()` are the starting consumable and early components.
    #[func]
    fn builds(h: i64) -> PackedInt32Array {
        let b = items::BUILDS[h.clamp(0, items::BUILDS.len() as i64 - 1) as usize];
        PackedInt32Array::from(b.iter().map(|&k| k as i32).collect::<Vec<_>>())
    }
    #[func]
    fn build_early() -> i64 {
        items::BUILD_EARLY as i64
    }
    /// The side and hidden shops: [site (1 side, 2 hidden), x, y] per shop.
    #[func]
    fn shop_sites() -> PackedFloat32Array {
        let mut out = Vec::new();
        for (site, at) in items::SHOP_SITES {
            out.extend_from_slice(&[items::site_bit(site) as f32 / 2., at.x, at.y]);
        }
        PackedFloat32Array::from(out)
    }
    /// How close a hero stands to a side or hidden shop to use it.
    #[func]
    fn site_radius() -> f32 {
        items::SITE_RADIUS
    }
    /// Stash slots per hero.
    #[func]
    fn stash_slots() -> i64 {
        items::STASH_SLOTS as i64
    }
    /// The clip item `k` plays when used.
    #[func]
    fn item_sound(k: i64) -> GString {
        GString::from(items::item_sound(k.clamp(0, SHOP.len() as i64 - 1) as usize))
    }
    /// CPU time the calling thread has used, in microseconds (-1 where unsupported). The
    /// hitch recorder compares it with wall time: a slow frame the main thread mostly
    /// spent off its CPU was waiting or descheduled (which, it can't tell).
    #[func]
    fn thread_cpu_usec() -> i64 {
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
                return t.sec * 1_000_000 + t.nsec / 1000;
            }
        }
        -1
    }

    #[func]
    fn fountain(team: i64) -> Vector2 {
        let p = sim::fountain(team.clamp(0, 1) as usize);
        Vector2::new(p.x, p.y)
    }
    #[func]
    fn fountain_radius() -> f32 {
        sim::FOUNTAIN_RADIUS
    }
    /// Enemy heroes inside this radius of a fountain burn.
    #[func]
    fn fountain_burn_radius() -> f32 {
        sim::FOUNTAIN_BURN_RADIUS
    }
    #[func]
    fn roles() -> PackedStringArray {
        ROLES.iter().map(|s| GString::from(*s)).collect()
    }
    /// Targeting flags of hero `h`'s ability `slot`: 1 = cast on an enemy unit (nearest the
    /// aim point), 2 = moves the caster (roots block it), 4 = cast on an allied hero, 8 = a
    /// passive (never cast).
    #[func]
    fn spell_flags(h: i64, slot: i64) -> i64 {
        let (h, s) = (
            h.clamp(0, HEROES.len() as i64 - 1) as usize,
            slot.clamp(0, 3) as usize,
        );
        sim::is_unit_target(h, s) as i64
            | (sim::is_mobility(h, s) as i64) << 1
            | (sim::is_ally_target(h, s) as i64) << 2
            | (sim::is_passive(h, s) as i64) << 3
    }
    /// The unit the player's unit-target ability `slot` would hit if cast at (x, y), else -1.
    #[func]
    fn preview_target(&self, slot: i64, x: f32, y: f32) -> i64 {
        self.game()
            .preview_target(self.view, slot.clamp(0, 3) as usize, vec2(x, y))
            .map_or(-1, |t| t as i64)
    }
    /// Hero `h`'s ability `slot` as data (`eclipse_lanes::kit`, checked against the sim by
    /// its tests): "aim" ("line", "cone", "point", "dash", "unit", "ally", "self" or
    /// "passive"), "range" (cast
    /// range, or a line's or cone's length), "reach" (dash distance per rank), "radius"
    /// (area where it lands, or round the caster; a line's half width), and "stats", one
    /// [label, measure, per-rank values, AP ratio, ATK ratio, favored] per tooltip line, measure
    /// "flat", "s", "%" or "dist".
    #[func]
    fn ability(h: i64, slot: i64) -> VarDictionary {
        let a = kit::ability(
            h.clamp(0, HEROES.len() as i64 - 1) as usize,
            slot.clamp(0, 3) as usize,
        );
        let mut d = VarDictionary::new();
        d.set("aim", Self::aim_name(a.aim));
        d.set("range", a.range);
        d.set("reach", &PackedFloat32Array::from(&a.reach));
        d.set("radius", a.radius);
        let mut stats = VarArray::new();
        for s in a.stats {
            let m = match s.measure {
                Measure::Flat => "flat",
                Measure::Seconds => "s",
                Measure::Percent => "%",
                Measure::Distance => "dist",
            };
            let mut row = VarArray::new();
            row.push(&s.label.to_variant());
            row.push(&m.to_variant());
            row.push(&PackedFloat32Array::from(&s.base).to_variant());
            row.push(&s.ap.to_variant());
            row.push(&s.atk.to_variant());
            row.push(&s.probe.favored().to_variant());
            stats.push(&row.to_variant());
        }
        d.set("stats", &stats);
        d
    }

    /// The player's ability `slot` as its tooltip shows it now, every number from the sim
    /// (`kit::ABILITIES`, checked against `Game::fire` by kit's tests): "name", "desc",
    /// "rank", "max_rank", "mana", "cooldown" (with cooldown reduction, what a cast now
    /// puts on the slot), "cooldown_base", "cdr", "ap", "atk" (attack damage now), "aim",
    /// "range" and "range_next" (cast range, a line's length, or a dash's reach at this
    /// rank and the next; -1 when there is no next rank), "radius", "favor" (seconds of
    /// the Gloamwell's Favor the player's team has left) and "favor_damage" (the share it
    /// adds), and "stats": one [label, measure, now, next, AP ratio, ATK ratio, favored]
    /// per line (favored: the Favor raises this damage), "now" at the learned
    /// rank (-1 before it is learned), "next" at the next rank (-1 at the top) with the
    /// hero's ability power and attack damage now.
    #[func]
    fn ability_numbers(&self, slot: i64) -> VarDictionary {
        let g = self.game();
        let slot = slot.clamp(0, 3) as usize;
        let me = self.view;
        let h = self.hero() as usize;
        let a = kit::ability(h, slot);
        let rank = g.inner.ex[me].ranks[slot];
        let top = sim::MAX_RANK[slot];
        let it = Game::item_stats(&g.units[me].items);
        let cdr = it.cooldown.min(0.4);
        let (ap, atk) = (it.power, g.attack_damage(me));
        let (name, desc, cost, cool) = SPELLS[h][slot];
        let mut d = VarDictionary::new();
        d.set("name", name);
        d.set("desc", desc);
        d.set("rank", rank as i64);
        d.set("max_rank", top as i64);
        d.set("mana", cost);
        d.set("cooldown", cool * (1. - cdr));
        d.set("cooldown_base", cool);
        d.set("cdr", cdr);
        d.set("ap", ap);
        d.set("atk", atk);
        d.set("aim", Self::aim_name(a.aim));
        let at = |r: usize| -> f32 {
            if r == 0 || r > top {
                -1.
            } else if a.aim == Aim::Dash {
                a.reach[r - 1]
            } else {
                a.range
            }
        };
        d.set("range", at(rank.max(1)));
        d.set("range_next", at(rank + 1));
        d.set("radius", a.radius);
        let mut stats = VarArray::new();
        for s in a.stats {
            let m = match s.measure {
                Measure::Flat => "flat",
                Measure::Seconds => "s",
                Measure::Percent => "%",
                Measure::Distance => "dist",
            };
            let now = if rank > 0 { s.at(rank, ap, atk) } else { -1. };
            let next = if rank < top {
                s.at(rank + 1, ap, atk)
            } else {
                -1.
            };
            let mut row = VarArray::new();
            row.push(&s.label.to_variant());
            row.push(&m.to_variant());
            row.push(&now.to_variant());
            row.push(&next.to_variant());
            row.push(&s.ap.to_variant());
            row.push(&s.atk.to_variant());
            row.push(&s.probe.favored().to_variant());
            stats.push(&row.to_variant());
        }
        d.set("stats", &stats);
        // the Gloamwell's Favor: seconds the player's team still holds it, and the share
        // it adds to the damage rows marked favored (row[6]); the rows themselves show
        // the base numbers
        d.set("favor", g.inner.shrine.favor[g.units[me].team]);
        d.set("favor_damage", sim::FAVOR_DAMAGE);
        d
    }

    /// The one targeting rule the aim preview and the cast share: what the player's
    /// ability `slot` does when cast at sim point (x, y) now, mirroring `Game::cast` and
    /// `Game::fire`. `cast(slot, x, y)` with the same point goes where this says.
    ///
    /// Keys: "aim" (as in `ability`), "at" (the point), "from" (the caster), "dest" (where
    /// it lands: a point spell's spot, a dash's end, a line's or cone's far end, the
    /// target unit's position, the caster for self casts), "range" (the ring to draw: cast
    /// range, dash reach, or length), "radius", "walk" (out of cast range: the hero walks
    /// first), "stand" (where that walk ends, roughly), "target" (the unit a unit-target
    /// spell takes, else -1) and "ready" (the cast would be accepted now).
    #[func]
    fn aim_plan(&self, slot: i64, x: f32, y: f32) -> VarDictionary {
        let g = self.game();
        let slot = slot.clamp(0, 3) as usize;
        let me = self.view;
        let h = g.hero_of(me).unwrap_or(0).min(HEROES.len() - 1);
        let a = kit::ability(h, slot);
        let (u, e) = (&g.units[me], &g.inner.ex[me]);
        let rank = e.ranks[slot].clamp(1, 4);
        let from = u.pos;
        // the same point `cast` passes on (not clamped: `Game::cast` tests it as given)
        let p = vec2(x, y);
        let dir = (p - from).try_normalize().unwrap_or(u.facing);
        let on_map = |q: Vec2| q.clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
        let (mut dest, mut ring, mut walk, mut stand, mut target) = (from, 0., false, from, -1i64);
        match a.aim {
            Aim::SelfCast | Aim::Passive => {}
            Aim::Line | Aim::Cone => {
                ring = a.range;
                dest = from + dir * a.range;
            }
            Aim::Dash => {
                // Game::fire: as far as the dash reaches toward the cursor, onto the
                // open ground nearest that within reach (the very function the cast uses)
                ring = a.reach[rank - 1];
                dest = sim::landing(from, p, ring);
            }
            Aim::Point => {
                // Game::in_cast_range: beyond range - 8 the hero walks, then casts at `p`
                let range = sim::cast_range(h, slot).unwrap_or(a.range);
                ring = range;
                dest = on_map(p);
                if from.distance(p) > range - 8. {
                    walk = true;
                    let ground = nav::grid().nearest_open(p);
                    if ground.distance(p) > range - 8. {
                        // deep in the trees: cast from the nearest ground, as far as it reaches
                        stand = ground;
                        dest = on_map(ground + (p - ground).clamp_length_max(range));
                    } else {
                        stand = p + (from - p).normalize_or_zero() * (range - 8.);
                    }
                }
                if sim::is_mobility(h, slot) {
                    // a ground blink (none today): the caster lands there, so on open ground (as Game::cast)
                    dest = nav::grid().nearest_open(dest);
                }
            }
            Aim::Unit | Aim::Ally => {
                let range = sim::cast_range(h, slot).unwrap_or(a.range);
                ring = range;
                dest = p;
                if let Some(t) = g.preview_target(me, slot, p) {
                    target = t as i64;
                    let tp = g.units[t].pos;
                    dest = tp;
                    let reach = range + sim::radius(g.units[t].kind) + 30.;
                    if from.distance(tp) > reach {
                        walk = true;
                        stand = tp + (from - tp).normalize_or_zero() * reach;
                    }
                }
            }
        }
        let mut first = stand;
        if walk {
            if let Some(route) = g.cast_walk(me, slot, p, (target >= 0).then_some(target as usize))
            {
                stand = route.stand;
                first = route.first;
            }
        }
        let blocked = e.stun > 0.
            || e.knock_t > 0.
            || e.silence > 0.
            || (e.root > 0. && e.rage <= 0. && sim::is_mobility(h, slot));
        let ready = u.hp > 0.
            && e.ranks[slot] > 0
            && u.cd[slot] <= 0.
            && u.mana >= SPELLS[h][slot].2
            && !blocked
            && e.aloft <= 0.
            && a.aim != Aim::Passive
            && (!matches!(a.aim, Aim::Unit | Aim::Ally) || target >= 0);
        let v = |q: Vec2| Vector2::new(q.x, q.y);
        let mut d = VarDictionary::new();
        d.set("slot", slot as i64);
        d.set("rank", rank as i64);
        d.set("aim", Self::aim_name(a.aim));
        d.set("at", v(p));
        d.set("from", v(from));
        d.set("dest", v(dest));
        d.set("range", ring);
        d.set("radius", a.radius);
        d.set("walk", walk);
        d.set("stand", v(stand));
        d.set("first", v(first));
        d.set("target", target);
        d.set("ready", ready);
        d
    }

    #[func]
    fn order_kind(&self) -> String {
        match self.game().inner.ex[self.view].order {
            Order::Move(_) => "move",
            Order::AttackMove(_) => "attack_move",
            Order::Attack(_, _) => "attack",
            Order::Idle => "idle",
            Order::Hold => "hold",
            Order::HoldPosition => "hold_position",
            Order::Cast { .. } => "cast",
            Order::Plant(_) => "plant",
            Order::Pick(_) => "pick",
        }
        .to_string()
    }

    /// Probe set-up (never used in play): the player's ability `slot` learned at `rank`,
    /// off cooldown, with the mana for it.
    #[func]
    fn test_ready(&mut self, slot: i64, rank: i64) {
        let slot = slot.clamp(0, 3) as usize;
        let g = self.game_mut();
        let rank = (rank.max(1) as usize).min(sim::MAX_RANK[slot]);
        g.inner.ex[0].ranks[slot] = rank;
        let u = &mut g.units[0];
        u.cd[slot] = 0.;
        u.max_mana = u.max_mana.max(1000.);
        u.mana = u.max_mana;
    }

    /// Probe set-up (never used in play): hero unit `i` casts ability `slot` at (x, y)
    /// now (learned at rank 1 at least, off cooldown, with the mana), as a bot would.
    #[func]
    fn test_cast(&mut self, i: i64, slot: i64, x: f32, y: f32) -> bool {
        let g = self.game_mut();
        let i = (i.max(0) as usize).min(9);
        let slot = slot.clamp(0, 3) as usize;
        let e = &mut g.inner.ex[i];
        e.ranks[slot] = e.ranks[slot].max(1);
        let u = &mut g.units[i];
        u.cd[slot] = 0.;
        u.max_mana = u.max_mana.max(1000.);
        u.mana = u.max_mana;
        let first = g.effects.len();
        let ok = g.cast_by(i, slot, vec2(x, y));
        self.harvest(Some(first));
        ok
    }

    /// Probe set-up (never used in play): put unit `i` at (x, y). A bot hero stops
    /// thinking, so it stays there.
    #[func]
    fn test_place(&mut self, i: i64, x: f32, y: f32) {
        let g = self.game_mut();
        let i = (i.max(0) as usize).min(g.units.len() - 1);
        g.units[i].pos = vec2(x, y);
        if (1..10).contains(&i) {
            g.inner.ex[i].ai_t = 1e6;
        }
        g.update_sight();
    }

    /// Probe set-up (never used in play): every spell and active item of the player off
    /// cooldown, full mana and health.
    #[func]
    fn test_cooldowns_clear(&mut self) {
        let g = self.game_mut();
        let u = &mut g.units[0];
        u.cd = [0.; 4];
        u.mana = u.max_mana;
        u.hp = u.max_hp;
        g.inner.ex[0].item_cd = [0.; sim::ACTIVES];
    }

    /// Probe set-up (never used in play): set status `what` ("invis", "stun", "root",
    /// "silence", "slow", "shield") of unit `i` to `v` seconds (the shield: hit points).
    #[func]
    fn test_status(&mut self, i: i64, what: GString, v: f32) {
        let g = self.game_mut();
        let i = (i.max(0) as usize).min(g.units.len() - 1);
        if what.to_string() == "taunt" {
            // taunted onto the nearest living enemy hero (a probe's badge check)
            let p = g.units[i].pos;
            let team = g.units[i].team;
            if let Some(src) = (0..10)
                .filter(|&j| g.units[j].team != team && g.units[j].hp > 0.)
                .min_by(|&a, &b| {
                    g.units[a]
                        .pos
                        .distance(p)
                        .total_cmp(&g.units[b].pos.distance(p))
                })
            {
                g.taunt(i, src, v);
            }
            return;
        }
        let e = &mut g.inner.ex[i];
        match what.to_string().as_str() {
            "invis" => e.invis = v,
            "dusted" => e.dusted = v,
            "hex" => e.hex = v,
            "grave" => e.grave = v,
            "aloft" => e.aloft = v,
            "stun" => e.stun = v,
            "root" => e.root = v,
            "silence" => e.silence = v,
            "slow" => {
                e.slow = v;
                e.slow_pct = if v > 0. { 0.5 } else { 0. };
            }
            "shield" => {
                e.shield = v;
                e.shield_t = if v > 0. { 30. } else { 0. };
            }
            "blink_lock" => e.blink_lock = v,
            _ => {}
        }
        g.update_sight();
    }

    /// Probe set-up (never used in play): set an item count and paid recipe count.
    #[func]
    fn test_item(&mut self, i: i64, k: i64, count: i64) {
        let g = self.game_mut();
        let i = (i.max(0) as usize).min(9);
        let k = k.clamp(0, SHOP.len() as i64 - 1) as usize;
        g.units[i].items[k] = count.max(0) as usize;
    }
    #[func]
    fn test_recipe(&mut self, k: i64, count: i64) {
        let g = self.game_mut();
        let k = k.clamp(0, SHOP.len() as i64 - 1) as usize;
        g.inner.purse[0].recipes[k] = count.max(0) as usize;
    }
    /// Probe set-up (never used in play): use active `slot` for hero `i`.
    #[func]
    fn test_use_item(&mut self, i: i64, slot: i64, x: f32, y: f32) -> bool {
        let first = self.game().effects.len();
        let ok = self.game_mut().use_item_by(
            (i.max(0) as usize).min(9),
            (slot.max(0) as usize).min(sim::ACTIVES - 1),
            Self::pt(x, y),
        );
        self.harvest(Some(first));
        ok
    }
    /// Probe set-up (never used in play): the player's gold.
    #[func]
    fn test_gold(&mut self, gold: i64) {
        self.game_mut().units[0].gold = gold.max(0) as usize;
    }

    /// Probe set-up (never used in play): set unit `i`'s health (a structure left on 1 hp
    /// falls to the next hit, through the sim's own death path and cues).
    #[func]
    fn test_hp(&mut self, i: i64, hp: f32) {
        let g = self.game_mut();
        let i = (i.max(0) as usize).min(g.units.len() - 1);
        g.units[i].hp = hp.max(0.);
    }

    /// Probe set-up (never used in play): set unit `i`'s mana.
    /// Probe set-up: apply real sim damage and its death/cue processing.
    #[func]
    fn test_damage(&mut self, src: i64, tgt: i64, amount: f32, ability: bool) {
        let src = src.max(0) as usize;
        let tgt = tgt.max(0) as usize;
        if src < self.game().units.len() && tgt < self.game().units.len() {
            self.game_mut().damage(src, tgt, amount, ability);
        }
    }

    #[func]
    fn test_mana(&mut self, i: i64, mana: f32) {
        let g = self.game_mut();
        let i = (i.max(0) as usize).min(g.units.len() - 1);
        g.units[i].mana = mana.clamp(0., g.units[i].max_mana);
    }

    /// Probe set-up (never used in play): no creep waves, and every bot hero stops
    /// thinking where it stands.
    #[func]
    fn test_quiet(&mut self) {
        let g = self.game_mut();
        g.inner.next_wave = f32::INFINITY;
        for i in 1..10 {
            g.inner.ex[i].ai_t = 1e6;
        }
    }

    /// Why the player cannot cast right now: "" when nothing blocks it, else "stunned",
    /// "taunted", "hexed", "silenced" or "rooted" (mobility spells only).
    #[func]
    fn cast_block(&self, slot: i64) -> GString {
        let g = self.game();
        let me = self.view;
        let e = &g.inner.ex[me];
        let h = g.hero_of(me).unwrap_or(0);
        let s = if e.stun > 0. || e.knock_t > 0. {
            "stunned"
        } else if g.taunted(me) {
            "taunted"
        } else if e.hex > 0. {
            "hexed"
        } else if e.silence > 0. {
            "silenced"
        } else if e.root > 0. && e.rage <= 0. && sim::is_mobility(h, slot.clamp(0, 3) as usize) {
            "rooted"
        } else {
            ""
        };
        GString::from(s)
    }
    // ------------------------------------------------------------ levels and talents

    /// The highest hero level.
    #[func]
    fn max_level() -> i64 {
        sim::MAX_LEVEL as i64
    }
    /// Tooling and probes: hero slot `slot` gains `xp` experience now.
    #[func]
    fn grant_xp(&mut self, slot: i64, xp: f32) {
        self.game_mut().grant_xp(Self::seat(slot), xp);
    }
    /// Hero `h`'s talent tree: four tiers, each [left label, right label, level].
    #[func]
    fn talents(h: i64) -> VarArray {
        let h = h.clamp(0, HEROES.len() as i64 - 1) as usize;
        let mut out = VarArray::new();
        for (tier, pair) in sim::TALENTS[h].iter().enumerate() {
            let row = varray![
                pair.left.label,
                pair.right.label,
                sim::TALENT_LEVELS[tier] as i64
            ];
            out.push(&row.to_variant());
        }
        out
    }
    /// The player may take side `side` (0 left, 1 right) of talent tier `tier` now.
    #[func]
    fn can_pick_talent(&self, tier: i64, side: i64) -> bool {
        self.can_pick_talent_for(self.view as i64, tier, side)
    }
    #[func]
    fn can_pick_talent_for(&self, slot: i64, tier: i64, side: i64) -> bool {
        tier >= 0
            && side >= 0
            && self
                .game()
                .can_pick_talent(Self::seat(slot), tier as usize, side as usize)
    }
    /// Take side `side` of talent tier `tier` (one side per tier; a point from levels
    /// 10, 15, 20 and 25).
    #[func]
    fn pick_talent(&mut self, tier: i64, side: i64) -> bool {
        self.pick_talent_for(self.view as i64, tier, side)
    }
    #[func]
    fn pick_talent_for(&mut self, slot: i64, tier: i64, side: i64) -> bool {
        let (tier, side) = (Self::arg(tier), Self::arg(side));
        Self::flag(self.run(Self::seat(slot), Command::Talent { tier, side }))
    }

    // ------------------------------------------------------------ controllable summons

    /// The living summons hero slot `hero`'s player commands (unit indices).
    #[func]
    fn owned_controllables(&self, hero: i64) -> PackedInt32Array {
        self.game()
            .owned_controllables(Self::seat(hero))
            .into_iter()
            .map(|j| j as i32)
            .collect()
    }
    /// Order the player's summon `unit` to walk (or attack-move) to (x, y). It keeps
    /// to its order until a stop.
    #[func]
    fn order_unit_ground(&mut self, unit: i64, x: f32, y: f32, attack_move: bool) -> bool {
        self.order_unit_ground_for(self.view as i64, unit, x, y, attack_move)
    }
    #[func]
    fn order_unit_ground_for(
        &mut self,
        slot: i64,
        unit: i64,
        x: f32,
        y: f32,
        attack_move: bool,
    ) -> bool {
        let unit = Self::arg(unit);
        let c = Command::UnitGround {
            unit,
            x,
            y,
            attack: attack_move,
        };
        Self::flag(self.run(Self::seat(slot), c))
    }
    /// Order the player's summon `unit` to attack unit `t` (sim id `id`).
    #[func]
    fn order_unit_attack(&mut self, unit: i64, t: i64, id: i64) -> bool {
        self.order_unit_attack_for(self.view as i64, unit, t, id)
    }
    #[func]
    fn order_unit_attack_for(&mut self, slot: i64, unit: i64, t: i64, id: i64) -> bool {
        let c = Command::UnitAttack {
            unit: Self::arg(unit),
            target: Self::arg(t),
            id: Self::arg(id),
        };
        Self::flag(self.run(Self::seat(slot), c))
    }
    /// Stop the player's summon `unit`: it drops its order and follows its owner.
    #[func]
    fn order_unit_stop(&mut self, unit: i64) -> bool {
        self.order_unit_stop_for(self.view as i64, unit)
    }
    #[func]
    fn order_unit_stop_for(&mut self, slot: i64, unit: i64) -> bool {
        let unit = Self::arg(unit);
        Self::flag(self.run(Self::seat(slot), Command::UnitStop { unit }))
    }
    /// Hold the player's summon `unit` where it stands.
    #[func]
    fn order_unit_hold(&mut self, unit: i64) -> bool {
        self.order_unit_hold_for(self.view as i64, unit)
    }
    #[func]
    fn order_unit_hold_for(&mut self, slot: i64, unit: i64) -> bool {
        let unit = Self::arg(unit);
        Self::flag(self.run(Self::seat(slot), Command::UnitHold { unit }))
    }
    /// The summon's own ability: a Familiar's Stone Form, the Spirit Bear's recall.
    #[func]
    fn unit_special(&mut self, unit: i64) -> bool {
        self.unit_special_for(self.view as i64, unit)
    }
    #[func]
    fn unit_special_for(&mut self, slot: i64, unit: i64) -> bool {
        let unit = Self::arg(unit);
        Self::flag(self.run(Self::seat(slot), Command::UnitSpecial { unit }))
    }

    // ------------------------------------------------------------ online play (lockstep)

    /// Command kinds for `command_bytes` (`eclipse_lanes::sim::cmd`).
    #[constant]
    const CMD_GROUND: i32 = cmd::GROUND as i32;
    #[constant]
    const CMD_ATTACK: i32 = cmd::ATTACK as i32;
    #[constant]
    const CMD_STOP: i32 = cmd::STOP as i32;
    #[constant]
    const CMD_HOLD: i32 = cmd::HOLD as i32;
    #[constant]
    const CMD_HOME: i32 = cmd::HOME as i32;
    #[constant]
    const CMD_CAST: i32 = cmd::CAST as i32;
    #[constant]
    const CMD_USE_SLOT: i32 = cmd::USE_SLOT as i32;
    #[constant]
    const CMD_USE_ITEM: i32 = cmd::USE_ITEM as i32;
    #[constant]
    const CMD_PLANT: i32 = cmd::PLANT as i32;
    #[constant]
    const CMD_TELEPORT: i32 = cmd::TELEPORT as i32;
    #[constant]
    const CMD_PING: i32 = cmd::PING as i32;
    #[constant]
    const CMD_CHAT: i32 = cmd::CHAT as i32;
    #[constant]
    const CMD_LEARN: i32 = cmd::LEARN as i32;
    #[constant]
    const CMD_BUY: i32 = cmd::BUY as i32;
    #[constant]
    const CMD_SELL: i32 = cmd::SELL as i32;
    #[constant]
    const CMD_SELL_STASH: i32 = cmd::SELL_STASH as i32;
    #[constant]
    const CMD_SELL_BACKPACK: i32 = cmd::SELL_BACKPACK as i32;
    #[constant]
    const CMD_MOVE_ITEM: i32 = cmd::MOVE_ITEM as i32;
    #[constant]
    const CMD_GOAL: i32 = cmd::GOAL as i32;
    #[constant]
    const CMD_AUTO_BUY: i32 = cmd::AUTO_BUY as i32;
    #[constant]
    const CMD_DELIVER: i32 = cmd::DELIVER as i32;
    #[constant]
    const CMD_RECALL: i32 = cmd::RECALL as i32;
    #[constant]
    const CMD_BUYBACK: i32 = cmd::BUYBACK as i32;
    #[constant]
    const CMD_PEARL: i32 = cmd::PEARL as i32;
    #[constant]
    const CMD_PICK_UP: i32 = cmd::PICK_UP as i32;
    #[constant]
    const CMD_TALENT: i32 = cmd::TALENT as i32;
    #[constant]
    const CMD_UNIT_GROUND: i32 = cmd::UNIT_GROUND as i32;
    #[constant]
    const CMD_UNIT_ATTACK: i32 = cmd::UNIT_ATTACK as i32;
    #[constant]
    const CMD_UNIT_STOP: i32 = cmd::UNIT_STOP as i32;
    #[constant]
    const CMD_UNIT_HOLD: i32 = cmd::UNIT_HOLD as i32;
    #[constant]
    const CMD_UNIT_SPECIAL: i32 = cmd::UNIT_SPECIAL as i32;
    #[constant]
    const CMD_FORTIFY: i32 = cmd::FORTIFY as i32;
    #[constant]
    const CMD_LEAVE: i32 = cmd::LEAVE as i32;
    #[constant]
    const CMD_JOIN: i32 = cmd::JOIN as i32;

    /// Play and see the match as hero slot `seat` (0 offline; an online player's own
    /// seat): every read of "the player's" state follows it, and so do the order calls
    /// without a slot argument.
    #[func]
    fn set_view_seat(&mut self, seat: i64) {
        self.view = Self::seat(seat);
    }
    #[func]
    fn view_seat(&self) -> i64 {
        self.view as i64
    }
    /// Ticks stepped since the match began: the next `tick()` steps tick `ticks() + 1`,
    /// and an online turn for that tick is applied just before it.
    #[func]
    fn ticks(&self) -> i64 {
        self.ticks as i64
    }
    /// The wire bytes of a player order of kind `kind` (`CMD_*`) with the order call's
    /// arguments in order (ints, floats and bools; see `Command::from_args`). Empty for
    /// an unknown kind or too few arguments.
    #[func]
    fn command_bytes(kind: i64, args: VarArray) -> PackedByteArray {
        let a: Vec<f64> = args
            .iter_shared()
            .map(|v| match v.get_type() {
                VariantType::BOOL => v.to::<bool>() as u8 as f64,
                VariantType::INT => v.to::<i64>() as f64,
                VariantType::FLOAT => v.to::<f64>(),
                _ => f64::NAN,
            })
            .collect();
        if a.iter().any(|v| v.is_nan()) {
            return PackedByteArray::new();
        }
        let kind = kind.clamp(0, 255) as u8;
        Command::from_args(kind, &a).map_or_else(PackedByteArray::new, |c| {
            PackedByteArray::from(c.to_bytes().as_slice())
        })
    }
    /// The order kind (`CMD_*`) of a command's bytes, or -1 when they don't decode.
    #[func]
    fn command_kind(bytes: PackedByteArray) -> i64 {
        match Command::decode(bytes.as_slice()) {
            Some((c, n)) if n == bytes.len() => c.kind() as i64,
            _ => -1,
        }
    }
    /// Apply a command (`command_bytes`) for hero slot `seat` now and return what the
    /// matching order call returns: null, a bool, an int, `ground_order`'s dictionary or
    /// `courier_deliver_result`'s name. Offline play sends every order through here.
    /// Null for bytes that don't decode.
    #[func]
    fn exec_command(&mut self, seat: i64, bytes: PackedByteArray) -> Variant {
        match Command::decode(bytes.as_slice()) {
            Some((c, n)) if n == bytes.len() => {
                let o = self.run(Self::seat(seat), c);
                Self::outcome_variant(o)
            }
            _ => Variant::nil(),
        }
    }
    /// Apply every order of an encoded turn (`turn_encode`), in order, and return
    /// [seat, seq, result] per order (`exec_command`'s result). The caller applies turn
    /// `ticks() + 1` just before stepping that tick. Empty (and an error logged) for
    /// bytes that don't decode.
    #[func]
    fn apply_turn(&mut self, bytes: PackedByteArray) -> VarArray {
        let mut out = VarArray::new();
        let Some(turn) = Turn::decode(bytes.as_slice()) else {
            godot_error!(
                "SimBridge.apply_turn: {} bytes that aren't a turn",
                bytes.len()
            );
            return out;
        };
        for o in &turn.orders {
            let r = self.run(o.seat as usize, o.cmd);
            let mut row = VarArray::new();
            row.push(&(o.seat as i64).to_variant());
            row.push(&(o.seq as i64).to_variant());
            row.push(&Self::outcome_variant(r));
            out.push(&row.to_variant());
        }
        out
    }
    /// The bytes of turn `tick`: `orders` are [seat, seq, command bytes] in the order
    /// they apply (rows that don't hold a command are skipped).
    #[func]
    fn turn_encode(tick: i64, orders: VarArray) -> PackedByteArray {
        let mut turn = Turn {
            tick: tick.clamp(0, u32::MAX as i64) as u32,
            orders: vec![],
        };
        for v in orders.iter_shared() {
            let Ok(row) = v.try_to::<VarArray>() else {
                continue;
            };
            if row.len() < 3 {
                continue;
            }
            let seat = row.at(0).try_to::<i64>().unwrap_or(0).clamp(0, 9) as u8;
            let seq = row.at(1).try_to::<i64>().unwrap_or(0) as u16;
            let Ok(b) = row.at(2).try_to::<PackedByteArray>() else {
                continue;
            };
            if let Some((cmd, n)) = Command::decode(b.as_slice()) {
                if n == b.len() {
                    turn.orders.push(Issued { seat, seq, cmd });
                }
            }
        }
        PackedByteArray::from(turn.encode().as_slice())
    }
    /// The tick an encoded turn is for, or -1 when the bytes aren't a turn.
    #[func]
    fn turn_tick(bytes: PackedByteArray) -> i64 {
        Turn::decode(bytes.as_slice()).map_or(-1, |t| t.tick as i64)
    }
    /// How many orders an encoded turn holds (-1 when the bytes aren't a turn).
    #[func]
    fn turn_orders(bytes: PackedByteArray) -> i64 {
        Turn::decode(bytes.as_slice()).map_or(-1, |t| t.orders.len() as i64)
    }
    /// The match state's fingerprint (`Game::state_hash`): peers that applied the same
    /// turns agree on it to the bit, every platform alike.
    #[func]
    fn state_hash(&self) -> i64 {
        self.game().state_hash() as i64
    }
    /// What two peers must share to play together: the sim sources' fingerprint and the
    /// command wire version. The same for a macOS and a Windows build of one commit.
    #[func]
    fn build_id() -> GString {
        GString::from(format!("{SIM_SOURCE_HASH}-w{LOCKSTEP_VERSION}").as_str())
    }
    #[func]
    fn lockstep_version() -> i64 {
        LOCKSTEP_VERSION as i64
    }
    /// The platform this library was built for ("macos-aarch64", "windows-x86_64").
    #[func]
    fn platform() -> GString {
        GString::from(format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH).as_str())
    }
    /// A full lineup from the humans' picks (`fixed[seat]`, -1 for a bot's seat): the
    /// bots' heroes dealt from `seed`, the same on every peer.
    #[func]
    fn deal_lineup(seed: i64, fixed: PackedInt32Array) -> PackedInt32Array {
        let f = fixed.as_slice();
        let mut picks = [None; 10];
        for (k, p) in picks.iter_mut().enumerate() {
            *p = f.get(k).filter(|&&h| h >= 0).map(|&h| h as usize);
        }
        let l = sim::deal_lineup(seed as u64, picks);
        PackedInt32Array::from(&l.map(|h| h as i32))
    }

    // ------------------------------------------------------------ human seats

    /// Start over with a fixed lineup (`hero_ids[0..5]` Dawn, `[5..10]` Dusk; a repeat
    /// takes the first hero not yet in it) and the hero slots in `human_mask` (bit `i`
    /// for slot `i`) played by humans; the bots play the rest. A seed < 0 deals a fresh
    /// one. `hero()` becomes slot 0's hero.
    #[func]
    fn set_match_roster(
        &mut self,
        hero_ids: PackedInt32Array,
        human_mask: i64,
        practice: bool,
        seed: i64,
    ) {
        let seed = if seed < 0 { fresh_seed() } else { seed as u64 };
        let ids = hero_ids.as_slice();
        let n = HEROES.len();
        let mut picks = [0usize; 10];
        for (k, p) in picks.iter_mut().enumerate() {
            *p = ids.get(k).map_or(k, |&h| (h.max(0) as usize).min(n - 1));
        }
        let mut g = Game::with_seed(picks[0], seed);
        g.set_roster(picks, human_mask.clamp(0, 0x3FF) as u16, practice, seed);
        self.hero = g.hero_of(0).unwrap_or(picks[0]);
        self.seen = g.inner.cue_seq;
        self.g = Some(g);
        self.reset_presentation();
    }
    /// Hand hero slot `slot` to a human (`on`) or to the bots.
    #[func]
    fn set_human_slot(&mut self, slot: i64, on: bool) {
        let g = self.game_mut();
        let bit = 1u16 << Self::seat(slot);
        let mask = if on {
            g.inner.human_mask | bit
        } else {
            g.inner.human_mask & !bit
        };
        g.set_human_mask(mask);
    }
    /// The hero slots humans play (bit `i` for slot `i`).
    #[func]
    fn human_mask(&self) -> i64 {
        self.game().inner.human_mask as i64
    }
    /// Hero slot `slot` is played by a human now (and not on autopilot).
    #[func]
    fn is_human(&self, slot: i64) -> bool {
        self.game().is_human(Self::seat(slot))
    }

    /// Hero id of unit `i` (-1 for non-heroes).
    #[func]
    fn hero_of(&self, i: i64) -> i64 {
        self.game()
            .hero_of(i.max(0) as usize)
            .map_or(-1, |h| h as i64)
    }
    #[func]
    fn shop_radius() -> f32 {
        sim::SHOP_RADIUS
    }
    /// Lane polylines: 3 lanes x 5 points, flattened x,y.
    #[func]
    fn lanes() -> PackedFloat32Array {
        let mut out = vec![];
        for l in eclipse_lanes::contract::LANES {
            for p in l {
                out.push(p.x);
                out.push(p.y);
            }
        }
        PackedFloat32Array::from(out)
    }
    #[func]
    fn bases() -> PackedFloat32Array {
        let b = eclipse_lanes::contract::BASES;
        PackedFloat32Array::from(&[b[0].x, b[0].y, b[1].x, b[1].y])
    }
    /// Where sim point (x, y) lies, for ambience and music: distance to the nearest lane
    /// centre line, to the river centre line, and to each team's base centre.
    #[func]
    fn map_dists(x: f32, y: f32) -> PackedFloat32Array {
        let p = vec2(x, y);
        let b = eclipse_lanes::contract::BASES;
        PackedFloat32Array::from(&[
            eclipse_lanes::layout::lane_dist(p),
            eclipse_lanes::layout::river_dist(p),
            p.distance(b[0]),
            p.distance(b[1]),
        ])
    }
    #[func]
    fn max_items() -> i64 {
        sim::MAX_ITEMS as i64
    }
    #[func]
    fn tick_seconds() -> f32 {
        TICK
    }
}
