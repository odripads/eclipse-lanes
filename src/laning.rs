// Bot AI: lane assignment, laning, rotations and shopping.
// Included into sim.rs at module scope.

/// Seconds of disciplined laning before bots switch to the looser mid-game logic.
const LANING_END: f32 = 480.;
/// Bots stop rotating back to defend towers (the core still) after this.
const LATE_DEFENCE: f32 = 2100.;
/// Bots start taking Tharvok from about this time.
const BOT_BOSS_TIME: f32 = 900.;
/// Hero level from which a bot farms each camp kind (small, medium, large, elder).
const JUNGLE_LEVEL: [usize; 4] = [4, 5, 7, 10];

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
    /// Bind a wounded hero within range (it would get away otherwise).
    Bind(f32),
    /// Channel on an area within range (.0) of radius (.1).
    Channel(f32, f32),
    /// Strike an area of radius (.1) anywhere within (.0).
    Artillery(f32, f32),
    /// Cone (or line) of this length in front of the caster; may knock back.
    Cone(f32),
    /// Silence around the caster of this radius: fights and escapes, never creeps.
    Hush(f32),
    /// Skyfall: glide within range (.0) onto a fight and stun an area of radius
    /// (.1); a long escape when hunted.
    Skyfall(f32, f32),
    /// Glass Wall within range: behind a fleeing hero, or between us and a chaser.
    Wall(f32),
    /// Shield an allied hero within range (or ourselves) in danger.
    Ward(f32),
    /// Lift a caught ally within range out to us.
    Beckon(f32),
    /// Shield and cleanse every allied hero within this radius.
    Choir(f32),
    /// A passive: nothing to cast.
    Passive,
}
use Ai::*;

/// Bot usage of each hero's Q W E R, in `HEROES` order.
const BOT_USE: [[Ai; 4]; 14] = [
    [Line(850.), Haste, Dash(400.), Channel(1000., 300.)],
    [Around(270.), Guard, Leap(450.), Around(380.)],
    [Area(800., 150.), Heal(500.), Dash(500.), Area(900., 320.)],
    [Disable(700.), Guard, Around(300.), Area(800., 400.)],
    [Jump(700.), Vanish, Buff(400.), Bind(600.)],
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
    [Line(800.), Leap(550.), Hush(325.), Skyfall(SKYFALL_RANGE, SKYFALL_RADIUS)],
    [Cone(325.), Dash(400.), Passive, Buff(400.)],
    [Area(800., 175.), Wall(800.), Disable(750.), Area(800., GLASS_CAGE)],
    [Cone(700.), Ward(750.), Beckon(1100.), Choir(700.)],
];

/// AI estimate of the damage each hero's Q W E R deals one enemy hero:
/// (rank 1, added per rank). Zero for spells that do not hurt.
const SPELL_HIT: [[(f32, f32); 4]; 14] = [
    [(110., 60.), (0., 0.), (0., 0.), (200., 100.)],
    [(100., 55.), (0., 0.), (80., 50.), (260., 130.)],
    [(95., 60.), (0., 0.), (0., 0.), (280., 140.)],
    [(80., 60.), (0., 0.), (60., 40.), (260., 110.)],
    [(90., 50.), (60., 40.), (90., 36.), (400., 160.)],
    [(95., 60.), (80., 30.), (30., 10.), (320., 150.)],
    [(35., 16.), (0., 0.), (60., 20.), (240., 110.)],
    [(100., 60.), (0., 0.), (100., 50.), (150., 75.)],
    [(90., 55.), (0., 0.), (60., 35.), (200., 80.)],
    [(70., 45.), (60., 40.), (0., 0.), (175., 90.)],
    [(80., 45.), (70., 40.), (0., 0.), (180., 90.)],
    [(50., 30.), (0., 0.), (0., 0.), (0., 0.)],
    [(90., 50.), (0., 0.), (0., 0.), (150., 100.)],
    [(80., 45.), (0., 0.), (0., 0.), (0., 0.)],
];

/// `Game::held_down`: roots and silences taken (`Ex::washable`) that call for a
/// cleanse, or fewer of them with this many deaths right after a disable.
const HELD_DOWN: (u32, u32, u32) = (3, 2, 2);

/// Spells that stun, root or silence (hero, slot): a prey hit by one cannot run.
const DISABLES: [(usize, usize); 13] = [
    (1, 2),
    (1, 3),
    (3, 0),
    (3, 3),
    (6, 0),
    (6, 3),
    (8, 1),
    (9, 1),
    (10, 2),
    (10, 3),
    (12, 0),
    (12, 3),
    (13, 0),
];

/// Skill build per hero: the slot to raise with each point (ultimates are
/// always taken first when available).
const BUILD: [[usize; 15]; 14] = [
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
    [0, 1, 0, 2, 0, 3, 0, 1, 1, 1, 3, 2, 2, 2, 3],
    // Haldor whets his edge from the first creep he kills
    [2, 0, 2, 1, 2, 3, 2, 0, 0, 0, 3, 1, 1, 1, 3],
    [0, 1, 0, 2, 0, 3, 0, 2, 2, 2, 3, 1, 1, 1, 3],
    [0, 1, 0, 2, 1, 3, 1, 1, 0, 0, 3, 2, 2, 2, 3],
];

/// Shop plan per hero (indices into `SHOP`, bought in order).
const PLAN: [[usize; 6]; 14] = [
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
    [0, 3, 0, 4, 1, 0],
    [0, 3, 4, 0, 0, 1],
    [5, 3, 2, 5, 1, 5],
    [2, 3, 5, 1, 2, 5],
];

