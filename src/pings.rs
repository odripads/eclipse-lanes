// Pings: Alt + left click (on the field or the minimap) marks a spot for the
// pinger's team, and its allied bots answer the call. Bots ping too, sparingly,
// when the team planner sends them to push, defend or take Tharvok.
// Included into sim.rs at module scope.

/// Seconds a ping's marker shows on the field and the minimap.
pub const PING_LIFE: f32 = 4.;
/// Seconds after a ping during which allied bots still take up its call (one busy
/// at first, say finishing a cast, joins as soon as it is free).
pub const PING_CALL: f32 = 8.;
/// Rate limit: a hero may ping `PING_BURST` times in any `PING_WINDOW` seconds.
pub const PING_BURST: usize = 3;
pub const PING_WINDOW: f32 = 5.;
/// A ping this close to a unit's edge counts as a ping on that unit.
pub const PING_SNAP: f32 = 140.;
/// A ping this close to a fight (enemy heroes in sight) calls allies to it.
pub const PING_FIGHT: f32 = 800.;
/// A ping this close to a structure (ours under attack, or theirs) calls a
/// defence or a push of it.
pub const PING_STRUCT: f32 = 900.;
/// Allied bots farther than this from a fight ping walk to it only when they can
/// read a Lodestar Scroll to a tower near it; nearer ones always come.
pub const PING_FIGHT_REACH: f32 = 4200.;
/// A bot is too hurt to answer a ping below this share of its health.
pub const PING_MIN_HP: f32 = 0.45;
/// Bots' own pings: at most one per team in this many seconds.
pub const BOT_PING_GAP: f32 = 20.;

/// What a ping calls for, read from what lies under it as the pinger's team
/// knows it (`Game::ping_kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PingKind {
    /// On or near an enemy hero in sight, or a fight: converge and fight.
    Fight,
    /// On or near an enemy structure: group and push it.
    Push,
    /// On or near an allied structure: come and defend it.
    Defend,
    /// Anywhere else: gather at the spot.
    Gather,
}

/// Client names of the kinds, in `PingKind` order.
pub const PING_NAMES: [&str; 4] = ["Fight", "Push", "Defend", "Gather"];

impl PingKind {
    pub fn index(self) -> usize {
        self as usize
    }
}

/// A ping on the map, seen only by its own team.
#[derive(Clone, Copy, Debug)]
pub struct Ping {
    /// Monotonic sequence within this team, including same-tick corrections.
    pub seq: usize,
    /// The hero who pinged.
    pub src: usize,
    pub team: usize,
    pub pos: Vec2,
    pub kind: PingKind,
    /// The unit it calls to (an enemy hero, an enemy or allied structure), if any.
    pub on: Option<(usize, usize)>,
    pub time: f32,
    /// Allied bots take up its call (a player's ping; a bot's own pings only tell
    /// the player what the bots are doing).
    pub call: bool,
}

impl Game {
    /// Player Alt + left click at `p` (on the field or the minimap): ping it for
    /// the team. None when the rate limit refuses it.
    pub fn ping(&mut self, p: Vec2) -> Option<PingKind> {
        self.update_sight();
        self.ping_by(0, p, true)
    }

    /// Hero `i` pings `p`; with `call`, its allied bots answer (see `answer_pings`).
    /// The kind comes from what lies there (`ping_kind`). Refused (None) past the
    /// rate limit: `PING_BURST` pings in any `PING_WINDOW` seconds.
    pub(crate) fn ping_by(&mut self, i: usize, p: Vec2, call: bool) -> Option<PingKind> {
        if i >= 10 || i >= self.units.len() {
            return None;
        }
        let now = self.time;
        let log = &mut self.inner.ping_log[i];
        log.retain(|&t| now - t < PING_WINDOW);
        if log.len() >= PING_BURST {
            return None;
        }
        log.push(now);
        let p = p.clamp(Vec2::splat(20.), Vec2::splat(SIZE - 20.));
        let team = self.units[i].team;
        let (kind, on) = self.ping_kind(team, p);
        let ping = Ping {
            seq: self.inner.pings_made[team] + 1,
            src: i,
            team,
            pos: p,
            kind,
            on: on.map(|j| self.tag(j)),
            time: now,
            call,
        };
        self.inner
            .pings
            .retain(|q| now - q.time < PING_CALL.max(PING_LIFE));
        self.inner.pings.push(ping);
        self.inner.pings_made[team] += 1;
        self.cue(
            p,
            Cue::Ping {
                src: i,
                kind: kind.index(),
            },
        );
        if call {
            self.answer_ping(ping);
        }
        Some(kind)
    }

