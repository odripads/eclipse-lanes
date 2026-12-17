// Online play by deterministic lockstep. Every player order travels as a compact
// `Command` beside the hero slot (seat) that gave it; the host gathers each tick's
// orders into a `Turn`, and every peer applies a turn's orders, in their order, just
// before it steps that tick. Every peer runs the same sim from the same seed, so the
// same turns keep them in step; `Game::state_hash` lets peers prove they still agree.
// The Godot client routes single-player input through the same `apply_command`, so
// offline and online orders run one code path. Included into sim.rs at module scope.

/// Wire version of `Command` and `Turn`. Peers on different versions can't play.
pub const LOCKSTEP_VERSION: u32 = 1;

/// One player order, with its arguments exactly as the client gave them: integers
/// keep their sign (a negative unit is "none") and `apply_command` clamps them the
/// way the bridge's order calls always have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// Right click (or A + click) on the ground: walk, or attack-move, to (x, y).
    Ground {
        x: f32,
        y: f32,
        attack: bool,
    },
    /// Right click on unit index `unit`, sim id `id`: attack it (or deny it).
    Attack {
        unit: i32,
        id: i32,
    },
    /// S: stop, then idle.
    Stop,
    /// D: hold position.
    Hold,
    /// H: walk back to the fountain.
    Home,
    /// Q W E R: cast ability `slot` at (x, y).
    Cast {
        slot: i32,
        x: f32,
        y: f32,
    },
    /// Keys 1 to 6: use the item in inventory slot `slot`, aimed at (x, y).
    UseSlot {
        slot: i32,
        x: f32,
        y: f32,
    },
    /// Use active item `slot` (`ACTIVE_ITEMS` order) aimed at (x, y).
    UseItem {
        slot: i32,
        x: f32,
        y: f32,
    },
    /// Plant a Watchlight at (x, y).
    Plant {
        x: f32,
        y: f32,
    },
    /// Read a Lodestar Scroll toward (x, y).
    Teleport {
        x: f32,
        y: f32,
    },
    /// Alt + click: ping (x, y) for the team.
    Ping {
        x: f32,
        y: f32,
    },
    /// Chat-wheel directive `call` (`ChatCall` index) toward (x, y).
    Chat {
        call: i32,
        x: f32,
        y: f32,
    },
    /// Ctrl + Q W E R: learn ability `slot`.
    Learn {
        slot: i32,
    },
    /// Buy, sell or sell from the stash one `SHOP[item]`.
    Buy {
        item: i32,
    },
    Sell {
        item: i32,
    },
    SellStash {
        item: i32,
    },
    /// Sell one `SHOP[item]` from the backpack (at a shop in reach).
    SellBackpack {
        item: i32,
    },
    /// Drag an item: move or swap slot `from_idx` of zone `from_zone` with slot
    /// `to_idx` of zone `to_zone` (0 the six active slots, 1 the backpack, 2 the
    /// fountain stash).
    MoveItem {
        from_zone: i32,
        from_idx: i32,
        to_zone: i32,
        to_idx: i32,
    },
    /// Set the quick-buy goal to `SHOP[item]`; a negative `item` clears it.
    Goal {
        item: i32,
    },
    /// Automatic quick-buy purchases on or off.
    AutoBuy {
        on: bool,
    },
    /// C: send the courier with the stash; Shift + C: call it home.
    Deliver,
    Recall,
    /// Y while dead: buy back.
    Buyback,
    /// V: drink a Deep Pearl.
    Pearl,
    /// Right click on ground item `id`: walk over and pick it up.
    PickUp {
        id: i32,
    },
    /// Take side `side` of talent tier `tier`.
    Talent {
        tier: i32,
        side: i32,
    },
    /// Orders for the seat's controllable summon `unit`.
    UnitGround {
        unit: i32,
        x: f32,
        y: f32,
        attack: bool,
    },
    UnitAttack {
        unit: i32,
        target: i32,
        id: i32,
    },
    UnitStop {
        unit: i32,
    },
    UnitHold {
        unit: i32,
    },
    UnitSpecial {
        unit: i32,
    },
    /// Fortify the seat's team's towers and lane creeps.
    Fortify,
    /// Sent by the host when the seat's player leaves: the bots take the hero.
    Leave,
    /// Sent by the host when a player who left comes back: the hero is theirs again.
    Join,
}

/// What a command did, for the issuing player's client (refusal toasts, click
/// markers, sounds). Every peer computes the same outcome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    /// Nothing to report (stop, hold, home, auto-buy, leave).
    Done,
    Flag(bool),
    /// `Attack`: 0 ordered, 1 a protected enemy structure, 2 not attackable.
    /// `Ping`: the ping's kind, or -1 when refused. `Chat`: bots answering, or -1.
    Code(i64),
    /// `Ground`: the resolved destination, or `None` when the hero can't take orders.
    Ground(Option<Vec2>),
    /// `Deliver`: the courier call's result.
    Delivery(Delivery),
}

/// Command kinds on the wire (`Command::kind`). The Godot client names them through
/// the bridge's `CMD_*` constants.
pub mod cmd {
    pub const GROUND: u8 = 1;
    pub const ATTACK: u8 = 2;
    pub const STOP: u8 = 3;
    pub const HOLD: u8 = 4;
    pub const HOME: u8 = 5;
    pub const CAST: u8 = 6;
    pub const USE_SLOT: u8 = 7;
    pub const USE_ITEM: u8 = 8;
    pub const PLANT: u8 = 9;
    pub const TELEPORT: u8 = 10;
    pub const PING: u8 = 11;
    pub const CHAT: u8 = 12;
    pub const LEARN: u8 = 13;
    pub const BUY: u8 = 14;
    pub const SELL: u8 = 15;
    pub const SELL_STASH: u8 = 16;
    pub const GOAL: u8 = 17;
    pub const AUTO_BUY: u8 = 18;
    pub const DELIVER: u8 = 19;
    pub const RECALL: u8 = 20;
    pub const BUYBACK: u8 = 21;
    pub const PEARL: u8 = 22;
    pub const PICK_UP: u8 = 23;
    pub const TALENT: u8 = 24;
    pub const UNIT_GROUND: u8 = 25;
    pub const UNIT_ATTACK: u8 = 26;
    pub const UNIT_STOP: u8 = 27;
    pub const UNIT_HOLD: u8 = 28;
    pub const UNIT_SPECIAL: u8 = 29;
    pub const FORTIFY: u8 = 30;
    pub const LEAVE: u8 = 31;
    pub const JOIN: u8 = 32;
    pub const SELL_BACKPACK: u8 = 33;
    pub const MOVE_ITEM: u8 = 34;
    /// One past the last kind.
    pub const END: u8 = 35;
}

/// Little-endian reader over a byte slice; every read fails cleanly past the end.
struct Wire<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Wire<'a> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let s = self.b.get(self.at..self.at + N)?;
        self.at += N;
        s.try_into().ok()
    }
    fn u8(&mut self) -> Option<u8> {
        self.take::<1>().map(|b| b[0])
    }
    fn u16(&mut self) -> Option<u16> {
        self.take().map(u16::from_le_bytes)
    }
    fn u32(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }
    fn i32(&mut self) -> Option<i32> {
        self.take().map(i32::from_le_bytes)
    }
    fn f32(&mut self) -> Option<f32> {
        // a number that isn't one never reaches the sim, whoever sent it
        self.take().map(f32::from_le_bytes).filter(|v| v.is_finite())
    }
    fn flag(&mut self) -> Option<bool> {
        match self.u8()? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
}

