// Included into sim.rs: the item economy's rules. The items themselves are data
// in `items.rs`; this is buying and selling, the stash, recipes and the
// quick-buy goal, the courier, and what item actives and passives do.

/// A hero's gold, booked as it moves (see `Game::ledger`). Two balances hold at
/// all times for a hero whose gold only ever changed through the game:
/// `gold == earned + refunded - spent - lost - buyback`, and the worth of what
/// it owns (inventory, stash, courier, paid recipes) equals
/// `spent - sold_worth - used_worth`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ledger {
    /// Bounties and passive income.
    pub earned: usize,
    /// Paid for items and recipes.
    pub spent: usize,
    /// Back from selling.
    pub refunded: usize,
    /// Lost on dying.
    pub lost: usize,
    /// Paid to buy back.
    pub buyback: usize,
    /// Full price of the items sold, and of the consumable charges used.
    pub sold_worth: usize,
    pub used_worth: usize,
}

/// A hero's shopping state beside its inventory (`Unit::items`).
#[derive(Clone, Copy, Debug)]
pub struct Purse {
    /// Items waiting at the fountain (`STASH_SLOTS` slots). Bought away from a
    /// shop, they wait here for the courier or the hero's next visit home.
    pub stash: [usize; ITEM_KINDS],
    /// Recipes paid for and not yet used, per completed item.
    pub recipes: [usize; ITEM_KINDS],
    /// The quick-buy goal: the item being built toward.
    pub goal: Option<usize>,
    /// Which item sits in which inventory slot (keys 1 to 6).
    pub slots: [Option<usize>; MAX_ITEMS],
    pub ledger: Ledger,
    /// Sim time the hero first owned a completed item.
    pub first_done: Option<f32>,
}

impl Default for Purse {
    fn default() -> Self {
        Purse {
            stash: [0; ITEM_KINDS],
            recipes: [0; ITEM_KINDS],
            goal: None,
            slots: [None; MAX_ITEMS],
            ledger: Ledger::default(),
            first_done: None,
        }
    }
}

/// Courier: walking speed, health, seconds to come back after it is killed, the
/// enemy hero's bounty for killing it, and how close it hands items over.
pub const COURIER_SPEED: f32 = 380.;
pub const COURIER_HP: f32 = 300.;
pub const COURIER_RESPAWN: f32 = 90.;
pub const COURIER_BOUNTY: usize = 100;
pub const COURIER_REACH: f32 = 150.;

/// What a team's courier is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Errand {
    /// Waiting by the fountain (or walking back to it to fetch an order).
    Idle,
    /// Carrying a hero's stash out to that hero.
    Deliver(usize),
    /// Walking home; anything still carried goes back into its owner's stash.
    Return,
}

/// Each team's courier: a unit (`Kind::Courier`) that ferries stash items out
/// to heroes, one hero's order at a time, first come first served.
#[derive(Clone, Debug)]
pub struct Courier {
    /// Its index in `Game::units`.
    pub unit: usize,
    pub errand: Errand,
    /// Items it carries, and whose they are.
    pub carry: [usize; ITEM_KINDS],
    pub owner: Option<usize>,
    /// Heroes waiting for a delivery.
    pub queue: Vec<usize>,
    /// Sim time it comes back after being killed.
    pub back_at: f32,
    pub deliveries: usize,
    pub deaths: usize,
}

/// Where team `team`'s courier waits: beside the fountain, off the walk out.
pub fn courier_home(team: usize) -> Vec2 {
    let f = fountain(team);
    let out = (vec2(SIZE / 2., SIZE / 2.) - f).normalize();
    nav::grid().nearest_open(f + vec2(-out.y, out.x) * 190. + out * 40.)
}

fn pool_has(pool: &[usize; ITEM_KINDS], parts: &[usize]) -> bool {
    parts
        .iter()
        .all(|&p| pool[p] >= parts.iter().filter(|&&q| q == p).count())
}

fn sum_pools(a: &[usize; ITEM_KINDS], b: &[usize; ITEM_KINDS]) -> [usize; ITEM_KINDS] {
    let mut s = *a;
    for k in 0..ITEM_KINDS {
        s[k] += b[k];
    }
    s
}

/// Worth of a pool of items at full price.
pub fn pool_worth(pool: &[usize; ITEM_KINDS]) -> usize {
    (0..ITEM_KINDS).map(|k| pool[k] * full_cost(k)).sum()
}

/// Inventory (or stash) slots `pool` takes: a stack of consumables takes one.
pub fn slots_used(pool: &[usize; ITEM_KINDS]) -> usize {
    (0..ITEM_KINDS)
        .map(|k| if stacks(k) { pool[k].min(1) } else { pool[k] })
        .sum()
}

/// Combine every recipe paid for whose parts are in one place: the inventory,
/// the stash, or (`together`: the hero is at its base shop) both. Recipes made
/// of other completed items wait for those to form first. Returns the items
/// formed, deepest last.
fn combine_pools(
    inv: &mut [usize; ITEM_KINDS],
    stash: &mut [usize; ITEM_KINDS],
    recipes: &mut [usize; ITEM_KINDS],
    together: bool,
    elsewhere: &[usize; ITEM_KINDS],
) -> usize {
    let mut formed = 0;
    for d in 1..=2 {
        for k in 0..ITEM_KINDS {
            if depth(k) != d {
                continue;
            }
            let parts = ITEMS[k].parts;
            while recipes[k] > 0 {
                if ITEMS[k].active.is_some() && !stacks(k) && inv[k] + stash[k] + elsewhere[k] > 0 {
                    break;
                }
                if pool_has(inv, parts) {
                    for &p in parts {
                        inv[p] -= 1;
                    }
                    inv[k] += 1;
                } else if pool_has(stash, parts) {
                    for &p in parts {
                        stash[p] -= 1;
                    }
                    stash[k] += 1;
                } else if together && pool_has(&sum_pools(inv, stash), parts) {
                    for &p in parts {
                        if inv[p] > 0 {
                            inv[p] -= 1;
                        } else {
                            stash[p] -= 1;
                        }
                    }
                    inv[k] += 1;
                } else {
                    break;
                }
                recipes[k] -= 1;
                formed += 1;
            }
        }
    }
    formed
}

