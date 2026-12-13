//! Fog of war: what each team can see, on a coarse grid over the map.
//!
//! Every living unit lights a disc around it (heroes 1200, creeps and summons 750,
//! towers 1000, cores 1400). Heroes, creeps and summons don't see through trees:
//! their sight is cast along rays from the unit to the edge of its disc, and a ray
//! stops at the first cell a grove fills (that cell itself is seen: the trees at the
//! forest edge, not what hides behind them). Towers and cores stand tall in open
//! ground and see their whole disc.
//!
//! Enemies outside a team's sight are hidden from it: they can't be acquired,
//! targeted, picked or drawn (see `Game::hidden`), and bots plan with what their
//! team sees, never more.
use crate::contract::SIZE;
use crate::nav;
use macroquad::prelude::*;
use std::sync::OnceLock;

/// Cell size in sim units (two walkability cells).
pub const CELL: f32 = 64.;
/// Cells per side.
pub const N: usize = (SIZE / CELL) as usize;

pub const HERO_SIGHT: f32 = 1200.;
pub const CREEP_SIGHT: f32 = 750.;
pub const TOWER_SIGHT: f32 = 1000.;
pub const CORE_SIGHT: f32 = 1400.;

/// Cells that block sight: at least half of the walkability cells in them hold trees.
fn blockers() -> &'static [bool] {
    static B: OnceLock<Vec<bool>> = OnceLock::new();
    B.get_or_init(|| {
        let g = nav::grid();
        let k = (CELL / nav::CELL) as usize;
        (0..N * N)
            .map(|c| {
                let (i, j) = (c % N, c / N);
                let trees = (0..k * k)
                    .filter(|&s| g.tree_cell(i * k + s % k, j * k + s / k))
                    .count();
                trees * 2 >= k * k
            })
            .collect()
    })
}

/// What a unit sees: heroes, creeps and summons look along rays the trees stop;
/// towers and cores see a plain disc.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Eyes {
    Hero,
    Creep,
    Tower,
    Core,
}

impl Eyes {
    pub fn radius(self) -> f32 {
        match self {
            Eyes::Hero => HERO_SIGHT,
            Eyes::Creep => CREEP_SIGHT,
            Eyes::Tower => TOWER_SIGHT,
            Eyes::Core => CORE_SIGHT,
        }
    }
}

/// 64-bit words in a bitset over the grid.
const WORDS: usize = (N * N + 63) / 64;

/// Both teams' sight: bit `j * N + i` of `bits[team]` is set where that team sees.
#[derive(Clone, Debug)]
pub struct Sight {
    pub bits: [Vec<u64>; 2],
}

impl Default for Sight {
    fn default() -> Self {
        Sight {
            bits: [vec![0; WORDS], vec![0; WORDS]],
        }
    }
}

fn cell_of(p: Vec2) -> (i32, i32) {
    let c = |v: f32| ((v / CELL) as i32).clamp(0, N as i32 - 1);
    (c(p.x), c(p.y))
}

fn center(i: i32, j: i32) -> Vec2 {
    vec2((i as f32 + 0.5) * CELL, (j as f32 + 0.5) * CELL)
}

fn set(bits: &mut [u64], k: usize) {
    bits[k / 64] |= 1 << (k % 64);
}

/// What `eyes` standing in cell `(i, j)` see (from the cell centre). The trees
/// never change, so each view is worked out once per process and kept.
fn view(i: i32, j: i32, eyes: Eyes) -> &'static [u64] {
    static CACHE: OnceLock<Vec<OnceLock<Box<[u64]>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| (0..4 * N * N).map(|_| OnceLock::new()).collect());
    let k = eyes as usize * N * N + j as usize * N + i as usize;
    cache[k].get_or_init(|| {
        let mut bits = vec![0u64; WORDS];
        let p = center(i, j);
        match eyes {
            Eyes::Tower | Eyes::Core => disc(&mut bits, p, eyes.radius()),
            _ => rays(&mut bits, p, eyes.radius()),
        }
        bits.into_boxed_slice()
    })
}

/// Light every cell whose centre is within `r` of `p`.
fn disc(bits: &mut [u64], p: Vec2, r: f32) {
    let (lo, hi) = (cell_of(p - Vec2::splat(r)), cell_of(p + Vec2::splat(r)));
    for j in lo.1..=hi.1 {
        for i in lo.0..=hi.0 {
            if center(i, j).distance_squared(p) <= r * r {
                set(bits, j as usize * N + i as usize);
            }
        }
    }
    let (i, j) = cell_of(p);
    set(bits, j as usize * N + i as usize);
}

