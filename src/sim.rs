//! Headless, deterministic 5v5 lane-battle simulation. No rendering, no global time/random.
use crate::contract::*;
use macroquad::prelude::*;

/// (name, short description, mana, cooldown) per hero archetype and slot (Q W E R).
pub const SPELLS: [[(&str, &str, f32, f32); 4]; 3] = [
    [
        (
            "Piercing Arrow",
            "Line shot that pierces every enemy",
            50.,
            6.,
        ),
        ("Gale Step", "+40% move & attack speed for 4s", 60., 14.),
        ("Vault", "Dash a short distance", 40., 11.),
        ("Sky Barrage", "Rain arrows on an area and slow", 120., 60.),
    ],
    [
        (
            "Crescent Cleave",
            "Hit nearby enemies, heal from damage",
            40.,
            5.,
        ),
        ("Bulwark", "Absorb damage for 4s", 50., 14.),
        ("Charge", "Dash to a point, stun on landing", 50., 12.),
        (
            "Earthsplitter",
            "Quake that stuns all around you",
            120.,
            70.,
        ),
    ],
    [
        ("Frost Lance", "Blast an area and slow enemies", 60., 5.),
        ("Mending Light", "Heal yourself and nearby allies", 70., 15.),
        ("Blink", "Teleport a short distance", 60., 13.),
        ("Starfall", "Delayed meteor on a wide area", 150., 75.),
    ],
];

/// (name, short description, gold). `Unit::items[k]` counts copies of SHOP[k].
pub const SHOP: [(&str, &str, usize); 6] = [
    ("Ember Blade", "+16 attack damage", 400),
    ("Bastion Plate", "+220 max health", 450),
    ("Focus Prism", "+120 mana, -10% cooldowns", 350),
    ("Swift Boots", "+40 move speed", 300),
    ("Thirst Fang", "+12% lifesteal on attacks", 500),
    ("Astral Orb", "+35 ability power", 450),
];

pub const R_LEVEL: usize = 6;
pub const MAX_LEVEL: usize = 15;
pub const MAX_ITEMS: usize = 6;
pub const WAVE_PERIOD: f32 = 30.;
pub const GROUP_TIME: f32 = 420.;
pub const SHOP_RADIUS: f32 = 700.;
pub const FOUNTAIN_RADIUS: f32 = 550.;
const STRUCT0: usize = 10; // towers/cores start index
const FIRST_MINION: usize = 24;
const LANE_OF_SLOT: [usize; 5] = [1, 0, 0, 2, 2];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Order {
    #[default]
    Idle,
    Move(Vec2),
    Attack(usize, usize), // (index, id)
    AttackMove(Vec2),
}

/// Private per-unit state, parallel to `Game::units`.
#[derive(Clone, Debug, Default)]
pub struct Ex {
    pub order: Order,
    pub target: Option<(usize, usize)>,
    pub atk_cd: f32,
    pub retarget: f32,
    pub lane: usize,
    pub wp: usize, // minion waypoint / tower tier
    pub xp: f32,
    pub stun: f32,
    pub slow: f32,
    pub haste: f32,
    pub shield: f32,
    pub shield_t: f32,
    pub dmg_by: [f32; 10],
    pub hero_aggro: f32,
    pub retreat: bool,
    pub aggr: f32,
    pub ai_t: f32,
}

pub struct Pending {
    pub t: f32,
    pub src: usize,
    pub pos: Vec2,
    pub r: f32,
    pub dmg: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub time: f32,
    pub source: &'static str,
    pub amount: f32,
    pub origin: Vec2,
}
pub struct State {
    pub practice: bool,
    pub hits: Vec<Hit>,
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
    /// Total damage dealt per hero.
    pub dealt: [f32; 10],
    pub casts: [usize; 10],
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
}

fn hero_base(h: usize) -> Base {
    match h {
        0 => Base {
            hp: 540.,
            hp_l: 85.,
            dmg: 50.,
            dmg_l: 4.5,
            range: 550.,
            speed: 330.,
            mana: 300.,
            mana_l: 35.,
            period: 0.8,
        },
        1 => Base {
            hp: 700.,
            hp_l: 105.,
            dmg: 56.,
            dmg_l: 4.,
            range: 160.,
            speed: 335.,
            mana: 260.,
            mana_l: 25.,
            period: 0.9,
        },
        _ => Base {
            hp: 500.,
            hp_l: 80.,
            dmg: 42.,
            dmg_l: 3.,
            range: 500.,
            speed: 325.,
            mana: 420.,
            mana_l: 45.,
            period: 0.9,
        },
    }
}

pub fn radius(k: Kind) -> f32 {
    match k {
        Kind::Hero(_) => 28.,
        Kind::Melee => 18.,
        Kind::Ranged => 16.,
        Kind::Tower => 48.,
        Kind::Core => 80.,
    }
}

pub fn fountain(team: usize) -> Vec2 {
    let c = vec2(SIZE / 2., SIZE / 2.);
    BASES[team] - (c - BASES[team]).normalize() * 150.
}

pub fn lane_pt(team: usize, lane: usize, k: usize) -> Vec2 {
    if team == 0 {
        LANES[lane][k]
    } else {
        LANES[lane][4 - k]
    }
}

pub fn tower_pos(team: usize, lane: usize, tier: usize) -> Vec2 {
    let p = lane_pt(team, lane, 1);
    if tier == 0 {
        p
    } else {
        BASES[team].lerp(p, 0.5)
    }
}

fn tower_index(team: usize, lane: usize, tier: usize) -> usize {
    STRUCT0 + team * 7 + lane * 2 + tier
}
fn core_index(team: usize) -> usize {
    STRUCT0 + team * 7 + 6
}

fn is_struct(k: Kind) -> bool {
    matches!(k, Kind::Tower | Kind::Core)
}
fn is_minion(k: Kind) -> bool {
    matches!(k, Kind::Melee | Kind::Ranged)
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
        items: [0; 6],
    }
}

fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-3)).clamp(0., 1.);
    p.distance(a + ab * t)
}

impl Game {
    pub fn new(hero: usize) -> Self {
        Self::with_seed(hero, 0xC0FF_EE11 ^ (hero as u64 * 7919))
    }

