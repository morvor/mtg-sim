//! Costs to attack or block (508.1g-j, 509.1d-f): the value of a cost, adding costs up, and
//! whether a player can pay a total cost with the resources a declaration says they have.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::model::{Color, Filter, ObjectId, PlayerId, State};

/// Some number of permanents matching a filter, among those the paying player controls: what
/// a cost sacrifices or taps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Objects {
    #[serde(default = "one")]
    pub count: u32,
    #[serde(default = "any_filter")]
    pub filter: Filter,
    /// Only permanents not declared as attackers or blockers in this declaration (Hollow
    /// Warrior: "an untapped creature you control not declared as an attacking or blocking
    /// creature this combat").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub not_declared: bool,
}

fn one() -> u32 {
    1
}

fn any_filter() -> Filter {
    Filter::Any
}

/// A cost (508.1h: "paying mana, tapping permanents, sacrificing permanents, discarding
/// cards, and so on"). JSON: a number is that much generic mana (`2` is `{"generic": 2}`);
/// otherwise an object whose fields all default to nothing:
/// `{"generic": 1, "colored": ["white"], "phyrexian": ["white"], "life": 2, "sacrifice":
/// [{"count": 2, "filter": {"subtype": "Island"}}], "tap": [{"filter": {"type": "creature"},
/// "not_declared": true}], "discard": 1, "other": ["return an enchantment you control to its
/// owner's hand"]}`.
///
/// `colored` lists one colored mana symbol per entry; `phyrexian` one Phyrexian symbol per
/// entry ({W/P}: one white mana or 2 life, 107.4f). An {X} in a combat cost always has its
/// value already (War Tax's and War Cadence's X is chosen as they're activated; Sphere of
/// Safety's is computed): write it into `generic`. `other` holds costs this crate doesn't
/// model (exile cards from your graveyard, return a permanent to hand): counted, and payable
/// only if the declaration's resources list them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Cost {
    #[serde(default, skip_serializing_if = "is_zero")]
    pub generic: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colored: Vec<Color>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub phyrexian: Vec<Color>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub life: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sacrifice: Vec<Objects>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tap: Vec<Objects>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub discard: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub other: Vec<String>,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CostFields {
    #[serde(default)]
    generic: u32,
    #[serde(default)]
    colored: Vec<Color>,
    #[serde(default)]
    phyrexian: Vec<Color>,
    #[serde(default)]
    life: u32,
    #[serde(default)]
    sacrifice: Vec<Objects>,
    #[serde(default)]
    tap: Vec<Objects>,
    #[serde(default)]
    discard: u32,
    #[serde(default)]
    other: Vec<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum CostJson {
    Generic(u32),
    Full(CostFields),
}

impl<'de> Deserialize<'de> for Cost {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Cost, D::Error> {
        Ok(match CostJson::deserialize(d)? {
            CostJson::Generic(n) => Cost::generic(n),
            CostJson::Full(f) => Cost {
                generic: f.generic,
                colored: f.colored,
                phyrexian: f.phyrexian,
                life: f.life,
                sacrifice: f.sacrifice,
                tap: f.tap,
                discard: f.discard,
                other: f.other,
            },
        })
    }
}

impl From<u32> for Cost {
    fn from(n: u32) -> Cost {
        Cost::generic(n)
    }
}

impl Cost {
    /// `n` generic mana.
    pub fn generic(n: u32) -> Cost {
        Cost {
            generic: n,
            ..Cost::default()
        }
    }
    /// `n` life.
    pub fn life(n: u32) -> Cost {
        Cost {
            life: n,
            ..Cost::default()
        }
    }
    /// Whether the cost asks for nothing ({0}): trivially payable, though still a cost the
    /// player may decline to pay (reading 26).
    pub fn is_zero(&self) -> bool {
        self.mana_symbols() == 0
            && self.life == 0
            && self.sacrifice.iter().all(|o| o.count == 0)
            && self.tap.iter().all(|o| o.count == 0)
            && self.discard == 0
            && self.other.is_empty()
    }
    /// The number of mana symbols: generic, colored and Phyrexian. For a cost of mana alone
    /// this is the mana it takes (what `max_payable` is compared with).
    pub fn mana_symbols(&self) -> u32 {
        self.generic + self.colored.len() as u32 + self.phyrexian.len() as u32
    }
    /// Whether the cost is generic mana only.
    pub fn is_generic_only(&self) -> bool {
        *self == Cost::generic(self.generic)
    }
    /// The sum of two costs.
    pub fn plus(&self, o: &Cost) -> Cost {
        let cat = |a: &Vec<Color>, b: &Vec<Color>| {
            let mut v = a.clone();
            v.extend(b.iter().copied());
            v.sort();
            v
        };
        let mut sacrifice = self.sacrifice.clone();
        sacrifice.extend(o.sacrifice.iter().cloned());
        let mut tap = self.tap.clone();
        tap.extend(o.tap.iter().cloned());
        let mut other = self.other.clone();
        other.extend(o.other.iter().cloned());
        Cost {
            generic: self.generic + o.generic,
            colored: cat(&self.colored, &o.colored),
            phyrexian: cat(&self.phyrexian, &o.phyrexian),
            life: self.life + o.life,
            sacrifice,
            tap,
            discard: self.discard + o.discard,
            other,
        }
    }
    /// The sum of many costs.
    pub fn sum<'a>(costs: impl IntoIterator<Item = &'a Cost>) -> Cost {
        costs
            .into_iter()
            .fold(Cost::default(), |acc, c| acc.plus(c))
    }
}

