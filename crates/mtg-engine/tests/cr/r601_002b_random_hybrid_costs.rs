//! CR 601.2b, 601.2f–h with hybrid symbols: random costs, cost reductions (generic, of
//! colored mana only, and of colored mana that spills into generic mana), increases and
//! lands, compared with a brute-force model of the rules: every announcement of halves
//! (`hybrid_halves.rs`), every order of the reductions, Trinisphere, and every way for the
//! lands to pay what's left.

use mtg_engine::card::CardDef;
use mtg_engine::decision::{Action, Agent, Answer, Decision, PassiveAgent};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

/// The colors, then colorless mana.
const TYPES: [char; 6] = ['W', 'U', 'B', 'R', 'G', 'C'];

/// A symbol of a cost: generic mana, a type of mana (its index in [`TYPES`]), or a hybrid
/// symbol of two halves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Symbol {
    Generic(u32),
    Typed(usize),
    Hybrid(usize, usize),
    /// {2/C}.
    TwoHybrid(usize),
    /// {C/W}: colorless or a color.
    ColorlessHybrid(usize),
}

impl Symbol {
    fn text(self) -> String {
        let t = |i: usize| TYPES[i];
        match self {
            Symbol::Generic(n) => format!("{{{n}}}"),
            Symbol::Typed(c) => format!("{{{}}}", t(c)),
            Symbol::Hybrid(a, b) => format!("{{{}/{}}}", t(a), t(b)),
            Symbol::TwoHybrid(c) => format!("{{2/{}}}", t(c)),
            Symbol::ColorlessHybrid(c) => format!("{{C/{}}}", t(c)),
        }
    }

    /// The nonhybrid symbols it can be paid as.
    fn halves(self) -> Vec<Symbol> {
        match self {
            Symbol::Hybrid(a, b) => vec![Symbol::Typed(a), Symbol::Typed(b)],
            Symbol::TwoHybrid(c) => vec![Symbol::Typed(c), Symbol::Generic(2)],
            Symbol::ColorlessHybrid(c) => vec![Symbol::Typed(5), Symbol::Typed(c)],
            s => vec![s],
        }
    }
}

/// An effect changing the costs of the spells P0 casts.
#[derive(Clone, Debug)]
enum Change {
    /// "cost {n} less" (CR 118.7a).
    Less(u32),
    /// "cost {W}{B}... less. This effect reduces only the amount of colored mana you pay."
    ColoredOnly([u32; 5]),
    /// "cost {W}{B}... less": what the cost's mana of a color doesn't take reduces generic
    /// mana (CR 118.7b–c).
    Colored([u32; 5]),
    /// "cost {n} more".
    More(u32),
}

/// Mana of each type (in [`TYPES`] order) and generic mana.
type Total = [u32; 7];

impl Change {
    fn text(&self) -> String {
        let colors = |v: &[u32; 5]| -> String {
            (0..5)
                .flat_map(|c| std::iter::repeat_n(format!("{{{}}}", TYPES[c]), v[c] as usize))
                .collect()
        };
        match self {
            Change::Less(n) => format!("Spells you cast cost {{{n}}} less to cast."),
            Change::ColoredOnly(v) => format!(
                "Spells you cast cost {} less to cast. This effect reduces only the amount of colored mana you pay.",
                colors(v)
            ),
            Change::Colored(v) => format!("Spells you cast cost {} less to cast.", colors(v)),
            Change::More(n) => format!("Spells you cast cost {{{n}}} more to cast."),
        }
    }

    fn reduce(&self, m: &mut Total) {
        match self {
            Change::Less(n) => m[6] = m[6].saturating_sub(*n),
            Change::ColoredOnly(v) => (0..5).for_each(|c| m[c] = m[c].saturating_sub(v[c])),
            Change::Colored(v) => {
                for c in 0..5 {
                    let rest = v[c].saturating_sub(m[c]);
                    m[c] = m[c].saturating_sub(v[c]);
                    m[6] = m[6].saturating_sub(rest);
                }
            }
            Change::More(_) => {}
        }
    }
}