/// Upgrades each hero works towards once its opening plan is bought, in order
/// (indices into `SHOP`). Opening items that no upgrade here needs are the first
/// to be sold when the slots run out.
const WANT: [[usize; 6]; 14] = [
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
    [10, 6, 9, 6, 7, 10],
    [10, 6, 9, 6, 10, 7],
    [11, 8, 7, 11, 8, 7],
    [8, 9, 8, 7, 11, 11],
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
        // Vertices 1 and 3 are the outer tower spots and the lane runs nearly
        // straight through them: skip one while its tower stands (a hero can never
        // reach the point itself; `steer` walks it round the tower instead).
        let open = |k: usize| {
            !(STRUCT0..FIRST_MINION)
                .any(|s| self.alive(s) && self.units[s].pos.distance(pick(k)) < 100.)
        };
        if sg > sm {
            if let Some(k) =
                (1..4).find(|&k| verts[k] > sm + 40. && verts[k] < sg - 40. && open(k))
            {
                return pick(k);
            }
        } else if let Some(k) = (1..4)
            .rev()
            .find(|&k| verts[k] < sm - 40. && verts[k] > sg + 40. && open(k))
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
        if !self.laning_for(i) {
            // mid/late game: march with the wave, as before
            return front - dir * 140. + side * 0.5 * [0., 95., -95., 95., -95.][i % 5];
        }
        // a hurt laner gives the enemy less to poke at and a head start home,
        // and one that already died in this lane stays warier
        let hurt = (0.8 - self.units[i].hp / self.units[i].max_hp).max(0.) * 700.;
        let wary = 150. * self.units[i].deaths.min(2) as f32;
        let back = hurt
            + wary
            + if self.is_ranged_hero(i) {
                0.6 * self.units[i].range + 90.
            } else {
                150.
            };
        let lateral = [0., 95., -95., 95., -95.][i % 5];
        let mut p = front - dir * back + side * lateral;
        // never stand inside an enemy tower's reach unless allied creeps tank it
        for _ in 0..12 {
            match self.under_enemy_tower(team, p) {
                Some(s) if !self.tower_tanked(s, team) => p -= dir * 80.,
                _ => break,
            }
        }
        // twice dead in this lane: farm what comes to our own tower
        if self.units[i].deaths >= 2 {
            let guard = (0..2)
                .map(|tier| tower_index(team, lane, tier))
                .find(|&t| self.alive(t));
            if let Some(t) = guard {
                let tp = self.units[t].pos;
                if p.distance(tp) > 350. {
                    p = tp + (p - tp).normalize_or_zero() * 350.;
                }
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

    /// True when at least two of `team`'s creeps are inside tower `s`'s range.
    fn tower_tanked(&self, s: usize, team: usize) -> bool {
        self.tanks(s, team) >= 2
    }

    /// `team`'s creeps inside tower `s`'s range.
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

    /// Bot `i` still plays its lane carefully. Bots leave the laning phase one
    /// by one over the minute and a half after `LANING_END`, not all at once.
    fn laning_for(&self, i: usize) -> bool {
        // the same offsets per slot on both sides, so neither team wakes first
        self.time < LANING_END + [0., 45., 90., 22., 67.][i % 5]
    }

    fn ai(&mut self, i: usize) {
        let team = self.units[i].team;
        let et = 1 - team;
        let pos = self.units[i].pos;
        let f = fountain(team);
        let hpf = self.units[i].hp / self.units[i].max_hp;
        let mpf = self.units[i].mana / self.units[i].max_mana.max(1.);
        let early = self.laning_for(i);
        self.bot_learn(i);
        if pos.distance(f) < SHOP_RADIUS {
            self.bot_shop(i);
        }
        // a cast point or a channel holds the bot: it never cuts its own spell short
        if self.inner.ex[i].channel > 0. || self.inner.ex[i].casting.is_some() {
            return;
        }
        self.ai_items(i);
        self.ai_support(i);
        // a Deep Pearl once out of harm's way (any hit breaks its heal)
        if self.inner.ex[i].pearls > 0
            && hpf < if self.inner.ex[i].retreat { 0.6 } else { 0.4 }
            && self.time - self.inner.ex[i].hurt_at > 1.5
            && pos.distance(f) > FOUNTAIN_RADIUS
        {
            self.use_pearl_by(i);
        }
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
                let sp = self.units[s].pos;
                // a grouped push tanks the shots while healthy; otherwise only
                // a nearly dead structure is worth standing under
                let grouped = matches!(self.inner.ex[i].task, Some((Task::Push(_), _)))
                    && self.allies_near(team, sp, 800.) >= 2;
                let push = !early
                    && hpf > 0.5
                    && (grouped || (self.power_near(team, sp, 800.) > 0. && self.units[s].hp < 500.));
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
        // a gank whose quarry slipped out of sight is off: bots only chase what
        // their team sees
        if let Some((Task::Gank(t), _)) = self.inner.ex[i].task {
            if self.hidden(t, team) {
                self.inner.ex[i].task = None;
            }
        }
        let task = self.inner.ex[i].task.map(|t| t.0);
        let anchor = match task {
            Some(Task::Gank(t)) => self.units[t].pos,
            // just behind the structure, on the home side
            Some(Task::Defend(s)) => {
                let sp = self.units[s].pos;
                sp + (f - sp).normalize_or_zero() * 250.
            }
            // in front of the target, on our side
            Some(Task::Push(s)) => {
                let sp = self.units[s].pos;
                sp + (f - sp).normalize_or_zero() * 300.
            }
            Some(Task::Shrine) => self.shrine_target(),
            Some(Task::Ward(k)) => WARD_SPOTS[k].pos(team),
            Some(Task::Jungle(k)) | Some(Task::Pull { camp: k, .. }) => self.inner.camps[k].pos,
            Some(Task::Boss) => BOSS_PIT,
            Some(Task::Pick(id)) => self
                .inner
                .drops
                .iter()
                .find(|d| d.id == id)
                .map_or_else(|| self.lane_anchor(i, lane), |d| d.pos),
            None => self.lane_anchor(i, lane),
        };
        let ganking = matches!(task, Some(Task::Gank(_)));
        let hp = self.units[i].hp;
        let aggr = self.inner.ex[i].aggr;
        // What the visible enemy heroes around could do to us in a few seconds.
        let danger = self.danger(i, 800.);
        // 1. A kill on offer: an enemy hero we and the allies near it can finish
        //    before it gets away, outside tower fire unless the tower is busy and
        //    the kill is quick. Hurt or overextended heroes are the usual prey.
        let reach = if ganking { 1300. } else if early { 950. } else { 1150. };
        let leash = if early && !ganking { 950. } else { 1400. };
        let mut prey: Option<(usize, f32)> = None;
        for t in 0..10 {
            let u = &self.units[t];
            if u.team != et || !self.alive(t) || self.hidden(t, team) {
                continue;
            }
            if u.pos.distance(pos) > reach || u.pos.distance(anchor) > leash {
                continue;
            }
            // The first minutes of a lane are cagey: levels are low and nobody
            // has an escape yet, so an all-in needs a clear edge.
            let need = if ganking {
                0.9
            } else if self.time < 90. {
                1.5
            } else if self.time < 150. {
                1.15
            } else {
                1.
            };
            let margin = self.kill_margin(i, t);
            if margin * aggr < need {
                continue;
            }
            if let Some(s) = self.under_enemy_tower(team, u.pos) {
                // a dive needs the tower busy with creeps, health to spare and a
                // quick kill; while laning only on a hero already nearly dead
                let busy = self.inner.ex[s].target.is_some_and(|x| x.0 >= FIRST_MINION);
                let sure = if early {
                    margin > 2. && u.hp < 0.35 * u.max_hp
                } else {
                    margin > 1.6
                };
                if !(busy && hpf > 0.6 && sure) {
                    continue;
                }
            }
            let key = margin - u.pos.distance(pos) / 2000.;
            if prey.map_or(true, |b| key > b.1) {
                prey = Some((t, key));
            }
        }
        if let Some((t, key)) = prey {
            // never trade our life for it: they must not out-burst us first
            if danger < hp * (0.8 + 0.5 * (key - 1.).max(0.)) {
                self.ai_blink_at(i, t, key);
                self.ai_spells(i, t);
                if self.inner.ex[i].casting.is_none() && self.inner.ex[i].channel <= 0. {
                    self.inner.ex[i].order = Order::Attack(t, self.units[t].id);
                }
                return;
            }
        }
        // 2. Outmatched where we stand (they could about kill us in a couple of
        //    seconds and we have no kill of our own): give ground towards home.
        //    A laner that already died here backs off sooner.
        let wary = if early && self.units[i].deaths > 0 { 0.75 } else { 1. };
        if danger > hp * (1.25 + 0.3 * (aggr - 1.)) * wary && self.heroes_near(team, pos, 650.) > 0 {
            let away = pos + (f - pos).normalize() * 350.;
            self.inner.ex[i].order = Order::Move(self.route(i, away));
            return;
        }
        // An enemy Watchlight in sight: break it while no enemy hero threatens.
        if danger < 0.5 * hp {
            if let Some(w) = self.enemy_ward_near(i, 600.) {
                self.inner.ex[i].order = Order::Attack(w, self.units[w].id);
                return;
            }
        }
        // On a gank: walk at the target past the wave and other heroes.
        if let Some(Task::Gank(t)) = task {
            let tp = self.units[t].pos;
            if pos.distance(tp) > 700. {
                self.inner.ex[i].order = Order::Move(self.route(i, tp));
                return;
            }
            // there, with no clean kill on offer: still fight unless out-burst
            if danger < hp && self.under_enemy_tower(team, tp).is_none() {
                self.ai_spells(i, t);
                if self.inner.ex[i].casting.is_none() && self.inner.ex[i].channel <= 0. {
                    self.inner.ex[i].order = Order::Attack(t, self.units[t].id);
                }
                return;
            }
            self.inner.ex[i].task = None;
        }
        // To a ward spot: walk there and plant.
        if let Some(Task::Ward(_)) = task {
            if pos.distance(anchor) <= WARD_RANGE - 60. {
                self.plant_by(i, anchor);
                self.inner.ex[i].task = None;
            } else {
                self.inner.ex[i].order = Order::Move(self.route(i, anchor));
            }
            return;
        }
        // To the Gloamwell: walk into its ring and hold it, fighting whoever comes.
        // While laning it is worth no death: outnumbered there, or facing burst
        // near our health, a bot gives it up and goes back to its lane.
        if task == Some(Task::Shrine) {
            let sp = anchor;
            if early
                && (danger > 0.7 * hp
                    || self.heroes_near(team, sp, 900.) > self.allies_near(team, sp, 900.))
            {
                self.inner.ex[i].task = None;
                self.inner.ex[i].order = Order::Move(self.route(i, self.lane_anchor(i, lane)));
                return;
            }
            self.inner.ex[i].order = if pos.distance(sp) > 0.5 * SHRINE_RADIUS {
                Order::Move(self.route(i, sp))
            } else {
                Order::AttackMove(sp)
            };
            return;
        }
        // the jungle and the boss: pick-ups, team boss attempts, pulls, stacks, camps
        match task {
            Some(Task::Pick(id)) => {
                if self.inner.drops.iter().any(|d| d.id == id) {
                    self.inner.ex[i].order = Order::Pick(id);
                    return;
                }
                self.inner.ex[i].task = None;
            }
            Some(Task::Boss) => {
                if self.ai_boss(i) {
                    return;
                }
            }
            Some(Task::Pull { camp, stack }) => {
                if self.ai_pull(i, camp, stack) {
                    return;
                }
            }
            Some(Task::Jungle(k)) => {
                if self.ai_jungle(i, k) {
                    return;
                }
            }
            _ => {}
        }
        let farm = self.farm_order(i, early);
        let urgent = farm.is_some_and(|(_, now)| now);
        // 3. Right-clicked in lane: hit back when the trade is even, else step
        //    out of the attacker's reach (a last hit about to drop can wait for
        //    a healthy hero).
        if let Some(j) = self.harasser(i) {
            let jf = self.units[j].hp / self.units[j].max_hp;
            if hpf + 0.1 >= jf && self.attack_trade(i, j) {
                self.inner.ex[i].order = Order::Attack(j, self.units[j].id);
                return;
            }
            let jp = self.units[j].pos;
            let gap = self.attack_reach(j, i) + 120. - pos.distance(jp);
            if gap > 0. && !(urgent && hpf > 0.7) {
                let dir = ((pos - jp).normalize_or_zero() + (f - pos).normalize_or_zero())
                    .normalize_or_zero();
                self.inner.ex[i].order = Order::Move(pos + dir * gap.max(150.));
                return;
            }
        }
        // 4. Last hits and denies come first while laning.
        if let Some((Order::Attack(m, id), true)) = farm {
            self.inner.ex[i].order = Order::Attack(m, id);
            return;
        }
        // 5. Harass between last hits: poke with a spell from range, or trade a
        //    right-click when the enemy creeps will not punish it. One hit, then
        //    back to the wave: a trade, not a brawl.
        if !urgent && hpf > 0.45 {
            if let Some(t) = self.harass_target(i, anchor, early) {
                let tp = self.units[t].pos;
                let d = pos.distance(tp);
                // keep mana for a kill: early pokes only off a near-full pool
                let poke = if early { 0.55 } else { 0.45 } / aggr;
                if mpf > poke {
                    if let Some(slot) = self.poke_slot(i, d) {
                        if self.cast_by(i, slot, tp) {
                            return;
                        }
                    }
                }
                let rest = if early { 3. } else { 1.5 };
                if self.time - self.inner.ex[i].hero_aggro > rest && self.attack_trade(i, t) {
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
        // a core with nothing to farm in its lane, or a lane too hot to stand in,
        // farms its own jungle
        if task.is_none() && !early {
            let hot = self.heroes_near(team, anchor, 1200.) >= 2
                && self.heroes_near(team, anchor, 1200.) > self.allies_near(team, anchor, 1200.);
            let idle = farm.is_none() || matches!(farm, Some((Order::Hold, _)));
            if (idle || hot) && self.is_core(i) {
                if let Some(k) = self.jungle_pick(i) {
                    self.inner.ex[i].task = Some((Task::Jungle(k), self.time + 30.));
                    if self.ai_jungle(i, k) {
                        return;
                    }
                }
            }
        }
        // farm: last hits and denies (laning), or push the wave (later)
        let contested = early
            && self
                .nearest(i, 900., |u| matches!(u.kind, Kind::Hero(_)))
                .is_some();
        if let Some((o, _)) = farm {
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
            let pushing = matches!(task, Some(Task::Push(_)));
            if tank || (!early && allies >= if pushing { 2 } else { 3 } && hpf > 0.6) {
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
                && !self.hidden(j, team)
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

    /// Bots the planner may move: alive, not running home, and not the player.
    fn free_bot(&self, j: usize) -> bool {
        (j != 0 || self.inner.autopilot) && self.alive(j) && !self.inner.ex[j].retreat
    }

    /// Team planner, once a second: send bots to an allied structure under
    /// attack, and now and then send one or two from other lanes to catch an
    /// isolated enemy hero.
    fn plan_team(&mut self, team: usize) {
        let et = 1 - team;
        let now = self.time;
        // drop lapsed or pointless tasks
        for j in 0..10 {
            if self.units[j].team != team {
                continue;
            }
            let keep = match self.inner.ex[j].task {
                Some((Task::Gank(t), until)) => {
                    now < until && self.alive(j) && self.alive(t) && !self.hidden(t, team)
                }
                Some((Task::Defend(s), until)) | Some((Task::Push(s), until)) => {
                    now < until && self.alive(j) && self.alive(s)
                }
                Some((Task::Shrine, until)) => now < until && self.alive(j) && self.shrine_live(),
                Some((Task::Ward(k), until)) => {
                    now < until
                        && self.alive(j)
                        && self.units[j].items[WATCHLIGHT] > 0
                        && !self.ward_covered(team, k)
                }
                Some((Task::Jungle(_), until))
                | Some((Task::Pull { .. }, until))
                | Some((Task::Boss, until)) => now < until && self.alive(j),
                Some((Task::Pick(id), until)) => {
                    now < until && self.alive(j) && self.inner.drops.iter().any(|d| d.id == id)
                }
                None => true,
            };
            if !keep {
                self.inner.ex[j].task = None;
            }
        }
        self.plan_shrine(team);
        self.plan_wards(team);
        self.plan_pickups(team);
        self.plan_boss(team);
        self.plan_pulls(team);
        if self.laning() {
            return;
        }
        // Defence: the most threatened structure that a fight can still save.
        let mut worst: Option<(usize, f32, usize)> = None;
        for s in STRUCT0..FIRST_MINION {
            // a structure that cannot be hurt yet needs no guard
            if self.units[s].team != team || !self.alive(s) || self.invulnerable(s) {
                continue;
            }
            let sp = self.units[s].pos;
            let heroes = (0..10)
                .filter(|&j| {
                    self.units[j].team == et
                        && self.alive(j)
                        && !self.hidden(j, team)
                        && self.units[j].pos.distance(sp) < 1100.
                })
                .count();
            let creeps = (FIRST_MINION..self.units.len())
                .filter(|&m| {
                    self.units[m].team == et
                        && self.alive(m)
                        && !self.hidden(m, team)
                        && self.units[m].pos.distance(sp) < 900.
                })
                .count();
            let core = self.units[s].kind == Kind::Core;
            let inner = core || self.inner.ex[s].wp == 1;
            if heroes == 0 && !(core && creeps >= 3) {
                continue;
            }
            // From `LATE_DEFENCE` (35 minutes) only the core pulls the team back:
            // late games are won by pushing, and guarding every tower stalls them.
            if !core && now > LATE_DEFENCE {
                continue;
            }
            let score = (heroes as f32 * 2. + creeps as f32 * 0.3)
                * if core { 3. } else if inner { 1.6 } else { 1. };
            if worst.map_or(true, |w| score > w.1) {
                worst = Some((s, score, heroes));
            }
        }
        if let Some((s, _, heroes)) = worst {
            let sp = self.units[s].pos;
            let core = self.units[s].kind == Kind::Core;
            let mut ours: Vec<usize> = (0..10)
                .filter(|&j| self.units[j].team == team && self.free_bot(j))
                .collect();
            ours.sort_by(|&a, &b| {
                self.units[a].pos.distance(sp).total_cmp(&self.units[b].pos.distance(sp))
            });
            // a lost cause is not worth feeding, except the core itself
            if core || ours.len() + 1 >= heroes {
                // creeps alone at the core need one hero to clear them, not five
                let n = if heroes == 0 {
                    1
                } else if core {
                    ours.len()
                } else {
                    heroes + 1
                }
                .min(ours.len());
                for &j in &ours[..n] {
                    if !matches!(self.inner.ex[j].task, Some((Task::Gank(_), _))) || core {
                        self.inner.ex[j].task = Some((Task::Defend(s), now + 6.));
                    }
                }
            }
        }
        // Numbers after a won fight: everyone healthy pushes the closest
        // enemy structure that can be hit (the core once it is open). An open core
        // is worth it at a one-hero edge: up on its plateau the defenders hold the
        // high ground, and waiting for two lets an end game drag past half an hour.
        let up = |t: usize| (0..10).filter(|&j| self.units[j].team == t && self.alive(j)).count();
        let edge = if self.targetable(core_index(et), team) { 1 } else { 2 };
        if self.time > GROUP_TIME && up(team) >= up(et) + edge {
            let ours: Vec<usize> = (0..10)
                .filter(|&j| {
                    self.units[j].team == team
                        && self.free_bot(j)
                        && self.units[j].hp > 0.5 * self.units[j].max_hp
                        && !matches!(self.inner.ex[j].task, Some((Task::Defend(_), _)))
                })
                .collect();
            if ours.len() >= 2 {
                let c = ours.iter().map(|&j| self.units[j].pos).sum::<Vec2>() / ours.len() as f32;
                let goal = (STRUCT0..FIRST_MINION)
                    .filter(|&s| self.targetable(s, team))
                    .min_by(|&a, &b| {
                        let d = |s: usize| {
                            self.units[s].pos.distance(c)
                                - if self.units[s].kind == Kind::Core { 1500. } else { 0. }
                        };
                        d(a).total_cmp(&d(b))
                    });
                if let Some(s) = goal {
                    for j in ours {
                        self.inner.ex[j].task = Some((Task::Push(s), now + 8.));
                    }
                }
            }
        }
        // Ganks: every 15 s or so, a chance to send help at a lone enemy hero.
        if now < 240. || now < self.inner.gank_t[team] {
            return;
        }
        self.inner.gank_t[team] = now + 12. + 10. * self.rand();
        if self.rand() < 0.35 {
            return;
        }
        let mut best: Option<(usize, Vec<usize>, f32)> = None;
        for t in 0..10 {
            let u = &self.units[t];
            if u.team != et || !self.alive(t) || self.hidden(t, team) {
                continue;
            }
            let tp = u.pos;
            if self.under_enemy_tower(team, tp).is_some()
                || tp.distance(fountain(et)) < 1500.
            {
                continue;
            }
            let friends = (0..10)
                .filter(|&k| {
                    k != t
                        && self.units[k].team == et
                        && self.alive(k)
                        && !self.hidden(k, team)
                        && self.units[k].pos.distance(tp) < 1300.
                })
                .count();
            if friends > 0 {
                continue;
            }
            // allies already there, plus up to two healthy bots from elsewhere
            let mut dmg: f32 = (0..10)
                .filter(|&j| {
                    self.units[j].team == team
                        && self.alive(j)
                        && self.units[j].pos.distance(tp) < 900.
                })
                .map(|j| self.threat(j, t))
                .sum();
            let mut helpers: Vec<usize> = (0..10)
                .filter(|&j| {
                    let d = self.units[j].pos.distance(tp);
                    self.units[j].team == team
                        && self.free_bot(j)
                        && self.inner.ex[j].task.is_none()
                        && d >= 900.
                        && d < 3400.
                        && self.units[j].hp > 0.6 * self.units[j].max_hp
                        && self.units[j].mana > 0.4 * self.units[j].max_mana
                })
                .collect();
            helpers.sort_by(|&a, &b| {
                self.units[a].pos.distance(tp).total_cmp(&self.units[b].pos.distance(tp))
            });
            helpers.truncate(2);
            if helpers.is_empty() {
                continue;
            }
            dmg += helpers.iter().map(|&j| self.threat(j, t)).sum::<f32>();
            let margin = 0.8 * dmg / self.units[t].hp.max(1.);
            if margin > 1.2 && best.as_ref().map_or(true, |b| margin > b.2) {
                best = Some((t, helpers, margin));
            }
        }
        if let Some((t, helpers, _)) = best {
            for j in helpers {
                self.inner.ex[j].task = Some((Task::Gank(t), now + 25.));
            }
        }
    }

    // ------------------------------------------------------------ the Gloamwell

    /// The Gloamwell stands now, or rises within a few seconds.
    pub fn shrine_live(&self) -> bool {
        let sh = &self.inner.shrine;
        sh.active || sh.next - self.time < 12.
    }

    /// Where the Gloamwell stands, or where it rises next.
    pub fn shrine_target(&self) -> Vec2 {
        let sh = &self.inner.shrine;
        if sh.active {
            sh.pos()
        } else {
            SHRINE_SPOTS[sh.risen % 2]
        }
    }

    /// Send bots to the Gloamwell from a few seconds before it rises until it is
    /// claimed: while laning the one healthy bot nearest it (if close) and only
    /// while no enemy hero is seen there; later two, and one more for each enemy
    /// hero seen there (up to four).
    fn plan_shrine(&mut self, team: usize) {
        if !self.shrine_live() {
            return;
        }
        let now = self.time;
        let spot = self.shrine_target();
        let laning = self.laning();
        let seen = self.heroes_near(team, spot, 900.);
        let want = if laning {
            usize::from(seen == 0)
        } else {
            (2 + seen).min(4)
        };
        let have = (0..10)
            .filter(|&j| {
                self.units[j].team == team
                    && matches!(self.inner.ex[j].task, Some((Task::Shrine, _)))
            })
            .count();
        if have >= want {
            return;
        }
        let reach = if laning { 2000. } else { 3600. };
        let mut cands: Vec<usize> = (0..10)
            .filter(|&j| {
                self.units[j].team == team
                    && self.free_bot(j)
                    && self.inner.ex[j].task.is_none()
                    && self.units[j].hp > 0.6 * self.units[j].max_hp
                    && self.units[j].pos.distance(spot) < reach
            })
            .collect();
        cands.sort_by(|&a, &b| {
            self.units[a].pos.distance(spot).total_cmp(&self.units[b].pos.distance(spot))
        });
        for j in cands.into_iter().take(want - have) {
            self.inner.ex[j].task = Some((Task::Shrine, now + 40.));
        }
    }

    // ------------------------------------------------------------ Watchlights

    /// The bot that buys and plants its team's Watchlights: the team's last support
    /// among its bots (the player buys their own).
    fn ward_carrier(&self, i: usize) -> bool {
        let team = self.units[i].team;
        (0..10)
            .filter(|&j| self.units[j].team == team && (j != 0 || self.inner.autopilot))
            .max_by_key(|&j| self.farm_rank(j))
            == Some(i)
    }

    /// A live ward of `team` stands near `WARD_SPOTS[k]`.
    fn ward_covered(&self, team: usize, k: usize) -> bool {
        let p = WARD_SPOTS[k].pos(team);
        (FIRST_MINION..self.units.len()).any(|w| {
            let u = &self.units[w];
            u.kind == Kind::Ward && u.team == team && u.hp > 0. && u.pos.distance(p) < 700.
        })
    }

    /// The nearest enemy ward that hero `i`'s team sees within `r`.
    fn enemy_ward_near(&self, i: usize, r: f32) -> Option<usize> {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        (FIRST_MINION..self.units.len())
            .filter(|&w| {
                self.units[w].kind == Kind::Ward
                    && self.dewards(i, w)
                    && !self.hidden(w, team)
                    && self.units[w].pos.distance(pos) <= r
            })
            .min_by(|&a, &b| {
                let d = |w: usize| self.units[w].pos.distance(pos);
                d(a).total_cmp(&d(b))
            })
    }

    /// Send one bot holding a Watchlight to the nearest spot worth a ward that no
    /// live allied ward covers (`WARD_SPOTS`), one trip at a time per team.
    fn plan_wards(&mut self, team: usize) {
        let now = self.time;
        let busy = (0..10).any(|j| {
            self.units[j].team == team && matches!(self.inner.ex[j].task, Some((Task::Ward(_), _)))
        });
        if busy {
            return;
        }
        let reach = if self.laning() { 1800. } else { 3000. };
        let mut best: Option<(usize, usize, f32)> = None;
        for j in 0..10 {
            let u = &self.units[j];
            if u.team != team
                || !self.free_bot(j)
                || self.inner.ex[j].task.is_some()
                || u.items[WATCHLIGHT] == 0
                || u.hp < 0.5 * u.max_hp
            {
                continue;
            }
            for (k, s) in WARD_SPOTS.iter().enumerate() {
                if now < s.from || self.ward_covered(team, k) {
                    continue;
                }
                let d = u.pos.distance(s.pos(team));
                if d < reach && best.map_or(true, |b| d < b.2) {
                    best = Some((j, k, d));
                }
            }
        }
        if let Some((j, k, _)) = best {
            self.inner.ex[j].task = Some((Task::Ward(k), now + 35.));
        }
    }

    // ------------------------------------------------------------ the jungle and the boss

    /// How much hero `i` wants farm: the carries (marksman, assassin, berserker,
    /// Haldor) 2, the nukers and fighters 1 (Kessa and Yselle too: core or support
    /// as the draw falls), the supports (Wenna among them) 0.
    fn farm_want(&self, i: usize) -> usize {
        match self.hero_kind(i) {
            Some(0 | 4 | 7 | 11) => 2,
            Some(1 | 3 | 5 | 9 | 10 | 12) => 1,
            _ => 0,
        }
    }

    /// Hero `i`'s farm priority on its team, 0 first: the heroes that want farm
    /// most, then the lower unit. Every team fields two cores, an offlaner and two
    /// supports whatever it drew, so no side farms the jungle more for its draw alone.
    fn farm_rank(&self, i: usize) -> usize {
        let team = self.units[i].team;
        let key = |j: usize| (std::cmp::Reverse(self.farm_want(j)), j);
        (0..10)
            .filter(|&j| j != i && self.units[j].team == team && key(j) < key(i))
            .count()
    }

    /// Hero `i` plays a core (its team's first two): it farms the jungle when its
    /// lane runs dry, and takes the Tide Ember first.
    fn is_core(&self, i: usize) -> bool {
        self.farm_rank(i) < 2
    }

    /// Hero `i` plays a support (its team's last two): it pulls and stacks while
    /// laning.
    fn is_support(&self, i: usize) -> bool {
        self.farm_rank(i) >= 3
    }

    /// Who should carry the Ember: cores first, then the richest.
    fn carry_key(&self, i: usize) -> f32 {
        let worth = self.units[i].gold as f32
            + (0..SHOP.len())
                .map(|k| (self.units[i].items[k] * SHOP[k].2) as f32)
                .sum::<f32>();
        worth + if self.is_core(i) { 1e5 } else { 0. }
    }

    /// The camp of its own jungle bot `i` should farm next, if any: one it can
    /// handle at its level, likely up as far as its team knows, with no enemy hero
    /// seen near, the nearest first.
    fn jungle_pick(&self, i: usize) -> Option<usize> {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let lvl = self.units[i].level;
        if self.units[i].hp < 0.6 * self.units[i].max_hp {
            return None;
        }
        (0..self.inner.camps.len())
            .filter(|&k| {
                let c = &self.inner.camps[k];
                c.side == team
                    && lvl >= JUNGLE_LEVEL[c.kind]
                    && self.camp_up(team, k)
                    && c.pos.distance(pos) < 2600.
                    && self.heroes_near(team, c.pos, 1000.) == 0
                    // a camp an ally is already on
                    && !(0..10).any(|j| {
                        j != i
                            && self.units[j].team == team
                            && matches!(self.inner.ex[j].task, Some((Task::Jungle(x), _)) if x == k)
                    })
            })
            .min_by(|&a, &b| {
                let d = |k: usize| self.inner.camps[k].pos.distance(pos);
                d(a).total_cmp(&d(b))
            })
    }

    /// Farm camp `k`: walk there and strike its creatures, weakest first (area
    /// spells on a clump). False once the camp is empty or too hot (the task ends).
    fn ai_jungle(&mut self, i: usize, k: usize) -> bool {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let cp = self.inner.camps[k].pos;
        let hpf = self.units[i].hp / self.units[i].max_hp;
        let seen: Vec<usize> = self
            .camp_members(k)
            .filter(|&m| !self.hidden(m, team) && self.units[m].pos.distance(cp) < 1400.)
            .collect();
        if hpf < 0.4 && seen.len() >= 2 {
            self.inner.ex[i].task = None;
            self.inner.ex[i].retreat = true;
            return false;
        }
        let Some(&t) = seen.iter().min_by(|&&a, &&b| {
            let key = |m: usize| {
                self.units[m].hp
                    + if self.inner.ex[m].target.is_some_and(|x| x.0 == i) { 0. } else { 400. }
            };
            key(a).total_cmp(&key(b))
        }) else {
            if pos.distance(cp) < 260. {
                // nothing here (yet): the camp is done
                self.inner.ex[i].task = None;
                return false;
            }
            self.inner.ex[i].order = Order::Move(self.route(i, cp));
            return true;
        };
        let tp = self.units[t].pos;
        let mpf = self.units[i].mana / self.units[i].max_mana.max(1.);
        if mpf > 0.5 && seen.len() >= 2 && pos.distance(tp) < 700. {
            self.ai_farm_spell(i, tp);
        }
        if self.inner.ex[i].casting.is_none() && self.inner.ex[i].channel <= 0. {
            self.inner.ex[i].order = Order::Attack(t, self.units[t].id);
        }
        true
    }

    /// Pull camp `k` into our lane wave (`stack`: draw it out of its box just before
    /// the minute instead). Walk to it, strike one creature, then lead the camp to
    /// our creeps (or away). False when the task is over.
    fn ai_pull(&mut self, i: usize, k: usize, stack: bool) -> bool {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let cp = self.inner.camps[k].pos;
        let sec = self.time % CAMP_PERIOD;
        let seen: Vec<usize> = self
            .camp_members(k)
            .filter(|&m| !self.hidden(m, team))
            .collect();
        let drawn = seen
            .iter()
            .any(|&m| self.inner.ex[m].target.is_some_and(|t| t.0 == i));
        let phase = self.inner.ex[i].pull_phase;
        if phase < 2 && drawn {
            self.inner.ex[i].pull_phase = 2;
            let p = &mut self.inner.pulls[team];
            if stack {
                p.1 += 1;
            } else {
                p.0 += 1;
            }
        }
        match self.inner.ex[i].pull_phase {
            0 | 1 => {
                let Some(&t) = seen.iter().min_by(|&&a, &&b| {
                    let d = |m: usize| self.units[m].pos.distance(pos);
                    d(a).total_cmp(&d(b))
                }) else {
                    if pos.distance(cp) < 300. {
                        self.inner.ex[i].task = None;
                        return false;
                    }
                    self.inner.ex[i].order = Order::Move(self.route(i, cp));
                    return true;
                };
                // a stack strikes at about :53, a pull once our wave is near
                let wave = !stack && self.wave_near(team, cp, 1300.);
                let strike = if stack { (52.5..57.).contains(&sec) } else { wave };
                if strike {
                    self.inner.ex[i].pull_phase = 1;
                    self.inner.ex[i].order = Order::Attack(t, self.units[t].id);
                } else {
                    let tp = self.units[t].pos;
                    let wait = tp + (pos - tp).normalize_or_zero() * (self.units[i].range + 140.);
                    self.inner.ex[i].order = Order::Move(wait);
                }
                true
            }
            _ => {
                // lead them: to our creeps (a pull), away from the box (a stack)
                let goal = if stack {
                    cp + (pos - cp).normalize_or_zero() * 900.
                } else {
                    self.wave_front(team, cp).unwrap_or(fountain(team))
                };
                let fighting = !stack
                    && seen.iter().any(|&m| {
                        self.inner.ex[m]
                            .target
                            .is_some_and(|t| t.0 >= FIRST_MINION && !is_neutral(self.units[t.0].kind))
                    });
                let done = if stack { !drawn && sec < 30. } else { fighting || !drawn };
                if done {
                    self.inner.ex[i].task = None;
                    self.inner.ex[i].pull_phase = 0;
                    return false;
                }
                self.inner.ex[i].order = Order::Move(self.route(i, goal));
                true
            }
        }
    }

    /// One of `team`'s lane creeps stands within `r` of `p`.
    fn wave_near(&self, team: usize, p: Vec2, r: f32) -> bool {
        self.wave_front(team, p).is_some_and(|q| q.distance(p) < r)
    }

    /// The lane creep of `team` nearest `p`, if any.
    fn wave_front(&self, team: usize, p: Vec2) -> Option<Vec2> {
        (FIRST_MINION..self.units.len())
            .filter(|&m| {
                let u = &self.units[m];
                u.team == team && u.hp > 0. && is_minion(u.kind) && self.inner.ex[m].owner.is_none()
            })
            .map(|m| self.units[m].pos)
            .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
    }

    /// Take Tharvok: gather at the pit's edge on our side, then strike together
    /// once most of the group is there (or he already fights one of us). False when
    /// the attempt is over (he is down, or nowhere to be seen at the pit).
    fn ai_boss(&mut self, i: usize) -> bool {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let gather = BOSS_PIT + (fountain(team) - BOSS_PIT).normalize_or_zero() * 650.;
        let boss = self.boss_unit().filter(|&b| !self.hidden(b, team));
        let group: Vec<usize> = (0..10)
            .filter(|&j| {
                self.units[j].team == team
                    && self.alive(j)
                    && matches!(self.inner.ex[j].task, Some((Task::Boss, _)))
            })
            .collect();
        let here = group
            .iter()
            .filter(|&&j| self.units[j].pos.distance(BOSS_PIT) < 1000.)
            .count();
        let Some(b) = boss else {
            if pos.distance(BOSS_PIT) > 900. {
                self.inner.ex[i].order = Order::Move(self.route(i, gather));
                return true;
            }
            // at the pit and he isn't here: the attempt is over
            if self.sees(team, BOSS_PIT) {
                self.inner.ex[i].task = None;
                return false;
            }
            self.inner.ex[i].order = Order::Move(BOSS_PIT);
            return true;
        };
        let engaged = self.inner.ex[b]
            .target
            .is_some_and(|t| t.0 < 10 && self.units[t.0].team == team);
        if !engaged && here < group.len().min(4) {
            self.inner.ex[i].order = Order::Move(self.route(i, gather));
            return true;
        }
        let bp = self.units[b].pos;
        let mpf = self.units[i].mana / self.units[i].max_mana.max(1.);
        if mpf > 0.35 && pos.distance(bp) < 800. {
            self.ai_farm_spell(i, bp);
        }
        if self.inner.ex[i].casting.is_none() && self.inner.ex[i].channel <= 0. {
            self.inner.ex[i].order = Order::Attack(b, self.units[b].id);
        }
        true
    }

    /// Send a hero to each ground item `team` sees near its heroes: the Tide Ember to
    /// the core near it (cores first, then the richest; never one already holding
    /// one), a Deep Pearl to whoever stands nearest.
    fn plan_pickups(&mut self, team: usize) {
        let now = self.time;
        let drops: Vec<Drop> = self.inner.drops.clone();
        for d in drops {
            if !self.sees(team, d.pos) {
                continue;
            }
            let taken = (0..10).any(|j| {
                self.units[j].team == team
                    && matches!(self.inner.ex[j].task, Some((Task::Pick(x), _)) if x == d.id)
            });
            if taken {
                continue;
            }
            let cands: Vec<usize> = (0..10)
                .filter(|&j| {
                    self.units[j].team == team
                        && self.free_bot(j)
                        && self.units[j].pos.distance(d.pos) < 2200.
                        && !(d.item == TIDE_EMBER && self.inner.ex[j].ember > 0.)
                })
                .collect();
            let pick = if d.item == TIDE_EMBER {
                cands
                    .iter()
                    .copied()
                    .max_by(|&a, &b| self.carry_key(a).total_cmp(&self.carry_key(b)))
            } else {
                cands.iter().copied().min_by(|&a, &b| {
                    let dd = |j: usize| self.units[j].pos.distance(d.pos);
                    dd(a).total_cmp(&dd(b))
                })
            };
            if let Some(j) = pick {
                self.inner.ex[j].task = Some((Task::Pick(d.id), now + 25.));
            }
        }
    }

    /// From about 15:00, a team that is ahead, or has four or more heroes up and
    /// within reach of the pit, goes for Tharvok together while it believes him up
    /// (seen there, or his return window has opened since he fell). It calls the
    /// attempt off when enemies seen near the pit outnumber it.
    fn plan_boss(&mut self, team: usize) {
        let now = self.time;
        let et = 1 - team;
        let (up, at) = self.boss_known(team);
        let maybe = up || now >= at + BOSS_RESPAWN.0;
        let group: Vec<usize> = (0..10)
            .filter(|&j| {
                self.units[j].team == team && matches!(self.inner.ex[j].task, Some((Task::Boss, _)))
            })
            .collect();
        if !group.is_empty() {
            let ours = self.allies_near(team, BOSS_PIT, 1400.);
            let foes = self.heroes_near(team, BOSS_PIT, 1600.);
            let alive = (0..10).filter(|&j| self.units[j].team == team && self.alive(j)).count();
            if !maybe || foes > ours + 1 || alive < 3 {
                for j in group {
                    self.inner.ex[j].task = None;
                }
            }
            return;
        }
        if now < BOT_BOSS_TIME || !maybe || now < self.inner.boss_t[team] {
            return;
        }
        self.inner.boss_t[team] = now + 15.;
        let up_n = |t: usize| (0..10).filter(|&j| self.units[j].team == t && self.alive(j)).count();
        let towers = |t: usize| {
            (STRUCT0..FIRST_MINION)
                .filter(|&s| self.units[s].team == t && self.alive(s))
                .count()
        };
        let ahead = self.score[team] >= self.score[et] + 4 || towers(team) >= towers(et) + 2;
        let near = (0..10)
            .filter(|&j| {
                self.units[j].team == team
                    && self.alive(j)
                    && self.units[j].pos.distance(BOSS_PIT) < 3200.
            })
            .count();
        let ready = (ahead && up_n(team) >= 3 && up_n(team) + 1 >= up_n(et))
            || (up_n(team) >= 4 && near >= 4 && up_n(team) >= up_n(et));
        if !ready {
            return;
        }
        let go: Vec<usize> = (0..10)
            .filter(|&j| {
                self.units[j].team == team
                    && self.free_bot(j)
                    && self.units[j].hp > 0.55 * self.units[j].max_hp
                    && !matches!(self.inner.ex[j].task, Some((Task::Defend(_), _)))
            })
            .collect();
        if go.len() < 3 {
            return;
        }
        for j in go {
            self.inner.ex[j].task = Some((Task::Boss, now + 50.));
        }
    }

    /// While laning, now and then a support pulls its side's small camp into its
    /// lane wave as the wave walks past, or stacks a camp near it just before the
    /// minute.
    fn plan_pulls(&mut self, team: usize) {
        let now = self.time;
        if !(60. ..LANING_END + 120.).contains(&now) || now < self.inner.pull_t[team] {
            return;
        }
        let sec = now % CAMP_PERIOD;
        let busy = (0..10).any(|j| {
            self.units[j].team == team
                && matches!(self.inner.ex[j].task, Some((Task::Pull { .. }, _)))
        });
        if busy {
            return;
        }
        let sups: Vec<usize> = (0..10)
            .filter(|&j| {
                self.units[j].team == team
                    && self.free_bot(j)
                    && self.is_support(j)
                    && self.inner.ex[j].task.is_none()
                    && self.units[j].hp > 0.6 * self.units[j].max_hp
            })
            .collect();
        // a stack: from 2:00, at about :42, on a large or elder camp near
        if now > 120. && (40. ..45.).contains(&sec) {
            self.inner.pull_t[team] = now + 20.;
            if self.rand() < 0.4 {
                for &j in &sups {
                    let pos = self.units[j].pos;
                    let camp = (0..self.inner.camps.len()).find(|&k| {
                        let c = &self.inner.camps[k];
                        c.side == team
                            && c.kind >= CAMP_LARGE
                            && c.pos.distance(pos) < 1900.
                            && self.camp_up(team, k)
                            && self.heroes_near(team, c.pos, 1200.) == 0
                    });
                    if let Some(k) = camp {
                        self.inner.ex[j].pull_phase = 0;
                        self.inner.ex[j].task =
                            Some((Task::Pull { camp: k, stack: true }, now + 22.));
                        return;
                    }
                }
            }
            return;
        }
        // a pull: the small camp beside the bottom lane, as our wave nears it
        let Some(k) = (0..self.inner.camps.len()).find(|&k| {
            let c = &self.inner.camps[k];
            c.side == team && c.kind == CAMP_SMALL
        }) else {
            return;
        };
        let cp = self.inner.camps[k].pos;
        if !self.camp_up(team, k) || self.heroes_near(team, cp, 1300.) > 0 {
            return;
        }
        let incoming = self.inner.next_wave - now;
        if !(4. ..9.).contains(&incoming) {
            return;
        }
        self.inner.pull_t[team] = now + 25.;
        if self.rand() < 0.45 {
            return;
        }
        let pick = sups
            .iter()
            .copied()
            .filter(|&j| self.units[j].pos.distance(cp) < 1800.)
            .min_by(|&a, &b| {
                let d = |j: usize| self.units[j].pos.distance(cp);
                d(a).total_cmp(&d(b))
            });
        if let Some(j) = pick {
            self.inner.ex[j].pull_phase = 0;
            self.inner.ex[j].task = Some((Task::Pull { camp: k, stack: false }, now + 18.));
        }
    }

    // ------------------------------------------------------------ active items

    /// Active items in a fight: the Clearwater Charm breaks a root, silence or
    /// heavy slow with enemy heroes near (or a poison while running home); the
    /// Hearthward Lantern goes up when enemy heroes are near and we or an ally
    /// beside us are hurt. (The Wayglass Shard: `ai_escape` and `ai_blink_at`.)
    fn ai_items(&mut self, i: usize) {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let foes = self.heroes_near(team, pos, 900.);
        let e = &self.inner.ex[i];
        let caught = e.root > 0.6 || e.silence > 0.8 || (e.slow > 1. && e.slow_pct >= 0.3);
        let poisoned = e.dot > 1.5 && e.retreat;
        if self.item_ready(i, 0) && ((foes > 0 && caught) || poisoned) {
            self.use_item_by(i, 0, pos);
        }
        if self.item_ready(i, 2) && foes > 0 {
            let (r, ..) = HEARTHWARD_SHIELD;
            let hurt = (0..10)
                .filter(|&j| {
                    self.units[j].team == team
                        && self.alive(j)
                        && self.units[j].pos.distance(pos) <= r
                        && self.units[j].hp < 0.6 * self.units[j].max_hp
                })
                .count();
            let allies = self.allies_near(team, pos, r);
            if hurt >= 2 || (hurt >= 1 && allies >= 2 && foes >= 2) || self.units[i].hp < 0.35 * self.units[i].max_hp {
                self.use_item_by(i, 2, pos);
            }
        }
    }

    /// Step onto prey `t` with the Wayglass Shard when it stands just past our
    /// reach and the kill is sure (`key`: the kill margin less a distance term),
    /// never into an enemy tower.
    fn ai_blink_at(&mut self, i: usize, t: usize, key: f32) {
        if !self.item_ready(i, 1) || key < 1.3 {
            return;
        }
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let tp = self.units[t].pos;
        let d = pos.distance(tp);
        let reach = self.units[i].range + 150.;
        if d <= reach || d > WAYGLASS_RANGE + reach || self.under_enemy_tower(team, tp).is_some() {
            return;
        }
        let aim = tp + (pos - tp).normalize_or_zero() * (self.units[i].range * 0.5).min(120.);
        // where the step really lands (trees and cliffs pull it short): only
        // worth it if that is in striking range
        let land = landing(pos, aim, WAYGLASS_RANGE);
        if land.distance(tp) > reach || self.under_enemy_tower(team, land).is_some() {
            return;
        }
        self.use_item_by(i, 1, aim);
    }

    /// Hero `i` keeps being held: roots and silences (which a Clearwater Charm
    /// washes off) have landed on it `HELD_DOWN.0` times, or `HELD_DOWN.1` times
    /// with `HELD_DOWN.2` of its deaths coming right after a disable.
    pub(crate) fn held_down(&self, i: usize) -> bool {
        let e = &self.inner.ex[i];
        e.washable >= HELD_DOWN.0 || (e.washable >= HELD_DOWN.1 && e.cc_deaths >= HELD_DOWN.2)
    }

    /// The active item hero `i` should buy next, if any.
    ///
    /// The first: the Charm against three disablers, a fed one, or once the hero
    /// keeps being held (`held_down`, bought even mid-opening). Otherwise supports
    /// carry the Lantern and divers the Shard; the rest take the Lantern when
    /// enemy spells dominate the damage our heroes take (or the team is well
    /// behind), and when they keep getting caught the Charm (two disablers) or
    /// the Shard.
    ///
    /// A second (never a third) only for a pressing need it answers, and only when
    /// it beats the next upgrade, which is then done or not yet affordable: the
    /// Charm when disables keep killing the hero, the Shard when it keeps getting
    /// caught or dies after disables though it holds the Charm, the Lantern for a
    /// support while casters dominate or the team is well behind.
    pub(crate) fn bot_active_pick(&self, i: usize) -> Option<usize> {
        let team = self.units[i].team;
        let et = 1 - team;
        let h = self.hero_kind(i)?;
        let held = ACTIVE_ITEMS.iter().filter(|&&k| self.units[i].items[k] > 0).count();
        if held >= 2 {
            return None;
        }
        let enemies: Vec<usize> = (0..10).filter(|&j| self.units[j].team == et).collect();
        let disabler = |j: usize| {
            let eh = self.hero_kind(j).unwrap_or(0);
            DISABLES.iter().any(|&(dh, _)| dh == eh)
        };
        let fed = |j: usize| self.units[j].kills >= self.units[j].deaths + 4;
        let disablers = enemies.iter().filter(|&&j| disabler(j)).count();
        let fed_disabler = enemies.iter().any(|&j| disabler(j) && fed(j));
        let [spell, attack] = {
            let d = self.inner.hero_dmg_taken[team];
            [d[1], d[0]]
        };
        // spells always lead hero-on-hero damage (about 0.73 of it in a typical
        // match); casters dominate when they deal well over that
        let casters = spell + attack > 12000. && spell > 0.78 * (spell + attack);
        let behind = self.score[et] >= self.score[team] + 5;
        let me = &self.units[i];
        let caught = me.deaths >= me.kills + 3;
        let support = matches!(h, 2 | 6 | 13);
        let diver = matches!(h, 3 | 4 | 7 | 10);
        let held_down = self.held_down(i);
        if held == 1 {
            let e = &self.inner.ex[i];
            let has = |k: usize| self.units[i].items[k] > 0;
            let want = [
                (CLEARWATER, held_down && e.cc_deaths >= HELD_DOWN.2),
                (WAYGLASS, caught || (has(CLEARWATER) && e.cc_deaths >= HELD_DOWN.2 + 1)),
                (HEARTHWARD, support && (casters || behind)),
            ]
            .into_iter()
            .find(|&(k, need)| need && !has(k))?
            .0;
            let beats = match self.next_upgrade(i).0 {
                None => true,
                Some(k) => self.price(i, k).0 > self.units[i].gold,
            };
            return beats.then_some(want);
        }
        if fed_disabler || disablers >= 3 || held_down {
            Some(CLEARWATER)
        } else if support {
            Some(HEARTHWARD)
        } else if diver {
            Some(WAYGLASS)
        } else if casters || behind {
            Some(HEARTHWARD)
        } else if caught {
            Some(if disablers >= 2 { CLEARWATER } else { WAYGLASS })
        } else {
            None
        }
    }

    /// Damage hero `i`'s ready spells would deal to one enemy hero now (an AI
    /// estimate from `SPELL_HIT`, ability power included).
    fn spell_burst(&self, i: usize) -> f32 {
        let h = self.hero_kind(i).unwrap_or(0) % SPELL_HIT.len();
        let ap = self.ap(i);
        (0..4)
            .filter(|&k| self.ready(i, k))
            .map(|k| {
                let (base, per) = SPELL_HIT[h][k];
                if base <= 0. {
                    0.
                } else {
                    base + per * (self.rank(i, k) as f32 - 1.) + 0.8 * ap
                }
            })
            .sum()
    }

    /// Damage `i` could put on hero `t` over about two seconds of fighting:
    /// its ready spells plus basic attacks, after `t`'s damage-taken multiplier.
    fn threat(&self, i: usize, t: usize) -> f32 {
        let attacks = 2. / self.period(i) * self.attack_damage(i);
        let taken = match self.units[t].kind {
            Kind::Hero(h) => hero_base(h).taken,
            _ => 1.,
        };
        (attacks + self.spell_burst(i)) * taken
    }

    /// A ready stun, root or silence.
    fn disable_ready(&self, i: usize) -> bool {
        let h = self.hero_kind(i).unwrap_or(0);
        (0..4).any(|k| DISABLES.contains(&(h, k)) && self.ready(i, k))
    }

    /// How surely `i` and its healthy allies near enemy hero `t` can kill it:
    /// their combined `threat` over its health and shield (above 1 = a kill).
    /// Without a disable ready the prey may run, so the damage counts for less.
    fn kill_margin(&self, i: usize, t: usize) -> f32 {
        let team = self.units[i].team;
        let tp = self.units[t].pos;
        let mut dmg = 0.;
        let mut hold = false;
        for j in 0..10 {
            let u = &self.units[j];
            if u.team != team || !self.alive(j) {
                continue;
            }
            let near = j == i || (!self.inner.ex[j].retreat && u.pos.distance(tp) < 900.);
            if near {
                dmg += self.threat(j, t);
                hold |= self.disable_ready(j);
            }
        }
        let e = &self.inner.ex[t];
        let held = e.stun.max(e.root) > 0.5;
        let ehp = self.units[t].hp + if e.shield_t > 0. { e.shield } else { 0. };
        dmg * if hold || held { 1. } else { 0.6 } / ehp.max(1.)
    }

    /// What the visible enemy heroes within `r` of `i` could deal to it.
    fn danger(&self, i: usize, r: f32) -> f32 {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        (0..10)
            .filter(|&j| {
                self.units[j].team != team
                    && self.alive(j)
                    && !self.hidden(j, team)
                    && self.units[j].pos.distance(pos) <= r
            })
            .map(|j| self.threat(j, i))
            .sum()
    }

    /// The enemy hero worth harassing now: in reach of a poke or a short step,
    /// clear of enemy towers.
    fn harass_target(&self, i: usize, anchor: Vec2, early: bool) -> Option<usize> {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let reach = self.units[i].range + 250.;
        (0..10)
            .filter(|&t| {
                let u = &self.units[t];
                u.team != team
                    && self.alive(t)
                    && !self.hidden(t, team)
                    && u.pos.distance(pos) < reach.max(if early { 800. } else { 700. })
                    && u.pos.distance(anchor) < 900.
                    && self.under_enemy_tower(team, u.pos).is_none()
                    && self.under_enemy_tower(team, pos).is_none()
            })
            .min_by(|&a, &b| {
                let key = |t: usize| {
                    self.units[t].hp / self.units[t].max_hp
                        + self.units[t].pos.distance(pos) / 1500.
                };
                key(a).total_cmp(&key(b))
            })
    }

    /// The closest visible enemy hero basic-attacking `i` right now.
    fn harasser(&self, i: usize) -> Option<usize> {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        (0..10)
            .filter(|&j| {
                let e = &self.inner.ex[j];
                self.units[j].team != team
                    && self.alive(j)
                    && !self.hidden(j, team)
                    && self.time - e.hero_aggro < 1.5
                    && (e.swing.is_some_and(|s| s.tgt.0 == i)
                        || matches!(e.order, Order::Attack(t, _) if t == i))
                    && self.units[j].pos.distance(pos) < self.attack_reach(j, i) + 200.
            })
            .min_by(|&a, &b| {
                let d = |j: usize| self.units[j].pos.distance(pos);
                d(a).total_cmp(&d(b))
            })
    }

    /// A damage spell that reaches a hero `d` away (Q first), for lane harass.
    fn poke_slot(&self, i: usize, d: f32) -> Option<usize> {
        (0..3).find(|&k| {
            self.ready(i, k)
                && match self.bot_use(i, k) {
                    Nuke(r) | Line(r) => d < r,
                    Area(r, rad) => d < r && rad <= 260.,
                    Cone(len) => d < 0.8 * len,
                    _ => false,
                }
        })
    }

    /// A right-click on hero `t` from where `i` would stand pays: the hit beats
    /// what the enemy creeps there (who turn on hero attackers) and the target's
    /// answer would cost us.
    fn attack_trade(&self, i: usize, t: usize) -> bool {
        let team = self.units[i].team;
        let (pos, tp) = (self.units[i].pos, self.units[t].pos);
        let reach = self.attack_reach(i, t) - 20.;
        let d = pos.distance(tp);
        let stand = if d <= reach {
            pos
        } else {
            tp + (pos - tp).normalize_or_zero() * reach
        };
        // a harass hit lands from where we stand or after a short step: never a chase
        if d > reach + if self.is_ranged_hero(i) { 120. } else { 60. } {
            return false;
        }
        if self.under_enemy_tower(team, stand).is_some() {
            return false;
        }
        let creeps = (FIRST_MINION..self.units.len())
            .filter(|&m| {
                self.units[m].team != team
                    && !is_neutral(self.units[m].kind)
                    && self.alive(m)
                    && self.inner.ex[m].owner.is_none()
                    && !self.hidden(m, team)
                    && self.units[m].pos.distance(stand) <= CREEP_AGGRO_RANGE
            })
            .count() as f32;
        let mine = match self.units[i].kind {
            Kind::Hero(h) => hero_base(h).taken,
            _ => 1.,
        };
        let theirs = match self.units[t].kind {
            Kind::Hero(h) => hero_base(h).taken,
            _ => 1.,
        };
        let hit = self.attack_damage(i) * theirs * (1.5 - 0.5 * self.units[t].hp / self.units[t].max_hp);
        let answer = if self.units[t].range + 60. >= reach { 1. } else { 0.4 };
        let cost = creeps * 20. * CREEP_AGGRO_TIME * mine * 0.6
            + answer * self.attack_damage(t) * mine;
        hit * self.inner.ex[i].aggr > cost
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

    /// `team`'s living heroes within `r` of `c`.
    fn allies_near(&self, team: usize, c: Vec2, r: f32) -> usize {
        (0..10)
            .filter(|&j| {
                self.units[j].team == team && self.alive(j) && self.units[j].pos.distance(c) <= r
            })
            .count()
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
                Bind(r) => (d < r && tf < 0.75).then_some(tp),
                Channel(r, _) => (d < r
                    && (clustered >= 2 || tf < 0.5)
                    && hpf > 0.45
                    && self.heroes_near(team, pos, 320.) == 0)
                    .then_some(tp),
                Artillery(r, _) => (d < r && worth).then_some(tp),
                Cone(len) => (d < 0.9 * len).then_some(tp),
                Hush(rad) => (d < 0.85 * rad).then_some(pos),
                // glide in on a weakened hero or a clump with help on hand
                Skyfall(r, rad) => {
                    let help = self.allies_near(team, tp, 900.) >= 2;
                    (d < r
                        && d > 300.
                        && hpf > 0.4
                        && (tf < 0.4 || (help && (tf < 0.6 || clustered >= 2)))
                        && self.heroes_near(team, tp, rad + 400.) <= 2 + usize::from(help))
                        .then_some(tp)
                }
                // behind a hero on the run, so it can't get away
                Wall(r) => (tf < 0.5 && d > 250. && d < r - 150.)
                    .then(|| tp + (tp - pos).normalize_or_zero() * 120.),
                Choir(rad) => {
                    let allies = self.allies_near(team, pos, rad);
                    let hurt = (0..10).any(|j| {
                        let u = &self.units[j];
                        u.team == team
                            && u.hp > 0.
                            && u.pos.distance(pos) <= rad
                            && u.hp < 0.5 * u.max_hp
                    });
                    (allies >= 2 && (hurt || around >= 2)).then_some(pos)
                }
                Heal(_) | Ward(_) | Beckon(_) | Passive => None,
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
        // a chaser on our heels: step away along the way home
        if d < 450. && self.item_ready(i, 1) {
            let step = self.route(i, f);
            let dir = (step - pos).normalize_or((f - pos).normalize_or_zero());
            let aim = pos + dir * WAYGLASS_RANGE;
            // the step must really gain ground on the chaser where it lands
            if landing(pos, aim, WAYGLASS_RANGE).distance(cp) > d + 150. {
                self.use_item_by(i, 1, aim);
            }
        }
        for slot in 0..4 {
            if !self.ready(i, slot) {
                continue;
            }
            let hpf = self.units[i].hp / self.units[i].max_hp;
            let aim = match self.bot_use(i, slot) {
                // only if the landing (pulled short by trees or cliffs) gains ground
                Dash(len) | Leap(len) => {
                    let reach = crate::kit::ability(self.hero_kind(i).unwrap_or(0), slot).reach
                        [self.rank(i, slot).clamp(1, 4) - 1];
                    let reach = if reach > 0. { reach } else { len };
                    (landing(pos, home(len), reach).distance(cp) > d + 100.).then_some(home(len))
                }
                Vanish | Guard | Haste => Some(pos),
                Disable(r) => (d < r).then_some(cp),
                Cone(len) => (d < 0.8 * len).then_some(cp),
                Area(r, _) if slot < 3 => (d < r).then_some(cp),
                Around(rad) | Hush(rad) => (d < 0.8 * rad).then_some(pos),
                Skyfall(r, rad) => (hpf < 0.35).then(|| self.quiet_glide(i, r, rad)).flatten(),
                // between us and the chaser
                Wall(r) => (d < 600. && d > 120. && 0.5 * d < r).then(|| pos + (cp - pos) * 0.5),
                // our own shield (Ward Chime takes the caster when aimed at it)
                Ward(_) | Choir(_) => (hpf < 0.6).then_some(pos),
                _ => None,
            };
            if let Some(p) = aim {
                self.cast_by(i, slot, p);
            }
        }
    }

    /// Where Skyfall carries hero `i` away: toward its fountain, as far as `reach`
    /// allows short of any landing (radius `rad`) that would strike a jungle camp or
    /// Tharvok and wake them on a hero already running for its life.
    fn quiet_glide(&self, i: usize, reach: f32, rad: f32) -> Option<Vec2> {
        let pos = self.units[i].pos;
        let way = (fountain(self.units[i].team) - pos).normalize_or_zero();
        [1., 0.8, 0.6, 0.45]
            .into_iter()
            .map(|k| landing(pos, pos + way * reach * k, reach * k))
            .find(|&p| {
                !(FIRST_MINION..self.units.len()).any(|j| {
                    is_neutral(self.units[j].kind)
                        && self.alive(j)
                        && self.units[j].pos.distance(p) <= rad + 150.
                })
            })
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
                Ward(r) => {
                    if let Some(j) = self.ally_in_danger(i, r, 0.6, 700.) {
                        let p = self.units[j].pos;
                        self.cast_by(i, slot, p);
                    }
                }
                Beckon(r) => {
                    // a caught ally far from us, while no enemy hero is near us
                    let safe = self.heroes_near(team, pos, 650.) == 0;
                    let caught = self.ally_in_danger(i, r, 0.4, 500.).filter(|&j| {
                        j != i && self.units[j].pos.distance(pos) > 450.
                    });
                    if let (true, Some(j)) = (safe, caught) {
                        let p = self.units[j].pos;
                        self.cast_by(i, slot, p);
                    }
                }
                Choir(r) => {
                    if self.ally_in_danger(i, r, 0.3, 600.).is_some() {
                        self.cast_by(i, slot, pos);
                    }
                }
                Skyfall(range, rad) => {
                    // a gank: a weakened hero with an ally of ours already on it
                    let hpf = self.units[i].hp / self.units[i].max_hp;
                    let prey = (0..10).find(|&j| {
                        let u = &self.units[j];
                        u.team != team
                            && u.hp > 0.
                            && !self.hidden(j, team)
                            && u.hp < 0.35 * u.max_hp
                            && u.pos.distance(pos) <= range
                            && u.pos.distance(pos) > 300.
                            && u.pos.distance(fountain(u.team)) > 2. * FOUNTAIN_RADIUS
                            && self.heroes_near(team, u.pos, rad + 400.) <= 2
                            && (0..10).any(|a| {
                                a != i
                                    && self.units[a].team == team
                                    && self.alive(a)
                                    && self.units[a].pos.distance(u.pos) < 600.
                            })
                    });
                    if let (true, Some(j)) = (hpf > 0.5, prey) {
                        let p = self.units[j].pos;
                        self.cast_by(i, slot, p);
                    }
                }
                _ => {}
            }
        }
    }

    /// The allied hero (`i` included) within `r` of `i` most in need: below
    /// `below` of its health with an enemy hero within `near` of it, the lowest first.
    fn ally_in_danger(&self, i: usize, r: f32, below: f32, near: f32) -> Option<usize> {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        (0..10)
            .filter(|&j| {
                let u = &self.units[j];
                u.team == team
                    && u.hp > 0.
                    && self.inner.ex[j].aloft <= 0.
                    && u.pos.distance(pos) <= r
                    && u.hp < below * u.max_hp
                    && self.heroes_near(team, u.pos, near) > 0
            })
            .min_by(|&a, &b| {
                let f = |j: usize| self.units[j].hp / self.units[j].max_hp;
                f(a).total_cmp(&f(b))
            })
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
                    && !is_neutral(self.units[m].kind)
                    && self.alive(m)
                    && self.inner.ex[m].target == Some(tag)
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
    fn farm_order(&self, i: usize, early: bool) -> Option<(Order, bool)> {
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
            if enemy && self.hidden(j, team) {
                continue;
            }
            // creatures only once they fight (a pulled camp in the lane), never the boss
            if is_neutral(u.kind) && (u.kind == Kind::Boss || self.passive(j)) {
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
            return Some((Order::Attack(j, self.units[j].id), true));
        }
        if !early {
            return weakest.map(|(j, _)| (Order::Attack(j, self.units[j].id), false));
        }
        let (j, _) = soon?;
        let cp = self.units[j].pos;
        let reach = self.attack_reach(i, j) - 25.;
        Some((
            if pos.distance(cp) > reach {
                Order::Move(cp + (pos - cp).normalize_or_zero() * reach)
            } else {
                Order::Hold
            },
            false,
        ))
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
        // the ward carrier keeps a Watchlight or two once its first item is in,
        // leaving the last ones in the stock to the rest of the team
        if self.ward_carrier(i)
            && step >= 1
            && self.units[i].items[WATCHLIGHT] < WARD_CARRY
            && self.ward_stock(self.units[i].team) >= 2
            && self.buy_by(i, WATCHLIGHT)
        {
            return true;
        }
        if step < PLAN[h].len() {
            // from the fifth opening item on, this lineup's active item comes first
            // (a hero that keeps being held buys its cleanse at once)
            if step >= 4 || self.held_down(i) {
                if let Some(k) = self.bot_active_pick(i) {
                    if self.buy_by(i, k) {
                        return true;
                    }
                }
            }
            let k = PLAN[h][step];
            if self.buy_by(i, k) {
                self.inner.ex[i].shop_step += 1;
                return true;
            }
            // no slot left for the rest of the opening: go on to the upgrades
            if self.held(i) >= MAX_ITEMS {
                self.inner.ex[i].shop_step = PLAN[h].len();
            }
            return false;
        }
        let reserve = if self.time > 900. {
            self.buyback_cost(i)
        } else {
            0
        };
        let gold = self.units[i].gold.saturating_sub(reserve);
        // situational: one active item against this enemy lineup, ahead of the
        // next upgrade (selling a spare item for the slot if need be)
        if let Some(k) = self.bot_active_pick(i) {
            let cost = SHOP[k].2;
            let (_, spare) = self.next_upgrade(i);
            let room = self.held(i) < MAX_ITEMS || !spare.is_empty();
            if cost <= gold {
                if self.held(i) < MAX_ITEMS {
                    return self.buy_by(i, k);
                }
                if let Some(&w) = spare.iter().min_by_key(|&&w| SHOP[w].2) {
                    return self.sell_by(i, w) && self.buy_by(i, k);
                }
            }
            // save up for it, unless only combining an upgrade can make it a slot
            if self.time < 900. && room {
                return false;
            }
        }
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
        // an active item is never spare: it was bought for this lineup
        let spare = (0..SHOP.len())
            .filter(|&k| active_slot(k).is_none() && k != WATCHLIGHT)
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
            // only a raid on the core itself is worth the gold and the cooldown
            let core = self.units[core_index(team)].pos;
            let raid = (0..10)
                .filter(|&j| {
                    self.units[j].team != team
                        && self.alive(j)
                        && !self.hidden(j, team)
                        && core.distance(self.units[j].pos) < 1200.
                })
                .count();
            let allies_up = (0..10)
                .filter(|&j| self.units[j].team == team && self.alive(j))
                .count();
            // buyback is kept for the base: a raid we cannot hold without us
            if (raid >= 2 && raid > allies_up) || (raid >= 1 && wait > 20.) {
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
    fn bots_buy_watchlights_and_plant_them_at_the_ward_spots() {
        let mut g = Game::with_seed(0, 11);
        g.inner.autopilot = true;
        let mut planted: [Vec<Vec2>; 2] = [vec![], vec![]];
        let mut seen = g.inner.cue_seq;
        while g.time < 720. && g.winner.is_none() {
            g.step(0.1);
            for c in g.cues_since(seen) {
                if let Cue::Plant { src } = c.cue {
                    planted[g.units[src].team].push(c.pos);
                }
            }
            seen = g.inner.cue_seq;
        }
        eprintln!(
            "wards by 12:00: planted {:?} {:?}, broken {:?}",
            planted[0], planted[1], g.inner.wards_broken
        );
        for t in 0..2 {
            assert!(planted[t].len() >= 2, "team {t} planted {} wards", planted[t].len());
            let spots: Vec<Vec2> = WARD_SPOTS.iter().map(|s| s.pos(t)).collect();
            for p in &planted[t] {
                assert!(
                    spots.iter().any(|s| s.distance(*p) < 80.),
                    "team {t} warded {p}, off every spot"
                );
            }
        }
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
    fn harassed_laners_hit_back_or_step_out() {
        let (mut g, _) = bots(11, 70.);
        let (bot, foe) = (1, 6);
        // an open patch of forest, away from creeps and towers
        let at = vec2(1500., 1500.);
        for i in [bot, foe] {
            g.units[i].hp = g.units[i].max_hp;
            let e = &mut g.inner.ex[i];
            e.retreat = false;
            e.swing = None;
            e.casting = None;
            e.task = None;
        }
        g.units[bot].hp = 0.8 * g.units[bot].max_hp;
        g.units[bot].pos = at;
        let reach = g.attack_reach(foe, bot);
        g.units[foe].pos = at + vec2(reach - 40., 0.);
        g.inner.ex[foe].order = Order::Attack(bot, g.units[bot].id);
        g.inner.ex[foe].hero_aggro = g.time;
        g.ai(bot);
        let fp = g.units[foe].pos;
        match g.inner.ex[bot].order {
            Order::Attack(t, _) => assert_eq!(t, foe, "answered the wrong target"),
            Order::Move(p) => assert!(
                p.distance(fp) > reach + 100.,
                "stepped only to {:.0} from the attacker (reach {reach:.0})",
                p.distance(fp)
            ),
            o => panic!("ignored the harass: {o:?}"),
        }
    }

    #[test]
    fn the_team_planner_defends_pushes_and_lets_late_towers_go() {
        let (mut g, _) = bots(11, 70.);
        g.inner.autopilot = false;
        g.time = 700.;
        // the Gloamwell stays down, so only the towers drive the plan
        g.inner.shrine.next = f32::INFINITY;
        let tower = tower_index(0, 0, 0);
        let tp = g.units[tower].pos;
        for i in 0..10 {
            g.units[i].hp = g.units[i].max_hp;
            g.inner.ex[i].retreat = false;
            g.inner.ex[i].task = None;
            g.units[i].pos = if i < 5 { fountain(0) } else { fountain(1) };
        }
        // two raiders at a Dawn outer tower: three defenders go, never the player
        g.units[5].pos = tp + vec2(200., 0.);
        g.units[6].pos = tp + vec2(0., 200.);
        g.plan_team(0);
        let defenders: Vec<usize> = (0..5)
            .filter(|&j| g.inner.ex[j].task.map(|t| t.0) == Some(Task::Defend(tower)))
            .collect();
        assert_eq!(defenders.len(), 3, "defenders {defenders:?}");
        assert!(!defenders.contains(&0), "the planner moved the player");
        // late on, an outer tower is let go...
        g.time = LATE_DEFENCE + 100.;
        for i in 0..5 {
            g.inner.ex[i].task = None;
        }
        g.plan_team(0);
        assert!((1..5).all(|j| g.inner.ex[j].task.is_none()), "late tower defence");
        // ...but a raid on the open core pulls every bot home
        let core = core_index(0);
        g.units[tower_index(0, 2, 0)].hp = 0.;
        g.units[tower_index(0, 2, 1)].hp = 0.;
        assert!(!g.invulnerable(core));
        g.units[5].pos = g.units[core].pos + vec2(300., 0.);
        g.plan_team(0);
        assert!((1..5).all(|j| g.inner.ex[j].task.map(|t| t.0) == Some(Task::Defend(core))));
        // two heroes up after a fight: the healthy bots push a Dusk structure
        for i in 0..10 {
            g.inner.ex[i].task = None;
            g.units[i].pos = if i < 5 { fountain(0) } else { fountain(1) };
        }
        g.units[8].hp = 0.;
        g.units[9].hp = 0.;
        g.plan_team(0);
        for j in 1..5 {
            match g.inner.ex[j].task {
                Some((Task::Push(s), _)) => assert_eq!(g.units[s].team, 1),
                t => panic!("bot {j} has task {t:?} with the numbers"),
            }
        }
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
