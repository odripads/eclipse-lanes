// The micro heroes (Bramgar and Vespera), the summons a player commands, and the
// multi-human seat rules. Included into sim.rs at module scope.

// ---------------------------------------------------------------- Bramgar

/// Summon Spirit Bear: health per rank (plus `BEAR_HP_LEVEL` per hero level
/// past 1 when summoned), attack damage, and move speed per rank.
pub const BEAR_HP: [f32; 4] = [1400., 1800., 2200., 2600.];
pub const BEAR_HP_LEVEL: f32 = 75.;
pub const BEAR_DAMAGE: [f32; 4] = [55., 70., 85., 100.];
pub const BEAR_SPEED: [f32; 4] = [360., 375., 390., 410.];
/// The bear's melee reach, and the gold its killer earns.
pub const BEAR_RANGE: f32 = 85.;
pub const BEAR_BOUNTY: usize = 150;
/// Summon Spirit Bear's cooldown: recasting it while the bear lives recalls it to
/// Bramgar (not within `BEAR_RECALL_LOCK` seconds of a hero or tower hurting it);
/// a slain bear takes the full `BEAR_RESUMMON_CD` to come back.
pub const BEAR_RECALL_CD: f32 = 12.;
pub const BEAR_RECALL_LOCK: f32 = 3.;
pub const BEAR_RESUMMON_CD: f32 = 60.;
/// Entangling Claws (the bear; Bramgar in True Form): the chance a hit roots,
/// the cooldown between roots, and the root per Summon Spirit Bear rank.
pub const CLAWS: (f32, f32) = (0.2, 5.);
pub const CLAWS_ROOT: [f32; 4] = [1.2, 1.6, 2.0, 2.4];
/// Demolish: the bear's attacks deal this much more to structures.
pub const DEMOLISH: f32 = 0.35;
/// Spirit Link: seconds, attack speed and the shared lifesteal per rank.
pub const LINK_TIME: [f32; 4] = [10., 11., 12., 13.];
pub const LINK_AS: [f32; 4] = [0.3, 0.45, 0.6, 0.75];
pub const LINK_STEAL: [f32; 4] = [0.2, 0.25, 0.3, 0.35];
/// Savage Roar: radius round Bramgar and round his bear, fear and damage per rank.
pub const ROAR_RADIUS: f32 = 375.;
pub const ROAR_FEAR: [f32; 4] = [1.4, 1.8, 2.2, 2.6];
pub const ROAR_DAMAGE: [f32; 4] = [50., 75., 100., 125.];
/// True Form: seconds, bonus health and armour per rank, melee reach and cleave.
pub const TRUE_FORM_TIME: [f32; 4] = [30., 35., 40., 40.];
pub const TRUE_FORM_HP: [f32; 4] = [450., 750., 1050., 1050.];
pub const TRUE_FORM_ARMOR: [f32; 4] = [8., 12., 16., 16.];
pub const TRUE_FORM_RANGE: f32 = 110.;
pub const TRUE_FORM_CLEAVE: f32 = 0.35;

// ---------------------------------------------------------------- Vespera

/// Grave Chill: move and attack slow per rank (stolen for Vespera and her
/// Familiars), seconds, and how near a Familiar shares the stolen speed.
pub const CHILL_SLOW: [f32; 4] = [0.22, 0.26, 0.3, 0.34];
pub const CHILL_AS: [f32; 4] = [0.35, 0.5, 0.65, 0.8];
pub const CHILL_TIME: f32 = 5.;
pub const CHILL_SHARE: f32 = 1200.;
/// Soul Assumption: a charge per `SOUL_STEP` damage heroes take within
/// `SOUL_NEAR` of her, the most charges per rank, and the bolt's damage.
pub const SOUL_NEAR: f32 = 1300.;
pub const SOUL_STEP: f32 = 160.;
pub const SOUL_CAP: [usize; 4] = [3, 4, 5, 6];
pub const SOUL_BASE: f32 = 80.;
pub const SOUL_PER: f32 = 75.;
pub const SOUL_AP: f32 = 0.6;
/// Gravekeeper's Cloak: layers, seconds for one to return per rank, the damage
/// each layer cuts per rank, the smallest hit it answers, and how near a
/// Familiar shelters under it.
pub const CLOAK_LAYERS: usize = 4;
pub const CLOAK_RECHARGE: [f32; 4] = [8., 7., 6., 5.];
pub const CLOAK_CUT: [f32; 4] = [0.12, 0.15, 0.18, 0.2];
pub const CLOAK_MIN_HIT: f32 = 30.;
pub const CLOAK_REACH: f32 = 900.;
/// Summon Familiars: two lasting, flying stone Familiars: health and damage
/// per rank, speed, attack period and range, and their bounty.
pub const FAMILIARS: usize = 2;
pub const FAMILIAR_HP: [f32; 4] = [550., 750., 950., 950.];
pub const FAMILIAR_DAMAGE: [f32; 4] = [45., 65., 85., 85.];
pub const FAMILIAR_SPEED: f32 = 420.;
pub const FAMILIAR_PERIOD: f32 = 1.;
pub const FAMILIAR_RANGE: f32 = 380.;
pub const FAMILIAR_BOUNTY: usize = 100;
/// Stone Form (a Familiar's own ability, `Game::unit_special_by`): the drop
/// before the slam, its radius, stun and damage per Summon Familiars rank, the
/// seconds of stone (invulnerable, healing to full), and its cooldown.
pub const STONE_DROP: f32 = 0.5;
pub const STONE_RADIUS: f32 = 325.;
pub const STONE_STUN: [f32; 4] = [1.2, 1.4, 1.6, 1.6];
pub const STONE_DAMAGE: [f32; 4] = [120., 160., 200., 200.];
pub const STONE_TIME: f32 = 4.;
pub const STONE_CD: f32 = 16.;

impl Game {
    // ------------------------------------------------------------ seats

    /// Hero slot `i` is played by a human: in `State::human_mask` and the
    /// autopilot off. The bots drive every other hero.
    pub fn is_human(&self, i: usize) -> bool {
        i < 10 && !self.inner.autopilot && self.inner.human_mask & (1 << i) != 0
    }

    /// Choose which hero slots humans play (bit `i` for unit `i`).
    pub fn set_human_mask(&mut self, mask: u16) {
        self.inner.human_mask = mask & 0x3FF;
        for i in 0..10 {
            if !self.is_human(i) {
                // a seat handed to the bots: they decide on the next tick
                self.inner.ex[i].ai_t = self.inner.ex[i].ai_t.min(0.05);
            }
        }
    }

    /// Start over with a fixed lineup (`hero_ids[0..5]` Dawn, `[5..10]` Dusk),
    /// the hero slots in `human_mask` played by humans.
    pub fn set_roster(&mut self, hero_ids: [usize; 10], human_mask: u16, practice: bool, seed: u64) {
        let n = HEROES.len();
        let mut picks = hero_ids.map(|h| h % n);
        // no hero twice: a repeat takes the first hero not yet in the lineup
        for k in 0..10 {
            if picks[..k].contains(&picks[k]) {
                picks[k] = (0..n).find(|h| !picks.contains(h)).unwrap_or(picks[k]);
            }
        }
        *self = Game::with_lineup(picks, seed);
        self.inner.practice = practice;
        self.set_human_mask(human_mask);
        // the lanes are dealt again for the humans now in place (each team's first
        // human seat keeps the middle lane)
        self.deal_roles();
    }

    /// Human hero `i` sets (or clears) its quick-buy goal: `set_goal` for any seat.
    pub fn set_goal_for(&mut self, i: usize, k: Option<usize>) -> bool {
        let ok = self.set_goal_by(i, k);
        if ok && k.is_some() && self.is_human(i) && self.inner.purse[i].auto_buy {
            self.auto_buy_for(i);
        }
        ok
    }