/// A purchase worked out in full before anything changes hands.
struct Deal {
    gold: usize,
    inv: [usize; ITEM_KINDS],
    stash: [usize; ITEM_KINDS],
    recipes: [usize; ITEM_KINDS],
}

struct Handover {
    inv: [usize; ITEM_KINDS],
    stash: [usize; ITEM_KINDS],
    recipes: [usize; ITEM_KINDS],
    carry: [usize; ITEM_KINDS],
    moved: bool,
}

/// Recursively list what buying `k` takes, using what `free` already holds
/// (except for the top item itself, which is always a new copy). Basics are
/// added to `buy`, recipes to `pay`. False if a part cannot be bought here.
fn plan_item(
    k: usize,
    top: bool,
    reach: u8,
    free: &mut [usize; ITEM_KINDS],
    recipes: &mut [usize; ITEM_KINDS],
    buy: &mut [usize; ITEM_KINDS],
    pay: &mut [usize; ITEM_KINDS],
) -> bool {
    if !top && free[k] > 0 {
        free[k] -= 1;
        return true;
    }
    let it = &ITEMS[k];
    if it.category != Category::Upgrade {
        // in person at a shop that sells it, or from anywhere into the stash
        if it.sold & reach == 0 && it.sold & AT_BASE == 0 {
            return false;
        }
        buy[k] += 1;
        return true;
    }
    for &p in it.parts {
        if !plan_item(p, false, reach, free, recipes, buy, pay) {
            return false;
        }
    }
    if recipes[k] > 0 {
        recipes[k] -= 1;
    } else {
        pay[k] += 1;
    }
    true
}

impl Game {
    // ---------------------------------------------------------------- reading

    /// Hero `i`'s shopping state (stash, recipes, goal, slots, gold ledger).
    pub fn purse(&self, i: usize) -> &Purse {
        &self.inner.purse[i.min(9)]
    }

    /// Shops hero `i` can buy from in person now (`AT_BASE`, `AT_SIDE`,
    /// `AT_HIDDEN` bits): its own base shop when alive near the fountain or dead,
    /// and any side or hidden shop it stands at.
    pub fn shops_in_reach(&self, i: usize) -> u8 {
        if i >= 10 {
            return 0;
        }
        let mut bits = if self.can_shop(i) { AT_BASE } else { 0 };
        if self.alive(i) {
            let p = self.units[i].pos;
            for (s, at) in SHOP_SITES {
                if p.distance(at) <= SITE_RADIUS {
                    bits |= site_bit(s);
                }
            }
        }
        bits
    }

    /// Items hero `i` holds (inventory slots taken; a stack takes one).
    pub fn held(&self, i: usize) -> usize {
        slots_used(&self.units[i].items)
    }

    /// Recipe of completed item `k`: (parts, recipe gold); None for the rest.
    pub fn recipe(k: usize) -> Option<(&'static [usize], usize)> {
        recipe_of(k)
    }

    /// The inventory as slots 1 to 6: items keep the slot they landed in, new ones
    /// take the first free slot.
    pub fn item_slots(&self, i: usize) -> [Option<usize>; MAX_ITEMS] {
        let items = &self.units[i].items;
        let stored = self.inner.purse.get(i).map_or([None; MAX_ITEMS], |p| p.slots);
        let mut need = [0usize; ITEM_KINDS];
        for k in 0..ITEM_KINDS {
            need[k] = if stacks(k) { items[k].min(1) } else { items[k] };
        }
        let mut out = [None; MAX_ITEMS];
        for s in 0..MAX_ITEMS {
            if let Some(k) = stored[s] {
                if k < ITEM_KINDS && need[k] > 0 {
                    out[s] = Some(k);
                    need[k] -= 1;
                }
            }
        }
        for k in 0..ITEM_KINDS {
            while need[k] > 0 {
                let Some(s) = out.iter().position(|o| o.is_none()) else {
                    break;
                };
                out[s] = Some(k);
                need[k] -= 1;
            }
        }
        out
    }

    fn sync_slots(&mut self, i: usize) {
        if i < 10 {
            self.inner.purse[i].slots = self.item_slots(i);
        }
    }

    fn carried(&self, i: usize) -> [usize; ITEM_KINDS] {
        let c = &self.inner.couriers[self.units[i].team];
        if c.owner == Some(i) { c.carry } else { [0; ITEM_KINDS] }
    }

    fn owned_pool(&self, i: usize) -> [usize; ITEM_KINDS] {
        let held = sum_pools(&self.units[i].items, &self.inner.purse[i].stash);
        sum_pools(&held, &self.carried(i))
    }

    /// Copies of `ITEMS[k]` hero `i` owns: inventory, stash and on its courier.
    pub fn owned(&self, i: usize, k: usize) -> usize {
        self.owned_pool(i)[k]
    }