impl Command {
    /// The wire kind (`cmd::*`).
    pub fn kind(&self) -> u8 {
        use Command::*;
        match self {
            Ground { .. } => cmd::GROUND,
            Attack { .. } => cmd::ATTACK,
            Stop => cmd::STOP,
            Hold => cmd::HOLD,
            Home => cmd::HOME,
            Cast { .. } => cmd::CAST,
            UseSlot { .. } => cmd::USE_SLOT,
            UseItem { .. } => cmd::USE_ITEM,
            Plant { .. } => cmd::PLANT,
            Teleport { .. } => cmd::TELEPORT,
            Ping { .. } => cmd::PING,
            Chat { .. } => cmd::CHAT,
            Learn { .. } => cmd::LEARN,
            Buy { .. } => cmd::BUY,
            Sell { .. } => cmd::SELL,
            SellStash { .. } => cmd::SELL_STASH,
            SellBackpack { .. } => cmd::SELL_BACKPACK,
            MoveItem { .. } => cmd::MOVE_ITEM,
            Goal { .. } => cmd::GOAL,
            AutoBuy { .. } => cmd::AUTO_BUY,
            Deliver => cmd::DELIVER,
            Recall => cmd::RECALL,
            Buyback => cmd::BUYBACK,
            Pearl => cmd::PEARL,
            PickUp { .. } => cmd::PICK_UP,
            Talent { .. } => cmd::TALENT,
            UnitGround { .. } => cmd::UNIT_GROUND,
            UnitAttack { .. } => cmd::UNIT_ATTACK,
            UnitStop { .. } => cmd::UNIT_STOP,
            UnitHold { .. } => cmd::UNIT_HOLD,
            UnitSpecial { .. } => cmd::UNIT_SPECIAL,
            Fortify => cmd::FORTIFY,
            Leave => cmd::LEAVE,
            Join => cmd::JOIN,
        }
    }

    /// A command of kind `kind` from the client's arguments in order: integers and
    /// flags as `f64` (exact for any index, id or slot), positions rounded to `f32`
    /// here, once, as the sim takes them. `None` for an unknown kind or too few
    /// arguments.
    pub fn from_args(kind: u8, a: &[f64]) -> Option<Command> {
        use Command::*;
        let int = |k: usize| {
            a.get(k)
                .map(|&v| v.clamp(i32::MIN as f64, i32::MAX as f64) as i32)
        };
        let num = |k: usize| a.get(k).map(|&v| v as f32);
        let flag = |k: usize| a.get(k).map(|&v| v != 0.);
        Some(match kind {
            cmd::GROUND => Ground {
                x: num(0)?,
                y: num(1)?,
                attack: flag(2)?,
            },
            cmd::ATTACK => Attack {
                unit: int(0)?,
                id: int(1)?,
            },
            cmd::STOP => Stop,
            cmd::HOLD => Hold,
            cmd::HOME => Home,
            cmd::CAST => Cast {
                slot: int(0)?,
                x: num(1)?,
                y: num(2)?,
            },
            cmd::USE_SLOT => UseSlot {
                slot: int(0)?,
                x: num(1)?,
                y: num(2)?,
            },
            cmd::USE_ITEM => UseItem {
                slot: int(0)?,
                x: num(1)?,
                y: num(2)?,
            },
            cmd::PLANT => Plant {
                x: num(0)?,
                y: num(1)?,
            },
            cmd::TELEPORT => Teleport {
                x: num(0)?,
                y: num(1)?,
            },
            cmd::PING => Ping {
                x: num(0)?,
                y: num(1)?,
            },
            cmd::CHAT => Chat {
                call: int(0)?,
                x: num(1)?,
                y: num(2)?,
            },
            cmd::LEARN => Learn { slot: int(0)? },
            cmd::BUY => Buy { item: int(0)? },
            cmd::SELL => Sell { item: int(0)? },
            cmd::SELL_STASH => SellStash { item: int(0)? },
            cmd::SELL_BACKPACK => SellBackpack { item: int(0)? },
            cmd::MOVE_ITEM => MoveItem {
                from_zone: int(0)?,
                from_idx: int(1)?,
                to_zone: int(2)?,
                to_idx: int(3)?,
            },
            cmd::GOAL => Goal { item: int(0)? },
            cmd::AUTO_BUY => AutoBuy { on: flag(0)? },
            cmd::DELIVER => Deliver,
            cmd::RECALL => Recall,
            cmd::BUYBACK => Buyback,
            cmd::PEARL => Pearl,
            cmd::PICK_UP => PickUp { id: int(0)? },
            cmd::TALENT => Talent {
                tier: int(0)?,
                side: int(1)?,
            },
            cmd::UNIT_GROUND => UnitGround {
                unit: int(0)?,
                x: num(1)?,
                y: num(2)?,
                attack: flag(3)?,
            },
            cmd::UNIT_ATTACK => UnitAttack {
                unit: int(0)?,
                target: int(1)?,
                id: int(2)?,
            },
            cmd::UNIT_STOP => UnitStop { unit: int(0)? },
            cmd::UNIT_HOLD => UnitHold { unit: int(0)? },
            cmd::UNIT_SPECIAL => UnitSpecial { unit: int(0)? },
            cmd::FORTIFY => Fortify,
            cmd::LEAVE => Leave,
            cmd::JOIN => Join,
            _ => return None,
        })
    }

    /// Append the command's bytes: its kind, then its fields little-endian (`f32`
    /// as its exact bits, flags as one byte).
    pub fn encode(&self, out: &mut Vec<u8>) {
        use Command::*;
        out.push(self.kind());
        let f = |out: &mut Vec<u8>, v: f32| out.extend_from_slice(&v.to_le_bytes());
        let n = |out: &mut Vec<u8>, v: i32| out.extend_from_slice(&v.to_le_bytes());
        match *self {
            Ground { x, y, attack } => {
                f(out, x);
                f(out, y);
                out.push(attack as u8);
            }
            UnitGround { unit, x, y, attack } => {
                n(out, unit);
                f(out, x);
                f(out, y);
                out.push(attack as u8);
            }
            Attack { unit, id } => {
                n(out, unit);
                n(out, id);
            }
            Cast { slot, x, y } | UseSlot { slot, x, y } | UseItem { slot, x, y } => {
                n(out, slot);
                f(out, x);
                f(out, y);
            }
            Chat { call, x, y } => {
                n(out, call);
                f(out, x);
                f(out, y);
            }
            Plant { x, y } | Teleport { x, y } | Ping { x, y } => {
                f(out, x);
                f(out, y);
            }
            Learn { slot: v }
            | Buy { item: v }
            | Sell { item: v }
            | SellStash { item: v }
            | SellBackpack { item: v }
            | Goal { item: v }
            | PickUp { id: v }
            | UnitStop { unit: v }
            | UnitHold { unit: v }
            | UnitSpecial { unit: v } => n(out, v),
            MoveItem {
                from_zone,
                from_idx,
                to_zone,
                to_idx,
            } => {
                for v in [from_zone, from_idx, to_zone, to_idx] {
                    n(out, v);
                }
            }
            AutoBuy { on } => out.push(on as u8),
            Talent { tier, side } => {
                n(out, tier);
                n(out, side);
            }
            UnitAttack { unit, target, id } => {
                n(out, unit);
                n(out, target);
                n(out, id);
            }
            Stop | Hold | Home | Deliver | Recall | Buyback | Pearl | Fortify | Leave | Join => {}
        }
    }

