//! `SimBridge`: owns one `Game`, steps it at the fixed 30 Hz tick and hands Godot packed
//! snapshots (units, projectiles, effects, cues) plus every player order the 2D client has.
use eclipse_lanes::contract::{Game, Kind, Unit, HEROES, SIZE};
use eclipse_lanes::sim::{self, Cue, Order, SHOP, SPELLS};
use glam::{vec2, Vec2};
use godot::prelude::*;

/// Floats per unit in `units()`. Keep in sync with `godot/scripts/sim_layout.gd`.
pub const UNIT_STRIDE: usize = 28;
/// Floats per projectile in `projectiles()`.
pub const PROJ_STRIDE: usize = 10;
/// Floats per effect in `effects()` and `take_spawned()`.
pub const FX_STRIDE: usize = 12;
/// Floats per cue in `take_cues()`.
pub const CUE_STRIDE: usize = 8;
/// One simulation tick.
pub const TICK: f32 = 1. / 30.;

fn kind_code(k: Kind) -> (f32, f32) {
    match k {
        Kind::Hero(h) => (0., h as f32),
        Kind::Melee => (1., -1.),
        Kind::Ranged => (2., -1.),
        Kind::Tower => (3., -1.),
        Kind::Core => (4., -1.),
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
        Cue::Victory { team } => (13., team as f32, -1.),
        Cue::Learn { unit, slot } => (14., unit as f32, slot as f32),
        Cue::Respawn { unit } => (15., unit as f32, -1.),
    }
}

/// A simulation match exposed to GDScript.
#[derive(GodotClass)]
#[class(base=RefCounted, init)]
pub struct SimBridge {
    g: Option<Game>,
    hero: usize,
    seen: u64,
    /// Cues gathered since the last `take_cues`.
    cues: Vec<f32>,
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

    /// Gather cues and freshly spawned effects produced by the step just taken.
    fn harvest(&mut self) {
        let g = self.g.as_ref().unwrap();
        let mut casts: Vec<(Vec2, usize, usize)> = vec![];
        for c in g.cues_since(self.seen) {
            let (t, a, b) = cue_code(&c.cue);
            let id = g.units.get(a.max(0.) as usize).map_or(-1., |u| u.id as f32);
            self.cues
                .extend_from_slice(&[t, c.time, c.pos.x, c.pos.y, a, b, id, 0.]);
            if let Cue::Cast { src, slot } = c.cue {
                casts.push((c.pos, src, slot));
            }
        }
        self.seen = g.inner.cue_seq;
        // An effect is new when its life is untouched (life == duration) after the tick.
        for e in &g.effects {
            if e.life < e.duration || (e.kind == 0 && e.radius <= 0.) {
                continue;
            }
            let mut hero = -1.;
            let mut slot = -1.;
            let mut src = -1.;
            if (1..=4).contains(&e.kind) {
                if let Some(&(_, s, sl)) = casts
                    .iter()
                    .find(|(p, _, sl)| *sl + 1 == e.kind && p.distance(e.from) < 1.)
                {
                    if let Kind::Hero(h) = g.units[s].kind {
                        hero = h as f32;
                    }
                    slot = sl as f32;
                    src = s as f32;
                } else if e.kind == 4 {
                    // Delayed ability landing (Starfall): not tied to a cast this tick.
                    slot = 3.;
                    hero = -2.;
                }
            } else if e.kind == 2 || e.kind == 5 {
                // heal sparks are spawned by the same cast
                if let Some(&(_, s, sl)) = casts.iter().find(|(_, _, sl)| *sl == 1) {
                    if let Kind::Hero(h) = g.units[s].kind {
                        hero = h as f32;
                    }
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
            ]);
        }
    }

    fn unit_flags(g: &Game, i: usize) -> f32 {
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
        if g.units[0].hp > 0. && u.hp > 0. && g.deniable(0, i) {
            f |= 32;
        }
        if u.hp > 0. {
            f |= 64;
        }
        f as f32
    }