    /// The first human hero slot on `team` (the seat a team view is drawn for), else
    /// that team's first hero.
    pub fn seat_of_team(&self, team: usize) -> usize {
        let first = if team == 0 { 0 } else { 5 };
        (first..first + 5)
            .find(|&i| self.is_human(i))
            .unwrap_or(first)
    }

    /// Test and tooling helper: hero `i` gains `xp` experience at once.
    pub fn grant_xp(&mut self, i: usize, xp: f32) {
        if i < 10 && self.hero_kind(i).is_some() {
            self.give_xp(i, xp.max(0.));
        }
    }

    /// Unit `i`'s attack (windup, backswing, missile speed): Bramgar in True
    /// Form strikes in melee, a Familiar throws a stone.
    pub fn unit_attack_profile(&self, i: usize) -> (f32, f32, f32) {
        let k = self.units[i].kind;
        let (point, back, missile) = attack_profile(k);
        match self.inner.ex.get(i) {
            Some(e) if e.bear_form > 0. => (point, back, 0.),
            Some(e) if e.summon_kind == Some(SummonKind::Familiar) => (0.35, 0.3, 1000.),
            _ => (point, back, missile),
        }
    }

    /// The ability slot hero `src` is resolving now (`NO_SLOT` otherwise).
    fn ctx_slot(&self, src: usize) -> usize {
        match self.inner.spell_ctx {
            Some((c, s)) if c == src => s,
            _ => NO_SLOT,
        }
    }

    // ------------------------------------------------------------ summons

    /// Unit `i` flies (Vespera's Familiars): straight over trees and cliffs.
    pub fn flies(&self, i: usize) -> bool {
        self.inner
            .ex
            .get(i)
            .is_some_and(|e| e.summon_kind == Some(SummonKind::Familiar))
    }

    /// What summon unit `i` is (None for anything else, or a dead one).
    pub fn summon_kind(&self, i: usize) -> Option<SummonKind> {
        self.inner
            .ex
            .get(i)
            .filter(|_| self.units[i].hp > 0.)
            .and_then(|e| e.summon_kind)
    }

    /// Hero `i`'s living Spirit Bear.
    pub fn spirit_bear(&self, i: usize) -> Option<usize> {
        (FIRST_MINION..self.units.len()).find(|&j| {
            self.inner.ex[j].owner == Some(i)
                && self.inner.ex[j].summon_kind == Some(SummonKind::SpiritBear)
                && self.alive(j)
        })
    }

    /// Hero `i`'s living Familiars.
    pub fn familiars(&self, i: usize) -> Vec<usize> {
        (FIRST_MINION..self.units.len())
            .filter(|&j| {
                self.inner.ex[j].owner == Some(i)
                    && self.inner.ex[j].summon_kind == Some(SummonKind::Familiar)
                    && self.alive(j)
            })
            .collect()
    }

    /// The living summons hero `hero`'s player may command.
    pub fn owned_controllables(&self, hero: usize) -> Vec<usize> {
        (FIRST_MINION..self.units.len())
            .filter(|&j| self.commands(hero, j))
            .collect()
    }

    /// Hero `hero` commands unit `j`: a living controllable summon of its own.
    pub fn commands(&self, hero: usize, j: usize) -> bool {
        j >= 10
            && j < self.units.len()
            && self.alive(j)
            && self.inner.ex[j].controllable
            && self.inner.ex[j].owner == Some(hero)
    }

    /// Order hero `hero`'s summon `j` to walk (or attack-move) to `p`. It keeps
    /// to that order, and stays where it ends, until a Stop.
    pub fn order_unit_ground_by(&mut self, hero: usize, j: usize, p: Vec2, attack_move: bool) -> bool {
        if !self.commands(hero, j) {
            return false;
        }
        let from = self.units[j].pos;
        let p = p.clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
        let goal = if self.flies(j) { p } else { self.ground(from, p) };
        self.interrupt(j);
        let e = &mut self.inner.ex[j];
        e.order = if attack_move {
            Order::AttackMove(goal)
        } else {
            Order::Move(goal)
        };
        e.target = None;
        e.plan = Plan::default();
        e.manual = true;
        true
    }

    /// Order hero `hero`'s summon `j` to attack unit `t` (sim id `id`).
    pub fn order_unit_attack_by(&mut self, hero: usize, j: usize, t: usize, id: usize) -> bool {
        if !self.commands(hero, j) || !self.valid((t, id)) || t == j {
            return false;
        }
        let team = self.units[j].team;
        if !self.targetable(t, team) || self.hidden(t, team) {
            return false;
        }
        self.interrupt(j);
        let e = &mut self.inner.ex[j];
        e.order = Order::Attack(t, id);
        e.target = Some((t, id));
        e.plan = Plan::default();
        e.manual = true;
        true
    }

    /// Stop hero `hero`'s summon `j`: it drops the order and goes back to its
    /// owner's side.
    pub fn order_unit_stop_by(&mut self, hero: usize, j: usize) -> bool {
        if !self.commands(hero, j) {
            return false;
        }
        self.interrupt(j);
        let e = &mut self.inner.ex[j];
        e.order = Order::Idle;
        e.target = None;
        e.plan = Plan::default();
        e.manual = false;
        true
    }

    /// Hold hero `hero`'s summon `j` where it stands: it attacks only what comes
    /// into its reach.
    pub fn order_unit_hold_by(&mut self, hero: usize, j: usize) -> bool {
        if !self.commands(hero, j) {
            return false;
        }
        self.interrupt(j);
        let e = &mut self.inner.ex[j];
        e.order = Order::HoldPosition;
        e.target = None;
        e.plan = Plan::default();
        e.manual = true;
        true
    }

    /// The summon's own ability: a Familiar's Stone Form, or the Spirit Bear's
    /// recall to Bramgar (on Summon Spirit Bear's cooldown).
    pub fn unit_special_by(&mut self, hero: usize, j: usize) -> bool {
        if !self.commands(hero, j) || self.winner.is_some() {
            return false;
        }
        match self.inner.ex[j].summon_kind {
            Some(SummonKind::Familiar) => self.stone_form(j),
            Some(SummonKind::SpiritBear) => {
                if !self.alive(hero) || self.units[hero].cd[0] > 0. || self.inner.ex[hero].stun > 0.
                {
                    return false;
                }
                if !self.bear_recall(hero, j) {
                    return false;
                }
                let cdr = self.cdr(hero);
                self.units[hero].cd[0] = BEAR_RECALL_CD * cdr;
                true
            }
            _ => false,
        }
    }

    /// Familiar `j` drops into Stone Form: `STONE_DROP` later it slams down.
    fn stone_form(&mut self, j: usize) -> bool {
        let e = &self.inner.ex[j];
        if e.stone_cd > 0. || e.stone_drop > 0. || e.stone_form > 0. || e.stun > 0. {
            return false;
        }
        self.interrupt(j);
        let e = &mut self.inner.ex[j];
        e.stone_drop = STONE_DROP;
        e.stone_cd = STONE_CD;
        let (p, team) = (self.units[j].pos, self.units[j].team);
        self.fx(p, p, STONE_RADIUS, team, STONE_DROP, 16);
        true
    }

    /// Familiar `j` lands in stone: stuns and hurts enemies round it, then stays
    /// invulnerable, healing to full, for `STONE_TIME`.
    fn stone_slam(&mut self, j: usize) {
        let owner = self.inner.ex[j].owner.unwrap_or(j);
        let rank = self.inner.ex[j].stone_rank.clamp(1, 4);
        let (pos, team) = (self.units[j].pos, self.units[j].team);
        let ctx = self.inner.spell_ctx.replace((owner, 3));
        for t in self.aoe_targets(team, pos, STONE_RADIUS) {
            if is_struct(self.units[t].kind) {
                continue;
            }
            self.damage(j, t, STONE_DAMAGE[rank - 1], true);
            if self.alive(t) {
                self.stun(t, STONE_STUN[rank - 1]);
            }
        }
        self.inner.spell_ctx = ctx;
        self.inner.ex[j].stone_form = STONE_TIME;
        self.fx(pos, pos, STONE_RADIUS, team, 0.6, 18);
        self.fx(pos, pos, 60., team, 0.5, 7);
        if owner < 10 {
            self.cue(pos, Cue::SpellImpact { src: owner, slot: 3 });
        }
    }