    /// What a ping at `p` by `team` calls for, and the unit it calls to: an enemy
    /// hero in sight under it, or enemy heroes in sight near it, a fight; an enemy
    /// structure under or near it, a push (of the nearest one that can be hit);
    /// an allied structure under it, or near it with enemies in sight about, a
    /// defence; anything else, a gathering.
    pub fn ping_kind(&self, team: usize, p: Vec2) -> (PingKind, Option<usize>) {
        let seen = |j: usize| self.alive(j) && !self.hidden(j, team);
        let edge = |j: usize| self.units[j].pos.distance(p) - radius(self.units[j].kind);
        let nearest =
            |it: &mut dyn Iterator<Item = usize>| it.min_by(|&a, &b| edge(a).total_cmp(&edge(b)));
        if let Some(b) = self.boss_unit().filter(|&b| seen(b) && edge(b) < PING_SNAP) {
            return (PingKind::Fight, Some(b));
        }
        let foe_hero = nearest(&mut (0..10).filter(|&j| self.units[j].team != team && seen(j)));
        if let Some(t) = foe_hero.filter(|&t| edge(t) < PING_SNAP) {
            return (PingKind::Fight, Some(t));
        }
        let structs = STRUCT0..FIRST_MINION.min(self.units.len());
        let theirs = nearest(
            &mut structs
                .clone()
                .filter(|&s| self.units[s].team != team && self.alive(s)),
        );
        let ours = nearest(
            &mut structs
                .clone()
                .filter(|&s| self.units[s].team == team && self.alive(s)),
        );
        let push = |s: usize| {
            // an invulnerable one is pushed through the one in front of it
            let goal = if self.targetable(s, team) {
                Some(s)
            } else {
                nearest(&mut structs.clone().filter(|&x| self.targetable(x, team)))
            };
            (PingKind::Push, goal)
        };
        if let Some(s) = theirs.filter(|&s| edge(s) < PING_SNAP) {
            return push(s);
        }
        if let Some(s) = ours.filter(|&s| edge(s) < PING_SNAP) {
            return (PingKind::Defend, Some(s));
        }
        if let Some(t) = foe_hero.filter(|&t| edge(t) < PING_FIGHT) {
            return (PingKind::Fight, Some(t));
        }
        if let Some(s) = ours.filter(|&s| edge(s) < PING_STRUCT) {
            let sp = self.units[s].pos;
            let raid = (FIRST_MINION..self.units.len()).any(|j| {
                self.units[j].team != team
                    && is_minion(self.units[j].kind)
                    && seen(j)
                    && self.units[j].pos.distance(sp) < PING_STRUCT
            });
            if raid {
                return (PingKind::Defend, Some(s));
            }
        }
        if let Some(s) = theirs.filter(|&s| edge(s) < PING_STRUCT) {
            return push(s);
        }
        (PingKind::Gather, None)
    }

    /// The pings `team` sees now (its own, for `PING_LIFE` seconds), oldest first.
    pub fn pings(&self, team: usize) -> impl Iterator<Item = &Ping> {
        let now = self.time;
        self.inner
            .pings
            .iter()
            .filter(move |q| q.team == team && now - q.time < PING_LIFE)
    }

    /// Bot `j` is busy with a ping's call (no planner task replaces it): its
    /// task is still the one the call gave it.
    pub fn answering(&self, j: usize) -> bool {
        let e = &self.inner.ex[j];
        e.called.is_some() && e.task == e.called
    }