    /// The command's bytes (`encode`).
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(16);
        self.encode(&mut out);
        out
    }

    /// One command read from the front of `b`: the command and the bytes it took.
    /// `None` for an unknown kind, a bad flag or too few bytes.
    pub fn decode(b: &[u8]) -> Option<(Command, usize)> {
        let mut w = Wire { b, at: 0 };
        let c = Self::read(&mut w)?;
        Some((c, w.at))
    }

    fn read(w: &mut Wire) -> Option<Command> {
        use Command::*;
        Some(match w.u8()? {
            cmd::GROUND => Ground {
                x: w.f32()?,
                y: w.f32()?,
                attack: w.flag()?,
            },
            cmd::ATTACK => Attack {
                unit: w.i32()?,
                id: w.i32()?,
            },
            cmd::STOP => Stop,
            cmd::HOLD => Hold,
            cmd::HOME => Home,
            cmd::CAST => Cast {
                slot: w.i32()?,
                x: w.f32()?,
                y: w.f32()?,
            },
            cmd::USE_SLOT => UseSlot {
                slot: w.i32()?,
                x: w.f32()?,
                y: w.f32()?,
            },
            cmd::USE_ITEM => UseItem {
                slot: w.i32()?,
                x: w.f32()?,
                y: w.f32()?,
            },
            cmd::PLANT => Plant {
                x: w.f32()?,
                y: w.f32()?,
            },
            cmd::TELEPORT => Teleport {
                x: w.f32()?,
                y: w.f32()?,
            },
            cmd::PING => Ping {
                x: w.f32()?,
                y: w.f32()?,
            },
            cmd::CHAT => Chat {
                call: w.i32()?,
                x: w.f32()?,
                y: w.f32()?,
            },
            cmd::LEARN => Learn { slot: w.i32()? },
            cmd::BUY => Buy { item: w.i32()? },
            cmd::SELL => Sell { item: w.i32()? },
            cmd::SELL_STASH => SellStash { item: w.i32()? },
            cmd::SELL_BACKPACK => SellBackpack { item: w.i32()? },
            cmd::MOVE_ITEM => MoveItem {
                from_zone: w.i32()?,
                from_idx: w.i32()?,
                to_zone: w.i32()?,
                to_idx: w.i32()?,
            },
            cmd::GOAL => Goal { item: w.i32()? },
            cmd::AUTO_BUY => AutoBuy { on: w.flag()? },
            cmd::DELIVER => Deliver,
            cmd::RECALL => Recall,
            cmd::BUYBACK => Buyback,
            cmd::PEARL => Pearl,
            cmd::PICK_UP => PickUp { id: w.i32()? },
            cmd::TALENT => Talent {
                tier: w.i32()?,
                side: w.i32()?,
            },
            cmd::UNIT_GROUND => UnitGround {
                unit: w.i32()?,
                x: w.f32()?,
                y: w.f32()?,
                attack: w.flag()?,
            },
            cmd::UNIT_ATTACK => UnitAttack {
                unit: w.i32()?,
                target: w.i32()?,
                id: w.i32()?,
            },
            cmd::UNIT_STOP => UnitStop { unit: w.i32()? },
            cmd::UNIT_HOLD => UnitHold { unit: w.i32()? },
            cmd::UNIT_SPECIAL => UnitSpecial { unit: w.i32()? },
            cmd::FORTIFY => Fortify,
            cmd::LEAVE => Leave,
            cmd::JOIN => Join,
            _ => return None,
        })
    }

    /// Whether the client collects this command's cues and new effects as soon as it
    /// is applied (between ticks), so a cast's visual shows on the click's frame: the
    /// orders the bridge has always harvested at once.
    pub fn harvests(&self) -> bool {
        use Command::*;
        matches!(
            self,
            Cast { .. }
                | UseSlot { .. }
                | UseItem { .. }
                | Ping { .. }
                | Chat { .. }
                | Pearl
                | UnitSpecial { .. }
                | Fortify
        )
    }
}

/// One order as a turn carries it: the hero slot that gave it, that player's own
/// running number for it (so its client can match the outcome to the click), and
/// the command.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Issued {
    pub seat: u8,
    pub seq: u16,
    pub cmd: Command,
}

/// Every order applied just before sim tick `tick` (ticks count from 1), in order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Turn {
    pub tick: u32,
    pub orders: Vec<Issued>,
}

impl Turn {
    /// The turn's bytes: tick (u32), order count (u16), then per order its seat
    /// (u8), number (u16) and command.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(6 + self.orders.len() * 16);
        out.extend_from_slice(&self.tick.to_le_bytes());
        out.extend_from_slice(&(self.orders.len().min(u16::MAX as usize) as u16).to_le_bytes());
        for o in self.orders.iter().take(u16::MAX as usize) {
            out.push(o.seat);
            out.extend_from_slice(&o.seq.to_le_bytes());
            o.cmd.encode(&mut out);
        }
        out
    }

    /// A turn from its bytes; `None` if they are cut short, carry a bad command or
    /// run on past the last order.
    pub fn decode(b: &[u8]) -> Option<Turn> {
        let mut w = Wire { b, at: 0 };
        let tick = w.u32()?;
        let n = w.u16()?;
        let mut orders = Vec::with_capacity(n as usize);
        for _ in 0..n {
            let seat = w.u8()?;
            let seq = w.u16()?;
            let cmd = Command::read(&mut w)?;
            orders.push(Issued { seat, seq, cmd });
        }
        (w.at == b.len()).then_some(Turn { tick, orders })
    }
}

/// A full lineup from the heroes the humans picked (`fixed[seat]`): every other
/// seat gets a hero no one else plays, dealt in a seeded random order (the same
/// shuffle that deals a single-player match). A repeated pick keeps its first seat;
/// the later one is dealt a hero like a bot's.
pub fn deal_lineup(seed: u64, fixed: [Option<usize>; 10]) -> [usize; 10] {
    let n = HEROES.len();
    let mut taken = vec![false; n];
    let mut picks = [usize::MAX; 10];
    for (k, f) in fixed.iter().enumerate() {
        if let Some(h) = f.map(|h| h % n) {
            if !taken[h] {
                taken[h] = true;
                picks[k] = h;
            }
        }
    }
    let mut state = seed;
    let mut next = || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let mut rest: Vec<usize> = (0..n).filter(|&h| !taken[h]).collect();
    for k in (1..rest.len()).rev() {
        let j = (next() % (k as u64 + 1)) as usize;
        rest.swap(k, j);
    }
    let mut deal = rest.into_iter();
    for p in picks.iter_mut().filter(|p| **p == usize::MAX) {
        *p = deal.next().unwrap_or(0);
    }
    picks
}

/// FNV-1a, 64 bits: a cheap, stable fold for `Game::state_hash`.
struct Fnv(u64);

impl Fnv {
    fn bytes(&mut self, b: &[u8]) {
        for &x in b {
            self.0 ^= x as u64;
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3);
        }
    }
    fn u64(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }
    /// A float by value: both zeros fold alike, and every NaN alike (platforms
    /// disagree on a zero's sign out of `min`, and on a NaN's bits; neither is play).
    fn f32(&mut self, v: f32) {
        let bits = if v.is_nan() {
            0x7FC0_0000
        } else {
            (v + 0.).to_bits()
        };
        self.bytes(&bits.to_le_bytes());
    }
}