    fn write_unit(g: &Game, i: usize, out: &mut Vec<f32>) {
        let u: &Unit = &g.units[i];
        let e = &g.inner.ex[i];
        let (k, h) = kind_code(u.kind);
        let (p, b, _) = sim::attack_profile(u.kind);
        let haste = if e.haste > 0. { 1. / 1.4 } else { 1. };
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
            Self::unit_flags(g, i),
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
        ]);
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

    /// Start a match. `seed` < 0 uses the hero's default seed.
    #[func]
    fn new_match(&mut self, hero: i64, practice: bool, seed: i64) {
        let h = hero.clamp(0, HEROES.len() as i64 - 1) as usize;
        let mut g = if seed < 0 {
            Game::new(h)
        } else {
            Game::with_seed(h, seed as u64)
        };
        g.inner.practice = practice;
        self.seen = g.inner.cue_seq;
        self.g = Some(g);
        self.hero = h;
        self.cues.clear();
        self.spawned.clear();
    }

    #[func]
    fn has_match(&self) -> bool {
        self.g.is_some()
    }

    /// Advance exactly one 30 Hz tick and collect its cues and new effects.
    #[func]
    fn tick(&mut self) {
        self.game_mut().step(TICK);
        self.harvest();
    }

    /// Advance `n` ticks without collecting anything for presentation (fast-forward).
    #[func]
    fn fast_forward(&mut self, n: i64) {
        for _ in 0..n.max(0) {
            if self.game().winner.is_some() {
                break;
            }
            self.game_mut().step(TICK);
        }
        let g = self.g.as_ref().unwrap();
        self.seen = g.inner.cue_seq;
        self.cues.clear();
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
    #[func]
    fn unit_count(&self) -> i64 {
        self.game().units.len() as i64
    }
    #[func]
    fn hero(&self) -> i64 {
        self.hero as i64
    }

    /// All units, `UNIT_STRIDE` floats each (see `sim_layout.gd`).
    #[func]
    fn units(&self) -> PackedFloat32Array {
        let g = self.game();
        let mut out = Vec::with_capacity(g.units.len() * UNIT_STRIDE);
        for i in 0..g.units.len() {
            Self::write_unit(g, i, &mut out);
        }
        PackedFloat32Array::from(out)
    }

    /// Ranged basic attacks in flight: x, y, target x, target y, team, kind, hero, speed, src, tgt.
    #[func]
    fn projectiles(&self) -> PackedFloat32Array {
        let g = self.game();
        let mut out = Vec::with_capacity(g.inner.projectiles.len() * PROJ_STRIDE);
        for p in &g.inner.projectiles {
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
    /// kind, team, from x/y, to x/y, radius, life, duration, -1, -1, -1.
    #[func]
    fn effects(&self) -> PackedFloat32Array {
        let g = self.game();
        let mut out = vec![];
        for e in &g.effects {
            if e.kind == 0 && e.radius <= 0. {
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
            ]);
        }
        PackedFloat32Array::from(out)
    }

    /// Effects created since the last call, with the caster's hero index and slot when
    /// known (hero -2 marks a delayed landing such as Starfall).
    #[func]
    fn take_spawned(&mut self) -> PackedFloat32Array {
        PackedFloat32Array::from(std::mem::take(&mut self.spawned))
    }

    /// Cues since the last call: type, time, x, y, a, b, id of unit a, 0.
    #[func]
    fn take_cues(&mut self) -> PackedFloat32Array {
        PackedFloat32Array::from(std::mem::take(&mut self.cues))
    }

    // ------------------------------------------------------------ player orders

    /// Right click / A-click. Returns false when the click hit a protected enemy
    /// structure (the 2D client shows a toast instead of ordering).
    #[func]
    fn order(&mut self, x: f32, y: f32, attack_move: bool) -> bool {
        let target = vec2(x, y);
        let g = self.game_mut();
        let blocked = g.units.iter().enumerate().any(|(i, v)| {
            v.team == 1
                && v.hp > 0.
                && g.invulnerable(i)
                && v.pos.distance(target) < sim::radius(v.kind) + 35.
        });
        if blocked {
            return false;
        }
        g.order(Self::pt(x, y), attack_move);
        true
    }
    #[func]
    fn stop(&mut self) {
        self.game_mut().stop();
    }
    #[func]
    fn cast(&mut self, slot: i64, x: f32, y: f32) -> bool {
        let p = vec2(x, y);
        self.game_mut().cast(slot.clamp(0, 3) as usize, p)
    }
    #[func]
    fn learn(&mut self, slot: i64) -> bool {
        self.game_mut().learn(slot.clamp(0, 3) as usize)
    }
    #[func]
    fn buy(&mut self, slot: i64) -> bool {
        self.game_mut().buy(slot.clamp(0, 5) as usize)
    }
    /// H: walk back to the fountain.
    #[func]
    fn walk_home(&mut self) {
        let g = self.game_mut();
        if g.units[0].hp <= 0. {
            return;
        }
        g.inner.ex[0].order = Order::Move(sim::fountain(0));
        g.inner.ex[0].target = None;
    }
    #[func]
    fn can_shop(&self) -> bool {
        self.game().can_shop(0)
    }
    #[func]
    fn can_learn(&self, slot: i64) -> bool {
        self.game().can_learn(0, slot.clamp(0, 3) as usize)
    }
    #[func]
    fn rank(&self, unit: i64, slot: i64) -> i64 {
        self.game().rank(unit.max(0) as usize, slot.clamp(0, 3) as usize) as i64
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
        self.game().structure_lock().map_or(-1, |i| i as i64)
    }
    /// Seconds until structure `i` may fire again (drives the lock telegraph).
    #[func]
    fn attack_cooldown(&self, i: i64) -> f32 {
        self.game().inner.ex[i.max(0) as usize].atk_cd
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
        d.set("respawn", u.respawn);
        d.set("damage", u.damage);
        d.set("range", u.range);
        d.set("speed", g.speed(i));
        d.set("xp", g.xp(i));
        d.set("xp_needed", Game::xp_needed(u.level));
        d.set("points", e.points as i64);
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
        d.set("team", u.team as i64);
        if let Kind::Hero(h) = u.kind {
            d.set("hero", h as i64);
            d.set("name", HEROES[h]);
        }
        d.set("can_shop", g.can_shop(i));
        d.set("dealt", g.inner.dealt[i]);
        d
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

    /// Damage the player took in the last 8 seconds: [[time, source, amount], ...].
    #[func]
    fn recent_hits(&self) -> VarArray {
        let mut a = VarArray::new();
        for h in &self.game().inner.hits {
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
    /// [[name, description, cost] x6]
    #[func]
    fn shop() -> VarArray {
        let mut a = VarArray::new();
        for (n, d, c) in SHOP {
            a.push(&varray![n, d, c as i64].to_variant());
        }
        a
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
    #[func]
    fn max_items() -> i64 {
        sim::MAX_ITEMS as i64
    }
    #[func]
    fn tick_seconds() -> f32 {
        TICK
    }
}