    /// Bramgar (`i`) calls his bear `b` to his side. Refused while a hero or a
    /// tower hurt it within `BEAR_RECALL_LOCK`.
    fn bear_recall(&mut self, i: usize, b: usize) -> bool {
        let struck = self.inner.ex[b].struck_at;
        if struck > 0. && self.time - struck < BEAR_RECALL_LOCK {
            return false;
        }
        let pos = self.units[i].pos;
        let f = self.units[i].facing;
        let side = vec2(-f.y, f.x);
        let to = landing(pos, pos + side * 100., 140.);
        let (from, team) = (self.units[b].pos, self.units[b].team);
        self.fx(from, from, 50., team, 0.5, 14);
        self.fx(to, to, 50., team, 0.5, 14);
        self.relocate(b, to, true);
        self.interrupt(b);
        let e = &mut self.inner.ex[b];
        e.manual = false;
        e.order = Order::Idle;
        true
    }

    /// Who is credited with a kill landed by `killer`: a Spirit Bear's or a
    /// Familiar's living master, else `killer` itself.
    fn micro_killer(&self, killer: usize) -> usize {
        match self.inner.ex.get(killer) {
            Some(e) if matches!(
                e.summon_kind,
                Some(SummonKind::SpiritBear) | Some(SummonKind::Familiar)
            ) =>
            {
                e.owner
                    .filter(|&o| o < 10 && self.units[o].team == self.units[killer].team)
                    .unwrap_or(killer)
            }
            _ => killer,
        }
    }

    /// A summon died: a slain Spirit Bear puts Summon Spirit Bear on its full
    /// cooldown.
    fn summon_died(&mut self, v: usize) {
        if self.inner.ex[v].summon_kind == Some(SummonKind::SpiritBear) {
            if let Some(o) = self.inner.ex[v].owner.filter(|&o| o < 10) {
                let cd = BEAR_RESUMMON_CD * self.cdr(o);
                self.units[o].cd[0] = self.units[o].cd[0].max(cd);
            }
        }
    }

    /// A commanded summon carries out its player's order (`Ex::manual`).
    fn act_manual(&mut self, i: usize, dt: f32) {
        let team = self.units[i].team;
        let fits = |g: &Game, t: (usize, usize), r: f32| {
            g.valid(t) && g.targetable(t.0, team) && !g.hidden(t.0, team) && g.edge(i, t.0) < r
        };
        let pos = self.units[i].pos;
        match self.inner.ex[i].order {
            Order::Move(p) => {
                self.interrupt(i);
                if pos.distance(p) < 8. {
                    self.inner.ex[i].order = Order::Idle;
                } else {
                    self.move_to(i, p, dt);
                }
            }
            Order::Attack(t, id) => {
                if fits(self, (t, id), 2500.) {
                    self.engage(i, t, dt);
                } else {
                    self.interrupt(i);
                    self.inner.ex[i].order = Order::Idle;
                    self.inner.ex[i].target = None;
                }
            }
            Order::AttackMove(p) => {
                let keep = self.inner.ex[i].target.filter(|&t| fits(self, t, 600.));
                let t = keep.or_else(|| self.nearest(i, 450., |_| true).map(|j| self.tag(j)));
                self.inner.ex[i].target = t;
                if let Some((t, _)) = t {
                    self.engage(i, t, dt);
                } else {
                    self.interrupt(i);
                    if pos.distance(p) < 8. {
                        self.inner.ex[i].order = Order::Idle;
                    } else {
                        self.move_to(i, p, dt);
                    }
                }
            }
            Order::HoldPosition => {
                let r = self.units[i].range + 30.;
                let keep = self.inner.ex[i].target.filter(|&t| fits(self, t, r));
                let t = keep.or_else(|| self.nearest(i, r, |_| true).map(|j| self.tag(j)));
                self.inner.ex[i].target = t;
                match t {
                    Some((t, _)) => {
                        self.attack(i, t);
                    }
                    None => self.interrupt(i),
                }
            }
            _ => {
                // done with its order: it holds that ground, fighting what comes near
                let keep = self.inner.ex[i].target.filter(|&t| fits(self, t, 600.));
                let t = keep.or_else(|| self.nearest(i, 450., |_| true).map(|j| self.tag(j)));
                self.inner.ex[i].target = t;
                match t {
                    Some((t, _)) => self.engage(i, t, dt),
                    None => self.interrupt(i),
                }
            }
        }
    }

    // ------------------------------------------------------------ status

    /// Fear unit `j` away from `from` for `t` seconds (Savage Roar).
    fn fear(&mut self, j: usize, src: usize, from: Vec2, t: f32) {
        let k = self.units[j].kind;
        if is_struct(k)
            || matches!(k, Kind::Boss | Kind::Ward | Kind::Courier)
            || !self.alive(j)
            || self.inner.ex[j].aloft > 0.
        {
            return;
        }
        let t = t + self.ctx_duration();
        self.note_disable(j, false);
        self.interrupt(j);
        self.cancel_cast(j);
        self.break_channel(j);
        self.assist_tag(src, j);
        let e = &mut self.inner.ex[j];
        e.fear = e.fear.max(t);
        e.fear_from = from;
        e.target = None;
    }

    /// A feared unit runs from what scared it (before its own logic, every tick).
    fn act_feared(&mut self, i: usize, dt: f32) -> bool {
        let e = &self.inner.ex[i];
        if e.fear <= 0. || is_struct(self.units[i].kind) {
            return false;
        }
        let from = e.fear_from;
        self.interrupt(i);
        self.cancel_cast(i);
        let pos = self.units[i].pos;
        let away = (pos - from)
            .try_normalize()
            .unwrap_or(self.units[i].facing);
        self.move_to(i, pos + away * 200., dt);
        true
    }

    /// Unit `i`'s timers for these heroes: fear, chill, claws, True Form, Spirit
    /// Link, Stone Form and the Cloak's layers.
    fn tick_micro(&mut self, i: usize, dt: f32) {
        let e = &mut self.inner.ex[i];
        let tick = |v: &mut f32| *v = (*v - dt).max(0.);
        tick(&mut e.fear);
        tick(&mut e.chill);
        if e.chill <= 0. {
            e.chill_as = 0.;
        }
        tick(&mut e.claws_cd);
        tick(&mut e.stone_cd);
        tick(&mut e.link);
        if e.link <= 0. {
            e.link_share = 0.;
        }
        if e.bear_form > 0. {
            e.bear_form -= dt;
            if e.bear_form <= 0. {
                e.bear_form = 0.;
                e.bear_hp = 0.;
                self.recompute(i);
            }
        }
        let e = &mut self.inner.ex[i];
        if e.stone_drop > 0. {
            e.stone_drop -= dt;
            if e.stone_drop <= 0. {
                e.stone_drop = 0.;
                if self.alive(i) {
                    self.stone_slam(i);
                }
            }
        }
        let e = &mut self.inner.ex[i];
        if e.stone_form > 0. {
            e.stone_form = (e.stone_form - dt).max(0.);
            let full = self.units[i].max_hp;
            self.heal(i, full / STONE_TIME * dt);
        }
        if i < 10 && self.units[i].kind == Kind::Hero(15) && self.alive(i) {
            let e = &mut self.inner.ex[i];
            let rank = e.ranks[2];
            if rank > 0 && e.cloak_layers < CLOAK_LAYERS {
                let recharge = CLOAK_RECHARGE[(rank - 1).min(3)];
                if e.cloak_t <= 0. {
                    e.cloak_t = recharge;
                }
                e.cloak_t -= dt;
                if e.cloak_t <= 1e-4 {
                    e.cloak_layers += 1;
                    e.cloak_t = if e.cloak_layers < CLOAK_LAYERS {
                        recharge
                    } else {
                        0.
                    };
                }
            }
        }
    }

