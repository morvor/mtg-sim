//! CR 601.2g-h: on random small boards, the payments offered for a cost are those that some way of
//! using the mana abilities there makes, each by what it costs, but for one that costs all of
//! another and more; none is offered if one costs nothing or if there's only one; the first is the
//! cheapest in the order of the register's `automatic-mana-payment`; and the one chosen is the one
//! made. What each permanent makes, and at what price, is written out by hand ([`ways`]) and every
//! combination is tried; nothing of the engine's payment planner is used. MTG_WHICH_SEED and
//! MTG_WHICH_BOARDS try other boards.

use crate::r105_util::card_from_text;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::mana_abilities::payments::MAX_OFFERED;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::collections::{BTreeMap, BTreeSet};

const ANY: &str = "WUBRG";

/// One way to use a permanent's mana abilities for one payment: the types each mana can be, the
/// life or damage it costs, and whether the permanent is sacrificed.
struct Way {
    makes: &'static [&'static str],
    life: i32,
    gone: bool,
}

fn way(makes: &'static [&'static str], life: i32, gone: bool) -> Way {
    Way { makes, life, gone }
}

const SOURCES: [&str; 14] = [
    "Wastes",
    "Swamp",
    "Caves of Koilos",
    "City of Brass",
    "Mana Confluence",
    "Nurturing Peatland",
    "Silent Clearing",
    "Ancient Tomb",
    "Lotus Petal",
    "Blood Pet",
    "Blood Vassal",
    "Tinder Wall",
    "Skull of Ramos",
    "Elves of Deep Shadow",
];

/// Those whose mana costs life, not damage: it doesn't matter which of them it's paid to.
fn pays_life(name: &str) -> bool {
    ["Mana Confluence", "Nurturing Peatland", "Silent Clearing"].contains(&name)
}

fn ways(name: &str) -> Vec<Way> {
    match name {
        "Wastes" => vec![way(&["C"], 0, false)],
        "Swamp" => vec![way(&["B"], 0, false)],
        // "{T}: Add {C}." "{T}: Add {W} or {B}. This land deals 1 damage to you."
        "Caves of Koilos" => vec![way(&["C"], 0, false), way(&["WB"], 1, false)],
        // "Whenever this land becomes tapped, it deals 1 damage to you." "{T}: Add one mana of
        // any color."
        "City of Brass" => vec![way(&[ANY], 1, false)],
        // "{T}, Pay 1 life: Add one mana of any color."
        "Mana Confluence" => vec![way(&[ANY], 1, false)],
        // "{T}, Pay 1 life: Add {B} or {G}." "... {W} or {B}."
        "Nurturing Peatland" => vec![way(&["BG"], 1, false)],
        "Silent Clearing" => vec![way(&["WB"], 1, false)],
        // "{T}: Add {C}{C}. This land deals 2 damage to you."
        "Ancient Tomb" => vec![way(&["C", "C"], 2, false)],
        // "{T}, Sacrifice this artifact: Add one mana of any color."
        "Lotus Petal" => vec![way(&[ANY], 0, true)],
        // "Sacrifice this creature: Add {B}." "... {B}{B}." "... {R}{R}."
        "Blood Pet" => vec![way(&["B"], 0, true)],
        "Blood Vassal" => vec![way(&["B", "B"], 0, true)],
        "Tinder Wall" => vec![way(&["R", "R"], 0, true)],
        // "{T}: Add {B}." "Sacrifice this artifact: Add {B}." Both can be used.
        "Skull of Ramos" => vec![
            way(&["B"], 0, false),
            way(&["B"], 0, true),
            way(&["B", "B"], 0, true),
        ],
        // "{T}: Add {B}. This creature deals 1 damage to you."
        "Elves of Deep Shadow" => vec![way(&["B"], 1, false)],
        n => panic!("{n}"),
    }
}

/// What a payment costs: how much of each kind of thing, and how it's told.
type Costs = BTreeMap<String, i32>;

fn told(what: &str, n: i32) -> String {
    match (what.split_once(' '), n) {
        (Some(("damage", from)), n) => format!("{n} damage {from}"),
        (Some(("sacrifice", name)), 1) => format!("sacrifice {name}"),
        (Some(("sacrifice", name)), n) => format!("sacrifice {n} × {name}"),
        _ => format!("pay {n} life"),
    }
}

