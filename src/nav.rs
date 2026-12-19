//! Walkability: one static grid over the map, built from the battlefield layout
//! (`layout`), so units walk where the player sees open ground.
//!
//! - **Blocked:** tree trunks with their canopies (the 2D layout's trees and the
//!   3D client's grove filler, `layout::forest_fill`), rocks, cliffs between height
//!   tiers (`layout::tiers`: the base plateaus, jungle plateaus and river banks), the
//!   map rim, and any pocket of open ground no path from either base reaches.
//! - **Always open:** lanes, jungle trails and base plazas, unless a cliff crosses them
//!   (none does: lanes climb to the bases on ramps and cross the river on bridges).
//!   The river is knee-deep low ground (there is no deep water on this map); its
//!   banks drop as cliffs except at ramps beside each bridge and at the Gloamwell.
//!
//! Units are points on the grid: `slide` keeps a step out of blocked cells by
//! sliding along them, and `path` finds a short way round (A* on 8-connected
//! cells, then string-pulled to straight legs). Every open cell is reachable from
//! every other, so a path always exists and nobody gets walled in.
use crate::contract::{BASES, SIZE};
use crate::layout;
use macroquad::prelude::*;
use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::OnceLock;

/// Cell size in sim units.
pub const CELL: f32 = 32.;
/// Cells per side.
pub const N: usize = (SIZE / CELL) as usize;

/// Ground within this distance of a lane centre line, a jungle trail or a base
/// stays open whatever grows beside it.
const LANE_OPEN: f32 = 96.;
const TRAIL_OPEN: f32 = 42.;
/// Width kept free of trees along the camp footpaths (half), and round the clearings.
const CAMP_OPEN: f32 = 40.;
const BASE_OPEN: f32 = 300.;
/// The map rim (a cliff band) is closed this far in from each edge.
const RIM_CLOSED: f32 = 64.;
/// A trunk blocks this far out per unit of 2D scale (canopies meet in a grove).
const TREE_REACH: f32 = 0.7;
/// The 3D filler trees' scale 1 matches 2D scale 52.
const FILL_SCALE: f32 = 52.;
/// A* gives up (and walks towards the closest cell it found) after this many cells.
const MAX_EXPAND: usize = 12_000;

/// The walkability grid. `open[j * N + i]` covers x in `[i, i+1) * CELL`, y in
/// `[j, j+1) * CELL`.
pub struct Grid {
    open: Vec<bool>,
    /// Cells a tree (trunk and canopy) stands in: they block sight as well (fog).
    trees: Vec<bool>,
}

/// The grid, built once per process (about 50 ms).
pub fn grid() -> &'static Grid {
    static G: OnceLock<Grid> = OnceLock::new();
    G.get_or_init(Grid::build)
}

fn center(i: usize, j: usize) -> Vec2 {
    vec2((i as f32 + 0.5) * CELL, (j as f32 + 0.5) * CELL)
}

/// The point of box `[lo, hi]` within distance `r` of `c` nearest `p` (with `p`
/// itself within `r` of `c`), if box and disc overlap. The set is convex, so when
/// the box's own nearest point lies outside the disc the answer sits on the circle:
/// the point of the circle's arcs inside the box angularly nearest `p`, which is
/// either straight toward `p` or where the circle crosses a box edge.
fn nearest_in_box_and_disc(p: Vec2, lo: Vec2, hi: Vec2, c: Vec2, r: f32) -> Option<Vec2> {
    let q = p.clamp(lo, hi);
    if q.distance_squared(c) <= r * r {
        return Some(q);
    }
    let inside = |v: Vec2| v.x >= lo.x && v.x <= hi.x && v.y >= lo.y && v.y <= hi.y;
    let dir = (p - c).try_normalize().unwrap_or(Vec2::X);
    let mut cands: Vec<Vec2> = Vec::with_capacity(9);
    let toward = c + dir * r;
    if inside(toward) {
        cands.push(toward);
    }
    for (x, ylo, yhi) in [(lo.x, lo.y, hi.y), (hi.x, lo.y, hi.y)] {
        let h = r * r - (x - c.x) * (x - c.x);
        if h >= 0. {
            for y in [c.y - h.sqrt(), c.y + h.sqrt()] {
                if y >= ylo && y <= yhi {
                    cands.push(vec2(x, y));
                }
            }
        }
    }
    for (y, xlo, xhi) in [(lo.y, lo.x, hi.x), (hi.y, lo.x, hi.x)] {
        let h = r * r - (y - c.y) * (y - c.y);
        if h >= 0. {
            for x in [c.x - h.sqrt(), c.x + h.sqrt()] {
                if x >= xlo && x <= xhi {
                    cands.push(vec2(x, y));
                }
            }
        }
    }
    // pull each a hair toward the centre: never past the circle by rounding
    cands
        .into_iter()
        .map(|v| c + (v - c).clamp_length_max(r))
        .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
}

impl Grid {
    fn build() -> Self {
        let lay = layout::lay();
        let mut open = vec![true; N * N];
        let mut trees = vec![false; N * N];
        let stamp = |p: Vec2, r: f32, trees: &mut Vec<bool>| {
            let lo = ((p - Vec2::splat(r)) / CELL).floor();
            let hi = ((p + Vec2::splat(r)) / CELL).floor();
            for j in (lo.y.max(0.) as usize)..=(hi.y.min(N as f32 - 1.) as usize) {
                for i in (lo.x.max(0.) as usize)..=(hi.x.min(N as f32 - 1.) as usize) {
                    if center(i, j).distance(p) <= r {
                        trees[j * N + i] = true;
                    }
                }
            }
        };
        let mut rocks = vec![false; N * N];
        for &(p, scale, kind) in &lay.props {
            match kind {
                0..=2 => stamp(p, TREE_REACH * scale, &mut trees),
                3 => stamp(p, 0.9 * scale, &mut rocks),
                _ => {}
            }
        }
        for f in layout::forest_fill().iter().filter(|f| f.inside) {
            stamp(f.pos, TREE_REACH * FILL_SCALE * f.scale, &mut trees);
        }
        // cliffs between height tiers: the band either side of a tier edge is at
        // least a cell diagonal wide, so the closed cells form a wall no step (straight
        // or diagonal) slips through; ramps, bridges and gentle banks are its gaps
        for j in 0..N {
            for i in 0..N {
                let k = j * N + i;
                let p = center(i, j);
                let edge = p.x.min(p.y).min(SIZE - p.x).min(SIZE - p.y);
                let cliff = layout::tiers::cliff_exact(p);
                let kept = layout::lane_dist(p) < LANE_OPEN
                    || layout::trail_dist(p) < TRAIL_OPEN
                    || BASES.iter().any(|b| b.distance(p) < BASE_OPEN);
                // camp footpaths and clearings lose their trees but keep their
                // cliffs (they don't carve the plateaus the way trails do)
                if kept || layout::camp_dist(p) < CAMP_OPEN {
                    trees[k] = false;
                }
                open[k] = edge >= RIM_CLOSED && !cliff && (kept || !(trees[k] || rocks[k]));
            }
        }
        let mut g = Grid { open, trees };
        // close every pocket no path from the bases reaches
        let mut reach = vec![false; N * N];
        let mut todo: Vec<usize> = BASES.iter().map(|&b| g.index(b)).collect();
        for &k in &todo {
            reach[k] = true;
        }
        while let Some(k) = todo.pop() {
            for (n, _) in g.neighbours(k) {
                if !reach[n] {
                    reach[n] = true;
                    todo.push(n);
                }
            }
        }
        for k in 0..N * N {
            g.open[k] &= reach[k];
        }
        g
    }

