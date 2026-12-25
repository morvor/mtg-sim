//! CR 605.3a, 605.3c, 601.2g: on random small boards, a cost is offered whenever some way of using
//! the mana abilities there pays it with at most one that costs mana (as many as a payment
//! plans), and never when no way does, with however many of them. A creature whose ability costs
//! mana (Blood Celebrant) may be sacrificed to another mana ability (Phyrexian Tower) for that
//! mana, as it's activated before its cost is paid (602.2b, 113.7a); it can't be activated again
//! to pay for itself. What's offered is then paid. What each permanent makes is written out by
//! hand ([`abilities`]) and every order tried; nothing of the engine's payment planner is used.
//! MTG_ALTAR_SEED and MTG_ALTAR_BOARDS try other boards. (Found by the review of item
//! rulesguru-2: such a payment was planned without end where the mana the creature is sacrificed
//! for can't pay its ability's cost, as with Ashnod's Altar.)

use crate::r105_util::card_from_text;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::Action;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::collections::BTreeSet;

/// The types of mana, in the order of [`State::pool`].
const TYPES: &str = "WUBRGC";
const ANY: &str = "WUBRG";

/// A mana ability.
struct Makes {
    /// The mana it costs: letters of [`TYPES`], and "1" for one mana of any type.
    mana: &'static str,
    taps: bool,
    /// Whether it sacrifices a creature.
    creature: bool,
    /// For each mana it makes, the types it can be.
    makes: &'static [&'static str],
}

fn abilities(name: &str) -> Vec<Makes> {
    let a = |mana, taps, creature, makes| Makes {
        mana,
        taps,
        creature,
        makes,
    };
    match name {
        "Swamp" => vec![a("", true, false, &["B"])],
        "Forest" => vec![a("", true, false, &["G"])],
        "Wastes" => vec![a("", true, false, &["C"])],
        "Phyrexian Tower" => vec![a("", true, false, &["C"]), a("", true, true, &["B", "B"])],
        "Ashnod's Altar" => vec![a("", false, true, &["C", "C"])],
        "Phyrexian Altar" => vec![a("", false, true, &[ANY])],
        "Blood Celebrant" => vec![a("B", false, false, &[ANY])],
        "Orochi Leafcaller" => vec![a("G", false, false, &[ANY])],
        "Agent of Stromgald" => vec![a("R", false, false, &["B"])],
        "Bog Initiate" => vec![a("1", false, false, &["B"])],
        "Nomadic Elf" => vec![a("1G", false, false, &[ANY])],
        "Skyshroud Elf" => vec![a("", true, false, &["G"]), a("1", false, false, &["RW"])],
        "Grizzly Bears" | "Test Adept" => vec![],
        n => panic!("{n}"),
    }
}

const FILTERS: [&str; 6] = [
    "Blood Celebrant",
    "Orochi Leafcaller",
    "Agent of Stromgald",
    "Bog Initiate",
    "Nomadic Elf",
    "Skyshroud Elf",
];
const OUTLETS: [&str; 3] = ["Phyrexian Tower", "Ashnod's Altar", "Phyrexian Altar"];
const LANDS: [&str; 3] = ["Swamp", "Forest", "Wastes"];
const OTHERS: [&str; 4] = ["Swamp", "Forest", "Wastes", "Grizzly Bears"];
const COSTS: [&str; 14] = [
    "B", "R", "W", "G", "C", "1R", "1B", "1C", "RR", "WB", "GU", "11", "1W", "CR",
];

fn is_creature(name: &str) -> bool {
    FILTERS.contains(&name) || ["Grizzly Bears", "Test Adept"].contains(&name)
}

/// How things are while a cost is paid.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct State {
    /// Whether each permanent is tapped; `None` once it's gone.
    there: Vec<Option<bool>>,
    /// The mana there is, of each of [`TYPES`].
    pool: [u8; 6],
    /// How many abilities that cost mana were activated.
    filters: usize,
}

impl State {
    /// The ways to pay `cost` with the mana there is.
    fn less(&self, cost: &str) -> Vec<State> {
        let mut ways = vec![self.clone()];
        for c in cost.chars() {
            let mut next = Vec::new();
            for s in &ways {
                for (i, t) in TYPES.chars().enumerate() {
                    if (c == '1' || c == t) && s.pool[i] > 0 {
                        let mut s = s.clone();
                        s.pool[i] -= 1;
                        next.push(s);
                    }
                }
            }
            ways = next;
        }
        ways
    }

    /// The ways it can be with the mana `makes`.
    fn with(&self, makes: &[&str]) -> Vec<State> {
        let mut ways = vec![self.clone()];
        for types in makes {
            let of = |s: &State| -> Vec<State> {
                let each = types.chars().map(|t| {
                    let mut s = s.clone();
                    s.pool[TYPES.find(t).unwrap()] += 1;
                    s
                });
                each.collect()
            };
            ways = ways.iter().flat_map(of).collect();
        }
        ways
    }
}