    /// Ally bot `j` of the pinger can take up `ping`'s call now: alive, not the
    /// player, not running home or hurt (`PING_MIN_HP`), not channelling (a
    /// teleport or an ultimate is finished first), and within reach. A fight far
    /// off is joined only by a viable Lodestar Scroll trip; a carry still laning
    /// walks only to nearby calls, but answers structures and viable teleports.
    fn can_answer(&self, j: usize, ping: &Ping) -> bool {
        let e = &self.inner.ex[j];
        if self.units[j].team != ping.team
            || j == ping.src
            || (j == 0 && !self.inner.autopilot)
            || !self.alive(j)
            || e.retreat
            || e.channel > 0.
            || e.casting.is_some()
            || self.units[j].hp < PING_MIN_HP * self.units[j].max_hp
        {
            return false;
        }
        let d = self.units[j].pos.distance(ping.pos);
        if e.role == Role::Carry && self.laning_for(j) && d > 3000. {
            match ping.kind {
                PingKind::Push | PingKind::Defend => {}
                PingKind::Fight
                    if self.tp_viable(j, ping.pos, Some(Task::Rally(ping.pos, None))) => {}
                _ => return false,
            }
        }
        match ping.kind {
            PingKind::Fight => {
                d < PING_FIGHT_REACH
                    || self.tp_viable(j, ping.pos, Some(Task::Rally(ping.pos, None)))
            }
            _ => true,
        }
    }

    /// Allied bots take up `ping`'s call: converge and fight (a rally on the
    /// enemy hero or the spot), push or defend the structure, or gather at the
    /// spot. Easy bots answer only some calls. A bot already on this call keeps
    /// it; the planner leaves a bot on a call alone until it ends (`answering`).
    fn answer_ping(&mut self, ping: Ping) {
        let now = self.time;
        for j in 0..10 {
            if !self.can_answer(j, &ping) {
                continue;
            }
            let task = match (ping.kind, ping.on) {
                (PingKind::Push, Some((s, _))) => Task::Push(s),
                (PingKind::Defend, Some((s, _))) => Task::Defend(s),
                (PingKind::Fight, Some((t, _))) => Task::Rally(ping.pos, Some(t)),
                _ => Task::Rally(ping.pos, None),
            };
            if self.inner.ex[j].answered.is_some_and(|seq| seq >= ping.seq as f32) {
                continue;
            }
            self.inner.ex[j].answered = Some(ping.seq as f32);
            self.inner.ex[j].called_kind = Some(ping.kind);
            if self.answering(j) && self.inner.ex[j].task.map(|t| t.0) == Some(task) {
                continue;
            }
            if self.difficulty_of(j) == Difficulty::Easy && self.rand() < 0.4 {
                continue;
            }
            // long enough to walk there (a little over a hero's pace) and fight
            let d = self.units[j].pos.distance(ping.pos);
            let until = now + 10. + (d / 300.).min(16.);
            self.inner.ex[j].task = Some((task, until));
            self.inner.ex[j].called = Some((task, until));
            self.inner.ex[j].watch = None;
            self.inner.ping_answers[ping.team] += 1;
        }
    }

    /// Team planner: bots freed since a ping (a cast finished, a teleport landed)
    /// take up its call while it lasts (`PING_CALL`).
    fn answer_pings(&mut self, team: usize) {
        let now = self.time;
        let live: Vec<Ping> = self
            .inner
            .pings
            .iter()
            .rev()
            .filter(|q| q.team == team && q.call && now - q.time < PING_CALL)
            .copied()
            .collect();
        for ping in live {
            // a call on a unit that has fallen is over
            if ping.on.is_some_and(|t| !self.valid(t)) {
                continue;
            }
            self.answer_ping(ping);
        }
    }

    /// A bot tells its team what the planner sent it to do (push, defend, take
    /// Tharvok): a ping the player sees, at most one per team every
    /// `BOT_PING_GAP` seconds. Bots do not answer each other's pings.
    pub(crate) fn bot_ping(&mut self, i: usize, p: Vec2) {
        let team = self.units[i].team;
        if self.time < self.inner.bot_ping_t[team] || (i == 0 && !self.inner.autopilot) {
            return;
        }
        if self.ping_by(i, p, false).is_some() {
            self.inner.bot_ping_t[team] = self.time + BOT_PING_GAP;
        }
    }
}

#[cfg(test)]
pub(crate) mod ping_tests {
    use super::*;

    fn run(g: &mut Game, seconds: f32, dt: f32) {
        let end = g.time + seconds;
        while g.time < end - 1e-3 && g.winner.is_none() {
            g.step(dt);
        }
    }