    fn index(&self, p: Vec2) -> usize {
        let i = ((p.x / CELL) as i32).clamp(0, N as i32 - 1) as usize;
        let j = ((p.y / CELL) as i32).clamp(0, N as i32 - 1) as usize;
        j * N + i
    }

    /// Open 8-connected neighbours of cell `k` with step costs (in cells). A
    /// diagonal step needs both cells beside it open, so paths never cut a corner.
    fn neighbours(&self, k: usize) -> impl Iterator<Item = (usize, f32)> + '_ {
        let (i, j) = ((k % N) as i32, (k / N) as i32);
        let at = move |di: i32, dj: i32| {
            let (x, y) = (i + di, j + dj);
            (x >= 0 && y >= 0 && x < N as i32 && y < N as i32)
                .then(|| y as usize * N + x as usize)
                .filter(|&n| self.open[n])
        };
        const DIRS: [(i32, i32); 8] = [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ];
        DIRS.iter().filter_map(move |&(di, dj)| {
            let n = at(di, dj)?;
            if di != 0 && dj != 0 {
                at(di, 0)?;
                at(0, dj)?;
                Some((n, std::f32::consts::SQRT_2))
            } else {
                Some((n, 1.))
            }
        })
    }

    /// Units may stand at `p`.
    pub fn walkable(&self, p: Vec2) -> bool {
        p.x >= 0. && p.y >= 0. && p.x < SIZE && p.y < SIZE && self.open[self.index(p)]
    }

    /// A tree blocks sight at `p`.
    pub fn tree(&self, p: Vec2) -> bool {
        self.trees[self.index(p)]
    }

    /// Cell `(i, j)` is open.
    pub fn open_cell(&self, i: usize, j: usize) -> bool {
        self.open[j * N + i]
    }

    /// Cell `(i, j)` holds a tree.
    pub fn tree_cell(&self, i: usize, j: usize) -> bool {
        self.trees[j * N + i]
    }

    /// `p` if units can stand there, else the closest point that is open.
    pub fn nearest_open(&self, p: Vec2) -> Vec2 {
        let p = p.clamp(Vec2::ZERO, Vec2::splat(SIZE - 0.01));
        if self.walkable(p) {
            return p;
        }
        let (ci, cj) = ((p.x / CELL) as i32, (p.y / CELL) as i32);
        let mut best: Option<(f32, Vec2)> = None;
        for r in 1..N as i32 {
            for j in cj - r..=cj + r {
                for i in ci - r..=ci + r {
                    let ring = (i - ci).abs() == r || (j - cj).abs() == r;
                    if !ring || i < 0 || j < 0 || i >= N as i32 || j >= N as i32 {
                        continue;
                    }
                    if !self.open[j as usize * N + i as usize] {
                        continue;
                    }
                    // the point of that cell closest to p, a hair inside it
                    let lo = vec2(i as f32, j as f32) * CELL + Vec2::splat(1.);
                    let q = p.clamp(lo, lo + Vec2::splat(CELL - 2.));
                    let d = q.distance(p);
                    if best.map_or(true, |b| d < b.0) {
                        best = Some((d, q));
                    }
                }
            }
            // a nearer point can sit one ring further out, never two
            if let Some((d, q)) = best {
                if d <= (r as f32 - 1.) * CELL {
                    return q;
                }
            }
        }
        best.map_or(p, |b| b.1)
    }

    /// Where a blink, dash or step from `from` aimed at `aim` lands: the open ground
    /// nearest `aim` that is no farther than `reach` from `from`. `aim` itself is
    /// first pulled into the reach circle and onto the map. Every closed cell (trees,
    /// rocks, cliff faces, the rim, and whatever else `build` closes) is skipped,
    /// and the reach circle is never left, so an aim into a grove can't push the
    /// landing past the stated range. Falls back to `from` (snapped to open ground)
    /// when no open cell lies within reach at all.
    pub fn nearest_open_within(&self, from: Vec2, aim: Vec2, reach: f32) -> Vec2 {
        let lim = Vec2::splat(SIZE - 0.01);
        let from = from.clamp(Vec2::ZERO, lim);
        // a hair inside the circle, so float error never reads as an overshoot
        let r = (reach - 0.01).max(0.);
        let p = (from + (aim - from).clamp_length_max(r)).clamp(Vec2::ZERO, lim);
        if self.walkable(p) {
            return p;
        }
        let (ci, cj) = ((p.x / CELL) as i32, (p.y / CELL) as i32);
        let span = (r / CELL).ceil() as i32 + 2;
        let mut best: Option<(f32, Vec2)> = None;
        for ring in 1..=2 * span {
            for j in cj - ring..=cj + ring {
                for i in ci - ring..=ci + ring {
                    let edge = (i - ci).abs() == ring || (j - cj).abs() == ring;
                    if !edge || i < 0 || j < 0 || i >= N as i32 || j >= N as i32 {
                        continue;
                    }
                    if !self.open[j as usize * N + i as usize] {
                        continue;
                    }
                    let lo = vec2(i as f32, j as f32) * CELL + Vec2::splat(1.);
                    let hi = lo + Vec2::splat(CELL - 2.);
                    if let Some(q) = nearest_in_box_and_disc(p, lo, hi, from, r) {
                        let d = q.distance(p);
                        if best.map_or(true, |b| d < b.0) {
                            best = Some((d, q));
                        }
                    }
                }
            }
            // a nearer point can sit one ring further out, never two
            if let Some((d, q)) = best {
                if d <= (ring as f32 - 1.) * CELL {
                    return q;
                }
            }
        }
        best.map_or_else(|| self.nearest_open(from), |b| b.1)
    }

    /// A point in a grove uses a bounded local search for a nearby forward destination;
    /// route length breaks near-ties so a click does not collapse onto the walker's feet.
    /// Cliff faces, the rim and other blocked ground retain the near-face rule.
    pub fn reachable_goal(&self, from: Vec2, p: Vec2) -> Vec2 {
        self.reachable_goal_impl(from, p, true)
    }

    /// Bot routes retain the original near-edge destination rule.
    pub fn reachable_bot_goal(&self, from: Vec2, p: Vec2) -> Vec2 {
        self.reachable_goal_impl(from, p, false)
    }

    fn reachable_goal_impl(&self, from: Vec2, p: Vec2, foliage_search: bool) -> Vec2 {
        let p = p.clamp(Vec2::ZERO, Vec2::splat(SIZE - 0.01));
        if self.walkable(p) {
            return p;
        }
        let from = self.nearest_open(from);
        let back = from - p;
        let steps = (back.length() / 8.).ceil().max(1.) as usize;
        let mut near = from;
        for k in 1..=steps {
            let q = p + back * (k as f32 / steps as f32);
            if self.walkable(q) {
                near = q;
                break;
            }
        }
        if !foliage_search
            || layout::tiers::cliff_exact(p)
            || p.x.min(p.y).min(SIZE - p.x).min(SIZE - p.y) < RIM_CLOSED
            || !self.tree(p)
        {
            let closest = self.nearest_open(p);
            if closest.distance(p) + 1.5 * CELL < near.distance(p)
                && self.path_length(from, closest) <= 1.3 * from.distance(closest) + 3. * CELL
            {
                return closest;
            }
            return near;
        }

        let click_distance = from.distance(p);
        let forward = (p - from).try_normalize().unwrap_or(Vec2::X);
        let minimum_progress = if click_distance > 2. * CELL {
            (0.5 * CELL).min(click_distance * 0.25)
        } else {
            0.
        };
        let mut candidates: Vec<Vec2> = Vec::new();
        for (ci, cj) in [
            ((p.x / CELL) as i32, (p.y / CELL) as i32),
            ((from.x / CELL) as i32, (from.y / CELL) as i32),
        ] {
            for j in cj - 3..=cj + 3 {
                for i in ci - 3..=ci + 3 {
                    if i < 0 || j < 0 || i >= N as i32 || j >= N as i32 {
                        continue;
                    }
                    if !self.open[j as usize * N + i as usize] {
                        continue;
                    }
                    let lo = vec2(i as f32, j as f32) * CELL + Vec2::splat(1.);
                    let q = p.clamp(lo, lo + Vec2::splat(CELL - 2.));
                    let advance = (q - from).dot(forward);
                    if advance < minimum_progress
                        || candidates.iter().any(|c| c.distance_squared(q) < 1.)
                    {
                        continue;
                    }
                    candidates.push(q);
                }
            }
        }
        if (near - from).dot(forward) >= minimum_progress
            && !candidates.iter().any(|c| c.distance_squared(near) < 1.)
        {
            candidates.push(near);
        }
        if candidates.is_empty() {
            return near;
        }
        candidates.sort_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)));
        let best_distance = candidates[0].distance(p);
        let mut best: Option<(f32, f32, Vec2)> = None;
        for q in candidates.into_iter().take(10) {
            let d = q.distance(p);
            if d > best_distance + 8. {
                continue;
            }
            let route = self.path_length(from, q);
            if q != near && route > 1.3 * from.distance(q) + 3. * CELL {
                continue;
            }
            if best.map_or(true, |b| (route, d) < (b.0, b.1)) {
                best = Some((route, d, q));
            }
        }
        best.map_or(near, |b| b.2)
    }

    /// Length of the walk `path` gives from `a` to `b`.
    pub fn path_length(&self, a: Vec2, b: Vec2) -> f32 {
        let mut at = a;
        let mut len = 0.;
        for p in self.path(a, b) {
            len += at.distance(p);
            at = p;
        }
        len + at.distance(self.nearest_open(b))
    }

    /// The straight segment `a`-`b` crosses only open cells.
    pub fn line_clear(&self, a: Vec2, b: Vec2) -> bool {
        self.cells_on(a, b, |k| self.open[k])
    }

    /// No tree stands between `a` and `b` (the end cells don't count).
    pub fn sight_clear(&self, a: Vec2, b: Vec2) -> bool {
        let (ka, kb) = (self.index(a), self.index(b));
        self.cells_on(a, b, |k| k == ka || k == kb || !self.trees[k])
    }

    /// Visit the cells segment `a`-`b` passes through, in order (Amanatides-Woo);
    /// false as soon as `ok` refuses one.
    fn cells_on(&self, a: Vec2, b: Vec2, ok: impl Fn(usize) -> bool) -> bool {
        let lim = Vec2::splat(SIZE - 0.01);
        let (a, b) = (a.clamp(Vec2::ZERO, lim), b.clamp(Vec2::ZERO, lim));
        let (mut i, mut j) = ((a.x / CELL) as i32, (a.y / CELL) as i32);
        let (bi, bj) = ((b.x / CELL) as i32, (b.y / CELL) as i32);
        let d = b - a;
        let (si, sj) = (
            crate::dmath::sign(d.x) as i32,
            crate::dmath::sign(d.y) as i32,
        );
        let next = |c: i32, s: i32| (c + (s > 0) as i32) as f32 * CELL;
        let mut tx = if d.x != 0. {
            (next(i, si) - a.x) / d.x
        } else {
            f32::INFINITY
        };
        let mut ty = if d.y != 0. {
            (next(j, sj) - a.y) / d.y
        } else {
            f32::INFINITY
        };
        let dtx = if d.x != 0. {
            CELL / d.x.abs()
        } else {
            f32::INFINITY
        };
        let dty = if d.y != 0. {
            CELL / d.y.abs()
        } else {
            f32::INFINITY
        };
        for _ in 0..4 * N {
            if !ok(j as usize * N + i as usize) {
                return false;
            }
            if i == bi && j == bj {
                return true;
            }
            if tx < ty {
                i += si;
                tx += dtx;
            } else {
                j += sj;
                ty += dty;
            }
            if i < 0 || j < 0 || i >= N as i32 || j >= N as i32 {
                return true;
            }
        }
        true
    }

    /// Where a unit stepping from `from` towards `to` ends up: `to` if it is open,
    /// else the best of the two axis-aligned slides along the blocking cells, else
    /// `from`. A unit standing in a closed cell moves freely (it is on its way out).
    pub fn slide(&self, from: Vec2, to: Vec2) -> Vec2 {
        if self.walkable(to) || !self.walkable(from) {
            return to;
        }
        let x = vec2(to.x, from.y);
        let y = vec2(from.x, to.y);
        match (self.walkable(x), self.walkable(y)) {
            (true, true) => {
                if (to.x - from.x).abs() >= (to.y - from.y).abs() {
                    x
                } else {
                    y
                }
            }
            (true, false) => x,
            (false, true) => y,
            _ => from,
        }
    }

    /// A walkable route from `a` to `b` (snapped to open ground): the corners to
    /// walk through, ending at the snapped `b`. Empty when `a` sees `b` directly.
    pub fn path(&self, a: Vec2, b: Vec2) -> Vec<Vec2> {
        self.path_within(a, b, 0.)
    }

    /// A walkable route from `a` to within `reach` of `b` (snapped to open ground): the
    /// corners to walk through, ending on open ground within `reach` of `b` (at the
    /// snapped `b` itself for a reach of 0), by the shortest way there. So a ranged
    /// attacker steps up to the near side of a cliff rather than walking round to the
    /// ramp. Empty when `a` sees `b` directly or is already within reach.
    pub fn path_within(&self, a: Vec2, b: Vec2, reach: f32) -> Vec<Vec2> {
        let b = self.nearest_open(b);
        let start = self.nearest_open(a);
        if self.line_clear(a, b) || (reach > 0. && a.distance(b) <= reach) {
            return vec![];
        }
        let cells = self.astar(self.index(start), b, reach);
        // string-pull: from each anchor walk to the farthest cell still in sight
        let mut pts: Vec<Vec2> = cells.iter().map(|&k| center(k % N, k / N)).collect();
        if let Some(last) = pts.last_mut() {
            if self.index(*last) == self.index(b) {
                *last = b;
            }
        }
        let mut out = vec![];
        let mut anchor = a;
        if start != a {
            out.push(start);
            anchor = start;
        }
        let mut k = 0;
        while k < pts.len() {
            let mut far = k;
            while far + 1 < pts.len() && self.line_clear(anchor, pts[far + 1]) {
                far += 1;
            }
            out.push(pts[far]);
            anchor = pts[far];
            k = far + 1;
        }
        out
    }

    /// Cells from `s` to the cell of `goal`, or to the nearest open cell whose centre
    /// lies within `reach` of `goal` (excluding `s`); towards the closest reached cell
    /// if the search runs out of budget.
    fn astar(&self, s: usize, goal: Vec2, reach: f32) -> Vec<usize> {
        thread_local! {
            static SCRATCH: RefCell<(Vec<f32>, Vec<u32>, Vec<u32>, u32)> =
                RefCell::new((vec![0.; N * N], vec![0; N * N], vec![0; N * N], 0));
        }
        let t = self.index(goal);
        // the octile distance (in cells) less the most a disc of radius `reach` can
        // shorten it (octile is at most 1.083 times euclidean), and a cell's slack:
        // never more than the true cost, so the search still finds the shortest way
        let slack = if reach > 0. {
            reach / CELL * 1.083 + 1.
        } else {
            0.
        };
        let h = |k: usize| {
            let dx = ((k % N) as f32 - (t % N) as f32).abs();
            let dy = ((k / N) as f32 - (t / N) as f32).abs();
            (dx.max(dy) + (std::f32::consts::SQRT_2 - 1.) * dx.min(dy) - slack).max(0.)
        };
        let arrived =
            |k: usize| k == t || (reach > 0. && center(k % N, k / N).distance(goal) <= reach);
        SCRATCH.with(|cell| {
            let (g, parent, seen, gen) = &mut *cell.borrow_mut();
            *gen = gen.wrapping_add(2);
            if *gen < 2 {
                seen.iter_mut().for_each(|v| *v = 0);
                *gen = 2;
            }
            // seen[k] == gen: queued; gen + 1: closed
            let (open_mark, closed) = (*gen, *gen + 1);
            let key = |f: f32| (f * 1024.) as u32;
            let mut heap = BinaryHeap::new();
            g[s] = 0.;
            parent[s] = s as u32;
            seen[s] = open_mark;
            heap.push(Reverse((key(h(s)), s as u32)));
            let mut best = (h(s), s);
            let mut expanded = 0;
            while let Some(Reverse((_, k))) = heap.pop() {
                let k = k as usize;
                if seen[k] == closed {
                    continue;
                }
                seen[k] = closed;
                let hk = h(k);
                if hk < best.0 {
                    best = (hk, k);
                }
                if arrived(k) {
                    best = (0., k);
                    break;
                }
                expanded += 1;
                if expanded > MAX_EXPAND {
                    break;
                }
                for (n, c) in self.neighbours(k) {
                    let ng = g[k] + c;
                    if seen[n] == closed || (seen[n] == open_mark && ng >= g[n]) {
                        continue;
                    }
                    g[n] = ng;
                    parent[n] = k as u32;
                    seen[n] = open_mark;
                    heap.push(Reverse((key(ng + h(n)), n as u32)));
                }
            }
            let end = best.1;
            let mut cells = vec![];
            let mut k = end;
            while k != s {
                cells.push(k);
                k = parent[k] as usize;
            }
            cells.reverse();
            cells
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::LANES;

    #[test]
    fn lanes_trails_and_bases_are_open_groves_are_not() {
        let g = grid();
        for lane in LANES {
            for w in lane.windows(2) {
                for k in 0..=40 {
                    let p = w[0].lerp(w[1], k as f32 / 40.);
                    assert!(g.walkable(p), "lane point {p:?} blocked");
                }
            }
        }
        for trail in &layout::lay().trails {
            for w in trail.windows(2) {
                for k in 0..=10 {
                    let p = w[0].lerp(w[1], k as f32 / 10.);
                    assert!(g.walkable(p), "trail point {p:?} blocked");
                }
            }
        }
        for b in BASES {
            assert!(g.walkable(b + vec2(150., -150.)));
        }
        for c in &layout::lay().bridges {
            assert!(g.walkable(*c), "bridge {c:?} blocked");
        }
        // most 2D trees stand in closed ground (a few are cleared by a trail or lane)
        let trees: Vec<Vec2> = layout::lay()
            .props
            .iter()
            .filter(|p| p.2 <= 2)
            .map(|p| p.0)
            .collect();
        let shut = trees.iter().filter(|&&p| !g.walkable(p)).count();
        assert!(
            shut * 10 >= trees.len() * 9,
            "{shut} of {} trees block",
            trees.len()
        );
        let open = g.open.iter().filter(|&&o| o).count();
        println!(
            "open cells {open} of {} ({:.0}%)",
            N * N,
            100. * open as f32 / (N * N) as f32
        );
    }

    #[test]
    fn paths_go_round_the_forest_and_reach_the_goal() {
        let g = grid();
        // across the Dawn jungle between the top and middle lanes
        let a = vec2(700., 3300.);
        let b = vec2(1500., 2600.);
        let (a, b) = (g.nearest_open(a), g.nearest_open(b));
        let path = g.path(a, b);
        let mut at = a;
        for &p in &path {
            assert!(g.line_clear(at, p), "leg {at:?} -> {p:?} crosses trees");
            at = p;
        }
        assert!(at.distance(b) < 1. || g.line_clear(at, b));
    }

    /// `ECLIPSE_NAV_PPM=path`: write the grid as a picture (debugging aid): open ground
    /// by tier (high pale yellow, mid grey, low blue), cliffs red, trees green, other
    /// closed ground brown, 2D trunks black.
    #[test]
    #[ignore]
    fn dump_grid() {
        let Ok(path) = std::env::var("ECLIPSE_NAV_PPM") else {
            return;
        };
        let g = grid();
        let s = 6;
        let w = N * s;
        let mut px = vec![[0u8; 3]; w * w];
        for j in 0..N {
            for i in 0..N {
                let k = j * N + i;
                let p = center(i, j);
                let c = if g.open[k] {
                    match layout::tier_at(p) {
                        layout::HIGH => [250, 240, 205],
                        layout::LOW => [150, 190, 220],
                        _ if g.trees[k] => [150, 200, 150],
                        _ => [205, 200, 180],
                    }
                } else if layout::tiers::cliff_exact(p) {
                    [150, 40, 40]
                } else if g.trees[k] {
                    [40, 110, 50]
                } else {
                    [120, 90, 60]
                };
                for y in 0..s {
                    for x in 0..s {
                        px[(j * s + y) * w + i * s + x] = c;
                    }
                }
            }
        }
        let mut dot = |p: Vec2, c: [u8; 3]| {
            let (x, y) = (
                (p.x / CELL * s as f32) as usize,
                (p.y / CELL * s as f32) as usize,
            );
            if x < w && y < w {
                px[y * w + x] = c;
            }
        };
        for &(p, _, kind) in &layout::lay().props {
            if kind <= 2 {
                dot(p, [0, 0, 0]);
            }
        }
        for f in layout::forest_fill().iter().filter(|f| f.inside) {
            dot(f.pos, [0, 60, 0]);
        }
        let lay = layout::lay();
        for path in lay.trails.iter().chain(std::iter::once(&lay.river)) {
            for seg in path.windows(2) {
                for k in 0..200 {
                    dot(seg[0].lerp(seg[1], k as f32 / 200.), [200, 40, 200]);
                }
            }
        }
        let mut out = format!("P6 {w} {w} 255\n").into_bytes();
        for c in px {
            out.extend_from_slice(&c);
        }
        std::fs::write(path, out).unwrap();
    }

    /// Open cells of different tiers touch only on a ramp, a bridge or a gentle
    /// river bank: everywhere else a closed cliff band lies between them.
    #[test]
    fn cliffs_wall_off_the_tiers_and_ramps_cross_them() {
        use layout::tiers::{self, ramps};
        let g = grid();
        let mut leaks = vec![];
        for k in 0..N * N {
            if !g.open[k] {
                continue;
            }
            let p = center(k % N, k / N);
            for (n, _) in g.neighbours(k) {
                let q = center(n % N, n / N);
                if layout::tier_at(p) != layout::tier_at(q)
                    && !(tiers::passage(p) && tiers::passage(q))
                {
                    leaks.push((p, q));
                }
            }
        }
        assert!(
            leaks.is_empty(),
            "{} tier steps off any ramp, e.g. {:?}",
            leaks.len(),
            &leaks[..leaks.len().min(5)]
        );
        for r in ramps() {
            // walkable from foot to top along its middle, in one straight walk
            let foot = r.c + r.dir * (r.half_len - 2.);
            let top = r.c - r.dir * (r.half_len - 2.);
            assert!(
                g.walkable(foot) && g.walkable(top) && g.line_clear(foot, top),
                "ramp {r:?}"
            );
            assert_eq!(layout::tier_at(top), r.upper);
            assert_eq!(layout::tier_at(foot), r.lower);
            // walled on both sides
            let side = vec2(-r.dir.y, r.dir.x);
            for t in [-0.7, -0.3, 0.2] {
                for s in [-1., 1.] {
                    let p = r.c + r.dir * (t * r.half_len) + side * s * (r.half_w + 14.);
                    assert!(!g.walkable(p), "ramp {r:?} open at its side {p:?}");
                }
            }
        }
        // climbing to a base or a ledge away from its ramps means walking round to one:
        // the closest open pair across the cliff, far from every ramp
        let cells: Vec<Vec2> = (0..N * N)
            .filter(|&k| g.open[k])
            .map(|k| center(k % N, k / N))
            .collect();
        let bases = BASES.iter().map(|&b| (b, 260., 360.));
        let ledges = tiers::ledge_plateaus().map(|k| (layout::lay().plateaus[k].0, 230., 360.));
        for (anchor, clear, reach) in bases.chain(ledges) {
            let near = |p: &&Vec2| {
                p.distance(anchor) < 1500. && ramps().iter().all(|r| r.c.distance(**p) > clear)
            };
            let sd = |p: Vec2| tiers::high_sd(p);
            let below: Vec<Vec2> = cells
                .iter()
                .filter(near)
                .filter(|p| layout::tier_at(**p) == layout::MID && sd(**p) < reach)
                .copied()
                .collect();
            let above: Vec<Vec2> = cells
                .iter()
                .filter(near)
                .filter(|p| layout::tier_at(**p) == layout::HIGH && sd(**p) > -reach)
                .copied()
                .collect();
            let (a, b) = below
                .iter()
                .flat_map(|a| above.iter().map(move |b| (*a, *b)))
                .min_by(|x, y| x.0.distance(x.1).total_cmp(&y.0.distance(y.1)))
                .unwrap_or_else(|| {
                    panic!("no open ground both sides of the cliff near {anchor:?}")
                });
            let path = g.path(a, b);
            let mut at = a;
            let mut len = 0.;
            for &p in &path {
                assert!(g.line_clear(at, p));
                len += at.distance(p);
                at = p;
            }
            assert!(
                len > 3. * a.distance(b),
                "{a:?} climbs straight to {b:?} ({len:.0} units)"
            );
        }
    }

    /// Prop stamps leave every usable ramp and three central approach lanes open,
    /// including the Dusk ledges and the six formerly obstructed river-bank cells.
    #[test]
    fn ramp_feet_and_river_banks_are_clear_in_both_directions() {
        let g = grid();
        let ramps = layout::tiers::ramps();
        assert_eq!(ramps.len(), 18);
        for r in ramps {
            for k in 0..N * N {
                let p = center(k % N, k / N);
                let (t, w) = r.local(p);
                if t.abs() <= r.half_len + 8. && w.abs() <= r.half_w - 4. {
                    assert!(g.open[k], "blocked ramp cell {p:?} on {r:?}");
                }
            }
            let side = vec2(-r.dir.y, r.dir.x);
            for lane in [-CELL, 0., CELL] {
                let a = r.c - r.dir * (r.half_len - 4.) + side * lane;
                let b = r.c + r.dir * (r.half_len + 96.) + side * lane;
                assert!(g.line_clear(a, b), "blocked approach {a:?} -> {b:?}");
            }
        }
        for r in &ramps[12..] {
            let top = r.c - r.dir * (r.half_len - 4.);
            let foot = r.c + r.dir * (r.half_len + 80.);
            for (a, b) in [(top, foot), (foot, top)] {
                let len = g.path_length(a, b);
                assert!(
                    len <= a.distance(b) + 1.,
                    "Dusk ledge detour {a:?} -> {b:?}: {len}"
                );
            }
        }
        for p in [
            vec2(720., 816.),
            vec2(752., 816.),
            vec2(1392., 1520.),
            vec2(1744., 1968.),
            vec2(2672., 2736.),
            vec2(3056., 3088.),
        ] {
            assert!(g.walkable(p), "river-bank intrusion remains at {p:?}");
        }
        for (a, b) in [
            (vec2(2416., 2416.), vec2(3440., 1360.)),
            (vec2(3440., 1360.), vec2(3952., 848.)),
        ] {
            for (a, b) in [(a, b), (b, a)] {
                let ratio = g.path_length(a, b) / a.distance(b);
                assert!(ratio < 1.2, "mid push {a:?} -> {b:?}: {ratio:.2}x");
            }
        }
    }

    /// Every structure has open ground beside it that both fountains reach (creeps
    /// and heroes can hit it); both fountains (and so the shops round them), every
    /// ledge top and both Gloamwell spots are reachable too.
    #[test]
    fn every_structure_fountain_and_shop_is_reachable() {
        let g = grid();
        let mut reach = vec![false; N * N];
        let start = g.index(crate::contract::fountain(0));
        let mut todo = vec![start];
        reach[start] = true;
        while let Some(k) = todo.pop() {
            for (n, _) in g.neighbours(k) {
                if !reach[n] {
                    reach[n] = true;
                    todo.push(n);
                }
            }
        }
        let reached =
            |p: Vec2, r: f32| (0..N * N).any(|k| reach[k] && center(k % N, k / N).distance(p) <= r);
        for team in 0..2 {
            assert!(
                reach[g.index(crate::contract::fountain(team))],
                "fountain {team}"
            );
            assert!(reached(BASES[team], 170. + 40.), "core {team}");
            for lane in 0..3 {
                for tier in 0..crate::sim::TOWERS_PER_LANE {
                    let t = crate::sim::tower_pos(team, lane, tier);
                    assert!(reached(t, 110. + 40.), "tower {team}/{lane}/{tier}");
                }
            }
        }
        for k in layout::tiers::ledge_plateaus() {
            let c = layout::lay().plateaus[k].0;
            assert!(reached(c, 120.), "ledge {k} at {c:?}");
            assert_eq!(layout::tier_at(c), layout::HIGH);
        }
        for s in crate::sim::SHRINE_SPOTS {
            assert!(reached(s, 60.), "Gloamwell spot {s:?}");
        }
    }

    /// Every reach a blink or dash has (300 to 550), aimed 900 out in 36 directions
    /// from open ground all over the map (lanes beside groves, jungle, base corners,
    /// the rim): the landing is open, never past the reach, the aimed spot itself
    /// when that is open, and no farther from the aim than any open point the
    /// brute-force check finds inside the circle.
    #[test]
    fn nearest_open_within_stays_in_reach_on_open_ground() {
        let g = grid();
        let mut n = 0;
        let mut moved = 0;
        for oy in (100..4800).step_by(260) {
            for ox in (100..4800).step_by(260) {
                let from = vec2(ox as f32, oy as f32);
                if !g.walkable(from) {
                    continue;
                }
                for reach in [300., 400., 450., 500., 550.] {
                    for k in 0..36 {
                        let dir = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 36.);
                        let aim = from + dir * 900.;
                        let q = g.nearest_open_within(from, aim, reach);
                        n += 1;
                        assert!(
                            g.walkable(q),
                            "{from:?} -> {aim:?}: landed in a closed cell {q:?}"
                        );
                        let d = q.distance(from);
                        assert!(
                            d <= reach + 1e-3,
                            "{from:?} -> {aim:?}: {d} past reach {reach}"
                        );
                        let want = (from + dir * reach).clamp(Vec2::ZERO, Vec2::splat(SIZE - 0.01));
                        if g.walkable(want) && want.distance(from) <= reach - 0.02 {
                            assert!(
                                q.distance(want) < 0.05,
                                "{from:?}: open aim {want:?} moved to {q:?}"
                            );
                        } else {
                            moved += 1;
                        }
                    }
                }
                // brute force, coarsely: no open sample point inside the circle sits
                // nearer the aim than the landing (by more than the sample spacing)
                if ox % 780 == 100 && oy % 780 == 100 {
                    let reach = 550.;
                    for k in 0..12 {
                        let aim = from + Vec2::from_angle(k as f32 * 0.5236) * 900.;
                        let q = g.nearest_open_within(from, aim, reach);
                        // the aim is pulled into the reach circle, then onto the map
                        let spot = (from + (aim - from).clamp_length_max(reach - 0.01))
                            .clamp(Vec2::ZERO, Vec2::splat(SIZE - 0.01));
                        let mut best = f32::INFINITY;
                        let lo = ((from - Vec2::splat(reach)) / 8.).floor().max(Vec2::ZERO);
                        for sy in lo.y as usize..(lo.y as usize + 140).min(600) {
                            for sx in lo.x as usize..(lo.x as usize + 140).min(600) {
                                let s = vec2(sx as f32 * 8. + 4., sy as f32 * 8. + 4.);
                                if s.distance(from) <= reach - 0.01 && g.walkable(s) {
                                    best = best.min(s.distance(spot));
                                }
                            }
                        }
                        assert!(
                            q.distance(spot) <= best + 6.,
                            "{from:?} -> {aim:?}: landed {q:?}, {:.1} from the spot; open ground {best:.1} away",
                            q.distance(spot)
                        );
                    }
                }
            }
        }
        assert!(
            n > 20_000 && moved > 500,
            "the sweep never met blocked ground: {n} casts, {moved} moved"
        );
    }

    #[test]
    fn nearest_open_is_open_and_close() {
        let g = grid();
        for k in 0..400 {
            let p = vec2((k * 97 % 4800) as f32, (k * 389 % 4800) as f32);
            let q = g.nearest_open(p);
            assert!(g.walkable(q), "{p:?} -> {q:?}");
            if g.walkable(p) {
                assert_eq!(p, q);
            }
        }
    }

    /// Length of the walk `path` gives from `a` to `b`.
    fn walk(g: &Grid, a: Vec2, b: Vec2) -> f32 {
        g.path_length(a, b)
    }

    /// The river and the jungle ledges join the mid lane and the top lane: walking
    /// from the river beside the mid bridge (or the Gloamwell's pool, or the mid lane)
    /// to the top lane, on either side, is close to the straight line.
    #[test]
    fn river_and_ledges_join_mid_and_the_top_lane() {
        let g = grid();
        let routes = [
            (
                "river by mid to the top bridge",
                vec2(2234., 2260.),
                vec2(510., 510.),
            ),
            (
                "river by mid to the top lane",
                vec2(2234., 2260.),
                vec2(450., 1990.),
            ),
            (
                "pool to the top lane",
                vec2(1760., 1760.),
                vec2(450., 1990.),
            ),
            (
                "mid bridge to the top lane",
                vec2(2400., 2400.),
                vec2(450., 1990.),
            ),
            (
                "mid lane to the top lane",
                vec2(1700., 3100.),
                vec2(450., 1990.),
            ),
            (
                "river by top to the top lane",
                vec2(1300., 1250.),
                vec2(450., 1700.),
            ),
            (
                "top lane to the pool",
                vec2(450., 1700.),
                vec2(1760., 1760.),
            ),
            (
                "medium camp to the bottom lane",
                vec2(2600., 3150.),
                vec2(2810., 4300.),
            ),
            (
                "river by bottom to the bottom lane",
                vec2(3300., 3200.),
                vec2(2900., 4300.),
            ),
        ];
        for (name, a, b) in routes {
            for (a, b) in [(a, b), (vec2(a.y, a.x), vec2(b.y, b.x))] {
                let a = g.nearest_open(a);
                assert!(g.walkable(b), "{name}: {b:?} closed");
                let ratio = walk(g, a, b) / a.distance(b);
                assert!(
                    ratio < 1.3,
                    "{name}: {a:?} to {b:?} walks {ratio:.2}x the straight line"
                );
            }
        }
    }

    /// Few walks between nearby open points go far out of their way (the map's open
    /// ground hangs together; before the river banks were opened, the islands removed
    /// and the ledges given three ramps each, 11% of these walks were over twice the
    /// straight line and 6% over three times).
    #[test]
    fn few_walks_go_far_out_of_their_way() {
        let g = grid();
        let mut seed = 12345u64;
        let mut rnd = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 33) as f32) / (1u64 << 31) as f32
        };
        let mut ratios = vec![];
        while ratios.len() < 4000 {
            let a = vec2(rnd() * SIZE, rnd() * SIZE);
            let b = a + Vec2::from_angle(rnd() * std::f32::consts::TAU) * (200. + rnd() * 500.);
            if g.walkable(a) && g.walkable(b) {
                ratios.push(walk(g, a, b) / a.distance(b));
            }
        }
        ratios.sort_by(|a, b| a.total_cmp(b));
        let over = |t: f32| ratios.iter().filter(|&&r| r > t).count() as f32 / ratios.len() as f32;
        let p90 = ratios[ratios.len() * 9 / 10];
        assert!(p90 < 1.8, "p90 detour {p90:.2}");
        assert!(over(2.) < 0.08, "{:.1}% over 2x", 100. * over(2.));
        assert!(over(3.) < 0.03, "{:.1}% over 3x", 100. * over(3.));
    }

    /// Every jungle footpath (both sides) is open from end to end and walks about as
    /// long as it is drawn, and every ledge ramp's foot is on a lane or a footpath: no
    /// path leads into the trees or up against a cliff.
    #[test]
    fn jungle_footpaths_lead_somewhere() {
        let g = grid();
        let mirror = |p: Vec2| vec2(p.y, p.x);
        let mut feet = vec![];
        for path in layout::camp_paths() {
            for side in [false, true] {
                let at = |p: Vec2| if side { mirror(p) } else { p };
                let mut drawn = 0.;
                for w in path.windows(2) {
                    drawn += w[0].distance(w[1]);
                    for k in 0..=40 {
                        let p = at(w[0].lerp(w[1], k as f32 / 40.));
                        assert!(g.walkable(p), "footpath {path:?} closed at {p:?}");
                    }
                }
                let (a, b) = (at(path[0]), at(*path.last().unwrap()));
                let len = walk(g, a, b);
                assert!(
                    len < drawn * 1.15 + 32.,
                    "footpath {path:?}: {len:.0} to walk, {drawn:.0} drawn"
                );
                feet.push(a);
                feet.push(b);
            }
        }
        for r in &layout::tiers::ramps()[6..] {
            let foot = r.c + r.dir * r.half_len;
            let on_lane = layout::lane_dist(foot) < 140.;
            let on_path = feet.iter().any(|f| f.distance(foot) < 40.);
            assert!(on_lane || on_path, "ramp {r:?} leads nowhere");
        }
    }

    /// Where a click on a cliff face or into a grove sends a walker: open ground on
    /// its own side, a short walk away (never round to the cliff's top or the grove's
    /// far side, as the open ground nearest the click once did).
    #[test]
    fn clicks_on_cliffs_and_groves_stop_on_this_side() {
        use layout::tiers::{high_sd, ramps};
        let g = grid();
        let mut n = 0;
        for k in 0..N * N {
            let p = center(k % N, k / N);
            if !layout::tiers::cliff_exact(p)
                || high_sd(p).abs() > 16.
                || ramps().iter().any(|r| r.c.distance(p) < 250.)
            {
                continue;
            }
            let e = vec2(4., 0.);
            let up = -vec2(
                high_sd(p + e) - high_sd(p - e),
                high_sd(p + e.perp()) - high_sd(p - e.perp()),
            )
            .normalize_or_zero();
            for d in [90., 150., 250.] {
                let from = p - up * d;
                if !g.walkable(from) || layout::tier_at(from) != layout::MID {
                    continue;
                }
                n += 1;
                let goal = g.reachable_goal(from, p);
                assert!(g.walkable(goal));
                assert_eq!(
                    layout::tier_at(goal),
                    layout::MID,
                    "{from:?} clicks the cliff at {p:?}: sent up to {goal:?}"
                );
                let ratio = walk(g, from, goal) / from.distance(p);
                assert!(
                    ratio < 2.2,
                    "{from:?} clicks the cliff at {p:?}: {ratio:.2}x the straight line"
                );
            }
        }
        assert!(n > 50, "only {n} cliff clicks tried");
        let mut seed = 777u64;
        let mut rnd = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 33) as f32) / (1u64 << 31) as f32
        };
        let mut ratios = vec![];
        while ratios.len() < 2000 {
            let c = vec2(rnd() * SIZE, rnd() * SIZE);
            if g.walkable(c) || !g.tree(c) {
                continue;
            }
            let a = c + Vec2::from_angle(rnd() * std::f32::consts::TAU) * (150. + rnd() * 250.);
            if !g.walkable(a) {
                continue;
            }
            let goal = g.reachable_goal(a, c);
            assert!(g.walkable(goal));
            assert!(
                goal.distance(c) <= a.distance(c),
                "{a:?} clicks the trees at {c:?}: sent to {goal:?}"
            );
            ratios.push(walk(g, a, goal) / a.distance(c));
        }
        ratios.sort_by(|a, b| a.total_cmp(b));
        let p90 = ratios[ratios.len() * 9 / 10];
        assert!(
            p90 < 1.7,
            "grove clicks: p90 walk {p90:.2}x the straight line"
        );
    }

    #[test]
    fn foliage_clicks_choose_a_forward_local_destination() {
        let g = grid();
        let open = vec2(2200., 2600.);
        assert!(g.walkable(open));
        assert_eq!(g.reachable_goal(open, open), open);
        let from = vec2(3312., 1552.);
        let click = vec2(3408., 1648.);
        assert!(g.walkable(from) && !g.walkable(click) && g.tree(click));
        let goal = g.reachable_goal(from, click);
        assert!(g.walkable(goal));
        assert!((goal - from).dot((click - from).normalize()) > 48.);
        let adjacent = g.nearest_open(from + (click - from).normalize() * 80.);
        let goal = g.reachable_goal(adjacent, click);
        assert!(
            goal.distance(adjacent) >= 15.,
            "collapsed onto the start: {adjacent:?} -> {goal:?}"
        );
        assert!((goal - adjacent).dot((click - adjacent).normalize()) > 0.);

        let near_edge = |from: Vec2, click: Vec2| {
            let back = from - click;
            let steps = (back.length() / 8.).ceil() as usize;
            (1..=steps)
                .map(|k| click + back * (k as f32 / steps as f32))
                .find(|&q| g.walkable(q))
                .unwrap_or(from)
        };
        let mut improved = 0;
        'search: for k in 0..N * N {
            let click = center(k % N, k / N);
            if g.walkable(click) || !g.tree(click) || layout::tiers::cliff_exact(click) {
                continue;
            }
            for n in 0..8 {
                let from = click - Vec2::from_angle(n as f32 * std::f32::consts::FRAC_PI_4) * 200.;
                if !g.walkable(from) {
                    continue;
                }
                let near = near_edge(from, click);
                let closest = g.nearest_open(click);
                if closest.distance(click) + 16. >= near.distance(click)
                    || closest.distance(click) > 3. * CELL
                    || g.path_length(from, closest) > 1.3 * from.distance(closest) + 3. * CELL
                {
                    continue;
                }
                let goal = g.reachable_goal(from, click);
                assert!(
                    goal.distance(click) + 8. < near.distance(click),
                    "ignored closer local ground: {from:?} -> {click:?}, near {near:?}, got {goal:?}"
                );
                assert!((goal - from).dot((click - from).normalize()) > 0.);
                improved += 1;
                if improved == 4 {
                    break 'search;
                }
            }
        }
        assert_eq!(improved, 4, "not enough closer-candidate fixtures");
    }

    /// A walk to within reach of a point ends at the nearest such open ground: below a
    /// cliff, short of the high ground, not round by a ramp. Tried below every cliff
    /// with open ground running straight up to its foot.
    #[test]
    fn walks_into_reach_stop_short_of_a_cliff() {
        use layout::tiers::{high_sd, ramps};
        let g = grid();
        let mut n = 0;
        for k in 0..N * N {
            let p = center(k % N, k / N);
            if !layout::tiers::cliff_exact(p)
                || high_sd(p).abs() > 16.
                || ramps().iter().any(|r| r.c.distance(p) < 250.)
            {
                continue;
            }
            let e = vec2(4., 0.);
            let up = -vec2(
                high_sd(p + e) - high_sd(p - e),
                high_sd(p + e.perp()) - high_sd(p - e.perp()),
            )
            .normalize_or_zero();
            let goal = p + up * 120.;
            if !g.walkable(goal) || layout::tier_at(goal) != layout::HIGH {
                continue;
            }
            for d in [150., 250.] {
                let from = p - up * d;
                if !g.walkable(from)
                    || layout::tier_at(from) != layout::MID
                    || !g.line_clear(from, p - up * 50.)
                {
                    continue;
                }
                n += 1;
                // the last open ground on the straight way up; in reach from there
                let foot = (0..200)
                    .map(|s| from + up * (4. * s as f32))
                    .take_while(|&q| g.walkable(q))
                    .last()
                    .unwrap();
                let reach = foot.distance(goal) + CELL;
                let path = g.path_within(from, goal, reach);
                let end = path.last().copied().unwrap_or(from);
                let (gap, tier) = (end.distance(goal), layout::tier_at(end));
                assert!(gap <= reach, "{from:?} ends {gap:.0} from {goal:?}");
                assert_eq!(tier, layout::MID, "{from:?} climbs to get near {goal:?}");
                let mut at = from;
                let mut len = 0.;
                for q in &path {
                    len += at.distance(*q);
                    at = *q;
                }
                let straight = from.distance(foot);
                assert!(
                    len < 1.3 * straight + 48.,
                    "{from:?} walks {len:.0} to get near {goal:?} ({straight:.0} straight)"
                );
            }
        }
        assert!(n >= 4, "only {n} cliffs tried");
    }
}