impl Game {
    /// Apply one player order for hero slot `seat`, exactly as the bridge's order
    /// calls do (clamped points, the sight refresh some orders take first). Online,
    /// every peer applies the same orders at the same tick through this.
    pub fn apply_command(&mut self, seat: usize, c: &Command) -> Outcome {
        use Command::*;
        let i = seat.min(9);
        let pt = |x: f32, y: f32| vec2(x, y).clamp(Vec2::ZERO, Vec2::splat(SIZE));
        let item = |k: i32| k.clamp(0, SHOP.len() as i32 - 1) as usize;
        match *c {
            Ground { x, y, attack } => {
                if !self.alive(i) {
                    return Outcome::Ground(None);
                }
                self.order_ground_by(i, pt(x, y), attack);
                Outcome::Ground(Some(match self.inner.ex[i].order {
                    Order::Move(p) | Order::AttackMove(p) => p,
                    _ => vec2(x, y),
                }))
            }
            Attack { unit, id } => Outcome::Code(self.attack_unit_by(i, unit, id)),
            Stop => {
                self.stop_by(i);
                Outcome::Done
            }
            Hold => {
                self.hold_by(i);
                Outcome::Done
            }
            Home => {
                self.walk_home_by(i);
                Outcome::Done
            }
            Cast { slot, x, y } => {
                Outcome::Flag(self.cast_order_by(i, slot.clamp(0, 3) as usize, vec2(x, y)))
            }
            UseSlot { slot, x, y } => {
                let p = pt(x, y);
                self.update_sight();
                Outcome::Flag(self.use_slot_by(i, slot.clamp(0, MAX_ITEMS as i32 - 1) as usize, p))
            }
            UseItem { slot, x, y } => {
                let p = pt(x, y);
                self.update_sight();
                Outcome::Flag(self.use_item_by(i, slot.clamp(0, ACTIVES as i32 - 1) as usize, p))
            }
            Plant { x, y } => Outcome::Flag(self.plant_by(i, pt(x, y))),
            Teleport { x, y } => {
                let p = pt(x, y);
                self.update_sight();
                Outcome::Flag(self.teleport_by(i, p))
            }
            Ping { x, y } => {
                let p = pt(x, y);
                self.update_sight();
                Outcome::Code(self.ping_by(i, p, true).map_or(-1, |k| k.index() as i64))
            }
            Chat { call, x, y } => {
                let Some(directive) = (call >= 0)
                    .then(|| ChatCall::from_index(call as usize))
                    .flatten()
                else {
                    return Outcome::Code(-1);
                };
                let p = pt(x, y);
                self.update_sight();
                Outcome::Code(self.chat_wheel_by(i, directive, p).map_or(-1, |n| n as i64))
            }
            Learn { slot } => Outcome::Flag(self.learn_by(i, slot.clamp(0, 3) as usize)),
            Buy { item: k } => Outcome::Flag(self.buy_by(i, item(k))),
            Sell { item: k } => Outcome::Flag(self.sell_by(i, item(k))),
            SellStash { item: k } => Outcome::Flag(self.sell_stash_by(i, item(k))),
            SellBackpack { item: k } => Outcome::Flag(self.sell_backpack_by(i, item(k))),
            MoveItem {
                from_zone,
                from_idx,
                to_zone,
                to_idx,
            } => {
                let at = [from_zone, from_idx, to_zone, to_idx];
                Outcome::Flag(
                    at.iter().all(|&v| v >= 0)
                        && self.move_item_slot_by(
                            i,
                            from_zone as usize,
                            from_idx as usize,
                            to_zone as usize,
                            to_idx as usize,
                        ),
                )
            }
            Goal { item: k } => {
                let goal = (k >= 0).then(|| (k as usize).min(SHOP.len() - 1));
                Outcome::Flag(self.set_goal_for(i, goal))
            }
            AutoBuy { on } => {
                self.set_auto_buy_by(i, on);
                Outcome::Done
            }
            Deliver => Outcome::Delivery(self.courier_delivery_by(i)),
            Recall => Outcome::Flag(self.courier_return_by(i)),
            Buyback => Outcome::Flag(self.buyback_by(i)),
            Pearl => Outcome::Flag(self.use_pearl_by(i)),
            PickUp { id } => Outcome::Flag(self.pick_up_by(i, id)),
            Talent { tier, side } => Outcome::Flag(
                tier >= 0 && side >= 0 && self.pick_talent_by(i, tier as usize, side as usize),
            ),
            UnitGround { unit, x, y, attack } => Outcome::Flag(
                unit >= 0 && self.order_unit_ground_by(i, unit as usize, pt(x, y), attack),
            ),
            UnitAttack { unit, target, id } => Outcome::Flag(
                unit >= 0
                    && target >= 0
                    && id >= 0
                    && self.order_unit_attack_by(i, unit as usize, target as usize, id as usize),
            ),
            UnitStop { unit } => {
                Outcome::Flag(unit >= 0 && self.order_unit_stop_by(i, unit as usize))
            }
            UnitHold { unit } => {
                Outcome::Flag(unit >= 0 && self.order_unit_hold_by(i, unit as usize))
            }
            UnitSpecial { unit } => {
                Outcome::Flag(unit >= 0 && self.unit_special_by(i, unit as usize))
            }
            Fortify => {
                let team = self.units[i].team;
                Outcome::Flag(self.fortify_by(team))
            }
            Leave => {
                // a seat already the bots' stays as it is (no bot's timer is reset)
                if self.inner.human_mask & (1 << i) != 0 {
                    self.set_human_mask(self.inner.human_mask & !(1 << i));
                }
                Outcome::Done
            }
            Join => {
                self.set_human_mask(self.inner.human_mask | 1 << i);
                Outcome::Done
            }
        }
    }

    /// Apply every order of `turn` in order (the tick is the caller's to check).
    pub fn apply_turn(&mut self, turn: &Turn) -> Vec<Outcome> {
        turn.orders
            .iter()
            .map(|o| self.apply_command(o.seat as usize, &o.cmd))
            .collect()
    }

    /// Hero `me` attacks unit `t` the client picked on screen, by its sim id `id`:
    /// 0 when ordered; 1 for a protected enemy structure (nothing ordered); 2 when
    /// `t` is no longer that unit, is dead or hidden, or is an ally `me` can't deny.
    fn attack_unit_by(&mut self, me: usize, t: i32, id: i32) -> i64 {
        let Some(u) = self.units.get(t.max(0) as usize) else {
            return 2;
        };
        let t = t.max(0) as usize;
        let team = self.units[me].team;
        if self.units[me].hp <= 0.
            || t == me
            || u.id as i64 != id as i64
            || u.hp <= 0.
            || self.hidden(t, team)
        {
            return 2;
        }
        let enemy = u.team != team;
        if enemy && self.invulnerable(t) {
            return 1;
        }
        if !enemy && !self.deniable(me, t) {
            return 2;
        }
        // the ordinary order at the unit's feet (drops a cast point, ends a channel),
        // then the attack pinned to the picked unit
        let p = u.pos;
        self.order_by(me, p, false);
        self.inner.ex[me].order = Order::Attack(t, self.units[t].id);
        self.inner.ex[me].target = None;
        0
    }

    /// Hero `me` walks to ground item `id` (a Tide Ember or Deep Pearl it can see)
    /// and picks it up.
    fn pick_up_by(&mut self, me: usize, id: i32) -> bool {
        let id = id.max(0) as usize;
        let Some(d) = self.inner.drops.iter().find(|d| d.id == id).copied() else {
            return false;
        };
        if self.units[me].hp <= 0. || !self.sees(self.units[me].team, d.pos) {
            return false;
        }
        // the ordinary order at the item (drops a cast point, ends a channel), then
        // the walk pinned to the item
        let p = vec2(d.pos.x, d.pos.y).clamp(Vec2::ZERO, Vec2::splat(SIZE));
        self.order_by(me, p, false);
        self.inner.ex[me].order = Order::Pick(id);
        true
    }