/// Mana a player can make for a cost (508.1i): one source of `amount` mana, each of one of
/// `colors` (no colors: colorless mana, which pays only generic costs). `permanent`, if
/// given, is the permanent tapped for it, which then can't also be tapped to pay a tap cost
/// (or make mana while it's a declared attacker without vigilance, 508.1f).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManaSource {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<Color>,
    #[serde(default = "one")]
    pub amount: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permanent: Option<ObjectId>,
}

/// What a player can pay with as costs are paid (508.1i-j, 509.1e-f). Life comes from the
/// state (119.4: a player can pay life only up to their life total); permanents to sacrifice
/// or tap come from the state (the permanents they control).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resources {
    pub player: PlayerId,
    #[serde(default)]
    pub mana: Vec<ManaSource>,
    /// Cards in hand (for discard costs).
    #[serde(default)]
    pub hand: u32,
    /// The `other` costs the player can pay, one entry per payment.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub other: Vec<String>,
}

/// Bipartite matching: can every slot get a distinct candidate it accepts?
fn matches_all(slots: &[Vec<usize>], candidates: usize) -> bool {
    let mut owner: Vec<Option<usize>> = vec![None; candidates];
    fn augment(
        s: usize,
        slots: &[Vec<usize>],
        owner: &mut Vec<Option<usize>>,
        seen: &mut Vec<bool>,
    ) -> bool {
        for &c in &slots[s] {
            if seen[c] {
                continue;
            }
            seen[c] = true;
            if owner[c].is_none_or(|o| augment(o, slots, owner, seen)) {
                owner[c] = Some(s);
                return true;
            }
        }
        false
    }
    (0..slots.len()).all(|s| {
        let mut seen = vec![false; candidates];
        augment(s, slots, &mut owner, &mut seen)
    })
}

/// Expands object costs into one slot per object, each listing the permanents (indices into
/// `pool`) that may fill it.
fn object_slots(state: &State, objs: &[Objects], pool: &[ObjectId]) -> Vec<Vec<usize>> {
    let mut slots = vec![];
    for o in objs {
        let ok: Vec<usize> = pool
            .iter()
            .enumerate()
            .filter(|(_, id)| state.permanent(**id).is_some_and(|p| o.filter.matches(p)))
            .map(|(i, _)| i)
            .collect();
        for _ in 0..o.count {
            slots.push(ok.clone());
        }
    }
    slots
}

