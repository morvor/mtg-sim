//! CR 601.2g-h, 702.126a: on random small boards, a spell with improvise can be cast whenever
//! some choice of the artifacts to tap leaves a rest that mana can pay, and it's then paid for
//! by default, with the greatest X that can be paid for (`default-numbers`). What each artifact
//! can do is written out by hand and every choice is tried ([`Board::payable`]); nothing of the
//! engine's payment code is used.

use crate::r601_audit_common::*;
use mtg_engine::eval::Ctx;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const LANDS: [(&str, &str); 5] = [
    ("Island", "U"),
    ("Island", "U"),
    ("Mountain", "R"),
    ("Forest", "G"),
    ("Volcanic Island", "UR"),
];

/// The artifacts, each with the types of mana that tapping it for mana can make.
const ARTIFACTS: [(&str, &str); 9] = [
    ("Ornithopter", ""),
    ("Ornithopter", ""),
    ("Mox Sapphire", "U"),
    ("Mox Ruby", "R"),
    ("Darksteel Citadel", "C"),
    (PETAL, "WUBRG"),
    // "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell." None of the
    // spells here is an artifact, but it can pay for a Signet's ability.
    (POWERSTONE, ""),
    (STATUARY, ""),
    (SIGNET, ""),
];
/// "{T}, Sacrifice this artifact: Add one mana of any color."
const PETAL: &str = "Lotus Petal";
const POWERSTONE: &str = "Powerstone";
/// "Nonartifact spells you cast have improvise."
const STATUARY: &str = "Inspiring Statuary";
/// "{1}, {T}: Add {U}{R}."
const SIGNET: &str = "Izzet Signet";

/// "{T}, Sacrifice an artifact: Add {R}{R}." (not an artifact itself)
const STOKER: &str = "Krark-Clan Stoker";
/// "Sacrifice an artifact: Add {C}{C}." (an artifact, which it can sacrifice)
const IRONWORKS: &str = "Krark-Clan Ironworks";

/// Spells with improvise, and spells Inspiring Statuary gives it.
const SPELLS: [(&str, bool); 7] = [
    ("Reverse Engineer", false),
    ("Whir of Invention", false),
    ("Bastion Inventor", false),
    ("Wind-Kin Raiders", false),
    ("Air Elemental", true),
    ("Shivan Dragon", true),
    ("Blaze", true),
];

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

struct Artifact {
    name: &'static str,
    makes: &'static str,
    tapped: bool,
}

struct Board {
    t: TestGame,
    lands: Vec<&'static str>,
    artifacts: Vec<Artifact>,
    stokers: usize,
    ironworks: bool,
    /// The spell has improvise only from Inspiring Statuary.
    given: bool,
    card: ObjectId,
    symbols: Vec<char>,
    generic: usize,
    xs: usize,
    on: String,
}

/// What a choice so far comes to: the mana made, that made by sacrificing Krark-Clan Ironworks,
/// how many Powerstones make mana (which pays only an Izzet Signet's {1} here), the Signets used
/// for mana, each with the color of what sacrificing it then makes (if it is), the artifacts
/// tapped for improvise, and the Krark-Clan Stokers and Inspiring Statuaries left.
#[derive(Clone, Default)]
struct Choice {
    mana: Vec<&'static str>,
    last: Vec<&'static str>,
    powerstones: usize,
    signets: Vec<Option<&'static str>>,
    improvised: usize,
    stokers: usize,
    statuaries: usize,
}

