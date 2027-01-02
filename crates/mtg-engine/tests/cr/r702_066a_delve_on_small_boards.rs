//! CR 601.2g-h, 702.66a: on random small boards, a spell with delve can be cast exactly when
//! some way of using the mana abilities there pays for it, with the permanents sacrificed
//! for their own mana then exiled for delve, and a cast that's offered is paid for by
//! default, with the greatest X that can be paid for (`default-numbers`). What each permanent's
//! mana abilities give is written out by hand ([`ways`]) and every combination is tried; nothing
//! of the engine's payment planner is used.

use crate::r601_audit_common::*;
use mtg_engine::eval::Ctx;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// One mana: the types it can be, each a letter of "WUBRGC".
type Mana = &'static str;
const ANY: Mana = "WUBRG";

/// The permanents on the boards.
const SOURCES: [&str; 14] = [
    "Swamp",
    "Swamp",
    "Island",
    "Forest",
    "Mountain",
    "Wastes",
    "Archaeological Dig",
    "Dwarven Ruins",
    "Skull of Ramos",
    "Blood Vassal",
    "Basal Thrull",
    "Tinder Wall",
    "Lotus Petal",
    "Composite Golem",
];

/// What a permanent's mana abilities can give one payment, each with whether it's
/// sacrificed.
fn ways(name: &str, tapped: bool) -> Vec<(Vec<Mana>, bool)> {
    let tap = |v: Vec<(Vec<Mana>, bool)>| if tapped { vec![] } else { v };
    match name {
        "Swamp" => tap(vec![(vec!["B"], false)]),
        "Island" => tap(vec![(vec!["U"], false)]),
        "Forest" => tap(vec![(vec!["G"], false)]),
        "Mountain" => tap(vec![(vec!["R"], false)]),
        "Wastes" => tap(vec![(vec!["C"], false)]),
        // "{T}: Add {C}." "{T}, Sacrifice this land: Add one mana of any color."
        "Archaeological Dig" => tap(vec![(vec!["C"], false), (vec![ANY], true)]),
        // "{T}: Add {R}." "{T}, Sacrifice this land: Add {R}{R}."
        "Dwarven Ruins" => tap(vec![(vec!["R"], false), (vec!["R", "R"], true)]),
        // "{T}: Add {B}." "Sacrifice this artifact: Add {B}." Both can be used.
        "Skull of Ramos" => {
            let mut v = tap(vec![(vec!["B"], false), (vec!["B", "B"], true)]);
            v.push((vec!["B"], true));
            v
        }
        // "Sacrifice this creature: Add {B}{B}."
        "Blood Vassal" => vec![(vec!["B", "B"], true)],
        // "{T}, Sacrifice this creature: Add {B}{B}."
        "Basal Thrull" => tap(vec![(vec!["B", "B"], true)]),
        // "Sacrifice this creature: Add {R}{R}."
        "Tinder Wall" => vec![(vec!["R", "R"], true)],
        // "{T}, Sacrifice this artifact: Add one mana of any color."
        "Lotus Petal" => tap(vec![(vec![ANY], true)]),
        // "Sacrifice this creature: Add {W}{U}{B}{R}{G}."
        "Composite Golem" => vec![(vec!["W", "U", "B", "R", "G"], true)],
        n => panic!("{n}"),
    }
}

/// Permanents with mana abilities the payment doesn't plan delve with (register
/// `default-cost-helpers`), or that change what others give.
const OTHERS: [&str; 8] = [
    "Phyrexian Altar",
    "Ashnod's Altar",
    "Molt Tender",
    "Chromatic Star",
    "Overeager Apprentice",
    "Mana Flare",
    "Llanowar Elves",
    "Millikin",
];

/// The spells with delve, and spells Teval gives it ("Spells you cast have delve.").
const SPELLS: [(&str, bool); 13] = [
    ("Gurmag Angler", false),
    ("Tasigur, the Golden Fang", false),
    ("Hooting Mandrills", false),
    ("Soulflayer", false),
    ("Treasure Cruise", false),
    ("Dig Through Time", false),
    ("Murderous Cut", false),
    ("Empty the Pits", false),
    ("Siege Rhino", true),
    ("Shivan Dragon", true),
    ("Thought-Knot Seer", true),
    ("Blaze", true),
    // "As an additional cost to cast this spell, sacrifice an artifact."
    (SHRAPNEL_BLAST, true),
];
const SHRAPNEL_BLAST: &str = "Shrapnel Blast";