    /// A fingerprint of everything the match's outcome depends on: the clock, the
    /// RNG, the score and every unit's place, health, mana, gold, level, cooldowns
    /// and items, each hero's order, stash and goal, and who plays which seat. Two
    /// peers that applied the same turns to the same match agree on it to the bit;
    /// one stray order or a float that rounds differently shows within a second or
    /// so. Presentation-only state (cues, effects, the death recap) stays out.
    pub fn state_hash(&self) -> u64 {
        let mut h = Fnv(0xCBF2_9CE4_8422_2325);
        h.f32(self.time);
        h.u64(self.winner.map_or(u64::MAX, |w| w as u64));
        h.u64(self.score[0] as u64);
        h.u64(self.score[1] as u64);
        h.u64(self.inner.rng);
        h.u64(self.inner.next_id as u64);
        h.u64(self.inner.wave as u64);
        h.u64(self.inner.human_mask as u64);
        h.u64(self.units.len() as u64);
        for (k, u) in self.units.iter().enumerate() {
            let (kind, sub) = match u.kind {
                Kind::Hero(n) => (0u64, n as u64),
                Kind::Melee => (1, 0),
                Kind::Ranged => (2, 0),
                Kind::Tower => (3, 0),
                Kind::Core => (4, 0),
                Kind::Ward => (5, 0),
                Kind::Neutral(n) => (6, n as u64),
                Kind::Boss => (7, 0),
                Kind::Courier => (8, 0),
            };
            h.u64(u.id as u64);
            h.u64(kind << 32 | sub << 8 | u.team as u64);
            h.f32(u.pos.x);
            h.f32(u.pos.y);
            h.f32(u.hp);
            h.f32(u.mana);
            h.u64(u.gold as u64);
            h.u64(u.level as u64);
            if k < 10 {
                h.f32(u.respawn);
                for c in u.cd {
                    h.f32(c);
                }
                for &n in &u.items {
                    h.u64(n as u64);
                }
                let e = &self.inner.ex[k];
                let order = match e.order {
                    Order::Idle => 0u64,
                    Order::Move(_) => 1,
                    Order::Attack(t, _) => 2 | (t as u64) << 8,
                    Order::AttackMove(_) => 3,
                    Order::Hold => 4,
                    Order::HoldPosition => 5,
                    Order::Cast { slot, .. } => 6 | (slot as u64) << 8,
                    Order::Plant(_) => 7,
                    Order::Pick(id) => 8 | (id as u64) << 8,
                };
                h.u64(order);
                h.u64(e.ranks.iter().fold(0, |a, &r| a << 4 | r as u64));
                let p = &self.inner.purse[k];
                for &n in &p.stash {
                    h.u64(n as u64);
                }
                h.u64(p.goal.map_or(u64::MAX, |g| g as u64));
                h.u64(p.auto_buy as u64);
            }
        }
        h.u64(self.inner.drops.len() as u64);
        h.u64(self.inner.missiles.len() as u64);
        h.u64(self.inner.zones.len() as u64);
        h.u64(self.inner.projectiles.len() as u64);
        h.0
    }
}

#[cfg(test)]
mod lockstep_tests {
    use super::*;

    const TICK: f32 = 1. / 30.;

    fn same_bits(a: &Command, b: &Command) -> bool {
        a.to_bytes() == b.to_bytes() && a.kind() == b.kind()
    }

    /// One command of every kind, with edge values: signs, extremes, -0.0, tiny and
    /// huge floats.
    fn every_kind() -> Vec<Command> {
        use Command::*;
        vec![
            Ground {
                x: 1234.567,
                y: -0.0,
                attack: true,
            },
            Ground {
                x: f32::MIN_POSITIVE,
                y: 4800.,
                attack: false,
            },
            Attack {
                unit: 317,
                id: i32::MAX,
            },
            Attack { unit: -1, id: -1 },
            Stop,
            Hold,
            Home,
            Cast {
                slot: 3,
                x: 2400.25,
                y: 1.0e-30,
            },
            UseSlot {
                slot: 5,
                x: 3.5,
                y: 4799.999,
            },
            UseItem {
                slot: 7,
                x: -12.,
                y: 1e9,
            },
            Plant { x: 100., y: 200. },
            Teleport { x: 4480., y: 320. },
            Ping { x: 0.1, y: 0.2 },
            Chat {
                call: 11,
                x: 2000.,
                y: 2500.,
            },
            Chat {
                call: -7,
                x: 0.,
                y: 0.,
            },
            Learn { slot: 2 },
            Buy { item: 53 },
            Sell { item: 0 },
            SellStash { item: 12 },
            SellBackpack { item: 41 },
            MoveItem {
                from_zone: 1,
                from_idx: 2,
                to_zone: 0,
                to_idx: -5,
            },
            Goal { item: -1 },
            Goal { item: 30 },
            AutoBuy { on: true },
            AutoBuy { on: false },
            Deliver,
            Recall,
            Buyback,
            Pearl,
            PickUp { id: 9 },
            Talent { tier: 3, side: 1 },
            UnitGround {
                unit: 260,
                x: 1500.5,
                y: 1600.75,
                attack: true,
            },
            UnitAttack {
                unit: 261,
                target: 7,
                id: 1_000_000,
            },
            UnitStop { unit: 262 },
            UnitHold { unit: i32::MIN },
            UnitSpecial { unit: 263 },
            Fortify,
            Leave,
            Join,
        ]
    }