impl Choice {
    /// Whether the mana there is once the Signets have been used, in some order, is `enough`.
    fn some_order(mut self, enough: &dyn Fn(&[&'static str]) -> bool) -> bool {
        // (The Ironworks is sacrificed when it has no Signet left to sacrifice.)
        if !self.signets.contains(&Some("C")) {
            self.mana.append(&mut self.last);
        }
        if self.signets.is_empty() {
            return enough(&self.mana);
        }
        (0..self.signets.len()).any(|i| {
            if self.signets[..i].contains(&self.signets[i]) {
                return false;
            }
            // What the Signet is sacrificed for can't pay its {1}.
            let after = |mut c: Choice| {
                let sacrificed = c.signets.remove(i);
                c.mana.extend(["U", "R"]);
                c.mana.extend(sacrificed.iter().flat_map(|made| [*made; 2]));
                c.some_order(enough)
            };
            if self.powerstones > 0 {
                let mut c = self.clone();
                c.powerstones -= 1;
                return after(c);
            }
            (0..self.mana.len()).any(|m| {
                let mut c = self.clone();
                let one = c.mana.remove(m);
                !self.mana[..m].contains(&one) && after(c)
            })
        })
    }
}

impl Board {
    fn random(seed: u64) -> Board {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            r.below(2);
        }
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Ornithopter");
        let (spell, given) = SPELLS[r.below(SPELLS.len())];
        let mut names = Vec::new();
        let mut lands = Vec::new();
        for _ in 0..1 + r.below(4) {
            let (name, types) = LANDS[r.below(LANDS.len())];
            t.battlefield(P0, name);
            names.push(name);
            lands.push(types);
        }
        let stokers = [0, 0, 0, 0, 1, 2][r.below(6)];
        for _ in 0..stokers {
            t.battlefield(P0, STOKER);
            names.push(STOKER);
        }
        let ironworks = r.one_in(8);
        let mut kinds: Vec<(&str, &str)> = Vec::new();
        if given {
            kinds.push(ARTIFACTS[7]);
        }
        if ironworks {
            kinds.push((IRONWORKS, ""));
        }
        for _ in 0..r.below(5) {
            kinds.push(ARTIFACTS[r.below(ARTIFACTS.len())]);
        }
        let mut artifacts = Vec::new();
        while !kinds.is_empty() {
            // In a random order.
            let (name, makes) = kinds.remove(r.below(kinds.len()));
            let id = if name == POWERSTONE {
                let mut ctx = Ctx::new(None, P0);
                mtg_engine::tokens::create_named_tokens(&mut t.g, "1:Powerstone", &mut ctx);
                *t.g.battlefield.last().unwrap()
            } else {
                t.battlefield(P0, name)
            };
            names.push(name);
            let tapped = r.one_in(8);
            t.g.objects[id.0 as usize].tapped = tapped;
            if tapped {
                names.push("(tapped)");
            }
            artifacts.push(Artifact {
                name,
                makes,
                tapped,
            });
        }
        t.g.dirty = true;
        t.set_step(P0, Step::PrecombatMain);
        t.library_top(P0, "Ornithopter");
        let card = t.hand(P0, spell);
        t.g.recompute();
        let cost = t.obj(card).chars.mana_cost.clone().unwrap().to_string();
        let (mut symbols, mut generic, mut xs) = (Vec::new(), 0, 0);
        for s in cost.split(['{', '}']).filter(|s| !s.is_empty()) {
            match s.parse::<usize>() {
                Ok(n) => generic += n,
                Err(_) if s == "X" => xs += 1,
                Err(_) => symbols.extend(s.chars()),
            }
        }
        Board {
            on: format!("seed {seed}: {spell} {cost} with {names:?}"),
            t,
            lands,
            artifacts,
            stokers,
            ironworks,
            given,
            card,
            symbols,
            generic,
            xs,
        }
    }

    /// Whether an artifact may be counted twice by the check for castability: tapped for
    /// improvise, and for mana or sacrificed; or its mana, which can't be spent on the spell
    /// (register `castability-is-optimistic`).
    fn counted_twice(&self) -> bool {
        let makes_mana =
            |a: &Artifact| !a.makes.is_empty() || a.name == POWERSTONE || a.name == SIGNET;
        self.stokers > 0 || self.ironworks || self.artifacts.iter().any(makes_mana)
    }

    fn payable(&self, x: usize) -> bool {
        let statuaries = self.artifacts.iter().filter(|a| a.name == STATUARY);
        let c = Choice {
            mana: self.lands.clone(),
            stokers: self.stokers,
            statuaries: statuaries.count(),
            ..Choice::default()
        };
        self.some_choice_pays(0, self.generic + self.xs * x, c)
    }

    /// Whether some use of the artifacts from the `i`th on, after `c`, pays for the spell
    /// with this much generic mana in its cost.
    fn some_choice_pays(&self, i: usize, generic: usize, c: Choice) -> bool {
        let Some(a) = self.artifacts.get(i) else {
            // The spell must still have improvise as its cost is paid.
            let improvise = c.improvised == 0 || !self.given || c.statuaries > 0;
            let paid = c.improvised.min(generic);
            let enough = |mana: &[&'static str]| {
                mana.len() + paid >= self.symbols.len() + generic && pays(&self.symbols, mana)
            };
            return improvise && c.some_order(&enough);
        };
        let next = |f: &dyn Fn(&mut Choice)| {
            let mut c = c.clone();
            f(&mut c);
            self.some_choice_pays(i + 1, generic, c)
        };
        // Sacrificed to another ability, after what's done with it `first`.
        let sacrificed = |first: &dyn Fn(&mut Choice)| {
            let with = |c: &mut Choice, made: &'static str| {
                let signets = c.signets.len();
                first(c);
                if c.signets.len() > signets {
                    c.signets[signets] = Some(made);
                } else if a.name == IRONWORKS {
                    c.last.extend([made; 2]);
                } else {
                    c.mana.extend([made; 2]);
                }
                c.statuaries -= (a.name == STATUARY) as usize;
            };
            self.ironworks && next(&|c| with(c, "C"))
                || c.stokers > 0
                    && next(&|c| {
                        with(c, "R");
                        c.stokers -= 1;
                    })
        };
        let make = |c: &mut Choice| c.mana.push(a.makes);
        let powerstone = |c: &mut Choice| c.powerstones += 1;
        let filter = |c: &mut Choice| c.signets.push(None);
        let makes = !a.tapped && !a.makes.is_empty();
        let filters = !a.tapped && a.name == SIGNET;
        next(&|_| ())
            || sacrificed(&|_| ())
            || !a.tapped && next(&|c| c.improvised += 1)
            || makes && (next(&make) || a.name != PETAL && sacrificed(&make))
            || filters && (next(&filter) || sacrificed(&filter))
            || !a.tapped && a.name == POWERSTONE && (next(&powerstone) || sacrificed(&powerstone))
    }
}

