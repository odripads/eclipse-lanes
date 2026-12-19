// Included into sim.rs: how bots spend their gold and use their items. They
// build their recommended items (`items::BUILDS`) one quick-buy goal at a time,
// buy parts wherever they are (away from a shop into the stash, which the
// courier then brings out), and use the newer item actives in a fight. The old
// hidden-shop errand stays behind the exclusive-stock flag.

impl Game {
    /// Bot `i`'s build: the recommended items, with the Clearwater Charm (or
    /// another active the enemy lineup calls for) slotted in after the boots
    /// when it isn't already there.
    fn bot_build(&self, i: usize) -> [Option<usize>; 9] {
        let h = self.hero_kind(i).unwrap_or(0) % BUILDS.len();
        let mut out = [None; 9];
        let base = BUILDS[h];
        let urgent = self.held_down(i);
        let pick = self
            .bot_active_pick(i)
            .filter(|k| urgent || !base.contains(k));
        let mut n = 0;
        for (j, &k) in base.iter().enumerate() {
            if urgent && Some(k) == pick {
                continue;
            }
            out[n] = Some(k);
            n += 1;
            if (j == BUILD_EARLY && !urgent) || (j == 0 && urgent) {
                if let Some(p) = pick {
                    out[n] = Some(p);
                    n += 1;
                }
            }
        }
        out
    }

    /// Bot `i` has `ITEMS[k]`: owns it, or built it into an item it owns.
    fn bot_has(&self, i: usize, k: usize) -> bool {
        self.owned(i, k) > 0 || (0..ITEM_KINDS).any(|u| self.owned(i, u) > 0 && contains(u, k))
    }

    /// The next entry of bot `i`'s build after the starting consumable that it
    /// doesn't have yet: the early components, then the completed items.
    fn bot_next(&self, i: usize) -> Option<usize> {
        self.bot_build(i)
            .into_iter()
            .skip(1)
            .flatten()
            .find(|&k| !self.bot_has(i, k))
    }

    /// The first completed item of bot `i`'s build it doesn't have yet. A bot
    /// that keeps dying (`behind`) gets its build's health item first (Galeborne
    /// Greaves or Cairnstone Mantle, whichever comes first; the Mantle if neither).
    pub(crate) fn bot_next_goal(&self, i: usize) -> Option<usize> {
        let build = self.bot_build(i);
        let mut upgrades = build
            .into_iter()
            .flatten()
            .filter(|&k| ITEMS[k].category == Category::Upgrade);
        if self.behind(i) {
            let health = upgrades
                .clone()
                .find(|&k| k == GALEBORNE_GREAVES || k == CAIRNSTONE_MANTLE)
                .unwrap_or(CAIRNSTONE_MANTLE);
            if !self.bot_has(i, health) {
                return Some(health);
            }
        }
        upgrades.find(|&k| !self.bot_has(i, k))
    }

    /// Gold bot `i` keeps back: after 15 minutes, enough to buy back.
    fn bot_reserve(&self, i: usize) -> usize {
        if self.time > 900. {
            self.buyback_cost(i)
        } else {
            0
        }
    }

