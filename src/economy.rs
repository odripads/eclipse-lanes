// Included into sim.rs: the item economy's rules. The items themselves are data
// in `items.rs`; this is buying and selling, the stash, recipes and the
// quick-buy goal, the couriers, and what item actives and passives do.

/// A hero's gold, booked as it moves (see `Game::ledger`). Two balances hold at
/// all times for a hero whose gold only ever changed through the game:
/// `gold == earned + refunded - spent - lost - buyback`, and the worth of what
/// it owns (inventory, stash, courier, paid recipes) equals
/// `spent + granted - sold_worth - used_worth`.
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
    /// Full price of the items the game gave for free (the Lodestar Scrolls of
    /// the start and of each death: `Game::grant_scroll`).
    pub granted: usize,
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
    /// Automatically buy the goal's next affordable component.
    pub auto_buy: bool,
    /// Which item sits in which inventory slot (keys 1 to 6).
    pub slots: [Option<usize>; MAX_ITEMS],
    /// Inactive items carried outside the six active slots.
    pub backpack: [Option<usize>; BACKPACK_SLOTS],
    /// Counts behind `backpack` (a consumable stack shares one slot).
    pub backpack_pool: [usize; ITEM_KINDS],
    /// Remaining activation delay for each active inventory slot.
    pub backpack_cd: [f32; MAX_ITEMS],
    /// Ordered fountain stash slots, synchronized with `stash` counts.
    pub stash_slots: [Option<usize>; STASH_SLOTS],
    /// Scrolls in the dedicated teleport slot.
    pub tp_scrolls: usize,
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
            auto_buy: true,
            slots: [None; MAX_ITEMS],
            backpack: [None; BACKPACK_SLOTS],
            backpack_pool: [0; ITEM_KINDS],
            backpack_cd: [0.; MAX_ITEMS],
            stash_slots: [None; STASH_SLOTS],
            tp_scrolls: 0,
            ledger: Ledger::default(),
            first_done: None,
        }
    }
}

/// Courier (one per hero): walking speed, health, seconds to come back after it
/// is killed, the enemy hero's bounty for killing it, and how close it hands
/// items over.
pub const COURIER_SPEED: f32 = 380.;
pub const COURIER_HP: f32 = 300.;
pub const COURIER_RESPAWN: f32 = 90.;
pub const COURIER_BOUNTY: usize = 100;
pub const COURIER_REACH: f32 = 150.;

/// Lodestar Scroll: seconds of channel, the farthest a landing beside a tower
/// strays from the tower's centre toward the aim, and the shortest trip worth a
/// scroll (a landing nearer than this is refused: walk it).
pub const TP_CHANNEL: f32 = 3.;
pub const TP_SPREAD: f32 = 350.;
pub const TP_MIN: f32 = 700.;
/// `Ex::channel_slot` while a hero reads a Lodestar Scroll (abilities use 0 to 3).
pub const TP_SLOT: usize = 4;

/// A Lodestar Scroll teleport under way. Its channel runs in `Ex::channel`
/// (with `Ex::channel_slot == TP_SLOT`), so whatever breaks a channel breaks it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Teleport {
    /// Where the hero will stand.
    pub to: Vec2,
    /// The allied tower it goes to (None: its fountain).
    pub dest: Option<usize>,
}

/// What a hero's courier is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Errand {
    /// Waiting by the fountain (or walking back to it to fetch an order).
    Idle,
    /// Carrying its hero's stash out to that hero (the index is its hero's).
    Deliver(usize),
    /// Walking home; anything still carried goes back into its hero's stash.
    Return,
}

/// Each hero's own courier: a unit (`Kind::Courier`) of the hero's team that
/// ferries that hero's stash out to it and serves nobody else.
/// `State::couriers[h]` is hero `h`'s.
#[derive(Clone, Debug)]
pub struct Courier {
    /// Its index in `Game::units`.
    pub unit: usize,
    /// The hero it serves.
    pub hero: usize,
    pub errand: Errand,
    /// Items it carries (always its hero's).
    pub carry: [usize; ITEM_KINDS],
    /// Its hero asked for a delivery: it loads the stash at home and sets out.
    pub called: bool,
    /// Return home after this load, then fetch stock bought during the trip.
    pub refetch: bool,
    /// Sim time it comes back after being killed.
    pub back_at: f32,
    pub deliveries: usize,
    pub deaths: usize,
}