    #[test]
    fn commands_and_turns_round_trip_exactly() {
        let all = every_kind();
        // every kind is covered
        let mut kinds: Vec<u8> = all.iter().map(Command::kind).collect();
        kinds.sort();
        kinds.dedup();
        assert_eq!(kinds, (1..cmd::END).collect::<Vec<u8>>());
        for c in &all {
            let b = c.to_bytes();
            let (d, used) = Command::decode(&b).expect("decodes");
            assert_eq!(used, b.len(), "{c:?} left bytes over");
            assert!(same_bits(c, &d), "{c:?} came back as {d:?}");
            // the client's argument list builds the same command
            let args: Vec<f64> = match *c {
                Command::Ground { x, y, attack } => vec![x as f64, y as f64, attack as u8 as f64],
                Command::Attack { unit, id } => vec![unit as f64, id as f64],
                Command::Cast { slot, x, y }
                | Command::UseSlot { slot, x, y }
                | Command::UseItem { slot, x, y } => vec![slot as f64, x as f64, y as f64],
                Command::Chat { call, x, y } => vec![call as f64, x as f64, y as f64],
                Command::Plant { x, y } | Command::Teleport { x, y } | Command::Ping { x, y } => {
                    vec![x as f64, y as f64]
                }
                Command::Learn { slot: v }
                | Command::Buy { item: v }
                | Command::Sell { item: v }
                | Command::SellStash { item: v }
                | Command::SellBackpack { item: v }
                | Command::Goal { item: v }
                | Command::PickUp { id: v }
                | Command::UnitStop { unit: v }
                | Command::UnitHold { unit: v }
                | Command::UnitSpecial { unit: v } => vec![v as f64],
                Command::AutoBuy { on } => vec![on as u8 as f64],
                Command::Talent { tier, side } => vec![tier as f64, side as f64],
                Command::UnitGround { unit, x, y, attack } => {
                    vec![unit as f64, x as f64, y as f64, attack as u8 as f64]
                }
                Command::UnitAttack { unit, target, id } => {
                    vec![unit as f64, target as f64, id as f64]
                }
                Command::MoveItem {
                    from_zone,
                    from_idx,
                    to_zone,
                    to_idx,
                } => vec![
                    from_zone as f64,
                    from_idx as f64,
                    to_zone as f64,
                    to_idx as f64,
                ],
                _ => vec![],
            };
            let built = Command::from_args(c.kind(), &args).expect("builds");
            assert!(same_bits(c, &built), "{c:?} from args became {built:?}");
        }
        // a click's f64 rounds once, to the f32 the sim would have taken anyway
        let x = 1234.5678901234_f64;
        let Some(Command::Plant { x: fx, .. }) = Command::from_args(cmd::PLANT, &[x, 0.]) else {
            panic!("plant")
        };
        assert_eq!(fx.to_bits(), (x as f32).to_bits());
        assert!(
            Command::from_args(cmd::CAST, &[1., 2.]).is_none(),
            "too few arguments"
        );
        assert!(
            Command::from_args(0, &[]).is_none() && Command::from_args(cmd::END, &[]).is_none()
        );
        // a turn of every kind, from several seats
        let turn = Turn {
            tick: 123_456,
            orders: all
                .iter()
                .enumerate()
                .map(|(k, &cmd)| Issued {
                    seat: (k % 10) as u8,
                    seq: (k * 977) as u16,
                    cmd,
                })
                .collect(),
        };
        let bytes = turn.encode();
        let back = Turn::decode(&bytes).expect("turn decodes");
        assert_eq!(back.tick, turn.tick);
        assert_eq!(back.orders.len(), turn.orders.len());
        for (a, b) in turn.orders.iter().zip(&back.orders) {
            assert_eq!((a.seat, a.seq), (b.seat, b.seq));
            assert!(same_bits(&a.cmd, &b.cmd));
        }
        assert_eq!(back.encode(), bytes, "re-encoding is byte-identical");
        // an empty turn is six bytes
        assert_eq!(
            Turn {
                tick: 7,
                orders: vec![]
            }
            .encode()
            .len(),
            6
        );
        // cut short, run on, or a bad kind or flag: refused
        for cut in 0..bytes.len() {
            assert!(Turn::decode(&bytes[..cut]).is_none(), "cut at {cut}");
        }
        let mut long = bytes.clone();
        long.push(0);
        assert!(Turn::decode(&long).is_none());
        assert!(Command::decode(&[0]).is_none() && Command::decode(&[cmd::END]).is_none());
        assert!(
            Command::decode(&[cmd::AUTO_BUY, 2]).is_none(),
            "a flag is 0 or 1"
        );
    }

    #[test]
    fn item_drags_and_backpack_sales_run_as_commands() {
        // the HUD's item drags and backpack sales are orders like any other: as
        // commands (peer a) they do what the sim's calls do (peer b), and the two
        // peers stay identical
        let (mut a, mut b) = (online_match(99), online_match(99));
        for g in [&mut a, &mut b] {
            for _ in 0..30 {
                g.step(TICK);
            }
            g.units[0].gold = 5000;
        }
        assert!(a.can_shop(0), "seat 0 starts by its fountain's shop");
        let mut bought = vec![];
        for k in 0..ITEM_KINDS {
            if bought.len() == 2 {
                break;
            }
            if !Game::sellable(k) || !ITEMS[k].parts.is_empty() || stacks(k) {
                continue;
            }
            let buy = Command::Buy { item: k as i32 };
            if a.apply_command(0, &buy) == Outcome::Flag(true) {
                assert_eq!(b.apply_command(0, &buy), Outcome::Flag(true));
                if a.item_slots(0).contains(&Some(k)) {
                    bought.push(k);
                }
            }
        }
        assert_eq!(bought.len(), 2, "two items bought at the fountain");
        let at = |g: &Game, k: usize| g.item_slots(0).iter().position(|&s| s == Some(k));
        let (s0, s1) = (at(&a, bought[0]).unwrap(), at(&a, bought[1]).unwrap());
        // swap the two active slots
        let swap = Command::MoveItem {
            from_zone: 0,
            from_idx: s0 as i32,
            to_zone: 0,
            to_idx: s1 as i32,
        };
        assert_eq!(a.apply_command(0, &swap), Outcome::Flag(true));
        assert!(b.move_item_slot_by(0, 0, s0, 0, s1));
        assert_eq!(at(&a, bought[0]), Some(s1));
        assert_eq!(a.item_slots(0), b.item_slots(0));
        // the first one into the backpack, then sold from there
        let stow = Command::MoveItem {
            from_zone: 0,
            from_idx: s1 as i32,
            to_zone: 1,
            to_idx: 0,
        };
        assert_eq!(a.apply_command(0, &stow), Outcome::Flag(true));
        assert!(b.move_item_slot_by(0, 0, s1, 1, 0));
        assert_eq!(a.backpack_slots(0)[0], Some(bought[0]));
        let gold = a.units[0].gold;
        let sell = Command::SellBackpack {
            item: bought[0] as i32,
        };
        assert_eq!(a.apply_command(0, &sell), Outcome::Flag(true));
        assert!(b.sell_backpack_by(0, bought[0]));
        assert!(a.units[0].gold > gold, "the sale paid");
        assert_eq!(a.backpack_slots(0), b.backpack_slots(0));
        assert_eq!(a.backpack_slots(0)[0], None);
        // refused: a negative slot, a zone that doesn't exist, a sale from an empty backpack
        for c in [
            Command::MoveItem {
                from_zone: 0,
                from_idx: -1,
                to_zone: 1,
                to_idx: 0,
            },
            Command::MoveItem {
                from_zone: 0,
                from_idx: 0,
                to_zone: 7,
                to_idx: 0,
            },
            sell,
        ] {
            assert_eq!(a.apply_command(0, &c), Outcome::Flag(false), "{c:?}");
        }
        for _ in 0..90 {
            a.step(TICK);
            b.step(TICK);
        }
        assert_eq!(a.state_hash(), b.state_hash());
    }

    #[test]
    fn dealt_lineups_keep_the_humans_picks_and_never_repeat() {
        for seed in 0..60u64 {
            let mut fixed = [None; 10];
            fixed[0] = Some(14);
            fixed[5] = Some(3);
            fixed[7] = Some(14); // a repeat: dealt like a bot's seat
            let l = deal_lineup(seed, fixed);
            assert_eq!((l[0], l[5]), (14, 3));
            let mut s = l.to_vec();
            s.sort();
            s.dedup();
            assert_eq!(s.len(), 10, "seed {seed}: {l:?}");
            assert!(l.iter().all(|&h| h < HEROES.len()));
            assert_eq!(
                l,
                deal_lineup(seed, fixed),
                "the same seed deals the same lineup"
            );
        }
        assert_ne!(deal_lineup(1, [None; 10]), deal_lineup(2, [None; 10]));
    }

