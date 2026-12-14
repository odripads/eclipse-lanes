//! World-space fog, minimap and clickable, screen-space unit plates.
use super::*;
use eclipse_lanes::{layout, nav};
use std::cell::RefCell;

struct Maps {
    terrain: Texture2D,
    fog: Texture2D,
    pixels: Image,
    last: Vec<u64>,
}
impl Maps {
    fn new() -> Self {
        let n = (nav::N * 2) as u16;
        let mut map = Image::gen_image_color(n, n, BLACK);
        for j in 0..n as u32 {
            for i in 0..n as u32 {
                let p = (vec2(i as f32, j as f32) + Vec2::splat(0.5)) * (SIZE / n as f32);
                let col = if layout::lane_dist(p) < 69. {
                    0xba9c68
                } else if layout::river_dist(p) < 89. {
                    0x2687a2
                } else if nav::grid().tree(p) {
                    if p.x > p.y {
                        0x392c48
                    } else {
                        0x183f34
                    }
                } else if !nav::grid().walkable(p) {
                    0x253739
                } else if layout::trail_dist(p) < 42. {
                    0x8c8a5e
                } else if p.x > p.y {
                    0x62526a
                } else {
                    0x487448
                };
                map.set_pixel(i, j, Color::from_hex(col));
            }
        }
        let terrain = Texture2D::from_image(&map);
        let pixels = Image::gen_image_color(vision::N as u16, vision::N as u16, BLACK);
        let fog = Texture2D::from_image(&pixels);
        terrain.set_filter(FilterMode::Linear);
        fog.set_filter(FilterMode::Linear);
        Self {
            terrain,
            fog,
            pixels,
            last: Vec::new(),
        }
    }
    fn update(&mut self, sight: &vision::Sight) {
        if self.last == sight.bits[0] {
            return;
        }
        self.last.clone_from(&sight.bits[0]);
        for (k, p) in self.pixels.get_image_data_mut().iter_mut().enumerate() {
            *p = [
                5,
                10,
                26,
                if sight.cell(0, k % vision::N, k / vision::N) {
                    0
                } else {
                    138
                },
            ];
        }
        self.fog.update(&self.pixels);
    }
}
thread_local! { static MAPS: RefCell<Maps> = RefCell::new(Maps::new()); }
pub fn preload() {
    MAPS.with(|_| ());
}

fn stretch(tex: &Texture2D, r: Rect) {
    draw_texture_ex(
        tex,
        r.x,
        r.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(r.size()),
            ..Default::default()
        },
    );
}

/// A soft, dark seam along the map boundary (fading both ways), so the
/// edge of the ground never reads as a hard, straight line.
fn map_edge() {
    const IN: f32 = 190.;
    const OUT: f32 = 150.;
    let seam = Color::from_rgba(18, 31, 28, 225);
    let clear = seam.with_alpha(0.);
    let (s, a, b) = (SIZE, IN, OUT);
    let mut vertices = Vec::with_capacity(32);
    let mut indices = Vec::with_capacity(48);
    let mut quad = |q: [(f32, f32); 4]| {
        let base = vertices.len() as u16;
        for (k, &(x, y)) in q.iter().enumerate() {
            vertices.push(Vertex::new(
                x,
                y,
                0.,
                0.,
                0.,
                if k < 2 { seam } else { clear },
            ));
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };
    for d in [a, -b] {
        quad([(0., 0.), (s, 0.), (s, d), (0., d)]);
        quad([(0., s), (s, s), (s, s - d), (0., s - d)]);
        quad([(0., 0.), (0., s), (d, s), (d, 0.)]);
        quad([(s, 0.), (s, s), (s - d, s), (s - d, 0.)]);
    }
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: None,
    });
}

#[derive(Debug)]
pub struct Plate {
    index: usize,
    rect: Rect,
    foot: Vec2,
    height: f32,
    radius: f32,
}

