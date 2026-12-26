//! Costs of spells and abilities that mix hybrid and Phyrexian symbols, under colored and
//! generic reductions and a minimum total cost, against a brute force (CR 601.2b, 601.2f,
//! 602.2b, 118.7).

use mtg_engine::card::{CardDef, Layout};
use mtg_engine::decision::{Agent, Answer, Decision, PassiveAgent};
use mtg_engine::game::Game;
use mtg_engine::mana::ManaCost;
use mtg_engine::object::{Characteristics, Zone};
use mtg_engine::oracle::CompileContext;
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

    fn only_choice(&mut self, g: &Game, p: PlayerId, d: &Decision) {
        self.inner.only_choice(g, p, d);
    }
}

const LANDS: [&str; 6] = ["Plains", "Island", "Swamp", "Mountain", "Forest", "Wastes"];

const SYMBOLS: &[&str] = &[
    "{1}", "{2}", "{W}", "{B}", "{G}", "{W/B}", "{G/U}", "{R/G}", "{2/W}", "{2/B}", "{2/R}",
    "{C/W}", "{W/P}", "{B/P}", "{R/P}", "{W/B/P}", "{G/U/P}",
];

/// A nonhybrid cost: colored by letter ("C" for colorless), generic.
type Plain = (BTreeMap<char, u32>, u32);

#[derive(Clone, Debug)]
enum Red {
    /// Colored, only colored mana.
    Only(Vec<char>),
    /// A mana cost: colored or colorless mana the cost has none of (left) reduces its generic
    /// mana instead (CR 118.7b-d).
    Cost(Vec<char>, u32),
    Generic(u32),
}

/// Every way for a reduction to apply (which Phyrexian symbol a color takes is free). `phy`:
/// the colors each may still be paid with.
fn apply(c: &Plain, phy: &[(char, char)], r: &Red) -> Vec<Left> {
    let (letters, spills, generic) = match r {
        Red::Only(l) => (&l[..], false, 0),
        Red::Cost(l, n) => (&l[..], true, *n),
        Red::Generic(n) => (&[][..], false, *n),
    };
    let mut out = vec![(c.clone(), phy.to_vec())];
    for l in letters {
        let mut next = Vec::new();
        for (mut c, phy) in out {
            if let Some(n) = c.0.get_mut(l).filter(|n| **n > 0) {
                *n -= 1;
                next.push((c, phy));
                continue;
            }
            let mut any = false;
            for i in 0..phy.len() {
                if phy[i].0 == *l || phy[i].1 == *l {
                    let mut phy = phy.clone();
                    phy.remove(i);
                    next.push((c.clone(), phy));
                    any = true;
                }
            }
            if !any {
                c.1 = c.1.saturating_sub(u32::from(spills));
                next.push((c, phy));
            }
        }
        out = next;
    }
    for (c, _) in &mut out {
        c.1 = c.1.saturating_sub(generic);
    }
    out
}

/// A cost the reductions leave: its plain symbols, and its Phyrexian ones to be paid with mana.
type Left = (Plain, Vec<(char, char)>);

fn mana_of((c, phy): &Left) -> u32 {
    c.0.values().sum::<u32>() + c.1 + phy.len() as u32
}

/// The costs the reductions leave in any order with the least mana. `phy`: Phyrexian symbols
/// to be paid with mana (their colors).
fn least(c: &Plain, phy: &[(char, char)], reds: &[Red]) -> Vec<Left> {
    if reds.is_empty() {
        return vec![(c.clone(), phy.to_vec())];
    }
    let mut all = Vec::new();
    for i in 0..reds.len() {
        let mut rest = reds.to_vec();
        let r = rest.remove(i);
        for (c, phy) in apply(c, phy, &r) {
            all.extend(least(&c, &phy, &rest));
        }
    }
    only_least(all)
}

fn only_least(mut all: Vec<Left>) -> Vec<Left> {
    let least = all.iter().map(mana_of).min();
    all.retain(|l| Some(mana_of(l)) == least);
    all.sort();
    all.dedup();
    all
}

/// Whether mana of the types `spent`, and no other, pays `left` (and any mana it asks for
/// beyond that, for a minimum total cost).
fn pays(spent: &BTreeMap<char, u32>, (c, phy): &Left) -> bool {
    let mut spent = spent.clone();
    let mut take = |l: char, n: u32| match spent.get_mut(&l) {
        Some(have) if *have >= n => {
            *have -= n;
            true
        }
        _ => n == 0,
    };
    if !c.0.iter().all(|(l, n)| take(*l, *n)) {
        return false;
    }
    let Some((a, b)) = phy.first().copied() else {
        return spent.values().sum::<u32>() >= c.1;
    };
    [a, b].into_iter().any(|l| {
        let mut one: Plain = Default::default();
        one.0.insert(l, 1);
        let with = spent.get(&l).is_some_and(|n| *n > 0);
        let mut rest = spent.clone();
        if with {
            *rest.get_mut(&l).unwrap() -= 1;
        }
        let generic: Plain = (BTreeMap::new(), c.1);
        with && pays(&rest, &(generic, phy[1..].to_vec()))
    })
}

