// Bot AI: lane assignment, laning, rotations and shopping.
// Included into sim.rs at module scope.

/// Seconds of disciplined laning before bots switch to the looser mid-game logic.
const LANING_END: f32 = 300.;

/// How bots use an ability (see `ai_spells`, `ai_escape`, `ai_support`).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Ai {
    /// Damage aimed at the target (unit or small area) within range.
    Nuke(f32),
    /// Skillshot line within range: fights, harass and creep lines.
    Line(f32),
    /// Stun, root or silence on the target within range.
    Disable(f32),
    /// Area at a point within range (.0) of radius (.1).
    Area(f32, f32),
    /// Area around the caster of this radius.
    Around(f32),
    /// Spin around the caster (no attacks meanwhile): worth it on two heroes,
    /// or when attack-speed buffs are down.
    Spin(f32),
    /// Fight buff once the target is within range.
    Buff(f32),
    /// Speed buff: fights and escapes.
    Haste,
    /// Defensive buff (shield, armour): fights while hurt, and escapes.
    Guard,
    /// Heal allied heroes within this radius.
    Heal(f32),
    /// Dash or blink of this length: run down a fleeing kill or escape.
    Dash(f32),
    /// Leap to a point within range that hurts or stuns where it lands.
    Leap(f32),
    /// Blink onto an enemy within range.
    Jump(f32),
    /// Invisibility: escape, or close in for an ambush.
    Vanish,
    /// Summon a guardian.
    Summon,
    /// Mark a hero within range.
    Mark(f32),
    /// Channel on an area within range (.0) of radius (.1).
    Channel(f32, f32),
    /// Strike an area of radius (.1) anywhere within (.0).
    Artillery(f32, f32),
    /// Cone of this length in front of the caster (knocks back).
    Cone(f32),
}
use Ai::*;

/// Bot usage of each hero's Q W E R, in `HEROES` order.
const BOT_USE: [[Ai; 4]; 10] = [
    [Line(850.), Haste, Dash(400.), Channel(1000., 300.)],
    [Around(270.), Guard, Leap(450.), Around(380.)],
    [Area(800., 150.), Heal(500.), Dash(500.), Area(900., 320.)],
    [Disable(700.), Guard, Around(300.), Area(800., 400.)],
    [Jump(700.), Vanish, Buff(400.), Mark(600.)],
    [Area(900., 220.), Area(700., 250.), Dash(400.), Around(450.)],
    [Disable(650.), Heal(450.), Summon, Around(600.)],
    [Spin(250.), Buff(400.), Leap(550.), Buff(500.)],
    [Nuke(700.), Disable(600.), Area(750., 300.), Around(500.)],
    [
        Cone(500.),
        Area(750., 220.),
        Dash(500.),
        Artillery(2500., 300.),
    ],
];

/// Skill build per hero: the slot to raise with each point (ultimates are
/// always taken first when available).
const BUILD: [[usize; 15]; 10] = [
    [0, 2, 0, 1, 0, 3, 0, 1, 1, 1, 3, 2, 2, 2, 3],
    [0, 2, 0, 1, 0, 3, 0, 2, 2, 2, 3, 1, 1, 1, 3],
    [0, 1, 0, 2, 0, 3, 0, 1, 1, 1, 3, 2, 2, 2, 3],
    [0, 2, 2, 1, 2, 3, 2, 0, 0, 0, 3, 1, 1, 1, 3],
    [0, 2, 0, 1, 0, 3, 0, 2, 2, 2, 3, 1, 1, 1, 3],
    [0, 1, 0, 1, 0, 3, 0, 1, 1, 2, 3, 2, 2, 2, 3],
    [0, 1, 0, 1, 0, 3, 0, 1, 1, 2, 3, 2, 2, 2, 3],
    [0, 1, 0, 2, 0, 3, 0, 1, 1, 1, 3, 2, 2, 2, 3],
    [0, 1, 0, 2, 0, 3, 0, 2, 2, 2, 3, 1, 1, 1, 3],
    [0, 1, 0, 1, 0, 3, 0, 1, 1, 2, 3, 2, 2, 2, 3],
];

/// Shop plan per hero (indices into `SHOP`, bought in order).
const PLAN: [[usize; 6]; 10] = [
    [0, 3, 4, 0, 1, 0],
    [1, 3, 0, 1, 4, 0],
    [5, 3, 2, 5, 1, 5],
    [1, 3, 2, 1, 5, 1],
    [0, 3, 0, 4, 0, 1],
    [5, 3, 5, 2, 5, 1],
    [2, 3, 5, 1, 2, 5],
    [0, 3, 4, 0, 0, 1],
    [5, 3, 2, 1, 5, 5],
    [0, 3, 5, 0, 1, 5],
];

/// Upgrades each hero works towards once its opening plan is bought, in order
/// (indices into `SHOP`). Opening items that no upgrade here needs are the first
/// to be sold when the slots run out.
const WANT: [[usize; 6]; 10] = [
    [10, 6, 9, 6, 10, 7],
    [9, 7, 10, 6, 7, 10],
    [11, 8, 7, 11, 8, 7],
    [9, 7, 8, 7, 11, 6],
    [10, 6, 9, 6, 7, 10],
    [11, 8, 7, 11, 8, 7],
    [8, 9, 8, 7, 11, 11],
    [10, 6, 9, 7, 6, 10],
    [11, 8, 7, 11, 8, 7],
    [11, 6, 9, 7, 11, 6],
];