fn separate(mut r: Rect, placed: &[Plate], top: f32) -> Rect {
    // Place each plate at the closest free vertical interval. Keep hero
    // and structure anchors stable when the wave around them changes.
    let ideal = r.y.max(top);
    let (mut up, mut down) = (ideal, ideal);
    for _ in 0..=placed.len() {
        let mut changed = false;
        for b in placed {
            if r.right() + 2. < b.rect.x || r.x > b.rect.right() + 2. {
                continue;
            }
            for (dy, step) in [(&mut up, -1.), (&mut down, 1.)] {
                if *dy + r.h + 2. > b.rect.y && *dy < b.rect.bottom() + 2. {
                    *dy = if step < 0. {
                        b.rect.y - r.h - 2.
                    } else {
                        b.rect.bottom() + 2.
                    };
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    r.y = if up >= top && ideal - up <= down - ideal + 4. {
        up
    } else {
        down
    };
    r
}

impl Match {
    pub fn fog(&self) {
        MAPS.with(|maps| {
            let mut maps = maps.borrow_mut();
            maps.update(&self.g.inner.sight);
            stretch(&maps.fog, Rect::new(0., 0., SIZE, SIZE));
        });
        map_edge();
    }

    pub(super) fn minimap(&self) {
        panel(
            Rect::new(MAP.x - 5., MAP.y - 5., MAP.w + 10., MAP.h + 10.),
            INK,
            GOLD,
        );
        MAPS.with(|maps| {
            let maps = maps.borrow();
            stretch(&maps.terrain, MAP);
            stretch(&maps.fog, MAP);
        });
        let map = |p: Vec2| MAP.point() + p * (MAP.w / SIZE);
        let d = vec2(720., 450.) * self.zoom;
        let lo = map(self.cam - d).max(MAP.point());
        let hi = map(self.cam + d).min(MAP.point() + MAP.size());
        draw_rectangle_lines(
            lo.x,
            lo.y,
            hi.x - lo.x,
            hi.y - lo.y,
            2.,
            LIGHT.with_alpha(0.85),
        );
        // the side and hidden shops: a coin each
        for (site, at) in sim::SHOP_SITES {
            let p = map(at);
            draw_circle(p.x, p.y, 4., INK);
            draw_circle(p.x, p.y, 2.8, shop_colour(site));
        }
        for (i, u) in self.g.units.iter().enumerate().rev() {
            if u.hp <= 0. || self.g.hidden(i, 0) {
                continue;
            }
            let p = map(u.pos);
            let c = TEAM[u.team];
            match u.kind {
                Kind::Hero(h) => mm_hero(p, h, u.team, i == 0),
                Kind::Tower => mm_keep(p, u.team, false),
                Kind::Core => mm_keep(p, u.team, true),
                // Tharvok is the pit's mark (below)
                Kind::Boss => {}
                _ => draw_circle(p.x, p.y, 1.9, c),
            }
        }
        self.minimap_jungle();
        // Dawn's pings: a ring that widens and fades, in the colour of its call
        for p in self.g.pings(0) {
            let k = ((self.g.time - p.time) / sim::PING_LIFE).clamp(0., 1.);
            let (q, c) = (map(p.pos), ping_colour(p.kind));
            let wave = (k * 2.).fract();
            draw_circle_lines(q.x, q.y, 4. + 14. * wave, 2., c.with_alpha(1. - wave));
            draw_circle(q.x, q.y, 3., c.with_alpha(1. - k));
        }
        // the Gloamwell: a gem while it stands, a ring in the 12 s before it rises,
        // and each side's claim as an arc (the enemy's only while it is in sight)
        let g = &self.g;
        let sh = &g.inner.shrine;
        if sh.active || sh.next - g.time < 12. {
            let p = map(g.shrine_target());
            if sh.active {
                diamond(p, 8., INK);
                diamond(p, 6., SHRINE_C);
                for (t, frac) in self.shrine_claims() {
                    arc(p, 10., -1.571, std::f32::consts::TAU * frac, 2.5, TEAM[t]);
                }
            } else {
                let pulse = 0.45 + 0.25 * (g.time * 4.).sin();
                draw_circle_lines(p.x, p.y, 6., 1.5, SHRINE_C.with_alpha(pulse));
            }
        }
    }

    /// The jungle on the minimap (the Godot client's emblems): each camp's creature in a
    /// ring of the jungle's ochre (gold round the elder camps), sized by the camp, greyed
    /// once Dawn knows it is empty; and Tharvok's on his pit, bright while Dawn believes
    /// him up, greyed and crossed while he is down, both faded when nobody has looked into
    /// the pit for half a minute.
    pub(super) fn minimap_jungle(&self) {
        let g = &self.g;
        let map = |p: Vec2| MAP.point() + p * (MAP.w / SIZE);
        for (k, c) in g.inner.camps.iter().enumerate() {
            let kind = c.kind.min(MM_CAMP_R.len() - 1);
            icons::emblem(
                map(c.pos),
                MM_CAMP_R[kind],
                kind,
                camp_ring(kind),
                !g.camp_up(0, k),
                1.,
            );
        }
        let (up, seen) = g.boss_known(0);
        let fresh = g.sees(0, sim::BOSS_PIT) || g.time - seen < 30.;
        let a = if fresh { 1. } else { 0.55 };
        let p = map(sim::BOSS_PIT);
        icons::emblem(p, MM_PIT_R, icons::BOSS_EMBLEM, BOSS_C, !up, a);
        if !up {
            let k = MM_PIT_R * 0.5;
            draw_line(
                p.x - k,
                p.y - k,
                p.x + k,
                p.y + k,
                1.3,
                LIGHT.with_alpha(0.75 * a),
            );
            draw_line(
                p.x + k,
                p.y - k,
                p.x - k,
                p.y + k,
                1.3,
                LIGHT.with_alpha(0.75 * a),
            );
        }
    }

    /// Claim progress (0..1) per team that Dawn may know about.
    pub(super) fn shrine_claims(&self) -> Vec<(usize, f32)> {
        let g = &self.g;
        let sh = &g.inner.shrine;
        let seen = g.sees(0, g.shrine_target());
        (0..2)
            .filter(|&t| sh.claim[t] > 0. && (t == g.units[0].team || seen))
            .map(|t| (t, (sh.claim[t] / sim::SHRINE_CLAIM).min(1.)))
            .collect()
    }

    /// The Gloamwell on the ground, under the units: a glowing gem while it
    /// stands, with each side's claim around the ring (main.rs draws the ring).
    pub(super) fn shrine_ground(&self) {
        let g = &self.g;
        let sh = &g.inner.shrine;
        if !sh.active {
            return;
        }
        let p = g.shrine_target();
        let bob = (g.time * 2.2).sin() * 4.;
        draw_ellipse(p.x, p.y + 6., 46., 16., 0., Color::new(0., 0., 0., 0.3));
        draw_circle(p.x, p.y - 40. + bob, 40., SHRINE_C.with_alpha(0.12));
        let top = vec2(p.x, p.y - 74. + bob);
        let mid = vec2(p.x, p.y - 40. + bob);
        let bot = vec2(p.x, p.y - 12. + bob);
        let side = vec2(18., 0.);
        draw_triangle(top, mid - side, mid + side, icons::lighten(SHRINE_C, 0.35));
        draw_triangle(bot, mid - side, mid + side, SHRINE_C);
        draw_triangle(top, mid, mid + side, Color::new(1., 1., 1., 0.25));
        for (t, frac) in self.shrine_claims() {
            arc(
                p,
                sim::SHRINE_RADIUS + 10.,
                -1.571,
                std::f32::consts::TAU * frac,
                7.,
                TEAM[t],
            );
        }
    }

    pub fn plates(&self) -> Vec<Plate> {
        let mut out = Vec::with_capacity(28);
        for (i, u) in self.g.units.iter().enumerate() {
            if u.hp <= 0. || self.g.hidden(i, 0) {
                continue;
            }
            let foot = vec2(720., 450.) + (u.pos - self.cam) / self.zoom;
            let summon = self.g.summon_owner(i).is_some();
            let height = sprites::size(u.kind, summon).1 / self.zoom;
            if foot.x < 0. || foot.x > 1440. || foot.y < 55. || foot.y - height > 800. {
                continue;
            }
            let (w, h, r) = match u.kind {
                Kind::Hero(3 | 7) => (108., 32., 46.),
                Kind::Hero(_) => (108., 32., 31.),
                Kind::Core => (125., 13., 100.),
                Kind::Tower => (95., 12., 62.),
                _ if summon => (53., 8., 36.),
                _ => ((37. / self.zoom).clamp(26., 41.), 6., 19.),
            };
            let top = if !self.follow && foot.x > 550. && foot.x < 890. {
                119.
            } else {
                67.
            };
            let desired = Rect::new(foot.x - w * 0.5, foot.y - height - h - 6., w, h);
            if desired.bottom() < top && foot.y < top + 20. {
                continue;
            }
            let rect = separate(desired, &out, top);
            out.push(Plate {
                index: i,
                rect,
                foot,
                height,
                radius: r / self.zoom,
            });
        }
        out
    }

    pub fn pick(&self, plates: &[Plate], m: Vec2) -> Option<usize> {
        if MAP.contains(m) || self.on_hud(m) {
            return None;
        }
        if let Some(hit) = plates.iter().find(|b| b.rect.contains(m)) {
            return Some(hit.index);
        }
        plates
            .iter()
            .filter_map(|b| {
                let d = m - b.foot;
                let score = vec2(d.x / b.radius, (d.y + 0.45 * b.height) / (0.65 * b.height))
                    .length_squared();
                (score <= 1.).then_some((score, b.index))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, i)| i)
    }

    pub fn highlighted(&self, i: usize, hover: Option<usize>) -> Option<Color> {
        let u = &self.g.units[i];
        if hover == Some(i) {
            Some(LIGHT)
        } else if self.selected == Some(u.id) {
            Some(if self.g.deniable(0, i) {
                GOLD
            } else {
                TEAM[u.team]
            })
        } else if i == 0 {
            Some(GOLD.with_alpha(0.58))
        } else {
            None
        }
    }

    pub fn draw_plates(&self, ui: &Ui, plates: &[Plate], hover: Option<usize>) {
        set_camera(&view_camera(Rect::new(0., 0., 1440., 900.)));
        for b in plates {
            let i = b.index;
            let u = &self.g.units[i];
            let c = if i == 0 { GOLD } else { TEAM[u.team] };
            let r = b.rect;
            let marked = hover == Some(i) || self.selected == Some(u.id);
            let border = if marked { LIGHT } else { c.with_alpha(0.58) };
            if let Kind::Hero(h) = u.kind {
                panel(r, INK, border);
                let word = self
                    .status_word(i)
                    .unwrap_or(if i == 0 { "YOU" } else { HEROES[h] });
                ui.fit(
                    word,
                    r.x + 65.,
                    r.y + 13.,
                    14.,
                    if i == 0 { GOLD } else { LIGHT },
                    79.,
                );
                draw_rectangle(r.x + 3., r.y + 3., 21., 26., c.with_alpha(0.22));
                ui.mid(&u.level.to_string(), r.x + 13.5, r.y + 21., 14., LIGHT);
                bar(
                    Rect::new(r.x + 27., r.y + 16., r.w - 31., 7.),
                    u.hp / u.max_hp,
                    c,
                );
                bar(
                    Rect::new(r.x + 27., r.y + 25., r.w - 31., 3.),
                    u.mana / u.max_mana.max(1.),
                    BLUE,
                );
            } else {
                bar(
                    Rect::new(r.x + 1., r.y + 1., r.w - 2., r.h - 2.),
                    u.hp / u.max_hp,
                    c,
                );
                if marked {
                    draw_rectangle_lines(r.x - 1., r.y - 1., r.w + 2., r.h + 2., 2., LIGHT);
                }
                if self.g.invulnerable(i) {
                    diamond(vec2(r.x - 10., r.center().y), 8., INK);
                    diamond(vec2(r.x - 10., r.center().y), 6., GOLD);
                }
                if self.g.deniable(0, i) {
                    diamond(vec2(r.right() + 4., r.center().y), 4., INK);
                    diamond(vec2(r.right() + 4., r.center().y), 2.8, GOLD);
                }
            }
        }
        if let Some(i) = hover {
            let u = &self.g.units[i];
            if self.g.deniable(0, i) {
                ui.mid("DENY", ui.mouse.x, ui.mouse.y - 16., 16., GOLD);
            } else if u.kind == Kind::Core && self.g.invulnerable(i) {
                ui.mid(
                    "Destroy any inner tower to expose this core",
                    720.,
                    144.,
                    18.,
                    LIGHT,
                );
            }
        }
    }
}

/// A hero on the minimap: its face in a disc ringed in its team's colour (the player's
/// gold, a little larger).
fn mm_hero(p: Vec2, h: usize, team: usize, me: bool) {
    let rad = if me { 8.5 } else { 7.5 };
    draw_circle(p.x, p.y + 1.5, rad + 2.5, Color::new(0., 0., 0., 0.5));
    draw_circle(p.x, p.y, rad + 2., Color::new(0., 0., 0., 0.92));
    draw_circle(
        p.x,
        p.y,
        rad + 0.5,
        if me {
            GOLD
        } else {
            icons::lighten(TEAM[team], 0.1)
        },
    );
    let inner = rad - 1.4;
    draw_circle(p.x, p.y, inner, icons::darken(TEAM[team], 0.6));
    if !sprites::bust_disc(h, p, inner) {
        draw_circle(p.x, p.y, inner * 0.55, ACC[h]);
    }
}

/// Minimap emblem radii per camp kind (small, medium, large, elder), and the pit's.
const MM_CAMP_R: [f32; 4] = [4.0, 4.5, 5.0, 5.5];
const MM_PIT_R: f32 = 6.0;

/// A camp emblem's ring: the jungle's ochre, gold round the elder camps.
fn camp_ring(kind: usize) -> Color {
    if kind >= sim::CAMP_HARD {
        GOLD
    } else {
        TEAM[eclipse_lanes::contract::NEUTRAL]
    }
}

/// A tower (or, larger, a core) on the minimap: a crenellated keep in its team's colour.
fn mm_keep(p: Vec2, team: usize, core: bool) {
    let col = TEAM[team];
    let (w, h, merlons) = if core { (11., 8.5, 4) } else { (7.5, 6.5, 3) };
    let mw = (w - (merlons - 1) as f32) / merlons as f32;
    let top = p.y - h * 0.5;
    draw_rectangle(
        p.x - w * 0.5 - 1.5,
        top - 4.,
        w + 3.,
        h + 5.5,
        Color::new(0., 0., 0., 0.9),
    );
    draw_rectangle(p.x - w * 0.5, top, w, h, icons::darken(col, 0.12));
    draw_rectangle(p.x - w * 0.5, top, w, 1.5, icons::lighten(col, 0.35));
    for k in 0..merlons {
        draw_rectangle(
            p.x - w * 0.5 + k as f32 * (mw + 1.),
            top - 2.5,
            mw,
            2.5,
            icons::lighten(col, 0.12),
        );
    }
    if core {
        draw_rectangle(
            p.x - 1.5,
            p.y + 0.5,
            3.,
            h * 0.5 - 0.5,
            Color::new(0., 0., 0., 0.75),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every camp's emblem and the pit's sit inside the minimap, apart from each other and
    /// clear of the towers' keeps (about 6 px round), as the Godot probe checks its own.
    #[test]
    fn jungle_emblems_fit_the_minimap() {
        let map = |p: Vec2| MAP.point() + p * (MAP.w / SIZE);
        let mut spots: Vec<(Vec2, f32)> = sim::CAMPS
            .iter()
            .map(|&(p, kind)| (map(p), MM_CAMP_R[kind] + 2.2))
            .collect();
        spots.push((map(sim::BOSS_PIT), MM_PIT_R + 2.2));
        let g = Game::with_seed(0, 7);
        let keeps: Vec<Vec2> = g
            .units
            .iter()
            .filter(|u| matches!(u.kind, Kind::Tower))
            .map(|u| map(u.pos))
            .collect();
        assert!(!keeps.is_empty());
        for (a, &(p, r)) in spots.iter().enumerate() {
            assert!(
                p.x - r >= MAP.x
                    && p.y - r >= MAP.y
                    && p.x + r <= MAP.right()
                    && p.y + r <= MAP.bottom(),
                "emblem {a} at {p} outside the minimap"
            );
            for k in &keeps {
                assert!(
                    p.distance(*k) >= r + 6.,
                    "emblem {a} at {p} over the tower at {k}"
                );
            }
            for (b, &(q, rq)) in spots.iter().enumerate().skip(a + 1) {
                assert!(p.distance(q) - r - rq >= 1.5, "emblems {a} and {b} overlap");
            }
        }
    }
}