    /// No creep waves, every bot held at its fountain, the player at `SPOT`.
    fn lab() -> Game {
        let mut g = Game::with_seed(0, 5);
        g.inner.next_wave = f32::INFINITY;
        for i in 1..10 {
            g.inner.ex[i].stun = 1e6;
        }
        g.units[0].pos = SPOT;
        g
    }

    /// Open ground by the top lane, far from every structure.
    const SPOT: Vec2 = vec2(1000., 490.);

    #[test]
    fn pings_are_rate_limited_and_only_the_pinging_team_hears_them() {
        let mut g = lab();
        let p = SPOT + vec2(300., 0.);
        for _ in 0..PING_BURST {
            assert_eq!(g.ping(p), Some(PingKind::Gather));
        }
        assert_eq!(g.ping(p), None, "past the rate limit");
        assert_eq!(g.pings(0).count(), PING_BURST);
        assert_eq!(g.pings(1).count(), 0, "Dusk sees Dawn's pings");
        let heard: Vec<(Heard, Heard)> = g
            .cues_since(0)
            .filter(|c| matches!(c.cue, Cue::Ping { src: 0, kind: 3 }))
            .map(|c| (c.heard_by(0), c.heard_by(1)))
            .collect();
        assert_eq!(heard.len(), PING_BURST);
        assert!(
            heard.iter().all(|&h| h == (Heard::Seen, Heard::Hidden)),
            "{heard:?}"
        );
        // the window passes: another goes, and the old markers are gone
        run(&mut g, PING_WINDOW + 0.1, 1. / 30.);
        assert!(g.ping(p).is_some());
        assert_eq!(g.pings(0).count(), 1);
        // a bot's ping tells, but calls no one
        g.inner.autopilot = true;
        g.inner.bot_ping_t = [0.; 2];
        g.bot_ping(2, SPOT);
        assert!(g.pings(0).any(|q| q.src == 2 && !q.call));
        let t = g.time;
        g.bot_ping(3, SPOT);
        assert_eq!(
            g.pings(0).filter(|q| q.src == 3).count(),
            0,
            "one bot ping per {BOT_PING_GAP} s"
        );
        assert!(g.inner.bot_ping_t[0] >= t + BOT_PING_GAP - 0.01);
    }

    #[test]
    fn a_ping_calls_for_what_lies_under_it() {
        let mut g = lab();
        g.update_sight();
        assert_eq!(g.ping_kind(0, SPOT), (PingKind::Gather, None));
        // an enemy structure: a push of it, or through the one in front of it
        let outer = tower_index(1, 1, 0);
        assert_eq!(
            g.ping_kind(0, tower_pos(1, 1, 0)),
            (PingKind::Push, Some(outer))
        );
        assert_eq!(
            g.ping_kind(0, tower_pos(1, 1, 1)),
            (PingKind::Push, Some(outer)),
            "an inner tower is pushed through its outer one"
        );
        assert_eq!(
            g.ping_kind(0, tower_pos(1, 1, 0) + vec2(-500., 400.)),
            (PingKind::Push, Some(outer))
        );
        // an allied structure under it: defend it; near it, only with enemies about
        let ours = tower_index(0, 1, 0);
        assert_eq!(
            g.ping_kind(0, tower_pos(0, 1, 0)),
            (PingKind::Defend, Some(ours))
        );
        let near = tower_pos(0, 1, 0) + vec2(450., -300.);
        assert_eq!(g.ping_kind(0, near), (PingKind::Gather, None));
        let c = g.push(1, Kind::Melee, tower_pos(0, 1, 0) + vec2(300., -250.));
        (g.units[c].hp, g.units[c].max_hp) = (420., 420.);
        g.update_sight();
        assert!(!g.hidden(c, 0));
        assert_eq!(g.ping_kind(0, near), (PingKind::Defend, Some(ours)));
        // an enemy hero in sight under it or near it: a fight on that hero
        g.units[6].pos = SPOT + vec2(80., 0.);
        g.update_sight();
        assert_eq!(g.ping_kind(0, SPOT), (PingKind::Fight, Some(6)));
        assert_eq!(
            g.ping_kind(0, SPOT + vec2(600., 0.)),
            (PingKind::Fight, Some(6))
        );
        assert_eq!(
            g.ping_kind(1, SPOT),
            (PingKind::Fight, Some(0)),
            "Dusk's ping on the player"
        );
    }