    /// Worth at full price of everything hero `i` owns, paid recipes included.
    pub fn worth(&self, i: usize) -> usize {
        let p = &self.inner.purse[i];
        let c = &self.inner.couriers[self.units[i].team];
        let carried = if c.owner == Some(i) { pool_worth(&c.carry) } else { 0 };
        let recipes: usize = (0..ITEM_KINDS).map(|k| p.recipes[k] * ITEMS[k].cost).sum();
        pool_worth(&self.units[i].items) + pool_worth(&p.stash) + carried + recipes
    }

    /// Hero `i`'s gold ledger.
    pub fn ledger(&self, i: usize) -> Ledger {
        self.inner.purse[i].ledger
    }

    /// Gold to hero `k` from the game (bounties, income).
    fn earn(&mut self, k: usize, gold: usize) {
        self.units[k].gold += gold;
        if k < 10 {
            self.inner.purse[k].ledger.earned += gold;
        }
    }

    // ---------------------------------------------------------------- buying

    fn has_unique_active(&self, i: usize, k: usize) -> bool {
        ITEMS[k].active.is_some() && !stacks(k) && self.owned(i, k) > 0
    }

    fn deal(&self, i: usize, k: usize) -> Option<Deal> {
        if i >= 10 || k >= ITEM_KINDS || self.winner.is_some() {
            return None;
        }
        // one of each item with an active (consumables stack)
        if self.has_unique_active(i, k) {
            return None;
        }
        // Watchlights: from the team's limited stock, `WARD_CARRY` at most
        if k == WATCHLIGHT
            && (self.ward_stock(self.units[i].team) == 0 || self.owned(i, k) >= WARD_CARRY)
        {
            return None;
        }
        let reach = self.shops_in_reach(i);
        let p = &self.inner.purse[i];
        let mut free = self.owned_pool(i);
        let mut recipes = p.recipes;
        let mut buy = [0; ITEM_KINDS];
        let mut pay = [0; ITEM_KINDS];
        if !plan_item(k, true, reach, &mut free, &mut recipes, &mut buy, &mut pay) {
            return None;
        }
        let gold: usize = (0..ITEM_KINDS)
            .map(|c| buy[c] * ITEMS[c].cost + pay[c] * ITEMS[c].cost)
            .sum();
        let before = self.units[i].items;
        let mut inv = before;
        let mut stash = p.stash;
        let mut recipes = p.recipes;
        for c in 0..ITEM_KINDS {
            // in person at a shop selling it: into the inventory; else the stash
            if ITEMS[c].sold & reach != 0 {
                inv[c] += buy[c];
            } else {
                stash[c] += buy[c];
            }
            recipes[c] += pay[c];
        }
        let together = reach & AT_BASE != 0;
        combine_pools(&mut inv, &mut stash, &mut recipes, together, &self.carried(i));
        // too much in the inventory: the newest things wait in the stash
        while slots_used(&inv) > MAX_ITEMS {
            let spill = std::iter::once(k)
                .chain((0..ITEM_KINDS).rev().filter(|&c| buy[c] > 0))
                .find(|&c| inv[c] > before[c]);
            let Some(c) = spill else {
                return None;
            };
            inv[c] -= 1;
            stash[c] += 1;
        }
        if slots_used(&stash) > STASH_SLOTS.max(slots_used(&p.stash)) {
            return None;
        }
        Some(Deal {
            gold,
            inv,
            stash,
            recipes,
        })
    }

    /// Gold buying `ITEMS[k]` costs hero `i` now: its price less the parts it
    /// already owns (inventory and stash) and recipes it has paid for. None when
    /// it can't be bought here and now (sold elsewhere, no room, one already).
    pub fn price_now(&self, i: usize, k: usize) -> Option<usize> {
        self.deal(i, k).map(|d| d.gold)
    }

    /// What `ITEMS[k]` costs hero `i` now (see `price_now`); its full price when
    /// it can't be bought.
    pub fn price(&self, i: usize, k: usize) -> usize {
        self.price_now(i, k).unwrap_or(SHOP[k].2)
    }

    /// Hero `i` can buy `ITEMS[k]` right now: sold where it stands (base-shop
    /// items from anywhere, into the stash), gold, and room.
    pub fn can_buy(&self, i: usize, k: usize) -> bool {
        self.deal(i, k)
            .is_some_and(|d| d.gold <= self.units[i].gold)
    }

    /// Buy `ITEMS[k]` for hero `i`: a completed item buys whatever parts and
    /// recipes are missing and forms at once where its parts meet. At a shop it
    /// lands in the inventory (the stash when that is full); away from one,
    /// base-shop items go to the stash for the courier.
    pub(crate) fn buy_by(&mut self, i: usize, k: usize) -> bool {
        let Some(d) = self.deal(i, k) else {
            return false;
        };
        if d.gold > self.units[i].gold {
            return false;
        }
        let goal = self.inner.purse[i].goal;
        let had = goal.map_or(0, |g| self.owned(i, g));
        if k == WATCHLIGHT {
            let t = self.units[i].team.min(1);
            self.inner.ward_stock[t] -= 1;
        }
        self.units[i].gold -= d.gold;
        self.units[i].items = d.inv;
        let p = &mut self.inner.purse[i];
        p.ledger.spent += d.gold;
        p.stash = d.stash;
        p.recipes = d.recipes;
        // the goal bought, or formed from the part just bought: reached
        if goal.is_some_and(|g| self.owned(i, g) > had) {
            self.inner.purse[i].goal = None;
        }
        self.after_change(i, true);
        true
    }

