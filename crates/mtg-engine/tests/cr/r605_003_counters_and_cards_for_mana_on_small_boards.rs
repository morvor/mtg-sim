//! CR 601.2g-h, 605.3a, 118.3: on random small boards with mana abilities that cost energy,
//! counters ("Remove any number of storage counters from this land"), cards in hand and in
//! graveyards ("Exile this card from your hand: Add {R}.", "Forage", "Collect evidence 3"),
//! Goats, or that untap an opponent's land, a spell or ability is offered exactly when some way
//! of using them pays for all of its cost, the greatest X offered is the greatest that can be
//! paid, and what's offered is paid for by default. What each permanent and card gives and takes
//! is written out by hand ([`ways`]) and every combination is tried; nothing of the engine's
//! payment planner is used. MTG_COUNTERS_SEED and MTG_COUNTERS_BOARDS try other boards.

use crate::r105_util::card_from_text;
use crate::r601_audit_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::card::CardDb;
use mtg_engine::decision::Action;
use mtg_engine::object::{CastMethod, ObjKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;
use std::collections::HashSet;

/// The types one mana can be, or that can pay one symbol: letters of "WUBRGC", and "x" for what
/// pays only generic mana (a card exiled for delve, an artifact tapped for improvise).
type Types = &'static str;
const ANY: Types = "WUBRG";
const GENERIC: Types = "WUBRGCx";
const COLORS: [Types; 5] = ["W", "U", "B", "R", "G"];

/// What an activation takes from the graveyard or the battlefield besides its own permanent.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Takes {
    /// So many cards of the graveyard.
    Cards(usize),
    /// Cards of the graveyard with that total mana value.
    Evidence(u32),
    Food,
    Goats(usize),
    /// A tapped land of the opponent that makes this mana.
    Land(Types),
    /// This very card of the graveyard.
    Itself,
}

/// One activation of a mana ability.
#[derive(Clone, Debug, Default)]
struct Use {
    adds: Vec<Types>,
    /// The mana it costs.
    costs: Vec<Types>,
    energy: u32,
    takes: Option<Takes>,
    /// Its permanent is tapped, or sacrificed.
    taps: bool,
    gone: bool,
}

fn adds(mana: &[Types]) -> Use {
    Use {
        adds: mana.to_vec(),
        taps: true,
        ..Default::default()
    }
}

/// `n` mana of one color, whichever.
fn one_color(n: usize, u: &Use) -> Vec<Use> {
    let of = |c: &Types| Use {
        adds: vec![c; n],
        ..u.clone()
    };
    COLORS.iter().map(of).collect()
}

