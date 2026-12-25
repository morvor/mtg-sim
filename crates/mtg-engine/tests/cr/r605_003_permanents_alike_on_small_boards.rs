//! CR 118.3, 119.4, 601.2g, 605.3a: on random small boards of a few kinds of permanents, some of
//! them there several times, whose mana abilities tap, sacrifice or exile others (or cost a player
//! at 3 life some of it), a spell is offered exactly when some way of using those pays for it, and
//! what's offered is then paid. The payment planner
//! tries only one of several permanents that are alike, and only some orders (register
//! `repeatable-mana-abilities-planned-per-activation` and
//! `mana-abilities-planned-with-the-objects-their-costs-take`). Here all are tried: what each
//! makes is written out by hand ([`abilities`]), and nothing of the planner is used.
//! MTG_ALIKE_SEED and MTG_ALIKE_BOARDS try other boards.

use crate::r105_util::card_from_text;
use mtg_engine::decision::Action;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::collections::BTreeSet;

const ANY: &str = "WUBRG";
const STAFF: &str = "Staff of Compleation";
const UNTAIDAKE: &str = "Untaidake, the Cloud Keeper";

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Creature,
    Elf,
    Goblin,
    Artifact,
}
use Kind::*;

fn kinds(name: &str) -> &'static [Kind] {
    match name {
        "Birchlore Rangers" | "Heritage Druid" | "Jaspera Sentinel" => &[Creature, Elf],
        "Llanowar Elves" | "Boreal Druid" => &[Creature, Elf],
        "Skirk Prospector" | "Goblin Piker" => &[Creature, Goblin],
        "Loam Dryad" | "Blood Pet" | "Basal Thrull" => &[Creature],
        "Ornithopter" => &[Creature, Artifact],
        "Springleaf Drum" | "Phyrexian Altar" | "Ashnod's Altar" => &[Artifact],
        "Krark-Clan Ironworks" | STAFF => &[Artifact],
        "Food Chain" | "Holdout Settlement" | "Crystal Vein" | "Tundra" | "Scrubland" => &[],
        "Swamp" | "Horizon Canopy" | UNTAIDAKE => &[],
        n => panic!("{n}"),
    }
}

/// The mana a mana ability makes.
enum Mana {
    /// For each mana, the types it can be: letters of "WUBRGC".
    Of(&'static [&'static str]),
    /// As much as the mana value of what's exiled for it and one, of one color (Food Chain).
    OneColor,
}

/// A mana ability: what its cost takes of its own permanent, and of others.
struct Makes {
    life: usize,
    taps: bool,
    goes: bool,
    /// The untapped permanents it taps: how many, and of which kind.
    tap: Option<(usize, Kind)>,
    /// The kind of the permanent it sacrifices or exiles.
    take: Option<Kind>,
    mana: Mana,
}

fn abilities(name: &str) -> Vec<Makes> {
    let a = |taps, goes, tap, take, mana| Makes {
        life: 0,
        taps,
        goes,
        tap,
        take,
        mana: Mana::Of(mana),
    };
    let tapped_for = |mana| a(true, false, None, None, mana);
    let costs_life = |life, mana| Makes {
        life,
        ..tapped_for(mana)
    };
    let with_a_creature = || a(true, false, Some((1, Creature)), None, &[ANY]);
    vec![match name {
        "Birchlore Rangers" => a(false, false, Some((2, Elf)), None, &[ANY]),
        "Heritage Druid" => a(false, false, Some((3, Elf)), None, &["G", "G", "G"]),
        "Loam Dryad" | "Jaspera Sentinel" | "Springleaf Drum" => with_a_creature(),
        "Holdout Settlement" => return vec![tapped_for(&["C"]), with_a_creature()],
        "Crystal Vein" => return vec![tapped_for(&["C"]), a(true, true, None, None, &["C", "C"])],
        "Llanowar Elves" => tapped_for(&["G"]),
        "Boreal Druid" => tapped_for(&["C"]),
        "Swamp" => tapped_for(&["B"]),
        "Tundra" => tapped_for(&["UW"]),
        "Scrubland" => tapped_for(&["BW"]),
        "Horizon Canopy" => costs_life(1, &["GW"]),
        STAFF => costs_life(2, &[ANY]),
        // (For a legendary spell.)
        UNTAIDAKE => costs_life(2, &["C", "C"]),
        "Skirk Prospector" => a(false, false, None, Some(Goblin), &["R"]),
        "Phyrexian Altar" => a(false, false, None, Some(Creature), &[ANY]),
        "Ashnod's Altar" => a(false, false, None, Some(Creature), &["C", "C"]),
        "Krark-Clan Ironworks" => a(false, false, None, Some(Artifact), &["C", "C"]),
        "Blood Pet" => a(false, true, None, None, &["B"]),
        "Basal Thrull" => a(true, true, None, None, &["B", "B"]),
        "Food Chain" => Makes {
            mana: Mana::OneColor,
            ..a(false, false, None, Some(Creature), &[])
        },
        _ => return Vec::new(),
    }]
}