impl Game {
    fn push_lane(&self, team: usize) -> usize {
        let et = 1 - team;
        let alive = |l: usize| {
            (0..2)
                .filter(|&t| self.alive(tower_index(et, l, t)))
                .count()
        };
        *[1, 0, 2].iter().min_by_key(|&&l| alive(l)).unwrap()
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

    /// Polyline parameter (distance along the lane from `team`'s base) of the point
    /// on `lane` closest to `p`, and how far `p` is from the lane.
    fn lane_project(team: usize, lane: usize, p: Vec2) -> (f32, f32) {
        let mut acc = 0.;
        let mut best = (0., f32::MAX);
        for k in 0..4 {
            let (a, b) = (lane_pt(team, lane, k), lane_pt(team, lane, k + 1));
            let ab = b - a;
            let len = ab.length().max(1e-3);
            let t = ((p - a).dot(ab) / (len * len)).clamp(0., 1.);
            let d = p.distance(a + ab * t);
            if d < best.1 {
                best = (acc + t * len, d);
            }
            acc += len;
        }
        best
    }

    /// Lane whose polyline passes closest to `p`.
    fn nearest_lane(team: usize, p: Vec2) -> usize {
        (0..3)
            .min_by(|&a, &b| {
                Self::lane_project(team, a, p)
                    .1
                    .total_cmp(&Self::lane_project(team, b, p).1)
            })
            .unwrap()
    }

    /// Next point to walk to so that travel towards `goal` follows the lane
    /// waypoints instead of cutting straight through the forest.
    fn route(&self, i: usize, goal: Vec2) -> Vec2 {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let lane = Self::nearest_lane(team, goal);
        let (sg, dg) = Self::lane_project(team, lane, goal);
        let (sm, dm) = Self::lane_project(team, lane, pos);
        if dg > 320. || dm > 320. {
            // Off-lane goal (fountain, river fight) or we are elsewhere: go direct.
            return goal;
        }
        let mut acc = 0.;
        let mut verts = [0f32; 5];
        for k in 1..5 {
            acc += lane_pt(team, lane, k - 1).distance(lane_pt(team, lane, k));
            verts[k] = acc;
        }
        let pick = |k: usize| lane_pt(team, lane, k);
        if sg > sm {
            if let Some(k) = (1..4).find(|&k| verts[k] > sm + 40. && verts[k] < sg - 40.) {
                return pick(k);
            }
        } else if let Some(k) = (1..4)
            .rev()
            .find(|&k| verts[k] < sm - 40. && verts[k] > sg + 40.)
        {
            return pick(k);
        }
        goal
    }

    fn is_ranged_hero(&self, i: usize) -> bool {
        self.units[i].range > 300.
    }

    /// Where a bot stands while laning: behind its own wave front, spaced by
    /// attack range, with a lateral offset so lane partners never stack.
    fn lane_anchor(&self, i: usize, lane: usize) -> Vec2 {
        let team = self.units[i].team;
        let mut best: Option<(f32, usize)> = None;
        for j in FIRST_MINION..self.units.len() {
            let u = &self.units[j];
            if u.hp <= 0.
                || u.team != team
                || self.inner.ex[j].lane != lane
                || self.inner.ex[j].owner.is_some()
            {
                continue;
            }
            let s = Self::lane_project(team, lane, u.pos).0;
            if best.map_or(true, |b| s > b.0) {
                best = Some((s, j));
            }
        }
        let (front, s) = match best {
            Some((s, j)) => (self.units[j].pos, s),
            None => {
                let p = lane_pt(team, lane, 1).lerp(lane_pt(team, lane, 2), 0.15);
                (p, Self::lane_project(team, lane, p).0)
            }
        };
        // lane direction at the front (towards the enemy base)
        let ahead = self.lane_point_at(team, lane, s + 60.);
        let behind = self.lane_point_at(team, lane, (s - 60.).max(0.));
        let dir = (ahead - behind)
            .try_normalize()
            .unwrap_or(vec2(1., -1.).normalize());
        // Dusk's lanes are Dawn's mirrored across the diagonal, so mirror the
        // sideways offset too: each side's laners then stand the same way round.
        let side = vec2(-dir.y, dir.x) * if team == 0 { 1. } else { -1. };
        if !self.laning() {
            // mid/late game: march with the wave, as before
            return front - dir * 140. + side * 0.5 * [0., 95., -95., 95., -95.][i % 5];
        }
        let back = if self.is_ranged_hero(i) {
            0.6 * self.units[i].range + 90.
        } else {
            150.
        };
        let lateral = [0., 95., -95., 95., -95.][i % 5];
        let mut p = front - dir * back + side * lateral;
        // never stand inside an enemy tower's reach unless allied minions tank it
        for _ in 0..12 {
            match self.under_enemy_tower(team, p) {
                Some(s) if !self.tower_tanked(s, team) => p -= dir * 80.,
                _ => break,
            }
        }
        p
    }

    fn lane_point_at(&self, team: usize, lane: usize, mut s: f32) -> Vec2 {
        for k in 0..4 {
            let (a, b) = (lane_pt(team, lane, k), lane_pt(team, lane, k + 1));
            let len = a.distance(b);
            if s <= len || k == 3 {
                return a.lerp(b, (s / len.max(1e-3)).clamp(0., 1.));
            }
            s -= len;
        }
        lane_pt(team, lane, 4)
    }

    /// True when at least two of `team`'s minions are inside tower `s`'s range.
    fn tower_tanked(&self, s: usize, team: usize) -> bool {
        self.tanks(s, team) >= 2
    }

    /// `team`'s minions inside tower `s`'s range.
    fn tanks(&self, s: usize, team: usize) -> usize {
        (FIRST_MINION..self.units.len())
            .filter(|&m| {
                self.units[m].team == team
                    && self.alive(m)
                    && self.units[m].pos.distance(self.units[s].pos) < self.units[s].range - 40.
            })
            .count()
    }

    fn laning(&self) -> bool {
        self.time < LANING_END
    }

    fn ai(&mut self, i: usize) {
        let team = self.units[i].team;
        let et = 1 - team;
        let pos = self.units[i].pos;
        let f = fountain(team);
        let hpf = self.units[i].hp / self.units[i].max_hp;
        let mpf = self.units[i].mana / self.units[i].max_mana.max(1.);
        let early = self.laning();
        self.bot_learn(i);
        if pos.distance(f) < SHOP_RADIUS {
            self.bot_shop(i);
        }
        // a cast point or a channel holds the bot: it never cuts its own spell short
        if self.inner.ex[i].channel > 0. || self.inner.ex[i].casting.is_some() {
            return;
        }
        self.ai_support(i);
        let near_enemy_hero = self.nearest(i, 550., |u| matches!(u.kind, Kind::Hero(_)));
        // retreat when low, or earlier when nearby enemy heroes could burst us
        if hpf < if early { 0.35 } else { 0.28 }
            || (hpf < 0.5 && self.units[i].hp < 0.8 * self.burst_near(i, 800.))
        {
            self.inner.ex[i].retreat = true;
        }
        if self.inner.ex[i].retreat {
            if hpf > 0.9 && mpf > 0.5 {
                self.inner.ex[i].retreat = false;
            } else {
                let chaser = self.nearest(i, 700., |u| matches!(u.kind, Kind::Hero(_)));
                if let Some(c) = chaser {
                    self.ai_escape(i, c);
                }
                let step = self.route(i, f);
                self.inner.ex[i].order = Order::Move(step);
                return;
            }
        }
        // tower danger
        for s in STRUCT0..FIRST_MINION {
            if self.units[s].team == et
                && self.alive(s)
                && self.inner.ex[s].target.map(|t| t.0) == Some(i)
            {
                let push = !early
                    && self.power_near(team, self.units[s].pos, 800.) > 0.
                    && self.units[s].hp < 500.
                    && hpf > 0.5;
                if !push {
                    let away = pos + (f - pos).normalize() * 400.;
                    self.inner.ex[i].order = Order::Move(away);
                    return;
                }
            }
        }
        // finish an attack windup instead of thrashing between targets
        if self.inner.ex[i]
            .swing
            .is_some_and(|s| !s.released && self.valid(s.tgt))
        {
            return;
        }
        let lane = if self.time > GROUP_TIME {
            self.push_lane(team)
        } else {
            self.inner.ex[i].lane
        };
        let anchor = self.lane_anchor(i, lane);
        let range = self.units[i].range;
        // fight enemy heroes, on a leash around our post
        let leash = if early { 520. } else { 950. };
        let reach = if early { range + 200. } else { 800. };
        let cand: Vec<usize> = (0..10)
            .filter(|&j| {
                self.units[j].team == et
                    && self.alive(j)
                    && !self.hidden(j, team)
                    && self.units[j].pos.distance(pos) <= reach
                    && self.units[j].pos.distance(anchor) <= leash
            })
            .collect();
        if !cand.is_empty() {
            let ally = self.power_near(team, pos, 900.) * self.inner.ex[i].aggr;
            let enemy = self.power_near(et, pos, 900.);
            // focus the weakest hero we can actually reach: melee heroes weigh
            // distance heavily rather than running through a whole team
            let falloff = if self.is_ranged_hero(i) { 1500. } else { 450. };
            let score = |j: usize| {
                self.units[j].hp / self.units[j].max_hp + self.units[j].pos.distance(pos) / falloff
            };
            let t = *cand
                .iter()
                .min_by(|&&a, &&b| score(a).total_cmp(&score(b)))
                .unwrap();
            let tp = self.units[t].pos;
            let tf = self.units[t].hp / self.units[t].max_hp;
            let d = pos.distance(tp);
            // Creeps tanking a tower do not help once we hit its heroes: the
            // tower switches to whoever attacks an allied hero in its range.
            let tower_risk = self.under_enemy_tower(team, tp).is_some_and(|s| {
                early
                    || !(FIRST_MINION..self.units.len()).any(|m| {
                        self.units[m].team == team
                            && self.alive(m)
                            && self.units[m].pos.distance(self.units[s].pos) < self.units[s].range
                    })
            });
            let dive_ok = !early && tf < 0.2;
            // attacking a hero from inside an enemy tower's reach draws its fire;
            // later on, a won fight may still be taken there
            let exposed = early && self.under_enemy_tower(team, pos).is_some();
            // a ready stun, root, blink or leap runs down a weakened hero
            let catch = tf < 0.3 && hpf > 0.4 && ally >= 0.8 * enemy && self.can_catch(i, d);
            let commit = if early {
                // all-in only on a clearly won trade
                (ally >= enemy * 1.25 && tf < 0.45) || (tf < 0.2 && hpf > 0.5) || catch
            } else {
                ally >= enemy || catch
            };
            if commit && ((!tower_risk && !exposed) || dive_ok) {
                self.ai_spells(i, t);
                if self.inner.ex[i].channel <= 0. {
                    self.inner.ex[i].order = Order::Attack(t, self.units[t].id);
                }
                return;
            }
            // outnumbered, or too hurt to trade while laning: give ground
            if near_enemy_hero.is_some() && (enemy > ally * 1.3 || (early && hpf < 0.55)) {
                let away = pos + (f - pos).normalize() * 350.;
                self.inner.ex[i].order = Order::Move(away);
                return;
            }
            // early harass: short, staggered poke windows, then step back; never
            // under a tower or next to a big enemy wave that would turn on us
            if early && !tower_risk && !exposed && hpf > 0.5 && self.enemy_creeps_near(i) < 3 {
                let phase = (self.time + 1.3 * (i % 5) as f32) % 6.;
                if phase < 1.0 && d < range + 90. {
                    if mpf > 0.7 && self.harass_reach(i, d) {
                        self.cast_by(i, 0, tp);
                    }
                    self.inner.ex[i].order = Order::Attack(t, self.units[t].id);
                    return;
                }
            }
        }
        // creeps chasing us: step back along the lane until they lose interest
        if self.creep_aggro(i) >= 2 && (early || hpf < 0.5) {
            let (s, _) = Self::lane_project(team, lane, pos);
            let back = self.lane_point_at(team, lane, (s - 300.).max(0.));
            self.inner.ex[i].order = Order::Move(back);
            return;
        }
        // farm: last hits and denies (laning), or push the wave (later)
        let contested = early
            && self
                .nearest(i, 900., |u| matches!(u.kind, Kind::Hero(_)))
                .is_some();
        if let Some(o) = self.farm_order(i, early) {
            if let Order::Attack(m, _) = o {
                let mp = self.units[m].pos;
                let enemy = self.units[m].team != team;
                if enemy && !contested && mpf > 0.65 && self.aoe_targets(team, mp, 200.).len() >= 3
                {
                    self.ai_farm_spell(i, mp);
                }
            }
            self.inner.ex[i].order = o;
            return;
        }
        // siege structures
        let s =
            (STRUCT0..FIRST_MINION).find(|&s| self.targetable(s, team) && self.edge(i, s) < 750.);
        if let Some(s) = s {
            let tank = self.inner.ex[s].target.is_some_and(|t| t.0 >= FIRST_MINION)
                && (!early || self.tanks(s, team) >= 3);
            let allies = (0..10)
                .filter(|&j| {
                    self.units[j].team == team
                        && self.alive(j)
                        && self.units[j].pos.distance(pos) < 700.
                })
                .count();
            if tank || (!early && allies >= 3 && hpf > 0.6) {
                if !early && mpf > 0.5 {
                    // a guardian soaks tower shots
                    if let Some(slot) = (0..3).find(|&k| self.bot_use(i, k) == Summon) {
                        let sp = self.units[s].pos;
                        self.cast_by(i, slot, sp);
                    }
                }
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
        let goal = match threat {
            Some(j) if self.time > 240. => self.units[j].pos,
            _ => anchor,
        };
        let step = self.route(i, goal);
        self.inner.ex[i].order = if early {
            // hold the post behind the wave rather than auto-pushing into the enemy
            Order::Move(step)
        } else {
            Order::AttackMove(step)
        };
    }

    /// Rough damage the visible enemy heroes within `r` of `i` can deal in a
    /// couple of seconds (two attacks each plus their spells).
    fn burst_near(&self, i: usize, r: f32) -> f32 {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        (0..10)
            .filter(|&j| {
                self.units[j].team != team
                    && self.alive(j)
                    && !self.hidden(j, team)
                    && self.units[j].pos.distance(pos) <= r
            })
            .map(|j| 2. * self.attack_damage(j) + 40. * self.units[j].level as f32)
            .sum()
    }

    fn bot_use(&self, i: usize, slot: usize) -> Ai {
        BOT_USE[self.hero_kind(i).unwrap_or(0) % BOT_USE.len()][slot]
    }

    /// Ability `slot` of `i` could be cast right now (learned, cooled down, mana).
    fn ready(&self, i: usize, slot: usize) -> bool {
        let h = self.hero_kind(i).unwrap_or(0);
        let u = &self.units[i];
        self.rank(i, slot) > 0 && u.cd[slot] <= 0. && u.mana >= SPELLS[h][slot].2
    }

    /// A ready ability can stop or reach a hero `d` away.
    fn can_catch(&self, i: usize, d: f32) -> bool {
        (0..4).any(|k| {
            self.ready(i, k)
                && match self.bot_use(i, k) {
                    Disable(r) | Jump(r) | Leap(r) | Mark(r) => d < r,
                    Area(r, _) if k == 3 => d < r,
                    Dash(len) => d < len + self.units[i].range - 60.,
                    _ => false,
                }
        })
    }

    /// The Q can poke a hero `d` away during lane harass.
    fn harass_reach(&self, i: usize, d: f32) -> bool {
        match self.bot_use(i, 0) {
            Nuke(r) | Line(r) | Area(r, _) => d < r,
            Cone(len) => d < 0.8 * len,
            _ => false,
        }
    }

    /// Enemy heroes (visible to `team`) within `r` of `c`.
    fn heroes_near(&self, team: usize, c: Vec2, r: f32) -> usize {
        (0..10)
            .filter(|&j| {
                self.units[j].team != team
                    && self.alive(j)
                    && !self.hidden(j, team)
                    && self.units[j].pos.distance(c) <= r
            })
            .count()
    }

    /// Fight spells against hero `t`: disables, nukes, buffs and, when a clump
    /// or a kill is on offer, the ultimate.
    fn ai_spells(&mut self, i: usize, t: usize) {
        let pos = self.units[i].pos;
        let tp = self.units[t].pos;
        let d = pos.distance(tp);
        let team = self.units[i].team;
        let hpf = self.units[i].hp / self.units[i].max_hp;
        let tf = self.units[t].hp / self.units[t].max_hp;
        let clustered = self.heroes_near(team, tp, 300.);
        let around = self.heroes_near(team, pos, 400.);
        let range = self.units[i].range;
        for slot in [3, 0, 1, 2] {
            if !self.ready(i, slot) || !self.alive(t) {
                continue;
            }
            let ult = slot == 3;
            let worth = !ult || clustered >= 2 || tf < 0.55 || hpf < 0.4;
            let e = &self.inner.ex[t];
            let held = e.stun.max(e.root) > 0.6;
            let aim = match self.bot_use(i, slot) {
                Nuke(r) | Line(r) | Jump(r) => (d < r && worth).then_some(tp),
                Disable(r) => (d < r && !held && worth).then_some(tp),
                Area(r, rad) => (d < r + 0.4 * rad && worth && !(ult && held)).then_some(tp),
                Around(rad) => {
                    let n = self.heroes_near(team, pos, 0.9 * rad);
                    (d < 0.85 * rad && (!ult || n >= 2 || tf < 0.5)).then_some(pos)
                }
                Spin(rad) => {
                    let n = self.heroes_near(team, pos, 0.9 * rad);
                    let buffed = self.inner.ex[i].haste > 0.;
                    (d < 0.85 * rad && (n >= 2 || (!buffed && !self.ready(i, 1)))).then_some(pos)
                }
                Buff(r) => (d < r && worth).then_some(tp),
                Haste => (d < 700.).then_some(pos),
                Guard => (hpf < 0.8 || around >= 2).then_some(pos),
                Dash(len) => (tf < 0.35 && hpf > 0.4 && d > range + 60. && d < len + range - 50.)
                    .then_some(tp),
                Leap(r) => (d > 220. && d < r).then_some(tp),
                // close in unseen on a weakened hero; otherwise keep it to escape
                Vanish => (hpf > 0.5 && tf < 0.45 && d > 400. && d < 900.).then_some(pos),
                Summon => (d < 900.).then_some(tp),
                Mark(r) => (d < r && tf > 0.25).then_some(tp),
                Channel(r, _) => (d < r
                    && (clustered >= 2 || tf < 0.5)
                    && hpf > 0.45
                    && self.heroes_near(team, pos, 320.) == 0)
                    .then_some(tp),
                Artillery(r, _) => (d < r && worth).then_some(tp),
                Cone(len) => (d < 0.9 * len).then_some(tp),
                Heal(_) => None,
            };
            if let Some(p) = aim {
                self.cast_by(i, slot, p);
            }
        }
    }

    /// Escape tools while running from `chaser`: dashes home, invisibility,
    /// shields and disables on the chaser.
    fn ai_escape(&mut self, i: usize, chaser: usize) {
        let pos = self.units[i].pos;
        let f = fountain(self.units[i].team);
        let home = |len: f32| pos + (f - pos).normalize_or_zero() * len;
        let cp = self.units[chaser].pos;
        let d = pos.distance(cp);
        for slot in 0..4 {
            if !self.ready(i, slot) {
                continue;
            }
            let aim = match self.bot_use(i, slot) {
                Dash(len) | Leap(len) => Some(home(len)),
                Vanish | Guard | Haste => Some(pos),
                Disable(r) => (d < r).then_some(cp),
                Cone(len) => (d < 0.8 * len).then_some(cp),
                Area(r, _) if slot < 3 => (d < r).then_some(cp),
                Around(rad) => (d < 0.8 * rad).then_some(pos),
                _ => None,
            };
            if let Some(p) = aim {
                self.cast_by(i, slot, p);
            }
        }
    }

    /// Spells that pay off anywhere: heals for hurt allies and long-range
    /// artillery on a clump or a weakened hero.
    fn ai_support(&mut self, i: usize) {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        for slot in 0..4 {
            if !self.ready(i, slot) {
                continue;
            }
            match self.bot_use(i, slot) {
                Heal(r) => {
                    let hurt = (0..10).any(|j| {
                        let u = &self.units[j];
                        u.team == team
                            && u.hp > 0.
                            && u.pos.distance(pos) <= 0.9 * r
                            && u.hp < 0.55 * u.max_hp
                    });
                    if hurt {
                        self.cast_by(i, slot, pos);
                    }
                }
                Artillery(range, rad) => {
                    let shot = (0..10)
                        .filter(|&j| {
                            let u = &self.units[j];
                            u.team != team
                                && u.hp > 0.
                                && !self.hidden(j, team)
                                && u.pos.distance(pos) <= range
                                && u.pos.distance(fountain(u.team)) > FOUNTAIN_RADIUS
                                && (self.heroes_near(team, u.pos, rad) >= 2
                                    || u.hp < 0.4 * u.max_hp)
                        })
                        .max_by(|&a, &b| {
                            let score = |j: usize| {
                                self.heroes_near(team, self.units[j].pos, rad) as f32
                                    - self.units[j].hp / self.units[j].max_hp
                            };
                            score(a).total_cmp(&score(b))
                        });
                    if let Some(j) = shot {
                        let p = self.units[j].pos;
                        self.cast_by(i, slot, p);
                    }
                }
                _ => {}
            }
        }
    }

    /// Clear a creep clump at `mp` with an area spell (or send a guardian in).
    fn ai_farm_spell(&mut self, i: usize, mp: Vec2) {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let d = pos.distance(mp);
        for slot in 0..3 {
            if !self.ready(i, slot) {
                continue;
            }
            let aim = match self.bot_use(i, slot) {
                Area(r, rad) => (d < r && rad >= 150.).then_some(mp),
                Line(r) => (d < r).then_some(mp),
                Cone(len) => (d < 0.8 * len).then_some(mp),
                Around(rad) | Spin(rad) => {
                    (self.aoe_targets(team, pos, 0.9 * rad).len() >= 3).then_some(pos)
                }
                Summon => Some(mp),
                _ => None,
            };
            if let Some(p) = aim {
                if self.cast_by(i, slot, p) {
                    return;
                }
            }
        }
    }

    /// Enemy creeps currently attacking hero `i`.
    fn creep_aggro(&self, i: usize) -> usize {
        let tag = self.tag(i);
        (FIRST_MINION..self.units.len())
            .filter(|&m| {
                self.units[m].team != self.units[i].team
                    && self.alive(m)
                    && self.inner.ex[m].target == Some(tag)
            })
            .count()
    }

    /// Enemy creeps close enough to turn on `i` if it attacks one of their heroes.
    fn enemy_creeps_near(&self, i: usize) -> usize {
        let (team, pos) = (self.units[i].team, self.units[i].pos);
        (FIRST_MINION..self.units.len())
            .filter(|&m| {
                self.units[m].team != team
                    && self.alive(m)
                    && self.units[m].pos.distance(pos) <= CREEP_AGGRO_RANGE
            })
            .count()
    }

    /// Seconds until a basic attack `i` starts now would hurt `j`: walking into
    /// range (or waiting for the attack cooldown), the attack point and the
    /// projectile's flight.
    fn time_to_hit(&self, i: usize, j: usize) -> f32 {
        let d = self.units[i].pos.distance(self.units[j].pos);
        let reach = self.attack_reach(i, j);
        let walk = (d - reach).max(0.) / self.speed(i).max(1.);
        let (point, _) = self.swing_times(i);
        let speed = attack_profile(self.units[i].kind).2;
        let flight = if speed > 0. { d.min(reach) / speed } else { 0. };
        walk.max(self.inner.ex[i].atk_cd.max(0.)) + point + flight
    }

    /// Health `j` should have left after `t` seconds of the projectiles in flight
    /// and the creep and tower attacks aimed at it. Heroes are not predicted.
    pub fn predicted_hp(&self, j: usize, t: f32) -> f32 {
        let tag = self.tag(j);
        let mut hp = self.units[j].hp;
        for p in &self.inner.projectiles {
            if p.tgt == j && p.tgt_id == tag.1 {
                hp -= p.damage;
            }
        }
        for k in STRUCT0..self.units.len() {
            if !self.alive(k) || self.inner.ex[k].target != Some(tag) {
                continue;
            }
            let mut d = self.units[k].damage;
            if is_struct(self.units[k].kind) && is_minion(self.units[j].kind) {
                d *= 0.6;
            }
            hp -= d * t / self.period(k);
        }
        hp
    }

    /// Last hit, deny, or (after laning) push the weakest enemy creep in reach.
    /// While laning, wait in range of a creep that is about to drop instead of
    /// pushing the wave.
    fn farm_order(&self, i: usize, early: bool) -> Option<Order> {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let dmg = self.attack_damage(i);
        let scan = if early {
            self.units[i].range + 260.
        } else {
            650.
        };
        let better = |best: Option<(usize, f32)>, key: f32| best.map_or(true, |b| key < b.1);
        let (mut kill, mut deny, mut soon, mut weakest) = (None, None, None, None);
        for j in STRUCT0..self.units.len() {
            let u = &self.units[j];
            if u.hp <= 0. || u.pos.distance(pos) > scan + radius(u.kind) {
                continue;
            }
            let enemy = u.team != team;
            if is_struct(u.kind) && (enemy || !self.deniable(i, j)) {
                continue;
            }
            if !enemy && self.inner.ex[j].owner.is_some() {
                continue;
            }
            if (enemy && !self.targetable(j, team)) || (!enemy && u.hp >= 0.6 * u.max_hp) {
                continue;
            }
            // While laning, only farm where we would stand outside enemy tower
            // fire, or where enough creeps tank it to survive this last hit.
            let cp = u.pos;
            let reach = self.attack_reach(i, j) - 25.;
            let stand = if pos.distance(cp) <= reach {
                pos
            } else {
                cp + (pos - cp).normalize_or_zero() * reach
            };
            if early
                && self
                    .under_enemy_tower(team, stand)
                    .is_some_and(|s| self.tanks(s, team) < 3)
            {
                continue;
            }
            if self.predicted_hp(j, 0.) <= 0. {
                continue; // already doomed by projectiles in flight
            }
            let t = self.time_to_hit(i, j);
            let hp = self.predicted_hp(j, t);
            if hp <= dmg && (enemy || self.deniable(i, j)) {
                let slot = if enemy { &mut kill } else { &mut deny };
                // towers first, then ranged creeps (more gold), then the weakest
                let key = hp
                    - if is_struct(u.kind) { 1e4 } else { 0. }
                    - if u.kind == Kind::Ranged { 1e3 } else { 0. };
                if better(*slot, key) {
                    *slot = Some((j, key));
                }
            } else if self.predicted_hp(j, t + 2.) <= dmg && better(soon, hp) {
                soon = Some((j, hp));
            }
            if enemy && better(weakest, u.hp) {
                weakest = Some((j, u.hp));
            }
        }
        if let Some((j, _)) = kill.or(deny) {
            return Some(Order::Attack(j, self.units[j].id));
        }
        if !early {
            return weakest.map(|(j, _)| Order::Attack(j, self.units[j].id));
        }
        let (j, _) = soon?;
        let cp = self.units[j].pos;
        let reach = self.attack_reach(i, j) - 25.;
        Some(if pos.distance(cp) > reach {
            Order::Move(cp + (pos - cp).normalize_or_zero() * reach)
        } else {
            Order::Hold
        })
    }

    /// Spend skill points: the ultimate whenever possible, else follow the build.
    fn bot_learn(&mut self, i: usize) {
        let h = self.hero_kind(i).unwrap() % BUILD.len();
        while self.inner.ex[i].points > 0 {
            let spent: usize = self.inner.ex[i].ranks.iter().sum();
            let want = BUILD[h][spent.min(14)];
            if !(self.learn_by(i, 3)
                || self.learn_by(i, want)
                || (0..3).any(|s| self.learn_by(i, s)))
            {
                break;
            }
        }
    }

    /// Shop while in reach: the opening plan first, then the hero's upgrades
    /// (`WANT`), combining held components. With the slots full, sell the cheapest
    /// item no upgrade still needs when that pays for the next upgrade. After 15
    /// minutes keep enough gold to buy back.
    fn bot_shop(&mut self, i: usize) {
        for _ in 0..4 {
            if !self.bot_shop_step(i) {
                break;
            }
        }
    }

    /// One purchase (or a sale and a purchase). False when nothing was bought.
    fn bot_shop_step(&mut self, i: usize) -> bool {
        let h = self.hero_kind(i).unwrap() % PLAN.len();
        let step = self.inner.ex[i].shop_step;
        if step < PLAN[h].len() {
            let k = PLAN[h][step];
            if self.buy_by(i, k) {
                self.inner.ex[i].shop_step += 1;
                return true;
            }
            return false;
        }
        let reserve = if self.time > 900. {
            self.buyback_cost(i)
        } else {
            0
        };
        let gold = self.units[i].gold.saturating_sub(reserve);
        let (target, spare) = self.next_upgrade(i);
        let Some(k) = target else {
            return false;
        };
        let (cost, used) = self.price(i, k);
        let fits = self.held(i) + 1 - used <= MAX_ITEMS;
        if cost <= gold && fits {
            return self.buy_by(i, k);
        }
        // Slots full: trade the cheapest spare item for the upgrade when the sale
        // makes it affordable.
        if !fits {
            if let Some(&w) = spare.iter().min_by_key(|&&w| SHOP[w].2) {
                if SHOP[w].2 < SHOP[k].2 && cost <= gold + Self::sell_value(w) {
                    return self.sell_by(i, w) && self.buy_by(i, k);
                }
            }
            return false;
        }
        // Otherwise pick up a missing component towards it.
        let (parts, _) = Self::recipe(k).unwrap();
        let mut owned = self.units[i].items;
        for c in parts {
            if owned[c] > 0 {
                owned[c] -= 1;
            } else if SHOP[c].2 <= gold {
                return self.buy_by(i, c);
            }
        }
        false
    }

    /// The first upgrade in `WANT` hero `i` does not hold yet, and the held items
    /// that neither that upgrade nor any later one will use (cheapest first to sell).
    fn next_upgrade(&self, i: usize) -> (Option<usize>, Vec<usize>) {
        let h = self.hero_kind(i).unwrap() % WANT.len();
        let mut free = self.units[i].items;
        let mut target = None;
        let mut later: Vec<usize> = vec![];
        for &k in &WANT[h] {
            if free[k] > 0 {
                free[k] -= 1;
            } else if target.is_none() {
                target = Some(k);
                later.push(k);
            } else {
                later.push(k);
            }
        }
        // components the missing upgrades will use stay; the rest is spare
        for k in later {
            if let Some((parts, _)) = Self::recipe(k) {
                for c in parts {
                    if free[c] > 0 {
                        free[c] -= 1;
                    }
                }
            }
        }
        let spare = (0..SHOP.len())
            .flat_map(|k| std::iter::repeat(k).take(free[k]))
            .collect();
        (target, spare)
    }

    /// Dead bots shop and decide on buyback: when enemy heroes threaten the base,
    /// or late in the game with gold to spare and a long wait ahead.
    fn bot_dead(&mut self, i: usize) {
        let team = self.units[i].team;
        let wait = self.units[i].respawn;
        if wait > 12. && self.can_buyback(i) {
            let core = self.units[core_index(team)].pos;
            let inner_towers: Vec<Vec2> = (0..3)
                .map(|l| tower_index(team, l, 1))
                .filter(|&t| self.alive(t))
                .map(|t| self.units[t].pos)
                .chain(std::iter::once(core))
                .collect();
            let raid = (0..10)
                .filter(|&j| {
                    self.units[j].team != team
                        && self.alive(j)
                        && inner_towers.iter().any(|p| p.distance(self.units[j].pos) < 1000.)
                })
                .count();
            let allies_up = (0..10)
                .filter(|&j| self.units[j].team == team && self.alive(j))
                .count();
            let spare = self.units[i].gold >= self.buyback_cost(i) + 1500;
            let late = self.time > 1200. && wait > 25. && spare;
            if (raid >= 2 && raid > allies_up) || (raid >= 1 && wait > 20.) || late {
                self.buyback_by(i);
                return;
            }
        }
        self.bot_shop(i);
    }
}

#[cfg(test)]
mod laning_tests {
    use super::*;

    fn bots(seed: u64, until: f32) -> (Game, usize) {
        let mut g = Game::with_seed(0, seed);
        g.inner.autopilot = true;
        let mut tower_hits = 0;
        while g.time < until {
            g.step(0.1);
            tower_hits += (STRUCT0..FIRST_MINION)
                .filter(|&s| g.alive(s) && g.inner.ex[s].target.is_some_and(|t| t.0 < 10))
                .count();
        }
        (g, tower_hits)
    }

    #[test]
    fn routes_follow_side_lane_waypoints() {
        let g = Game::with_seed(0, 5);
        let mut g2 = g;
        g2.units[1].pos = lane_pt(0, 0, 1);
        // going to the far end of the top lane must pass the corner, not the forest
        assert_eq!(g2.route(1, lane_pt(0, 0, 3)), lane_pt(0, 0, 2));
        g2.units[1].pos = lane_pt(0, 0, 3);
        assert_eq!(g2.route(1, lane_pt(0, 0, 1)), lane_pt(0, 0, 2));
        // already on the same leg: go straight
        let goal = lane_pt(0, 0, 1).lerp(lane_pt(0, 0, 2), 0.5);
        g2.units[1].pos = lane_pt(0, 0, 1);
        assert_eq!(g2.route(1, goal), goal);
    }

    #[test]
    fn early_laners_spread_out_and_ranged_stand_back() {
        let (g, _) = bots(31, 75.);
        for team in 0..2 {
            for lane in [0, 2] {
                let duo: Vec<usize> = (team * 5..team * 5 + 5)
                    .filter(|&i| g.inner.ex[i].lane == lane)
                    .collect();
                assert_eq!(duo.len(), 2);
                let (a, b) = (g.lane_anchor(duo[0], lane), g.lane_anchor(duo[1], lane));
                assert!(a.distance(b) > 150., "laners stacked: {a} {b}");
            }
        }
        // a ranged laner's post is further from the wave than a melee one's
        let mut g = g;
        let i = 1;
        let melee_post = {
            let r = g.units[i].range;
            g.units[i].range = 160.;
            let p = g.lane_anchor(i, 0);
            g.units[i].range = r;
            p
        };
        g.units[i].range = 550.;
        let ranged_post = g.lane_anchor(i, 0);
        let base = fountain(0);
        assert!(ranged_post.distance(base) < melee_post.distance(base));
    }

    #[test]
    fn early_bots_do_not_dive_towers() {
        let mut total = 0;
        for seed in [3u64, 17, 29] {
            let (g, hits) = bots(seed, LANING_END);
            println!(
                "seed {seed}: tower-on-hero ticks {hits}, score {:?}",
                g.score
            );
            total += hits;
            assert!(g.units[..10].iter().all(|u| u.deaths <= 2), "early feeding");
        }
        assert!(
            total < 120,
            "towers shot heroes for {total} ticks in the laning phase"
        );
    }

    #[test]
    fn bots_let_a_withdrawing_player_go() {
        let (mut g, _) = bots(11, 70.);
        g.inner.autopilot = false;
        let me = 0;
        let bot = 5; // enemy mid laner
        g.inner.ex[bot].retreat = false;
        g.units[bot].hp = g.units[bot].max_hp;
        g.units[me].hp = 0.5 * g.units[me].max_hp;
        let mid = lane_pt(0, 1, 2);
        let toward_dusk = (lane_pt(0, 1, 3) - mid).normalize();
        g.units[me].pos = mid;
        g.units[bot].pos = mid + toward_dusk * 300.;
        let home = tower_pos(0, 1, 0);
        g.order(fountain(0), false);
        let mut closest = f32::MAX;
        for _ in 0..80 {
            g.step(0.1);
            if g.alive(bot) {
                closest = closest.min(g.units[bot].pos.distance(home));
            }
        }
        assert!(
            closest > 620.,
            "bot chased the player under the player's tower ({closest:.0})"
        );
        assert!(g.alive(me), "player could not withdraw");
    }
}