    /// Bot shopping, each think: a consumable when home early on, a Lodestar
    /// Scroll when out of them, Watchlights for the ward carrier, then the build's next part wherever the bot stands
    /// (into the stash away from a shop), selling a spare item for room at the
    /// base shop, and the courier for whatever waits in the stash.
    fn bot_shop(&mut self, i: usize) {
        if self.winner.is_some() {
            return;
        }
        let h = self.hero_kind(i).unwrap_or(0) % BUILDS.len();
        let reach = self.shops_in_reach(i);
        let reserve = self.bot_reserve(i);
        // a flask or a tea, restocked at the base shop before the mid game,
        // three at most
        let starter = BUILDS[h][0];
        if ITEMS[starter].category == Category::Consumable
            && self.time < 900.
            && reach & AT_BASE != 0
            && self.inner.purse[i].ledger.used_worth < 2 * SHOP[starter].2
            && self.owned(i, starter) == 0
            && self.units[i].gold >= SHOP[starter].2 + reserve
        {
            self.buy_by(i, starter);
        }
        // a Lodestar Scroll in hand once the first completed item is in (the game
        // gives one at the start and one each death; a bot that read its last
        // buys the next at the base)
        if reach & AT_BASE != 0
            && self.inner.purse[i].first_done.is_some()
            && self.owned(i, LODESTAR) == 0
            && self.held(i) < MAX_ITEMS
            && self.units[i].gold >= SHOP[LODESTAR].2 + reserve
        {
            self.buy_by(i, LODESTAR);
        }
        // the ward carrier keeps a Watchlight or two once its first component is
        // in, leaving the last ones in the stock to the rest of the team
        if self.ward_carrier(i)
            && self.bot_has(i, BUILDS[h][1])
            && self.owned(i, WATCHLIGHT) < WARD_CARRY
            && self.ward_stock(self.units[i].team) >= 2
            && self.units[i].gold >= SHOP[WATCHLIGHT].2 + reserve
        {
            self.buy_by(i, WATCHLIGHT);
        }
        for _ in 0..8 {
            // an early component, bought outright
            if let Some(k) = self.bot_next(i).filter(|&k| ITEMS[k].category == Category::Basic) {
                let gold = self.units[i].gold.saturating_sub(reserve);
                if !self.price_now(i, k).is_some_and(|c| c <= gold) {
                    break;
                }
                // at the base with a full bag, sell junk before it lands in the stash
                if reach & AT_BASE != 0 && self.held(i) >= MAX_ITEMS {
                    self.bot_sell_spare(i);
                }
                if !self.buy_by(i, k) {
                    break;
                }
                continue;
            }
            let goal = self.bot_next_goal(i);
            if self.inner.purse[i].goal != goal {
                self.set_goal_by(i, goal);
            }
            let Some(k) = self.quick_buy_next(i) else {
                break;
            };
            let gold = self.units[i].gold.saturating_sub(reserve);
            match self.price_now(i, k) {
                Some(cost) if cost <= gold => {
                    // at the base with a full bag, sell junk before the new
                    // part lands in the stash
                    if reach & AT_BASE != 0 && self.held(i) >= MAX_ITEMS {
                        self.bot_sell_spare(i);
                    }
                    if !self.buy_by(i, k) {
                        break;
                    }
                }
                Some(_) => break,
                // no room (or sold only elsewhere): make room at the base shop
                None => {
                    if reach & AT_BASE == 0 || !self.bot_sell_spare(i) {
                        break;
                    }
                }
            }
        }
        if self.alive(i) && reach & AT_BASE == 0 && slots_used(&self.inner.purse[i].stash) > 0 {
            self.courier_deliver_by(i);
        }
    }

    /// Sell bot `i`'s cheapest inventory item that its build doesn't need any
    /// more (a used-up part, a spare consumable). False when there is none.
    fn bot_sell_spare(&mut self, i: usize) -> bool {
        if self.held(i) < MAX_ITEMS {
            return false;
        }
        // what the rest of the build still uses
        let mut keep = [0usize; ITEM_KINDS];
        fn mark(k: usize, keep: &mut [usize; ITEM_KINDS]) {
            keep[k] += 1;
            for &p in ITEMS[k].parts {
                mark(p, keep);
            }
        }
        for k in self.bot_build(i).into_iter().flatten() {
            mark(k, &mut keep);
        }
        let items = self.units[i].items;
        // an active (bought for this lineup) is never spare, nor a Watchlight,
        // nor a Lodestar Scroll (it can't be sold)
        let spare = (0..ITEM_KINDS)
            .filter(|&k| items[k] > 0 && keep[k] == 0 && k != WATCHLIGHT && Self::sellable(k))
            .filter(|&k| ITEMS[k].active.is_none() || stacks(k))
            .min_by_key(|&k| SHOP[k].2);
        match spare {
            Some(k) => self.sell_by(i, k),
            None => false,
        }
    }