/// Light the disc of radius `r` round `p` as far as the trees let it: one ray to
/// each cell on the rim of the disc's bounding square, each stopping in the first
/// grove cell it meets. Groves right beside the unit don't block (it sees over the
/// shrubs at its feet).
fn rays(bits: &mut [u64], p: Vec2, r: f32) {
    let blk = blockers();
    let (ci, cj) = cell_of(p);
    let rc = (r / CELL).ceil() as i32;
    set(bits, cj as usize * N + ci as usize);
    let r2 = r * r;
    let mut cast = |ti: i32, tj: i32| {
        let d = center(ti, tj) - p;
        let (si, sj) = (d.x.signum() as i32, d.y.signum() as i32);
        let next = |c: i32, s: i32| (c + (s > 0) as i32) as f32 * CELL;
        let (mut i, mut j) = (ci, cj);
        let mut tx = if d.x != 0. { (next(i, si) - p.x) / d.x } else { f32::INFINITY };
        let mut ty = if d.y != 0. { (next(j, sj) - p.y) / d.y } else { f32::INFINITY };
        let dtx = if d.x != 0. { CELL / d.x.abs() } else { f32::INFINITY };
        let dty = if d.y != 0. { CELL / d.y.abs() } else { f32::INFINITY };
        loop {
            if tx < ty {
                i += si;
                tx += dtx;
            } else {
                j += sj;
                ty += dty;
            }
            if i < 0 || j < 0 || i >= N as i32 || j >= N as i32 {
                return;
            }
            if center(i, j).distance_squared(p) > r2 {
                return;
            }
            let k = j as usize * N + i as usize;
            set(bits, k);
            if blk[k] && ((i - ci).abs() > 1 || (j - cj).abs() > 1) {
                return;
            }
        }
    };
    for t in -rc..rc {
        cast(ci + t, cj - rc);
        cast(ci + rc, cj + t);
        cast(ci - t, cj + rc);
        cast(ci - rc, cj - t);
    }
}

impl Sight {
    /// Forget what `team` saw (before lighting its units again).
    pub fn clear(&mut self, team: usize) {
        self.bits[team].iter_mut().for_each(|w| *w = 0);
    }

    /// `team` sees the point `p`.
    pub fn sees(&self, team: usize, p: Vec2) -> bool {
        let (i, j) = cell_of(p);
        self.cell(team, i as usize, j as usize)
    }

    /// `team` sees cell `(i, j)`.
    pub fn cell(&self, team: usize, i: usize, j: usize) -> bool {
        let k = j * N + i;
        self.bits[team][k / 64] >> (k % 64) & 1 != 0
    }

    /// Add what `eyes` at `p` see to `team`'s sight (only the words of the rows
    /// the view can reach are touched).
    pub fn light(&mut self, team: usize, p: Vec2, eyes: Eyes) {
        let (i, j) = cell_of(p);
        let v = view(i, j, eyes);
        let rc = (eyes.radius() / CELL).ceil() as i32 + 1;
        let lo = ((j - rc).max(0) as usize * N) / 64;
        let hi = (((j + rc + 1).min(N as i32) as usize * N) / 64 + 1).min(WORDS);
        for (w, &x) in self.bits[team][lo..hi].iter_mut().zip(&v[lo..hi]) {
            *w |= x;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sight_is_a_disc_in_the_open_and_stops_at_groves() {
        let mut s = Sight::default();
        // the middle of the mid lane, where it crosses the river: open all round
        let c = vec2(2400., 2400.);
        s.light(0, c, Eyes::Hero);
        assert!(s.sees(0, c));
        assert!(s.sees(0, c + vec2(700., -700.)), "along the lane");
        assert!(!s.sees(0, c + vec2(1300., 0.)), "beyond the radius");
        assert!(!s.sees(1, c), "the other team sees nothing");
        // a plain disc lights what the rays leave dark behind the trees
        let count = |b: &[u64]| b.iter().map(|w| w.count_ones()).sum::<u32>();
        let lit = count(&s.bits[0]);
        let mut d = Sight::default();
        d.light(0, c, Eyes::Core);
        let mut plain = vec![0u64; WORDS];
        disc(&mut plain, c, HERO_SIGHT);
        let disc_n = count(&plain);
        assert!(lit < disc_n, "trees should hide part of the disc: {lit} vs {disc_n}");
        assert!(lit * 5 > disc_n, "the open X and the forest edge stay lit: {lit} vs {disc_n}");
        // the cached view matches a fresh cast from the cell centre
        let mut fresh = vec![0u64; WORDS];
        let (i, j) = cell_of(c);
        rays(&mut fresh, center(i, j), HERO_SIGHT);
        assert_eq!(&fresh[..], view(i, j, Eyes::Hero));
        // a tower sees its whole disc, trees or not
        assert!(count(&d.bits[0]) > disc_n);
    }
}