/// What a payment can get from the permanent `name` with `n` counters: each way of using its
/// mana abilities (one of those that tap it, along with one that doesn't).
fn ways(name: &str, n: usize) -> Vec<Vec<Use>> {
    let each = |v: Vec<Use>| v.into_iter().map(|u| vec![u]).collect::<Vec<_>>();
    let tapped = |mana: &[Types]| each(vec![adds(mana)]);
    let counters = |most: usize, of: &dyn Fn(usize) -> Vec<Use>| (1..=most).flat_map(of).collect();
    match name {
        "Island" => tapped(&["U"]),
        "Mountain" => tapped(&["R"]),
        "Wastes" => tapped(&["C"]),
        // "{T}: Add {C}." "{T}, Pay {E}: Add one mana of any color."
        "Aether Hub" | "Solar Transformer" => each(vec![
            adds(&["C"]),
            Use {
                energy: 1,
                ..adds(&[ANY])
            },
        ]),
        "Servant of the Conduit" => each(vec![Use {
            energy: 1,
            ..adds(&[ANY])
        }]),
        // "{T}: Add {C}." "{T}, Pay {E}{E}{E}: Add three mana in any combination of colors."
        "Conversion Apparatus" => each(vec![
            adds(&["C"]),
            Use {
                energy: 3,
                ..adds(&[ANY; 3])
            },
        ]),
        // "{T}, Remove any number of storage counters from this land: Add {U} for each storage
        // counter removed this way."
        "Sand Silos" => each(counters(n, &|x| vec![adds(&vec!["U"; x])])),
        "Dwarven Hold" => each(counters(n, &|x| vec![adds(&vec!["R"; x])])),
        // "{T}, Remove any number of charge counters from this artifact: Add {B}, then add an
        // additional {B} for each charge counter removed this way."
        "Black Mana Battery" => each(counters(n + 1, &|x| vec![adds(&vec!["B"; x])])),
        // "{T}, Remove X charge counters from this artifact: Add an amount of {C} equal to X plus
        // one."
        "Kyren Toy" => each(counters(n + 1, &|x| vec![adds(&vec!["C"; x])])),
        // "{T}, Remove X +1/+1 counters from this creature: Add X mana of any one color."
        "Haruspex" => each(counters(n, &|x| one_color(x, &adds(&[])))),
        // "{1}, Remove X ki counters from this creature: Add X mana of any one color." Several
        // times, for mana of several colors.
        "Petalmane Baku" => {
            let one = Use {
                costs: vec![GENERIC],
                ..Default::default()
            };
            let mut all: Vec<Vec<Use>> = Vec::new();
            for x in 1..=n {
                for u in one_color(x, &one) {
                    all.push(vec![u.clone()]);
                    for mut more in ways(name, n - x) {
                        // (The most counters first: the order is another activation's.)
                        if more[0].adds.len() <= x {
                            more.insert(0, u.clone());
                            all.push(more);
                        }
                    }
                }
            }
            all
        }
        // "{T}: Add {C}." "{1}, Remove X storage counters from this land: Add X mana in any
        // combination of {U} and/or {B}."
        "Dreadship Reef" => {
            let storage = |x: usize| Use {
                adds: vec!["UB"; x],
                costs: vec![GENERIC],
                ..Default::default()
            };
            let tap = || adds(&["C"]);
            let both = (1..=n).flat_map(|x| [vec![storage(x)], vec![tap(), storage(x)]]);
            both.chain([vec![tap()]]).collect()
        }
        // "{X}, {T}, Sacrifice this artifact: Add X mana in any combination of colors."
        "Wizard's Rockets" => each(
            (1..=8)
                .map(|x| Use {
                    costs: vec![GENERIC; x],
                    gone: true,
                    ..adds(&vec![ANY; x])
                })
                .collect(),
        ),
        // "{1}, {T}: Add {U}{R}."
        "Izzet Signet" => each(vec![Use {
            costs: vec![GENERIC],
            ..adds(&["U", "R"])
        }]),
        // "{T}, Untap a tapped land an opponent controls: Add one mana of any type that land could
        // produce."
        "Benthic Explorers" => {
            let of = |l: Types| Use {
                takes: Some(Takes::Land(l)),
                ..adds(&[l])
            };
            each(["W", "G"].map(of).to_vec())
        }
        // "{T}, Collect evidence 3: Add one mana of any color."
        "Cryptex" => each(vec![Use {
            takes: Some(Takes::Evidence(3)),
            ..adds(&[ANY])
        }]),
        // "{T}: Add {G}." "{T}, Forage: Add two mana in any combination of colors."
        "Thornvault Forager" => {
            let forage = |takes: Takes| Use {
                takes: Some(takes),
                ..adds(&[ANY; 2])
            };
            each(vec![
                adds(&["G"]),
                forage(Takes::Food),
                forage(Takes::Cards(3)),
            ])
        }
        // "{T}, Exile a card from your graveyard: Add one mana of any color."
        "Molt Tender" => each(vec![Use {
            takes: Some(Takes::Cards(1)),
            ..adds(&[ANY])
        }]),
        // "{T}: Add {C}." "{T}, Sacrifice X Goats: Add X mana of any one color."
        "Springjack Pasture" => {
            let goats = |x: usize| {
                let sacrifice = Use {
                    takes: Some(Takes::Goats(x)),
                    ..adds(&[])
                };
                one_color(x, &sacrifice)
            };
            let mut v: Vec<Use> = (1..=GOATS).flat_map(goats).collect();
            v.push(adds(&["C"]));
            each(v)
        }
        "Grizzly Bears" | "Gingerbrute" | "Goat" => vec![],
        n => panic!("{n}"),
    }
}

