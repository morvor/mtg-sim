//! Costs that mix hybrid and Phyrexian symbols, under colored and generic reductions and a
//! minimum total cost, against a brute force (CR 601.2b, 601.2f, 118.7).

use mtg_engine::card::CardDef;
use mtg_engine::decision::{Agent, Answer, Decision, PassiveAgent};
use mtg_engine::game::Game;
use mtg_engine::mana::ManaCost;
use mtg_engine::object::{Characteristics, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{subtype_lists, CardType, ColorSet, TypeLine};

use mtg_engine::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Answers "How will you pay {S}?" at random and records the answers.
struct Payer {
    inner: Box<dyn Agent>,
    rng: ChaCha8Rng,
    said: Arc<Mutex<Vec<(String, usize, Vec<String>)>>>,
}

impl Agent for Payer {
    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        if let Decision::ChooseOption {
            prompt, options, ..
        } = d
        {
            if let Some(s) = prompt.strip_prefix("How will you pay ") {
                let i = self.rng.gen_range(0..options.len());
                self.said.lock().unwrap().push((
                    s.trim_end_matches('?').to_string(),
                    i,
                    options.clone(),
                ));
                return Answer::Index(i);
            }
            if prompt.starts_with("Apply the cost reductions") {
                return Answer::Index(0);
            }
        }
        self.inner.decide(g, p, d)
    }
}

const SYMBOLS: &[&str] = &[
    "{1}", "{2}", "{W}", "{B}", "{G}", "{W/B}", "{G/U}", "{R/G}", "{2/W}", "{2/B}", "{2/R}",
    "{C/W}", "{W/P}", "{B/P}", "{R/P}", "{W/B/P}", "{G/U/P}",
];

