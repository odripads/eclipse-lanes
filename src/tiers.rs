//! Height tiers: the battlefield's high ground and low ground, shared by the sim (walking,
//! sight, uphill misses) and both clients (terrain heights, cliff faces, shading).
//!
//! - **Low** (`LOW`): the river and the round basins it runs through (`basins()`):
//!   Tharvok's pit and a pool at each Gloamwell spot.
//! - **Mid** (`MID`): lanes and jungle.
//! - **High** (`HIGH`): both bases, each on a plateau with a ramp where every lane climbs
//!   to it (the inner towers and the core stand up top), and two jungle plateaus per
//!   side, walkable ledges (`LEDGES`) each with three wide ramps: down to its side lane
//!   and into the jungle on either hand.
//!
//! Tiers meet at **cliffs**, which no one walks up or down (the walkability grid closes a
//! band `CLIFF_HALF` wide either side of every tier edge), and at **ramps**, walkable
//! slopes: the base and ledge ramps (`ramps()`), and the river's banks, which slope
//! gently into the water everywhere (`river_soft`) except round Tharvok's pit, whose cliff
//! rim is broken only where the river runs through and by one way in from each side's
//! jungle (`pit_ways_in`). Bridges carry the lanes over the river at mid height.
//!
//! Each tier edge is the zero line of a signed distance (negative inside): `high_sd` for
//! the plateaus, `low_sd` for the river. The sim reads the discrete tier from a grid baked
//! once (`tier_at`); the clients read the continuous height (`height`). The map is mirror
//! symmetric across the river (x and y swapped, Dawn for Dusk), so both sides get exactly
//! the same ground.
use super::*;
use std::sync::OnceLock;

pub const LOW: u8 = 0;
pub const MID: u8 = 1;
pub const HIGH: u8 = 2;
/// Ground height of each tier, in 2D elevation units (the 3D client draws 1 unit as
/// 0.032 m: the river bed 0.8 m below the lanes, the high ground 1.9 m above them).
pub const TIER_H: [f32; 3] = [-25., 0., 60.];
/// Half-width of the band either side of a tier edge that no one can stand in.
pub const CLIFF_HALF: f32 = 26.;
/// How far a ramp's side walls reach out past its edge.
const RAMP_WALL: f32 = 40.;
/// Half-width of the drawn cliff face (where the height changes tier).
pub const FACE: f32 = 11.;
/// Half-width of the river's low ground, from its centre line.
pub const RIVER_HALF: f32 = 96.;
/// Bridge decks (mid ground over the river): half-length along the crossing, half-width.
pub const BRIDGE_HALF_LEN: f32 = 128.;
pub const BRIDGE_HALF_W: f32 = 62.;
/// The base plateau: a disc round the core...
const BASE_R: f32 = 1000.;
/// ...with a tongue along each side lane out to its ramp, this wide either side of the lane.
const TONGUE_W: f32 = 230.;
/// How far from its base each side lane's ramp is centred (beyond the inner tower).
const SIDE_RAMP_AT: f32 = 1260.;
/// Lanes, jungle trails and the river keep this much mid ground clear of a jungle plateau.
const PLATEAU_LANE_CLEAR: f32 = 135.;
const PLATEAU_TRAIL_CLEAR: f32 = 72.;
const PLATEAU_RIVER_CLEAR: f32 = 155.;
/// ...and camp footpaths, camp clearings and Tharvok's pit keep this much (`camp_distance`).
const PLATEAU_CAMP_CLEAR: f32 = 72.;
/// Radius of Tharvok's pit, the low-ground basin round `sim::BOSS_PIT`.
pub const PIT_R: f32 = 360.;
/// Radius of the low-ground pool round each Gloamwell spot: its whole ring
/// (`sim::SHRINE_RADIUS`) lies on one tier, so all who contest it see each other.
pub const POOL_R: f32 = crate::sim::SHRINE_RADIUS + 20.;

/// The round basins of low ground the river runs through, (centre, radius): Tharvok's
/// pit, then the Gloamwell's two pools.
pub fn basins() -> [(Vec2, f32); 3] {
    let s = crate::sim::SHRINE_SPOTS;
    [
        (crate::sim::BOSS_PIT, PIT_R),
        (s[0], POOL_R),
        (s[1], POOL_R),
    ]
}