/// The order of the register's `automatic-mana-payment`: what's lethal, how many permanents that
/// aren't made for their mana are given up, how much life, and how many that are.
fn price(costs: &Costs, life: i32) -> (bool, i32, i32, i32) {
    let of = |f: &dyn Fn(&str) -> bool| -> i32 {
        costs.iter().filter(|(k, _)| f(k)).map(|(_, n)| n).sum()
    };
    let petal = |k: &str| k == "sacrifice Lotus Petal";
    let lost = of(&|k| !k.starts_with("sacrifice"));
    let given = of(&|k| k.starts_with("sacrifice") && !petal(k));
    (lost > 0 && lost >= life, given, lost, of(&petal))
}

/// The life it can take to pay `symbols` and `generic` more mana, with different ones of `units`: 2
/// for each Phyrexian symbol that none of them pays (CR 107.4f). None if there's no way to.
fn pays(symbols: &[&str], generic: usize, units: &[&str]) -> BTreeSet<i32> {
    let Some((s, symbols)) = symbols.split_first() else {
        return (units.len() >= generic).then_some(0).into_iter().collect();
    };
    let mut life = BTreeSet::new();
    for i in 0..units.len() {
        let mut rest = units.to_vec();
        if rest.remove(i).contains(s.trim_end_matches("/P")) {
            life.extend(pays(symbols, generic, &rest));
        }
    }
    if s.ends_with("/P") {
        life.extend(pays(symbols, generic, units).iter().map(|n| n + 2));
    }
    life
}

/// What every payment costs, but for those that cost all of another and more.
fn payments(board: &[&str], symbols: &[&str], generic: usize) -> Vec<Costs> {
    let all: Vec<Vec<Way>> = board.iter().map(|n| ways(n)).collect();
    let mut choice = vec![0; all.len()];
    let mut found: Vec<Costs> = Vec::new();
    loop {
        // (0: not used.)
        let used = || {
            let used = (0..all.len()).filter(|i| choice[*i] > 0);
            used.map(|i| (board[i], &all[i][choice[i] - 1]))
        };
        let units: Vec<&str> = used().flat_map(|(_, w)| w.makes).copied().collect();
        for life in pays(symbols, generic, &units) {
            let mut costs = Costs::new();
            if life > 0 {
                costs.insert("life".to_string(), life);
            }
            for (name, w) in used() {
                let kind = match pays_life(name) {
                    true => "life".to_string(),
                    false => format!("damage from {name}"),
                };
                if w.life > 0 {
                    *costs.entry(kind).or_default() += w.life;
                }
                if w.gone {
                    *costs.entry(format!("sacrifice {name}")).or_default() += 1;
                }
            }
            found.push(costs);
        }
        let Some(i) = (0..all.len()).find(|i| choice[*i] < all[*i].len()) else {
            break;
        };
        choice[i] += 1;
        choice[..i].fill(0);
    }
    let within = |a: &Costs, b: &Costs| a.iter().all(|(k, n)| b.get(k).is_some_and(|m| n <= m));
    found.sort();
    found.dedup();
    let more = |c: &Costs| found.iter().any(|o| o != c && within(o, c));
    found.iter().filter(|c| !more(c)).cloned().collect()
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % n as u64) as usize
    }
}