    /// Gravekeeper's Cloak: an enemy hero's hit `a` on Vespera (or a Familiar
    /// sheltering near her) as the layers cut it; a hit on her strips a layer.
    pub(crate) fn cloak(&mut self, tgt: usize, a: f32) -> f32 {
        if a <= CLOAK_MIN_HIT {
            return a;
        }
        let v = if tgt < 10 && self.units[tgt].kind == Kind::Hero(15) {
            tgt
        } else if self.inner.ex[tgt].summon_kind == Some(SummonKind::Familiar) {
            match self.inner.ex[tgt].owner {
                Some(o)
                    if o < 10
                        && self.units[o].kind == Kind::Hero(15)
                        && self.alive(o)
                        && self.units[o].pos.distance(self.units[tgt].pos) <= CLOAK_REACH =>
                {
                    o
                }
                _ => return a,
            }
        } else {
            return a;
        };
        let e = &mut self.inner.ex[v];
        let rank = e.ranks[2];
        if rank == 0 || e.cloak_layers == 0 {
            return a;
        }
        let r = (rank - 1).min(3);
        let cut = (e.cloak_layers as f32 * CLOAK_CUT[r]).min(0.8);
        if tgt == v {
            e.cloak_layers -= 1;
            if e.cloak_t <= 0. {
                e.cloak_t = CLOAK_RECHARGE[r];
            }
        }
        a * (1. - cut)
    }

    /// Soul Assumption: hero `tgt` took `a` damage; every Vespera near it
    /// stores it toward her next soul charge.
    pub(crate) fn gather_souls(&mut self, tgt: usize, a: f32) {
        let at = self.units[tgt].pos;
        for v in 0..10.min(self.units.len()) {
            if self.units[v].kind != Kind::Hero(15) || !self.alive(v) {
                continue;
            }
            let rank = self.inner.ex[v].ranks[1];
            if rank == 0 || self.units[v].pos.distance(at) > SOUL_NEAR {
                continue;
            }
            let cap = SOUL_CAP[(rank - 1).min(3)];
            let e = &mut self.inner.ex[v];
            e.soul_dmg += a;
            while e.soul_dmg >= SOUL_STEP {
                e.soul_dmg -= SOUL_STEP;
                e.soul_charges = (e.soul_charges + 1).min(cap);
            }
            if e.soul_charges >= cap {
                e.soul_dmg = 0.;
            }
        }
    }

    /// The most soul charges hero `i` can store (0 without Soul Assumption).
    pub fn soul_cap(&self, i: usize) -> usize {
        match self.inner.ex.get(i).map_or(0, |e| e.ranks[1]) {
            0 => 0,
            r if self.units[i].kind == Kind::Hero(15) => SOUL_CAP[(r - 1).min(3)],
            _ => 0,
        }
    }

    /// After a basic attack from `src` dealt `dealt` to `tgt`: Spirit Link's
    /// shared lifesteal and Entangling Claws.
    fn micro_on_hit(&mut self, src: usize, tgt: usize, dealt: f32) {
        if dealt <= 0. || self.winner.is_some() {
            return;
        }
        let e = &self.inner.ex[src];
        let bear = e.summon_kind == Some(SummonKind::SpiritBear);
        if e.link > 0. && e.link_share > 0. {
            let share = e.link_share;
            let partner = if bear {
                e.owner
            } else if src < 10 {
                self.spirit_bear(src)
            } else {
                None
            };
            if let Some(p) = partner.filter(|&p| self.alive(p)) {
                self.heal(p, dealt * share);
            }
        }
        let e = &self.inner.ex[src];
        let rank = if bear {
            e.stone_rank
        } else if src < 10 && self.units[src].kind == Kind::Hero(14) && e.bear_form > 0. {
            e.ranks[0].max(1)
        } else {
            0
        };
        let tk = self.units[tgt].kind;
        if rank == 0
            || e.claws_cd > 0.
            || is_struct(tk)
            || tk == Kind::Boss
            || !self.alive(tgt)
            || !self.alive(src)
        {
            return;
        }
        if self.rand() < CLAWS.0 {
            self.inner.ex[src].claws_cd = CLAWS.1;
            self.root(tgt, CLAWS_ROOT[rank.clamp(1, 4) - 1]);
            let (at, team) = (self.units[tgt].pos, self.units[src].team);
            self.fx(at, at, 40., team, 0.5, 8);
            if let Some(h) = self.summon_owner(src).or((src < 10).then_some(src)) {
                self.assist_tag(h, tgt);
            }
        }
    }

    // ------------------------------------------------------------ the spells

    /// Bramgar's and Vespera's abilities: the cooldown to set, or None to refuse
    /// the cast (nothing is spent).
    #[allow(clippy::too_many_arguments)]
    fn fire_micro(
        &mut self,
        i: usize,
        h: usize,
        slot: usize,
        rank: usize,
        p: Vec2,
        target: Option<usize>,
        ap: f32,
    ) -> Option<f32> {
        let rv = |v: [f32; 4]| v[(rank - 1).min(3)];
        let pos = self.units[i].pos;
        let team = self.units[i].team;
        let face = (p - pos).try_normalize().unwrap_or(self.units[i].facing);
        let cool = SPELLS[h][slot].3;
        match (h, slot) {
            (14, 0) => {
                if let Some(b) = self.spirit_bear(i) {
                    return self.bear_recall(i, b).then_some(cool);
                }
                let at = landing(pos, pos + face * 110., 140.);
                let lvl = self.units[i].level.max(1);
                let hp = rv(BEAR_HP) + BEAR_HP_LEVEL * (lvl - 1) as f32;
                let j = self.summon_as(i, at, hp, rv(BEAR_DAMAGE), f32::INFINITY, SummonKind::SpiritBear);
                self.units[j].range = BEAR_RANGE;
                self.inner.ex[j].stone_rank = rank;
                self.fx(at, at, 70., team, 0.6, 12);
                Some(cool)
            }
            (14, 1) => {
                let t = rv(LINK_TIME);
                let full = t + self.ctx_duration();
                let (atk, steal) = (rv(LINK_AS), rv(LINK_STEAL));
                let bear = self.spirit_bear(i);
                for u in std::iter::once(i).chain(bear) {
                    self.haste(u, i * 4 + slot, t, 0., atk);
                    let e = &mut self.inner.ex[u];
                    e.frenzy = e.frenzy.max(full);
                    e.lifesteal = steal;
                    e.link = full;
                    e.link_share = steal;
                }
                let to = bear.map_or(pos, |b| self.units[b].pos);
                self.fx(pos, to, 40., team, 0.5, 2);
                Some(cool)
            }
            (14, 2) => {
                let dmg = rv(ROAR_DAMAGE) + 0.5 * ap;
                let t = rv(ROAR_FEAR);
                let mut centres = vec![pos];
                if let Some(b) = self.spirit_bear(i) {
                    centres.push(self.units[b].pos);
                }
                let mut struck: Vec<usize> = vec![];
                for &c in &centres {
                    for j in self.aoe_targets(team, c, ROAR_RADIUS) {
                        if is_struct(self.units[j].kind) || struck.contains(&j) {
                            continue;
                        }
                        struck.push(j);
                        self.damage(i, j, dmg, true);
                        if self.alive(j) {
                            self.fear(j, i, c, t);
                            let q = self.units[j].pos;
                            self.fx(q, q, 40., team, 0.5, 9);
                        }
                    }
                    self.fx(c, c, ROAR_RADIUS, team, 0.5, 3);
                }
                Some(cool)
            }
            (14, 3) => {
                let t = rv(TRUE_FORM_TIME) + self.ctx_duration();
                let e = &mut self.inner.ex[i];
                e.bear_form = t;
                e.bear_hp = rv(TRUE_FORM_HP);
                e.armor = e.armor.max(rv(TRUE_FORM_ARMOR));
                e.armor_t = e.armor_t.max(t);
                e.cleave = e.cleave.max(t);
                e.cleave_pct = TRUE_FORM_CLEAVE;
                self.recompute(i);
                self.fx(pos, pos, 220., team, 0.7, 4);
                self.fx(pos, pos, 80., team, 0.6, 12);
                Some(cool)
            }
            (15, 0) => {
                let t = target?;
                let tp = self.units[t].pos;
                let (slow, atk) = (rv(CHILL_SLOW), rv(CHILL_AS));
                self.assist_tag(i, t);
                self.slow(t, CHILL_TIME, slow);
                let full = CHILL_TIME + self.ctx_duration();
                if !is_struct(self.units[t].kind) {
                    let e = &mut self.inner.ex[t];
                    e.chill = e.chill.max(full);
                    e.chill_as = e.chill_as.max(atk);
                }
                self.haste(i, i * 4 + slot, CHILL_TIME, slow, atk);
                for f in self.familiars(i) {
                    if self.units[f].pos.distance(pos) <= CHILL_SHARE {
                        self.haste(f, i * 4 + slot, CHILL_TIME, slow, atk);
                    }
                }
                self.fx(tp, tp, 60., team, 0.6, 20);
                self.fx(tp, pos, 0., team, 0.4, 19);
                Some(cool)
            }
            (15, 1) => {
                let t = target?;
                let tp = self.units[t].pos;
                let charges = self.inner.ex[i].soul_charges;
                let e = &mut self.inner.ex[i];
                e.soul_bolt = rv([SOUL_BASE; 4]) + SOUL_PER * charges as f32 + SOUL_AP * ap;
                e.soul_charges = 0;
                self.launch(i, 1, rank, tp, Some(t), 1100., 19);
                Some(cool)
            }
            (15, 3) => {
                for f in self.familiars(i) {
                    self.unsummon(f);
                }
                let side = vec2(-face.y, face.x);
                for k in 0..FAMILIARS {
                    let off = if k == 0 { side } else { -side };
                    let at = (pos + off * 120. + face * 40.)
                        .clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
                    let j = self.summon_as(
                        i,
                        at,
                        rv(FAMILIAR_HP),
                        rv(FAMILIAR_DAMAGE),
                        f32::INFINITY,
                        SummonKind::Familiar,
                    );
                    self.units[j].range = FAMILIAR_RANGE;
                    self.inner.ex[j].stone_rank = rank;
                    self.fx(at, at, 60., team, 0.6, 12);
                }
                Some(cool)
            }
            _ => None,
        }
    }

