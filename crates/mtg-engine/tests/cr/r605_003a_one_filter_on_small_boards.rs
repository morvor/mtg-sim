//! CR 601.2g, 605.3a: on random small boards with one mana ability that costs mana (a filter,
//! such as a Signet's "{1}, {T}: Add {U}{R}."), a spell is offered exactly when some way of
//! using the mana abilities there pays for it, and a cast that's offered is paid for by
//! default. What each permanent makes is written out by hand ([`ways`], [`filter`]) and every
//! combination is tried; nothing of the engine's payment planner is used. (Found in the review
//! of item leftovers-dec23-1: Mantis Rider wasn't offered with an Izzet Signet, Llanowar Elves
//! and a Tundra, whose mana was planned for the Signet's {1}.)

use crate::r105_util::card_from_text;
use crate::r601_audit_common::can_cast;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The types one mana can be, or that can pay one symbol: letters of "WUBRGC".
type Types = &'static str;
const ANY: Types = "WUBRG";
const GENERIC: Types = "WUBRGC";

/// The permanents on the boards, and what one payment can get from each. (Each makes one mana:
/// what a Sol Ring that pays a Signet's {1} makes besides isn't planned for the rest of the
/// cost, `docs/agents/engine-gaps.md`.)
const SOURCES: [&str; 9] = [
    "Island",
    "Forest",
    "Mountain",
    "Plains",
    "Tundra",
    "Azorius Guildgate",
    "Llanowar Elves",
    "Birds of Paradise",
    "Lotus Petal",
];

fn ways(name: &str) -> Vec<Vec<Types>> {
    match name {
        "Island" => vec![vec!["U"]],
        "Forest" | "Llanowar Elves" => vec![vec!["G"]],
        "Mountain" => vec![vec!["R"]],
        "Plains" => vec![vec!["W"]],
        "Tundra" | "Azorius Guildgate" => vec![vec!["WU"]],
        "Birds of Paradise" | "Lotus Petal" => vec![vec![ANY]],
        // "{T}: Add {C}."
        "Cascade Bluffs" | "Shimmering Grotto" => vec![vec!["C"]],
        "Izzet Signet" | "Golgari Signet" | "Celestial Prism" => vec![],
        n => panic!("{n}"),
    }
}

/// The filters: what the ability that costs mana costs, and what it adds.
const FILTERS: [&str; 5] = [
    "Izzet Signet",
    "Golgari Signet",
    "Celestial Prism",
    "Cascade Bluffs",
    "Shimmering Grotto",
];

fn filter(name: &str) -> (Vec<Types>, Vec<Vec<Types>>) {
    match name {
        // "{1}, {T}: Add {U}{R}." "{1}, {T}: Add {B}{G}."
        "Izzet Signet" => (vec![GENERIC], vec![vec!["U", "R"]]),
        "Golgari Signet" => (vec![GENERIC], vec![vec!["B", "G"]]),
        // "{2}, {T}: Add one mana of any color."
        "Celestial Prism" => (vec![GENERIC, GENERIC], vec![vec![ANY]]),
        // "{U/R}, {T}: Add {U}{U}, {U}{R}, or {R}{R}."
        "Cascade Bluffs" => (vec!["UR"], vec![vec!["UR", "UR"]]),
        // "{1}, {T}: Add one mana of any color."
        "Shimmering Grotto" => (vec![GENERIC], vec![vec![ANY]]),
        n => panic!("{n}"),
    }
}

/// Whether each symbol can be paid with a different mana, `own` first with `mana` and then the
/// others with what's left of it and `made`.
fn pays(own: &[Types], symbols: &[Types], mana: &[Types], made: &[Types]) -> bool {
    if let Some((s, own)) = own.split_first() {
        return (0..mana.len()).any(|i| {
            let mut rest = mana.to_vec();
            let m = rest.remove(i);
            m.contains(|c| s.contains(c)) && pays(own, symbols, &rest, made)
        });
    }
    let Some((s, symbols)) = symbols.split_first() else {
        return true;
    };
    let all: Vec<Types> = mana.iter().chain(made).copied().collect();
    (0..all.len()).any(|i| {
        let mut rest = all.clone();
        let m = rest.remove(i);
        m.contains(|c| s.contains(c)) && pays(&[], symbols, &rest, &[])
    })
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
    names: Vec<&'static str>,
    filter: &'static str,
    pool: Vec<Types>,
    cost: String,
    symbols: Vec<Types>,
    card: ObjectId,
}