/// What a spell's mana cost asks for: colored and colorless symbols (as [`Mana`]), generic
/// mana, and how often X is in it.
struct Price {
    symbols: String,
    generic: usize,
    xs: usize,
}

impl Price {
    fn of(t: &TestGame, card: ObjectId) -> Price {
        let cost = t.obj(card).chars.mana_cost.clone().unwrap();
        let mut p = Price {
            symbols: String::new(),
            generic: 0,
            xs: 0,
        };
        for s in cost.to_string().split(['{', '}']).filter(|s| !s.is_empty()) {
            match s.parse::<usize>() {
                Ok(n) => p.generic += n,
                Err(_) if s == "X" => p.xs += 1,
                Err(_) => p.symbols += s,
            }
        }
        p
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
    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
}

struct Source {
    id: ObjectId,
    name: &'static str,
    tapped: bool,
    /// Its card would be put into P0's graveyard: it isn't a token, and P0 owns it.
    card: bool,
}

struct Board {
    t: TestGame,
    sources: Vec<Source>,
    others: Vec<&'static str>,
    /// Something the check for castability counts twice (register
    /// `castability-is-optimistic`), so that a spell that can't be paid for may be offered:
    /// Teval, which an altar may sacrifice though the spell needs it for its delve; a card in
    /// the graveyard, which Molt Tender may exile for mana.
    counted_twice: bool,
    /// Rest in Peace: "If a card or token would be put into a graveyard from anywhere, exile
    /// it instead."
    rest_in_peace: bool,
    graveyard: usize,
    spell: &'static str,
    price: Price,
    card: ObjectId,
}

impl Board {
    fn random(seed: u64) -> Board {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            r.below(2);
        }
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Grizzly Bears");
        let (spell, teval) = SPELLS[r.below(SPELLS.len())];
        if teval {
            t.battlefield(P0, "Teval, Arbiter of Virtue");
        }
        let rest_in_peace = r.one_in(12) && t.battlefield(P1, "Rest in Peace").0 > 0;
        let mut sources = Vec::new();
        for _ in 0..2 + r.below(5) {
            let name = SOURCES[r.below(SOURCES.len())];
            let (token, theirs) = (r.one_in(8), r.one_in(10));
            let owner = if theirs { P1 } else { P0 };
            let id = if token {
                let mut ctx = Ctx::new(None, owner);
                mtg_engine::tokens::create_named_tokens(&mut t.g, &format!("1:{name}"), &mut ctx);
                let id = *t.g.battlefield.last().unwrap();
                assert!(t.obj(id).is_token() && t.obj(id).name() == name);
                id
            } else {
                t.battlefield(owner, name)
            };
            let o = &mut t.g.objects[id.0 as usize];
            o.base_controller = P0;
            o.tapped = r.one_in(8);
            sources.push(Source {
                id,
                name,
                tapped: o.tapped,
                card: !token && !theirs,
            });
        }
        let mut others = Vec::new();
        if r.one_in(3) {
            others = vec![OTHERS[r.below(OTHERS.len())]];
            t.battlefield(P0, others[0]);
            t.hand(P0, "Hill Giant");
        }
        let graveyard = r.below(4);
        for _ in 0..graveyard {
            t.graveyard(P0, "Hill Giant");
        }
        t.g.dirty = true;
        t.set_step(P0, Step::PrecombatMain);
        let card = t.hand(P0, spell);
        t.g.recompute();
        // P0 has controlled them all since the turn began.
        for s in &sources {
            t.g.objects[s.id.0 as usize].summoning_sick = false;
        }
        let twice = if teval { &OTHERS[..3] } else { &OTHERS[2..3] };
        Board {
            counted_twice: others.iter().any(|o| twice.contains(o)),
            sources,
            others,
            rest_in_peace,
            graveyard,
            spell,
            price: Price::of(&t, card),
            card,
            t,
        }
    }