/// A walkable slope from `hi` (height at the top) down to `lo`, centred on `c`, running
/// down along `dir` for `half_len` either side of `c`, `half_w` wide either side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ramp {
    pub c: Vec2,
    pub dir: Vec2,
    pub half_len: f32,
    pub half_w: f32,
    pub upper: u8,
    pub lower: u8,
}

impl Ramp {
    /// (along, across) of `p` in the ramp's frame: along is -half_len at the top.
    pub fn local(&self, p: Vec2) -> (f32, f32) {
        let q = p - self.c;
        (q.dot(self.dir), q.perp_dot(self.dir))
    }
    /// 0 at the top of the ramp, 1 at the bottom.
    fn k(&self, t: f32) -> f32 {
        ((t + self.half_len) / (2. * self.half_len)).clamp(0., 1.)
    }
    /// The ramp's surface height at along-distance `t`.
    fn surface(&self, t: f32) -> f32 {
        let (hi, lo) = (TIER_H[self.upper as usize], TIER_H[self.lower as usize]);
        hi + (lo - hi) * self.k(t)
    }
    /// On the walkable ramp itself.
    pub fn on(&self, p: Vec2) -> bool {
        let (t, w) = self.local(p);
        t.abs() <= self.half_len && w.abs() <= self.half_w
    }
    fn mirrored(&self) -> Ramp {
        Ramp {
            c: mirror(self.c),
            dir: mirror(self.dir),
            ..*self
        }
    }
}

/// The same place on the other side of the river (Dawn's ground for Dusk's).
pub fn mirror(p: Vec2) -> Vec2 {
    vec2(p.y, p.x)
}

/// `p` folded onto Dawn's side of the river, so noise reads the same on both sides.
fn fold(p: Vec2) -> Vec2 {
    if p.x > p.y {
        mirror(p)
    } else {
        p
    }
}

fn lane_dir(lane: usize) -> Vec2 {
    (LANES[lane][1] - LANES[lane][0]).normalize()
}

/// Every ramp: three per base (one per lane), then one per walkable jungle ledge.
pub fn ramps() -> &'static [Ramp] {
    static R: OnceLock<Vec<Ramp>> = OnceLock::new();
    R.get_or_init(|| {
        let b = BASES[0];
        let dawn = [
            // top lane, mid lane, bottom lane: the cliff crosses the lane at the ramp centre
            Ramp {
                c: b + lane_dir(0) * SIDE_RAMP_AT,
                dir: lane_dir(0),
                half_len: 120.,
                half_w: 125.,
                upper: HIGH,
                lower: MID,
            },
            Ramp {
                c: b + lane_dir(1) * BASE_R,
                dir: lane_dir(1),
                half_len: 120.,
                half_w: 125.,
                upper: HIGH,
                lower: MID,
            },
            Ramp {
                c: b + lane_dir(2) * SIDE_RAMP_AT,
                dir: lane_dir(2),
                half_len: 120.,
                half_w: 125.,
                upper: HIGH,
                lower: MID,
            },
        ];
        let mut out: Vec<Ramp> = dawn.to_vec();
        out.extend(dawn.iter().map(Ramp::mirrored));
        let ledges: Vec<Ramp> = LEDGES.iter().flat_map(|l| l.ramps).collect();
        out.extend(ledges.iter().copied());
        out.extend(ledges.iter().map(Ramp::mirrored));
        out
    })
}

/// A walkable jungle ledge on Dawn's side (Dusk's is its mirror): the plateau it raises
/// and its ramps, wide slopes down to its side lane and into the jungle on either hand,
/// so the high ground is never more than a short walk from a way up. Its top is cleared
/// of trees.
#[derive(Clone, Copy, Debug)]
pub struct Ledge {
    pub plateau: usize,
    pub ramps: [Ramp; 3],
}

/// Half-width of a ledge ramp (each is 230 units wide).
const LEDGE_RAMP_W: f32 = 115.;