/// Where hero `h`'s courier waits: beside its team's fountain, off the walk
/// out. The fountains sit in opposite corners; Dawn's five couriers stand in a
/// row along the bottom edge and Dusk's along the top, past the heroes' start
/// spots, in team-slot order.
pub fn courier_home(h: usize) -> Vec2 {
    let team = usize::from(h >= 5);
    let f = fountain(team);
    let (along, edge) = if team == 0 {
        (vec2(1., 0.), vec2(0., 1.))
    } else {
        (vec2(-1., 0.), vec2(0., -1.))
    };
    let k = (h % 5) as f32;
    nav::grid().nearest_open(f + along * (300. + 36. * k) + edge * 25.)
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

fn ordered_slots<const N: usize>(
    pool: &[usize; ITEM_KINDS],
    stored: [Option<usize>; N],
) -> [Option<usize>; N] {
    let mut need = [0usize; ITEM_KINDS];
    for k in 0..ITEM_KINDS {
        need[k] = if stacks(k) { pool[k].min(1) } else { pool[k] };
    }
    let mut out = [None; N];
    for (s, old) in stored.into_iter().enumerate() {
        if let Some(k) = old.filter(|&k| k < ITEM_KINDS && need[k] > 0) {
            out[s] = Some(k);
            need[k] -= 1;
        }
    }
    for k in 0..ITEM_KINDS {
        while need[k] > 0 {
            let Some(s) = out.iter().position(Option::is_none) else {
                break;
            };
            out[s] = Some(k);
            need[k] -= 1;
        }
    }
    out
}

/// Item kinds, the dearest first (equal prices in index order): the order free
/// active slots are handed out in (`split_carried`), so an item just completed
/// takes the slot its part left before a cheap part waiting in the backpack.
const BY_WORTH: [usize; ITEM_KINDS] = {
    let mut order = [0; ITEM_KINDS];
    let mut i = 0;
    while i < ITEM_KINDS {
        order[i] = i;
        i += 1;
    }
    // a stable insertion sort by full price
    let mut i = 1;
    while i < ITEM_KINDS {
        let mut j = i;
        while j > 0 && full_cost(order[j - 1]) < full_cost(order[j]) {
            let k = order[j];
            order[j] = order[j - 1];
            order[j - 1] = k;
            j -= 1;
        }
        i += 1;
    }
    order
};

/// Hero's six active slots and backpack counts: compared before and after a
/// re-sort to find what it brought out of the backpack (`unpack_delay`).
type BagLayout = ([Option<usize>; MAX_ITEMS], [usize; ITEM_KINDS]);

/// Split active and backpack counts after recipes, keeping existing active items
/// active whenever possible (a consumable stack keeps a slot only if it had
/// one, so a new one never benches an item); free active slots then go to the
/// dearest items (`BY_WORTH`). The combined pool fits in at most nine slots.
fn split_carried(
    combined: [usize; ITEM_KINDS],
    preferred: [usize; ITEM_KINDS],
) -> ([usize; ITEM_KINDS], [usize; ITEM_KINDS]) {
    let mut active = [0; ITEM_KINDS];
    let mut left = combined;
    for k in 0..ITEM_KINDS {
        let copies = if stacks(k) {
            preferred[k].min(1)
        } else {
            preferred[k]
        };
        for _ in 0..copies {
            if left[k] == 0 {
                break;
            }
            let mut next = active;
            next[k] += 1;
            if slots_used(&next) > MAX_ITEMS {
                break;
            }
            active = next;
            left[k] -= 1;
        }
    }
    for k in BY_WORTH {
        while left[k] > 0 {
            let mut next = active;
            next[k] += 1;
            if slots_used(&next) > MAX_ITEMS {
                break;
            }
            active = next;
            left[k] -= 1;
        }
    }
    (active, left)
}

fn courier_load(
    inv: &[usize; ITEM_KINDS],
    stash: &[usize; ITEM_KINDS],
    paid: &[usize; ITEM_KINDS],
    initial: &[usize; ITEM_KINDS],
) -> ([usize; ITEM_KINDS], [usize; ITEM_KINDS]) {
    fn required(
        k: usize,
        held: &mut [usize; ITEM_KINDS],
        stash: &[usize; ITEM_KINDS],
        recipes: &mut [usize; ITEM_KINDS],
        take: &mut [usize; ITEM_KINDS],
    ) -> bool {
        if ITEMS[k].category != Category::Upgrade {
            if held[k] > 0 {
                held[k] -= 1;
                return true;
            }
            if take[k] < stash[k] {
                take[k] += 1;
                return true;
            }
            return false;
        }
        if recipes[k] == 0 {
            return false;
        }
        let (mut h, mut r, mut t) = (*held, *recipes, *take);
        r[k] -= 1;
        for &p in ITEMS[k].parts {
            if !required(p, &mut h, stash, &mut r, &mut t) {
                return false;
            }
        }
        *held = h;
        *recipes = r;
        *take = t;
        true
    }

    let mut held = sum_pools(inv, initial);
    let mut recipes = *paid;
    let mut take = [0; ITEM_KINDS];
    for k in (0..ITEM_KINDS).rev() {
        while recipes[k] > 0 {
            let (mut h, mut r, mut t) = (held, recipes, take);
            if !required(k, &mut h, stash, &mut r, &mut t) {
                break;
            }
            (held, recipes, take) = (h, r, t);
        }
    }

    let mut carry = *initial;
    let mut left = *stash;
    for k in 0..ITEM_KINDS {
        while take[k] > 0 {
            let mut next = carry;
            next[k] += 1;
            if slots_used(&next) > MAX_ITEMS {
                break;
            }
            carry = next;
            left[k] -= 1;
            take[k] -= 1;
        }
    }
    for k in 0..ITEM_KINDS {
        while left[k] > 0 {
            let mut next = carry;
            next[k] += 1;
            if slots_used(&next) > MAX_ITEMS {
                break;
            }
            carry = next;
            left[k] -= 1;
        }
    }
    (carry, left)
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
    backpack: [usize; ITEM_KINDS],
    stash: [usize; ITEM_KINDS],
    recipes: [usize; ITEM_KINDS],
    destination: Destination,
    formed: Vec<usize>,
    pending: bool,
}

struct Handover {
    inv: [usize; ITEM_KINDS],
    backpack: [usize; ITEM_KINDS],
    stash: [usize; ITEM_KINDS],
    recipes: [usize; ITEM_KINDS],
    carry: [usize; ITEM_KINDS],
    moved: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    Queued,
    AlreadyQueued,
    Empty,
    NoSpace,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickBuy {
    None,
    Buy(usize),
    Waiting(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destination {
    Bag,
    Backpack,
    Stash,
    Mixed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PurchaseRefusal {
    Waiting,
    NoSpace,
    Unavailable,
    Owned,
    Stock,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PurchasePlan {
    pub gold: usize,
    pub destination: Destination,
    pub formed: Vec<usize>,
    pub pending: bool,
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
        let sold = shop_stock(k);
        if sold & reach == 0 && sold & AT_BASE == 0 {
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
        let stored = self.inner.purse.get(i).map_or([None; MAX_ITEMS], |p| p.slots);
        ordered_slots(&self.units[i].items, stored)
    }

    pub fn backpack_slots(&self, i: usize) -> [Option<usize>; BACKPACK_SLOTS] {
        let stored = self
            .inner
            .purse
            .get(i)
            .map_or([None; BACKPACK_SLOTS], |p| p.backpack);
        ordered_slots(&self.inner.purse[i].backpack_pool, stored)
    }

    pub fn ordered_stash_slots(&self, i: usize) -> [Option<usize>; STASH_SLOTS] {
        let stored = self.inner.purse.get(i).map_or([None; STASH_SLOTS], |p| p.stash_slots);
        ordered_slots(&self.inner.purse[i].stash, stored)
    }

    fn sync_slots(&mut self, i: usize) {
        if i < 10 {
            self.inner.purse[i].slots = self.item_slots(i);
            self.inner.purse[i].backpack = self.backpack_slots(i);
            self.inner.purse[i].stash_slots = self.ordered_stash_slots(i);
        }
    }

    fn carried(&self, i: usize) -> [usize; ITEM_KINDS] {
        self.inner.couriers.get(i).map_or([0; ITEM_KINDS], |c| c.carry)
    }

    fn owned_pool(&self, i: usize) -> [usize; ITEM_KINDS] {
        let p = &self.inner.purse[i];
        let held = sum_pools(&self.units[i].items, &p.backpack_pool);
        let held = sum_pools(&held, &p.stash);
        let mut owned = sum_pools(&held, &self.carried(i));
        owned[LODESTAR] += p.tp_scrolls;
        owned
    }

    /// Copies of `ITEMS[k]` hero `i` owns: inventory, stash and on its courier.
    pub fn owned(&self, i: usize, k: usize) -> usize {
        self.owned_pool(i)[k]
    }

    /// Worth at full price of everything hero `i` owns, paid recipes included.
    pub fn worth(&self, i: usize) -> usize {
        let p = &self.inner.purse[i];
        let carried = pool_worth(&self.carried(i));
        let recipes: usize = (0..ITEM_KINDS).map(|k| p.recipes[k] * ITEMS[k].cost).sum();
        pool_worth(&self.units[i].items)
            + pool_worth(&p.backpack_pool)
            + pool_worth(&p.stash)
            + carried
            + recipes
            + p.tp_scrolls * ITEMS[LODESTAR].cost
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

    fn deal(&self, i: usize, k: usize) -> Result<Deal, PurchaseRefusal> {
        if i >= 10 || k >= ITEM_KINDS || self.winner.is_some() {
            return Err(PurchaseRefusal::Unavailable);
        }
        if self.has_unique_active(i, k) {
            return Err(PurchaseRefusal::Owned);
        }
        if k == WATCHLIGHT && self.owned(i, k) >= WARD_CARRY {
            return Err(PurchaseRefusal::Owned);
        }
        if k == WATCHLIGHT && self.ward_stock(self.units[i].team) == 0 {
            return Err(PurchaseRefusal::Stock);
        }
        let reach = self.shops_in_reach(i);
        let p = &self.inner.purse[i];
        // a scroll bought in person goes straight into the scroll slot; bought
        // anywhere else, it waits in the stash like any item
        if k == LODESTAR && shop_stock(k) & reach != 0 {
            return Ok(Deal {
                gold: ITEMS[k].cost,
                inv: self.units[i].items,
                backpack: p.backpack_pool,
                stash: p.stash,
                recipes: p.recipes,
                destination: Destination::Bag,
                formed: vec![],
                pending: false,
            });
        }
        let mut free = self.owned_pool(i);
        let mut recipes = p.recipes;
        let mut buy = [0; ITEM_KINDS];
        let mut pay = [0; ITEM_KINDS];
        if !plan_item(k, true, reach, &mut free, &mut recipes, &mut buy, &mut pay) {
            return Err(PurchaseRefusal::Unavailable);
        }
        let gold: usize = (0..ITEM_KINDS)
            .map(|c| buy[c] * ITEMS[c].cost + pay[c] * ITEMS[c].cost)
            .sum();
        let before = self.units[i].items;
        let before_backpack = p.backpack_pool;
        let before_owned = sum_pools(&before, &before_backpack);
        let mut inv = sum_pools(&before, &before_backpack);
        let mut stash = p.stash;
        let mut recipes = p.recipes;
        for c in 0..ITEM_KINDS {
            if shop_stock(c) & reach != 0 {
                inv[c] += buy[c];
            } else {
                stash[c] += buy[c];
            }
            recipes[c] += pay[c];
        }
        // the stash and what the hero carries meet only at its base shop
        let together = reach & AT_BASE != 0 && !self.ember_reviving(i);
        combine_pools(&mut inv, &mut stash, &mut recipes, together, &self.carried(i));
        while slots_used(&inv) > MAX_ITEMS + BACKPACK_SLOTS {
            let spill = std::iter::once(k)
                .chain((0..ITEM_KINDS).rev().filter(|&c| buy[c] > 0))
                .chain((0..ITEM_KINDS).rev())
                .find(|&c| inv[c] > 0);
            let Some(c) = spill else {
                return Err(PurchaseRefusal::NoSpace);
            };
            inv[c] -= 1;
            stash[c] += 1;
        }
        if slots_used(&stash) > STASH_SLOTS.max(slots_used(&p.stash)) {
            return Err(PurchaseRefusal::NoSpace);
        }
        let (inv, backpack) = split_carried(inv, before);
        if inv == before && backpack == before_backpack && stash == p.stash && recipes == p.recipes {
            return Err(PurchaseRefusal::Waiting);
        }
        let formed: Vec<usize> = (0..ITEM_KINDS)
            .filter(|&c| {
                ITEMS[c].category == Category::Upgrade
                    && inv[c] + backpack[c] + stash[c]
                        > before_owned[c] + p.stash[c]
            })
            .collect();
        let mut bag = false;
        let mut backpacked = false;
        let mut stashed = false;
        for c in std::iter::once(k).chain((0..ITEM_KINDS).filter(|&c| buy[c] > 0 || pay[c] > 0)) {
            bag |= inv[c] > before[c];
            backpacked |= backpack[c] > before_backpack[c];
            stashed |= stash[c] > p.stash[c];
        }
        let destination = match (bag || backpacked, stashed) {
            (true, true) => Destination::Mixed,
            (false, true) => Destination::Stash,
            _ if backpacked && !bag => Destination::Backpack,
            _ => Destination::Bag,
        };
        let pending = ITEMS[k].category == Category::Upgrade && !formed.contains(&k);
        Ok(Deal {
            gold,
            inv,
            backpack,
            stash,
            recipes,
            destination,
            formed,
            pending,
        })
    }

    pub fn purchase_plan(&self, i: usize, k: usize) -> Result<PurchasePlan, PurchaseRefusal> {
        self.deal(i, k).map(|d| PurchasePlan {
            gold: d.gold,
            destination: d.destination,
            formed: d.formed,
            pending: d.pending,
        })
    }

    /// Gold buying `ITEMS[k]` costs hero `i` now: its price less the parts it
    /// already owns (inventory and stash) and recipes it has paid for. None when
    /// it can't be bought here and now (sold elsewhere, no room, one already).
    pub fn price_now(&self, i: usize, k: usize) -> Option<usize> {
        self.deal(i, k).map(|d| d.gold).ok()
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
            .is_ok_and(|d| d.gold <= self.units[i].gold)
    }

    /// Buy `ITEMS[k]` for hero `i`: a completed item buys whatever parts and
    /// recipes are missing and forms at once where its parts meet. At a shop it
    /// lands in the inventory (the stash when that is full); away from one,
    /// base-shop items go to the stash for the courier.
    pub fn buy_by(&mut self, i: usize, k: usize) -> bool {
        let Ok(d) = self.deal(i, k) else {
            return false;
        };
        if d.gold > self.units[i].gold {
            return false;
        }
        let goal = self.inner.purse[i].goal;
        let had = goal.map_or(0, |g| self.owned(i, g));
        let bag_before = self.bag_layout(i);
        if k == WATCHLIGHT {
            let t = self.units[i].team.min(1);
            self.inner.ward_stock[t] -= 1;
        }
        self.units[i].gold -= d.gold;
        self.units[i].items = d.inv;
        let p = &mut self.inner.purse[i];
        p.ledger.spent += d.gold;
        p.backpack_pool = d.backpack;
        if k == LODESTAR && d.destination == Destination::Bag {
            p.tp_scrolls += 1;
        }
        p.stash = d.stash;
        p.recipes = d.recipes;
        // the goal bought, or formed from the part just bought: reached
        if goal.is_some_and(|g| self.owned(i, g) > had) {
            self.inner.purse[i].goal = None;
        }
        self.after_change_from(i, true, bag_before);
        true
    }

    /// Pay the recipe of completed item `k` for hero `i` (from anywhere): its
    /// parts combine as soon as they are in one place.
    pub fn buy_recipe_by(&mut self, i: usize, k: usize) -> bool {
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
        let bag_before = self.bag_layout(i);
        self.after_change_from(i, changed, bag_before);
    }

    /// `after_change` for a change already made to the bag, `bag_before` being
    /// its layout from before that change (`bag_layout`).
    fn after_change_from(&mut self, i: usize, changed: bool, bag_before: BagLayout) {
        let held = self.units[i].items;
        let held_backpack = self.inner.purse[i].backpack_pool;
        let goal_had = self.inner.purse[i].goal.map_or(0, |g| self.owned(i, g));
        let carried = self.carried(i);
        // a scroll on the hero (or in the stash, once home) goes into the
        // scroll slot, whatever room the bag has
        let home = self.shops_in_reach(i) & AT_BASE != 0;
        let p = &mut self.inner.purse[i];
        let stashed = if home {
            std::mem::take(&mut p.stash[LODESTAR])
        } else {
            0
        };
        p.tp_scrolls += stashed
            + std::mem::take(&mut p.backpack_pool[LODESTAR])
            + std::mem::take(&mut self.units[i].items[LODESTAR]);
        for _ in 0..4 {
            let together = self.shops_in_reach(i) & AT_BASE != 0;
            let combine_zones = !self.ember_reviving(i);
            let p = &mut self.inner.purse[i];
            let preferred = self.units[i].items;
            let mut combined = sum_pools(&preferred, &p.backpack_pool);
            let before = combined.iter().zip(p.stash.iter()).map(|(a, b)| a + b).sum::<usize>();
            combine_pools(
                &mut combined,
                &mut p.stash,
                &mut p.recipes,
                together && combine_zones,
                &carried,
            );
            if together {
                // the stash empties into active inventory, then backpack, at base
                for k in 0..ITEM_KINDS {
                    while p.stash[k] > 0 {
                        let mut next = combined;
                        next[k] += 1;
                        if slots_used(&next) > MAX_ITEMS + BACKPACK_SLOTS {
                            break;
                        }
                        combined = next;
                        p.stash[k] -= 1;
                    }
                }
            }
            let (inv, backpack) = split_carried(combined, preferred);
            self.units[i].items = inv;
            self.inner.purse[i].backpack_pool = backpack;
            // the goal formed, in the inventory or the stash: reached
            if let Some(g) = self.inner.purse[i].goal {
                if self.owned(i, g) > goal_had {
                    self.inner.purse[i].goal = None;
                }
            }
            let after = combined.iter().zip(self.inner.purse[i].stash.iter()).map(|(a, b)| a + b).sum::<usize>();
            let paid = self.pay_goal_recipe(i);
            if !paid && after == before {
                break;
            }
        }
        self.sync_slots(i);
        // before the stats, which leave out an item still waiting
        self.unpack_delay(i, bag_before);
        if changed || self.units[i].items != held || self.inner.purse[i].backpack_pool != held_backpack {
            self.recompute(i);
        }
        if self.inner.purse[i].first_done.is_none()
            && (0..ITEM_KINDS).any(|k| ITEMS[k].category == Category::Upgrade && self.owned(i, k) > 0)
        {
            self.inner.purse[i].first_done = Some(self.time);
        }
    }

    fn bag_layout(&self, i: usize) -> BagLayout {
        (self.item_slots(i), self.inner.purse[i].backpack_pool)
    }

    /// Away from the base shop, an item a re-sort brought out of the backpack
    /// (into a slot a sale, a used charge or a recipe freed, say) waits
    /// `BACKPACK_CD` like one moved by hand, so the bag never swaps for free.
    fn unpack_delay(&mut self, i: usize, bag_before: BagLayout) {
        if self.shops_in_reach(i) & AT_BASE != 0 {
            return;
        }
        let (slots, backpack) = bag_before;
        let now = self.item_slots(i);
        let p = &mut self.inner.purse[i];
        let mut out: [usize; ITEM_KINDS] =
            std::array::from_fn(|k| backpack[k].saturating_sub(p.backpack_pool[k]));
        for s in 0..MAX_ITEMS {
            let Some(k) = now[s] else {
                continue;
            };
            if slots[s] != Some(k) && out[k] > 0 {
                out[k] -= 1;
                p.backpack_cd[s] = BACKPACK_CD;
            }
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
        let held = sum_pools(&inv, &p.backpack_pool);
        let both = sum_pools(&held, &p.stash);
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
                && (pool_has(&held, parts)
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
    pub fn set_goal_by(&mut self, i: usize, k: Option<usize>) -> bool {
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

    /// The next quick-buy action, or the completed item waiting for its split
    /// parts and paid recipe to meet on the courier.
    pub fn quick_buy_state(&self, i: usize) -> QuickBuy {
        let Some(goal) = self.inner.purse[i].goal else {
            return QuickBuy::None;
        };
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
        let next = next(goal, true, &mut free).unwrap_or(goal);
        if next == goal && self.deal(i, goal).is_err() {
            let mut free = self.owned_pool(i);
            let mut recipes = self.inner.purse[i].recipes;
            let mut buy = [0; ITEM_KINDS];
            let mut pay = [0; ITEM_KINDS];
            if plan_item(
                goal,
                true,
                self.shops_in_reach(i),
                &mut free,
                &mut recipes,
                &mut buy,
                &mut pay,
            ) && buy.iter().all(|&n| n == 0)
                && pay.iter().all(|&n| n == 0)
            {
                return QuickBuy::Waiting(goal);
            }
        }
        QuickBuy::Buy(next)
    }

    /// The next thing the quick-buy would buy for hero `i`: the first part of
    /// the goal it doesn't own (in recipe order), or the goal itself once only
    /// recipes are missing. None without a goal or while awaiting delivery.
    pub fn quick_buy_next(&self, i: usize) -> Option<usize> {
        match self.quick_buy_state(i) {
            QuickBuy::Buy(k) => Some(k),
            QuickBuy::None | QuickBuy::Waiting(_) => None,
        }
    }

    /// The goal transaction when the next quick-buy step also pays every remaining
    /// recipe and forms the goal immediately.
    pub fn quick_buy_completion(&self, i: usize) -> Option<PurchasePlan> {
        let goal = self.inner.purse[i].goal?;
        let next = self.quick_buy_next(i)?;
        let plan = self.purchase_plan(i, goal).ok()?;
        if !plan.formed.contains(&goal) {
            return None;
        }
        let mut free = self.owned_pool(i);
        let mut recipes = self.inner.purse[i].recipes;
        let mut buy = [0; ITEM_KINDS];
        let mut pay = [0; ITEM_KINDS];
        if !plan_item(
            goal,
            true,
            self.shops_in_reach(i),
            &mut free,
            &mut recipes,
            &mut buy,
            &mut pay,
        ) {
            return None;
        }
        let completes = if next == goal {
            buy.iter().all(|&n| n == 0)
        } else {
            buy[next] == 1 && buy.iter().sum::<usize>() == 1
        };
        completes.then_some(plan)
    }

    /// Gold the next quick-buy step costs, including a recipe it immediately pays.
    pub fn quick_buy_price(&self, i: usize) -> Option<usize> {
        if let Some(plan) = self.quick_buy_completion(i) {
            return Some(plan.gold);
        }
        self.quick_buy_next(i).and_then(|k| self.price_now(i, k))
    }

    /// Quick-buy for hero `i`: buy the goal's next missing part (or its last
    /// recipes). False when there is nothing affordable to buy.
    pub fn quick_buy_by(&mut self, i: usize) -> bool {
        let Some(k) = self.quick_buy_next(i) else {
            return false;
        };
        self.buy_by(i, k)
    }

    /// Buy every currently affordable step of the human player's goal. Bots keep
    /// their own shopping schedule and reserves; autopilot uses that same path.
    fn auto_buy_player(&mut self) {
        for i in 0..10 {
            if self.is_human(i) && self.inner.purse[i].auto_buy {
                self.auto_buy_for(i);
            }
        }
    }

    /// `auto_buy_player` for human hero `i` (each seat's buys reach its client's toasts).
    fn auto_buy_for(&mut self, i: usize) {
        for _ in 0..ITEM_KINDS {
            let Some(k) = self.quick_buy_next(i) else {
                break;
            };
            let goal_before = self.inner.purse[i].goal;
            let had_goal = goal_before.map_or(0, |g| self.owned(i, g));
            if !self.buy_by(i, k) {
                break;
            }
            let event = goal_before
                .filter(|&g| self.owned(i, g) > had_goal)
                .unwrap_or(k);
            // unit 0's toasts in `auto_purchases`, another human seat's in its own list
            let log = if i == 0 {
                &mut self.inner.auto_purchases
            } else {
                &mut self.inner.seat_auto_purchases[i]
            };
            if let Some(old) = log.iter().rposition(|&bought| bought == event) {
                log.remove(old);
            }
            if log.len() == 32 {
                log.remove(0);
            }
            log.push(event);
        }
    }

    /// Player toggle for automatic quick-buy purchases. Enabling it buys anything
    /// already affordable immediately.
    pub fn set_auto_buy(&mut self, enabled: bool) {
        self.set_auto_buy_by(0, enabled);
    }

    /// `set_auto_buy` for hero `i`.
    pub fn set_auto_buy_by(&mut self, i: usize, enabled: bool) {
        if i >= 10 {
            return;
        }
        self.inner.purse[i].auto_buy = enabled;
        if enabled && self.is_human(i) {
            self.auto_buy_for(i);
        }
    }

    /// Take the player's auto-purchases since the previous client read.
    pub fn take_auto_purchases(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.inner.auto_purchases)
    }

    /// `take_auto_purchases` for hero slot `i` (an online player's own seat).
    pub fn take_auto_purchases_for(&mut self, i: usize) -> Vec<usize> {
        if i == 0 {
            self.take_auto_purchases()
        } else {
            std::mem::take(&mut self.inner.seat_auto_purchases[i.min(9)])
        }
    }

    // ---------------------------------------------------------------- selling

    /// Gold back for selling one `ITEMS[k]` (`SELL_FRACTION` of its full price).
    pub fn sell_value(k: usize) -> usize {
        (SHOP[k].2 as f32 * SELL_FRACTION) as usize
    }

    /// Whether `ITEMS[k]` may be sold: everything but the Lodestar Scroll (the
    /// game hands those out, so selling them would mint gold).
    pub fn sellable(k: usize) -> bool {
        k < ITEM_KINDS && k != LODESTAR
    }

    /// Hero `i` sells one `ITEMS[k]` from its inventory, at any shop in reach.
    pub fn sell_by(&mut self, i: usize, k: usize) -> bool {
        if i >= 10
            || !Self::sellable(k)
            || self.shops_in_reach(i) == 0
            || self.units[i].items[k] == 0
        {
            return false;
        }
        self.units[i].items[k] -= 1;
        self.sold(i, k);
        true
    }

    /// Hero `i` sells one `ITEMS[k]` waiting in its stash (at its base shop).
    pub fn sell_stash_by(&mut self, i: usize, k: usize) -> bool {
        if i >= 10
            || !Self::sellable(k)
            || self.shops_in_reach(i) & AT_BASE == 0
            || self.inner.purse[i].stash[k] == 0
        {
            return false;
        }
        self.inner.purse[i].stash[k] -= 1;
        self.sold(i, k);
        true
    }

    /// Sell one item kind from the backpack at any shop in reach.
    pub fn sell_backpack_by(&mut self, i: usize, k: usize) -> bool {
        if i >= 10
            || !Self::sellable(k)
            || self.shops_in_reach(i) == 0
            || self.inner.purse[i].backpack_pool[k] == 0
        {
            return false;
        }
        self.inner.purse[i].backpack_pool[k] -= 1;
        self.sold(i, k);
        true
    }

    pub fn sell_backpack(&mut self, k: usize) -> bool {
        self.sell_backpack_by(0, k)
    }

    /// Move or swap items between active inventory (zone 0), backpack (zone 1)
    /// and the ordered fountain stash (zone 2).
    pub fn move_item_slot_by(
        &mut self,
        i: usize,
        from_zone: usize,
        from_idx: usize,
        to_zone: usize,
        to_idx: usize,
    ) -> bool {
        if i >= 10 || self.winner.is_some() {
            return false;
        }
        let len = |zone| match zone {
            0 => Some(MAX_ITEMS),
            1 => Some(BACKPACK_SLOTS),
            2 => Some(STASH_SLOTS),
            _ => None,
        };
        let (Some(from_len), Some(to_len)) = (len(from_zone), len(to_zone)) else {
            return false;
        };
        if from_idx >= from_len || to_idx >= to_len {
            return false;
        }
        if (from_zone == 2 || to_zone == 2) && self.shops_in_reach(i) & AT_BASE == 0 {
            return false;
        }
        if from_zone == to_zone && from_idx == to_idx {
            return true;
        }
        let mut inv = self.item_slots(i);
        let mut backpack = self.backpack_slots(i);
        let mut stash = self.ordered_stash_slots(i);
        let get = |zone, idx| match zone {
            0 => inv[idx],
            1 => backpack[idx],
            2 => stash[idx],
            _ => None,
        };
        let from_k = get(from_zone, from_idx);
        let to_k = get(to_zone, to_idx);
        if from_k.is_none() && to_k.is_none() {
            return false;
        }
        if from_zone == to_zone {
            match from_zone {
                0 => {
                    inv.swap(from_idx, to_idx);
                    self.inner.purse[i].backpack_cd.swap(from_idx, to_idx);
                }
                1 => backpack.swap(from_idx, to_idx),
                2 => stash.swap(from_idx, to_idx),
                _ => unreachable!(),
            }
        } else {
            fn take(pool: &mut [usize; ITEM_KINDS], k: Option<usize>) -> usize {
                let Some(k) = k else { return 0 };
                let n = if stacks(k) { pool[k] } else { pool[k].min(1) };
                pool[k] -= n;
                n
            }
            fn put(pool: &mut [usize; ITEM_KINDS], k: Option<usize>, n: usize) {
                if let Some(k) = k {
                    pool[k] += n;
                }
            }
            let mut pools = [
                self.units[i].items,
                self.inner.purse[i].backpack_pool,
                self.inner.purse[i].stash,
            ];
            let from_n = take(&mut pools[from_zone], from_k);
            let to_n = take(&mut pools[to_zone], to_k);
            put(&mut pools[to_zone], from_k, from_n);
            put(&mut pools[from_zone], to_k, to_n);
            self.units[i].items = pools[0];
            self.inner.purse[i].backpack_pool = pools[1];
            self.inner.purse[i].stash = pools[2];
            if from_zone == 0 {
                inv[from_idx] = to_k;
            } else if from_zone == 1 {
                backpack[from_idx] = to_k;
            } else {
                stash[from_idx] = to_k;
            }
            if to_zone == 0 {
                inv[to_idx] = from_k;
            } else if to_zone == 1 {
                backpack[to_idx] = from_k;
            } else {
                stash[to_idx] = from_k;
            }
            // only the base waives the delay, not a side or hidden shop
            let shops = self.shops_in_reach(i) & AT_BASE;
            if from_zone == 0 {
                self.inner.purse[i].backpack_cd[from_idx] = if to_k.is_some()
                    && to_zone == 1
                    && shops == 0
                {
                    BACKPACK_CD
                } else {
                    0.
                };
            }
            if to_zone == 0 {
                self.inner.purse[i].backpack_cd[to_idx] = if from_k.is_some()
                    && from_zone == 1
                    && shops == 0
                {
                    BACKPACK_CD
                } else {
                    0.
                };
            }
        }
        let p = &mut self.inner.purse[i];
        p.slots = inv;
        p.backpack = backpack;
        p.stash_slots = stash;
        self.sync_slots(i);
        self.recompute(i);
        true
    }

    pub fn move_item_slot(
        &mut self,
        from_zone: usize,
        from_idx: usize,
        to_zone: usize,
        to_idx: usize,
    ) -> bool {
        self.move_item_slot_by(0, from_zone, from_idx, to_zone, to_idx)
    }

    /// Take back a paid recipe of item `k` for half its gold, like any sale.
    pub fn sell_recipe_by(&mut self, i: usize, k: usize) -> bool {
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

    // ---------------------------------------------------------------- couriers

    /// Hero `h`'s courier.
    pub fn courier(&self, h: usize) -> &Courier {
        &self.inner.couriers[h.min(self.inner.couriers.len() - 1)]
    }

    /// The courier whose unit is `u`, by its hero's index.
    fn courier_of_unit(&self, u: usize) -> Option<usize> {
        self.inner.couriers.iter().position(|c| c.unit == u)
    }

    /// Place every hero's courier beside its fountain (match start).
    fn spawn_couriers(&mut self) {
        for h in 0..10 {
            let team = self.units[h].team;
            let i = self.push(team, Kind::Courier, courier_home(h));
            let u = &mut self.units[i];
            u.max_hp = COURIER_HP;
            u.hp = COURIER_HP;
            self.inner.couriers.push(Courier {
                unit: i,
                hero: h,
                errand: Errand::Idle,
                carry: [0; ITEM_KINDS],
                called: false,
                refetch: false,
                back_at: 0.,
                deliveries: 0,
                deaths: 0,
            });
        }
    }

    /// Send hero `i`'s courier out with its stash (it fetches it at home first).
    pub fn courier_delivery_by(&mut self, i: usize) -> Delivery {
        if i >= 10 || !self.alive(i) {
            return Delivery::Unavailable;
        }
        if slots_used(&self.inner.purse[i].stash) == 0 {
            return Delivery::Empty;
        }
        let c = &self.inner.couriers[i];
        if c.errand == Errand::Deliver(i) {
            self.inner.couriers[i].refetch = true;
            return Delivery::AlreadyQueued;
        }
        if c.called {
            return Delivery::AlreadyQueued;
        }
        let (carry, stash) = courier_load(
            &sum_pools(&self.units[i].items, &self.inner.purse[i].backpack_pool),
            &self.inner.purse[i].stash,
            &self.inner.purse[i].recipes,
            &[0; ITEM_KINDS],
        );
        // a scroll always fits: it goes into the scroll slot
        if carry[LODESTAR] == 0 && !self.hand_over_plan(i, carry, stash).moved {
            return Delivery::NoSpace;
        }
        self.inner.couriers[i].called = true;
        Delivery::Queued
    }

    pub fn courier_deliver_by(&mut self, i: usize) -> bool {
        matches!(
            self.courier_delivery_by(i),
            Delivery::Queued | Delivery::AlreadyQueued
        )
    }

    /// Call hero `i`'s courier home; what it carries goes back to the stash.
    pub fn courier_return_by(&mut self, i: usize) -> bool {
        if i >= 10 {
            return false;
        }
        let c = &mut self.inner.couriers[i];
        c.called = false;
        c.refetch = false;
        if matches!(c.errand, Errand::Deliver(_)) {
            c.errand = Errand::Return;
        }
        true
    }

    /// A courier's turn: fetch its hero's stash at the fountain when called,
    /// walk it out, hand it over, walk home.
    fn act_courier(&mut self, i: usize, dt: f32) {
        let Some(h) = self.courier_of_unit(i) else {
            return;
        };
        let home = courier_home(h);
        let pos = self.units[i].pos;
        match self.inner.couriers[h].errand {
            Errand::Idle => {
                if !self.inner.couriers[h].called {
                    if pos.distance(home) > 30. {
                        self.courier_walk(i, home, dt);
                    }
                    return;
                }
                if pos.distance(home) > 60. {
                    self.courier_walk(i, home, dt);
                    return;
                }
                self.inner.couriers[h].called = false;
                if !self.alive(h) || slots_used(&self.inner.purse[h].stash) == 0 {
                    return;
                }
                // Recipe parts board first so unrelated cargo cannot strand a paid item.
                let (carry, stash) = courier_load(
                    &sum_pools(&self.units[h].items, &self.inner.purse[h].backpack_pool),
                    &self.inner.purse[h].stash,
                    &self.inner.purse[h].recipes,
                    &self.inner.couriers[h].carry,
                );
                self.inner.purse[h].stash = stash;
                let c = &mut self.inner.couriers[h];
                c.carry = carry;
                c.errand = Errand::Deliver(h);
            }
            Errand::Deliver(_) => {
                if !self.alive(h) {
                    self.inner.couriers[h].errand = Errand::Return;
                    return;
                }
                let to = self.units[h].pos;
                if pos.distance(to) <= COURIER_REACH {
                    self.hand_over(h);
                    self.inner.couriers[h].errand = Errand::Return;
                } else {
                    self.courier_walk(i, to, dt);
                }
            }
            Errand::Return => {
                if pos.distance(home) <= 40. {
                    self.unload(h);
                    self.inner.couriers[h].errand = Errand::Idle;
                    if self.inner.couriers[h].refetch {
                        self.inner.couriers[h].refetch = false;
                        self.inner.couriers[h].called = self.alive(h)
                            && slots_used(&self.inner.purse[h].stash) > 0;
                    }
                } else {
                    self.courier_walk(i, home, dt);
                }
            }
        }
    }

    /// Courier unit `i` walks toward `goal`. Couriers have no body in the crowd
    /// (`separate` skips them), but they never float through a tower or a core:
    /// one that strays into a plinth is set back on its rim, a little way round
    /// toward the side its goal lies on.
    fn courier_walk(&mut self, i: usize, goal: Vec2, dt: f32) {
        self.move_to(i, goal, dt);
        let mut p = self.units[i].pos;
        for s in STRUCT0..FIRST_MINION.min(self.units.len()) {
            if !self.alive(s) {
                continue;
            }
            let c = self.units[s].pos;
            let rim = body(self.units[s].kind).0 + body(Kind::Courier).0;
            let d = p - c;
            if d.length_squared() >= rim * rim {
                continue;
            }
            let out = d.try_normalize().unwrap_or(vec2(1., 0.));
            let side = if out.perp_dot(goal - c) >= 0. { 1. } else { -1. };
            p = c + Vec2::from_angle(0.06 * side).rotate(out) * rim;
        }
        if p != self.units[i].pos {
            self.units[i].pos = nav::grid().nearest_open(p);
        }
    }

    fn handover_attempt(&self, base: &Handover, take: [usize; ITEM_KINDS]) -> Option<Handover> {
        if take.iter().all(|&n| n == 0) || (0..ITEM_KINDS).any(|k| take[k] > base.carry[k]) {
            return None;
        }
        let mut inv = base.inv;
        let mut stash = base.stash;
        let mut recipes = base.recipes;
        let mut carry = base.carry;
        for k in 0..ITEM_KINDS {
            inv[k] += take[k];
            carry[k] -= take[k];
        }
        combine_pools(&mut inv, &mut stash, &mut recipes, false, &carry);
        (slots_used(&inv) <= MAX_ITEMS + BACKPACK_SLOTS).then_some(Handover {
            inv,
            backpack: [0; ITEM_KINDS],
            stash,
            recipes,
            carry,
            moved: true,
        })
    }

    fn hand_over_combined(
        &self,
        h: usize,
        carry: [usize; ITEM_KINDS],
        stash: [usize; ITEM_KINDS],
    ) -> Handover {
        let empty = Handover {
            inv: sum_pools(&self.units[h].items, &self.inner.purse[h].backpack_pool),
            backpack: [0; ITEM_KINDS],
            stash,
            recipes: self.inner.purse[h].recipes,
            carry,
            moved: false,
        };
        if let Some(all) = self.handover_attempt(&empty, carry) {
            return all;
        }

        fn recipe_cargo(
            k: usize,
            inv: &mut [usize; ITEM_KINDS],
            recipes: &mut [usize; ITEM_KINDS],
            carry: &[usize; ITEM_KINDS],
            take: &mut [usize; ITEM_KINDS],
        ) -> bool {
            if ITEMS[k].category != Category::Upgrade {
                if inv[k] > 0 {
                    inv[k] -= 1;
                    return true;
                }
                if take[k] < carry[k] {
                    take[k] += 1;
                    return true;
                }
                return false;
            }
            if recipes[k] == 0 {
                return false;
            }
            recipes[k] -= 1;
            ITEMS[k]
                .parts
                .iter()
                .all(|&p| recipe_cargo(p, inv, recipes, carry, take))
        }

        let mut best = empty;
        loop {
            let mut found = None;
            for k in (0..ITEM_KINDS).rev() {
                if best.recipes[k] == 0 {
                    continue;
                }
                let mut inv = best.inv;
                let mut recipes = best.recipes;
                let mut take = [0; ITEM_KINDS];
                if recipe_cargo(k, &mut inv, &mut recipes, &best.carry, &mut take) {
                    if let Some(plan) = self.handover_attempt(&best, take) {
                        found = Some(plan);
                        break;
                    }
                }
            }
            match found {
                Some(plan) => best = plan,
                None => break,
            }
        }
        for k in 0..ITEM_KINDS {
            while best.carry[k] > 0 {
                let mut take = [0; ITEM_KINDS];
                take[k] = 1;
                let Some(plan) = self.handover_attempt(&best, take) else {
                    break;
                };
                best = plan;
            }
        }
        best
    }

    fn hand_over_plan(
        &self,
        h: usize,
        carry: [usize; ITEM_KINDS],
        stash: [usize; ITEM_KINDS],
    ) -> Handover {
        let preferred = self.units[h].items;
        let mut plan = self.hand_over_combined(h, carry, stash);
        let (inv, backpack) = split_carried(plan.inv, preferred);
        plan.inv = inv;
        plan.backpack = backpack;
        plan
    }

    /// Hero `h`'s courier gives it what fits in its inventory, including
    /// anything that forms immediately from the handover, and every scroll it
    /// carries (into the scroll slot, whatever room the bag has).
    fn hand_over(&mut self, h: usize) {
        let goal = self.inner.purse[h].goal;
        let had = goal.map_or(0, |g| self.owned(h, g));
        let bag_before = self.bag_layout(h);
        let scrolls = std::mem::take(&mut self.inner.couriers[h].carry[LODESTAR]);
        self.inner.purse[h].tp_scrolls += scrolls;
        let plan = self.hand_over_plan(h, self.inner.couriers[h].carry, self.inner.purse[h].stash);
        if plan.moved || scrolls > 0 {
            self.units[h].items = plan.inv;
            self.inner.purse[h].backpack_pool = plan.backpack;
            self.inner.purse[h].stash = plan.stash;
            self.inner.purse[h].recipes = plan.recipes;
            if goal.is_some_and(|g| self.owned(h, g) > had) {
                self.inner.purse[h].goal = None;
            }
            let c = &mut self.inner.couriers[h];
            c.carry = plan.carry;
            c.deliveries += 1;
            let at = self.units[h].pos;
            self.cue(at, Cue::Delivered { unit: h });
            self.after_change_from(h, true, bag_before);
        }
    }

    /// What hero `h`'s courier still carries goes back into the hero's stash.
    fn unload(&mut self, h: usize) {
        let c = &mut self.inner.couriers[h];
        if c.carry.iter().all(|&n| n == 0) {
            return;
        }
        for k in 0..ITEM_KINDS {
            self.inner.purse[h].stash[k] += c.carry[k];
            c.carry[k] = 0;
        }
        self.after_change(h, false);
    }

    /// A courier fell: its load returns to its hero's stash, the killer's hero
    /// is paid, and it comes back after `COURIER_RESPAWN`.
    fn courier_died(&mut self, v: usize, killer: usize) {
        let Some(h) = self.courier_of_unit(v) else {
            return;
        };
        let team = self.units[v].team;
        self.unload(h);
        let c = &mut self.inner.couriers[h];
        c.errand = Errand::Idle;
        c.called = false;
        c.refetch = false;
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
        let name = match self.units[h].kind {
            Kind::Hero(id) => HEROES[id % HEROES.len()],
            _ => "A",
        };
        self.log(format!("{name}'s courier was killed"));
    }

    /// Bring dead couriers back on time.
    fn tick_couriers(&mut self) {
        for h in 0..self.inner.couriers.len() {
            let i = self.inner.couriers[h].unit;
            if !self.alive(i) && self.time >= self.inner.couriers[h].back_at {
                let u = &mut self.units[i];
                u.hp = u.max_hp;
                u.pos = courier_home(h);
                self.inner.ex[i] = Ex::default();
                self.inner.couriers[h].errand = Errand::Idle;
            }
        }
    }

    // ---------------------------------------------------------------- the Lodestar Scroll

    /// One more Lodestar Scroll in the dedicated slot, booked as granted worth.
    fn grant_scroll(&mut self, i: usize) {
        if i >= 10 {
            return;
        }
        self.inner.purse[i].tp_scrolls += 1;
        self.inner.purse[i].ledger.granted += SHOP[LODESTAR].2;
    }

    /// Where a Lodestar Scroll aimed at `p` takes hero `i`: (the standing allied
    /// tower nearest `p`, or None when its fountain is nearer; the spot it lands
    /// on). Beside a tower it lands toward the aim, at most `TP_SPREAD` from the
    /// tower's centre and clear of its body (aimed at the tower itself: on its
    /// home side); at the fountain, toward the aim within 250. Always open ground.
    pub fn tp_target(&self, i: usize, p: Vec2) -> (Option<usize>, Vec2) {
        let team = self.units[i].team;
        let f = fountain(team);
        let mut best: (Option<usize>, f32) = (None, p.distance(f));
        for s in STRUCT0..FIRST_MINION.min(self.units.len()) {
            let u = &self.units[s];
            if u.team == team && u.kind == Kind::Tower && u.hp > 0. && p.distance(u.pos) < best.1 {
                best = (Some(s), p.distance(u.pos));
            }
        }
        let to = match best.0 {
            Some(s) => {
                let c = self.units[s].pos;
                let gap = body(Kind::Tower).0 + body(Kind::Hero(0)).0 + 30.;
                let d = p.distance(c);
                let dir = if d > gap * 0.5 {
                    (p - c) / d
                } else {
                    (f - c).normalize_or_zero()
                };
                c + dir * d.clamp(gap, TP_SPREAD)
            }
            None => f + (p - f).clamp_length_max(250.),
        };
        (best.0, self.landing(to))
    }

    /// Hero `i` may start a Lodestar Scroll teleport now: it holds one in its
    /// inventory, the scroll is off cooldown, and the hero is alive and free to
    /// act (not stunned, silenced, aloft, knocked back or rising from the Ember).
    pub fn tp_ready(&self, i: usize) -> bool {
        let Some(slot) = active_slot(LODESTAR) else {
            return false;
        };
        self.item_ready(i, slot) && self.inner.ex[i].silence <= 0. && !self.ember_reviving(i)
    }

    /// Hero `i` reads a Lodestar Scroll aimed at `p` (see `tp_target`): it stands
    /// channelling for `TP_CHANNEL`, then appears at the landing. Like any order
    /// it ends a cast point or a channel under way (an earlier teleport too). A
    /// stun, a silence, being moved, any later order, or the tower falling breaks
    /// it; only a teleport that lands uses up the scroll and starts its cooldown.
    /// False when not `tp_ready`, or when the landing is under `TP_MIN` away.
    pub fn teleport_by(&mut self, i: usize, p: Vec2) -> bool {
        if !self.tp_ready(i) {
            return false;
        }
        let (dest, to) = self.tp_target(i, p);
        if self.units[i].pos.distance(to) < TP_MIN {
            return false;
        }
        self.cancel_cast(i);
        self.break_channel(i);
        self.interrupt(i);
        let rest = self.rest_order(i);
        let e = &mut self.inner.ex[i];
        e.order = rest;
        e.target = None;
        e.channel = TP_CHANNEL;
        e.channel_slot = TP_SLOT;
        e.tp = Some(Teleport { to, dest });
        self.cue(to, Cue::TeleportStart { src: i });
        true
    }

    /// Teleports under way: one whose tower fell (or whose hero lost its
    /// scroll) is called off; one whose channel ran out lands, using up a scroll
    /// and starting the cooldown.
    fn tick_teleports(&mut self) {
        let k = LODESTAR;
        let Some(slot) = active_slot(k) else {
            return;
        };
        for i in 0..10.min(self.units.len()) {
            let Some(t) = self.inner.ex[i].tp else {
                continue;
            };
            if !self.alive(i)
                || t.dest.is_some_and(|s| !self.alive(s))
                || self.inner.purse[i].tp_scrolls + self.units[i].items[k] == 0
            {
                self.break_channel(i);
                continue;
            }
            if self.inner.ex[i].channel > 0. {
                continue;
            }
            self.inner.ex[i].tp = None;
            let team = self.units[i].team;
            let from = self.units[i].pos;
            let to = self.landing(t.to);
            self.relocate(i, to, true);
            if self.inner.purse[i].tp_scrolls > 0 {
                self.inner.purse[i].tp_scrolls -= 1;
            } else {
                self.units[i].items[k] -= 1;
            }
            self.inner.purse[i].ledger.used_worth += SHOP[k].2;
            self.sync_slots(i);
            self.inner.ex[i].item_cd[slot] = ITEM_COOLDOWN[slot];
            self.inner.item_uses[slot] += 1;
            self.inner.tp_landed[team] += 1;
            self.fx(from, from, 60., team, 0.5, 14);
            self.fx(to, to, 60., team, 0.5, 14);
            self.cue(to, Cue::Teleport { src: i });
        }
    }

    /// Teleports under way that `team` sees: (hero, landing, seconds left). Its
    /// own heroes' always; an enemy's while `team` sees the landing.
    pub fn teleports(&self, team: usize) -> Vec<(usize, Vec2, f32)> {
        (0..10.min(self.units.len()))
            .filter_map(|i| {
                let t = self.inner.ex[i].tp?;
                (self.units[i].team == team || self.sees(team, t.to)).then_some((i, t.to, self.inner.ex[i].channel))
            })
            .collect()
    }

    // ---------------------------------------------------------------- item actives

    /// Hero `i` uses the item in inventory slot `s` (keys 1 to 6), aimed at `p`.
    pub fn use_slot_by(&mut self, i: usize, s: usize, p: Vec2) -> bool {
        let Some(Some(k)) = self.item_slots(i).get(s).copied() else {
            return false;
        };
        match active_slot(k) {
            Some(a) => self.use_item_by(i, a, p),
            None => false,
        }
    }

    pub fn items_disabled(&self, i: usize) -> bool {
        let e = &self.inner.ex[i];
        e.stun > 0. || e.hex > 0. || e.knock_t > 0. || e.aloft > 0. || self.taunted(i)
    }

    /// Hero `i` holds active `slot` (`ACTIVE_ITEMS` order) and may use it now:
    /// alive, not stunned, hexed or aloft, off cooldown, and (for the Wayglass and
    /// Skyrift Shards) not rooted. Silences don't stop items.
    pub fn item_ready(&self, i: usize, slot: usize) -> bool {
        let Some(&k) = ACTIVE_ITEMS.get(slot) else {
            return false;
        };
        if i >= 10 || !self.alive(i) || self.winner.is_some() {
            return false;
        }
        let held = if k == LODESTAR {
            self.inner.purse[i].tp_scrolls + self.units[i].items[LODESTAR]
        } else {
            self.effective_items(i)[k]
        };
        if held == 0 {
            return false;
        }
        let e = &self.inner.ex[i];
        let step = matches!(
            ITEMS[k].active,
            Some(Use::Blink) | Some(Use::RiftDash) | Some(Use::BlinkDagger)
        );
        e.item_cd[slot] <= 0.
            && !self.items_disabled(i)
            && !(step && e.root > 0. && e.rage <= 0.)
            && !(ITEMS[k].active == Some(Use::BlinkDagger) && e.blink_lock > 0.)
            && self.units[i].mana >= item_mana(k)
    }

    /// Hero `i` uses active `slot` (`ACTIVE_ITEMS` order) aimed at `p`. Items go
    /// off at once, with no cast point.
    pub fn use_item_by(&mut self, i: usize, slot: usize, p: Vec2) -> bool {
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
            // a channel, not an instant use: the scroll is spent on landing
            Use::Teleport => return self.teleport_by(i, p),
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
                self.self_fx(i, pos, pos, 90., 0.6, 20);
            }
            // step toward the point, landing on open ground within reach
            Use::Blink => {
                let to = landing(pos, p, WAYGLASS_RANGE);
                self.interrupt(i);
                self.cancel_cast(i);
                self.break_channel(i);
                self.relocate(i, to, true);
                self.self_fx(i, pos, pos, 40., 0.4, 14);
                self.self_fx(i, to, to, 40., 0.4, 14);
            }
            Use::BlinkDagger => {
                let to = landing(pos, p, BLINK_RANGE);
                self.interrupt(i);
                self.cancel_cast(i);
                self.break_channel(i);
                self.disjoint(i);
                self.relocate(i, to, true);
                self.self_fx(i, pos, pos, 50., 0.4, 14);
                self.self_fx(i, to, to, 50., 0.4, 14);
            }
            Use::Barrier => {
                let (base, per, duration) = BARRIER;
                let amount = base + per * lvl;
                for j in 0..self.units.len() {
                    let allied = self.units[j].team == team
                        && self.alive(j)
                        && self.units[j].pos.distance(pos) <= AURA_RADIUS
                        && (j < 10
                            || (is_minion(self.units[j].kind) && self.inner.ex[j].owner.is_none()));
                    if allied {
                        let q = self.units[j].pos;
                        let e = &mut self.inner.ex[j];
                        e.shield = e.shield.max(amount);
                        e.shield_t = e.shield_t.max(duration);
                        self.self_fx(j, q, q, 40., 0.6, 5);
                    }
                }
                self.self_fx(i, pos, pos, AURA_RADIUS, 0.7, 11);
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
                        self.self_fx(j, q, q, 40., 0.6, 5);
                    }
                }
                self.self_fx(i, pos, pos, r, 0.7, 11);
            }
            // heal every allied hero near
            Use::HealPulse => {
                let (r, base, per) = CENSER_HEAL;
                for j in 0..10 {
                    let q = self.units[j].pos;
                    if self.units[j].team == team && self.alive(j) && q.distance(pos) <= r {
                        self.heal(j, base + per * lvl);
                        self.self_fx(j, q, q, 40., 0.6, 5);
                    }
                }
                self.self_fx(i, pos, pos, r, 0.7, 11);
            }
            // every hit taken is blocked down
            Use::Stoneshell => {
                let (block, t) = STONESHELL;
                let e = &mut self.inner.ex[i];
                e.block = block;
                e.block_t = t;
                self.self_fx(i, pos, pos, 70., 0.6, 18);
            }
            // silence the enemy hero nearest the point, in reach
            Use::Silence => {
                let (r, t) = HUSH;
                let target = (0..10)
                    .filter(|&j| self.legal_enemy_hero(i, j, r))
                    .min_by(|&a, &b| {
                        self.units[a].pos.distance(p).total_cmp(&self.units[b].pos.distance(p))
                    });
                let Some(j) = target else {
                    return false;
                };
                self.silence(j, t);
                self.assist_tag(i, j);
                let q = self.units[j].pos;
                self.targeted_fx(i, pos, q, 0.3, 19);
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
                self.self_fx(i, pos, pos, 60., TWINLIGHT.0, 9);
            }
            // toggle: more damage and lifesteal, at a cost in health
            Use::BloodMoon => {
                let e = &mut self.inner.ex[i];
                e.blood = !e.blood;
                let enabled = e.blood;
                self.self_fx(i, pos, pos, 60., 0.5, if enabled { 15 } else { 20 });
            }
            Use::Flask => {
                self.inner.ex[i].flask = FLASK.1;
                self.self_fx(i, pos, pos, 40., 0.6, 5);
            }
            Use::Tea => {
                self.inner.ex[i].tea = TEA.1;
                self.self_fx(i, pos, pos, 40., 0.6, 11);
            }
            // a burst of move speed, with attack speed on the final boots
            Use::Quickstep | Use::Sprint => {
                let (t, ms, attack) = if act == Use::Quickstep { QUICKSTEP } else { SPRINT };
                self.haste(i, 1000 + i * ACTIVES + slot, t, ms, attack);
                let ahead = pos + self.units[i].facing * 160.;
                self.self_fx(i, pos, ahead, 40., 0.5, 21);
            }
            // mana for every allied hero near
            Use::Welltap | Use::Replenish => {
                let (r, base, per) = if act == Use::Welltap { WELLTAP } else { REPLENISH };
                for j in 0..10 {
                    let q = self.units[j].pos;
                    if self.units[j].team == team && self.alive(j) && q.distance(pos) <= r {
                        let u = &mut self.units[j];
                        u.mana = (u.mana + base + per * lvl).min(u.max_mana);
                        self.self_fx(j, q, q, 40., 0.6, 5);
                    }
                }
                self.self_fx(i, pos, pos, r, 0.7, 11);
            }
            // shed slows and take a shield
            Use::Steadfast | Use::Brace => {
                let (base, per, t) = if act == Use::Steadfast { STEADFAST } else { BRACE };
                let e = &mut self.inner.ex[i];
                e.slow = 0.;
                e.slow_pct = 0.;
                e.shield = e.shield.max(base + per * lvl);
                e.shield_t = e.shield_t.max(t);
                self.self_fx(i, pos, pos, 70., 0.6, 18);
            }
            // a long step that slows the enemies where it lands
            Use::RiftDash => {
                let (reach, r, pct, t) = RIFT_DASH;
                let to = landing(pos, p, reach);
                self.interrupt(i);
                self.cancel_cast(i);
                self.break_channel(i);
                self.relocate(i, to, true);
                let hit: Vec<usize> = self
                    .aoe_targets(team, to, r)
                    .into_iter()
                    .filter(|&j| !is_struct(self.units[j].kind))
                    .collect();
                for j in hit {
                    self.slow(j, t, pct);
                    self.assist_tag(i, j);
                }
                self.self_fx(i, pos, pos, 40., 0.4, 14);
                self.fx(to, to, r, team, 0.5, 24);
            }
            // move and attack speed for every allied hero near
            Use::Rally => {
                let (r, t, ms, attack) = RALLY;
                for j in 0..10 {
                    let q = self.units[j].pos;
                    if self.units[j].team == team && self.alive(j) && q.distance(pos) <= r {
                        self.haste(j, 1000 + i * ACTIVES + slot, t, ms, attack);
                        self.self_fx(j, q, q, 40., 0.6, 5);
                    }
                }
                self.self_fx(i, pos, pos, r, 0.7, 11);
            }
            // the enemy hero nearest the point can't attack or cast, and crawls
            Use::Hex => {
                let (r, t, pct) = HEX;
                let target = (0..10)
                    .filter(|&j| self.legal_enemy_hero(i, j, r))
                    .min_by(|&a, &b| {
                        self.units[a].pos.distance(p).total_cmp(&self.units[b].pos.distance(p))
                    });
                let Some(j) = target else {
                    return false;
                };
                self.hex(j, t, pct);
                self.assist_tag(i, j);
                let q = self.units[j].pos;
                self.targeted_fx(i, pos, q, 0.3, 19);
                self.fx(q, q, 50., team, t, 9);
            }
            // attack speed and lifesteal, at a price in damage taken
            Use::Frenzy => {
                self.inner.ex[i].ravage = FRENZY.0;
                self.self_fx(i, pos, pos, 60., 0.5, 15);
            }
            // a magic burst on the enemy nearest the point, half of it splashing
            Use::ArcBurst => {
                let (r, base, per, share, splash, part) = ARC_BURST;
                let target = (0..self.units.len())
                    .filter(|&j| {
                        let k = self.units[j].kind;
                        self.targetable(j, team)
                            && !self.hidden(j, team)
                            && !is_struct(k)
                            && k != Kind::Ward
                            && k != Kind::Courier
                            && self.units[j].pos.distance(pos) <= r
                    })
                    .min_by(|&a, &b| {
                        self.units[a].pos.distance(p).total_cmp(&self.units[b].pos.distance(p))
                    });
                let Some(j) = target else {
                    return false;
                };
                let d = base + per * lvl + share * self.ap(i);
                let q = self.units[j].pos;
                let near: Vec<usize> = self
                    .aoe_targets(team, q, splash)
                    .into_iter()
                    .filter(|&n| n != j && !is_struct(self.units[n].kind))
                    .collect();
                self.damage(i, j, d, true);
                for n in near {
                    self.damage(i, n, d * part, true);
                }
                self.targeted_fx(i, pos, q, 0.3, 19);
                self.fx(q, q, splash, team, 0.5, 10);
            }
            // basic attacks that land on you hurt their attacker
            Use::BriarWard => {
                self.inner.ex[i].briar = BRIAR.0;
                self.self_fx(i, pos, pos, 60., BRIAR.0, 8);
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
        self.units[i].mana -= item_mana(k);
        self.inner.ex[i].item_cd[slot] = ITEM_COOLDOWN[slot];
        if stacks(k) {
            // a charge used up
            self.units[i].items[k] -= 1;
            self.inner.purse[i].ledger.used_worth += SHOP[k].2;
            self.sync_slots(i);
        }
        self.inner.item_uses[slot] += 1;
        self.cue(pos, Cue::ItemUse { src: i, slot });
        if act == Use::BloodMoon {
            self.cue(pos, Cue::BloodMoon { src: i, enabled: self.inner.ex[i].blood });
        }
        true
    }

    /// Item effects that run over time on hero `i`: flask and tea, the Blood Moon
    /// drain, a Highcrest Banner's aura, and the item timers.
    fn tick_item_effects(&mut self, i: usize, dt: f32) {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let banner = (0..10).any(|j| {
            self.units[j].team == team
                && self.alive(j)
                && self.effective_items(j)[HIGHCREST_BANNER] > 0
                && self.units[j].pos.distance(pos) <= BANNER_AURA.0
        });
        let e = &mut self.inner.ex[i];
        let tick = |v: &mut f32| *v = (*v - dt).max(0.);
        tick(&mut e.block_t);
        tick(&mut e.mirror);
        tick(&mut e.dusted);
        tick(&mut e.bash_cd);
        tick(&mut e.hex);
        tick(&mut e.ravage);
        tick(&mut e.briar);
        e.banner = banner;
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
        if banner {
            u.hp = (u.hp + BANNER_AURA.2 * dt).min(u.max_hp);
        }
    }

    // ---------------------------------------------------------------- item passives

    /// Hero `i`'s unique passives (the strongest copy of each).
    pub fn passive(&self, i: usize) -> crate::items::Passive {
        let mut p = crate::items::Passive::NONE;
        if i >= 10 {
            return p;
        }
        for (k, &n) in self.effective_items(i).iter().enumerate() {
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
        self.hero_stats(t).evasion
    }

    /// Whether `i`'s basic attack at `t` misses: from lower ground at higher
    /// ground it may (`UPHILL_MISS`, denies too), and an enemy's evasion may
    /// dodge it, two independent rolls that stack multiplicatively. A true
    /// strike never misses.
    fn attack_miss_cause(&mut self, i: usize, t: usize) -> Option<MissCause> {
        if self.passive(i).true_strike {
            return None;
        }
        if self.tier(i) < self.tier(t) && self.rand() < UPHILL_MISS {
            return Some(MissCause::Uphill);
        }
        if self.units[i].team == self.units[t].team {
            return None;
        }
        let ev = self.evasion(t);
        (ev > 0. && self.rand() < ev).then_some(MissCause::Evaded)
    }

    #[cfg(test)]
    fn attack_misses(&mut self, i: usize, t: usize) -> bool {
        self.attack_miss_cause(i, t).is_some()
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
            let melee = self.unit_attack_profile(src).2 <= 0.;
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
        if src >= 10 || self.unit_attack_profile(src).2 > 0. {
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