/// A nonhybrid cost: colored by letter ("C" for colorless), generic.
type Plain = (BTreeMap<char, u32>, u32);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Red {
    /// Colored, only colored mana.
    Only(&'static str),
    Generic(u32),
}

/// Every way for a reduction to apply (which Phyrexian symbol a color takes is free). `phy`:
/// the colors each may still be paid with.
fn apply(c: &Plain, phy: &[(char, char)], r: Red) -> Vec<(Plain, Vec<(char, char)>)> {
    let letters = match r {
        Red::Generic(n) => {
            let mut c = c.clone();
            c.1 = c.1.saturating_sub(n);
            return vec![(c, phy.to_vec())];
        }
        Red::Only(l) => l,
    };
    let mut out = vec![(c.clone(), phy.to_vec())];
    for l in letters.chars() {
        let mut next = Vec::new();
        for (c, phy) in out {
            if c.0.get(&l).is_some_and(|n| *n > 0) {
                let mut c = c.clone();
                *c.0.get_mut(&l).unwrap() -= 1;
                next.push((c, phy));
                continue;
            }
            let mut any = false;
            for i in 0..phy.len() {
                if phy[i].0 == l || phy[i].1 == l {
                    let mut phy = phy.clone();
                    phy.remove(i);
                    next.push((c.clone(), phy));
                    any = true;
                }
            }
            if !any {
                next.push((c, phy));
            }
        }
        out = next;
    }
    out
}

/// The least mana the reductions leave in any order. `phy`: Phyrexian symbols to be paid
/// with mana (their colors).
fn least(c: &Plain, phy: &[(char, char)], reds: &[Red]) -> u32 {
    if reds.is_empty() {
        return c.0.values().sum::<u32>() + c.1 + phy.len() as u32;
    }
    let mut best = u32::MAX;
    for i in 0..reds.len() {
        let mut rest = reds.to_vec();
        let r = rest.remove(i);
        for (c, phy) in apply(c, phy, r) {
            best = best.min(least(&c, &phy, &rest));
        }
    }
    best
}

fn add(c: &mut Plain, half: &str) {
    match half {
        "{2}" => c.1 += 2,
        "{1}" => c.1 += 1,
        h => *c.0.entry(h.chars().nth(1).unwrap()).or_default() += 1,
    }
}

/// The mana and the life the cost takes with the answers given (hybrid symbols not asked
/// about: the best half).
fn expected(symbols: &[&str], said: &[(String, usize, Vec<String>)], reds: &[Red]) -> (u32, u32) {
    let mut base: Plain = Default::default();
    let mut phy: Vec<(char, char)> = Vec::new();
    let mut life = 0;
    let mut said: Vec<(String, usize, Vec<String>)> = said.to_vec();
    let mut free: Vec<&str> = Vec::new();
    for s in symbols {
        let inner = s.trim_matches(|c| c == '{' || c == '}');
        let parts: Vec<&str> = inner.split('/').collect();
        if parts.len() == 1 {
            match inner {
                "1" => base.1 += 1,
                "2" => base.1 += 2,
                l => *base.0.entry(l.chars().next().unwrap()).or_default() += 1,
            }
            continue;
        }
        let answer = said.iter().position(|(q, _, _)| q == s);
        let answer = answer.map(|i| said.remove(i));
        if *parts.last().unwrap() == "P" {
            let (_, pick, options) = answer.expect("Phyrexian symbols are asked about");
            let colors: Vec<char> = parts[..parts.len() - 1]
                .iter()
                .map(|c| c.chars().next().unwrap())
                .collect();
            if options[pick] == "2 life" {
                life += 2;
            } else if let ['{', c, '}'] = options[pick].chars().collect::<Vec<_>>()[..] {
                // Announced to be paid with one of its colors (CR 601.2b): only that color.
                phy.push((c, c));
            } else {
                phy.push((colors[0], *colors.last().unwrap()));
            }
            continue;
        }
        match answer {
            Some((_, pick, options)) if pick > 0 => add(&mut base, &options[pick]),
            _ => free.push(s),
        }
    }
    // Every assignment of the free ones.
    let mut best = u32::MAX;
    for bits in 0..1u32 << free.len() {
        let mut c = base.clone();
        for (i, s) in free.iter().enumerate() {
            let inner = s.trim_matches(|c| c == '{' || c == '}');
            let (a, b) = inner.split_once('/').unwrap();
            let h = if bits >> i & 1 == 0 { a } else { b };
            add(&mut c, &format!("{{{h}}}"));
        }
        best = best.min(least(&c, &phy, reds));
    }
    (best, life)
}

fn cleric(cost: &str) -> CardDef {
    let mana_cost = ManaCost::parse(cost);
    let colors = mana_cost.as_ref().map_or(ColorSet::NONE, |m| m.colors());
    CardDef::custom(Characteristics {
        name: "Test Cleric".into(),
        mana_cost,
        colors,
        card_types: TypeLine::parse("Creature — Cleric").card_types,
        subtypes: TypeLine::parse("Creature — Cleric")
            .subtypes
            .into_iter()
            .collect(),
        power: Some(1),
        toughness: Some(1),
        ..Default::default()
    })
}

#[test]
fn mixed_costs_against_a_brute_force() {
    cr!("601.2b", "601.2f", "118.7");
    let i = subtype_lists()
        .creature
        .iter()
        .position(|x| x == "Cleric")
        .unwrap();
    let n: u64 = 250;
    let mut bad = Vec::new();
    for seed in 0..n {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let count = rng.gen_range(1..=5);
        let symbols: Vec<&str> = (0..count)
            .map(|_| SYMBOLS[rng.gen_range(0..SYMBOLS.len())])
            .collect();
        let mut t = TestGame::new(2);
        let mut reds = Vec::new();
        if rng.gen_bool(0.4) {
            t.answer(P0, DecisionKind::Option, Answer::Index(i));
            t.enter(P0, "Morophon, the Boundless");
            reds.push(Red::Only("WUBRG"));
        }
        for _ in 0..rng.gen_range(0..=2) {
            t.battlefield(P0, "Edgewalker");
            reds.push(Red::Only("WB"));
        }
        for _ in 0..rng.gen_range(0..=2) {
            t.battlefield(P0, "Helm of Awakening");
            reds.push(Red::Generic(1));
        }
        let trinisphere = rng.gen_bool(0.25);
        if trinisphere {
            t.battlefield(P1, "Trinisphere");
        }
        for land in ["Plains", "Island", "Swamp", "Mountain", "Forest", "Wastes"] {
            t.lands(P0, land, 6);
        }
        t.set_step(P0, Step::PrecombatMain);
        t.settle();
        let cost: String = symbols.concat();
        let card = t.custom(P0, cleric(&cost), Zone::Hand(P0));
        let said = Arc::new(Mutex::new(vec![]));
        {
            let mut agents = t.g.agents.0.lock().unwrap();
            let inner = std::mem::replace(&mut agents[0], Box::new(PassiveAgent));
            agents[0] = Box::new(Payer {
                inner,
                rng: ChaCha8Rng::seed_from_u64(seed ^ 0xabcdef),
                said: said.clone(),
            });
        }
        let r = t.cast(P0, card).try_go();
        let said = said.lock().unwrap().clone();
        if let Err(e) = r {
            bad.push(format!("{seed}: {cost} {reds:?} {said:?}: {e:?}"));
            continue;
        }
        let tapped =
            t.g.permanents()
                .filter(|o| o.controller == P0 && o.tapped && o.is(CardType::Land))
                .count() as u32;
        let life = (20 - t.life(P0)) as u32;
        let (mut mana, want_life) = expected(&symbols, &said, &reds);
        if trinisphere {
            mana = mana.max(3);
        }
        if (tapped, life) != (mana, want_life) {
            let said: Vec<String> = said
                .iter()
                .map(|(s, i, o)| format!("{s}: {}", o[*i]))
                .collect();
            bad.push(format!(
                "{seed}: {cost} {reds:?} trinisphere {trinisphere}: {said:?}: paid {tapped} mana, {life} life; expected {mana}, {want_life}"
            ));
        }
    }
    assert!(bad.is_empty(), "{} of {n}: {bad:#?}", bad.len());
}

/// Costs with Phyrexian symbols of one color and of two, with Edgewalker ("cost {W}{B} less"),
/// which removes a {W/B/P} announced to be paid with {B}: the other symbols are paid the way
/// announced for them.
#[test]
fn two_kinds_of_phyrexian_symbols() {
    cr!("107.4f", "601.2b", "601.2f");
    // The answers to "How will you pay ...?": {R/P}: either way, {R}, 2 life; {W/B/P}: either
    // way, {W}, {B}, 2 life.
    for (cost, said, mana, life) in [
        ("{W/B/P}{R/P}", vec![2, 1], 1, 0),
        ("{R/P}{W/B/P}{W/B/P}", vec![2, 2, 3], 0, 4),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Edgewalker");
        for land in ["Plains", "Swamp", "Mountain"] {
            t.lands(P0, land, 3);
        }
        t.set_step(P0, Step::PrecombatMain);
        let card = t.custom(P0, cleric(cost), Zone::Hand(P0));
        for i in said {
            t.answer(P0, DecisionKind::Option, Answer::Index(i));
        }
        t.cast(P0, card).go();
        let tapped =
            t.g.permanents()
                .filter(|o| o.controller == P0 && o.tapped && o.is(CardType::Land))
                .count();
        assert_eq!((tapped, 20 - t.life(P0)), (mana, life), "{cost}");
    }
}
