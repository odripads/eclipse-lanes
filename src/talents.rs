//! Talent trees and the level 10-30 rewards.
//!
//! Every hero has four talent tiers, unlocked at hero levels 10, 15, 20 and 25
//! (`TALENT_LEVELS`). Each tier offers a left and a right talent; a talent pick
//! (`Ex::talent_points`, one per tier level) takes one side. At levels 27, 28, 29
//! and 30 the side passed over in tier 0, 1, 2 and 3 unlocks as well, so a level
//! 30 hero carries all eight. Each talent is a real `TalentEffect` the sim applies:
//! stats fold into `Game::hero_stats`, ability talents into the casts, summons and
//! status timers of that ability (through `State::spell_ctx`).
use super::*;

/// Hero level at which each talent tier opens.
pub const TALENT_LEVELS: [usize; 4] = [10, 15, 20, 25];

/// What a talent does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TalentEffect {
    Health(f32),
    Mana(f32),
    /// Attack damage.
    Damage(f32),
    Armor(f32),
    /// Attack speed as a fraction (0.2 = 20% faster).
    AttackSpeed(f32),
    /// Move speed, on top of the items' cap.
    MoveSpeed(f32),
    HpRegen(f32),
    ManaRegen(f32),
    /// Ability power.
    Power(f32),
    /// Basic-attack lifesteal fraction.
    Lifesteal(f32),
    /// Added to each of strength, agility and intelligence.
    Attributes(f32),
    /// Ability `slot` deals this fraction more damage.
    SpellDamage(usize, f32),
    /// Ability `slot`'s cooldown is this many seconds shorter.
    SpellCooldown(usize, f32),
    /// Ability `slot`'s stuns, roots, silences, slows, fears, taunts, hexes and
    /// buffs last this many seconds longer.
    SpellDuration(usize, f32),
    /// The hero's summons (treants, Spirit Bear, Familiars) gain this health...
    SummonHealth(f32),
    /// ...and this attack damage.
    SummonDamage(f32),
    /// Seconds off every respawn.
    Respawn(f32),
}

/// One talent: what the client shows and what it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Talent {
    pub label: &'static str,
    pub effect: TalentEffect,
}

/// The two talents of a tier: left (`side` 0) and right (`side` 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TalentPair {
    pub left: Talent,
    pub right: Talent,
}

impl TalentPair {
    pub fn side(&self, side: usize) -> &Talent {
        if side == 0 {
            &self.left
        } else {
            &self.right
        }
    }
}

use TalentEffect::*;

const fn t(label: &'static str, effect: TalentEffect) -> Talent {
    Talent { label, effect }
}

const fn pair(left: Talent, right: Talent) -> TalentPair {
    TalentPair { left, right }
}