fn mana_value(name: &str) -> usize {
    match name {
        "Ornithopter" => 0,
        "Goblin Piker" | "Basal Thrull" => 2,
        _ => 1,
    }
}

/// Those whose abilities take others.
const TAKERS: [&str; 11] = [
    "Birchlore Rangers",
    "Heritage Druid",
    "Loam Dryad",
    "Jaspera Sentinel",
    "Springleaf Drum",
    "Holdout Settlement",
    "Skirk Prospector",
    "Phyrexian Altar",
    "Ashnod's Altar",
    "Krark-Clan Ironworks",
    "Food Chain",
];
const OTHERS: [&str; 13] = [
    "Llanowar Elves",
    "Boreal Druid",
    "Goblin Piker",
    "Ornithopter",
    "Blood Pet",
    "Basal Thrull",
    "Swamp",
    "Crystal Vein",
    "Tundra",
    "Scrubland",
    "Horizon Canopy",
    STAFF,
    UNTAIDAKE,
];
/// ("1": mana of any type.)
const COSTS: [&str; 22] = [
    "B", "R", "GG", "WU", "BR", "CC", "11", "1W", "1BR", "WWU", "GGG", "BBB", "RRR", "CC1", "111",
    "WUBR", "GG1W", "BB11", "RR1W", "1111", "WUBRG", "11111",
];

/// The other parts of the spell's cost.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Besides {
    Nothing,
    Sacrifice,
    TapTwo,
    /// (One creature may be tapped and then sacrificed.)
    TapTwoAndSacrifice,
}

/// How things are while the spell is paid for: whether each permanent is tapped, `None` once
/// it's gone, the life left, and the mana made, each the types it can be.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct State {
    there: Vec<Option<bool>>,
    life: usize,
    pool: Vec<&'static str>,
}

/// Whether the mana `pool`, sorted, pays the symbols `cost`.
fn pays(pool: &[&str], cost: &str) -> bool {
    let Some(c) = cost.chars().next() else {
        return true;
    };
    let first = |i: &usize| *i == 0 || pool[*i] != pool[*i - 1];
    (0..pool.len()).filter(first).any(|i| {
        let mut left = pool.to_vec();
        let types = left.remove(i);
        (c == '1' || types.contains(c)) && pays(&left, &cost[1..])
    })
}

/// A small deterministic generator (xorshift).
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as usize % n
    }

    fn of<'a>(&mut self, names: &[&'a str]) -> &'a str {
        names[self.below(names.len())]
    }
}

#[derive(Debug)]
struct Board {
    names: Vec<&'static str>,
    cost: &'static str,
    besides: Besides,
}

impl Board {
    fn random(seed: u64) -> Board {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        r.below(2);
        let mut names = Vec::new();
        for k in 0..2 + r.below(3) {
            let taker = k == 0 || r.below(2) == 0;
            let name = r.of(if taker { &TAKERS } else { &OTHERS });
            let copies = 1 + r.below(3);
            names.extend(std::iter::repeat_n(name, copies));
        }
        names.truncate(6);
        // (It's legendary.)
        let mut one = false;
        names.retain(|n| *n != UNTAIDAKE || !std::mem::replace(&mut one, true));
        // (In any order: the planner takes them in the order they came in.)
        for i in (1..names.len()).rev() {
            names.swap(i, r.below(i + 1));
        }
        let besides = match r.below(8) {
            0 => Besides::Sacrifice,
            1 => Besides::TapTwo,
            2 => Besides::TapTwoAndSacrifice,
            _ => Besides::Nothing,
        };
        let cost = r.of(&COSTS);
        Board {
            names,
            cost,
            besides,
        }
    }