/// The most Goats there are.
const GOATS: usize = 2;

/// The permanents, and the counters some of them have (the most of them).
const PERMANENTS: [(&str, &str, usize); 23] = [
    ("Island", "", 0),
    ("Mountain", "", 0),
    ("Wastes", "", 0),
    ("Wastes", "", 0),
    ("Aether Hub", "", 0),
    ("Aether Hub", "", 0),
    ("Solar Transformer", "", 0),
    ("Servant of the Conduit", "", 0),
    ("Conversion Apparatus", "", 0),
    ("Sand Silos", "storage", 3),
    ("Dwarven Hold", "storage", 3),
    ("Black Mana Battery", "charge", 2),
    ("Kyren Toy", "charge", 2),
    ("Haruspex", "+1/+1", 2),
    ("Petalmane Baku", "ki", 3),
    ("Dreadship Reef", "storage", 3),
    ("Wizard's Rockets", "", 0),
    ("Izzet Signet", "", 0),
    ("Benthic Explorers", "", 0),
    ("Cryptex", "", 0),
    ("Thornvault Forager", "", 0),
    ("Molt Tender", "", 0),
    ("Springjack Pasture", "", 0),
];

/// The color of a creature, and whether the permanent is an artifact.
fn kind(name: &str) -> (Option<Types>, bool) {
    match name {
        "Servant of the Conduit"
        | "Haruspex"
        | "Petalmane Baku"
        | "Thornvault Forager"
        | "Molt Tender"
        | "Grizzly Bears" => (Some("G"), false),
        "Benthic Explorers" => (Some("U"), false),
        "Goat" => (Some("W"), false),
        "Gingerbrute" => (Some("x"), true),
        "Solar Transformer"
        | "Conversion Apparatus"
        | "Black Mana Battery"
        | "Kyren Toy"
        | "Wizard's Rockets"
        | "Izzet Signet"
        | "Cryptex" => (None, true),
        _ => (None, false),
    }
}

/// The cards of the graveyards, with their mana values.
const CARDS: [(&str, u32); 6] = [
    ("Forest", 0),
    ("Shock", 1),
    ("Grizzly Bears", 2),
    ("Bottle Gnomes", 3),
    ("Hill Giant", 4),
    ("Jack-o'-Lantern", 1),
];

/// The rest of a cost.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Other {
    Nothing,
    X,
    Discard(usize),
    Exile(usize),
    Evidence(u32),
    Forage,
    Delve,
    Convoke,
    Improvise,
    /// Of an activated ability.
    Energy(u32),
}

const OTHERS: [Other; 17] = [
    Other::Nothing,
    Other::Nothing,
    Other::Nothing,
    Other::X,
    Other::X,
    Other::Discard(1),
    Other::Discard(2),
    Other::Exile(1),
    Other::Exile(2),
    Other::Evidence(3),
    Other::Forage,
    Other::Delve,
    Other::Delve,
    Other::Convoke,
    Other::Improvise,
    Other::Energy(1),
    Other::Energy(2),
];

impl Other {
    fn text(self) -> String {
        let additional = |what: &str| {
            format!("As an additional cost to cast this spell, {what}.\nYou gain 1 life.")
        };
        match self {
            Other::Nothing | Other::X => "You gain 1 life.".into(),
            Other::Discard(1) => additional("discard a card"),
            Other::Discard(_) => additional("discard two cards"),
            Other::Exile(1) => additional("exile a card from your graveyard"),
            Other::Exile(_) => additional("exile two cards from your graveyard"),
            Other::Evidence(n) => additional(&format!("collect evidence {n}")),
            Other::Forage => additional("forage"),
            Other::Delve => "Delve\nYou gain 1 life.".into(),
            Other::Convoke => "Convoke\nYou gain 1 life.".into(),
            Other::Improvise => "Improvise\nYou gain 1 life.".into(),
            Other::Energy(_) => unreachable!("a cost of an activated ability"),
        }
    }
}