/// Every hero's talent tree, in `HEROES` order, tiers at `TALENT_LEVELS`.
pub const TALENTS: [[TalentPair; 4]; 16] = [
    // ---- Windra
    [
        pair(t("+200 Health", Health(200.)), t("+20 Damage", Damage(20.))),
        pair(
            t("+0.6s Shackleshot", SpellDuration(0, 0.6)),
            t("+25% Powershot Dmg", SpellDamage(1, 0.25)),
        ),
        pair(
            t("+30% Attack Speed", AttackSpeed(0.3)),
            t("-4s Windrun Cooldown", SpellCooldown(2, 4.)),
        ),
        pair(
            t("+30% Focus Volley Dmg", SpellDamage(3, 0.3)),
            t("+25 Move Speed", MoveSpeed(25.)),
        ),
    ],
    // ---- Svardan
    [
        pair(
            t("+225 Health", Health(225.)),
            t("+1.5 Mana Regen", ManaRegen(1.5)),
        ),
        pair(
            t("+20% Great Cleave Dmg", SpellDamage(0, 0.2)),
            t("+6 Armor", Armor(6.)),
        ),
        pair(
            t("+0.4s Storm Hammer", SpellDuration(2, 0.4)),
            t("+35 Damage", Damage(35.)),
        ),
        pair(
            t("+2s God's Strength", SpellDuration(3, 2.)),
            t("-3s Storm Hammer Cooldown", SpellCooldown(2, 3.)),
        ),
    ],
    // ---- Rylith
    [
        pair(
            t("+1.5 Mana Regen", ManaRegen(1.5)),
            t("+150 Health", Health(150.)),
        ),
        pair(
            t("+25% Crystal Nova Dmg", SpellDamage(0, 0.25)),
            t("+40 Ability Power", Power(40.)),
        ),
        pair(
            t("+0.5s Frostbite", SpellDuration(2, 0.5)),
            t("-2s Crystal Nova Cooldown", SpellCooldown(0, 2.)),
        ),
        pair(
            t("+30% Glacial Comet Dmg", SpellDamage(3, 0.3)),
            t("-4s Arcane Mend Cooldown", SpellCooldown(1, 4.)),
        ),
    ],
    // ---- Tor
    [
        pair(t("+200 Health", Health(200.)), t("+4 Armor", Armor(4.))),
        pair(
            t("+0.4s Avalanche", SpellDuration(0, 0.4)),
            t("+25% Aftershock Dmg", SpellDamage(2, 0.25)),
        ),
        pair(
            t("-3s Avalanche Cooldown", SpellCooldown(0, 3.)),
            t("+40 Damage", Damage(40.)),
        ),
        pair(
            t("+25% Landslide Dmg", SpellDamage(3, 0.25)),
            t("+400 Health", Health(400.)),
        ),
    ],
    // ---- Mortessa
    [
        pair(
            t("+20 Damage", Damage(20.)),
            t("+15 Move Speed", MoveSpeed(15.)),
        ),
        pair(
            t("+25% Stifling Dagger Dmg", SpellDamage(1, 0.25)),
            t("+15% Lifesteal", Lifesteal(0.15)),
        ),
        pair(
            t("-3s Phantom Strike Cooldown", SpellCooldown(0, 3.)),
            t("+30% Attack Speed", AttackSpeed(0.3)),
        ),
        pair(
            t("+30% Deathmark Dmg", SpellDamage(3, 0.3)),
            t("+50 Damage", Damage(50.)),
        ),
    ],
    // ---- Embra
    [
        pair(
            t("+1.5 Mana Regen", ManaRegen(1.5)),
            t("+175 Health", Health(175.)),
        ),
        pair(
            t("+25% Dragonfire Dmg", SpellDamage(0, 0.25)),
            t("+0.3s Light Strike Array", SpellDuration(2, 0.3)),
        ),
        pair(
            t("+40 Ability Power", Power(40.)),
            t("-2s Ignite Cooldown", SpellCooldown(1, 2.)),
        ),
        pair(
            t("+30% Inferno Dmg", SpellDamage(3, 0.3)),
            t("-20s Inferno Cooldown", SpellCooldown(3, 20.)),
        ),
    ],
    // ---- Sylvarch
    [
        pair(
            t("+150 Health", Health(150.)),
            t("+1.5 Mana Regen", ManaRegen(1.5)),
        ),
        pair(
            t("+0.5s Sprout", SpellDuration(0, 0.5)),
            t("+300 Treant HP", SummonHealth(300.)),
        ),
        pair(
            t("+30 Treant Damage", SummonDamage(30.)),
            t("+40 Ability Power", Power(40.)),
        ),
        pair(
            t("+0.75s Overgrowth", SpellDuration(3, 0.75)),
            t("-20s Overgrowth Cooldown", SpellCooldown(3, 20.)),
        ),
    ],
    // ---- Mogrul
    [
        pair(t("+20 Damage", Damage(20.)), t("+200 Health", Health(200.))),
        pair(
            t("+25% Counter Helix Dmg", SpellDamage(0, 0.25)),
            t("+5 Armor", Armor(5.)),
        ),
        pair(
            t("+0.5s Berserker's Call", SpellDuration(2, 0.5)),
            t("+30% Attack Speed", AttackSpeed(0.3)),
        ),
        pair(
            t("-20s Culling Blade Cooldown", SpellCooldown(3, 20.)),
            t("+15% Lifesteal", Lifesteal(0.15)),
        ),
    ],
    // ---- Malvessa
    [
        pair(
            t("+1.5 Mana Regen", ManaRegen(1.5)),
            t("+150 Health", Health(150.)),
        ),
        pair(
            t("+25% Soul Drain Dmg", SpellDamage(0, 0.25)),
            t("+0.5s Hex", SpellDuration(1, 0.5)),
        ),
        pair(
            t("+0.4s Earth Spike", SpellDuration(2, 0.4)),
            t("+40 Ability Power", Power(40.)),
        ),
        pair(
            t("+30% Wraith Swarm Dmg", SpellDamage(3, 0.3)),
            t("-3s Hex Cooldown", SpellCooldown(1, 3.)),
        ),
    ],
    // ---- Kardun
    [
        pair(t("+20 Damage", Damage(20.)), t("+175 Health", Health(175.))),
        pair(
            t("+25% Scatter Shot Dmg", SpellDamage(0, 0.25)),
            t("+0.3s Clockwork Grenade", SpellDuration(1, 0.3)),
        ),
        pair(
            t("+30% Attack Speed", AttackSpeed(0.3)),
            t("+25% Shrapnel Dmg", SpellDamage(2, 0.25)),
        ),
        pair(
            t("+30% Big Bertha Dmg", SpellDamage(3, 0.3)),
            t("-20s Big Bertha Cooldown", SpellCooldown(3, 20.)),
        ),
    ],
    // ---- Shendra
    [
        pair(
            t("+15 Move Speed", MoveSpeed(15.)),
            t("+175 Health", Health(175.)),
        ),
        pair(
            t("+0.4s Magic Missile", SpellDuration(0, 0.4)),
            t("+25% Wave of Terror Dmg", SpellDamage(1, 0.25)),
        ),
        pair(
            t("+0.5s Shrike Cry", SpellDuration(2, 0.5)),
            t("+30 Damage", Damage(30.)),
        ),
        pair(
            t("-20s Nether Swap Cooldown", SpellCooldown(3, 20.)),
            t("+30% Magic Missile Dmg", SpellDamage(0, 0.3)),
        ),
    ],
    // ---- Tresdar
    [
        pair(t("+20 Damage", Damage(20.)), t("+200 Health", Health(200.))),
        pair(
            t("+25% Overwhelming Odds Dmg", SpellDamage(0, 0.25)),
            t("+5 Armor", Armor(5.)),
        ),
        pair(
            t("+30% Attack Speed", AttackSpeed(0.3)),
            t("-4s Press the Attack Cooldown", SpellCooldown(1, 4.)),
        ),
        pair(
            t("+1s Duel", SpellDuration(3, 1.)),
            t("+15% Lifesteal", Lifesteal(0.15)),
        ),
    ],
    // ---- Vitrael
    [
        pair(
            t("+1.5 Mana Regen", ManaRegen(1.5)),
            t("+150 Health", Health(150.)),
        ),
        pair(
            t("+0.4s Shardstrike", SpellDuration(0, 0.4)),
            t("+25% Shardstrike Dmg", SpellDamage(0, 0.25)),
        ),
        pair(
            t("+40 Ability Power", Power(40.)),
            t("-4s Glass Wall Cooldown", SpellCooldown(1, 4.)),
        ),
        pair(
            t("+30% Kinetic Field Dmg", SpellDamage(3, 0.3)),
            t("-15s Kinetic Field Cooldown", SpellCooldown(3, 15.)),
        ),
    ],
    // ---- Dazelle
    [
        pair(
            t("+1.5 Mana Regen", ManaRegen(1.5)),
            t("+175 Health", Health(175.)),
        ),
        pair(
            t("+25% Peal Dmg", SpellDamage(0, 0.25)),
            t("-4s Ward Chime Cooldown", SpellCooldown(1, 4.)),
        ),
        pair(
            t("+40 Ability Power", Power(40.)),
            t("-6s Hallowed Grave Cooldown", SpellCooldown(2, 6.)),
        ),
        pair(
            t("-20s Choir of Bells Cooldown", SpellCooldown(3, 20.)),
            t("+400 Health", Health(400.)),
        ),
    ],
    // ---- Bramgar
    [
        pair(t("+20 Damage", Damage(20.)), t("+225 Health", Health(225.))),
        pair(
            t("+45 Bear Damage", SummonDamage(45.)),
            t("+20% Attack Speed", AttackSpeed(0.2)),
        ),
        pair(
            t("+0.6s Savage Roar", SpellDuration(2, 0.6)),
            t("+400 Bear Health", SummonHealth(400.)),
        ),
        pair(
            t("+10s True Form", SpellDuration(3, 10.)),
            t("+15% Lifesteal", Lifesteal(0.15)),
        ),
    ],
    // ---- Vespera
    [
        pair(
            t("+1.5 Mana Regen", ManaRegen(1.5)),
            t("+175 Health", Health(175.)),
        ),
        pair(
            t("+300 Familiar HP", SummonHealth(300.)),
            t("+25% Soul Assumption Dmg", SpellDamage(1, 0.25)),
        ),
        pair(
            t("+15 Familiar Damage", SummonDamage(15.)),
            t("+2s Grave Chill", SpellDuration(0, 2.)),
        ),
        pair(
            t("+0.5s Stone Form", SpellDuration(3, 0.5)),
            t("-30s Summon Familiars Cooldown", SpellCooldown(3, 30.)),
        ),
    ],
];