    /// Whether some way of using the permanents' mana abilities pays for the spell with
    /// `x` as its X.
    fn payable(&self, x: usize) -> bool {
        let price = &self.price;
        let generic = price.generic + price.xs * x;
        let all: Vec<Vec<(Vec<Mana>, bool)>> = self
            .sources
            .iter()
            .map(|s| {
                let mut w = ways(s.name, s.tapped);
                w.push((vec![], false));
                w
            })
            .collect();
        let mut choice = vec![0; all.len()];
        loop {
            let used: Vec<&(Vec<Mana>, bool)> =
                all.iter().zip(&choice).map(|(w, c)| &w[*c]).collect();
            let mana: Vec<Mana> = used.iter().flat_map(|w| w.0.iter().copied()).collect();
            let with = |f: &dyn Fn(&Source, bool) -> bool| {
                self.sources
                    .iter()
                    .zip(&used)
                    .filter(|(s, w)| f(s, w.1))
                    .count()
            };
            let fed = with(&|s, sacrificed| sacrificed && s.card && !self.rest_in_peace);
            let exiled = generic.min(self.graveyard + fed);
            let artifacts = ["Skull of Ramos", "Lotus Petal", "Composite Golem"];
            let artifact = with(&|s, sacrificed| !sacrificed && artifacts.contains(&s.name)) > 0;
            if mana.len() + exiled >= price.symbols.len() + generic
                && (artifact || self.spell != SHRAPNEL_BLAST)
                && pays(&price.symbols, &mana)
            {
                return true;
            }
            let Some(i) = (0..all.len()).find(|&i| choice[i] + 1 < all[i].len()) else {
                return false;
            };
            choice[i] += 1;
            choice[..i].iter_mut().for_each(|c| *c = 0);
        }
    }

    fn describe(&self) -> String {
        let of = |s: &Source| {
            let marks = [(s.tapped, " (tapped)"), (!s.card, " (token or P1's)")];
            let marks = marks.iter().filter(|(b, _)| *b).map(|(_, m)| *m);
            format!("{}{}", s.name, marks.collect::<String>())
        };
        format!(
            "{} with {} card(s) in the graveyard, {:?}, others {:?}{}",
            self.spell,
            self.graveyard,
            self.sources.iter().map(of).collect::<Vec<_>>(),
            self.others,
            if self.rest_in_peace {
                ", Rest in Peace"
            } else {
                ""
            },
        )
    }
}

/// Whether each of `symbols` can be paid with a different one of `mana`.
fn pays(symbols: &str, mana: &[Mana]) -> bool {
    let Some(c) = symbols.chars().next() else {
        return true;
    };
    (0..mana.len()).any(|i| {
        mana[i].contains(c) && {
            let mut rest = mana.to_vec();
            rest.remove(i);
            pays(&symbols[1..], &rest)
        }
    })
}

#[test]
fn a_spell_is_castable_exactly_when_mana_and_the_cards_it_feeds_to_delve_pay_for_it() {
    cr!("601.2g", "601.2h", "702.66a");
    interp!("default-cost-helpers", "default-numbers");
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_DELVE_SEED").unwrap_or(1);
    let boards = from_env("MTG_DELVE_BOARDS").unwrap_or(150);
    let (mut castable, mut fed, mut more) = (0, 0, 0);
    for seed in first..first + boards {
        let mut b = Board::random(seed);
        let on = format!("seed {seed}: {}", b.describe());
        let offered = can_cast(&mut b.t, P0, b.card, CastMethod::Normal);
        let expected = b.payable(0);
        // The abilities `payable` doesn't know can only add ways to pay.
        if expected || b.others.is_empty() {
            assert_eq!(offered, expected, "{on}");
        } else {
            more += offered as u32;
        }
        if !offered || (b.counted_twice && !expected) {
            continue;
        }
        castable += 1;
        let id = match b.t.cast_with(P0, b.card, &[]) {
            Ok(id) => id,
            Err(e) => panic!("{on}: offered, but {}", e.0),
        };
        let mut generic = b.price.generic;
        if b.price.xs > 0 {
            let x = x_of(&b.t, id).unwrap() as usize;
            let most = offered_x_max(&b.t, P0).unwrap() as usize;
            assert!(
                most == x || most > x && b.counted_twice,
                "{on}: X = {x} of {most}"
            );
            assert!(
                (b.payable(x) || !b.others.is_empty()) && !(x + 1..most + 9).any(|x| b.payable(x)),
                "{on}: X = {x}"
            );
            generic += b.price.xs * x;
        }
        // Each generic mana was paid with mana or with a card exiled.
        let cast = &b.t.obj(id).stack.as_ref().unwrap().cast;
        let delved = cast.delved.clone();
        let paid = mana_spent(&b.t, id) + delved.len();
        assert_eq!(paid, b.price.symbols.len() + generic, "{on}");
        assert!(delved.len() <= generic, "{on}");
        assert!(
            delved.iter().all(|c| b.t.obj(*c).zone == Zone::Exile),
            "{on}"
        );
        // Cards that were permanents as the casting began.
        let was = |s: &&Source| s.card && delved.contains(&b.t.g.current(s.id));
        fed += (b.sources.iter().filter(was).count() > 0) as u32;
    }
    eprintln!("{boards} boards, {castable} castable, {fed} of them with a permanent sacrificed for mana and exiled for delve; {more} castable only with other abilities");
    assert!(castable > 0 && fed > 0 && castable < boards as u32);
}