/// A small deterministic generator (xorshift).
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % n as u64) as usize
    }
}

struct Board {
    t: TestGame,
    /// Each permanent with its number of counters.
    permanents: Vec<(&'static str, usize)>,
    energy: u32,
    /// How many other cards there are in hand, and the colors of the Spirit Guides there.
    hand: usize,
    guides: Vec<Types>,
    graveyard: Vec<(&'static str, u32)>,
    /// What the opponent's tapped lands make.
    lands: Vec<Types>,
    cost: String,
    symbols: Vec<Types>,
    other: Other,
    /// The card to cast, or the permanent whose ability it is.
    card: ObjectId,
}

/// What a payment uses so far.
#[derive(Clone, Default)]
struct Used {
    mana: Vec<Types>,
    /// The mana abilities that cost mana.
    filters: Vec<Filter>,
    energy: u32,
    takes: Vec<Takes>,
    guides: usize,
    /// For each permanent: it's tapped, or gone.
    tapped: Vec<bool>,
    gone: Vec<bool>,
}

impl Used {
    /// With `uses` of permanent `i` too.
    fn with(&self, uses: &[Use], i: Option<usize>) -> Used {
        let mut u = self.clone();
        for a in uses {
            if a.costs.is_empty() {
                u.mana.extend(&a.adds);
            } else {
                u.filters.push((a.costs.clone(), a.adds.clone()));
            }
            u.energy += a.energy;
            u.takes.extend(a.takes);
            if let Some(i) = i {
                u.tapped[i] |= a.taps;
                u.gone[i] |= a.gone;
            }
        }
        u
    }
}

/// A mana ability that costs mana: what it costs, and the mana it adds.
type Filter = (Vec<Types>, Vec<Types>);

/// What the mana left once some abilities that cost mana are activated has to pay for.
struct Rest<'a> {
    symbols: &'a [Types],
    /// What pays instead of mana (delve, convoke, improvise).
    more: &'a [Types],
    /// The abilities still to be activated and the mana there, tried before: none of them paid.
    tried: HashSet<(Vec<Filter>, Vec<Types>)>,
}

/// Whether each symbol can be paid with a different mana: those of the costs of `filters` first,
/// one after another in some order, each with `mana` and what those before it add, and then
/// `symbols` with what's left and `more`.
fn pays_with(filters: &[Filter], mana: &[Types], rest: &mut Rest) -> bool {
    let mut mana = mana.to_vec();
    mana.sort();
    if !rest.tried.insert((filters.to_vec(), mana.clone())) {
        return false;
    }
    if filters.is_empty() {
        return pays(rest.symbols, &mana, rest.more);
    }
    (0..filters.len()).any(|i| {
        let mut others = filters.to_vec();
        let (costs, adds) = others.remove(i);
        !filters[..i].contains(&filters[i]) && pays_cost(&costs, &adds, &others, &mana, rest)
    })
}

/// [`pays_with`], with `costs` left to pay of the cost of an ability that then adds `adds`.
fn pays_cost(
    costs: &[Types],
    adds: &[Types],
    others: &[Filter],
    mana: &[Types],
    rest: &mut Rest,
) -> bool {
    let Some((s, costs)) = costs.split_first() else {
        return pays_with(others, &[mana, adds].concat(), rest);
    };
    let mut tried: Vec<Types> = Vec::new();
    (0..mana.len()).any(|i| {
        let mut left = mana.to_vec();
        let m = left.remove(i);
        if tried.contains(&m) {
            return false;
        }
        tried.push(m);
        m.contains(|c| s.contains(c)) && pays_cost(costs, adds, others, &left, rest)
    })
}

/// Whether each symbol can be paid with a different one of `mana` and `more`.
fn pays(symbols: &[Types], mana: &[Types], more: &[Types]) -> bool {
    let all: Vec<Types> = mana.iter().chain(more).copied().collect();
    if all.len() < symbols.len() {
        return false;
    }
    // (Generic mana comes last, and anything pays it.)
    let Some((s, symbols)) = symbols.split_first().filter(|(s, _)| **s != GENERIC) else {
        return true;
    };
    let mut tried: Vec<Types> = Vec::new();
    (0..all.len()).any(|i| {
        let mut rest = all.clone();
        let m = rest.remove(i);
        if tried.contains(&m) {
            return false;
        }
        tried.push(m);
        m.contains(|c| s.contains(c)) && pays(symbols, &rest, &[])
    })
}

/// The fewest of `cards` (mana values) with which evidence can be collected for each of
/// `evidence`, no card for two of them.
fn fewest_for(evidence: &[u32], cards: &[u32]) -> Option<usize> {
    let Some((v, cards)) = cards.split_first() else {
        return evidence.iter().all(|n| *n == 0).then_some(0);
    };
    let without = fewest_for(evidence, cards);
    let with = (0..evidence.len())
        .filter(|i| evidence[*i] > 0)
        .filter_map(|i| {
            let mut left = evidence.to_vec();
            left[i] = left[i].saturating_sub(*v);
            Some(1 + fewest_for(&left, cards)?)
        });
    without.into_iter().chain(with).min()
}

impl Board {
    fn random(seed: u64) -> Board {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            r.below(2);
        }
        let mut t = TestGame::new(2);
        let mut permanents = Vec::new();
        for _ in 0..2 + r.below(4) {
            let (name, kind, most) = PERMANENTS[r.below(PERMANENTS.len())];
            let n = r.below(most + 1);
            let id = t.battlefield(P0, name);
            if n > 0 {
                let o = &mut t.g.objects[id.0 as usize];
                o.counters.insert(kind.into(), n as u32);
            }
            permanents.push((name, n));
        }
        let has = |name: &str| permanents.iter().any(|(n, _)| *n == name);
        let (pasture, forager) = (has("Springjack Pasture"), has("Thornvault Forager"));
        for _ in 0..if pasture { r.below(GOATS + 1) } else { 0 } {
            let goat = CardDb::global().token("Goat").expect("a Goat token");
            let goat = t.place_def(P0, goat, Zone::Battlefield);
            t.g.objects[goat.0 as usize].kind = ObjKind::Token;
            permanents.push(("Goat", 0));
        }
        if forager && r.below(2) == 0 || r.below(8) == 0 {
            t.battlefield(P0, "Gingerbrute");
            permanents.push(("Gingerbrute", 0));
        }
        if r.below(8) == 0 {
            t.battlefield(P0, "Grizzly Bears");
            permanents.push(("Grizzly Bears", 0));
        }
        let mut lands = Vec::new();
        for (name, makes) in [("Plains", "W"), ("Forest", "G")] {
            if r.below(3) == 0 {
                let id = t.battlefield(P1, name);
                t.g.objects[id.0 as usize].tapped = true;
                lands.push(makes);
            }
        }
        let energy = r.below(4) as u32;
        if energy > 0 {
            let counters = &mut t.g.players[0].counters;
            counters.insert(counters::ENERGY.into(), energy);
        }
        let hand = r.below(3);
        for _ in 0..hand {
            t.hand(P0, "Hill Giant");
        }
        let mut guides = Vec::new();
        for (name, makes) in [("Simian Spirit Guide", "R"), ("Elvish Spirit Guide", "G")] {
            if r.below(4) == 0 {
                t.hand(P0, name);
                guides.push(makes);
            }
        }
        let mut graveyard = Vec::new();
        for _ in 0..r.below(6) {
            let card = CARDS[r.below(CARDS.len())];
            t.graveyard(P0, card.0);
            graveyard.push(card);
        }
        let other = OTHERS[r.below(OTHERS.len())];
        let (mut cost, mut symbols) = (String::new(), Vec::new());
        if other == Other::X {
            cost += "{X}";
        }
        let generic = r.below(4);
        if generic > 0 {
            cost += &format!("{{{generic}}}");
        }
        for _ in 0..1 + r.below(4) {
            let (s, types) = [
                ("{W}", "W"),
                ("{U}", "U"),
                ("{U}", "U"),
                ("{B}", "B"),
                ("{R}", "R"),
                ("{R}", "R"),
                ("{G}", "G"),
                ("{U/R}", "UR"),
            ][r.below(8)];
            cost += s;
            symbols.push(types);
        }
        symbols.extend(vec![GENERIC; generic]);
        let card = if let Other::Energy(n) = other {
            let text = format!("{cost}, Pay {}: You gain 1 life.", "{E}".repeat(n as usize));
            let engine = card_from_text("Test Engine", "{1}", "Enchantment", None, &text);
            t.custom(P0, engine, Zone::Battlefield)
        } else {
            let rite = card_from_text("Test Rite", &cost, "Sorcery", None, &other.text());
            t.custom(P0, rite, Zone::Hand(P0))
        };
        t.g.dirty = true;
        t.set_step(P0, Step::PrecombatMain);
        t.g.recompute();
        Board {
            t,
            permanents,
            energy,
            hand,
            guides,
            graveyard,
            lands,
            cost,
            symbols,
            other,
            card,
        }
    }