/// The totals of a cost of these nonhybrid symbols (CR 601.2f): the increases, then the
/// reductions in every order, then the minimum.
fn totals(symbols: &[Symbol], changes: &[Change], trinisphere: bool) -> BTreeSet<Total> {
    let mut m = [0u32; 7];
    for s in symbols {
        match s {
            Symbol::Generic(n) => m[6] += n,
            Symbol::Typed(c) => m[*c] += 1,
            _ => unreachable!("a nonhybrid symbol"),
        }
    }
    for c in changes {
        if let Change::More(n) = c {
            m[6] += n;
        }
    }
    fn orders(left: &[&Change], m: Total, out: &mut BTreeSet<Total>) {
        if left.is_empty() {
            out.insert(m);
        }
        for i in 0..left.len() {
            let mut rest = left.to_vec();
            let mut m = m;
            rest.remove(i).reduce(&mut m);
            orders(&rest, m, out);
        }
    }
    let reductions: Vec<&Change> = changes
        .iter()
        .filter(|c| !matches!(c, Change::More(_)))
        .collect();
    let mut out = BTreeSet::new();
    orders(&reductions, m, &mut out);
    if trinisphere {
        out = out
            .into_iter()
            .map(|mut m| {
                m[6] += 3u32.saturating_sub(m.iter().sum());
                m
            })
            .collect();
    }
    out
}

/// Whether lands making these types of mana can pay this total.
fn payable(total: &Total, lands: &[&[usize]]) -> bool {
    let usable = lands.iter().filter(|l| !l.is_empty()).count();
    if total.iter().sum::<u32>() as usize > usable {
        return false;
    }
    let need: Vec<usize> = (0..6)
        .flat_map(|c| std::iter::repeat_n(c, total[c] as usize))
        .collect();
    // Each colored or colorless mana from a land of its own (augmenting paths); the generic
    // mana from the others.
    fn find(
        i: usize,
        need: &[usize],
        lands: &[&[usize]],
        of: &mut [Option<usize>],
        seen: &mut [bool],
    ) -> bool {
        for (j, l) in lands.iter().enumerate() {
            if seen[j] || !l.contains(&need[i]) {
                continue;
            }
            seen[j] = true;
            if of[j].is_none_or(|k| find(k, need, lands, of, seen)) {
                of[j] = Some(i);
                return true;
            }
        }
        false
    }
    let mut of = vec![None; lands.len()];
    (0..need.len()).all(|i| find(i, &need, lands, &mut of, &mut vec![false; lands.len()]))
}

/// The nonhybrid costs the symbols can be announced as, with the halves `said` (0: open).
fn announcements(symbols: &[Symbol], said: &[usize]) -> Vec<Vec<Symbol>> {
    let mut out = vec![vec![]];
    for (s, k) in symbols.iter().zip(said) {
        let halves = s.halves();
        let ways = match (halves.len(), *k) {
            (2, k) if k > 0 => vec![halves[k - 1]],
            _ => halves,
        };
        out = out
            .iter()
            .flat_map(|v: &Vec<Symbol>| {
                ways.iter().map(move |h| {
                    let mut v = v.clone();
                    v.push(*h);
                    v
                })
            })
            .collect();
    }
    out
}

/// What P0 was asked and answered.
#[derive(Default)]
struct Asked {
    /// The hybrid symbols asked about before the target was chosen, with the answers.
    halves: Vec<(String, usize)>,
    /// Those asked about once the total cost was determined.
    later: usize,
    targets: bool,
}

/// Announces each half at random, or leaves every one open.
struct Announcer {
    rng: ChaCha8Rng,
    announces: bool,
    asked: Arc<Mutex<Asked>>,
}