fn add(c: &mut Plain, half: &str) {
    match half {
        "{2}" => c.1 += 2,
        "{1}" => c.1 += 1,
        h => *c.0.entry(h.chars().nth(1).unwrap()).or_default() += 1,
    }
}

/// The costs that may be left with the answers given (hybrid symbols not asked about: the best
/// half), and the life paid for Phyrexian symbols.
fn expected(
    symbols: &[&str],
    said: &[(String, usize, Vec<String>)],
    reds: &[Red],
) -> (Vec<Left>, u32) {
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
    let mut all = Vec::new();
    for bits in 0..1u32 << free.len() {
        let mut c = base.clone();
        for (i, s) in free.iter().enumerate() {
            let inner = s.trim_matches(|c| c == '{' || c == '}');
            let (a, b) = inner.split_once('/').unwrap();
            let h = if bits >> i & 1 == 0 { a } else { b };
            add(&mut c, &format!("{{{h}}}"));
        }
        all.extend(least(&c, &phy, reds));
    }
    (only_least(all), life)
}

fn cleric(cost: &str) -> CardDef {
    let mana_cost = ManaCost::parse(cost);
    let colors = mana_cost.as_ref().map_or(ColorSet::NONE, |m| m.colors());
    let line = TypeLine::parse("Creature \u{2014} Cleric");
    CardDef::custom(Characteristics {
        name: "Test Cleric".into(),
        mana_cost,
        colors,
        card_types: line.card_types,
        subtypes: line.subtypes.into_iter().collect(),
        power: Some(1),
        toughness: Some(1),
        ..Default::default()
    })
}

/// Up to five symbols.
fn random_symbols(rng: &mut ChaCha8Rng) -> Vec<&'static str> {
    let count = rng.gen_range(1..=5);
    (0..count)
        .map(|_| SYMBOLS[rng.gen_range(0..SYMBOLS.len())])
        .collect()
}