    /// Pay the recipe of completed item `k` for hero `i` (from anywhere): its
    /// parts combine as soon as they are in one place.
    pub(crate) fn buy_recipe_by(&mut self, i: usize, k: usize) -> bool {
        let Some((_, gold)) = recipe_of(k) else {
            return false;
        };
        if i >= 10 || self.winner.is_some() || self.units[i].gold < gold || self.has_unique_active(i, k) {
            return false;
        }
        self.units[i].gold -= gold;
        let p = &mut self.inner.purse[i];
        p.ledger.spent += gold;
        p.recipes[k] += 1;
        self.after_change(i, false);
        true
    }

    /// Paid recipes and parts combine where they meet, the stash empties into
    /// the inventory at the base shop, a goal reached is cleared, the goal's
    /// recipes are paid once its parts are together, and slots and stats follow.
    fn after_change(&mut self, i: usize, changed: bool) {
        let held = self.units[i].items;
        let goal_had = self.inner.purse[i].goal.map_or(0, |g| self.owned(i, g));
        let carried = self.carried(i);
        for _ in 0..4 {
            let together = self.shops_in_reach(i) & AT_BASE != 0;
            let p = &mut self.inner.purse[i];
            let mut inv = self.units[i].items;
            let before = inv.iter().zip(p.stash.iter()).map(|(a, b)| a + b).sum::<usize>();
            combine_pools(&mut inv, &mut p.stash, &mut p.recipes, together, &carried);
            if together {
                // the stash empties into free slots at the base shop
                for k in 0..ITEM_KINDS {
                    while p.stash[k] > 0 {
                        let mut next = inv;
                        next[k] += 1;
                        if slots_used(&next) > MAX_ITEMS {
                            break;
                        }
                        inv = next;
                        p.stash[k] -= 1;
                    }
                }
            }
            self.units[i].items = inv;
            // the goal formed, in the inventory or the stash: reached
            if let Some(g) = self.inner.purse[i].goal {
                if self.owned(i, g) > goal_had {
                    self.inner.purse[i].goal = None;
                }
            }
            let after = inv.iter().zip(self.inner.purse[i].stash.iter()).map(|(a, b)| a + b).sum::<usize>();
            let paid = self.pay_goal_recipe(i);
            if !paid && after == before {
                break;
            }
        }
        self.sync_slots(i);
        if changed || self.units[i].items != held {
            self.recompute(i);
        }
        if self.inner.purse[i].first_done.is_none()
            && (0..ITEM_KINDS).any(|k| ITEMS[k].category == Category::Upgrade && self.owned(i, k) > 0)
        {
            self.inner.purse[i].first_done = Some(self.time);
        }
    }

    /// The goal's next recipe whose parts are together, paid when the gold is
    /// there: buying the last part of an item completes it.
    fn pay_goal_recipe(&mut self, i: usize) -> bool {
        let Some(goal) = self.inner.purse[i].goal else {
            return false;
        };
        let together = self.shops_in_reach(i) & AT_BASE != 0;
        let inv = self.units[i].items;
        let p = &self.inner.purse[i];
        let both = sum_pools(&inv, &p.stash);
        // the goal's tree, deepest recipes first
        let mut nodes = [usize::MAX; 4];
        let mut n = 0;
        for &part in ITEMS[goal].parts {
            if ITEMS[part].category == Category::Upgrade && n < 3 {
                nodes[n] = part;
                n += 1;
            }
        }
        nodes[n] = goal;
        n += 1;
        let gold = self.units[i].gold;
        let due = nodes[..n].iter().copied().find(|&k| {
            let parts = ITEMS[k].parts;
            p.recipes[k] == 0
                && gold >= ITEMS[k].cost
                && !self.has_unique_active(i, k)
                && (pool_has(&inv, parts)
                    || pool_has(&p.stash, parts)
                    || (together && pool_has(&both, parts)))
        });
        match due {
            Some(k) => self.buy_recipe_raw(i, k),
            None => false,
        }
    }

    fn buy_recipe_raw(&mut self, i: usize, k: usize) -> bool {
        let gold = ITEMS[k].cost;
        if self.units[i].gold < gold || self.has_unique_active(i, k) {
            return false;
        }
        self.units[i].gold -= gold;
        let p = &mut self.inner.purse[i];
        p.ledger.spent += gold;
        p.recipes[k] += 1;
        true
    }

    /// Set (or clear) hero `i`'s quick-buy goal: a completed item.
    pub(crate) fn set_goal_by(&mut self, i: usize, k: Option<usize>) -> bool {
        if i >= 10 {
            return false;
        }
        if let Some(k) = k {
            if recipe_of(k).is_none() || self.has_unique_active(i, k) {
                return false;
            }
        }
        self.inner.purse[i].goal = k;
        self.after_change(i, false);
        true
    }

    /// The next thing the quick-buy would buy for hero `i`: the first part of
    /// the goal it doesn't own (in recipe order), or the goal itself once only
    /// recipes are missing. None without a goal.
    pub fn quick_buy_next(&self, i: usize) -> Option<usize> {
        let goal = self.inner.purse[i].goal?;
        let mut free = self.owned_pool(i);
        fn next(k: usize, top: bool, free: &mut [usize; ITEM_KINDS]) -> Option<usize> {
            if !top && free[k] > 0 {
                free[k] -= 1;
                return None;
            }
            if ITEMS[k].category != Category::Upgrade {
                return Some(k);
            }
            ITEMS[k].parts.iter().find_map(|&p| next(p, false, free))
        }
        Some(next(goal, true, &mut free).unwrap_or(goal))
    }