    /// A clumsy scripted player for hero slot `seat`, deciding from `g` (its own
    /// peer's copy of the match) every two seconds: learn, shop at home, attack-move
    /// toward the enemy base or the nearest enemy hero, cast at it, now and then
    /// stop, hold, ping, use an item, call the courier or buy back.
    fn script(g: &Game, seat: usize, tick: u32, seq: &mut u16, out: &mut Vec<Issued>) {
        let phase = (tick as usize + seat * 7) % 60;
        if phase != 0 {
            return;
        }
        let beat = tick as usize / 60;
        let mut push = |cmd: Command| {
            *seq = seq.wrapping_add(1);
            out.push(Issued {
                seat: seat as u8,
                seq: *seq,
                cmd,
            });
        };
        let me = &g.units[seat];
        if me.hp <= 0. {
            if beat % 5 == 0 {
                push(Command::Buyback);
            }
            return;
        }
        let foe_team = 1 - me.team;
        push(Command::Learn {
            slot: (beat % 4) as i32,
        });
        if g.can_shop(seat) {
            let build =
                crate::items::BUILDS[g.hero_of(seat).unwrap_or(0) % crate::items::BUILDS.len()];
            for &k in build.iter().take(4) {
                push(Command::Buy { item: k as i32 });
            }
        }
        let foe = (foe_team * 5..foe_team * 5 + 5)
            .filter(|&j| g.alive(j) && !g.hidden(j, me.team))
            .min_by(|&a, &b| {
                me.pos
                    .distance(g.units[a].pos)
                    .total_cmp(&me.pos.distance(g.units[b].pos))
            });
        match (beat % 9, foe) {
            (3, _) => push(Command::Stop),
            (5, _) => push(Command::Ping {
                x: me.pos.x + 300.,
                y: me.pos.y - 300.,
            }),
            (7, _) => push(Command::UseSlot {
                slot: (beat % 6) as i32,
                x: me.pos.x,
                y: me.pos.y,
            }),
            (8, _) => push(Command::Deliver),
            (_, Some(j)) if me.pos.distance(g.units[j].pos) < 900. => {
                let p = g.units[j].pos;
                push(Command::Cast {
                    slot: (beat % 4) as i32,
                    x: p.x,
                    y: p.y,
                });
                push(Command::Attack {
                    unit: j as i32,
                    id: g.units[j].id as i32,
                });
            }
            _ => {
                let to = BASES[foe_team];
                push(Command::Ground {
                    x: to.x,
                    y: to.y,
                    attack: true,
                });
            }
        }
        if beat % 13 == 6 {
            push(Command::Hold);
        }
    }

    /// The bytes a host would send for tick `tick` of a match between scripted
    /// players on `seats`, deciding from `g`.
    fn turn_bytes(g: &Game, seats: &[usize], tick: u32, seqs: &mut [u16; 10]) -> Vec<u8> {
        let mut orders = vec![];
        for &s in seats {
            script(g, s, tick, &mut seqs[s], &mut orders);
        }
        Turn { tick, orders }.encode()
    }

    fn online_match(seed: u64) -> Game {
        let mut g = Game::with_seed(0, seed);
        g.set_roster(
            deal_lineup(seed, {
                let mut f = [None; 10];
                f[0] = Some(14);
                f[5] = Some(4);
                f
            }),
            1 | 1 << 5,
            false,
            seed,
        );
        g
    }

    #[test]
    fn the_same_command_stream_keeps_two_peers_hash_identical() {
        // two peers of one online match (humans in seats 0 and 5, bots elsewhere),
        // each fed every tick's turn as bytes, decoded on arrival: they agree on the
        // state hash every second to the end of the match
        let seed = 4242;
        let (mut a, mut b) = (online_match(seed), online_match(seed));
        assert_eq!(a.state_hash(), b.state_hash());
        let mut seqs = [0u16; 10];
        let (mut casts, mut buys, mut orders) = (0, 0, 0);
        let mut tick = 0u32;
        while a.winner.is_none() && a.time < 3600. {
            tick += 1;
            let bytes = turn_bytes(&a, &[0, 5], tick, &mut seqs);
            let ta = Turn::decode(&bytes).expect("turn");
            let tb = Turn::decode(&bytes).expect("turn");
            assert_eq!(ta.tick, tick);
            let ra = a.apply_turn(&ta);
            let rb = b.apply_turn(&tb);
            assert_eq!(ra, rb, "tick {tick}: the peers' orders went differently");
            for (o, r) in ta.orders.iter().zip(&ra) {
                orders += 1;
                match (o.cmd, r) {
                    (Command::Cast { .. }, Outcome::Flag(true)) => casts += 1,
                    (Command::Buy { .. }, Outcome::Flag(true)) => buys += 1,
                    _ => {}
                }
            }
            a.step(TICK);
            b.step(TICK);
            if tick % 30 == 0 {
                assert_eq!(
                    a.state_hash(),
                    b.state_hash(),
                    "desync at tick {tick} ({:.1} s)",
                    a.time
                );
            }
        }
        assert_eq!(a.state_hash(), b.state_hash());
        assert_eq!((a.winner, a.score), (b.winner, b.score));
        assert!(a.winner.is_some(), "the match ended ({:.0} s)", a.time);
        assert!(
            orders > 1000 && casts > 20 && buys > 5,
            "the players did things: {orders} orders, {casts} casts, {buys} buys"
        );
        // and the hash notices one order more: a peer that got one extra order at
        // 2:00 (seat 5 sent far off, or its auto-buy flipped while it is dead)
        // drifts from the other within a few seconds
        let mut c = online_match(seed);
        let mut d = online_match(seed);
        let mut seqs_c = [0u16; 10];
        let mut seqs_d = [0u16; 10];
        let mut apart = None;
        for tick in 1..=30 * 150u32 {
            let tc = Turn::decode(&turn_bytes(&c, &[0, 5], tick, &mut seqs_c)).unwrap();
            let mut td = Turn::decode(&turn_bytes(&d, &[0, 5], tick, &mut seqs_d)).unwrap();
            if tick == 30 * 120 {
                let cmd = if d.alive(5) {
                    Command::Ground {
                        x: 100.,
                        y: 100.,
                        attack: false,
                    }
                } else {
                    Command::AutoBuy {
                        on: !d.inner.purse[5].auto_buy,
                    }
                };
                td.orders.push(Issued {
                    seat: 5,
                    seq: 0,
                    cmd,
                });
            }
            c.apply_turn(&tc);
            d.apply_turn(&td);
            c.step(TICK);
            d.step(TICK);
            if c.state_hash() != d.state_hash() {
                apart = Some(tick);
                break;
            }
        }
        let apart = apart.expect("one stray order never showed in the hash");
        assert!(
            (30 * 120..30 * 125).contains(&apart),
            "the extra order showed at tick {apart}"
        );
    }

    /// The state hash at points of a fixed online match (seed 20261216, scripted
    /// humans in seats 0 and 5, bots elsewhere), as this repo's sim computes it. Every
    /// platform must compute exactly these: a Mac host and a Windows guest step the
    /// same match only if their sims agree to the bit. The window runs to 30:00, into
    /// the late game: by then both teams have Fortified and bots carry aura items.
    const GOLDEN: [(u32, u64); 8] = [
        (900, 0x3AC9EB8DE9CFD6E8),
        (1800, 0x42383A878C77143E),
        (5400, 0x69257BD6F6BC7E76),
        (9000, 0x838F973C6A76C83D),
        (18000, 0x4C4303CDB6708737),
        (27000, 0x41BBD3C50700AD08),
        (36000, 0x653380ABB0EEC5F8),
        (40500, 0xDF1E4DE8D72A4D3F),
    ];

