//! CR 107.4e, 601.2b, 601.2g-h: on random small boards, a spell with monocolored hybrid symbols
//! ({2/W}) and convoke, improvise or delve is offered whenever, with some of them announced as
//! {2}, mana and what those keywords take can pay for it; it's then paid for by default, and
//! never where nothing does. An X is then the greatest that can be paid for (CR 107.3a). What
//! each permanent can pay is written out by hand ([`KINDS`]) and every choice is tried
//! ([`Board::greatest_x`]); nothing of the engine's payment code is used.
//! MTG_TWOBRID_SEED and MTG_TWOBRID_BOARDS try other boards.

use crate::r105_util::card_from_text;
use crate::r601_audit_common::*;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// A permanent: the mana its mana ability makes one of ("" if it has none), its colors if it's a
/// creature, whether it's an artifact, and whether its mana ability taps and sacrifices it.
type Kind = (
    &'static str,
    &'static str,
    Option<&'static str>,
    bool,
    bool,
    bool,
);
const KINDS: [Kind; 15] = [
    ("Plains", "W", None, false, true, false),
    ("Mountain", "R", None, false, true, false),
    ("Swamp", "B", None, false, true, false),
    ("Badlands", "BR", None, false, true, false),
    ("Wastes", "C", None, false, true, false),
    ("Savannah Lions", "", Some("W"), false, false, false),
    ("Goblin Piker", "", Some("R"), false, false, false),
    ("Grizzly Bears", "", Some("G"), false, false, false),
    ("Llanowar Elves", "G", Some("G"), false, true, false),
    ("Birds of Paradise", "WUBRG", Some("G"), false, true, false),
    ("Blood Pet", "B", Some("B"), false, false, true),
    ("Ornithopter", "", Some(""), true, false, false),
    ("Bonesplitter", "", None, true, false, false),
    ("Mox Pearl", "W", None, true, true, false),
    ("Lotus Petal", "WUBRG", None, true, true, true),
];

/// Costs: a color for each symbol of two halves, in small letters, then the others.
const COSTS: [&str; 16] = [
    "www", "rrr", "bbb", "wbr", "wb", "rr", "ww1", "br1", "wwW", "rbW", "wR", "b11", "Xww", "Xb1",
    "XWW", "XR",
];

/// A small deterministic generator (xorshift).
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as usize % n
    }
}

#[derive(Debug)]
struct Board {
    /// The permanents, and whether each came under its controller's control this turn.
    there: Vec<(Kind, bool)>,
    graveyard: usize,
    cost: &'static str,
    keywords: Vec<&'static str>,
}

impl Board {
    fn random(seed: u64) -> Board {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        r.below(2);
        let all = ["Convoke", "Improvise", "Delve"];
        let mut keywords = vec![all[r.below(3)]];
        let other = all[r.below(3)];
        if r.below(3) == 0 && !keywords.contains(&other) {
            keywords.push(other);
        }
        let delve = keywords.contains(&"Delve");
        Board {
            there: (0..1 + r.below(6))
                .map(|_| (KINDS[r.below(KINDS.len())], r.below(3) == 0))
                .collect(),
            graveyard: if delve { r.below(5) } else { 0 },
            cost: COSTS[r.below(COSTS.len())],
            keywords,
        }
    }

    fn has(&self, keyword: &str) -> bool {
        self.keywords.contains(&keyword)
    }