    pub fn with_seed(hero: usize, seed: u64) -> Self {
        let mut g = Game {
            units: vec![],
            time: 0.,
            winner: None,
            effects: vec![],
            score: [0; 2],
            inner: State {
                practice: false,
                hits: vec![],
                rng: seed | 1,
                ex: vec![],
                next_wave: 8.,
                wave: 0,
                autopilot: false,
                pending: vec![],
                next_id: 0,
                events: vec![],
                dealt: [0.; 10],
                casts: [0; 10],
            },
        };
        let hero = hero % 3;
        for team in 0..2 {
            for slot in 0..5 {
                let h = (hero + slot) % 3;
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
                let a = 0.85 + 0.4 * g.rand();
                g.inner.ex[i].aggr = a;
            }
        }
        // heroes 0..5 team 0, 5..10 team 1
        for team in 0..2 {
            for lane in 0..3 {
                for tier in 0..2 {
                    let i = g.push(team, Kind::Tower, tower_pos(team, lane, tier));
                    let u = &mut g.units[i];
                    u.max_hp = 3000.;
                    u.hp = 3000.;
                    u.damage = 150.;
                    u.range = 620.;
                    g.inner.ex[i].lane = lane;
                    g.inner.ex[i].wp = tier;
                }
            }
            let i = g.push(team, Kind::Core, BASES[team]);
            let u = &mut g.units[i];
            u.max_hp = 5200.;
            u.hp = 5200.;
            u.damage = 180.;
            u.range = 650.;
        }
        debug_assert_eq!(g.units.len(), FIRST_MINION);
        g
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
        // reuse a dead minion slot when possible
        if is_minion(kind) {
            if let Some(i) = (FIRST_MINION..self.units.len()).find(|&i| self.units[i].hp <= 0.) {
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
        let b = hero_base(h);
        let u = &mut self.units[i];
        let l = (u.level - 1) as f32;
        let old = u.max_hp;
        let oldm = u.max_mana;
        u.max_hp = b.hp + b.hp_l * l + 220. * u.items[1] as f32;
        u.damage = b.dmg + b.dmg_l * l + 16. * u.items[0] as f32;
        u.max_mana = b.mana + b.mana_l * l + 120. * u.items[2] as f32;
        u.range = b.range;
        if u.hp > 0. && old > 1. {
            u.hp = (u.hp + (u.max_hp - old).max(0.)).min(u.max_hp);
            u.mana = (u.mana + (u.max_mana - oldm).max(0.)).min(u.max_mana);
        }
    }

    pub fn speed(&self, i: usize) -> f32 {
        let u = &self.units[i];
        let e = &self.inner.ex[i];
        let base = match u.kind {
            Kind::Hero(h) => hero_base(h).speed + 40. * u.items[3].min(2) as f32,
            Kind::Melee | Kind::Ranged => 300.,
            _ => 0.,
        };
        let mut s = base;
        if e.haste > 0. {
            s *= 1.4
        }
        if e.slow > 0. {
            s *= 0.6
        }
        s
    }

    fn period(&self, i: usize) -> f32 {
        let p = match self.units[i].kind {
            Kind::Hero(h) => hero_base(h).period,
            Kind::Core => 1.2,
            _ => 1.0,
        };
        if self.inner.ex[i].haste > 0. {
            p / 1.4
        } else {
            p
        }
    }

    fn ap(&self, i: usize) -> f32 {
        35. * self.units[i].items[5] as f32
    }

    fn cdr(&self, i: usize) -> f32 {
        1. - 0.1 * self.units[i].items[2].min(4) as f32
    }

    fn alive(&self, i: usize) -> bool {
        self.units[i].hp > 0.
    }

    fn valid(&self, t: (usize, usize)) -> bool {
        t.0 < self.units.len() && self.units[t.0].id == t.1 && self.units[t.0].hp > 0.
    }

    fn tag(&self, i: usize) -> (usize, usize) {
        (i, self.units[i].id)
    }

    /// Structures behind an alive outer tower (or all inner towers for the core) are invulnerable.
    pub fn invulnerable(&self, i: usize) -> bool {
        let u = &self.units[i];
        match u.kind {
            Kind::Tower => {
                self.inner.ex[i].wp == 1
                    && self.alive(tower_index(u.team, self.inner.ex[i].lane, 0))
            }
            Kind::Core => (0..3).all(|l| self.alive(tower_index(u.team, l, 1))),
            _ => false,
        }
    }

    fn targetable(&self, j: usize, by_team: usize) -> bool {
        let u = &self.units[j];
        u.hp > 0. && u.team != by_team && !self.invulnerable(j)
    }

    fn edge(&self, i: usize, j: usize) -> f32 {
        self.units[i].pos.distance(self.units[j].pos) - radius(self.units[j].kind)
    }

    fn nearest(&self, i: usize, r: f32, f: impl Fn(&Unit) -> bool) -> Option<usize> {
        let team = self.units[i].team;
        let mut best = None;
        let mut bd = r;
        for j in 0..self.units.len() {
            if !self.targetable(j, team) || !f(&self.units[j]) {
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
        self.effects.push(Fx {
            from,
            to,
            radius,
            team,
            life: duration,
            duration,
            kind,
        });
    }

    fn log(&mut self, s: String) {
        self.inner.events.push((self.time, s));
        if self.inner.events.len() > 40 {
            self.inner.events.remove(0);
        }
    }

    // ---------------------------------------------------------------- public API

    /// Player right-click: attack a clicked enemy, else move (or attack-move).
    pub fn order(&mut self, p: Vec2, attack_move: bool) {
        if !self.alive(0) {
            return;
        }
        let team = self.units[0].team;
        let hit = (0..self.units.len())
            .filter(|&j| {
                self.targetable(j, team) && {
                    let u = &self.units[j];
                    let height = match u.kind {
                        Kind::Hero(_) => 62.,
                        Kind::Core | Kind::Tower => 95.,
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
        let o = match hit {
            Some(j) => Order::Attack(j, self.units[j].id),
            None if attack_move => Order::AttackMove(p),
            None => Order::Move(p),
        };
        self.inner.ex[0].order = o;
        self.inner.ex[0].target = None;
    }

    pub fn stop(&mut self) {
        self.inner.ex[0].order = Order::Idle;
        self.inner.ex[0].target = None;
    }

    pub fn cast(&mut self, slot: usize, p: Vec2) -> bool {
        let ok = self.cast_by(0, slot, p);
        if ok && slot == 2 {
            self.stop();
        }
        ok
    }

    pub fn can_shop(&self, i: usize) -> bool {
        !self.alive(i) || self.units[i].pos.distance(fountain(self.units[i].team)) <= SHOP_RADIUS
    }

    pub fn buy(&mut self, slot: usize) -> bool {
        self.buy_by(0, slot)
    }

    fn buy_by(&mut self, i: usize, slot: usize) -> bool {
        if slot >= SHOP.len() || !self.can_shop(i) {
            return false;
        }
        let cost = SHOP[slot].2;
        let u = &self.units[i];
        if u.gold < cost || u.items.iter().sum::<usize>() >= MAX_ITEMS {
            return false;
        }
        self.units[i].gold -= cost;
        self.units[i].items[slot] += 1;
        self.recompute(i);
        true
    }

    pub fn xp(&self, i: usize) -> f32 {
        self.inner.ex[i].xp
    }
    pub fn xp_needed(level: usize) -> f32 {
        120. + 95. * level as f32
    }

    // ---------------------------------------------------------------- abilities

    pub fn cast_by(&mut self, i: usize, slot: usize, p: Vec2) -> bool {
        let Some(h) = self.hero_kind(i) else {
            return false;
        };
        if slot > 3 || !self.alive(i) || self.inner.ex[i].stun > 0. || self.winner.is_some() {
            return false;
        }
        let (_, _, cost, cool) = SPELLS[h][slot];
        let u = &self.units[i];
        if (slot == 3 && u.level < R_LEVEL) || u.cd[slot] > 0. || u.mana < cost {
            return false;
        }
        let pos = u.pos;
        let team = u.team;
        let dir = (p - pos).try_normalize().unwrap_or(u.facing);
        let lvl = u.level as f32;
        let ap = self.ap(i);
        let atk = u.damage;
        let reach = |r: f32| pos + (p - pos).clamp_length_max(r);
        match (h, slot) {
            (0, 0) => {
                let end = pos + dir * 900.;
                let d = 70. + 22. * lvl + 0.9 * ap + 0.5 * atk;
                for j in self.enemies_where(team, |g, j| {
                    seg_dist(g.units[j].pos, pos, end) <= 60. + radius(g.units[j].kind)
                }) {
                    self.damage(i, j, d, true);
                }
                self.fx(pos, end, 60., team, 0.35, 1);
            }
            (0, 1) => {
                self.inner.ex[i].haste = 4.;
                self.fx(pos, pos, 60., team, 4., 2);
            }
            (0, 2) | (2, 2) => {
                let to = reach(if h == 0 { 350. } else { 450. })
                    .clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
                self.units[i].pos = to;
                self.fx(pos, to, 40., team, 0.3, 3);
            }
            (0, 3) => {
                let c = reach(1000.);
                let d = 180. + 55. * lvl + 1.5 * ap;
                for j in self.aoe_targets(team, c, 300.) {
                    self.damage(i, j, d, true);
                    self.inner.ex[j].slow = self.inner.ex[j].slow.max(2.5);
                }
                self.fx(pos, c, 300., team, 0.8, 4);
            }
            (1, 0) => {
                let d = 65. + 24. * lvl + 0.9 * ap + 0.4 * atk;
                let mut tot = 0.;
                for j in self.aoe_targets(team, pos, 270.) {
                    tot += self.damage(i, j, d, true);
                }
                let u = &mut self.units[i];
                u.hp = (u.hp + 0.25 * tot).min(u.max_hp);
                self.fx(pos, pos, 270., team, 0.35, 1);
            }
            (1, 1) => {
                let e = &mut self.inner.ex[i];
                e.shield = 100. + 45. * lvl + 1.2 * ap;
                e.shield_t = 4.;
                self.fx(pos, pos, 50., team, 4., 2);
            }
            (1, 2) => {
                let to = reach(450.).clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
                self.units[i].pos = to;
                let d = 50. + 20. * lvl + 0.6 * ap;
                for j in self.aoe_targets(team, to, 170.) {
                    self.damage(i, j, d, true);
                    if !is_struct(self.units[j].kind) {
                        self.inner.ex[j].stun = self.inner.ex[j].stun.max(1.0);
                    }
                }
                self.fx(pos, to, 170., team, 0.4, 3);
            }
            (1, 3) => {
                let d = 170. + 50. * lvl + 1.5 * ap;
                for j in self.aoe_targets(team, pos, 380.) {
                    self.damage(i, j, d, true);
                    if !is_struct(self.units[j].kind) {
                        self.inner.ex[j].stun = self.inner.ex[j].stun.max(1.6);
                    }
                }
                self.fx(pos, pos, 380., team, 0.8, 4);
            }
            (2, 0) => {
                let c = reach(800.);
                let d = 85. + 30. * lvl + 1.1 * ap;
                for j in self.aoe_targets(team, c, 150.) {
                    self.damage(i, j, d, true);
                    self.inner.ex[j].slow = self.inner.ex[j].slow.max(2.);
                }
                self.fx(pos, c, 150., team, 0.4, 1);
            }
            (2, 1) => {
                let heal = 70. + 28. * lvl + ap;
                for j in 0..10 {
                    let u = &mut self.units[j];
                    if u.team == team && u.hp > 0. && u.pos.distance(pos) <= 500. {
                        u.hp = (u.hp + heal).min(u.max_hp);
                        let to = u.pos;
                        self.fx(to, to, 40., team, 0.6, 5);
                    }
                }
                self.fx(pos, pos, 500., team, 0.5, 2);
            }
            (2, 3) => {
                let c = reach(900.);
                let d = 240. + 70. * lvl + 2. * ap;
                self.inner.pending.push(Pending {
                    t: 0.8,
                    src: i,
                    pos: c,
                    r: 320.,
                    dmg: d,
                });
                self.fx(pos, c, 320., team, 0.8, 4);
            }
            _ => return false,
        }
        let cdr = self.cdr(i);
        let u = &mut self.units[i];
        u.mana -= cost;
        u.cd[slot] = cool * cdr;
        u.facing = dir;
        self.inner.casts[i] += 1;
        true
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

    // ---------------------------------------------------------------- combat

    fn record_hit(&mut self, source: &'static str, amount: f32, origin: Vec2) {
        if amount <= 0. {
            return;
        }
        let now = self.time;
        self.inner.hits.retain(|hit| now - hit.time <= 8.);
        self.inner.hits.push(Hit {
            time: now,
            source,
            amount,
            origin,
        });
    }

    /// Apply damage, returns damage actually dealt to health/shield.
    fn damage(&mut self, src: usize, tgt: usize, amt: f32, ability: bool) -> f32 {
        if !self.targetable(tgt, self.units[src].team) {
            return 0.;
        }
        let sk = self.units[src].kind;
        let tk = self.units[tgt].kind;
        let mut a = amt;
        if is_struct(tk) {
            if ability {
                a *= 0.5;
            }
            if is_minion(sk) && self.time > 600. {
                a *= 1. + (self.time - 600.) / 60.;
            }
        }
        if tk == Kind::Hero(1) {
            a *= 0.88;
        }
        if tgt == 0 && self.inner.practice {
            a *= 0.60;
        }
        let dealt = a;
        let e = &mut self.inner.ex[tgt];
        if e.shield > 0. {
            let s = e.shield.min(a);
            e.shield -= s;
            a -= s;
        }
        if tgt == 0 {
            let source = match sk {
                Kind::Hero(h) => HEROES[h],
                Kind::Melee => "Melee minions",
                Kind::Ranged => "Ranged minions",
                Kind::Tower => "Tower",
                Kind::Core => "Core",
            };
            self.record_hit(source, a.min(self.units[0].hp), self.units[src].pos);
        }
        self.units[tgt].hp -= a;
        let now = self.time;
        if src < 10 {
            self.inner.dealt[src] += dealt;
            self.inner.ex[tgt].dmg_by[src] = now;
            if tgt < 10 {
                self.inner.ex[src].hero_aggro = now;
            }
        }
        if self.units[tgt].hp <= 0. {
            self.units[tgt].hp = 0.;
            self.on_death(tgt, src);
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
            self.recompute(i);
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

    fn on_death(&mut self, v: usize, killer: usize) {
        let vp = self.units[v].pos;
        let vt = self.units[v].team;
        let et = 1 - vt;
        self.fx(vp, vp, radius(self.units[v].kind) * 2., vt, 0.8, 6);
        let now = self.time;
        // most recent enemy hero who hurt the victim gets credit if a non-hero lands the blow
        let credit = if killer < 10 && self.units[killer].team == et {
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
        match self.units[v].kind {
            Kind::Hero(_) => {
                let lvl = self.units[v].level;
                let u = &mut self.units[v];
                u.deaths += 1;
                u.respawn = 5. + 1.6 * lvl as f32 + now / 90.;
                self.inner.ex[v].order = Order::Idle;
                self.inner.ex[v].target = None;
                self.inner.ex[v].retreat = false;
                self.score[et] += 1;
                if let Some(k) = credit {
                    self.units[k].kills += 1;
                    self.units[k].gold += 240 + 20 * lvl;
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
                for j in 0..10 {
                    if Some(j) != credit
                        && self.units[j].team == et
                        && self.inner.ex[v].dmg_by[j] > 0.
                        && now - self.inner.ex[v].dmg_by[j] < 10.
                    {
                        self.units[j].gold += 80;
                    }
                }
                self.share_xp(et, vp, 1200., 140. + 45. * lvl as f32);
                self.inner.ex[v].dmg_by = [0.; 10];
            }
            Kind::Melee | Kind::Ranged => {
                if killer < 10 && self.units[killer].team == et {
                    self.units[killer].gold += if self.units[v].kind == Kind::Melee {
                        22
                    } else {
                        32
                    };
                    self.units[killer].cs += 1;
                }
                self.share_xp(et, vp, 1000., 62.);
            }
            Kind::Tower => {
                for j in 0..10 {
                    if self.units[j].team == et {
                        self.units[j].gold += 160;
                    }
                }
                self.share_xp(et, vp, 1400., 220.);
                self.log(format!("{} destroyed a tower", ["Dawn", "Dusk"][et]));
            }
            Kind::Core => {
                self.winner = Some(et);
                self.log(format!("{} wins!", ["Dawn", "Dusk"][et]));
            }
        }
    }

    fn move_to(&mut self, i: usize, p: Vec2, dt: f32) {
        if self.inner.ex[i].stun > 0. {
            return;
        }
        let s = self.speed(i) * dt;
        let u = &mut self.units[i];
        let d = p - u.pos;
        let len = d.length();
        if len < 1e-3 {
            return;
        }
        let n = d / len;
        u.pos += n * len.min(s);
        u.pos = u.pos.clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
        u.facing = n;
    }

    /// Attack if in range; returns false when the target is out of range.
    fn attack(&mut self, i: usize, t: usize) -> bool {
        let r = self.units[i].range + radius(self.units[t].kind) + radius(self.units[i].kind) * 0.5;
        let (a, b) = (self.units[i].pos, self.units[t].pos);
        if a.distance(b) > r {
            return false;
        }
        if self.inner.ex[i].stun > 0. {
            return true;
        }
        self.units[i].facing = (b - a).try_normalize().unwrap_or(vec2(1., 0.));
        if self.inner.ex[i].atk_cd <= 0. {
            self.inner.ex[i].atk_cd = self.period(i);
            let mut d = self.units[i].damage;
            if is_struct(self.units[i].kind) && is_minion(self.units[t].kind) {
                d *= 0.6;
            }
            let team = self.units[i].team;
            if t == 0 && is_struct(self.units[i].kind) {
                self.fx(b, b, 48., team, 0.22, 6);
            } else {
                self.fx(a, b, 0., team, 0.18, 0);
            }
            let dealt = self.damage(i, t, d, false);
            let ls = 0.12 * self.units[i].items[4] as f32;
            if ls > 0. && self.units[i].hp > 0. {
                let u = &mut self.units[i];
                u.hp = (u.hp + dealt * ls).min(u.max_hp);
            }
        }
        true
    }

    fn engage(&mut self, i: usize, t: usize, dt: f32) {
        if !self.attack(i, t) {
            let p = self.units[t].pos;
            self.move_to(i, p, dt);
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
        if self.time >= self.inner.next_wave {
            self.inner.next_wave += WAVE_PERIOD;
            self.spawn_wave();
        }
        self.timers(dt);
        // delayed abilities
        let mut k = 0;
        while k < self.inner.pending.len() {
            self.inner.pending[k].t -= dt;
            if self.inner.pending[k].t <= 0. {
                let p = self.inner.pending.swap_remove(k);
                if self.units[p.src].level > 0 {
                    let team = self.units[p.src].team;
                    for j in self.aoe_targets(team, p.pos, p.r) {
                        self.damage(p.src, j, p.dmg, true);
                    }
                    self.fx(p.pos, p.pos, p.r, team, 0.5, 4);
                }
            } else {
                k += 1;
            }
        }
        // A fixed iteration order gives Dawn first strike on simultaneous attacks.
        // Use the match RNG to settle ties reproducibly on each simulation tick.
        let reverse = self.rand() < 0.5;
        for j in 0..10 {
            let i = if reverse { (j + 5) % 10 } else { j };
            if self.alive(i) && (i != 0 || self.inner.autopilot) {
                self.inner.ex[i].ai_t -= dt;
                if self.inner.ex[i].ai_t <= 0. {
                    self.inner.ex[i].ai_t = 0.25;
                    self.ai(i);
                }
            }
        }
        for j in 0..self.units.len() {
            // Preserve class priority and rotate which side acts first within each class.
            let i = if !reverse {
                j
            } else if j < 10 {
                (j + 5) % 10
            } else if j < FIRST_MINION {
                10 + (j - 10 + 7) % 14
            } else {
                self.units.len() - 1 - (j - FIRST_MINION)
            };
            if !self.alive(i) || self.winner.is_some() {
                continue;
            }
            match self.units[i].kind {
                Kind::Hero(_) => self.act_hero(i, dt),
                Kind::Melee | Kind::Ranged => self.act_minion(i, dt),
                _ => self.act_struct(i, dt),
            }
        }
    }

    fn spawn_wave(&mut self) {
        self.inner.wave += 1;
        let f = 1. + self.time / 540.;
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
                    let i = self.push(team, kind, start + jit);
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
        for i in 0..self.units.len() {
            let e = &mut self.inner.ex[i];
            e.atk_cd -= dt;
            e.retarget -= dt;
            e.stun = (e.stun - dt).max(0.);
            e.slow = (e.slow - dt).max(0.);
            e.haste = (e.haste - dt).max(0.);
            e.shield_t -= dt;
            if e.shield_t <= 0. {
                e.shield = 0.;
            }
            if i >= 10 {
                continue;
            }
            let u = &mut self.units[i];
            for c in &mut u.cd {
                *c = (*c - dt).max(0.);
            }
            if u.hp <= 0. {
                u.respawn -= dt;
                if u.respawn <= 0. {
                    u.respawn = 0.;
                    if i == 0 {
                        self.inner.hits.clear();
                    }
                    u.pos = fountain(u.team);
                    u.hp = u.max_hp;
                    u.mana = u.max_mana;
                    self.inner.ex[i].order = Order::Idle;
                    self.inner.ex[i].target = None;
                }
                continue;
            }
            // passive income
            let before = (now - dt) * 2.5;
            let after = now * 2.5;
            u.gold += (after.floor() - before.floor()).max(0.) as usize;
            let in_fountain = u.pos.distance(fountain(u.team)) <= FOUNTAIN_RADIUS;
            let (hr, mr) = if in_fountain {
                (0.14, 0.14)
            } else {
                (0.006, 0.015)
            };
            u.hp = (u.hp + u.max_hp * hr * dt).min(u.max_hp);
            u.mana = (u.mana + u.max_mana * mr * dt).min(u.max_mana);
            self.give_xp(i, 2.0 * dt);
        }
        // fountains burn intruding enemy heroes
        for i in 0..10 {
            if self.alive(i)
                && self.units[i].pos.distance(fountain(1 - self.units[i].team)) <= FOUNTAIN_RADIUS
            {
                let burn = if i == 0 && self.inner.practice {
                    200.
                } else {
                    400.
                } * dt;
                if i == 0 {
                    self.record_hit("Fountain", burn.min(self.units[0].hp), fountain(1));
                }
                self.units[i].hp -= burn;
                if self.units[i].hp <= 0. {
                    self.units[i].hp = 0.;
                    let c = core_index(1 - self.units[i].team);
                    self.on_death(i, c);
                }
            }
        }
    }

    fn act_hero(&mut self, i: usize, dt: f32) {
        let team = self.units[i].team;
        match self.inner.ex[i].order {
            Order::Move(p) => {
                if self.units[i].pos.distance(p) < 6. {
                    self.inner.ex[i].order = Order::Idle;
                } else {
                    self.move_to(i, p, dt);
                }
            }
            Order::Attack(t, id) => {
                if self.valid((t, id)) && self.targetable(t, team) {
                    self.engage(i, t, dt);
                } else {
                    self.inner.ex[i].order = Order::Idle;
                }
            }
            Order::AttackMove(p) => {
                let keep = self.inner.ex[i].target.filter(|&t| {
                    self.valid(t) && self.targetable(t.0, team) && self.edge(i, t.0) < 650.
                });
                let t = keep.or_else(|| self.nearest(i, 450., |_| true).map(|j| self.tag(j)));
                self.inner.ex[i].target = t;
                if let Some((t, _)) = t {
                    self.engage(i, t, dt);
                } else if self.units[i].pos.distance(p) < 6. {
                    self.inner.ex[i].order = Order::Idle;
                } else {
                    self.move_to(i, p, dt);
                }
            }
            Order::Idle => {
                let r = self.units[i].range + 30.;
                if let Some(t) = self.nearest(i, r, |_| true) {
                    self.attack(i, t);
                }
            }
        }
    }

    fn act_minion(&mut self, i: usize, dt: f32) {
        let team = self.units[i].team;
        if self.inner.ex[i].retarget <= 0. {
            self.inner.ex[i].retarget = 0.3;
            let keep = self.inner.ex[i].target.filter(|&t| {
                self.valid(t) && self.targetable(t.0, team) && self.edge(i, t.0) < 550.
            });
            let t = keep.or_else(|| {
                self.nearest(i, 450., |u| !matches!(u.kind, Kind::Hero(_)))
                    .or_else(|| self.nearest(i, 380., |_| true))
                    .map(|j| self.tag(j))
            });
            self.inner.ex[i].target = t;
        }
        if let Some(t) = self.inner.ex[i].target.filter(|&t| self.valid(t)) {
            self.engage(i, t.0, dt);
            return;
        }
        let lane = self.inner.ex[i].lane;
        let mut wp = self.inner.ex[i].wp;
        let p = lane_pt(team, lane, wp);
        if self.units[i].pos.distance(p) < 40. && wp < 4 {
            wp += 1;
            self.inner.ex[i].wp = wp;
        }
        self.move_to(i, lane_pt(team, lane, wp), dt);
    }

    pub fn structure_lock(&self) -> Option<usize> {
        (STRUCT0..FIRST_MINION).find(|&i| {
            self.units[i].team == 1
                && self.alive(i)
                && self.inner.ex[i].target.is_some_and(|t| t.0 == 0)
        })
    }

    fn act_struct(&mut self, i: usize, _dt: f32) {
        let team = self.units[i].team;
        let range = self.units[i].range;
        let now = self.time;
        if self.inner.ex[i].retarget <= 0. {
            self.inner.ex[i].retarget = 0.25;
            let cur = self.inner.ex[i]
                .target
                .filter(|&t| self.valid(t) && self.edge(i, t.0) <= range);
            // heroes who strike our heroes near the tower draw aggro
            let diver = self.nearest(i, range, |u| {
                matches!(u.kind, Kind::Hero(_)) && u.team != team
            });
            let diver = diver.filter(|&j| {
                self.inner.ex[j].hero_aggro > 0. && now - self.inner.ex[j].hero_aggro < 2.
            });
            let t = diver.map(|j| self.tag(j)).or(cur).or_else(|| {
                self.nearest(i, range, |u| is_minion(u.kind))
                    .or_else(|| self.nearest(i, range, |_| true))
                    .map(|j| self.tag(j))
            });
            // Telegraph the first shot and let a retreat break the lock.
            if t.is_some_and(|tag| tag.0 == 0)
                && self.inner.ex[i].target != t
                && !self.inner.autopilot
            {
                let delay = if self.inner.practice { 1.15 } else { 0.65 };
                self.inner.ex[i].atk_cd = self.inner.ex[i].atk_cd.max(delay);
            }
            self.inner.ex[i].target = t;
        }
        if let Some(t) = self.inner.ex[i].target.filter(|&t| self.valid(t)) {
            if !self.attack(i, t.0) {
                self.inner.ex[i].target = None;
            }
        }
    }

    // ---------------------------------------------------------------- bot AI

    fn push_lane(&self, team: usize) -> usize {
        let et = 1 - team;
        let alive = |l: usize| {
            (0..2)
                .filter(|&t| self.alive(tower_index(et, l, t)))
                .count()
        };
        *[1, 0, 2].iter().min_by_key(|&&l| alive(l)).unwrap()
    }

    fn front_point(&self, i: usize, lane: usize) -> Vec2 {
        let team = self.units[i].team;
        let mut best: Option<(f32, usize)> = None;
        for j in FIRST_MINION..self.units.len() {
            let u = &self.units[j];
            if u.hp <= 0. || u.team != team || self.inner.ex[j].lane != lane {
                continue;
            }
            let wp = self.inner.ex[j].wp;
            let mut rem = u.pos.distance(lane_pt(team, lane, wp));
            for k in wp..4 {
                rem += lane_pt(team, lane, k).distance(lane_pt(team, lane, k + 1));
            }
            if best.map_or(true, |b| rem < b.0) {
                best = Some((rem, j));
            }
        }
        match best {
            Some((_, j)) => {
                let p = self.units[j].pos;
                p + (fountain(team) - p).normalize() * 140.
            }
            None => lane_pt(team, lane, 1).lerp(lane_pt(team, lane, 2), 0.3),
        }
    }

    fn power_near(&self, team: usize, at: Vec2, r: f32) -> f32 {
        (0..10)
            .filter(|&j| {
                self.units[j].team == team && self.alive(j) && self.units[j].pos.distance(at) <= r
            })
            .map(|j| self.units[j].hp * (self.units[j].damage + 12. * self.units[j].level as f32))
            .sum()
    }

    fn under_enemy_tower(&self, team: usize, p: Vec2) -> Option<usize> {
        (STRUCT0..FIRST_MINION).find(|&s| {
            self.units[s].team != team
                && self.alive(s)
                && self.units[s].pos.distance(p) <= self.units[s].range + 30.
        })
    }

    fn ai(&mut self, i: usize) {
        let h = self.hero_kind(i).unwrap();
        let team = self.units[i].team;
        let et = 1 - team;
        let pos = self.units[i].pos;
        let f = fountain(team);
        let hpf = self.units[i].hp / self.units[i].max_hp;
        let mpf = self.units[i].mana / self.units[i].max_mana.max(1.);
        if pos.distance(f) < SHOP_RADIUS {
            self.bot_shop(i);
        }
        let near_enemy_hero = self.nearest(i, 550., |u| matches!(u.kind, Kind::Hero(_)));
        // retreat
        if hpf < 0.28 {
            self.inner.ex[i].retreat = true;
        }
        if self.inner.ex[i].retreat {
            if hpf > 0.9 && mpf > 0.5 {
                self.inner.ex[i].retreat = false;
            } else {
                if near_enemy_hero.is_some() {
                    match h {
                        1 => {
                            self.cast_by(i, 1, pos);
                        }
                        _ => {
                            self.cast_by(i, 2, f);
                        }
                    }
                    if h == 0 {
                        self.cast_by(i, 1, pos);
                    }
                }
                self.inner.ex[i].order = Order::Move(f);
                return;
            }
        }
        // tower danger
        for s in STRUCT0..FIRST_MINION {
            if self.units[s].team == et
                && self.alive(s)
                && self.inner.ex[s].target.map(|t| t.0) == Some(i)
            {
                let push = self.power_near(team, self.units[s].pos, 800.) > 0.
                    && self.units[s].hp < 500.
                    && hpf > 0.5;
                if !push {
                    let away = pos + (f - pos).normalize() * 400.;
                    self.inner.ex[i].order = Order::Move(away);
                    return;
                }
            }
        }
        // fight enemy heroes
        let cand: Vec<usize> = (0..10)
            .filter(|&j| {
                self.units[j].team == et && self.alive(j) && self.units[j].pos.distance(pos) <= 800.
            })
            .collect();
        if !cand.is_empty() {
            let ally = self.power_near(team, pos, 900.) * self.inner.ex[i].aggr;
            let enemy = self.power_near(et, pos, 900.);
            let t = *cand
                .iter()
                .min_by(|&&a, &&b| {
                    (self.units[a].hp / self.units[a].max_hp)
                        .total_cmp(&(self.units[b].hp / self.units[b].max_hp))
                })
                .unwrap();
            let tp = self.units[t].pos;
            let tf = self.units[t].hp / self.units[t].max_hp;
            let tower_risk = self.under_enemy_tower(team, tp).is_some_and(|s| {
                !(FIRST_MINION..self.units.len()).any(|m| {
                    self.units[m].team == team
                        && self.alive(m)
                        && self.units[m].pos.distance(self.units[s].pos) < self.units[s].range
                })
            });
            if ally >= enemy && (!tower_risk || tf < 0.2) {
                self.ai_spells(i, t);
                self.inner.ex[i].order = Order::Attack(t, self.units[t].id);
                return;
            }
            if enemy > ally * 1.3 && near_enemy_hero.is_some() {
                let away = pos + (f - pos).normalize() * 350.;
                self.inner.ex[i].order = Order::Move(away);
                return;
            }
        }
        // farm minions
        let m = (FIRST_MINION..self.units.len())
            .filter(|&j| self.targetable(j, team) && self.units[j].pos.distance(pos) <= 650.)
            .min_by(|&a, &b| self.units[a].hp.total_cmp(&self.units[b].hp));
        if let Some(m) = m {
            let mp = self.units[m].pos;
            if mpf > 0.65 && self.aoe_targets(team, mp, 200.).len() >= 3 {
                let slot = 0;
                if h == 1 {
                    if mp.distance(pos) < 250. {
                        self.cast_by(i, slot, mp);
                    }
                } else {
                    self.cast_by(i, slot, mp);
                }
            }
            self.inner.ex[i].order = Order::Attack(m, self.units[m].id);
            return;
        }
        // siege structures
        let s =
            (STRUCT0..FIRST_MINION).find(|&s| self.targetable(s, team) && self.edge(i, s) < 750.);
        if let Some(s) = s {
            let tank = self.inner.ex[s].target.is_some_and(|t| t.0 >= FIRST_MINION);
            let allies = (0..10)
                .filter(|&j| {
                    self.units[j].team == team
                        && self.alive(j)
                        && self.units[j].pos.distance(pos) < 700.
                })
                .count();
            if tank || (allies >= 3 && hpf > 0.6) {
                self.inner.ex[i].order = Order::Attack(s, self.units[s].id);
                return;
            }
        }
        // defend base: enemies near our core
        let core = core_index(team);
        let threat = (FIRST_MINION..self.units.len()).find(|&j| {
            self.units[j].team == et
                && self.alive(j)
                && self.units[j].pos.distance(self.units[core].pos) < 1100.
        });
        let lane = if self.time > GROUP_TIME {
            self.push_lane(team)
        } else {
            self.inner.ex[i].lane
        };
        let goal = match threat {
            Some(j) if self.time > 240. => self.units[j].pos,
            _ => self.front_point(i, lane),
        };
        self.inner.ex[i].order = Order::AttackMove(goal);
    }

    fn ai_spells(&mut self, i: usize, t: usize) {
        let h = self.hero_kind(i).unwrap();
        let pos = self.units[i].pos;
        let tp = self.units[t].pos;
        let d = pos.distance(tp);
        let team = self.units[i].team;
        let hpf = self.units[i].hp / self.units[i].max_hp;
        let clustered = self
            .aoe_targets(team, tp, 300.)
            .iter()
            .filter(|&&j| j < 10)
            .count();
        match h {
            0 => {
                if d < 850. {
                    self.cast_by(i, 0, tp);
                }
                if d < 600. {
                    self.cast_by(i, 1, tp);
                }
                if d < 950. && (clustered >= 2 || self.units[t].hp < 350.) {
                    self.cast_by(i, 3, tp);
                }
            }
            1 => {
                if d > 200. && d < 450. {
                    self.cast_by(i, 2, tp);
                }
                if d < 250. {
                    self.cast_by(i, 0, tp);
                }
                let around = self
                    .aoe_targets(team, pos, 360.)
                    .iter()
                    .filter(|&&j| j < 10)
                    .count();
                if around >= 2 || (d < 300. && self.units[t].hp < 400.) {
                    self.cast_by(i, 3, tp);
                }
                if hpf < 0.75 {
                    self.cast_by(i, 1, pos);
                }
            }
            _ => {
                if d < 800. {
                    self.cast_by(i, 0, tp);
                }
                let hurt = (0..10).any(|j| {
                    self.units[j].team == team
                        && self.alive(j)
                        && self.units[j].pos.distance(pos) < 480.
                        && self.units[j].hp < 0.6 * self.units[j].max_hp
                });
                if hurt {
                    self.cast_by(i, 1, pos);
                }
                if d < 900. && (clustered >= 2 || self.units[t].hp < 450.) {
                    self.cast_by(i, 3, tp);
                }
            }
        }
    }

    fn bot_shop(&mut self, i: usize) {
        const PLAN: [[usize; 6]; 3] = [[0, 3, 4, 0, 1, 0], [1, 3, 0, 1, 4, 0], [5, 3, 2, 5, 1, 5]];
        let h = self.hero_kind(i).unwrap();
        let n = self.units[i].items.iter().sum::<usize>();
        if n < MAX_ITEMS {
            self.buy_by(i, PLAN[h][n]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(hero: usize, seed: u64, limit: f32) -> Game {
        let mut g = Game::with_seed(hero, seed);
        g.inner.autopilot = true;
        while g.winner.is_none() && g.time < limit {
            g.step(0.1);
        }
        g
    }

    fn summary(g: &Game) -> String {
        let towers: Vec<usize> = (0..2)
            .map(|t| {
                (0..6)
                    .filter(|&k| g.units[STRUCT0 + t * 7 + k].hp > 0.)
                    .count()
            })
            .collect();
        format!(
            "t={:.0}s winner={:?} score={:?} towers_left={:?} lvls={:?}",
            g.time,
            g.winner,
            g.score,
            towers,
            g.units[..10].iter().map(|u| u.level).collect::<Vec<_>>()
        )
    }

    #[test]
    fn matches_complete_in_target_window() {
        for seed in 1..=4u64 {
            let g = run(seed as usize % 3, seed * 7717, 900.);
            println!("{}", summary(&g));
            assert!(g.winner.is_some(), "no winner: {}", summary(&g));
            assert!(
                g.time > 330. && g.time < 840.,
                "length out of range: {}",
                summary(&g)
            );
            assert!(g.score[0] + g.score[1] > 0, "no hero kills");
            assert!(
                g.units[..10].iter().all(|u| u.level >= 6),
                "heroes underleveled"
            );
            assert!(
                g.units[..10]
                    .iter()
                    .any(|u| u.items.iter().sum::<usize>() >= 2),
                "no shopping"
            );
        }
    }

    #[test]
    fn balance_both_teams_can_win() {
        let mut wins = [0; 2];
        let mut dealt = [0f32; 3];
        let mut total = 0.;
        for seed in 10..18u64 {
            let g = run(seed as usize % 3, seed * 104729 + 3, 900.);
            println!("{}", summary(&g));
            if let Some(w) = g.winner {
                wins[w] += 1;
            }
            total += g.time;
            for i in 0..10 {
                if let Kind::Hero(h) = g.units[i].kind {
                    dealt[h] += g.inner.dealt[i];
                }
                assert!(g.inner.casts[i] > 0, "hero {i} never cast");
            }
        }
        println!(
            "wins={wins:?} avg_len={:.0}s dealt_by_archetype={dealt:?}",
            total / 8.
        );
        assert!(wins[0] >= 1 && wins[1] >= 1, "one-sided: {wins:?}");
        let avg = total / 8.;
        assert!((360. ..=720.).contains(&avg), "avg length {avg}");
        let (mn, mx) = (
            dealt.iter().cloned().fold(f32::MAX, f32::min),
            dealt.iter().cloned().fold(0., f32::max),
        );
        assert!(mx < mn * 2.5, "archetype damage imbalance {dealt:?}");
    }

    #[test]
    fn escape_cancels_chase_and_ground_clicks_are_precise() {
        let (mut g, j) = duel(0);
        let p = g.units[j].pos;
        g.order(p + vec2(55., 0.), false);
        assert!(matches!(g.inner.ex[0].order, Order::Move(_)));
        g.order(p, false);
        assert!(matches!(g.inner.ex[0].order, Order::Attack(..)));
        assert!(g.cast(2, BASES[0]));
        assert_eq!(g.inner.ex[0].order, Order::Idle);
    }
    #[test]
    fn tower_warns_before_damage_and_practice_records_actual_loss() {
        let mut g = Game::new(0);
        let tower = tower_index(1, 1, 0);
        g.units[0].pos = g.units[tower].pos + vec2(-400., 0.);
        g.inner.practice = true;
        let hp = g.units[0].hp;
        g.act_struct(tower, 0.03);
        assert_eq!(g.structure_lock(), Some(tower));
        assert_eq!(g.units[0].hp, hp);
        g.inner.ex[tower].atk_cd = 0.;
        g.act_struct(tower, 0.03);
        assert_eq!(g.inner.hits[0].source, "Tower");
        assert!((hp - g.units[0].hp - 90.).abs() < 0.01);
    }

    fn duel(hero: usize) -> (Game, usize) {
        let mut g = Game::with_seed(hero, 5);
        let p = vec2(1600., 1600.);
        g.units[0].pos = p;
        g.units[0].level = 6;
        g.recompute(0);
        g.units[0].hp = g.units[0].max_hp;
        g.units[0].mana = 10_000.;
        let e = 5;
        g.units[e].pos = p + vec2(200., 0.);
        (g, e)
    }

    #[test]
    fn all_abilities_work() {
        for hero in 0..3 {
            for slot in 0..4 {
                let (mut g, e) = duel(hero);
                let ehp = g.units[e].hp;
                let mana = g.units[0].mana;
                let p0 = g.units[0].pos;
                g.units[0].hp -= 300.;
                let hp0 = g.units[0].hp;
                let tp = g.units[e].pos;
                assert!(g.cast(slot, tp), "hero {hero} slot {slot} failed");
                assert!(g.units[0].mana < mana && g.units[0].cd[slot] > 0.);
                assert!(!g.cast(slot, tp), "cooldown not enforced");
                for _ in 0..12 {
                    g.step(0.1);
                }
                let moved = g.units[0].pos.distance(p0) > 100.;
                let effect = g.units[e].hp < ehp
                    || g.inner.ex[0].haste > 0.
                    || g.inner.ex[0].shield > 0.
                    || g.units[0].hp > hp0 + 50.
                    || moved;
                assert!(effect, "hero {hero} slot {slot} had no effect");
            }
            // R is locked before level 6
            let mut g = Game::with_seed(hero, 1);
            g.units[0].mana = 1000.;
            assert!(!g.cast(3, vec2(500., 500.)));
        }
    }

    #[test]
    fn shop_orders_and_structures() {
        let mut g = Game::new(0);
        g.units[0].gold = 1000;
        assert!(g.buy(0));
        assert_eq!(g.units[0].items[0], 1);
        assert_eq!(g.units[0].gold, 600);
        g.units[0].pos = vec2(1600., 1600.);
        assert!(!g.buy(1), "bought away from shop");
        // inner tower and core invulnerable at start
        assert!(g.invulnerable(tower_index(1, 1, 1)) && g.invulnerable(core_index(1)));
        assert!(!g.invulnerable(tower_index(1, 1, 0)));
        // clicking an enemy issues an attack order
        g.units[5].pos = vec2(1700., 1600.);
        g.order(vec2(1705., 1600.), false);
        assert!(matches!(g.inner.ex[0].order, Order::Attack(5, _)));
        g.order(vec2(900., 900.), false);
        assert!(matches!(g.inner.ex[0].order, Order::Move(_)));
        g.stop();
        assert_eq!(g.inner.ex[0].order, Order::Idle);
        // minions spawn and march
        for _ in 0..100 {
            g.step(0.1);
        }
        assert!(g.units.len() > FIRST_MINION);
    }

    #[test]
    fn hero_death_and_respawn() {
        let (mut g, e) = duel(0);
        g.units[e].hp = 1.;
        g.units[0].pos = g.units[e].pos - vec2(300., 0.);
        g.order(g.units[e].pos, false);
        for _ in 0..10 {
            g.step(0.1);
        }
        assert!(g.units[e].hp <= 0.);
        assert_eq!(g.units[0].kills, 1);
        assert_eq!(g.score[0], 1);
        assert!(g.units[e].respawn > 0.);
        for _ in 0..400 {
            g.step(0.1);
        }
        assert!(g.units[e].hp > 0.);
    }
}