    /// Whether some way of using the mana abilities pays for all of the cost, with this X.
    fn payable(&self, x: usize) -> bool {
        let n = self.permanents.len();
        let none = Used {
            tapped: vec![false; n],
            gone: vec![false; n],
            ..Default::default()
        };
        self.payable_with(x, &none, 0)
    }

    /// With what the sources before the `i`th are `used` for: the permanents, then the Spirit
    /// Guides, then the cards of the graveyard.
    fn payable_with(&self, x: usize, used: &Used, i: usize) -> bool {
        if used.energy > self.energy {
            return false;
        }
        let guides = self.permanents.len();
        let cards = guides + self.guides.len();
        let next = |used: &Used| self.payable_with(x, used, i + 1);
        if i < guides {
            let (name, n) = self.permanents[i];
            let mut uses = ways(name, n).into_iter();
            return next(used) || uses.any(|w| next(&used.with(&w, Some(i))));
        }
        if i < cards {
            // "Exile this card from your hand: Add {R}."
            let mut with = used.clone();
            with.mana.push(self.guides[i - guides]);
            with.guides += 1;
            return next(used) || next(&with);
        }
        if let Some((name, _)) = self.graveyard.get(i - cards) {
            // "{1}, Exile this card from your graveyard: Add one mana of any color."
            let lantern = Use {
                adds: vec![ANY],
                costs: vec![GENERIC],
                takes: Some(Takes::Itself),
                ..Default::default()
            };
            let with = used.with(&[lantern], None);
            return next(used) || *name == "Jack-o'-Lantern" && next(&with);
        }
        self.pays_all(x, used)
    }

