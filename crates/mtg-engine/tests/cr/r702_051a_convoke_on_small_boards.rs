//! CR 601.2g-h, 702.51a: on random small boards, a spell with convoke can be cast exactly
//! when some choice of the creatures to tap and of the mana each pays leaves a rest that
//! mana can pay (or life, for a Phyrexian symbol: CR 107.4f), and a cast that's offered is paid
//! for by default, with the greatest X that can be paid for (`default-numbers`). Every choice is
//! tried ([`Board::payable`]); nothing of the engine's payment code is used.

use crate::r601_audit_common::*;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The lands, each with the types of mana it can make.
const LANDS: [(&str, &str); 8] = [
    ("Plains", "W"),
    ("Island", "U"),
    ("Swamp", "B"),
    ("Mountain", "R"),
    ("Forest", "G"),
    ("Savannah", "GW"),
    ("Volcanic Island", "UR"),
    ("Wastes", "C"),
];

/// The creatures, each with its colors.
const CREATURES: [(&str, &str); 7] = [
    ("Savannah Lions", "W"),
    ("Fugitive Wizard", "U"),
    ("Grizzly Bears", "G"),
    ("Raging Goblin", "R"),
    ("Watchwolf", "GW"),
    ("Ornithopter", ""),
    (WAYFARER, "WUBRG"),
];
/// "~ is all colors." "Multicolored spells you cast have convoke."
const WAYFARER: &str = "Fallaji Wayfarer";

/// Creatures that make mana: "{T}: Add {G}." and "{T}: Add {W}{U}{B}{R}{G}. This mana can't
/// be spent to pay generic mana costs."
const ELVES: (&str, &str) = ("Llanowar Elves", "G");
const JEGANTHA: (&str, &str) = ("Jegantha, the Wellspring", "RG");
/// "Sacrifice a creature: Add {C}{C}."
const ALTAR: &str = "Ashnod's Altar";

/// Spells with convoke, and multicolored ones Fallaji Wayfarer gives it.
const SPELLS: [(&str, bool); 14] = [
    ("March of the Multitudes", false),
    ("Chord of Calling", false),
    ("Stoke the Flames", false),
    ("Conclave Tribunal", false),
    ("Siege Wurm", false),
    ("Lightning Helix", true),
    ("Mantis Rider", true),
    ("Obelisk Spider", true),
    ("Siege Rhino", true),
    ("Kitchen Finks", true),
    ("Ajani, Sleeper Agent", true),
    ("Tamiyo, Compleated Sage", true),
    ("Lukka, Bound to Ruin", true),
    ("Nahiri, the Unforgiving", true),
];