/// Which ways to pay are tried.
#[derive(Clone, Copy)]
struct Ways {
    /// How many mana abilities that cost mana may be activated.
    filters: usize,
    /// Whether a creature may be sacrificed for the cost of its own mana ability.
    own: bool,
}

/// What costs mana: a spell from the hand, one with a creature sacrificed as an additional
/// cost, or an ability of a creature.
#[derive(Clone, Copy, PartialEq, Debug)]
enum What {
    Spell,
    SpellWithSacrifice,
    Ability,
}

/// A small deterministic generator (xorshift).
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as usize % n
    }

    fn of<'a>(&mut self, names: &[&'a str]) -> &'a str {
        names[self.below(names.len())]
    }
}

#[derive(Debug)]
struct Board {
    names: Vec<&'static str>,
    cost: &'static str,
    what: What,
}

impl Board {
    fn random(seed: u64) -> Board {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        r.below(2);
        let mut names = vec![r.of(&FILTERS), r.of(&OUTLETS)];
        // (On half of the boards it's the only creature, but for one with the ability to pay.)
        let alone = r.below(2) == 0;
        for _ in 0..r.below(4) {
            names.push(match r.below(4) {
                0 if !alone => r.of(&FILTERS),
                0 | 1 => r.of(&OUTLETS),
                _ if alone => r.of(&LANDS),
                _ => r.of(&OTHERS),
            });
        }
        // (Phyrexian Tower is legendary.)
        let tower = |n: &&str| *n == "Phyrexian Tower";
        if names.iter().filter(|n| tower(n)).count() > 1 {
            names.retain(|n| !tower(n));
            names.push("Phyrexian Tower");
        }
        let what = [What::Spell, What::SpellWithSacrifice, What::Ability][r.below(3)];
        if what == What::Ability {
            names.push("Test Adept");
        }
        let cost = r.of(&COSTS);
        Board { names, cost, what }
    }

    /// Every way things can be once `cost` is paid from `from` in one of `ways`. `begun`: the
    /// abilities activated and not resolved yet (CR 605.3c).
    fn paid(
        &self,
        cost: &str,
        from: State,
        begun: &[(usize, usize)],
        ways: Ways,
    ) -> BTreeSet<State> {
        let mut out = BTreeSet::new();
        let mut seen = BTreeSet::from([from.clone()]);
        let mut todo = vec![from];
        while let Some(s) = todo.pop() {
            out.extend(s.less(cost));
            for (i, name) in self.names.iter().enumerate() {
                for (k, a) in abilities(name).iter().enumerate() {
                    let Some(tapped) = s.there[i] else {
                        continue;
                    };
                    if a.taps && tapped || begun.contains(&(i, k)) {
                        continue;
                    }
                    let mut now = s.clone();
                    if a.taps {
                        now.there[i] = Some(true);
                    }
                    let after: Vec<State> = if a.creature {
                        let creatures =
                            (0..self.names.len()).filter(|j| is_creature(self.names[*j]));
                        let there = creatures.filter(|j| {
                            let own = begun.iter().any(|(i, _)| i == j);
                            now.there[*j].is_some() && (ways.own || !own)
                        });
                        let gone = there.map(|j| {
                            let mut s = now.clone();
                            s.there[j] = None;
                            s
                        });
                        gone.collect()
                    } else if a.mana.is_empty() {
                        vec![now]
                    } else if s.filters < ways.filters {
                        now.filters += 1;
                        let begun = [begun, &[(i, k)]].concat();
                        self.paid(a.mana, now, &begun, ways).into_iter().collect()
                    } else {
                        continue;
                    };
                    for s in after.iter().flat_map(|s| s.with(a.makes)) {
                        if seen.insert(s.clone()) {
                            todo.push(s);
                        }
                    }
                }
            }
        }
        out
    }

    /// Whether the cost can be paid in one of `ways`.
    fn payable(&self, ways: Ways) -> bool {
        let start = State {
            there: vec![Some(false); self.names.len()],
            pool: [0; 6],
            filters: 0,
        };
        let after = self.paid(self.cost, start, &[], ways);
        let creature = |s: &State| {
            (0..self.names.len()).any(|i| s.there[i].is_some() && is_creature(self.names[i]))
        };
        after
            .iter()
            .any(|s| self.what != What::SpellWithSacrifice || creature(s))
    }