    /// Vespera's soul bolt arrives.
    fn micro_missile_hit(&mut self, m: &Missile, tgt: Option<usize>) {
        if (m.hero, m.slot) != (15, 1) {
            return;
        }
        if let Some(t) = tgt {
            let dmg = self.inner.ex[m.src].soul_bolt;
            self.damage(m.src, t, dmg, true);
            self.fx(m.pos, m.pos, 50., m.team, 0.5, 19);
        }
    }

    // ------------------------------------------------------------ bots

    /// Bots and their summons: talents as they come, a bear called home from
    /// afar, Familiars set in stone among enemy heroes or to save themselves.
    fn bot_micro(&mut self, i: usize) {
        self.bot_pick_talents(i);
        let team = self.units[i].team;
        if let Some(b) = self.spirit_bear(i) {
            let far = self.units[b].pos.distance(self.units[i].pos) > 1800.;
            if far && self.units[i].cd[0] <= 0. && self.alive(i) && self.bear_recall(i, b) {
                let cdr = self.cdr(i);
                self.units[i].cd[0] = BEAR_RECALL_CD * cdr;
            }
        }
        for f in self.familiars(i) {
            let e = &self.inner.ex[f];
            if e.stone_cd > 0. || e.stone_drop > 0. || e.stone_form > 0. {
                continue;
            }
            let at = self.units[f].pos;
            let foes = (0..10)
                .filter(|&j| {
                    self.units[j].team != team
                        && self.alive(j)
                        && !self.hidden(j, team)
                        && self.units[j].pos.distance(at) <= STONE_RADIUS * 0.8
                })
                .count();
            let hurt = self.units[f].hp < 0.3 * self.units[f].max_hp
                && self.time - self.inner.ex[f].hurt_at < 1.;
            if foes >= 1 || hurt {
                self.stone_form(f);
            }
        }
    }

    /// What a bot makes of Bramgar's and Vespera's abilities now: nothing to
    /// summon while the summons stand, no soul bolt on fewer than two charges.
    fn bot_use_micro(&self, i: usize, slot: usize, plan: Ai) -> Ai {
        match (self.hero_kind(i), slot) {
            (Some(14), 0) if self.spirit_bear(i).is_some() => Innate,
            (Some(15), 3) if !self.familiars(i).is_empty() => Innate,
            (Some(15), 1) if self.inner.ex[i].soul_charges < 2 => Innate,
            _ => plan,
        }
    }
}

#[cfg(test)]
pub(crate) mod micro_tests {
    use super::*;

    const DT: f32 = 1. / 30.;
    /// Open ground by the top lane, far from every structure.
    const SPOT: Vec2 = vec2(1500., 1500.);

    fn run(g: &mut Game, seconds: f32) {
        let end = g.time + seconds;
        while g.time < end - 1e-3 && g.winner.is_none() {
            g.step(DT);
        }
    }

    /// A fixed lineup with no creep waves and every bot frozen where it stands
    /// (it still takes hits); the player at `SPOT`.
    fn lab(picks: [usize; 10]) -> Game {
        let mut g = Game::with_lineup(picks, 5);
        g.inner.next_wave = f32::INFINITY;
        for i in 1..10 {
            g.inner.ex[i].ai_t = 1e6;
            g.inner.ex[i].stun = 1e6;
        }
        for u in g.units.iter_mut() {
            if matches!(u.kind, Kind::Tower | Kind::Core) {
                u.damage = 0.;
            }
        }
        g.units[0].pos = SPOT;
        g.update_sight();
        g
    }

    fn level_to(g: &mut Game, i: usize, level: usize) {
        while g.units[i].level < level {
            let need = Game::xp_needed(g.units[i].level) - g.xp(i);
            g.grant_xp(i, need + 0.5);
        }
    }

    /// Cast hero `i`'s `slot` at `p` (learned at `rank`, cooled down, with mana) and
    /// let its cast point pass.
    fn cast_at(g: &mut Game, i: usize, slot: usize, rank: usize, p: Vec2) -> bool {
        g.inner.ex[i].ranks[slot] = rank;
        g.units[i].cd[slot] = 0.;
        g.units[i].mana = g.units[i].max_mana;
        let ok = g.cast_order_by(i, slot, p);
        run(g, 0.5);
        ok
    }

    // ------------------------------------------------------------ level 30