/// One mana: the types it can be, and whether it may pay generic mana.
type Mana = (&'static str, bool);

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

struct Creature {
    name: &'static str,
    colors: &'static str,
    tapped: bool,
}

struct Board {
    t: TestGame,
    lands: Vec<Mana>,
    creatures: Vec<Creature>,
    altar: bool,
    /// The spell has convoke only from Fallaji Wayfarer.
    given: bool,
    card: ObjectId,
    /// Its mana cost: the colors of each colored symbol (with P for a Phyrexian one), generic
    /// mana, and how often X is in it.
    symbols: Vec<String>,
    generic: usize,
    xs: usize,
    on: String,
}

/// What a choice so far comes to: the symbols and generic mana not paid, the mana made, the
/// creatures that convoke, and the Wayfarers left.
#[derive(Clone)]
struct Choice {
    symbols: Vec<String>,
    generic: usize,
    mana: Vec<Mana>,
    convoked: usize,
    wayfarers: usize,
}

impl Board {
    fn random(seed: u64) -> Board {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            r.below(2);
        }
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Grizzly Bears");
        let (spell, given) = SPELLS[r.below(SPELLS.len())];
        let mut names = Vec::new();
        let mut lands = Vec::new();
        for _ in 0..r.below(5) {
            let (name, types) = LANDS[r.below(LANDS.len())];
            t.battlefield(P0, name);
            names.push(name);
            lands.push((types, true));
        }
        let mut kinds: Vec<(&str, &str)> = Vec::new();
        if given {
            kinds.push(CREATURES[6]);
        }
        for _ in 0..r.below(5) {
            kinds.push(CREATURES[r.below(CREATURES.len())]);
        }
        if r.one_in(4) {
            kinds.push(ELVES);
        }
        if r.one_in(8) {
            kinds.push(JEGANTHA);
        }
        let altar = r.one_in(5);
        if altar {
            t.battlefield(P0, ALTAR);
            names.push(ALTAR);
        }
        let mut creatures = Vec::new();
        while !kinds.is_empty() {
            // In a random order.
            let (name, colors) = kinds.remove(r.below(kinds.len()));
            let id = t.battlefield(P0, name);
            names.push(name);
            let tapped = r.one_in(8);
            if tapped {
                t.g.objects[id.0 as usize].tapped = true;
                names.push("(tapped)");
            }
            creatures.push(Creature {
                name,
                colors,
                tapped,
            });
        }
        let life = [20, 20, 2, 1][r.below(4)];
        t.g.players[P0.idx()].life = life;
        t.g.dirty = true;
        t.set_step(P0, Step::PrecombatMain);
        let card = t.hand(P0, spell);
        t.g.recompute();
        let cost = t.obj(card).chars.mana_cost.clone().unwrap().to_string();
        let (mut symbols, mut generic, mut xs) = (Vec::new(), 0, 0);
        for s in cost.split(['{', '}']).filter(|s| !s.is_empty()) {
            match s.parse::<usize>() {
                Ok(n) => generic += n,
                Err(_) if s == "X" => xs += 1,
                Err(_) => symbols.push(s.replace('/', "")),
            }
        }
        Board {
            on: format!("seed {seed}: {spell} {cost} with {names:?} at {life} life"),
            t,
            lands,
            creatures,
            altar,
            given,
            card,
            symbols,
            generic,
            xs,
        }
    }

    /// Whether a creature may be counted twice by the check for castability: tapped for
    /// convoke, and for mana or sacrificed (register `castability-is-optimistic`).
    fn counted_twice(&self) -> bool {
        let makes_mana = |c: &Creature| c.name == ELVES.0 || c.name == JEGANTHA.0;
        self.altar || self.creatures.iter().any(makes_mana)
    }

    fn payable(&self, x: usize) -> bool {
        self.some_choice_pays(
            0,
            Choice {
                symbols: self.symbols.clone(),
                generic: self.generic + self.xs * x,
                mana: self.lands.clone(),
                convoked: 0,
                wayfarers: self.creatures.iter().filter(|c| c.name == WAYFARER).count(),
            },
        )
    }

    /// Whether some use of the creatures from the `i`th on pays what `c` leaves.
    fn some_choice_pays(&self, i: usize, c: Choice) -> bool {
        let Some(creature) = self.creatures.get(i) else {
            // The spell must still have convoke as its cost is paid.
            let convoke = c.convoked == 0 || !self.given || c.wayfarers > 0;
            let for_life = self.t.life(P0) as usize / 2;
            return convoke && pays(&c.symbols, c.generic, &c.mana, for_life);
        };
        let next = |f: &dyn Fn(&mut Choice)| {
            let mut c = c.clone();
            f(&mut c);
            self.some_choice_pays(i + 1, c)
        };
        if next(&|_| ()) {
            return true;
        }
        // The mana it makes, tapped for it.
        let made: &[Mana] = match creature.name {
            _ if creature.tapped => &[],
            n if n == ELVES.0 => &[("G", true)],
            n if n == JEGANTHA.0 => &[
                ("W", false),
                ("U", false),
                ("B", false),
                ("R", false),
                ("G", false),
            ],
            _ => &[],
        };
        // Sacrificed, after making its mana.
        if self.altar
            && next(&|c| {
                c.mana.extend(made);
                c.mana.extend([("C", true); 2]);
                c.wayfarers -= (creature.name == WAYFARER) as usize;
            })
        {
            return true;
        }
        if creature.tapped {
            return false;
        }
        if !made.is_empty() && next(&|c| c.mana.extend(made)) {
            return true;
        }
        c.generic > 0
            && next(&|c| {
                c.generic -= 1;
                c.convoked += 1;
            })
            || (0..c.symbols.len()).any(|s| {
                c.symbols[s].contains(|k| creature.colors.contains(k))
                    && next(&|c| {
                        c.symbols.remove(s);
                        c.convoked += 1;
                    })
            })
    }
}

/// Whether each of `symbols` can be paid with a different one of `mana`, or with life if it's a
/// Phyrexian one (`for_life` of them at most), and `generic` more with the others.
fn pays(symbols: &[String], generic: usize, mana: &[Mana], for_life: usize) -> bool {
    let Some((s, rest)) = symbols.split_first() else {
        return mana.iter().filter(|m| m.1).count() >= generic;
    };
    if for_life > 0 && s.contains('P') && pays(rest, generic, mana, for_life - 1) {
        return true;
    }
    (0..mana.len()).any(|i| {
        !mana[..i].contains(&mana[i]) && s.contains(|k| mana[i].0.contains(k)) && {
            let mut left = mana.to_vec();
            left.remove(i);
            pays(rest, generic, &left, for_life)
        }
    })
}

#[test]
fn a_spell_is_castable_exactly_when_creatures_and_mana_pay_for_it() {
    cr!("601.2g", "601.2h", "702.51a", "107.4f");
    interp!("default-cost-helpers", "default-numbers");
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_CONVOKE_SEED").unwrap_or(1);
    let boards = from_env("MTG_CONVOKE_BOARDS").unwrap_or(200);
    let (mut castable, mut by_convoke) = (0, 0);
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
        let life = b.t.life(P0);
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
        let convoked = b.t.obj(id).stack.as_ref().unwrap().cast.convoked.len();
        let for_life = (life - b.t.life(P0)) as usize / 2;
        assert_eq!(
            mana_spent(&b.t, id) + convoked + for_life,
            b.symbols.len() + generic,
            "{on}"
        );
        by_convoke += (convoked > 0) as u32;
    }
    eprintln!("{boards} boards, {castable} castable, {by_convoke} of them with convoke");
    assert!(by_convoke > 0 && castable < boards as u32);
}