/// Whether each of `symbols` can be paid with a different one of `mana`.
fn pays(symbols: &[char], mana: &[&'static str]) -> bool {
    let Some((s, rest)) = symbols.split_first() else {
        return true;
    };
    (0..mana.len()).any(|i| {
        mana[i].contains(*s) && !mana[..i].contains(&mana[i]) && {
            let mut left = mana.to_vec();
            left.remove(i);
            pays(rest, &left)
        }
    })
}

#[test]
fn a_spell_artifacts_and_mana_can_pay_for_is_castable_and_paid_for() {
    cr!("601.2g", "601.2h", "702.126a");
    interp!("default-cost-helpers", "default-numbers");
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_IMPROVISE_SEED").unwrap_or(1);
    let boards = from_env("MTG_IMPROVISE_BOARDS").unwrap_or(200);
    let (mut castable, mut by_improvise) = (0, 0);
    for seed in first..first + boards {
        let mut b = Board::random(seed);
        let on = b.on.clone();
        let offered = can_cast(&mut b.t, P0, b.card, CastMethod::Normal);
        let expected = b.payable(0);
        if expected || !b.counted_twice() {
            assert_eq!(offered, expected, "{on}");
        }
        if !expected {
            continue;
        }
        castable += 1;
        let id = match b.t.cast_with(P0, b.card, &[]) {
            Ok(id) => id,
            Err(e) => panic!("{on}: offered, but {}", e.0),
        };
        let mut generic = b.generic;
        if b.xs > 0 {
            let x = x_of(&b.t, id).unwrap() as usize;
            let most = offered_x_max(&b.t, P0).unwrap() as usize;
            assert!(most == x || most > x && b.counted_twice(), "{on}: {most}");
            assert!(
                b.payable(x) && !(x + 1..most + 9).any(|x| b.payable(x)),
                "{on}: X = {x}"
            );
            generic += b.xs * x;
        }
        let mana = mana_spent(&b.t, id);
        assert!(mana <= b.symbols.len() + generic, "{on}");
        by_improvise += (mana < b.symbols.len() + generic) as u32;
    }
    eprintln!("{boards} boards, {castable} castable, {by_improvise} of them with improvise");
    assert!(by_improvise > 0 && castable < boards as u32);
}