#[test]
fn a_permanent_is_tapped_for_mana_before_its_other_ability_sacrifices_it() {
    cr!("601.2g", "601.2h", "702.66a");
    ruling!(
        "Skull of Ramos",
        "You can activate the sacrifice ability while this card is tapped."
    );
    // Skull of Ramos: "{T}: Add {B}. Sacrifice this artifact: Add {B}." With four Swamps:
    // six mana, and the Skull's card pays the seventh of Gurmag Angler's {6}{B}.
    let mut t = TestGame::new(2);
    let swamps = t.lands(P0, "Swamp", 4);
    let skull = t.battlefield(P0, "Skull of Ramos");
    t.set_step(P0, Step::PrecombatMain);
    let angler = t.hand(P0, "Gurmag Angler");
    let spell = t.cast(P0, angler).go();
    assert_eq!(mana_spent(&t, spell), 6);
    assert_eq!(t.obj_now(skull).zone, Zone::Exile);
    assert!(swamps.iter().all(|s| is_tapped(&t, *s)));
}

/// A payment that needs the card of a permanent sacrificed for mana is planned with one whose
/// ability takes nothing else, where there's one: Lotus Petal's rather than Overeager Apprentice's
/// ("Discard a card, Sacrifice this creature: Add {B}{B}{B}."), which it isn't planned with
/// (register `default-cost-helpers`). Before the review of work item property-tests-3 Empty the
/// Pits ({X}{X}{B}{B}{B}{B}) was offered with X = 3 (found by the random boards above, seed
/// 1750), but the cheapest payment used the Apprentice's card, no other was looked for, and the
/// casting was reversed.
#[test]
fn a_card_fed_to_delve_is_of_a_permanent_whose_ability_takes_nothing_else() {
    cr!("601.2g", "601.2h", "702.66a");
    interp!("default-cost-helpers", "default-numbers");
    for card in ["Empty the Pits", "Lotus Petal", "Overeager Apprentice"] {
        supported(card);
    }
    let mut t = TestGame::new(2);
    let lands = [t.lands(P0, "Swamp", 1), t.lands(P0, "Mountain", 1)].concat();
    let petals = [(); 2].map(|_| t.battlefield(P0, "Lotus Petal"));
    let apprentice = t.battlefield(P0, "Overeager Apprentice");
    t.hand(P0, "Hill Giant");
    for _ in 0..2 {
        t.graveyard(P0, "Hill Giant");
    }
    t.set_step(P0, Step::PrecombatMain);
    let pits = t.hand(P0, "Empty the Pits");
    // Seven mana and three cards: the two there, and a Petal's.
    let spell = t.cast(P0, pits).go();
    assert_eq!(offered_x_max(&t, P0), Some(3));
    assert_eq!(x_of(&t, spell), Some(3));
    assert_eq!(mana_spent(&t, spell), 7);
    let cast = &t.obj(spell).stack.as_ref().unwrap().cast;
    assert_eq!(cast.delved.len(), 3);
    let exiled = |o: &ObjectId| t.obj_now(*o).zone == Zone::Exile;
    assert_eq!(petals.iter().filter(|p| exiled(p)).count(), 1);
    assert_eq!(t.obj_now(apprentice).zone, Zone::Graveyard(P0));
    assert!(lands.iter().all(|l| is_tapped(&t, *l)));
}