    /// Legacy exclusive-stock errand, disabled while every item is at base:
    /// where bot `i` should walk when its next part is hidden-shop-only.
    pub(crate) fn bot_errand(&self, i: usize) -> Option<Vec2> {
        if !EXCLUSIVE_SHOP_STOCK || self.time < 600. || self.inner.ex[i].retreat {
            return None;
        }
        let k = self.quick_buy_next(i)?;
        if ITEMS[k].sold != AT_HIDDEN || self.shops_in_reach(i) & AT_HIDDEN != 0 {
            return None;
        }
        let u = &self.units[i];
        if u.hp < 0.6 * u.max_hp || u.gold < SHOP[k].2 + self.bot_reserve(i) {
            return None;
        }
        let team = u.team;
        if self.heroes_near(team, u.pos, 1200.) > 0 {
            return None;
        }
        // the hidden shop on our own side of the river
        let shop = SHOP_SITES
            .iter()
            .filter(|(s, _)| *s == Site::Hidden)
            .map(|&(_, p)| p)
            .min_by(|a, b| a.distance(fountain(team)).total_cmp(&b.distance(fountain(team))))?;
        (u.pos.distance(shop) < 2600.).then_some(shop)
    }

    /// The newer item actives in a fight: the Censer for hurt allies, the
    /// Mantle and the Mirror when under fire, the Scepter on an enemy hero in a
    /// fight, the Halo on enemies close, the Blood Moon while trading blows, and
    /// a flask or a tea out of combat.
    fn ai_more_items(&mut self, i: usize) {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let hpf = self.units[i].hp / self.units[i].max_hp.max(1.);
        let mpf = self.units[i].mana / self.units[i].max_mana.max(1.);
        let foes = self.heroes_near(team, pos, 900.);
        let slot = |k: usize| active_slot(k).unwrap_or(usize::MAX);
        // Dawnchime Censer
        let censer = slot(DAWNCHIME_CENSER);
        if self.item_ready(i, censer) {
            let (r, ..) = CENSER_HEAL;
            let hurt = (0..10)
                .filter(|&j| {
                    self.units[j].team == team
                        && self.alive(j)
                        && self.units[j].pos.distance(pos) <= r
                        && self.units[j].hp < 0.6 * self.units[j].max_hp
                })
                .count();
            if hurt >= 2 || (hpf < 0.4 && foes > 0) {
                self.use_item_by(i, censer, pos);
            }
        }
        if foes > 0 {
            // Emberveil Cloak: shield a teamfight or an ally about to fall
            let cloak = slot(EMBERVEIL_CLOAK);
            if self.item_ready(i, cloak) {
                let hurt = (0..10)
                    .filter(|&j| {
                        self.units[j].team == team
                            && self.alive(j)
                            && self.units[j].pos.distance(pos) <= AURA_RADIUS
                            && self.units[j].hp < 0.65 * self.units[j].max_hp
                    })
                    .count();
                if hurt >= 2 || (hurt >= 1 && foes >= 2) || hpf < 0.4 {
                    self.use_item_by(i, cloak, pos);
                }
            }
            // Cairnstone Mantle
            let mantle = slot(CAIRNSTONE_MANTLE);
            if hpf < 0.7 && self.item_ready(i, mantle) {
                self.use_item_by(i, mantle, pos);
            }
            // Twinlight Mirror: an enemy hero near is casting, or we are hurt
            let mirror = slot(TWINLIGHT_MIRROR);
            if self.item_ready(i, mirror) {
                let casting = (0..10).any(|j| {
                    self.units[j].team != team
                        && self.alive(j)
                        && !self.hidden(j, team)
                        && self.units[j].pos.distance(pos) <= 800.
                        && self.inner.ex[j].casting.is_some()
                });
                if casting || hpf < 0.5 {
                    self.use_item_by(i, mirror, pos);
                }
            }
            // Hushfall Scepter: the nearest enemy hero, unless already shut down
            let hush = slot(HUSHFALL_SCEPTER);
            if self.item_ready(i, hush) {
                let target = (0..10)
                    .filter(|&j| {
                        let e = &self.inner.ex[j];
                        self.units[j].team != team
                            && self.alive(j)
                            && !self.hidden(j, team)
                            && self.units[j].pos.distance(pos) <= HUSH.0 - 50.
                            && e.silence <= 0.
                            && e.stun <= 0.
                    })
                    .min_by(|&a, &b| {
                        self.units[a].pos.distance(pos).total_cmp(&self.units[b].pos.distance(pos))
                    });
                if let Some(j) = target {
                    let at = self.units[j].pos;
                    if self.allies_near(team, at, 900.) >= 2 || hpf < 0.5 {
                        self.use_item_by(i, hush, at);
                    }
                }
            }
            // Frostveil Halo: enemy heroes inside the ring
            let halo = slot(FROSTVEIL_HALO);
            if self.item_ready(i, halo) && self.heroes_near(team, pos, FROST_RING.0 - 80.) > 0 {
                self.use_item_by(i, halo, pos);
            }
        }
        // Bloodmoon Fang: on while trading blows and healthy, off otherwise
        let fang = slot(BLOODMOON_FANG);
        if self.item_ready(i, fang) {
            let on = self.inner.ex[i].blood;
            let want = hpf > 0.45 && self.heroes_near(team, pos, 700.) > 0;
            if on != want {
                self.use_item_by(i, fang, pos);
            }
        }
        // out of combat and not on the way home (the fountain heals for
        // free): a flask when hurt, a tea when low on mana
        let home = pos.distance(fountain(team)) <= SHOP_RADIUS + 500.;
        if foes == 0 && !home {
            let flask = slot(DAWNMILK_FLASK);
            if hpf < 0.55 && self.inner.ex[i].flask <= 0. && self.item_ready(i, flask) {
                self.use_item_by(i, flask, pos);
            }
            let tea = slot(DUSKBERRY_TEA);
            if mpf < 0.4 && self.inner.ex[i].tea <= 0. && self.item_ready(i, tea) {
                self.use_item_by(i, tea, pos);
            }
        }
        self.ai_final_items(i);
    }