    #[test]
    fn level_thirty_curve_points_talents_and_attributes() {
        // the curve: continuous at both joins, steeper after 15 and 25
        assert_eq!(Game::xp_needed(1), 315.);
        assert_eq!(Game::xp_needed(14), 2070.);
        assert_eq!(Game::xp_needed(15), 2205.);
        assert_eq!(Game::xp_needed(24), 4185.);
        assert_eq!(Game::xp_needed(25), 4405.);
        assert_eq!(Game::xp_needed(29), 6205.);
        assert!((14..29).all(|l| Game::xp_needed(l + 1) > Game::xp_needed(l)));
        assert_eq!(Game::growth_levels(1), 0.);
        assert_eq!(Game::growth_levels(18), 17.);
        assert!((Game::growth_levels(30) - (17. + 12. * LATE_GROWTH)).abs() < 1e-4);
        assert_eq!(R_LEVELS, [6, 12, 18]);
        assert_eq!(Game::rank_level(3, 1), 12);
        assert_eq!(Game::rank_level(3, 2), 18);

        let mut g = lab([3, 1, 2, 0, 4, 5, 6, 7, 8, 9]);
        let hp1 = g.units[0].max_hp;
        let mut seen_points = vec![];
        for lv in 2..=MAX_LEVEL {
            level_to(&mut g, 0, lv);
            let e = &g.inner.ex[0];
            seen_points.push((lv, e.talent_points, e.bonus_attrs));
            if lv == 9 {
                assert_eq!(e.talent_points, 0, "no talent before level 10");
            }
            if lv == 10 {
                assert_eq!(e.talent_points, 1);
                assert!(g.can_pick_talent(0, 0, 0) && g.can_pick_talent(0, 0, 1));
                assert!(!g.can_pick_talent(0, 1, 0), "tier 2 opens at 15");
            }
        }
        // never more than one level: XP past level 30 is kept off
        g.grant_xp(0, 1e7);
        assert_eq!(g.units[0].level, MAX_LEVEL);
        let e = &g.inner.ex[0];
        // 15 ability points in all: enough for every rank, no more
        let ranks: usize = e.ranks.iter().sum();
        assert_eq!(ranks + e.points, MAX_RANK.iter().sum::<usize>());
        assert_eq!(ranks + e.points, 15);
        // +3 to every attribute at 17, 19, 21-24 and 26
        assert_eq!(e.bonus_attrs, ATTR_LEVELS.len() * ATTR_BONUS);
        assert_eq!(e.bonus_attrs, 21);
        // the four picks never taken are opened by 27-30, and their points spent
        assert_eq!(e.talents, [3; 4]);
        assert_eq!(e.talent_points, 0);
        assert!(g.units[0].max_hp > hp1 + 1000.);
        // a hero that does pick: one side only, once a tier
        let mut g = lab([3, 1, 2, 0, 4, 5, 6, 7, 8, 9]);
        level_to(&mut g, 0, 25);
        assert_eq!(g.inner.ex[0].talent_points, 4);
        assert!(g.pick_talent(0, 1));
        assert!(!g.pick_talent(0, 0), "one side of a tier");
        assert!(g.pick_talent(1, 0) && g.pick_talent(2, 1) && g.pick_talent(3, 0));
        assert_eq!(g.inner.ex[0].talents, [2, 1, 2, 1]);
        assert_eq!(g.inner.ex[0].talent_points, 0);
        level_to(&mut g, 0, 30);
        assert_eq!(g.inner.ex[0].talents, [3; 4]);
        assert_eq!(g.inner.ex[0].talent_points, 0);
    }

    #[test]
    fn respawn_grows_gently_past_fifteen_and_caps() {
        let death = |level: usize, at: f32| {
            let mut g = lab([3, 1, 2, 0, 4, 5, 6, 7, 8, 9]);
            level_to(&mut g, 0, level);
            g.time = at;
            g.inner.ex[0].stun = 0.;
            let hp = g.units[0].hp;
            g.damage(5, 0, hp + 1e4, false);
            assert!(g.units[0].hp <= 0.);
            g.units[0].respawn
        };
        let r15 = death(15, 0.);
        let r16 = death(16, 0.);
        let r30 = death(30, 0.);
        assert!((r15 - 29.).abs() < 0.01, "{r15}");
        assert!((r16 - r15 - 0.8).abs() < 0.01, "{r16}");
        assert!((r30 - 41.).abs() < 0.01, "{r30}");
        assert!((death(30, 2000.) - RESPAWN_CAP).abs() < 0.01);
    }

    #[test]
    fn every_hero_has_four_tiers_of_working_talents() {
        assert_eq!(TALENTS.len(), HEROES.len());
        for h in 0..HEROES.len() {
            let others: Vec<usize> = (0..HEROES.len()).filter(|&k| k != h).take(9).collect();
            let picks = [
                h, others[0], others[1], others[2], others[3], others[4], others[5], others[6],
                others[7], others[8],
            ];
            for tier in 0..4 {
                let pair = &TALENTS[h][tier];
                assert!(!pair.left.label.is_empty() && pair.left.label != pair.right.label);
                for side in 0..2 {
                    let mut g = lab(picks);
                    level_to(&mut g, 0, TALENT_LEVELS[tier]);
                    let print = |g: &Game| {
                        let s = g.hero_stats(0);
                        let mut v = vec![
                            s.damage,
                            s.health,
                            s.mana,
                            s.speed,
                            s.lifesteal,
                            s.power,
                            s.strength,
                            s.agility,
                            s.intelligence,
                            s.armor,
                            s.attack_speed,
                            s.hp_regen,
                            s.mana_regen,
                            g.units[0].max_hp,
                            g.attack_damage(0),
                            g.speed(0),
                            g.talent_respawn(0),
                        ];
                        let (sh, sd) = g.talent_summon(0);
                        v.extend([sh, sd]);
                        for slot in 0..4 {
                            v.extend([
                                g.talent_duration(0, slot),
                                g.talent_spell_damage(0, slot),
                                g.talent_cooldown(0, slot),
                            ]);
                        }
                        v
                    };
                    let before = print(&g);
                    assert!(g.pick_talent(tier, side), "{} tier {tier}", HEROES[h]);
                    let after = print(&g);
                    assert_ne!(
                        before,
                        after,
                        "{} \"{}\" changes nothing",
                        HEROES[h],
                        pair.side(side).label
                    );
                }
            }
        }
    }

    #[test]
    fn bots_take_their_talents() {
        let mut g = Game::with_seed(14, 11);
        g.inner.autopilot = true;
        for i in 0..10 {
            level_to(&mut g, i, 25);
        }
        run(&mut g, 2.);
        for i in 0..10 {
            let e = &g.inner.ex[i];
            assert_eq!(e.talent_points, 0, "hero {i} left picks");
            assert!(e.talents.iter().all(|&t| t == 1 || t == 2), "{:?}", e.talents);
        }
    }

    /// Duration talents reach their abilities' buffs: Svardan's "+2s God's
    /// Strength" and the armour of Mogrul's Berserker's Call, not only its taunt.
    #[test]
    fn duration_talents_lengthen_gods_strength_and_the_calls_armour() {
        // (lineup, ability, its talent's tier (left side), seconds it adds)
        for (picks, slot, tier, extra) in [
            ([1, 0, 2, 3, 4, 5, 6, 7, 8, 9], 3, 3, 2.),
            ([7, 0, 1, 2, 3, 4, 5, 6, 8, 9], 2, 2, 0.5),
        ] {
            let buff = |talent: bool| {
                let mut g = lab(picks);
                level_to(&mut g, 0, 25);
                if talent {
                    g.inner.ex[0].talents[tier] = 1;
                    g.recompute(0);
                }
                assert!(cast_at(&mut g, 0, slot, 1, SPOT));
                let e = &g.inner.ex[0];
                if slot == 3 {
                    e.rage
                } else {
                    e.armor_t
                }
            };
            let (plain, talented) = (buff(false), buff(true));
            let h = picks[0];
            assert!(plain > 0., "{}: no buff", HEROES[h]);
            assert!(
                (talented - plain - extra).abs() < 0.05,
                "{} \"{}\": {plain}s, talented {talented}s",
                HEROES[h],
                TALENTS[h][tier].left.label
            );
        }
    }

    /// Frostbite and Sprout hurt for as long as they hold, their duration
    /// talents included.
    #[test]
    fn frostbite_and_sprout_hurt_for_as_long_as_they_hold() {
        // (lineup, ability, its "+0.5s" talent's tier (left side), its damage-over-time kind)
        for (picks, slot, tier, kind) in [
            ([2, 0, 1, 3, 4, 5, 6, 7, 8, 9], 2, 2, 20),
            ([6, 0, 1, 2, 3, 4, 5, 7, 8, 9], 0, 1, 8),
        ] {
            for talent in [false, true] {
                let mut g = lab(picks);
                if talent {
                    g.inner.ex[0].talents[tier] = 1;
                }
                let foe = 5;
                g.units[foe].pos = SPOT + vec2(300., 0.);
                g.update_sight();
                let at = g.units[foe].pos;
                assert!(cast_at(&mut g, 0, slot, 1, at));
                let held = g.inner.ex[foe].root;
                let hurt = g
                    .inner
                    .dots
                    .iter()
                    .find(|d| d.tgt == foe && d.kind == kind)
                    .map_or(0., |d| d.left);
                let name = SPELLS[picks[0]][slot].0;
                assert!(held > 0.5, "{name} talent={talent}: no root");
                assert!(
                    (hurt - held).abs() < 0.05,
                    "{name} talent={talent}: held {held}s, hurt {hurt}s"
                );
            }
        }
    }