    /// The game, and the card or the creature with the ability.
    fn game(&self) -> (TestGame, ObjectId) {
        let any = self.cost.chars().filter(|c| *c == '1').count();
        let mut cost = if any > 0 {
            format!("{{{any}}}")
        } else {
            String::new()
        };
        for c in self.cost.chars().filter(|c| *c != '1') {
            cost.push_str(&format!("{{{c}}}"));
        }
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let mut source = None;
        for name in &self.names {
            if *name == "Test Adept" {
                let text = format!("{cost}: You gain 1 life.");
                let def = card_from_text(name, "{W}", "Creature — Cleric", Some((1, 1)), &text);
                source = Some(t.custom(P0, def, Zone::Battlefield));
            } else {
                t.battlefield(P0, name);
            }
        }
        let text = match self.what {
            What::Spell => "You gain 1 life.",
            _ => {
                "As an additional cost to cast this spell, sacrifice a creature.\nYou gain 1 life."
            }
        };
        let id = source.unwrap_or_else(|| {
            let def = card_from_text("Test Prayer", &cost, "Instant", None, text);
            t.custom(P0, def, Zone::Hand(P0))
        });
        t.g.recompute();
        t.g.turn.priority = Some(P0);
        (t, id)
    }

    /// Whether the engine offers it, and whether it's paid then.
    fn engine(&self) -> (bool, bool) {
        let (mut t, id) = self.game();
        let actions = t.g.legal_actions(P0);
        if self.what == What::Ability {
            let abilities = &t.g.obj(id).chars.abilities;
            let ability = abilities
                .iter()
                .find(|a| matches!(a.kind, AbilityKind::Activated(_)))
                .unwrap()
                .uid;
            let source = id;
            let offered = actions.contains(&Action::Activate { source, ability });
            return (offered, t.activate(P0, id, 0, &[]).is_ok());
        }
        let offered = actions.contains(&Action::Cast {
            card: id,
            method: CastMethod::Normal,
        });
        (offered, t.cast(P0, id).try_go().is_ok())
    }
}

#[test]
fn a_cost_is_offered_when_one_ability_that_costs_mana_pays_for_it() {
    cr!("605.3a", "605.3c", "601.2g", "602.2b", "118.3");
    interp!("automatic-mana-payment");
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_ALTAR_SEED").unwrap_or(1);
    let boards = from_env("MTG_ALTAR_BOARDS").unwrap_or(250);
    let ways = |filters, own| Ways { filters, own };
    let (mut paid, mut with_one, mut with_own, mut more) = (0, 0, 0, 0);
    let mut wrong: Vec<String> = Vec::new();
    for seed in first..first + boards {
        let b = Board::random(seed);
        let (offered, done) = b.engine();
        let (none, one) = (b.payable(ways(0, true)), b.payable(ways(1, true)));
        if offered != done {
            wrong.push(format!(
                "offered {offered}, paid {done}: seed {seed}: {b:?}"
            ));
        }
        if one && !offered {
            wrong.push(format!("not offered: seed {seed}: {b:?}"));
        }
        if offered && !one {
            more += 1;
            if !b.payable(ways(5, true)) {
                wrong.push(format!("can't be paid: seed {seed}: {b:?}"));
            }
        }
        paid += offered as u32;
        with_one += (one && !none) as u32;
        with_own += (one && !none && !b.payable(ways(1, false))) as u32;
    }
    eprintln!(
        "{boards} boards: {paid} costs paid, {with_one} only with one ability that costs mana \
         ({with_own} of them with its creature sacrificed for that), {more} only with several"
    );
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
    if from_env("MTG_ALTAR_SEED").is_none() && boards == 250 {
        assert!(paid >= 100 && with_one >= 15 && with_own >= 1);
    }
}

#[test]
fn a_permanent_is_sacrificed_for_the_cost_of_its_own_mana_ability_if_that_pays_it() {
    cr!("605.3a", "601.2g", "118.3");
    for (names, cost, yes) in [
        // Krark-Clan Ironworks: "Sacrifice an artifact: Add {C}{C}." Urn of Godfire: "{2}: Add
        // one mana of any color."
        (vec!["Krark-Clan Ironworks", "Urn of Godfire"], "R", true),
        (vec!["Krark-Clan Ironworks", "Urn of Godfire"], "RR", false),
        // Ashnod's Altar's {C}{C} doesn't pay Blood Celebrant's {B}.
        (vec!["Ashnod's Altar", "Blood Celebrant"], "R", false),
        (vec!["Ashnod's Altar", "Blood Celebrant"], "11", true),
        (
            vec!["Ashnod's Altar", "Blood Celebrant", "Swamp"],
            "R",
            true,
        ),
        // Phyrexian Tower's {B}{B} does, and leaves a {B}; Phyrexian Altar would leave nothing.
        (
            vec!["Phyrexian Altar", "Phyrexian Tower", "Blood Celebrant"],
            "WB",
            true,
        ),
        (vec!["Phyrexian Altar", "Blood Celebrant"], "WB", false),
        // Nomadic Elf's {1} is paid with the Altar's {C}: the Swamp makes the {B}.
        (
            vec!["Nomadic Elf", "Ashnod's Altar", "Forest", "Swamp"],
            "WB",
            true,
        ),
        (vec!["Nomadic Elf", "Ashnod's Altar", "Swamp"], "WB", false),
    ] {
        let what = What::Spell;
        let b = Board { names, cost, what };
        assert_eq!(b.engine(), (yes, yes), "{b:?}");
    }
}