    /// Quick-buy for hero `i`: buy the goal's next missing part (or its last
    /// recipes). False when there is nothing affordable to buy.
    pub(crate) fn quick_buy_by(&mut self, i: usize) -> bool {
        let Some(k) = self.quick_buy_next(i) else {
            return false;
        };
        self.buy_by(i, k)
    }

    // ---------------------------------------------------------------- selling

    /// Gold back for selling one `ITEMS[k]` (`SELL_FRACTION` of its full price).
    pub fn sell_value(k: usize) -> usize {
        (SHOP[k].2 as f32 * SELL_FRACTION) as usize
    }

    /// Hero `i` sells one `ITEMS[k]` from its inventory, at any shop in reach.
    pub(crate) fn sell_by(&mut self, i: usize, k: usize) -> bool {
        if i >= 10 || k >= ITEM_KINDS || self.shops_in_reach(i) == 0 || self.units[i].items[k] == 0 {
            return false;
        }
        self.units[i].items[k] -= 1;
        self.sold(i, k);
        true
    }

    /// Hero `i` sells one `ITEMS[k]` waiting in its stash (at its base shop).
    pub(crate) fn sell_stash_by(&mut self, i: usize, k: usize) -> bool {
        if i >= 10
            || k >= ITEM_KINDS
            || self.shops_in_reach(i) & AT_BASE == 0
            || self.inner.purse[i].stash[k] == 0
        {
            return false;
        }
        self.inner.purse[i].stash[k] -= 1;
        self.sold(i, k);
        true
    }

    /// Take back a paid recipe of item `k` for half its gold, like any sale.
    pub(crate) fn sell_recipe_by(&mut self, i: usize, k: usize) -> bool {
        if i >= 10 || k >= ITEM_KINDS || self.inner.purse[i].recipes[k] == 0 {
            return false;
        }
        let back = (ITEMS[k].cost as f32 * SELL_FRACTION) as usize;
        let p = &mut self.inner.purse[i];
        p.recipes[k] -= 1;
        p.ledger.refunded += back;
        p.ledger.sold_worth += ITEMS[k].cost;
        self.units[i].gold += back;
        true
    }

    fn sold(&mut self, i: usize, k: usize) {
        let back = Self::sell_value(k);
        self.units[i].gold += back;
        let p = &mut self.inner.purse[i];
        p.ledger.refunded += back;
        p.ledger.sold_worth += SHOP[k].2;
        self.inner.sold[i] += 1;
        self.after_change(i, true);
    }

    // ---------------------------------------------------------------- courier

    /// Team `team`'s courier.
    pub fn courier(&self, team: usize) -> &Courier {
        &self.inner.couriers[team.min(1)]
    }

    /// Place both couriers beside their fountains (match start).
    fn spawn_couriers(&mut self) {
        for team in 0..2 {
            let i = self.push(team, Kind::Courier, courier_home(team));
            let u = &mut self.units[i];
            u.max_hp = COURIER_HP;
            u.hp = COURIER_HP;
            self.inner.couriers.push(Courier {
                unit: i,
                errand: Errand::Idle,
                carry: [0; ITEM_KINDS],
                owner: None,
                queue: vec![],
                back_at: 0.,
                deliveries: 0,
                deaths: 0,
            });
        }
    }

    /// Ask the team courier to bring hero `i`'s stash out to it. False with an
    /// empty stash or a dead hero.
    pub(crate) fn courier_deliver_by(&mut self, i: usize) -> bool {
        if i >= 10 || !self.alive(i) || slots_used(&self.inner.purse[i].stash) == 0 {
            return false;
        }
        let c = &mut self.inner.couriers[self.units[i].team];
        if c.errand == Errand::Deliver(i) || c.queue.contains(&i) {
            return true;
        }
        let mut carry = [0; ITEM_KINDS];
        let mut stash = self.inner.purse[i].stash;
        for k in 0..ITEM_KINDS {
            while stash[k] > 0 {
                let mut next = carry;
                next[k] += 1;
                if slots_used(&next) > MAX_ITEMS {
                    break;
                }
                carry = next;
                stash[k] -= 1;
            }
        }
        if !self.hand_over_plan(i, carry, stash).moved {
            return false;
        }
        let c = &mut self.inner.couriers[self.units[i].team];
        c.queue.push(i);
        true
    }

    /// Call team `team`'s courier home; what it carries goes back to the stash.
    pub(crate) fn courier_return_team(&mut self, team: usize) -> bool {
        let c = &mut self.inner.couriers[team];
        c.queue.clear();
        if matches!(c.errand, Errand::Deliver(_)) {
            c.errand = Errand::Return;
        }
        true
    }