    /// Whether what's `used` pays for all of the cost.
    fn pays_all(&self, x: usize, used: &Used) -> bool {
        match self.other {
            Other::Energy(n) if used.energy + n > self.energy => return false,
            Other::Discard(n) if self.hand + self.guides.len() < used.guides + n => return false,
            Other::Forage => {
                return [Takes::Food, Takes::Cards(3)]
                    .iter()
                    .any(|t| self.with_other(x, used, Some(*t)))
            }
            _ => {}
        }
        let more = match self.other {
            Other::Exile(n) => Some(Takes::Cards(n)),
            Other::Evidence(n) => Some(Takes::Evidence(n)),
            _ => None,
        };
        self.with_other(x, used, more)
    }

    /// With what another part of the cost takes.
    fn with_other(&self, x: usize, used: &Used, more: Option<Takes>) -> bool {
        let takes: Vec<Takes> = used.takes.iter().copied().chain(more).collect();
        // Each land untapped once.
        for makes in ["W", "G"] {
            let n = takes.iter().filter(|t| **t == Takes::Land(makes)).count();
            if n > self.lands.iter().filter(|l| **l == makes).count() {
                return false;
            }
        }
        // Each Food and Goat sacrificed once.
        let mut gone = used.gone.clone();
        let mut tapped = used.tapped.clone();
        let mut sacrifice = |name: &str, n: usize| {
            for _ in 0..n {
                let there = |i: &usize| self.permanents[*i].0 == name && !gone[*i];
                let Some(i) = (0..gone.len()).find(there) else {
                    return false;
                };
                gone[i] = true;
            }
            true
        };
        for t in &takes {
            let there = match t {
                Takes::Food => sacrifice("Gingerbrute", 1),
                Takes::Goats(n) => sacrifice("Goat", *n),
                _ => true,
            };
            if !there {
                return false;
            }
        }
        tapped.iter_mut().zip(&gone).for_each(|(t, g)| *t |= *g);
        // Each card of the graveyard exiled once.
        let lanterns = takes.iter().filter(|t| **t == Takes::Itself).count();
        let mut cards: Vec<(&str, u32)> = self.graveyard.clone();
        for _ in 0..lanterns {
            let i = cards.iter().position(|(n, _)| *n == "Jack-o'-Lantern");
            cards.remove(i.expect("one for each"));
        }
        let values: Vec<u32> = cards.iter().map(|(_, v)| *v).collect();
        let evidence: Vec<u32> = takes
            .iter()
            .filter_map(|t| match t {
                Takes::Evidence(n) => Some(*n),
                _ => None,
            })
            .collect();
        let others: usize = takes
            .iter()
            .map(|t| match t {
                Takes::Cards(n) => *n,
                _ => 0,
            })
            .sum();
        let Some(fewest) = fewest_for(&evidence, &values) else {
            return false;
        };
        let Some(left) = values.len().checked_sub(fewest + others) else {
            return false;
        };
        // What pays instead of mana.
        let untapped = (0..tapped.len()).filter(|i| !tapped[*i]);
        let kinds = untapped.map(|i| kind(self.permanents[i].0));
        let instead: Vec<Types> = match self.other {
            Other::Delve => vec!["x"; left],
            Other::Convoke => kinds.filter_map(|(color, _)| color).collect(),
            Other::Improvise => kinds.filter(|(_, a)| *a).map(|_| "x").collect(),
            _ => Vec::new(),
        };
        let mut symbols = self.symbols.clone();
        symbols.extend(vec![GENERIC; x]);
        // (Each symbol takes one, those of the abilities' costs too.)
        let of = |part: fn(&Filter) -> usize| used.filters.iter().map(part).sum::<usize>();
        let there = used.mana.len() + of(|f| f.1.len()) + instead.len();
        if there < of(|f| f.0.len()) + symbols.len() {
            return false;
        }
        let mut rest = Rest {
            symbols: &symbols,
            more: &instead,
            tried: HashSet::new(),
        };
        pays_with(&used.filters, &used.mana, &mut rest)
    }