    #[test]
    fn bots_answer_a_ping_unless_hurt_channelling_or_running_home() {
        let mut g = lab();
        for j in 1..5 {
            g.inner.ex[j].stun = 0.;
            g.units[j].pos = SPOT + vec2(-200. * j as f32, 300.);
        }
        g.inner.ex[1].retreat = true;
        g.units[2].hp = 0.3 * g.units[2].max_hp;
        g.inner.ex[3].channel = 2.;
        let outer = tower_index(1, 0, 0);
        assert_eq!(g.ping(tower_pos(1, 0, 0)), Some(PingKind::Push));
        let took: Vec<usize> = (1..5).filter(|&j| g.answering(j)).collect();
        assert_eq!(took, vec![4], "only the free, healthy bot answers");
        assert_eq!(g.inner.ex[4].task.map(|t| t.0), Some(Task::Push(outer)));
        assert!(g.inner.ping_answers[0] >= 1);
        // the channel ends: it takes up the call while the ping lasts
        g.inner.ex[3].channel = 0.;
        g.answer_pings(0);
        assert!(g.answering(3));
        // the planner leaves a bot on a call alone
        let before = g.inner.ex[4].task;
        g.plan_team(0);
        assert_eq!(g.inner.ex[4].task, before);
        // Dusk's bots never answer Dawn
        assert!((5..10).all(|j| !g.answering(j)));
    }

    #[test]
    fn newest_live_ping_wins_and_no_call_is_answered_twice() {
        let mut g = lab();
        g.inner.ex[1].stun = 0.;
        g.units[1].pos = SPOT;
        for j in 2..5 {
            g.inner.ex[j].retreat = true;
        }
        let first = SPOT + vec2(250., 0.);
        let correction = SPOT + vec2(-250., 0.);
        assert_eq!(g.ping(first), Some(PingKind::Gather));
        assert_eq!(g.inner.ping_answers[0], 1);
        assert_eq!(g.ping(correction), Some(PingKind::Gather));
        assert_eq!(g.inner.ping_answers[0], 2, "same-tick correction was ignored");
        for _ in 0..4 {
            g.answer_pings(0);
            assert_eq!(g.inner.ping_answers[0], 2, "a live call was re-accepted");
            assert_eq!(
                g.inner.ex[1].task.map(|t| t.0),
                Some(Task::Rally(correction, None))
            );
        }
    }

    #[test]
    fn repeating_the_current_task_consumes_its_sequence_without_replaying_older_calls() {
        let mut g = lab();
        g.inner.ex[1].stun = 0.;
        g.units[1].pos = SPOT;
        for j in 2..5 {
            g.inner.ex[j].retreat = true;
        }
        let a = SPOT + vec2(250., 0.);
        let b = SPOT + vec2(-250., 0.);
        assert_eq!(g.ping(a), Some(PingKind::Gather));
        g.inner.ex[1].channel = 2.;
        assert_eq!(g.ping(b), Some(PingKind::Gather));
        g.inner.ex[1].channel = 0.;
        assert_eq!(g.ping(a), Some(PingKind::Gather));
        assert_eq!(g.inner.ex[1].answered, Some(3.));
        g.answer_pings(0);
        assert_eq!(g.inner.ex[1].task.map(|t| t.0), Some(Task::Rally(a, None)));
    }

    #[test]
    fn distant_gather_calls_do_not_require_a_teleport_recheck() {
        let mut g = lab();
        g.inner.ex[1].stun = 0.;
        g.inner.ex[1].role = Role::Support;
        g.units[1].pos = SPOT;
        for j in 2..5 {
            g.inner.ex[j].retreat = true;
        }
        let p = (0..8)
            .flat_map(|x| (0..8).map(move |y| vec2(300. + 600. * x as f32, 300. + 600. * y as f32)))
            .find(|&p| {
                g.units[1].pos.distance(p) >= PING_FIGHT_REACH && g.ping_kind(0, p) == (PingKind::Gather, None)
            })
            .unwrap();
        assert_eq!(g.ping(p), Some(PingKind::Gather));
        assert!(g.answering(1));
        assert!(!g.tp_viable(1, p, Some(Task::Rally(p, None))));
        g.ai(1);
        assert_eq!(g.inner.ex[1].task.map(|t| t.0), Some(Task::Rally(p, None)));
        assert!(g.answering(1));
    }