    /// The courier's turn: fetch the next order at the fountain, walk it out,
    /// hand it over, walk home.
    fn act_courier(&mut self, i: usize, dt: f32) {
        let team = self.units[i].team;
        let home = courier_home(team);
        let pos = self.units[i].pos;
        match self.inner.couriers[team].errand {
            Errand::Idle => {
                if self.inner.couriers[team].queue.is_empty() {
                    if pos.distance(home) > 30. {
                        self.move_to(i, home, dt);
                    }
                    return;
                }
                if pos.distance(home) > 60. {
                    self.move_to(i, home, dt);
                    return;
                }
                let h = self.inner.couriers[team].queue.remove(0);
                if !self.alive(h) || slots_used(&self.inner.purse[h].stash) == 0 {
                    return;
                }
                // load what fits on its back
                let c = &mut self.inner.couriers[team];
                let stash = &mut self.inner.purse[h].stash;
                for k in 0..ITEM_KINDS {
                    while stash[k] > 0 {
                        let mut next = c.carry;
                        next[k] += 1;
                        if slots_used(&next) > MAX_ITEMS {
                            break;
                        }
                        c.carry = next;
                        stash[k] -= 1;
                    }
                }
                c.owner = Some(h);
                c.errand = Errand::Deliver(h);
            }
            Errand::Deliver(h) => {
                if !self.alive(h) {
                    self.inner.couriers[team].errand = Errand::Return;
                    return;
                }
                let to = self.units[h].pos;
                if pos.distance(to) <= COURIER_REACH {
                    self.hand_over(team, h);
                    self.inner.couriers[team].errand = Errand::Return;
                } else {
                    self.move_to(i, to, dt);
                }
            }
            Errand::Return => {
                if pos.distance(home) <= 40. {
                    self.unload(team);
                    self.inner.couriers[team].errand = Errand::Idle;
                } else {
                    self.move_to(i, home, dt);
                }
            }
        }
    }

    fn hand_over_plan(
        &self,
        h: usize,
        carry: [usize; ITEM_KINDS],
        stash: [usize; ITEM_KINDS],
    ) -> Handover {
        let mut inv = self.units[h].items;
        let mut stash = stash;
        let mut recipes = self.inner.purse[h].recipes;
        let mut carry = carry;
        let mut moved = false;
        for k in 0..ITEM_KINDS {
            while carry[k] > 0 {
                let mut next_inv = inv;
                let mut next_stash = stash;
                let mut next_recipes = recipes;
                next_inv[k] += 1;
                combine_pools(&mut next_inv, &mut next_stash, &mut next_recipes, false, &carry);
                if slots_used(&next_inv) > MAX_ITEMS {
                    break;
                }
                inv = next_inv;
                stash = next_stash;
                recipes = next_recipes;
                carry[k] -= 1;
                moved = true;
            }
        }
        Handover { inv, stash, recipes, carry, moved }
    }

    /// The courier gives hero `h` what fits in its inventory, including anything
    /// that forms immediately from the handover.
    fn hand_over(&mut self, team: usize, h: usize) {
        let plan = self.hand_over_plan(h, self.inner.couriers[team].carry, self.inner.purse[h].stash);
        if plan.moved {
            self.units[h].items = plan.inv;
            self.inner.purse[h].stash = plan.stash;
            self.inner.purse[h].recipes = plan.recipes;
            let c = &mut self.inner.couriers[team];
            c.carry = plan.carry;
            c.deliveries += 1;
            let at = self.units[h].pos;
            self.cue(at, Cue::Delivered { unit: h });
            self.after_change(h, true);
        }
    }

    /// What the courier still carries goes back into its owner's stash.
    fn unload(&mut self, team: usize) {
        let c = &mut self.inner.couriers[team];
        if let Some(h) = c.owner.take() {
            for k in 0..ITEM_KINDS {
                self.inner.purse[h].stash[k] += c.carry[k];
                c.carry[k] = 0;
            }
            self.after_change(h, false);
        }
    }

    /// The courier fell: its load returns to the stash, the killer's hero is
    /// paid, and it comes back after `COURIER_RESPAWN`.
    fn courier_died(&mut self, v: usize, killer: usize) {
        let team = self.units[v].team;
        self.unload(team);
        let c = &mut self.inner.couriers[team];
        c.errand = Errand::Idle;
        c.back_at = self.time + COURIER_RESPAWN;
        c.deaths += 1;
        let hero = if killer < 10 {
            Some(killer)
        } else {
            self.inner.ex[killer].owner
        };
        if let Some(k) = hero.filter(|&k| self.units[k].team != team) {
            self.bounty(k, COURIER_BOUNTY);
        }
        self.log(format!("{}'s courier was killed", ["Dawn", "Dusk"][team]));
    }

    /// Bring dead couriers back on time.
    fn tick_couriers(&mut self) {
        for team in 0..self.inner.couriers.len() {
            let i = self.inner.couriers[team].unit;
            if !self.alive(i) && self.time >= self.inner.couriers[team].back_at {
                let u = &mut self.units[i];
                u.hp = u.max_hp;
                u.pos = courier_home(team);
                self.inner.ex[i] = Ex::default();
                self.inner.couriers[team].errand = Errand::Idle;
            }
        }
    }

    // ---------------------------------------------------------------- item actives

    /// Hero `i` uses the item in inventory slot `s` (keys 1 to 6), aimed at `p`.
    pub(crate) fn use_slot_by(&mut self, i: usize, s: usize, p: Vec2) -> bool {
        let Some(Some(k)) = self.item_slots(i).get(s).copied() else {
            return false;
        };
        match active_slot(k) {
            Some(a) => self.use_item_by(i, a, p),
            None => false,
        }
    }

    /// Hero `i` holds active `slot` (`ACTIVE_ITEMS` order) and may use it now:
    /// alive, not stunned or aloft, off cooldown, and (for the Wayglass Shard) not
    /// rooted. Silences don't stop items.
    pub fn item_ready(&self, i: usize, slot: usize) -> bool {
        let Some(&k) = ACTIVE_ITEMS.get(slot) else {
            return false;
        };
        if i >= 10 || !self.alive(i) || self.winner.is_some() || self.units[i].items[k] == 0 {
            return false;
        }
        let e = &self.inner.ex[i];
        e.item_cd[slot] <= 0.
            && e.stun <= 0.
            && e.knock_t <= 0.
            && e.aloft <= 0.
            && !(ITEMS[k].active == Some(Use::Blink) && e.root > 0. && e.rage <= 0.)
    }