const fn ledge_ramp(c: Vec2, dir: Vec2) -> Ramp {
    Ramp {
        c,
        dir,
        half_len: 110.,
        half_w: LEDGE_RAMP_W,
        upper: HIGH,
        lower: MID,
    }
}

/// Dawn's ledges: the plateau beside the top lane and the one beside the bottom lane.
/// Each one's first ramp runs down to its side lane, the second and third into the
/// jungle (footpaths, `CAMP_PATHS`, run on from their feet): the top-side ledge's to the
/// Gloamwell's pool and the large camp, the bottom-side one's to the medium camp and
/// Tharvok's pit.
pub const LEDGES: [Ledge; 2] = [
    Ledge {
        plateau: 0,
        ramps: [
            ledge_ramp(vec2(600., 1990.), vec2(-1., 0.)),
            ledge_ramp(vec2(1262., 1905.), vec2(0.958, -0.287)),
            ledge_ramp(vec2(930., 2240.), vec2(0., 1.)),
        ],
    },
    Ledge {
        plateau: 2,
        ramps: [
            ledge_ramp(vec2(2810., 4128.), vec2(0., 1.)),
            ledge_ramp(vec2(2700., 3617.), vec2(-0.351, -0.936)),
            ledge_ramp(vec2(3174., 3934.), vec2(0.985, 0.174)),
        ],
    },
];

/// Plateau indices (into `PLATEAUS`) that are walkable ledges, both sides.
pub fn ledge_plateaus() -> [usize; 4] {
    let mirror_of = |k: usize| {
        let c = mirror(PLATEAUS[k].center);
        (0..PLATEAUS.len())
            .min_by(|&a, &b| {
                PLATEAUS[a]
                    .center
                    .distance(c)
                    .total_cmp(&PLATEAUS[b].center.distance(c))
            })
            .unwrap()
    };
    [
        LEDGES[0].plateau,
        LEDGES[1].plateau,
        mirror_of(LEDGES[0].plateau),
        mirror_of(LEDGES[1].plateau),
    ]
}

/// Where Tharvok's pit opens to each side's jungle: (centre, radius) of the gentle bank
/// that breaks its cliff rim, Dawn's (south-west) then Dusk's (north-east).
pub fn pit_ways_in() -> [(Vec2, f32); 2] {
    let pit = crate::sim::BOSS_PIT;
    let dawn = pit + vec2(-1., 1.).normalize() * PIT_R;
    [(dawn, 190.), (mirror(dawn), 190.)]
}

/// 0..1: how gentle the river's bank is at `p` (1 where it slopes, 0 on a cliff). The
/// river and the Gloamwell's pools slope gently into the water all along their banks,
/// so anyone can wade in or climb out anywhere the trees allow. Only Tharvok's pit keeps
/// a cliff rim, broken where the river's channel runs through it and by a way in from
/// each side's jungle (`pit_ways_in`).
pub fn river_soft(p: Vec2) -> f32 {
    let d = p.distance(crate::sim::BOSS_PIT);
    let rim = smoothstep(PIT_R + 90., PIT_R + 50., d) * smoothstep(PIT_R - 90., PIT_R - 50., d);
    if rim <= 0. {
        return 1.;
    }
    let channel = smoothstep(RIVER_HALF + 70., RIVER_HALF + 30., path_distance(p, &RIVER));
    let way_in = pit_ways_in()
        .iter()
        .map(|&(c, r)| smoothstep(r, r * 0.72, p.distance(c)))
        .fold(0., f32::max);
    1. - rim * (1. - channel.max(way_in))
}

/// On a bridge deck (mid ground over the river).
pub fn on_bridge(p: Vec2) -> bool {
    let along = vec2(
        std::f32::consts::FRAC_1_SQRT_2,
        -std::f32::consts::FRAC_1_SQRT_2,
    );
    (0..3).any(|l| {
        let q = p - LANES[l][2];
        q.dot(along).abs() <= BRIDGE_HALF_LEN && q.perp_dot(along).abs() <= BRIDGE_HALF_W
    })
}