#[test]
fn the_payments_offered_are_those_there_are() {
    cr!("107.4f", "601.2g", "601.2h", "605.3a");
    interp!(
        "automatic-mana-payment",
        "payments-offered",
        "made-for-its-mana",
        "questions-only-for-a-choice"
    );
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_WHICH_SEED").unwrap_or(1);
    let boards = from_env("MTG_WHICH_BOARDS").unwrap_or(500);
    let (mut asked, mut trivial, mut one, mut many) = (0, 0, 0, 0);
    let mut wrong: Vec<String> = Vec::new();
    for seed in first..first + boards {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            r.below(2);
        }
        let board: Vec<&str> = (0..1 + r.below(6))
            .map(|_| SOURCES[r.below(SOURCES.len())])
            .collect();
        let symbols: Vec<&str> = (0..1 + r.below(3))
            .map(|_| ["W", "B", "B", "R", "W/P", "B/P"][r.below(6)])
            .collect();
        let generic = r.below(3);
        // (Enough to pay life for all of them, but not always to survive that.)
        let phyrexian = symbols.iter().any(|s| s.ends_with("/P"));
        let life = if phyrexian || board.iter().any(|name| pays_life(name)) {
            20
        } else {
            [20, 1, 2, 3][r.below(4)]
        };
        let mut cost: String = symbols.iter().map(|s| format!("{{{s}}}")).collect();
        if generic > 0 {
            cost = format!("{{{generic}}}{cost}");
        }
        let on = format!("seed {seed}: {cost} with {board:?} at {life} life");
        let there = payments(&board, &symbols, generic);

        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let mine: Vec<ObjectId> = board.iter().map(|n| t.battlefield(P0, n)).collect();
        t.g.players[P0.idx()].life = life;
        let def = card_from_text("Test Rite", &cost, "Sorcery", None, "Draw a card.");
        t.library_top(P0, "Forest");
        let spell = t.custom(P0, def, Zone::Hand(P0));
        let answer = (there.len() > 1).then(|| r.below(there.len().min(MAX_OFFERED)));
        if let Some(k) = answer {
            t.answer(P0, DecisionKind::Payment, Answer::Index(k));
        }
        let cast = t.cast(P0, spell).try_go().is_ok();
        if cast == there.is_empty() {
            wrong.push(format!("cast: {cast}: {on}"));
        }
        if !cast {
            continue;
        }
        t.resolve_all();
        let offered: Vec<Vec<String>> = t
            .asked()
            .into_iter()
            .filter_map(|(_, d)| match d {
                Decision::ChoosePayment { options, .. } => {
                    Some(options.into_iter().map(|o| o.text).collect())
                }
                _ => None,
            })
            .collect();
        // What each of those there are would be called, its parts in any order.
        let parts = |text: &str| {
            let mut v: Vec<String> = text
                .replace(", and ", ", ")
                .replace(" and ", ", ")
                .split(", ")
                .map(str::to_string)
                .collect();
            v.sort();
            v
        };
        let called = |c: &Costs| {
            let mut v: Vec<String> = c.iter().map(|(k, n)| told(k, *n)).collect();
            v.sort();
            v
        };
        let made = if there.len() == 1 {
            trivial += there[0].is_empty() as u32;
            one += !there[0].is_empty() as u32;
            if !offered.is_empty() {
                wrong.push(format!("asked {offered:?} for {there:?}: {on}"));
            }
            &there[0]
        } else {
            asked += 1;
            let [options] = &offered[..] else {
                wrong.push(format!("asked {offered:?} for {there:?}: {on}"));
                continue;
            };
            let of = |text: &String| there.iter().find(|c| called(c) == parts(text));
            let known: Vec<Option<&Costs>> = options.iter().map(of).collect();
            if let Some(k) = known.iter().position(|c| c.is_none()) {
                wrong.push(format!("no such payment, {:?}: {on}", options[k]));
                continue;
            }
            let known: Vec<&Costs> = known.into_iter().flatten().collect();
            if known.len() != there.len().min(MAX_OFFERED) {
                wrong.push(format!("offered {options:?} of {there:?}: {on}"));
                continue;
            }
            many += (there.len() > MAX_OFFERED) as u32;
            let prices: Vec<_> = known.iter().map(|c| price(c, life)).collect();
            let least = there.iter().map(|c| price(c, life)).min();
            if !prices.is_sorted() || prices.first().copied() != least {
                wrong.push(format!("order: {options:?}: {on}"));
            }
            known[answer.unwrap_or(0)]
        };
        // It's the one made.
        let mut paid = Costs::new();
        for (o, name) in mine.iter().zip(&board) {
            if !t.on_battlefield(*o) {
                *paid.entry(format!("sacrifice {name}")).or_default() += 1;
            }
        }
        let gone = |c: &Costs| -> Costs {
            let of = |(k, _): &(&String, &i32)| k.starts_with("sacrifice");
            c.iter().filter(of).map(|(k, n)| (k.clone(), *n)).collect()
        };
        let lost = price(made, life).2;
        // (A player who dies of one source's damage isn't dealt another's.)
        let lost = lost.min(if t.has_lost(P0) {
            life - t.life(P0)
        } else {
            lost
        });
        if gone(made) != paid || life - t.life(P0) != lost {
            wrong.push(format!(
                "made {paid:?} and {} life, not {made:?}: {on}",
                life - t.life(P0)
            ));
        }
    }
    eprintln!(
        "{boards} boards: {trivial} costs paid with permanents tapped for mana, {one} at the only \
         price there was, {asked} asked about, {many} of them with more than are offered"
    );
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
}