    /// Hero `i` uses active `slot` (`ACTIVE_ITEMS` order) aimed at `p`. Items go
    /// off at once, with no cast point.
    pub(crate) fn use_item_by(&mut self, i: usize, slot: usize, p: Vec2) -> bool {
        if !self.item_ready(i, slot) {
            return false;
        }
        let k = ACTIVE_ITEMS[slot];
        let pos = self.units[i].pos;
        let team = self.units[i].team;
        let lvl = self.units[i].level as f32;
        let Some(act) = ITEMS[k].active else {
            return false;
        };
        match act {
            // shed roots, silences, slows and poisons
            Use::Cleanse => {
                let id = self.units[i].id;
                self.inner.dots.retain(|d| !(d.tgt == i && d.tgt_id == id));
                let e = &mut self.inner.ex[i];
                e.root = 0.;
                e.silence = 0.;
                e.slow = 0.;
                e.slow_pct = 0.;
                e.dot = 0.;
                self.fx(pos, pos, 90., team, 0.6, 20);
            }
            // step toward the point, landing on open ground within reach
            Use::Blink => {
                let to = landing(pos, p, WAYGLASS_RANGE);
                self.interrupt(i);
                self.cancel_cast(i);
                self.break_channel(i);
                self.relocate(i, to, true);
                self.fx(pos, pos, 40., team, 0.4, 14);
                self.fx(to, to, 40., team, 0.4, 14);
            }
            // shield every allied hero near
            Use::TeamShield => {
                let (r, base, per, t) = HEARTHWARD_SHIELD;
                let amount = base + per * lvl;
                for j in 0..10 {
                    let q = self.units[j].pos;
                    if self.units[j].team == team && self.alive(j) && q.distance(pos) <= r {
                        let e = &mut self.inner.ex[j];
                        e.shield = e.shield.max(amount);
                        e.shield_t = e.shield_t.max(t);
                        self.fx(q, q, 40., team, 0.6, 5);
                    }
                }
                self.fx(pos, pos, r, team, 0.7, 11);
            }
            // heal every allied hero near
            Use::HealPulse => {
                let (r, base, per) = CENSER_HEAL;
                for j in 0..10 {
                    let q = self.units[j].pos;
                    if self.units[j].team == team && self.alive(j) && q.distance(pos) <= r {
                        self.heal(j, base + per * lvl);
                        self.fx(q, q, 40., team, 0.6, 5);
                    }
                }
                self.fx(pos, pos, r, team, 0.7, 11);
            }
            // every hit taken is blocked down
            Use::Stoneshell => {
                let (block, t) = STONESHELL;
                let e = &mut self.inner.ex[i];
                e.block = block;
                e.block_t = t;
                self.fx(pos, pos, 70., team, 0.6, 18);
            }
            // silence the enemy hero nearest the point, in reach
            Use::Silence => {
                let (r, t) = HUSH;
                let target = (0..10)
                    .filter(|&j| {
                        self.units[j].team != team
                            && self.alive(j)
                            && !self.hidden(j, team)
                            && self.units[j].pos.distance(pos) <= r
                    })
                    .min_by(|&a, &b| {
                        self.units[a].pos.distance(p).total_cmp(&self.units[b].pos.distance(p))
                    });
                let Some(j) = target else {
                    return false;
                };
                self.silence(j, t);
                self.assist_tag(i, j);
                let q = self.units[j].pos;
                self.fx(pos, q, 0., team, 0.3, 19);
                self.fx(q, q, 50., team, t, 9);
            }
            // frost ring: hurt and slow enemies near
            Use::FrostRing => {
                let (r, base, per, pct, t) = FROST_RING;
                let hit: Vec<usize> = self
                    .aoe_targets(team, pos, r)
                    .into_iter()
                    .filter(|&j| !is_struct(self.units[j].kind))
                    .collect();
                for j in hit {
                    self.damage(i, j, base + per * lvl, true);
                    if self.alive(j) {
                        self.slow(j, t, pct);
                        self.assist_tag(i, j);
                    }
                }
                self.fx(pos, pos, r, team, 0.6, 20);
            }
            // enemy spells hurt less and rebound on the caster
            Use::Mirror => {
                self.inner.ex[i].mirror = TWINLIGHT.0;
                self.fx(pos, pos, 60., team, TWINLIGHT.0, 9);
            }
            // toggle: more damage and lifesteal, at a cost in health
            Use::BloodMoon => {
                let e = &mut self.inner.ex[i];
                e.blood = !e.blood;
                self.fx(pos, pos, 60., team, 0.5, 15);
            }
            Use::Flask => {
                self.inner.ex[i].flask = FLASK.1;
                self.fx(pos, pos, 40., team, 0.6, 5);
            }
            Use::Tea => {
                self.inner.ex[i].tea = TEA.1;
                self.fx(pos, pos, 40., team, 0.6, 11);
            }
            // reveal and slow invisible enemies near
            Use::Powder => {
                let (r, t, pct) = POWDER;
                for j in 0..self.units.len() {
                    let u = &self.units[j];
                    if u.team != team && u.hp > 0. && u.pos.distance(pos) <= r && self.inner.ex[j].invis > 0. {
                        self.inner.ex[j].dusted = t;
                        self.slow(j, t, pct);
                        self.assist_tag(i, j);
                    }
                }
                self.fx(pos, pos, r, team, 0.6, 14);
            }
        }
        self.inner.ex[i].item_cd[slot] = ITEM_COOLDOWN[slot];
        if stacks(k) {
            // a charge used up
            self.units[i].items[k] -= 1;
            self.inner.purse[i].ledger.used_worth += SHOP[k].2;
            self.sync_slots(i);
        }
        self.inner.item_uses[slot] += 1;
        self.cue(pos, Cue::ItemUse { src: i, slot });
        true
    }