/// Signed distance to Dawn's base plateau edge (negative on it).
fn dawn_base_sd(p: Vec2) -> f32 {
    let b = BASES[0];
    let r = ramps();
    // the disc round the core, its edge roughened away from the ramps
    let calm = r[..3]
        .iter()
        .map(|m| smoothstep(160., 340., p.distance(m.c)))
        .fold(1., f32::min);
    let rough = (noise(p.x * 0.011, p.y * 0.011, 701) - 0.5) * 70. * calm;
    let disc = p.distance(b) - BASE_R + rough;
    // tongues along the side lanes, ending in a round cap whose edge crosses the lane at
    // the ramp centre
    let tongue = |m: &Ramp| segment_distance(p, b, m.c - m.dir * TONGUE_W) - TONGUE_W + rough * 0.5;
    disc.min(tongue(&r[0])).min(tongue(&r[2]))
}

/// The ramps up onto jungle plateau `k` (none if it is not a ledge).
fn ledge_ramps(k: usize) -> &'static [Ramp] {
    static R: OnceLock<Vec<Vec<Ramp>>> = OnceLock::new();
    &R.get_or_init(|| {
        (0..PLATEAUS.len())
            .map(|k| {
                let pl = PLATEAUS[k];
                ramps()[6..]
                    .iter()
                    .filter(|r| ((r.c - r.dir * r.half_len - pl.center) / pl.radii).length() < 1.)
                    .copied()
                    .collect()
            })
            .collect()
    })[k]
}

/// How far the high ground reaches past each side of a ledge ramp, and past its top.
const LANDING_SIDE: f32 = 40.;
const LANDING_BACK: f32 = 60.;

/// Signed distance to the landing round the top half of ledge ramp `r`: the high ground
/// beside and behind it, so the cliff runs along the ramp's sides and meets it square
/// across its middle (the ramp cuts into the ledge rather than standing out of it).
fn landing_sd(r: &Ramp, p: Vec2) -> f32 {
    let (t, w) = r.local(p);
    let half = (r.half_len + LANDING_BACK) * 0.5;
    let d = vec2((t + half).abs() - half, w.abs() - (r.half_w + LANDING_SIDE));
    d.max(Vec2::ZERO).length() + d.x.max(d.y).min(0.)
}

/// Signed distance to jungle plateau `k`'s edge, kept clear of lanes, trails and river.
fn plateau_sd(p: Vec2, k: usize) -> f32 {
    let pl = PLATEAUS[k];
    let q = (p - pl.center) / pl.radii;
    let len = q.length().max(1e-3);
    let f = fold(p);
    let irregular = (noise(f.x * 0.018, f.y * 0.018, 301) - 0.5) * 0.16;
    // |q| - 1 over its gradient: about the distance to the ellipse
    let grad = (q / pl.radii).length() / len;
    let ellipse = (len + irregular - 1.) / grad.max(1e-6);
    let landings = ledge_ramps(k)
        .iter()
        .map(|r| landing_sd(r, p))
        .fold(f32::MAX, f32::min);
    ellipse
        .min(landings)
        .max(PLATEAU_LANE_CLEAR - lane_distance(p))
        .max(PLATEAU_TRAIL_CLEAR - trail_distance(p))
        .max(PLATEAU_RIVER_CLEAR - path_distance(p, &RIVER))
        .max(PLATEAU_CAMP_CLEAR - camp_distance(p))
}

/// Signed distance to the high ground's edge (negative on high ground).
pub fn high_sd(p: Vec2) -> f32 {
    let base = dawn_base_sd(p).min(dawn_base_sd(mirror(p)));
    (0..PLATEAUS.len()).fold(base, |sd, k| {
        // a plateau (with its ramps' landings) lies within this of its centre: skip the
        // far ones
        let pl = PLATEAUS[k];
        if (p - pl.center).length() - pl.radii.max_element() * 1.1 - 80. > sd {
            sd
        } else {
            sd.min(plateau_sd(p, k))
        }
    })
}

/// Signed distance to the low ground's edge (negative in the river or Tharvok's pit).
pub fn low_sd(p: Vec2) -> f32 {
    let f = fold(p);
    let n = (noise(f.x * 0.021, f.y * 0.021, 709) - 0.5) * 16.;
    let river = path_distance(p, &RIVER) - RIVER_HALF;
    let basin = basins()
        .iter()
        .map(|&(c, r)| p.distance(c) - r)
        .fold(f32::MAX, f32::min);
    river.min(basin) - n
}