    /// Whether the check for castability may count a creature or an artifact twice, tapped for
    /// convoke or improvise and tapped or sacrificed for mana, or a card of the graveyard,
    /// exiled for delve and for mana (register `castability-is-optimistic`).
    fn counted_twice(&self) -> bool {
        let there = |names: &[&str]| self.permanents.iter().any(|(n, _)| names.contains(n));
        match self.other {
            Other::Convoke => there(&[
                "Servant of the Conduit",
                "Haruspex",
                "Benthic Explorers",
                "Thornvault Forager",
                "Molt Tender",
                "Springjack Pasture",
            ]),
            Other::Improvise => there(&[
                "Solar Transformer",
                "Conversion Apparatus",
                "Black Mana Battery",
                "Kyren Toy",
                "Wizard's Rockets",
                "Izzet Signet",
                "Cryptex",
                "Thornvault Forager",
            ]),
            Other::Delve => {
                there(&["Cryptex", "Thornvault Forager", "Molt Tender"])
                    || self.graveyard.iter().any(|(n, _)| *n == "Jack-o'-Lantern")
            }
            _ => false,
        }
    }

    fn describe(&self) -> String {
        format!(
            "{} ({:?}) with {:?}, {} energy, {} cards and {:?} in hand, {:?} in the graveyard, \
             the opponent's tapped {:?}",
            self.cost,
            self.other,
            self.permanents,
            self.energy,
            self.hand,
            self.guides,
            self.graveyard,
            self.lands
        )
    }
}