    #[test]
    fn distant_fight_calls_require_a_viable_teleport_and_release_when_it_changes() {
        let mut g = lab();
        g.inner.ex[1].stun = 0.;
        g.units[1].pos = fountain(0);
        g.units[0].pos = fountain(1) + vec2(-300., 0.);
        g.update_sight();
        let p = g.units[6].pos;
        assert!(g.units[1].pos.distance(p) > PING_FIGHT_REACH);
        assert_eq!(g.ping(p), Some(PingKind::Fight));
        assert!(!g.answering(1), "accepted a distant call before 60 seconds");

        g.time = 120.;
        assert!(g.tp_viable(1, p, Some(Task::Rally(p, Some(6)))));
        assert_eq!(g.ping(p), Some(PingKind::Fight));
        assert!(g.answering(1), "a safe, worthwhile teleport was refused");
        g.units[1].hp = 0.30 * g.units[1].max_hp;
        g.ai(1);
        assert_eq!(g.inner.ex[1].task, None, "kept a distant call without a viable TP");
        assert_eq!(g.inner.ex[1].called, None);

        g.units[1].hp = g.units[1].max_hp;
        let (_, landing) = g.tp_target(1, p);
        g.units[5].pos = landing;
        g.update_sight();
        assert!(!g.tp_viable(1, p, Some(Task::Rally(p, Some(6)))));
        assert_eq!(g.ping(p), Some(PingKind::Fight));
        assert!(!g.answering(1), "accepted a fight call with an unsafe landing");
    }

    #[test]
    fn a_human_defence_ping_teleports_a_distant_healthy_bot() {
        let mut g = lab();
        g.time = 120.;
        g.inner.ex[1].stun = 0.;
        g.units[1].pos = fountain(1);
        for j in 5..10 {
            g.units[j].hp = 0.;
            g.units[j].respawn = 60.;
        }
        let tower = tower_index(0, 0, 0);
        let p = tower_pos(0, 0, 0);
        assert_eq!(g.ping(p), Some(PingKind::Defend));
        assert_eq!(g.inner.ex[1].task.map(|t| t.0), Some(Task::Defend(tower)));
        let anchor = p + (fountain(0) - p).normalize_or_zero() * 250.;
        assert!(g.tp_viable(1, anchor, Some(Task::Defend(tower))));
        g.ai(1);
        assert!(g.inner.ex[1].tp.is_some(), "the defender did not start its scroll");
        assert!(g.inner.ex[1].channel > 0.);
    }

    #[test]
    fn a_human_tharvok_ping_pulls_a_camping_bot_to_the_boss() {
        let mut g = lab();
        let boss = g.boss_unit().unwrap();
        g.inner.ex[1].stun = 0.;
        g.units[0].pos = BOSS_PIT + vec2(-500., 0.);
        g.units[1].pos = BOSS_PIT + vec2(-400., 0.);
        g.inner.ex[1].task = Some((Task::Jungle(0), g.time + 30.));
        g.update_sight();
        assert_eq!(g.ping_kind(0, BOSS_PIT), (PingKind::Fight, Some(boss)));
        assert_eq!(g.ping(BOSS_PIT), Some(PingKind::Fight));
        assert_eq!(
            g.inner.ex[1].task.map(|t| t.0),
            Some(Task::Rally(BOSS_PIT, Some(boss)))
        );
        g.ai(1);
        assert!(matches!(g.inner.ex[1].order, Order::Attack(t, _) if t == boss));
    }

