use macroquad::prelude::*;
pub const SIZE: f32=4800.;
pub const BASES:[Vec2;2]=[vec2(320.,4480.),vec2(4480.,320.)];
pub const LANES:[[Vec2;5];3]=[
[BASES[0],vec2(450.,2475.),vec2(510.,510.),vec2(2475.,450.),BASES[1]],
[BASES[0],vec2(1360.,3440.),vec2(2400.,2400.),vec2(3440.,1360.),BASES[1]],
[BASES[0],vec2(2325.,4350.),vec2(4290.,4290.),vec2(4350.,2325.),BASES[1]]
];
pub const HEROES: [&str; 3] = ["Veyra", "Mordren", "Aethra"];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Hero(usize),
    Melee,
    Ranged,
    Tower,
    Core,
}
#[derive(Clone, Debug)]
pub struct Unit {
    pub id: usize,
    pub team: usize,
    pub kind: Kind,
    pub pos: Vec2,
    pub facing: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub mana: f32,
    pub max_mana: f32,
    pub range: f32,
    pub damage: f32,
    pub level: usize,
    pub gold: usize,
    pub kills: usize,
    pub deaths: usize,
    pub cs: usize,
    pub respawn: f32,
    pub cd: [f32; 4],
    pub items: [usize; 6],
    // simulation may use parallel private state in Game.inner
}
pub struct Fx {
    pub from: Vec2,
    pub to: Vec2,
    pub radius: f32,
    pub team: usize,
    pub life: f32,
    pub duration: f32,
    pub kind: usize,
} // kind 0 basic attack, 1..4 QWER, 5 heal, 6 death
pub struct Game {
    pub units: Vec<Unit>,
    pub time: f32,
    pub winner: Option<usize>,
    pub effects: Vec<Fx>,
    pub score: [usize; 2],
    pub inner: crate::sim::State,
}