/// The tier at `p`, worked out exactly (the sim reads the baked grid, `tier_at`).
pub fn tier_exact(p: Vec2) -> u8 {
    for r in ramps() {
        let (t, w) = r.local(p);
        if t.abs() <= r.half_len && w.abs() <= r.half_w {
            return if r.k(t) < 0.5 { r.upper } else { r.lower };
        }
    }
    if on_bridge(p) {
        return MID;
    }
    if high_sd(p) < 0. {
        HIGH
    } else if low_sd(p) < 0. {
        LOW
    } else {
        MID
    }
}

/// Ground no one can stand on: a cliff face (or a ramp's side wall).
pub fn cliff_exact(p: Vec2) -> bool {
    for r in ramps() {
        let (t, w) = r.local(p);
        if t.abs() <= r.half_len + 8. {
            if w.abs() <= r.half_w - 4. {
                return false;
            }
            // the walls either side of the ramp, but not at its foot (thicker than a
            // cell's diagonal, so the walkability grid closes them along any heading)
            if w.abs() <= r.half_w + RAMP_WALL && t < r.half_len - 30. {
                return true;
            }
        }
    }
    if on_bridge(p) {
        return false;
    }
    if high_sd(p).abs() < CLIFF_HALF {
        return true;
    }
    low_sd(p).abs() < CLIFF_HALF && river_soft(p) < 0.5
}

/// Ground height at `p` in 2D elevation units (tiers, cliff faces, ramps; no map rim).
pub fn height(p: Vec2) -> f32 {
    let up = smoothstep(FACE, -FACE, high_sd(p));
    let ls = low_sd(p);
    let soft = river_soft(p);
    let down = if soft > 0. {
        let cliff = smoothstep(FACE, -FACE, ls);
        cliff + (smoothstep(42., -42., ls) - cliff) * soft
    } else {
        smoothstep(FACE, -FACE, ls)
    };
    let mut h = TIER_H[1] + (TIER_H[2] - TIER_H[1]) * up + (TIER_H[0] - TIER_H[1]) * down;
    for r in ramps() {
        let (t, w) = r.local(p);
        const SIDE: f32 = 14.;
        if t.abs() > r.half_len + SIDE || w.abs() > r.half_w + SIDE {
            continue;
        }
        let lat = smoothstep(r.half_w + SIDE, r.half_w, w.abs());
        h += (r.surface(t) - h) * lat;
    }
    h
}

/// 0..1: how much of a cliff face `p` is on (1 on the face, 0 a few units off it), for
/// the clients' rock shading. Ramps and gentle banks are not faces.
pub fn face_weight(p: Vec2) -> f32 {
    let hs = smoothstep(FACE * 2.2, FACE * 0.6, high_sd(p).abs());
    let ls = smoothstep(FACE * 2.2, FACE * 0.6, low_sd(p).abs()) * (1. - river_soft(p));
    let mut f = hs.max(ls);
    for r in ramps() {
        if r.on(p) {
            let (_, w) = r.local(p);
            f *= smoothstep(r.half_w - 20., r.half_w, w.abs());
        }
    }
    f
}

/// Units may step from one tier to another at `p`: a ramp, a bridge or a gentle bank.
pub fn passage(p: Vec2) -> bool {
    ramps().iter().any(|r| {
        let (t, w) = r.local(p);
        t.abs() <= r.half_len + 24. && w.abs() <= r.half_w + 8.
    }) || on_bridge(p)
        || river_soft(p) > 0.
}

/// The six river-bank cells pinched by the original tree stamps.
pub const RIVER_BANK_CLEARINGS: [Vec2; 6] = [
    vec2(720., 816.),
    vec2(752., 816.),
    vec2(1392., 1520.),
    vec2(1744., 1968.),
    vec2(2672., 2736.),
    vec2(3056., 3088.),
];