    /// What can be there after the ability `a` of permanent `i` is activated as things are.
    fn after(&self, s: &State, i: usize, a: &Makes) -> Vec<State> {
        let tapped = s.there[i].unwrap_or(true);
        if s.there[i].is_none() || a.taps && tapped || a.life > s.life {
            return Vec::new();
        }
        let mut now = s.clone();
        now.life -= a.life;
        if a.taps {
            now.there[i] = Some(true);
        }
        if a.goes {
            now.there[i] = None;
        }
        let of = |s: &State, kind: Kind, untapped: bool| -> Vec<usize> {
            let there = |j: &usize| s.there[*j].is_some_and(|t| !(untapped && t));
            let all = (0..self.names.len()).filter(there);
            all.filter(|j| kinds(self.names[*j]).contains(&kind))
                .collect()
        };
        // Each choice of what it taps.
        let mut ways = vec![now];
        let (n, kind) = a.tap.unwrap_or((0, Creature));
        for _ in 0..n {
            let each = ways.iter().flat_map(|s| {
                let choices = of(s, kind, true).into_iter();
                choices.map(|j| {
                    let mut s = s.clone();
                    s.there[j] = Some(true);
                    s
                })
            });
            ways = each.collect::<BTreeSet<State>>().into_iter().collect();
        }
        let mut out = Vec::new();
        for s in ways {
            let taken = match a.take {
                None => vec![None],
                Some(kind) => of(&s, kind, false).into_iter().map(Some).collect(),
            };
            for j in taken {
                let mut s = s.clone();
                if let Some(j) = j {
                    s.there[j] = None;
                }
                let made: Vec<Vec<&'static str>> = match a.mana {
                    Mana::Of(m) => vec![m.to_vec()],
                    Mana::OneColor => {
                        let n = 1 + j.map_or(0, |j| mana_value(self.names[j]));
                        let one = |c: &&'static str| vec![*c; n];
                        ["W", "U", "B", "R", "G"].iter().map(one).collect()
                    }
                };
                for m in made {
                    let mut s = s.clone();
                    s.pool.extend(m);
                    s.pool.sort();
                    out.push(s);
                }
            }
        }
        out
    }

    /// Whether the other parts of the cost can be paid as things are.
    fn besides_paid(&self, s: &State) -> bool {
        let creatures = (0..self.names.len())
            .filter(|i| s.there[*i].is_some() && kinds(self.names[*i]).contains(&Creature));
        let untapped = creatures.clone().filter(|i| s.there[*i] == Some(false));
        let (creatures, untapped) = (creatures.count(), untapped.count());
        match self.besides {
            Besides::Nothing => true,
            Besides::Sacrifice => creatures > 0,
            Besides::TapTwo | Besides::TapTwoAndSacrifice => untapped >= 2,
        }
    }

    /// Whether some way of using the mana abilities pays for the spell.
    fn payable(&self) -> bool {
        let start = State {
            there: vec![Some(false); self.names.len()],
            life: 3,
            pool: Vec::new(),
        };
        let mut seen = BTreeSet::from([start.clone()]);
        let mut todo = vec![start];
        while let Some(s) = todo.pop() {
            if self.besides_paid(&s) && pays(&s.pool, self.cost) {
                return true;
            }
            for (i, name) in self.names.iter().enumerate() {
                for s in abilities(name).iter().flat_map(|a| self.after(&s, i, a)) {
                    if seen.insert(s.clone()) {
                        todo.push(s);
                    }
                }
            }
        }
        false
    }

    /// Whether the engine offers the spell, and whether it's cast then.
    fn engine(&self) -> (bool, bool) {
        let any = self.cost.chars().filter(|c| *c == '1').count();
        let mut cost = match any {
            0 => String::new(),
            n => format!("{{{n}}}"),
        };
        for c in self.cost.chars().filter(|c| *c != '1') {
            cost.push_str(&format!("{{{c}}}"));
        }
        let tap =
            "As an additional cost to cast this spell, tap two untapped creatures you control.";
        let sacrifice = "As an additional cost to cast this spell, sacrifice a creature.";
        let text = match self.besides {
            Besides::Nothing => String::new(),
            Besides::Sacrifice => sacrifice.into(),
            Besides::TapTwo => tap.into(),
            Besides::TapTwoAndSacrifice => format!("{sacrifice}\n{tap}"),
        };
        let def = card_from_text(
            "Test Bear",
            &cost,
            "Legendary Creature — Bear",
            Some((2, 2)),
            &text,
        );
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.g.players[0].life = 3;
        for name in &self.names {
            t.battlefield(P0, name);
        }
        let card = t.custom(P0, def, Zone::Hand(P0));
        t.g.recompute();
        t.g.turn.priority = Some(P0);
        let method = CastMethod::Normal;
        let offered =
            t.g.legal_actions(P0)
                .contains(&Action::Cast { card, method });
        (offered, t.cast(P0, card).try_go().is_ok())
    }
}

#[test]
fn a_spell_is_offered_exactly_when_permanents_alike_pay_for_it_in_some_order() {
    cr!("118.3", "119.4", "601.2g", "605.3a");
    interp!("repeatable-mana-abilities-planned-per-activation");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_ALIKE_SEED").unwrap_or(1);
    let boards = from_env("MTG_ALIKE_BOARDS").unwrap_or(300);
    let mut paid = 0;
    let mut wrong: Vec<String> = Vec::new();
    for seed in first..first + boards {
        let b = Board::random(seed);
        let ((offered, cast), payable) = (b.engine(), b.payable());
        if (offered, cast) != (payable, payable) {
            wrong.push(format!(
                "offered {offered}, cast {cast}, payable {payable}: seed {seed}: {b:?}"
            ));
        }
        paid += payable as u32;
    }
    eprintln!("{boards} boards, {paid} spells paid for");
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
    if from_env("MTG_ALIKE_SEED").is_none() && boards == 300 {
        assert!(paid >= 60, "{paid}");
    }
}