impl Board {
    fn random(seed: u64) -> Board {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            r.below(2);
        }
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let names: Vec<&str> = (0..1 + r.below(5))
            .map(|_| SOURCES[r.below(SOURCES.len())])
            .collect();
        for n in &names {
            t.battlefield(P0, n);
        }
        let filter = FILTERS[r.below(FILTERS.len())];
        t.battlefield(P0, filter);
        let mut pool = Vec::new();
        for _ in 0..r.below(6).saturating_sub(3) {
            let i = r.below(3);
            pool.push(["W", "R", "G"][i]);
            let ty = [ManaType::W, ManaType::R, ManaType::G][i];
            t.g.player_mut(P0).mana_pool.add_type(ty, 1);
        }
        let mut symbols = Vec::new();
        let mut cost = String::new();
        let generic = r.below(3);
        if generic > 0 {
            cost = format!("{{{generic}}}");
        }
        for _ in 0..1 + r.below(4) {
            let (s, types) = [
                ("{W}", "W"),
                ("{U}", "U"),
                ("{B}", "B"),
                ("{R}", "R"),
                ("{G}", "G"),
                ("{W/U}", "WU"),
                ("{R/G}", "RG"),
            ][r.below(7)];
            cost += s;
            symbols.push(types);
        }
        symbols.extend(vec![GENERIC; generic]);
        let card = card_from_text("Test Giant", &cost, "Creature — Giant", Some((3, 3)), "");
        let card = t.custom(P0, card, Zone::Hand(P0));
        Board {
            t,
            names,
            filter,
            pool,
            cost,
            symbols,
            card,
        }
    }

    /// Whether some way of using the permanents' mana abilities pays for the spell.
    fn payable(&self) -> bool {
        let with = |mut all: Vec<Vec<Vec<Types>>>, own: &[Types], made: &[Types]| {
            all.iter_mut().for_each(|w| w.push(vec![]));
            let mut choice = vec![0; all.len()];
            loop {
                let used = all.iter().zip(&choice).flat_map(|(w, c)| w[*c].clone());
                let mana: Vec<Types> = self.pool.iter().copied().chain(used).collect();
                if pays(own, &self.symbols, &mana, made) {
                    return true;
                }
                let Some(i) = (0..all.len()).find(|&i| choice[i] + 1 < all[i].len()) else {
                    return false;
                };
                choice[i] += 1;
                choice[..i].iter_mut().for_each(|c| *c = 0);
            }
        };
        let all: Vec<Vec<Vec<Types>>> = self.names.iter().map(|n| ways(n)).collect();
        let (own, made) = filter(self.filter);
        let mut unfiltered = all.clone();
        unfiltered.push(ways(self.filter));
        with(unfiltered, &[], &[]) || made.iter().any(|m| with(all.clone(), &own, m))
    }
}

#[test]
fn a_spell_is_castable_exactly_when_mana_and_one_filter_pay_for_it() {
    cr!("601.2g", "605.3a");
    interp!("automatic-mana-payment");
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_FILTER_SEED").unwrap_or(1);
    let boards = from_env("MTG_FILTER_BOARDS").unwrap_or(150);
    let (mut castable, mut filtered) = (0, 0);
    for seed in first..first + boards {
        let mut b = Board::random(seed);
        let (names, filter, pool) = (&b.names, b.filter, &b.pool);
        let on = format!("seed {seed}: {} with {names:?}, {filter}, {pool:?}", b.cost);
        let offered = can_cast(&mut b.t, P0, b.card, CastMethod::Normal);
        assert_eq!(offered, b.payable(), "{on}");
        let cast = b.t.cast(P0, b.card).try_go();
        assert_eq!(cast.is_ok(), offered, "{on}: {cast:?}");
        castable += offered as usize;
        let last = b.t.named_on_battlefield(b.filter)[0];
        filtered += (offered && b.t.obj(last).tapped) as usize;
    }
    // Both answers come up, and so do casts that need the filter.
    assert!(castable as u64 >= boards / 5 && castable as u64 <= boards * 4 / 5);
    assert!(filtered as u64 >= boards / 20, "{filtered}");
}