#[test]
fn a_cost_is_payable_exactly_when_the_mana_abilities_there_pay_it() {
    cr!("601.2g", "601.2h", "602.2b", "605.3a", "118.3", "107.3a", "107.14");
    interp!("automatic-mana-payment");
    interp!("default-numbers");
    for (name, ..) in PERMANENTS {
        supported(name);
    }
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_COUNTERS_SEED");
    let boards = from_env("MTG_COUNTERS_BOARDS").unwrap_or(200);
    // Those that need Petalmane Baku's mana twice, with different values of X, or one of two
    // Jack-o'-Lanterns whose other one is evidence for Cryptex.
    let found = match first {
        None => vec![5000105, 5000477, 5002036, 5003366, 5006669, 5010175],
        Some(_) => Vec::new(),
    };
    let first = first.unwrap_or(1);
    let show = std::env::var_os("MTG_COUNTERS_SHOW").is_some();
    let (mut payable, mut wrong) = (0, 0);
    for seed in found.into_iter().chain(first..first + boards) {
        let mut b = Board::random(seed);
        let on = format!("seed {seed}: {}", b.describe());
        let mut check = |ok: bool, what: String| {
            if !ok {
                wrong += 1;
                eprintln!("{what} | {on}");
            }
            ok
        };
        let of = b.t.obj(b.card).chars.abilities.clone();
        let of = of
            .iter()
            .find(|a| matches!(a.kind, AbilityKind::Activated(_)));
        let action = match (b.other, of) {
            (Other::Energy(_), Some(a)) => Action::Activate {
                source: b.card,
                ability: a.uid,
            },
            _ => Action::Cast {
                card: b.card,
                method: CastMethod::Normal,
            },
        };
        b.t.g.turn.priority = Some(P0);
        let offered = b.t.g.legal_actions(P0).contains(&action);
        let expected = b.payable(0);
        payable += expected as u64;
        if show {
            eprintln!("{expected} {on}");
        }
        let as_expected = offered == expected || offered && b.counted_twice();
        if !check(as_expected, format!("offered: {offered}")) || !(offered && expected) {
            continue;
        }
        let greatest = (0..40).take_while(|x| b.payable(*x)).last();
        let done = b.t.g.perform_action(P0, action);
        if !check(done.is_ok(), format!("not paid: {done:?}")) {
            continue;
        }
        if b.other == Other::X {
            let most = offered_x_max(&b.t, P0);
            let expected = greatest.map(|x| x as i64);
            check(
                most == expected,
                format!("X up to {most:?}, not {expected:?}"),
            );
            let spell = *b.t.g.stack.last().expect("cast");
            let x = x_of(&b.t, spell).map(i64::from);
            check(x == expected, format!("X = {x:?}, not {expected:?}"));
        }
    }
    eprintln!("{boards} boards, {payable} payable, {wrong} wrong");
    assert_eq!(wrong, 0);
    assert!(payable > boards / 5 && payable < boards * 4 / 5);
}