    /// A wipe turns into an objective: within two seconds Dawn's bots are on a
    /// push (or on Tharvok, when his pit is nearer than any structure they can
    /// hit), and within a minute most such wipes cost Dusk a structure or Tharvok.
    #[test]
    fn after_a_wipe_the_bots_take_an_objective() {
        let seeds = [41u64, 42, 43, 44];
        let mut took = 0;
        for seed in seeds {
            let mut g = Game::with_seed(seed as usize % HEROES.len(), seed);
            g.inner.autopilot = true;
            run(&mut g, 660., 0.1);
            assert!(g.winner.is_none());
            // Dawn's heroes up and healthy, Dusk's all down
            for j in 0..5 {
                if g.alive(j) {
                    g.units[j].hp = g.units[j].max_hp;
                }
            }
            for j in 5..10 {
                if g.alive(j) {
                    g.damage(0, j, 1e7, false);
                }
            }
            assert!((5..10).all(|j| !g.alive(j)));
            let standing = |g: &Game| {
                (STRUCT0..FIRST_MINION)
                    .filter(|&s| g.units[s].team == 1 && g.alive(s))
                    .count()
            };
            let before = standing(&g);
            let seq = g.inner.cue_seq;
            run(&mut g, 2., 0.1);
            let up = (0..5).filter(|&j| g.alive(j)).count();
            let on = (0..5)
                .filter(|&j| matches!(g.inner.ex[j].task, Some((Task::Push(_) | Task::Boss, _))))
                .count();
            let why: Vec<String> = (0..5)
                .map(|j| {
                    let e = &g.inner.ex[j];
                    format!(
                        "{j}: {:?} retreat {} hp {:.2} at {:?}",
                        e.task,
                        e.retreat,
                        g.units[j].hp / g.units[j].max_hp,
                        g.units[j].pos
                    )
                })
                .collect();
            assert!(
                on * 4 >= up * 3,
                "seed {seed}: {on} of {up} on an objective after the wipe\n{}",
                why.join("\n")
            );
            let (mut seen, mut boss) = (seq, false);
            let end = g.time + 58.;
            while g.time < end && g.winner.is_none() {
                g.step(0.1);
                boss |= g
                    .cues_since(seen)
                    .any(|c| matches!(c.cue, Cue::BossSlain { team: 0, .. }));
                seen = g.inner.cue_seq;
            }
            if standing(&g) < before || boss || g.winner == Some(0) {
                took += 1;
            }
        }
        assert!(
            took >= 3,
            "{took} of {} wipes cost Dusk a structure or Tharvok in 60 s",
            seeds.len()
        );
    }

    /// What came of one ping: Dawn's bots that could take its call, those that
    /// took it, and those that came within `REACHED` of it (the spot, or the enemy
    /// hero it names while alive) within `WITHIN` seconds.
    #[derive(Clone, Copy, Default, Debug)]
    pub(crate) struct Answer {
        pub eligible: usize,
        pub took: usize,
        pub reached: usize,
    }
    const REACHED: f32 = 900.;
    const WITHIN: f32 = 30.;

    /// A ping `at` seconds into a self-played match of `seed`: case 0 on the enemy
    /// structure nearest Dawn's bots (a push), 1 on Dawn's structure nearest Dusk's
    /// heroes (a defence), 2 on the enemy hero in sight nearest Dawn's bots (a
    /// fight). None when the match is over or there is nothing to ping.
    pub(crate) fn trial(seed: u64, at: f32, case: usize) -> Option<(PingKind, Answer)> {
        let mut g = Game::with_seed(seed as usize % HEROES.len(), seed);
        g.inner.autopilot = true;
        run(&mut g, at, 0.1);
        if g.winner.is_some() {
            return None;
        }
        g.update_sight();
        let bots: Vec<usize> = (1..5).filter(|&j| g.alive(j)).collect();
        if bots.is_empty() {
            return None;
        }
        let centre = bots.iter().map(|&j| g.units[j].pos).sum::<Vec2>() / bots.len() as f32;
        let foes: Vec<usize> = (5..10).filter(|&j| g.alive(j)).collect();
        let fc = if foes.is_empty() {
            fountain(1)
        } else {
            foes.iter().map(|&j| g.units[j].pos).sum::<Vec2>() / foes.len() as f32
        };
        let nearest = |it: &mut dyn Iterator<Item = usize>, to: Vec2| {
            it.min_by(|&a, &b| {
                g.units[a]
                    .pos
                    .distance(to)
                    .total_cmp(&g.units[b].pos.distance(to))
            })
        };
        let structs = STRUCT0..FIRST_MINION;
        let target = match case {
            0 => nearest(&mut structs.filter(|&s| g.targetable(s, 0)), centre),
            1 => nearest(
                &mut structs.filter(|&s| g.units[s].team == 0 && g.alive(s)),
                fc,
            ),
            _ => nearest(
                &mut foes.iter().copied().filter(|&j| !g.hidden(j, 0)),
                centre,
            ),
        }?;
        let p = g.units[target].pos;
        let (kind, on) = g.ping_kind(0, p);
        let probe = Ping {
            seq: g.inner.pings_made[0] + 1,
            src: 0,
            team: 0,
            pos: p,
            kind,
            on: on.map(|j| g.tag(j)),
            time: g.time,
            call: true,
        };
        let eligible = (1..5).filter(|&j| g.can_answer(j, &probe)).count();
        g.ping(p)?;
        let took: Vec<usize> = (1..5).filter(|&j| g.answering(j)).collect();
        let mut reached = [false; 10];
        let end = g.time + WITHIN;
        while g.time < end && g.winner.is_none() {
            g.step(0.1);
            let q = match on {
                Some(t) if g.alive(t) && t < 10 => g.units[t].pos,
                _ => p,
            };
            for &j in &took {
                reached[j] |= g.alive(j) && g.units[j].pos.distance(q) < REACHED;
            }
        }
        let a = Answer {
            eligible,
            took: took.len(),
            reached: took.iter().filter(|&&j| reached[j]).count(),
        };
        Some((kind, a))
    }

