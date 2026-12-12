// Bot AI: lane assignment, laning, rotations and shopping.
// Included into sim.rs at module scope.

/// Seconds of disciplined laning before bots switch to the looser mid-game logic.
const LANING_END: f32 = 300.;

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
            if u.hp <= 0. || u.team != team || self.inner.ex[j].lane != lane {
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
        let side = vec2(-dir.y, dir.x);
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
        let h = self.hero_kind(i).unwrap();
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
        let near_enemy_hero = self.nearest(i, 550., |u| matches!(u.kind, Kind::Hero(_)));
        // retreat
        if hpf < if early { 0.35 } else { 0.28 } {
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
                    && self.units[j].pos.distance(pos) <= reach
                    && self.units[j].pos.distance(anchor) <= leash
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
            let commit = if early {
                // all-in only on a clearly won trade
                (ally >= enemy * 1.25 && tf < 0.45) || (tf < 0.2 && hpf > 0.5)
            } else {
                ally >= enemy
            };
            if commit && ((!tower_risk && !exposed) || dive_ok) {
                self.ai_spells(i, t);
                self.inner.ex[i].order = Order::Attack(t, self.units[t].id);
                return;
            }
            if enemy > ally * 1.3 && near_enemy_hero.is_some() {
                let away = pos + (f - pos).normalize() * 350.;
                self.inner.ex[i].order = Order::Move(away);
                return;
            }
            // early harass: short, staggered poke windows, then step back; never
            // under a tower or next to a big enemy wave that would turn on us
            if early && !tower_risk && !exposed && hpf > 0.5 && self.enemy_creeps_near(i) < 3 {
                let phase = (self.time + 1.3 * (i % 5) as f32) % 6.;
                let d = pos.distance(tp);
                if phase < 1.0 && d < range + 90. {
                    if mpf > 0.7 && h != 1 && d < 750. {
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
                    if h != 1 || mp.distance(pos) < 250. {
                        self.cast_by(i, 0, mp);
                    }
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
        let dmg = self.units[i].damage;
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
        const BUILD: [[usize; 15]; 3] = [
            [0, 2, 0, 1, 0, 3, 0, 1, 1, 1, 3, 2, 2, 2, 3],
            [0, 2, 0, 1, 0, 3, 0, 2, 2, 2, 3, 1, 1, 1, 3],
            [0, 1, 0, 2, 0, 3, 0, 1, 1, 1, 3, 2, 2, 2, 3],
        ];
        let h = self.hero_kind(i).unwrap();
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