/// Whether `player` can pay `cost` with `res` (508.1j: all of it; partial payments aren't
/// allowed). `declared` are the creatures in the declaration (they can't pay a
/// `not_declared` tap cost) and `tapped_by_attacking` the declared attackers without
/// vigilance (tapped as they attack, 508.1f, before costs are paid, 508.1h). Returns why
/// not.
pub fn payable(
    state: &State,
    player: PlayerId,
    cost: &Cost,
    res: &Resources,
    declared: &BTreeSet<ObjectId>,
    tapped_by_attacking: &BTreeSet<ObjectId>,
) -> Result<(), String> {
    if cost.discard > res.hand {
        return Err(format!(
            "discard {} with {} card(s) in hand",
            cost.discard, res.hand
        ));
    }
    let mut other = res.other.clone();
    for o in &cost.other {
        match other.iter().position(|x| x == o) {
            Some(i) => {
                other.remove(i);
            }
            None => return Err(format!("can't pay \"{o}\"")),
        }
    }
    let mine: Vec<ObjectId> = state
        .permanents
        .iter()
        .filter(|p| p.controller == player)
        .map(|p| p.id)
        .collect();
    // Sacrifices: distinct permanents (a permanent may also be tapped first, 508.1j: costs
    // are paid in any order).
    if !matches_all(&object_slots(state, &cost.sacrifice, &mine), mine.len()) {
        return Err("not enough permanents to sacrifice".into());
    }
    let life = state.player(player).map_or(0, |p| p.life);
    let untapped: Vec<ObjectId> = mine
        .iter()
        .copied()
        .filter(|id| {
            state.permanent(*id).is_some_and(|p| !p.tapped) && !tapped_by_attacking.contains(id)
        })
        .collect();
    // Each Phyrexian symbol is paid with its color or with 2 life (107.4f): try every split.
    let k = cost.phyrexian.len();
    let mut why = String::from("not enough mana or life");
    for mask in 0..(1u32 << k) {
        let with_life = mask.count_ones();
        let life_needed = cost.life as i64 + 2 * with_life as i64;
        if life_needed > 0 && life_needed > life {
            why = format!("{life_needed} life with a life total of {life}");
            continue;
        }
        let mut colored = cost.colored.clone();
        for (i, c) in cost.phyrexian.iter().enumerate() {
            if mask & (1 << i) == 0 {
                colored.push(*c);
            }
        }
        if mana_and_taps(
            state,
            cost,
            &colored,
            res,
            &untapped,
            declared,
            tapped_by_attacking,
        ) {
            return Ok(());
        }
        why = "not enough mana or untapped permanents".into();
    }
    Err(why)
}

/// Whether the mana symbols and the tap costs can be paid together: each tap slot takes a
/// distinct untapped permanent, a permanent tapped for a tap cost makes no mana, and each
/// mana symbol takes a distinct unit of mana of an allowed color.
fn mana_and_taps(
    state: &State,
    cost: &Cost,
    colored: &[Color],
    res: &Resources,
    untapped: &[ObjectId],
    declared: &BTreeSet<ObjectId>,
    tapped_by_attacking: &BTreeSet<ObjectId>,
) -> bool {
    let mut tap_slots: Vec<Vec<ObjectId>> = vec![];
    for o in &cost.tap {
        let ok: Vec<ObjectId> = untapped
            .iter()
            .copied()
            .filter(|id| !(o.not_declared && declared.contains(id)))
            .filter(|id| state.permanent(*id).is_some_and(|p| o.filter.matches(p)))
            .collect();
        for _ in 0..o.count {
            tap_slots.push(ok.clone());
        }
    }
    let sources: Vec<&ManaSource> = res
        .mana
        .iter()
        .filter(|m| {
            m.permanent
                .is_none_or(|p| !tapped_by_attacking.contains(&p))
        })
        .collect();
    // Choose the permanents tapped for tap costs (backtracking), then match mana.
    fn choose(
        i: usize,
        tap_slots: &[Vec<ObjectId>],
        used: &mut Vec<ObjectId>,
        check: &dyn Fn(&[ObjectId]) -> bool,
    ) -> bool {
        if i == tap_slots.len() {
            return check(used);
        }
        for id in &tap_slots[i] {
            if used.contains(id) {
                continue;
            }
            used.push(*id);
            if choose(i + 1, tap_slots, used, check) {
                return true;
            }
            used.pop();
        }
        false
    }
    let check = |used: &[ObjectId]| -> bool {
        let units: Vec<&Vec<Color>> = sources
            .iter()
            .filter(|m| m.permanent.is_none_or(|p| !used.contains(&p)))
            .flat_map(|m| std::iter::repeat_n(&m.colors, m.amount as usize))
            .collect();
        let mut slots: Vec<Vec<usize>> = colored
            .iter()
            .map(|c| {
                units
                    .iter()
                    .enumerate()
                    .filter(|(_, u)| u.contains(c))
                    .map(|(i, _)| i)
                    .collect()
            })
            .collect();
        for _ in 0..cost.generic {
            slots.push((0..units.len()).collect());
        }
        slots.len() <= units.len() && matches_all(&slots, units.len())
    };
    choose(0, &tap_slots, &mut vec![], &check)
}