/// Trees, rocks and shrubs may stand at `p`: their blocking stamp must clear every
/// usable ramp, its 96-unit foot approach and the six pinched river-bank cells. Ledge
/// tops and cliff faces keep their original bare margins.
pub fn keep_scenery(p: Vec2, stamp_radius: f32) -> bool {
    let near_ramp = ramps().iter().any(|r| {
        let (t, w) = r.local(p);
        let lo = -r.half_len - 8.;
        let hi = r.half_len + 8. + 96.;
        let along = if t < lo { lo - t } else { (t - hi).max(0.) };
        let across = (w.abs() - (r.half_w - 4.)).max(0.);
        along * along + across * across <= stamp_radius * stamp_radius
    });
    if near_ramp
        || RIVER_BANK_CLEARINGS
            .iter()
            .any(|q| p.distance(*q) <= stamp_radius || p.distance(vec2(q.y, q.x)) <= stamp_radius)
        || high_sd(p).abs() < FACE + 8.
        || low_sd(p).abs() < FACE + 4.
    {
        return false;
    }
    !ledge_plateaus().iter().any(|&k| plateau_sd(p, k) < 14.)
}

/// Cell size of the baked tier and cliff grids (sim units).
pub const GRID: f32 = 16.;
/// Cells per side of the baked grids.
pub const GRID_N: usize = (SIZE / GRID) as usize;

struct Baked {
    tier: Vec<u8>,
}

fn baked() -> &'static Baked {
    static B: OnceLock<Baked> = OnceLock::new();
    B.get_or_init(|| {
        let n = GRID_N;
        let tier = (0..n * n)
            .map(|k| {
                let p = vec2((k % n) as f32 + 0.5, (k / n) as f32 + 0.5) * GRID;
                tier_exact(p)
            })
            .collect();
        Baked { tier }
    })
}