/// Hero `h`'s talent tree (clamped into the table).
pub fn tree(h: usize) -> &'static [TalentPair; 4] {
    &TALENTS[h.min(TALENTS.len() - 1)]
}

impl Game {
    /// The talents hero unit `i` has active, by tier and side.
    pub fn active_talents(&self, i: usize) -> Vec<&'static Talent> {
        let Some(h) = self.hero_of(i) else {
            return vec![];
        };
        let picks = self.inner.ex[i].talents;
        let tree = tree(h);
        let mut out = vec![];
        for (tier, pair) in tree.iter().enumerate() {
            let p = picks[tier];
            if p & 1 != 0 {
                out.push(&pair.left);
            }
            if p & 2 != 0 {
                out.push(&pair.right);
            }
        }
        out
    }

    /// The sum `f` reads off hero unit `i`'s active talents (0 for other units).
    pub fn talent_sum(&self, i: usize, f: impl Fn(TalentEffect) -> f32) -> f32 {
        if i >= 10 || i >= self.inner.ex.len() || self.inner.ex[i].talents == [0; 4] {
            return 0.;
        }
        self.active_talents(i).iter().map(|t| f(t.effect)).sum()
    }

    /// Extra seconds hero `i`'s ability `slot` lasts (its stuns, slows, buffs).
    pub fn talent_duration(&self, i: usize, slot: usize) -> f32 {
        self.talent_sum(i, |e| match e {
            SpellDuration(s, v) if s == slot => v,
            _ => 0.,
        })
    }

    /// Fraction more damage hero `i`'s ability `slot` deals.
    pub fn talent_spell_damage(&self, i: usize, slot: usize) -> f32 {
        self.talent_sum(i, |e| match e {
            SpellDamage(s, v) if s == slot => v,
            _ => 0.,
        })
    }

    /// Seconds off hero `i`'s ability `slot` cooldown.
    pub fn talent_cooldown(&self, i: usize, slot: usize) -> f32 {
        self.talent_sum(i, |e| match e {
            SpellCooldown(s, v) if s == slot => v,
            _ => 0.,
        })
    }

    /// Health and attack damage hero `owner`'s summons gain from its talents.
    pub fn talent_summon(&self, owner: usize) -> (f32, f32) {
        (
            self.talent_sum(owner, |e| match e {
                SummonHealth(v) => v,
                _ => 0.,
            }),
            self.talent_sum(owner, |e| match e {
                SummonDamage(v) => v,
                _ => 0.,
            }),
        )
    }

    /// Move speed hero `i`'s talents add (beyond the items' cap).
    pub fn talent_speed(&self, i: usize) -> f32 {
        self.talent_sum(i, |e| match e {
            MoveSpeed(v) => v,
            _ => 0.,
        })
    }

    /// Seconds off hero `i`'s respawns.
    pub fn talent_respawn(&self, i: usize) -> f32 {
        self.talent_sum(i, |e| match e {
            Respawn(v) => v,
            _ => 0.,
        })
    }

    /// Extra seconds the ability being resolved now (`State::spell_ctx`) adds to a
    /// status it applies.
    pub(crate) fn ctx_duration(&self) -> f32 {
        match self.inner.spell_ctx {
            Some((i, slot)) => self.talent_duration(i, slot),
            None => 0.,
        }
    }

    /// The stats of unit `i`: its enabled items' (`item_stats`), then for heroes
    /// the attribute points of `ATTR_LEVELS` and the stat talents.
    pub fn hero_stats(&self, i: usize) -> ItemStats {
        let mut t = Self::item_stats(&self.effective_items(i));
        if i >= 10 || i >= self.inner.ex.len() {
            return t;
        }
        let e = &self.inner.ex[i];
        let sum = |f: fn(TalentEffect) -> f32| self.talent_sum(i, f);
        let attrs = e.bonus_attrs as f32
            + sum(|e| match e {
                Attributes(v) => v,
                _ => 0.,
            });
        if attrs > 0. {
            t.strength += attrs;
            t.agility += attrs;
            t.intelligence += attrs;
            t.health += attrs * ATTRIBUTE_STR.0;
            t.hp_regen += attrs * ATTRIBUTE_STR.1;
            t.attack_speed += attrs * ATTRIBUTE_AGI.0;
            t.armor += attrs * ATTRIBUTE_AGI.1;
            t.mana += attrs * ATTRIBUTE_INT.0;
            t.mana_regen += attrs * ATTRIBUTE_INT.1;
            t.power += attrs * ATTRIBUTE_INT.2;
        }
        if e.talents == [0; 4] {
            return t;
        }
        for tal in self.active_talents(i) {
            match tal.effect {
                Health(v) => t.health += v,
                Mana(v) => t.mana += v,
                Damage(v) => t.damage += v,
                Armor(v) => t.armor += v,
                AttackSpeed(v) => t.attack_speed += v,
                HpRegen(v) => t.hp_regen += v,
                ManaRegen(v) => t.mana_regen += v,
                Power(v) => t.power += v,
                Lifesteal(v) => t.lifesteal += v,
                _ => {}
            }
        }
        t
    }

    /// The rewards of hero `i` reaching its current level: an ability point,
    /// a talent pick, attribute points, or the passed-over side of a tier.
    pub(crate) fn level_reward(&mut self, i: usize) {
        let l = self.units[i].level;
        let before = self.inner.ex[i].talents;
        let e = &mut self.inner.ex[i];
        if POINT_LEVELS.contains(&l) {
            e.points += 1;
        }
        if TALENT_PICK_LEVELS.contains(&l) {
            e.talent_points += 1;
        }
        if ATTR_LEVELS.contains(&l) {
            e.bonus_attrs += ATTR_BONUS;
        }
        if let Some(tier) = TALENT_UNLOCK_LEVELS.iter().position(|&x| x == l) {
            if e.talents[tier] == 0 {
                // never picked: the pick it would have taken is moot now
                e.talent_points = e.talent_points.saturating_sub(1);
            }
            e.talents[tier] = 3;
        }
        if self.inner.ex[i].talents != before {
            self.talents_changed(i, before);
        }
    }

    /// Hero `i` may take side `side` (0 left, 1 right) of talent tier `tier` now.
    pub fn can_pick_talent(&self, i: usize, tier: usize, side: usize) -> bool {
        if i >= 10 || tier > 3 || side > 1 || self.hero_of(i).is_none() {
            return false;
        }
        let e = &self.inner.ex[i];
        self.units[i].level >= TALENT_LEVELS[tier] && e.talent_points > 0 && e.talents[tier] == 0
    }

    /// Hero `i` takes side `side` of talent tier `tier`, if it may.
    pub fn pick_talent_by(&mut self, i: usize, tier: usize, side: usize) -> bool {
        if !self.can_pick_talent(i, tier, side) {
            return false;
        }
        let before = self.inner.ex[i].talents;
        let e = &mut self.inner.ex[i];
        e.talents[tier] = 1 << side;
        e.talent_points -= 1;
        self.talents_changed(i, before);
        if let Some(h) = self.hero_of(i) {
            let label = tree(h)[tier].side(side).label;
            if self.is_human(i) {
                self.log(format!("{} takes {label}", HEROES[h]));
            }
        }
        true
    }

    /// The player (unit 0) takes a talent.
    pub fn pick_talent(&mut self, tier: usize, side: usize) -> bool {
        self.pick_talent_by(0, tier, side)
    }

    /// Hero `i`'s talents went from `before` to its current picks: refresh its
    /// stats and its living summons.
    fn talents_changed(&mut self, i: usize, before: [u8; 4]) {
        let h = self.hero_of(i).unwrap_or(0);
        let gained = |picks: [u8; 4], f: fn(TalentEffect) -> f32| -> f32 {
            let mut s = 0.;
            for (tier, pair) in tree(h).iter().enumerate() {
                if picks[tier] & 1 != 0 {
                    s += f(pair.left.effect);
                }
                if picks[tier] & 2 != 0 {
                    s += f(pair.right.effect);
                }
            }
            s
        };
        let now = self.inner.ex[i].talents;
        let hp_of = |e: TalentEffect| match e {
            SummonHealth(v) => v,
            _ => 0.,
        };
        let dmg_of = |e: TalentEffect| match e {
            SummonDamage(v) => v,
            _ => 0.,
        };
        let dhp = gained(now, hp_of) - gained(before, hp_of);
        let ddmg = gained(now, dmg_of) - gained(before, dmg_of);
        if dhp != 0. || ddmg != 0. {
            for j in FIRST_MINION..self.units.len() {
                if self.inner.ex[j].owner == Some(i) && self.alive(j) {
                    let u = &mut self.units[j];
                    u.max_hp += dhp;
                    u.hp = (u.hp + dhp.max(0.)).min(u.max_hp).max(1.);
                    u.damage += ddmg;
                }
            }
        }
        self.recompute(i);
    }

    /// Bots take their talents as soon as they may: the side `bot_talent_side`
    /// prefers.
    pub(crate) fn bot_pick_talents(&mut self, i: usize) {
        while self.inner.ex[i].talent_points > 0 {
            let Some(tier) = (0..4).find(|&t| {
                self.inner.ex[i].talents[t] == 0 && self.units[i].level >= TALENT_LEVELS[t]
            }) else {
                return;
            };
            let side = self.bot_talent_side(i, tier);
            if !self.pick_talent_by(i, tier, side) {
                return;
            }
        }
    }

    /// Which side a bot takes in `tier`: supports lean to survival and mana,
    /// cores to damage; otherwise a seeded coin keeps lineups varied.
    fn bot_talent_side(&self, i: usize, tier: usize) -> usize {
        let h = self.hero_of(i).unwrap_or(0);
        let pair = &tree(h)[tier];
        let support = self.inner.ex[i].role.is_support();
        let score = |e: TalentEffect| -> i32 {
            match e {
                Health(_) | Armor(_) | ManaRegen(_) | HpRegen(_) | Mana(_) => {
                    if support {
                        3
                    } else {
                        1
                    }
                }
                Damage(_) | AttackSpeed(_) | Lifesteal(_) => {
                    if support {
                        0
                    } else {
                        3
                    }
                }
                SpellDamage(..) | SpellDuration(..) | Power(_) => 2,
                SummonHealth(_) | SummonDamage(_) => 2,
                SpellCooldown(..) | MoveSpeed(_) | Attributes(_) | Respawn(_) => 1,
            }
        };
        let (l, r) = (score(pair.left.effect), score(pair.right.effect));
        if l != r {
            return usize::from(r > l);
        }
        ((self.inner.seed as usize).wrapping_add(i * 7 + tier * 3)) % 2
    }
}