/// P0, whose lands pay any cost of [`SYMBOLS`], does `act`, which costs `symbols`, reduced by
/// `reds`, and at least `min` mana, choosing the ways to pay it at random. What's wrong, if
/// anything is.
fn check(
    t: &mut TestGame,
    seed: u64,
    symbols: &[&str],
    reds: &[Red],
    min: u32,
    act: impl FnOnce(&mut TestGame) -> Result<(), String>,
) -> Option<String> {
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
    let r = act(t);
    let said = said.lock().unwrap().clone();
    let ways: Vec<String> = said
        .iter()
        .map(|(s, i, o)| format!("{s}: {}", o[*i]))
        .collect();
    let case = format!(
        "{seed}: {} {reds:?} at least {min}: {ways:?}",
        symbols.concat()
    );
    if let Err(e) = r {
        return Some(format!("{case}: {e}"));
    }
    let mut spent: BTreeMap<char, u32> = BTreeMap::new();
    for (l, land) in "WUBRGC".chars().zip(LANDS) {
        let lands = t.named_on_battlefield(land).into_iter();
        let tapped = lands.filter(|o| t.obj_now(*o).tapped).count() as u32;
        spent.insert(l, tapped);
    }
    let tapped: u32 = spent.values().sum();
    let life = (20 - t.life(P0)) as u32;
    let (left, want_life) = expected(symbols, &said, reds);
    let mana = left.first().map_or(0, mana_of).max(min);
    // As much mana as that, and of the colors announced.
    let right = (tapped, life) == (mana, want_life) && left.iter().any(|l| pays(&spent, l));
    (!right).then(|| {
        format!(
            "{case}: paid {spent:?}, {life} life; expected {mana} mana, {want_life} life: {left:?}"
        )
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
    let n = 250;
    let mut bad = Vec::new();
    for seed in 0..n {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let symbols = random_symbols(&mut rng);
        let mut t = TestGame::new(2);
        let mut reds = Vec::new();
        if rng.gen_bool(0.4) {
            t.answer(P0, DecisionKind::Option, Answer::Index(i));
            t.enter(P0, "Morophon, the Boundless");
            reds.push(Red::Only("WUBRG".chars().collect()));
        }
        for _ in 0..rng.gen_range(0..=2) {
            t.battlefield(P0, "Edgewalker");
            reds.push(Red::Only(vec!['W', 'B']));
        }
        for _ in 0..rng.gen_range(0..=2) {
            t.battlefield(P0, "Helm of Awakening");
            reds.push(Red::Generic(1));
        }
        let trinisphere = rng.gen_bool(0.25);
        if trinisphere {
            t.battlefield(P1, "Trinisphere");
        }
        for land in LANDS {
            t.lands(P0, land, 6);
        }
        t.set_step(P0, Step::PrecombatMain);
        t.settle();
        let card = t.custom(P0, cleric(&symbols.concat()), Zone::Hand(P0));
        let min = if trinisphere { 3 } else { 0 };
        bad.extend(check(&mut t, seed, &symbols, &reds, min, |t| {
            let r = t.cast(P0, card).try_go();
            r.map(|_| ()).map_err(|e| format!("{e:?}"))
        }));
    }
    assert!(bad.is_empty(), "{} of {n}: {bad:#?}", bad.len());
}

/// A permanent whose power-up ability costs `ability`: it costs `cost` less to activate the
/// turn the permanent entered (CR 702.193a-b).
fn powered_up(cost: &str, ability: &str) -> CardDef {
    let line = TypeLine::parse("Creature \u{2014} Hero");
    let ctx = CompileContext {
        card_name: "Test Hero",
        full_name: "Test Hero",
        type_line: &line,
        layout: Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    let text = format!("Power-up \u{2014} {ability}: You gain 1 life.");
    let compiled = mtg_engine::oracle::compile(&text, &ctx);
    assert!(compiled.unsupported.is_empty(), "{text}");
    CardDef::custom(Characteristics {
        name: "Test Hero".into(),
        mana_cost: ManaCost::parse(cost),
        card_types: line.card_types,
        subtypes: line.subtypes.into_iter().collect(),
        power: Some(1),
        toughness: Some(1),
        abilities: compiled.abilities.into(),
        ..Default::default()
    })
}

#[test]
fn mixed_costs_of_abilities_against_a_brute_force() {
    cr!("602.2b", "601.2b", "601.2f", "118.7b", "118.7c", "118.7d", "702.193b");
    let n = 150;
    let mut bad = Vec::new();
    for seed in 0..n {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let symbols = random_symbols(&mut rng);
        let letters: Vec<char> = (0..rng.gen_range(0..=4))
            .map(|_| ['W', 'U', 'B', 'R', 'G', 'C'][rng.gen_range(0..6)])
            .collect();
        let generic = rng.gen_range(0..=2);
        let own: String = letters.iter().map(|l| format!("{{{l}}}")).collect();
        let mut t = TestGame::new(2);
        for land in LANDS {
            t.lands(P0, land, 9);
        }
        t.set_step(P0, Step::PrecombatMain);
        let def = powered_up(&format!("{{{generic}}}{own}"), &symbols.concat());
        let hero = t.custom(P0, def, Zone::Battlefield);
        // Now, or before the game's first turn.
        let now = rng.gen_bool(0.8);
        t.g.objects[hero.0 as usize].entered_turn = if now { t.g.turn.number } else { 0 };
        let reds = if now {
            vec![Red::Cost(letters, generic)]
        } else {
            vec![]
        };
        bad.extend(check(&mut t, seed, &symbols, &reds, 0, |t| {
            let r = t.activate(P0, hero, 0, &[]);
            r.map(|_| ()).map_err(|e| format!("{e:?}"))
        }));
    }
    assert!(bad.is_empty(), "{} of {n}: {bad:#?}", bad.len());
}

/// Costs with Phyrexian symbols of one color and of two, with Edgewalker ("cost {W}{B} less"),
/// which removes a {W/B/P} announced to be paid with {B}: the other symbols are paid the way
/// announced for them. Its {W} takes a {W/P} before a {W/B/P} left open, which {B} takes.
#[test]
fn two_kinds_of_phyrexian_symbols() {
    cr!("107.4f", "601.2b", "601.2f");
    interp!("hybrid-half-for-a-reduction");
    // The answers to "How will you pay ...?": {R/P}, {W/P}: either way, the color, 2 life;
    // {W/B/P}: either way, {W}, {B}, 2 life.
    for (cost, said, mana, life) in [
        ("{W/B/P}{R/P}", vec![2, 1], 1, 0),
        ("{R/P}{W/B/P}{W/B/P}", vec![2, 2, 3], 0, 4),
        ("{W/B/P}{W/P}", vec![0, 1], 0, 0),
        ("{W/B/P}{B/P}", vec![0, 1], 0, 0),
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