    /// Item effects that run over time on hero `i`: flask and tea, the Blood Moon
    /// drain, and the item timers.
    fn tick_item_effects(&mut self, i: usize, dt: f32) {
        let e = &mut self.inner.ex[i];
        let tick = |v: &mut f32| *v = (*v - dt).max(0.);
        tick(&mut e.block_t);
        tick(&mut e.mirror);
        tick(&mut e.dusted);
        tick(&mut e.bash_cd);
        let flask = e.flask > 0.;
        let tea = e.tea > 0.;
        tick(&mut e.flask);
        tick(&mut e.tea);
        let blood = e.blood;
        let u = &mut self.units[i];
        if u.hp <= 0. {
            return;
        }
        if flask {
            u.hp = (u.hp + FLASK.0 / FLASK.1 * dt).min(u.max_hp);
        }
        if tea {
            u.mana = (u.mana + TEA.0 / TEA.1 * dt).min(u.max_mana);
        }
        if blood {
            u.hp = (u.hp - BLOOD_MOON.2 * dt).max(1.0f32.min(u.hp));
        }
    }

    // ---------------------------------------------------------------- item passives

    /// Hero `i`'s unique passives (the strongest copy of each).
    pub fn passive(&self, i: usize) -> crate::items::Passive {
        let mut p = crate::items::Passive::NONE;
        if i >= 10 {
            return p;
        }
        for (k, &n) in self.units[i].items.iter().enumerate() {
            if n == 0 {
                continue;
            }
            let q = ITEMS[k].passive;
            if q.crit.0 * q.crit.1 > p.crit.0 * p.crit.1 {
                p.crit = q.crit;
            }
            if q.bash.0 > p.bash.0 {
                p.bash = q.bash;
            }
            if q.cleave.0 > p.cleave.0 {
                p.cleave = q.cleave;
            }
            p.true_strike |= q.true_strike;
        }
        p
    }

    /// Chance that a basic attack on unit `t` is dodged (item evasion).
    pub fn evasion(&self, t: usize) -> f32 {
        if t >= 10 {
            return 0.;
        }
        Self::item_stats(&self.units[t].items).evasion
    }

    /// Whether `i`'s basic attack at `t` misses: from lower ground at higher
    /// ground it may (`UPHILL_MISS`, denies too), and an enemy's evasion may
    /// dodge it, two independent rolls that stack multiplicatively. A true
    /// strike never misses.
    fn attack_misses(&mut self, i: usize, t: usize) -> bool {
        if self.passive(i).true_strike {
            return false;
        }
        if self.tier(i) < self.tier(t) && self.rand() < UPHILL_MISS {
            return true;
        }
        if self.units[i].team == self.units[t].team {
            return false;
        }
        let ev = self.evasion(t);
        ev > 0. && self.rand() < ev
    }

    /// Critical strikes and bashes as hero `src`'s attack lands on `tgt`:
    /// (damage, bash stun seconds).
    fn attack_passives(&mut self, src: usize, tgt: usize, dmg: f32) -> (f32, f32) {
        if src >= 10 || self.units[src].team == self.units[tgt].team {
            return (dmg, 0.);
        }
        let p = self.passive(src);
        let at = self.units[tgt].pos;
        let mut dmg = dmg;
        if p.crit.0 > 0. && self.rand() < p.crit.0 {
            dmg *= p.crit.1;
            self.cue(at, Cue::Crit { src, tgt });
        }
        let mut stun = 0.;
        if p.bash.0 > 0. && !is_struct(self.units[tgt].kind) && self.inner.ex[src].bash_cd <= 0. {
            let melee = attack_profile(self.units[src].kind).2 <= 0.;
            let chance = if melee { p.bash.0 } else { p.bash.1 };
            if self.rand() < chance {
                dmg += p.bash.3;
                stun = p.bash.2;
                self.inner.ex[src].bash_cd = BASH_LOCKOUT;
            }
        }
        (dmg, stun)
    }

    /// Cleave: hero `src`'s melee attack on `tgt` also hits the enemies around it.
    fn cleave(&mut self, src: usize, tgt: usize, dmg: f32) {
        if src >= 10 || attack_profile(self.units[src].kind).2 > 0. {
            return;
        }
        let (frac, r) = self.passive(src).cleave;
        if frac <= 0. {
            return;
        }
        let team = self.units[src].team;
        let at = self.units[tgt].pos;
        let near: Vec<usize> = self
            .aoe_targets(team, at, r)
            .into_iter()
            .filter(|&j| j != tgt && !is_struct(self.units[j].kind))
            .collect();
        if near.is_empty() {
            return;
        }
        for j in near {
            self.damage(src, j, dmg * frac, false);
            if self.winner.is_some() {
                return;
            }
        }
        let from = self.units[src].pos;
        self.fx(from, at, r, team, 0.25, 13);
    }
}