/// The tier at `p` (a 16-unit grid baked once per process).
pub fn tier_at(p: Vec2) -> u8 {
    let n = GRID_N as i32;
    let i = ((p.x / GRID) as i32).clamp(0, n - 1) as usize;
    let j = ((p.y / GRID) as i32).clamp(0, n - 1) as usize;
    baked().tier[j * GRID_N + i]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bases_are_high_the_river_low_the_lanes_mid() {
        for team in 0..2 {
            let b = BASES[team];
            assert_eq!(tier_at(b), HIGH, "core");
            assert_eq!(tier_at(crate::contract::fountain(team)), HIGH, "fountain");
            for lane in 0..3 {
                assert_eq!(
                    tier_at(crate::sim::tower_pos(team, lane, 2)),
                    HIGH,
                    "base tower"
                );
                for tier in 0..2 {
                    assert_eq!(
                        tier_at(crate::sim::tower_pos(team, lane, tier)),
                        MID,
                        "outer/mid tower tier {tier}"
                    );
                }
            }
        }
        // the river away from its bridges is low
        assert_eq!(tier_at(vec2(1450., 1400.)), LOW);
        assert_eq!(tier_at(vec2(3300., 3260.)), LOW);
        // the bridges carry the lanes at mid height
        for l in 0..3 {
            assert_eq!(tier_at(LANES[l][2]), MID, "bridge {l}");
        }
        // mirror symmetric across the river
        let mut differ = 0;
        for k in 0..4000 {
            let p = vec2((k * 97 % 4800) as f32 + 3.3, (k * 389 % 4800) as f32 + 7.1);
            // the river's own bends are not symmetric: compare the ground away from it
            let river = |q: Vec2| path_distance(q, &RIVER);
            if river(p) < 330. || river(mirror(p)) < 330. {
                continue;
            }
            if tier_exact(p) != tier_exact(mirror(p)) {
                differ += 1;
            }
        }
        assert!(differ == 0, "{differ} points differ from their mirror");
    }

    /// The jungle camps' clearings and footpaths sit on clean mid ground (both sides),
    /// each footpath meets the river at a gentle bank, and Tharvok's pit is open low
    /// ground out past its leash with a gentle way in from each side's jungle.
    #[test]
    fn camps_stand_on_mid_ground_and_the_pit_is_open_low_ground() {
        for side in 0..2 {
            let at = |p: Vec2| if side == 0 { p } else { mirror(p) };
            for (c, r) in GLADES {
                // where the creatures stand is clean mid ground; the clearing (and the
                // camp's box) may end at the river's bank but never climbs onto high ground
                for k in 0..300 {
                    let a = k as f32 * 2.399;
                    let p =
                        at(c + vec2(a.cos(), a.sin()) * 120. * ((k as f32 + 0.5) / 300.).sqrt());
                    assert!(tier_exact(p) == MID && !cliff_exact(p), "camp {c:?}: {p:?}");
                }
                let half = crate::sim::CAMP_BOX;
                for k in 0..900 {
                    let q = vec2((k % 30) as f32, (k / 30) as f32) / 29. * 2. - Vec2::ONE;
                    let p = at(c + q * half);
                    let bank = low_sd(p) < CLIFF_HALF;
                    assert!(
                        tier_exact(p) != HIGH && (bank || !cliff_exact(p)),
                        "camp box {c:?}: {p:?}"
                    );
                }
                for k in 0..800 {
                    let a = k as f32 * 2.399;
                    let p = at(c + vec2(a.cos(), a.sin()) * r * ((k as f32 + 0.5) / 800.).sqrt());
                    let bank = low_sd(p) < CLIFF_HALF;
                    assert!(
                        tier_exact(p) != HIGH && (bank || !cliff_exact(p)),
                        "camp clearing {c:?}: {p:?}"
                    );
                }
            }
            for path in CAMP_PATHS {
                for w in path.windows(2) {
                    let steps = (w[0].distance(w[1]) / 8.) as usize;
                    for s in 0..=steps {
                        let p = at(w[0].lerp(w[1], s as f32 / steps as f32));
                        assert!(
                            !cliff_exact(p) && tier_exact(p) != HIGH,
                            "camp path at {p:?}"
                        );
                    }
                }
            }
        }
        let pit = crate::sim::BOSS_PIT;
        for k in 0..1200 {
            let a = k as f32 * 2.399;
            let p = pit
                + vec2(a.cos(), a.sin())
                    * (PIT_R - CLIFF_HALF - 10.)
                    * ((k as f32 + 0.5) / 1200.).sqrt();
            assert!(tier_exact(p) == LOW && !cliff_exact(p), "the pit at {p:?}");
        }
        // each Gloamwell ring lies wholly in its pool, with no cliff in or round it
        for s in crate::sim::SHRINE_SPOTS {
            for k in 0..600 {
                let a = k as f32 * 2.399;
                let p = s + vec2(a.cos(), a.sin())
                    * crate::sim::SHRINE_RADIUS
                    * ((k as f32 + 0.5) / 600.).sqrt();
                assert!(
                    tier_exact(p) == LOW && !cliff_exact(p),
                    "the Gloamwell ring at {p:?}"
                );
            }
            // its bank is gentle all round (where the river's own banks run on, they
            // keep their cliffs)
            for k in 0..64 {
                let a = k as f32 / 64. * std::f32::consts::TAU;
                let p = s + vec2(a.cos(), a.sin()) * (POOL_R + 40.);
                let river_bank = (path_distance(p, &RIVER) - RIVER_HALF).abs() < CLIFF_HALF + 16.;
                assert!(
                    river_bank || !cliff_exact(p),
                    "the Gloamwell pool's bank at {p:?}"
                );
            }
        }
        for side in [vec2(-1., 1.), vec2(1., -1.)] {
            // from the pit's floor straight out through its rim to the jungle: no cliff
            let dir = side.normalize();
            for s in 0..=60 {
                let p = pit + dir * (PIT_R * 0.5 + s as f32 * 8.);
                assert!(!cliff_exact(p), "the pit's {side:?} way in at {p:?}");
            }
        }
    }

    #[test]
    fn ramps_slope_from_tier_to_tier() {
        for r in ramps() {
            let top = r.c - r.dir * (r.half_len - 4.);
            let foot = r.c + r.dir * (r.half_len - 4.);
            assert!(
                (height(top) - TIER_H[r.upper as usize]).abs() < 4.,
                "top of {r:?}"
            );
            assert!(
                (height(foot) - TIER_H[r.lower as usize]).abs() < 4.,
                "foot of {r:?}"
            );
            assert!(!cliff_exact(r.c) && !cliff_exact(top) && !cliff_exact(foot));
        }
    }
}