impl Agent for Announcer {
    fn decide(&mut self, _g: &Game, _p: PlayerId, d: &Decision) -> Answer {
        let mut asked = self.asked.lock().expect("not poisoned");
        match d {
            Decision::Priority { .. } => return Answer::Action(Action::Pass),
            Decision::ChooseTargets { .. } => asked.targets = true,
            Decision::ChooseOption { prompt, .. } => {
                let Some(s) = prompt.strip_prefix("How will you pay ") else {
                    return Answer::Default;
                };
                if asked.targets {
                    asked.later += 1;
                    return Answer::Default;
                }
                let k = if self.announces {
                    self.rng.gen_range(0..3)
                } else {
                    0
                };
                asked.halves.push((s.trim_end_matches('?').to_string(), k));
                return Answer::Index(k);
            }
            _ => {}
        }
        Answer::Default
    }
}

fn card(name: &str, cost: &str, type_line: &str, text: &str) -> Arc<CardDef> {
    let c = mtg_data::scryfall::ScryfallCard {
        name: name.into(),
        layout: "normal".into(),
        mana_cost: Some(cost.into()),
        type_line: Some(type_line.into()),
        oracle_text: Some(text.into()),
        ..Default::default()
    };
    let def = CardDef::from_scryfall(&c);
    assert!(
        def.is_fully_supported(),
        "{text}: {:?}",
        def.unsupported_text()
    );
    Arc::new(def)
}

/// The lands, with the types of mana they make; Ancient Ziggurat's may be spent only on a
/// creature spell, which the spell isn't.
const LANDS: [(&str, &[usize]); 17] = [
    ("Ancient Ziggurat", &[]),
    ("Plains", &[0]),
    ("Island", &[1]),
    ("Swamp", &[2]),
    ("Mountain", &[3]),
    ("Forest", &[4]),
    ("Wastes", &[5]),
    ("Tundra", &[0, 1]),
    ("Scrubland", &[0, 2]),
    ("Underground Sea", &[1, 2]),
    ("Volcanic Island", &[1, 3]),
    ("Badlands", &[2, 3]),
    ("Bayou", &[2, 4]),
    ("Taiga", &[3, 4]),
    ("Plateau", &[3, 0]),
    ("Savannah", &[4, 0]),
    ("Tropical Island", &[4, 1]),
];