    /// The mana a permanent makes: a creature that came this turn isn't tapped for it (302.6).
    fn makes(&self, (kind, new): &(Kind, bool)) -> &'static str {
        match kind.4 && kind.2.is_some() && *new {
            true => "",
            false => kind.1,
        }
    }

    /// What each permanent and each card in the graveyard can pay: symbols of these colors, or
    /// one generic mana.
    fn payers(&self) -> Vec<String> {
        let mut out = vec![String::new(); self.graveyard];
        for of in &self.there {
            let (_, _, creature, artifact, _, goes) = of.0;
            let made = self.makes(of);
            let convoke = creature.filter(|_| self.has("Convoke"));
            if !made.is_empty() || convoke.is_some() || artifact && self.has("Improvise") {
                out.push(format!("{made}{}", convoke.unwrap_or("")));
            }
            // (Its card is then in the graveyard. For a spell with another of the keywords such a
            // payment isn't planned: register `default-cost-helpers`, (3).)
            if goes && self.keywords == ["Delve"] {
                out.push(String::new());
            }
        }
        out
    }

    /// The greatest X (0 if the cost has none) with which what there is pays for the spell, with
    /// some of the symbols of two halves paid with {2}.
    fn greatest_x(&self) -> Option<usize> {
        let payers = self.payers();
        let two: Vec<char> = self.cost.chars().filter(|c| c.is_lowercase()).collect();
        let printed = self.cost.chars().filter(|c| c.is_uppercase() && *c != 'X');
        let printed: Vec<char> = printed.collect();
        let ones = self.cost.chars().filter(|c| *c == '1').count();
        let left = |as_two: u32| {
            let of = |i: &usize| as_two >> i & 1 == 0;
            let mut colored = printed.clone();
            let halves = (0..two.len()).filter(of);
            colored.extend(halves.map(|i| two[i].to_ascii_uppercase()));
            let others = colored.len() + ones + 2 * as_two.count_ones() as usize;
            let left = payers.len().checked_sub(others)?;
            matched(&colored, &payers).then_some(left)
        };
        let left = (0..1u32 << two.len()).filter_map(left).max()?;
        Some(if self.cost.contains('X') { left } else { 0 })
    }

    /// Whether castability may count something for mana and for one of the keywords (register
    /// `castability-is-optimistic`).
    fn counted_twice(&self) -> bool {
        self.there.iter().any(|of| {
            let (_, _, creature, artifact, _, goes) = of.0;
            !self.makes(of).is_empty()
                && (creature.is_some() && self.has("Convoke")
                    || artifact && self.has("Improvise")
                    || goes && self.has("Delve"))
        })
    }

    /// Whether the engine offers the spell, and its X (0 if it has none) if it's cast then, all by
    /// default.
    fn engine(&self) -> (bool, Option<usize>) {
        let symbol = |c: char| match c.is_lowercase() {
            true => format!("{{2/{}}}", c.to_ascii_uppercase()),
            false => format!("{{{c}}}"),
        };
        let cost: String = self.cost.chars().map(symbol).collect();
        let text = self.keywords.join("\n");
        let def = card_from_text("Test Javelin", &cost, "Sorcery", None, &text);
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        for ((name, ..), new) in &self.there {
            match new {
                true => t.battlefield_sick(P0, name),
                false => t.battlefield(P0, name),
            };
        }
        for _ in 0..self.graveyard {
            t.graveyard(P0, "Forest");
        }
        let card = t.custom(P0, def, Zone::Hand(P0));
        let offered = can_cast(&mut t, P0, card, CastMethod::Normal);
        let spell = t.cast(P0, card).try_go().ok();
        let x = |id| t.g.obj(id).stack.as_ref().and_then(|s| s.x);
        (offered, spell.map(|id| x(id).unwrap_or(0) as usize))
    }
}

/// Whether each of `symbols` can be paid by a different one of `payers`.
fn matched(symbols: &[char], payers: &[String]) -> bool {
    let Some((s, rest)) = symbols.split_first() else {
        return true;
    };
    (0..payers.len()).any(|i| {
        payers[i].contains(*s) && !payers[..i].contains(&payers[i]) && {
            let mut left = payers.to_vec();
            left.remove(i);
            matched(rest, &left)
        }
    })
}

#[test]
fn a_spell_with_symbols_of_two_halves_is_paid_for_whenever_it_can_be() {
    cr!("107.3a", "107.4e", "601.2b", "601.2g", "601.2h", "702.51a", "702.66a", "702.126a");
    interp!("hybrid-half-for-a-reduction");
    interp!("default-cost-helpers");
    interp!("default-numbers");
    interp!("castability-is-optimistic");
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_TWOBRID_SEED").unwrap_or(1);
    let boards = from_env("MTG_TWOBRID_BOARDS").unwrap_or(300);
    let (mut paid, mut too_much) = (0, 0);
    let mut wrong: Vec<String> = Vec::new();
    for seed in first..first + boards {
        let b = Board::random(seed);
        let ((offered, cast), x) = (b.engine(), b.greatest_x());
        let offered_too = offered && x.is_none() && b.counted_twice();
        if cast != x || offered != x.is_some() && !offered_too {
            wrong.push(format!(
                "offered {offered}, cast with {cast:?}, not {x:?}: seed {seed}: {b:?}"
            ));
        }
        paid += x.is_some() as u32;
        too_much += offered_too as u32;
    }
    eprintln!("{boards} boards, {paid} spells paid for, {too_much} offered in vain");
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
    assert!(paid > boards as u32 / 5 && paid < boards as u32, "{paid}");
}