    // ------------------------------------------------------------ Bramgar

    #[test]
    fn spirit_bear_rises_obeys_recalls_and_falls() {
        let mut g = lab([14, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert!(cast_at(&mut g, 0, 0, 2, SPOT + vec2(100., 0.)));
        let b = g.spirit_bear(0).expect("no bear");
        assert_eq!(g.summon_kind(b), Some(SummonKind::SpiritBear));
        assert_eq!(g.units[b].max_hp, BEAR_HP[1]);
        assert_eq!(g.units[b].damage, BEAR_DAMAGE[1]);
        assert_eq!(g.speed(b), BEAR_SPEED[1]);
        assert_eq!(g.owned_controllables(0), vec![b]);
        // recast refuses a second bear: Q is now its recall, on a short cooldown
        assert!(g.units[0].cd[0] > 0. && g.units[0].cd[0] <= BEAR_RECALL_CD);
        // walk it away on its own order: it goes and stays there
        let goal = SPOT + vec2(0., 700.);
        assert!(g.order_unit_ground_by(0, b, goal, false));
        run(&mut g, 3.);
        assert!(g.units[b].pos.distance(goal) < 60.);
        run(&mut g, 2.);
        assert!(g.units[b].pos.distance(goal) < 60., "it wandered back");
        // nobody else commands it
        assert!(!g.order_unit_stop_by(1, b));
        // recall: to his side, the cooldown spent
        g.units[0].cd[0] = 0.;
        assert!(cast_at(&mut g, 0, 0, 2, SPOT));
        assert!(g.units[b].pos.distance(g.units[0].pos) < 250.);
        assert_eq!(g.spirit_bear(0), Some(b), "a recall, not a new bear");
        // not while a hero has just hurt it
        g.units[b].pos = goal;
        g.units[0].cd[0] = 0.;
        g.inner.ex[5].stun = 0.;
        g.damage(5, b, 10., false);
        assert!(!g.unit_special_by(0, b));
        // its kills are Bramgar's
        let foe = 6;
        g.units[foe].hp = 1.;
        g.inner.ex[foe].stun = 0.;
        let kills = g.units[0].kills;
        g.damage(b, foe, 50., false);
        assert!(g.units[foe].hp <= 0.);
        assert_eq!(g.units[0].kills, kills + 1, "the bear's kill is his");
        // slain: the full cooldown before it returns, and gold for the killer
        let gold = g.units[5].gold;
        let hp = g.units[b].hp;
        g.damage(5, b, hp + 10., false);
        assert!(g.spirit_bear(0).is_none());
        assert!(g.units[5].gold >= gold + BEAR_BOUNTY);
        assert!(g.units[0].cd[0] >= BEAR_RESUMMON_CD - 0.1);
    }

    #[test]
    fn bear_demolishes_and_links_and_roars() {
        let mut g = lab([14, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert!(cast_at(&mut g, 0, 0, 4, SPOT + vec2(100., 0.)));
        let b = g.spirit_bear(0).unwrap();
        // Demolish: its swings hit buildings harder than a creep's equal swing
        let tower = (0..g.units.len())
            .find(|&j| g.units[j].kind == Kind::Tower && g.units[j].team == 1)
            .unwrap();
        g.units[tower].hp = 1e5;
        let swing = g.attack_damage(b);
        let hit = |g: &mut Game, t: usize| {
            let hp = g.units[t].hp;
            g.land(b, g.units[b].id, t, swing);
            hp - g.units[t].hp
        };
        let on_tower = hit(&mut g, tower);
        g.inner.ex[b].summon_kind = Some(SummonKind::Treant);
        let plain = hit(&mut g, tower);
        g.inner.ex[b].summon_kind = Some(SummonKind::SpiritBear);
        assert!(
            (on_tower / plain - (1. + DEMOLISH)).abs() < 0.01,
            "{on_tower} vs {plain}"
        );
        // Spirit Link: both attack faster and share lifesteal
        assert!(cast_at(&mut g, 0, 1, 2, SPOT));
        assert!(g.inner.ex[0].link > 0. && g.inner.ex[b].link > 0.);
        assert!(g.inner.ex[b].haste_as >= LINK_AS[1] - 1e-4);
        g.units[0].hp = 100.;
        let foe = 5;
        g.units[foe].pos = g.units[b].pos + vec2(60., 0.);
        let before = g.units[0].hp;
        g.land(b, g.units[b].id, foe, swing);
        assert!(g.units[0].hp > before, "the bear's hit heals Bramgar");
        // Savage Roar: damage and fear, the feared running away
        g.units[foe].pos = g.units[0].pos + vec2(200., 0.);
        g.inner.ex[foe].stun = 0.;
        let at = g.units[foe].pos;
        let hp = g.units[foe].hp;
        assert!(cast_at(&mut g, 0, 2, 3, SPOT));
        assert!(g.units[foe].hp < hp);
        assert!(g.inner.ex[foe].fear > 0.);
        assert!(g.units[foe].pos.distance(g.units[0].pos) > at.distance(g.units[0].pos));
    }

    #[test]
    fn true_form_is_melee_tough_and_runs_out() {
        let mut g = lab([14, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        level_to(&mut g, 0, 6);
        let (hp, range) = (g.units[0].max_hp, g.units[0].range);
        assert!(range > 400.);
        assert!(cast_at(&mut g, 0, 3, 1, SPOT));
        assert!(g.inner.ex[0].bear_form > 0.);
        assert!((g.units[0].max_hp - hp - TRUE_FORM_HP[0]).abs() < 1.);
        assert_eq!(g.units[0].range, TRUE_FORM_RANGE);
        assert_eq!(g.unit_attack_profile(0).2, 0., "melee: no missile");
        assert!(g.armor(0) >= TRUE_FORM_ARMOR[0]);
        run(&mut g, TRUE_FORM_TIME[0] + 0.2);
        assert_eq!(g.inner.ex[0].bear_form, 0.);
        assert_eq!(g.units[0].range, range);
        assert!((g.units[0].max_hp - hp).abs() < 1.);
    }

    // ------------------------------------------------------------ Vespera

    #[test]
    fn grave_chill_steals_speed_and_slows_attacks() {
        let mut g = lab([15, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        let foe = 5;
        g.units[foe].pos = SPOT + vec2(300., 0.);
        g.update_sight();
        let period = g.haste_factor(foe);
        let speed = g.speed(0);
        let at = g.units[foe].pos;
        assert!(cast_at(&mut g, 0, 0, 4, at));
        assert!((g.inner.ex[foe].slow_pct - CHILL_SLOW[3]).abs() < 1e-4);
        assert!(g.haste_factor(foe) > period * 1.5, "attacks slowed");
        assert!(g.speed(0) > speed, "speed stolen");
        run(&mut g, CHILL_TIME + 0.2);
        assert_eq!(g.inner.ex[foe].chill, 0.);
        assert!((g.haste_factor(foe) - period).abs() < 1e-4);
    }

    #[test]
    fn souls_gather_to_a_cap_and_spend_on_the_bolt() {
        let mut g = lab([15, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        g.inner.ex[0].ranks[1] = 1;
        let foe = 5;
        g.units[foe].max_hp = 1e6;
        g.units[foe].hp = 1e6;
        g.units[foe].pos = SPOT + vec2(300., 0.);
        g.update_sight();
        g.damage(1, foe, SOUL_STEP * 2. + 1., false);
        assert_eq!(g.inner.ex[0].soul_charges, 2);
        // far away, nothing gathers
        g.units[foe].pos = SPOT + vec2(SOUL_NEAR + 300., 0.);
        g.damage(1, foe, SOUL_STEP * 3., false);
        assert_eq!(g.inner.ex[0].soul_charges, 2);
        // the cap
        g.units[foe].pos = SPOT + vec2(300., 0.);
        for _ in 0..10 {
            g.damage(1, foe, SOUL_STEP, false);
        }
        assert_eq!(g.inner.ex[0].soul_charges, SOUL_CAP[0]);
        // the bolt: base, plus each soul, then they are gone
        g.units[foe].hp = 1e6;
        let hp = g.units[foe].hp;
        let ap = g.ap(0);
        let at = g.units[foe].pos;
        assert!(cast_at(&mut g, 0, 1, 1, at));
        assert_eq!(g.inner.ex[0].soul_charges, 0, "souls spent on the bolt");
        // the foe's huge pool regenerates fast: take the drop on the tick it lands
        let mut dealt: f32 = 0.;
        for _ in 0..30 {
            g.step(DT);
            dealt = dealt.max(hp - g.units[foe].hp);
        }
        let want = SOUL_BASE + SOUL_PER * SOUL_CAP[0] as f32 + SOUL_AP * ap;
        let taken = hero_base(g.hero_of(foe).unwrap()).taken;
        assert!((dealt / taken - want).abs() < want * 0.02, "{dealt} vs {want}");
    }

    #[test]
    fn gravekeepers_cloak_cuts_hero_hits_and_grows_back() {
        let mut g = lab([15, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert!(g.learn_by(0, 2));
        assert_eq!(g.inner.ex[0].cloak_layers, CLOAK_LAYERS);
        g.units[0].max_hp = 1e5;
        g.units[0].hp = 1e5;
        let hit = |g: &mut Game, src: usize| {
            let hp = g.units[0].hp;
            g.damage(src, 0, 200., true);
            hp - g.units[0].hp
        };
        let tower = (10..g.units.len())
            .find(|&j| g.units[j].team == 1 && g.units[j].kind == Kind::Tower)
            .unwrap();
        let from_tower = hit(&mut g, tower);
        assert_eq!(g.inner.ex[0].cloak_layers, CLOAK_LAYERS, "only heroes strip it");
        let cloaked = hit(&mut g, 5);
        assert_eq!(g.inner.ex[0].cloak_layers, CLOAK_LAYERS - 1);
        assert!(
            cloaked < from_tower * (1. - 3. * CLOAK_CUT[0]),
            "{cloaked} vs {from_tower}"
        );
        run(&mut g, CLOAK_RECHARGE[0] + 0.2);
        assert_eq!(g.inner.ex[0].cloak_layers, CLOAK_LAYERS);
    }

    #[test]
    fn familiars_fly_obey_and_turn_to_stone() {
        let mut g = lab([15, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        level_to(&mut g, 0, 6);
        assert!(cast_at(&mut g, 0, 3, 1, SPOT));
        let fams = g.familiars(0);
        assert_eq!(fams.len(), FAMILIARS);
        let f = fams[0];
        assert!(g.flies(f));
        assert_eq!(g.units[f].max_hp, FAMILIAR_HP[0]);
        assert_eq!(g.speed(f), FAMILIAR_SPEED);
        // a recast replaces them
        g.units[0].cd[3] = 0.;
        assert!(cast_at(&mut g, 0, 3, 1, SPOT));
        assert_eq!(g.familiars(0).len(), FAMILIARS);
        let f = g.familiars(0)[0];
        // over the trees in a straight line
        let tree = (0..200)
            .map(|k| SPOT + vec2(k as f32 * 20. - 2000., 600.))
            .find(|&p| !nav::grid().walkable(p) && p.x > 100.)
            .expect("no tree near the spot");
        assert!(g.order_unit_ground_by(0, f, tree, false));
        run(&mut g, 6.);
        assert!(g.units[f].pos.distance(tree) < 40., "{:?} vs {tree:?}", g.units[f].pos);
        // Stone Form: a slam that stuns, then invulnerable while it heals
        let foe = 5;
        g.units[foe].pos = g.units[f].pos + vec2(150., 0.);
        g.inner.ex[foe].stun = 0.;
        g.units[f].hp = 100.;
        assert!(g.unit_special_by(0, f));
        assert!(!g.unit_special_by(0, f), "on cooldown");
        run(&mut g, STONE_DROP + 0.1);
        assert!(g.inner.ex[foe].stun > 0.5);
        assert!(g.invulnerable(f));
        run(&mut g, STONE_TIME);
        assert!(!g.invulnerable(f));
        assert!(g.units[f].hp > g.units[f].max_hp * 0.95);
    }

    /// A summon on its player's order drops the order once the bots take the
    /// seat (the player dropped, or the autopilot took over): it comes back to
    /// its owner's side and keeps no stale order for the player's return.
    #[test]
    fn summons_drop_a_departed_players_order() {
        // (lineup, the summoning ability): Vespera's Familiars, Bramgar's bear
        for (picks, slot) in [
            ([15, 1, 2, 3, 4, 5, 6, 7, 8, 9], 3),
            ([14, 1, 2, 3, 4, 5, 6, 7, 8, 9], 0),
        ] {
            for autopilot in [false, true] {
                let mut g = lab(picks);
                level_to(&mut g, 0, 6);
                assert!(cast_at(&mut g, 0, slot, 1, SPOT + vec2(100., 0.)));
                let pets = g.owned_controllables(0);
                assert!(!pets.is_empty());
                for &f in &pets {
                    assert!(g.order_unit_ground_by(0, f, SPOT + vec2(0., 300.), false));
                }
                run(&mut g, 2.);
                if autopilot {
                    g.inner.autopilot = true;
                } else {
                    g.set_human_mask(0);
                }
                g.units[0].pos = nav::grid().nearest_open(SPOT + vec2(1600., 0.));
                g.inner.ex[0].stun = 1e6;
                run(&mut g, 8.);
                let owner = g.units[0].pos;
                for &f in &pets {
                    let d = g.units[f].pos.distance(owner);
                    let who = HEROES[picks[0]];
                    assert!(d < 1200., "{who} autopilot={autopilot}: {d} from its owner");
                    assert!(!g.inner.ex[f].manual, "{who} autopilot={autopilot}");
                }
            }
        }
    }

    // ------------------------------------------------------------ human seats

    #[test]
    fn two_human_seats_each_order_their_own_hero() {
        let mut g = Game::with_seed(0, 9);
        g.set_roster([0, 1, 2, 3, 4, 14, 6, 7, 8, 15], 1 | 32, false, 9);
        assert_eq!(g.inner.human_mask, 33);
        assert!(g.is_human(0) && g.is_human(5) && !g.is_human(1) && !g.is_human(9));
        assert_eq!(g.hero_of(5), Some(14));
        g.inner.next_wave = f32::INFINITY;
        // the human seat stands where nobody ordered it
        let start = g.units[5].pos;
        run(&mut g, 3.);
        assert!(g.units[5].pos.distance(start) < 5., "the bots moved a human seat");
        // and walks where its player sends it
        let goal = start + (vec2(2400., 2400.) - start).normalize() * 500.;
        g.order_ground_by(5, goal, false);
        run(&mut g, 3.);
        assert!(g.units[5].pos.distance(start) > 300.);
        // its summons answer to it alone
        assert!(g.learn_by(5, 0));
        let at = g.units[5].pos;
        assert!(cast_at(&mut g, 5, 0, 1, at));
        let b = g.spirit_bear(5).unwrap();
        assert!(!g.order_unit_stop_by(0, b));
        assert!(g.order_unit_hold_by(5, b));
        // handed back to the bots, it plays on its own
        g.set_human_mask(1);
        assert!(!g.is_human(5));
        g.inner.autopilot = true;
        assert!(!g.is_human(0), "autopilot plays every seat");
    }
}