    #[test]
    fn bots_take_up_pings_in_a_real_match_and_get_there() {
        let mut sum = [Answer::default(); 3];
        for seed in [31u64, 32, 33, 34] {
            for case in 0..3 {
                let at = 420. + 150. * case as f32;
                if let Some((_, a)) = trial(seed, at, case) {
                    sum[case].eligible += a.eligible;
                    sum[case].took += a.took;
                    sum[case].reached += a.reached;
                }
            }
        }
        for (case, a) in sum.iter().enumerate() {
            assert!(a.eligible >= 3, "case {case}: {a:?}");
            assert!(a.took * 10 >= a.eligible * 9, "case {case}: {a:?}");
            assert!(a.reached * 10 >= a.took * 6, "case {case}: {a:?}");
        }
    }

    /// How often Dawn's bots answer a ping across many matches: run with
    /// `cargo test --release --lib ping_response_report -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn ping_response_report() {
        let n: u64 = std::env::var("ECLIPSE_PING_N")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(120);
        let jobs: Vec<(u64, f32, usize)> = (0..n)
            .flat_map(|k| (0..3).map(move |case| (700001 + k, 300. + 60. * (k % 14) as f32, case)))
            .collect();
        let threads = 6;
        let out: Vec<(usize, Option<(PingKind, Answer)>)> = std::thread::scope(|s| {
            let hs: Vec<_> = jobs
                .chunks(jobs.len().div_ceil(threads))
                .map(|chunk| {
                    s.spawn(move || {
                        chunk
                            .iter()
                            .map(|&(seed, at, case)| (case, trial(seed, at, case)))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        let names = [
            "on an enemy structure",
            "on an allied structure",
            "on an enemy hero",
        ];
        eprintln!("| Ping | pings | read as | bots free to answer | took the call | got there in {WITHIN} s |");
        eprintln!("| --- | --- | --- | --- | --- | --- |");
        for case in 0..3 {
            let rows: Vec<(PingKind, Answer)> = out
                .iter()
                .filter(|(c, _)| *c == case)
                .filter_map(|(_, r)| *r)
                .collect();
            let mut kinds = [0usize; 4];
            let mut sum = Answer::default();
            for (k, a) in &rows {
                kinds[k.index()] += 1;
                sum.eligible += a.eligible;
                sum.took += a.took;
                sum.reached += a.reached;
            }
            let read: Vec<String> = (0..4)
                .filter(|&k| kinds[k] > 0)
                .map(|k| format!("{} {}", PING_NAMES[k], kinds[k]))
                .collect();
            let pct = |a: usize, b: usize| 100. * a as f32 / b.max(1) as f32;
            eprintln!(
                "| {} | {} | {} | {:.1} per ping | {:.1}% | {:.1}% |",
                names[case],
                rows.len(),
                read.join(", "),
                sum.eligible as f32 / rows.len().max(1) as f32,
                pct(sum.took, sum.eligible),
                pct(sum.reached, sum.took)
            );
        }
    }
}