    #[test]
    fn ten_players_stay_identical_through_drops_and_returns() {
        // every seat a player's, on three peers; three drop in one turn, come back
        // one after the other, and one more leaves for good
        let seed = 1010;
        let lineup = deal_lineup(seed, std::array::from_fn(|k| Some(k + 3)));
        let mut peers: Vec<Game> = (0..3)
            .map(|_| {
                let mut g = Game::with_seed(0, seed);
                g.set_roster(lineup, 0x3FF, false, seed);
                g
            })
            .collect();
        assert!((0..10).all(|i| peers[0].is_human(i)));
        let all: [usize; 10] = std::array::from_fn(|i| i);
        let mut seqs = [0u16; 10];
        let mut gone: Vec<usize> = vec![];
        let mut orders = 0;
        for tick in 1..=30 * 600u32 {
            let on: Vec<usize> = all.iter().copied().filter(|i| !gone.contains(i)).collect();
            let mut turn = Turn::decode(&turn_bytes(&peers[0], &on, tick, &mut seqs)).unwrap();
            let mut seat = |seat: usize, cmd: Command| {
                turn.orders.push(Issued {
                    seat: seat as u8,
                    seq: 0,
                    cmd,
                })
            };
            match tick {
                3000 => {
                    for s in [1, 4, 8] {
                        seat(s, Command::Leave);
                        gone.push(s);
                    }
                }
                4200 | 4230 | 4231 => {
                    let s = gone.remove(0);
                    seat(s, Command::Join);
                }
                9000 => {
                    seat(0, Command::Leave);
                    gone.push(0);
                }
                _ => {}
            }
            orders += turn.orders.len();
            let bytes = turn.encode();
            for g in &mut peers {
                g.apply_turn(&Turn::decode(&bytes).unwrap());
                g.step(TICK);
            }
            if tick % 30 == 0 {
                let h = peers[0].state_hash();
                assert!(
                    peers.iter().all(|g| g.state_hash() == h),
                    "peers apart at tick {tick}"
                );
            }
            if tick == 3001 {
                assert_eq!(peers[1].inner.human_mask, 0x3FF & !(1 << 1 | 1 << 4 | 1 << 8));
            }
            if peers[0].winner.is_some() {
                break;
            }
        }
        assert_eq!(peers[2].inner.human_mask, 0x3FE);
        assert!(orders > 3000, "ten busy players ({orders} orders)");
    }

    #[test]
    fn cross_platform_golden_hash() {
        let seed = 20261216;
        let mut g = online_match(seed);
        let mut seqs = [0u16; 10];
        let mut seen = vec![];
        let mut orders = 0usize;
        for tick in 1..=GOLDEN[GOLDEN.len() - 1].0 {
            let turn = Turn::decode(&turn_bytes(&g, &[0, 5], tick, &mut seqs)).expect("turn");
            orders += turn.orders.len();
            g.apply_turn(&turn);
            g.step(TICK);
            if tick % 900 == 0 {
                seen.push((tick, g.state_hash()));
            }
            if g.winner.is_some() {
                break;
            }
        }
        let report = seen
            .iter()
            .map(|(t, h)| format!("({t}, 0x{h:016X}),"))
            .collect::<Vec<_>>()
            .join("\n");
        println!(
            "{}: {orders} scripted orders, {:.0} s, score {:?}, every 30 s:\n{report}",
            std::env::consts::OS,
            g.time,
            g.score
        );
        for &(tick, want) in &GOLDEN {
            let got = seen.iter().find(|s| s.0 == tick).map(|s| s.1);
            assert_eq!(
                got,
                Some(want),
                "{} ({}): the sim's state hash at tick {tick} isn't the golden one, so this \
                 platform plays different matches from the others (or the sim changed: then \
                 update GOLDEN). Computed every 30 s:\n{report}",
                std::env::consts::OS,
                std::env::consts::ARCH
            );
        }
        assert!(
            orders > 300,
            "the scripted players were busy ({orders} orders)"
        );
    }

    #[test]
    fn a_dropped_seat_is_handed_to_the_bots_at_its_tick() {
        // humans in seats 0 and 5; seat 5's player walks out to the river, then
        // drops: the host's Leave turns the seat over to the bots on every peer at
        // the same tick, and the bots play the hero on while seat 0 stays human
        let seed = 77;
        let (mut a, mut b) = (online_match(seed), online_match(seed));
        a.inner.next_wave = f32::INFINITY;
        b.inner.next_wave = f32::INFINITY;
        let spot = vec2(2700., 2100.);
        let mut tick = 0u32;
        let run = |a: &mut Game, b: &mut Game, tick: &mut u32, secs: f32, orders: Vec<Issued>| {
            let mut first = Some(orders);
            for _ in 0..(secs * 30.) as usize {
                *tick += 1;
                let bytes = Turn {
                    tick: *tick,
                    orders: first.take().unwrap_or_default(),
                }
                .encode();
                a.apply_turn(&Turn::decode(&bytes).unwrap());
                b.apply_turn(&Turn::decode(&bytes).unwrap());
                a.step(TICK);
                b.step(TICK);
            }
            assert_eq!(a.state_hash(), b.state_hash(), "peers apart at tick {tick}");
        };
        let walk = Issued {
            seat: 5,
            seq: 1,
            cmd: Command::Ground {
                x: spot.x,
                y: spot.y,
                attack: false,
            },
        };
        run(&mut a, &mut b, &mut tick, 20., vec![walk]);
        assert!(a.is_human(5) && a.is_human(0));
        let parked = a.units[5].pos;
        assert!(
            parked.distance(spot) < 60.,
            "seat 5 walked out ({parked:?})"
        );
        let home0 = a.units[0].pos;
        // the human holds still where it was sent
        run(&mut a, &mut b, &mut tick, 3., vec![]);
        assert!(
            a.units[5].pos.distance(parked) < 5.,
            "the bots moved a human seat"
        );
        let leave = Issued {
            seat: 5,
            seq: 0,
            cmd: Command::Leave,
        };
        run(&mut a, &mut b, &mut tick, 1., vec![leave]);
        assert!(!a.is_human(5) && !b.is_human(5), "seat 5 is a bot now");
        assert!(
            a.is_human(0) && b.is_human(0),
            "seat 0 is still its player's"
        );
        assert_eq!(a.inner.human_mask, 1);
        run(&mut a, &mut b, &mut tick, 12., vec![]);
        let moved = a.units[5].pos.distance(parked);
        assert!(moved > 300., "the bot took the hero on ({moved:.0} moved)");
        assert!(
            a.units[0].pos.distance(home0) < 5.,
            "seat 0 had no orders and stood still"
        );
        // a Leave for a seat already handed over changes nothing, not even a bot's
        // next decision time
        let before = a.state_hash();
        let timers: Vec<f32> = a.inner.ex[..10].iter().map(|e| e.ai_t).collect();
        a.apply_command(5, &Command::Leave);
        assert_eq!(a.inner.human_mask, 1);
        assert_eq!(a.state_hash(), before);
        assert!(a.inner.ex[..10]
            .iter()
            .zip(&timers)
            .all(|(e, &t)| e.ai_t == t));
        b.apply_command(5, &Command::Leave);
        // the player reconnects: the host's Join hands the hero back on every peer
        let join = Issued {
            seat: 5,
            seq: 0,
            cmd: Command::Join,
        };
        run(&mut a, &mut b, &mut tick, 1., vec![join]);
        assert!(
            a.is_human(5) && b.is_human(5),
            "seat 5 is its player's again"
        );
        assert_eq!(a.inner.human_mask, 1 | 1 << 5);
        let back = Issued {
            seat: 5,
            seq: 2,
            cmd: Command::Ground {
                x: spot.x,
                y: spot.y,
                attack: false,
            },
        };
        run(&mut a, &mut b, &mut tick, 25., vec![back]);
        assert!(
            a.units[5].pos.distance(spot) < 60. || !a.alive(5),
            "the player's order moves the hero again"
        );
    }
}