/// A random game with a spell to cast; panics if the engine and the model disagree. Returns
/// whether the spell was cast, with a half announced.
fn check(seed: u64) -> (bool, bool) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut symbols: Vec<Symbol> = Vec::new();
    if rng.gen_bool(0.4) {
        symbols.push(Symbol::Generic(rng.gen_range(1..4)));
    }
    for _ in 0..rng.gen_range(1..4) {
        let c = rng.gen_range(0..5);
        let s = match rng.gen_range(0..5) {
            0 | 1 => Symbol::Hybrid(c, (c + rng.gen_range(1..3)) % 5),
            2 | 3 => Symbol::TwoHybrid(c),
            _ => Symbol::ColorlessHybrid(c),
        };
        symbols.extend(std::iter::repeat_n(s, rng.gen_range(1..3)));
    }
    if rng.gen_bool(0.3) {
        symbols.push(Symbol::Typed(rng.gen_range(0..6)));
    }
    let changes: Vec<Change> = (0..rng.gen_range(0..4))
        .map(|_| match rng.gen_range(0..8) {
            0..=2 => Change::Less(rng.gen_range(1..4)),
            3 | 4 => {
                let mut v = [0; 5];
                v[rng.gen_range(0..5)] += 1;
                v[rng.gen_range(0..5)] += 1;
                Change::ColoredOnly(v)
            }
            5 => Change::ColoredOnly([1; 5]),
            6 => Change::Colored([1; 5]),
            _ => Change::More(rng.gen_range(1..3)),
        })
        .collect();
    let trinisphere = rng.gen_bool(0.15);
    let lands: Vec<(&str, &[usize])> = (0..rng.gen_range(1..7))
        .map(|_| {
            // (Fewer of the Ziggurats the check whether it can be cast is optimistic about.)
            let i = if seed % 2 == 0 && rng.gen_bool(0.25) {
                0
            } else {
                rng.gen_range(1..LANDS.len())
            };
            LANDS[i]
        })
        .collect();
    let types: Vec<&[usize]> = lands.iter().map(|(_, t)| *t).collect();

    let cost: String = symbols.iter().map(|s| s.text()).collect();
    let what = format!(
        "seed {seed}: {cost}, {:?}{}, lands {:?}",
        changes.iter().map(Change::text).collect::<Vec<_>>(),
        if trinisphere { ", Trinisphere" } else { "" },
        lands.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
    );
    let mut t = TestGame::new(2);
    for (i, c) in changes.iter().enumerate() {
        let def = card(&format!("Cost Change {i}"), "{0}", "Artifact", &c.text());
        t.place_def(P0, def, Zone::Battlefield);
    }
    if trinisphere {
        t.battlefield(P1, "Trinisphere");
    }
    for (name, _) in &lands {
        t.battlefield(P0, name);
    }
    let def = card(
        "Random Costs",
        &cost,
        "Sorcery",
        "Target player draws a card.",
    );
    let spell = t.place_def(P0, def, Zone::Hand(P0));
    let asked = Arc::new(Mutex::new(Asked::default()));
    t.g.set_agents(vec![
        Box::new(Announcer {
            rng: ChaCha8Rng::seed_from_u64(!seed),
            announces: rng.gen_bool(0.6),
            asked: asked.clone(),
        }),
        Box::new(PassiveAgent),
    ]);
    t.g.turn.priority = Some(P0);

    // It's offered if some announcement makes a total cost the lands can pay (and, as the
    // check doesn't look at restrictions on spending mana, perhaps with a Ziggurat).
    let open = vec![0; symbols.len()];
    let can_pay = |said: &[usize]| {
        announcements(&symbols, said)
            .iter()
            .flat_map(|a| totals(a, &changes, trinisphere))
            .filter(|m| payable(m, &types))
            .map(|m| m.iter().sum::<u32>())
            .min()
    };
    let castable = can_pay(&open).is_some();
    let offered = t.g.legal_actions(P0).iter().any(|a| {
        matches!(a, Action::Cast { card, method, .. }
            if *card == spell && *method == CastMethod::Normal)
    });
    assert!(offered || !castable, "castable but not offered: {what}");
    let ziggurat = types.iter().any(|t| t.is_empty());
    assert!(
        castable || !offered || ziggurat,
        "offered but not castable: {what}"
    );

    // It's cast if a cost with the halves announced can be paid, and with as little mana.
    let cast = t.g.cast_spell(P0, spell, CastMethod::Normal);
    let asked = asked.lock().expect("not poisoned");
    let mut said = open;
    let mut told = vec![false; symbols.len()];
    for (s, k) in &asked.halves {
        let i = (0..symbols.len())
            .find(|i| !told[*i] && symbols[*i].text() == *s)
            .unwrap_or_else(|| panic!("asked about {s} too often: {what}"));
        told[i] = true;
        said[i] = *k;
    }
    let least = can_pay(&said);
    assert_eq!(
        cast.is_ok(),
        least.is_some(),
        "{cast:?}, {:?}: {what}",
        asked.halves
    );
    if let (Ok(id), Some(n), 0) = (&cast, least, asked.later) {
        // (How a symbol asked about later is paid is the payment's choice.)
        let si = t.g.obj(*id).stack.as_deref().expect("on the stack");
        assert_eq!(
            si.cast.mana_spent.len() as u32,
            n,
            "{:?}: {what}",
            asked.halves
        );
    }
    (cast.is_ok(), cast.is_ok() && said.iter().any(|k| *k > 0))
}

#[test]
fn random_hybrid_costs_agree_with_a_brute_force_model() {
    cr!("601.2b", "601.2f", "601.2h", "118.7a", "118.7b", "118.7c", "107.4e");
    interp!("hybrid-half-for-a-reduction");
    let (mut cast, mut announced) = (0, 0);
    for seed in 0..400 {
        let (c, a) = check(seed);
        cast += u32::from(c);
        announced += u32::from(a);
    }
    // The cases aren't trivial.
    assert!(
        cast > 100 && announced > 30,
        "{cast} cast, {announced} announced"
    );
}