    /// The boot actives: Quickstep or Sprint to run or chase, Welltap or
    /// Replenish when the team is dry, Steadfast or Brace under fire or slowed.
    /// Then Rift Dash out of trouble or onto a weak enemy hero, Rally and Arc
    /// Burst in a fight, Hex like the Scepter's silence, Frenzy while trading
    /// blows with a hero, and Briar Ward when enemy heroes are hitting us.
    fn ai_final_items(&mut self, i: usize) {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let id = self.units[i].id;
        let hpf = self.units[i].hp / self.units[i].max_hp.max(1.);
        let mpf = self.units[i].mana / self.units[i].max_mana.max(1.);
        let foes = self.heroes_near(team, pos, 900.);
        let slot = |k: usize| active_slot(k).unwrap_or(usize::MAX);
        // the enemy heroes we can see within `r`, weakest first
        let enemies = |g: &Game, r: f32| {
            let mut v: Vec<usize> = (0..10)
                .filter(|&j| {
                    g.units[j].team != team
                        && g.alive(j)
                        && !g.hidden(j, team)
                        && g.units[j].pos.distance(pos) <= r
                })
                .collect();
            v.sort_by(|&a, &b| g.units[a].hp.total_cmp(&g.units[b].hp));
            v
        };
        let weak = |g: &Game, j: usize| g.units[j].hp < 0.35 * g.units[j].max_hp;
        // Sunstride and Wellspring: two heroes short of mana, or ourselves nearly dry
        for (boots, (r, base, _)) in [(SUNSTRIDE_SABATONS, WELLTAP), (WELLSPRING_SABATONS, REPLENISH)] {
            let well = slot(boots);
            if self.item_ready(i, well) {
                let dry = (0..10)
                    .filter(|&j| {
                        let u = &self.units[j];
                        u.team == team && self.alive(j) && u.pos.distance(pos) <= r && u.max_mana - u.mana >= base
                    })
                    .count();
                if dry >= 2 || (mpf < 0.25 && foes > 0) {
                    self.use_item_by(i, well, pos);
                }
            }
        }
        if foes == 0 {
            return;
        }
        // Galeborne and Rampart: hurt, or slowed hard, with enemy heroes near
        for boots in [GALEBORNE_GREAVES, RAMPART_GREAVES] {
            let brace = slot(boots);
            if self.item_ready(i, brace) {
                let e = &self.inner.ex[i];
                if hpf < 0.6 || (e.slow > 0. && e.slow_pct >= 0.25) {
                    self.use_item_by(i, brace, pos);
                }
            }
        }
        // Hasteweave and Rushgale: run when hurt, chase a weak enemy hero when healthy
        for boots in [HASTEWEAVE_BOOTS, RUSHGALE_STRIDERS] {
            let sprint = slot(boots);
            if self.item_ready(i, sprint) {
                let chase = hpf > 0.5 && enemies(self, 900.).first().is_some_and(|&j| weak(self, j));
                if hpf < 0.35 || chase {
                    self.use_item_by(i, sprint, pos);
                }
            }
        }
        // Skyrift Shard: out of reach of the enemy when low, onto a weak enemy
        // hero when healthy (never under an enemy tower)
        let rift = slot(SKYRIFT_SHARD);
        if self.item_ready(i, rift) {
            let (reach, ..) = RIFT_DASH;
            if hpf < 0.3 && self.heroes_near(team, pos, 700.) > 0 {
                let home = fountain(team);
                let aim = pos + (home - pos).normalize_or_zero() * reach;
                if self.under_enemy_tower(team, landing(pos, aim, reach)).is_none() {
                    self.use_item_by(i, rift, aim);
                }
            } else if hpf > 0.5 {
                let target = enemies(self, reach + 100.).into_iter().find(|&j| {
                    let d = self.units[j].pos.distance(pos);
                    weak(self, j) && d > self.units[i].range + 150.
                });
                if let Some(j) = target {
                    let at = self.units[j].pos;
                    if self.under_enemy_tower(team, at).is_none() && self.allies_near(team, at, 1000.) + 1 >= self.heroes_near(team, at, 1000.) {
                        self.use_item_by(i, rift, at);
                    }
                }
            }
        }
        // Highcrest Banner: a teamfight, or a hurt retreat with company
        let rally = slot(HIGHCREST_BANNER);
        if self.item_ready(i, rally) {
            let (r, ..) = RALLY;
            let fight = self.allies_near(team, pos, r) >= 2 && foes >= 2;
            if fight || (hpf < 0.3 && self.allies_near(team, pos, r) >= 2) {
                self.use_item_by(i, rally, pos);
            }
        }
        // Wyrdwood Staff: the nearest enemy hero not already shut down
        let hex = slot(WYRDWOOD_STAFF);
        if self.item_ready(i, hex) {
            let target = enemies(self, HEX.0 - 50.)
                .into_iter()
                .filter(|&j| {
                    let e = &self.inner.ex[j];
                    e.silence <= 0. && e.stun <= 0. && e.hex <= 0.
                })
                .min_by(|&a, &b| self.units[a].pos.distance(pos).total_cmp(&self.units[b].pos.distance(pos)));
            if let Some(j) = target {
                let at = self.units[j].pos;
                if self.allies_near(team, at, 900.) >= 2 || hpf < 0.5 {
                    self.use_item_by(i, hex, at);
                }
            }
        }
        // Ravenous Sickle: trading blows with an enemy hero while healthy enough
        let frenzy = slot(RAVENOUS_SICKLE);
        if self.item_ready(i, frenzy) && hpf > 0.4 && self.time - self.inner.ex[i].hero_aggro < 1. {
            self.use_item_by(i, frenzy, pos);
        }
        // Arcflare Wand: a kill in reach, or a fight on
        let arc = slot(ARCFLARE_WAND);
        if self.item_ready(i, arc) {
            let (r, base, per, share, ..) = ARC_BURST;
            let burst = base + per * self.units[i].level as f32 + share * self.ap(i);
            let in_reach = enemies(self, r - 50.);
            let kill = in_reach.iter().copied().find(|&j| self.units[j].hp <= burst * 0.9);
            let fight = (self.allies_near(team, pos, 900.) >= 2 && in_reach.len() >= 2).then(|| in_reach[0]);
            if let Some(j) = kill.or(fight) {
                let at = self.units[j].pos;
                self.use_item_by(i, arc, at);
            }
        }
        // Briarhide Cuirass: an enemy hero is hitting us
        let briar = slot(BRIARHIDE_CUIRASS);
        if self.item_ready(i, briar) {
            let hit_by = enemies(self, 700.)
                .into_iter()
                .filter(|&j| self.inner.ex[j].target.is_some_and(|t| t == (i, id)))
                .count();
            if hit_by >= 1 && hpf < 0.9 {
                self.use_item_by(i, briar, pos);
            }
        }
    }
}
