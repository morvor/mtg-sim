//! CR 601.2b, 601.2f-h, 602.2b: costs whose hybrid symbols are announced before the reductions
//! apply (register `hybrid-half-for-a-reduction`) and that take cards from the graveyard too:
//! Underworld Breach's escape cost, "Exile two creature cards from your graveyard" and delve.
//! Whether one can be paid depends on the halves, the reductions and a minimum total cost
//! (Trinisphere), on the mana that may be spent on it (CR 106.6), and on the permanents
//! sacrificed for mana, whose cards can then be exiled for it (register `default-cost-helpers`).
//! Some boards by hand, and random small ones against a model of the rules that tries
//! everything (MTG_HYBRID_SEED and MTG_HYBRID_BOARDS try others).

use crate::r105_util::card_from_text;
use crate::r601_audit_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Action, Agent, Answer, Decision, PassiveAgent};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

const ESCAPE: CastMethod = CastMethod::Keyword(KeywordKind::Escape);

/// P0's main phase, with Underworld Breach ("Each nonland card in your graveyard has escape.
/// The escape cost is equal to the card's mana cost plus exile three other cards from your
/// graveyard.") and `names` on the battlefield, and `cards` other cards in P0's graveyard.
fn with_breach(names: &[&str], cards: usize) -> (TestGame, Vec<ObjectId>) {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Underworld Breach");
    let on = names.iter().map(|n| t.battlefield(P0, n)).collect();
    for _ in 0..cards {
        t.graveyard(P0, "Forest");
    }
    (t, on)
}

/// Flame Javelin ({2/R}{2/R}{2/R}) with Goblin Electromancer ("Instant and sorcery spells you
/// cast cost {1} less to cast.") costs {1}{R}{R} if one symbol is announced as {2}: Reckless
/// Barbarian ("Sacrifice this creature: Add {R}{R}.") and a Forest pay that, and the Barbarian
/// is the third card exiled.
#[test]
fn a_reduced_half_is_paid_with_the_mana_of_a_permanent_then_exiled() {
    cr!("107.4e", "118.7a", "601.2b", "601.2f", "601.2g", "601.2h", "702.138a");
    ruling!(
        "Flame Javelin",
        "it applies to a monocolored hybrid spell only if you've chosen a method of paying for it that includes generic mana"
    );
    interp!("hybrid-half-for-a-reduction");
    interp!("default-cost-helpers");
    for third in ["Goblin Electromancer", "Hill Giant"] {
        let less = third == "Goblin Electromancer";
        let (mut t, on) = with_breach(&["Forest", "Reckless Barbarian", third], 2);
        let javelin = t.graveyard(P0, "Flame Javelin");
        assert_eq!(can_cast(&mut t, P0, javelin, ESCAPE), less);
        let cast = t.cast(P0, javelin).method(ESCAPE).target(P1).try_go();
        assert_eq!(cast.is_ok(), less);
        assert_eq!(is_tapped(&t, on[0]), less);
        assert_eq!(t.in_exile("Reckless Barbarian"), less);
        assert_eq!(t.graveyard_size(P0), if less { 0 } else { 3 });
    }
}

/// The same with the halves announced: one symbol as {2} can be paid, three as {R} can't
/// (the reduction finds no generic mana, CR 118.7a), and the casting is reversed.
#[test]
fn announced_halves_bind_a_cost_that_exiles_a_permanent_sacrificed_for_mana() {
    cr!("601.2b", "601.2f", "734.1", "118.7a");
    interp!("hybrid-half-for-a-reduction");
    // "How will you pay {2/R}?": either way, {R}, {2}.
    for (halves, payable) in [([2, 1, 1], true), ([1, 1, 2], true), ([1, 1, 1], false)] {
        let names = ["Forest", "Reckless Barbarian", "Goblin Electromancer"];
        let (mut t, on) = with_breach(&names, 2);
        let javelin = t.graveyard(P0, "Flame Javelin");
        for h in halves {
            choose_option(&mut t, P0, h);
        }
        let cast = t.cast(P0, javelin).method(ESCAPE).target(P1).try_go();
        assert_eq!(cast.is_ok(), payable, "{halves:?}");
        assert_eq!(t.on_battlefield(on[1]), !payable, "{halves:?}");
        assert_eq!(t.in_exile("Reckless Barbarian"), payable, "{halves:?}");
    }
}

/// Trinisphere ("each spell that would cost less than three mana to cast costs three mana to
/// cast") applies to what the reductions leave: with two Goblin Electromancers, {R}{R} becomes
/// {1}{R}{R}, more than the Barbarian alone pays.
#[test]
fn a_minimum_total_cost_raises_what_the_reductions_leave() {
    cr!("601.2f", "601.2g", "601.2h", "702.138a");
    interp!("hybrid-half-for-a-reduction");
    interp!("default-cost-helpers");
    for (trinisphere, forest, payable) in [
        (false, false, true),
        (true, false, false),
        (true, true, true),
    ] {
        let mut names = vec!["Reckless Barbarian"];
        names.extend(["Goblin Electromancer"; 2]);
        names.extend(trinisphere.then_some("Trinisphere"));
        names.extend(forest.then_some("Forest"));
        let (mut t, on) = with_breach(&names, 2);
        let javelin = t.graveyard(P0, "Flame Javelin");
        let case = format!("Trinisphere {trinisphere}, a Forest {forest}");
        assert_eq!(can_cast(&mut t, P0, javelin, ESCAPE), payable, "{case}");
        let cast = t.cast(P0, javelin).method(ESCAPE).target(P1).try_go();
        assert_eq!(cast.is_ok(), payable, "{case}");
        assert_eq!(t.on_battlefield(on[0]), !payable, "{case}");
        assert_eq!(t.in_exile("Reckless Barbarian"), payable, "{case}");
    }
}

/// Two Ancient Ziggurats ("Spend this mana only to cast a creature spell.") can't pay for Flame
/// Javelin: with two Goblin Electromancers it isn't cast for {R}{R}, one symbol announced as
/// {2}, but for {2}{R}, two of them so, with a Mountain and Blood Vassal ("Sacrifice this
/// creature: Add {B}{B}."), the third card exiled.
#[test]
fn the_halves_are_settled_with_mana_that_may_be_spent_on_the_spell() {
    cr!("106.6", "601.2b", "601.2f", "601.2g", "601.2h");
    interp!("hybrid-half-for-a-reduction");
    interp!("default-cost-helpers");
    let names = [
        "Ancient Ziggurat",
        "Ancient Ziggurat",
        "Mountain",
        "Blood Vassal",
        "Goblin Electromancer",
        "Goblin Electromancer",
    ];
    let (mut t, on) = with_breach(&names, 2);
    let javelin = t.graveyard(P0, "Flame Javelin");
    assert!(can_cast(&mut t, P0, javelin, ESCAPE));
    let spell = t.cast(P0, javelin).method(ESCAPE).target(P1).go();
    assert_eq!(mana_spent(&t, spell), 3);
    assert!(!is_tapped(&t, on[0]) && !is_tapped(&t, on[1]) && is_tapped(&t, on[2]));
    assert!(t.in_exile("Blood Vassal"));
    // A creature spell with the same cost: {R}{R} from the Ziggurats, and with three cards in
    // the graveyard nothing is sacrificed.
    let mut names = names.to_vec();
    names[4..].fill("Ruby Medallion");
    let (mut t, on) = with_breach(&names, 3);
    let archaic = t.graveyard(P0, "Magmablood Archaic");
    let spell = t.cast(P0, archaic).method(ESCAPE).go();
    assert_eq!(mana_spent(&t, spell), 2);
    assert!(t.on_battlefield(on[3]));
}

/// Teval, Arbiter of Virtue ("Spells you cast have delve.") and Murderous Redcap
/// ({2}{B/R}{B/R}) with Ruby Medallion ("Red spells you cast cost {1} less to cast."):
/// {1}{B/R}{B/R}, for Reckless Barbarian's {R}{R} and its card.
#[test]
fn a_reduced_cost_with_hybrid_symbols_is_delved_with_a_permanent_sacrificed_for_mana() {
    cr!("601.2f", "601.2g", "601.2h", "702.66a", "702.66b");
    interp!("default-cost-helpers");
    for medallion in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Teval, Arbiter of Virtue");
        if medallion {
            t.battlefield(P0, "Ruby Medallion");
        }
        t.battlefield(P0, "Reckless Barbarian");
        let redcap = t.hand(P0, "Murderous Redcap");
        let normal = CastMethod::Normal;
        assert_eq!(can_cast(&mut t, P0, redcap, normal), medallion);
        assert_eq!(t.cast(P0, redcap).try_go().is_ok(), medallion);
        assert_eq!(t.in_exile("Reckless Barbarian"), medallion);
    }
}

/// An activated ability: "{2/R}{2/R}, Exile two creature cards from your graveyard: ..." with
/// Training Grounds ("Activated abilities of creatures you control cost {2} less to activate.
/// This effect can't reduce the mana in that cost to less than one mana.") and one such card
/// there. Blood Vassal pays {2}, both symbols announced as {2}, and is the other card.
#[test]
fn an_abilitys_halves_with_a_card_its_mana_puts_into_the_graveyard() {
    cr!("602.2b", "601.2b", "601.2f", "601.2g", "601.2h", "118.7a");
    interp!("hybrid-half-for-a-reduction");
    interp!("default-cost-helpers");
    for reducer in ["Training Grounds", "Heartstone"] {
        let less = reducer == "Training Grounds";
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, reducer);
        t.battlefield(P0, "Blood Vassal");
        t.graveyard(P0, "Grizzly Bears");
        let text = "{2/R}{2/R}, Exile two creature cards from your graveyard: You gain 1 life.";
        let def = card_from_text(
            "Test Mourner",
            "{1}",
            "Creature — Zombie",
            Some((2, 2)),
            text,
        );
        let mourner = t.custom(P0, def, Zone::Battlefield);
        t.g.recompute();
        assert_eq!(t.activate(P0, mourner, 0, &[]).is_ok(), less, "{reducer}");
        assert_eq!(t.in_exile("Blood Vassal"), less, "{reducer}");
    }
}

// ---------------------------------------------------------------------------
// Random small boards
// ---------------------------------------------------------------------------

/// What a cost is of, as far as the effects and the restrictions on mana here ask.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Of {
    Spell,
    Creature,
    Noncreature,
    InstantOrSorcery,
    Artifact,
    Red,
    Multicolored,
    Minotaur,
    Ability,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum How {
    /// From the graveyard, for the escape cost Underworld Breach gives it.
    Breach,
    /// From the hand, with the delve Teval, Arbiter of Virtue gives it.
    Delve,
    /// The ability of a test creature with this text.
    Text(&'static str),
}

/// A cost, written out by hand.
struct Cost {
    name: &'static str,
    how: How,
    /// Its hybrid symbols: the colors that can pay each, and the generic mana that can.
    hybrid: &'static [(&'static str, usize)],
    /// The colors of its Phyrexian symbols.
    phyrexian: &'static str,
    generic: usize,
    /// How many cards it exiles from the graveyard, and whether they must be creature cards.
    exile: (usize, bool),
    of: &'static [Of],
}

const R2: (&str, usize) = ("R", 2);
const W2: (&str, usize) = ("W", 2);

const COSTS: [Cost; 16] = {
    use How::*;
    use Of::*;
    const fn cost(
        name: &'static str,
        how: How,
        hybrid: &'static [(&'static str, usize)],
        generic: usize,
        exile: (usize, bool),
        of: &'static [Of],
    ) -> Cost {
        Cost {
            name,
            how,
            hybrid,
            phyrexian: "",
            generic,
            exile,
            of,
        }
    }
    const THREE: (usize, bool) = (3, false);
    const NONE: (usize, bool) = (0, false);
    const RED_SORCERY: &[Of] = &[Spell, Noncreature, InstantOrSorcery, Red, Multicolored];
    const REDCAP: &[Of] = &[Spell, Creature, Red, Multicolored];
    const INSTANT: &[Of] = &[Spell, Noncreature, InstantOrSorcery];
    [
        cost(
            "Flame Javelin",
            Breach,
            &[R2, R2, R2],
            0,
            THREE,
            &[Spell, Noncreature, InstantOrSorcery, Red],
        ),
        cost(
            "Spectral Procession",
            Breach,
            &[W2, W2, W2],
            0,
            THREE,
            &[Spell, Noncreature, InstantOrSorcery],
        ),
        cost(
            "Riverwheel Sweep",
            Breach,
            &[("U", 2), R2, W2],
            0,
            THREE,
            RED_SORCERY,
        ),
        cost(
            "Magmablood Archaic",
            Breach,
            &[R2, R2, R2],
            0,
            THREE,
            &[Spell, Creature, Red],
        ),
        cost(
            "Boros Reckoner",
            Breach,
            &[("RW", 0), ("RW", 0), ("RW", 0)],
            0,
            THREE,
            &[Spell, Creature, Red, Multicolored, Minotaur],
        ),
        cost(
            "Murderous Redcap",
            Breach,
            &[("BR", 0), ("BR", 0)],
            2,
            THREE,
            REDCAP,
        ),
        cost(
            "Kitchen Finks",
            Breach,
            &[("GW", 0), ("GW", 0)],
            1,
            THREE,
            &[Spell, Creature, Multicolored],
        ),
        cost(
            "Reaper King",
            Breach,
            &[W2, ("U", 2), ("B", 2), R2, ("G", 2)],
            0,
            THREE,
            &[Spell, Creature, Artifact, Red, Multicolored],
        ),
        cost(
            "Murderous Redcap",
            Delve,
            &[("BR", 0), ("BR", 0)],
            2,
            NONE,
            REDCAP,
        ),
        cost(
            "Boros Reckoner",
            Delve,
            &[("RW", 0), ("RW", 0), ("RW", 0)],
            0,
            NONE,
            &[Spell, Creature, Red, Multicolored, Minotaur],
        ),
        cost(
            "Test Mourner",
            Text("{2/R}{2/B}, Exile two creature cards from your graveyard: You gain 1 life."),
            &[R2, ("B", 2)],
            0,
            (2, true),
            &[Ability],
        ),
        cost(
            "Test Digger",
            Text("{1}{R/B}{2/W}, Exile a creature card from your graveyard: You gain 1 life."),
            &[("BR", 0), W2],
            1,
            (1, true),
            &[Ability],
        ),
        cost(
            "Test Reaper",
            Text("{2/W}{2/W}{2/W}, Exile three cards from your graveyard: You gain 1 life."),
            &[W2, W2, W2],
            0,
            THREE,
            &[Ability],
        ),
        Cost {
            phyrexian: "G",
            ..cost("Mutagenic Growth", Breach, &[], 0, THREE, INSTANT)
        },
        Cost {
            phyrexian: "BB",
            ..cost("Dismember", Breach, &[], 1, THREE, INSTANT)
        },
        Cost {
            phyrexian: "RB",
            ..cost(
                "Test Flayer",
                Text("{R/P}{B/P}, Exile two creature cards from your graveyard: You gain 1 life."),
                &[],
                0,
                (2, true),
                &[Ability],
            )
        },
    ]
};

/// An effect that changes total costs.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Change {
    More(usize),
    Less(usize),
    /// "This effect can't reduce the mana in that cost to less than one mana."
    LessButOne(usize),
    /// Mana of these colors less; `true`: "only the amount of colored mana you pay".
    Colors(&'static str, bool),
}

/// The permanents that change costs, and which.
const CHANGERS: [(&str, Of, Change); 10] = [
    (
        "Goblin Electromancer",
        Of::InstantOrSorcery,
        Change::Less(1),
    ),
    ("Helm of Awakening", Of::Spell, Change::Less(1)),
    ("Ruby Medallion", Of::Red, Change::Less(1)),
    ("Etherium Sculptor", Of::Artifact, Change::Less(1)),
    ("Ragemonger", Of::Minotaur, Change::Colors("BR", true)),
    ("Test Prism", Of::Spell, Change::Colors("WUBRG", false)),
    ("Sphere of Resistance", Of::Spell, Change::More(1)),
    (
        "Thalia, Guardian of Thraben",
        Of::Noncreature,
        Change::More(1),
    ),
    ("Heartstone", Of::Ability, Change::LessButOne(1)),
    ("Training Grounds", Of::Ability, Change::LessButOne(2)),
];

/// A permanent with one mana ability.
struct Source {
    name: &'static str,
    /// The mana it makes: the types each can be, letters of "WUBRGC".
    mana: &'static [&'static str],
    /// Whether it's sacrificed for it, and is a creature card.
    sacrificed: Option<bool>,
    /// "Spend this mana only to cast ..." or "to activate abilities".
    only: Option<Of>,
}

const ANY: &str = "WUBRG";

const SOURCES: [Source; 15] = {
    const fn tap(name: &'static str, mana: &'static [&'static str], only: Option<Of>) -> Source {
        Source {
            name,
            mana,
            sacrificed: None,
            only,
        }
    }
    const fn sac(name: &'static str, mana: &'static [&'static str], creature: bool) -> Source {
        Source {
            name,
            mana,
            sacrificed: Some(creature),
            only: None,
        }
    }
    [
        tap("Mountain", &["R"], None),
        tap("Plains", &["W"], None),
        tap("Swamp", &["B"], None),
        tap("Forest", &["G"], None),
        tap("Wastes", &["C"], None),
        tap("Ancient Ziggurat", &[ANY], Some(Of::Creature)),
        tap("Pillar of the Paruns", &[ANY], Some(Of::Multicolored)),
        tap("Mishra's Workshop", &["C", "C", "C"], Some(Of::Artifact)),
        tap("Omen Hawker", &["C", "U"], Some(Of::Ability)),
        sac("Reckless Barbarian", &["R", "R"], true),
        sac("Reckless Barbarian", &["R", "R"], true),
        sac("Blood Vassal", &["B", "B"], true),
        sac("Composite Golem", &["W", "U", "B", "R", "G"], true),
        sac("Lotus Petal", &[ANY], false),
        Source {
            only: Some(Of::Creature),
            ..sac("Test Kindler", &["R", "R"], true)
        },
    ]
};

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

/// How many of each kind of hybrid symbol were announced with their first half, and with
/// their second.
type Said = Vec<((&'static str, usize), [usize; 2])>;

struct Board {
    t: TestGame,
    cost: &'static Cost,
    changes: Vec<(&'static str, Change)>,
    trinisphere: bool,
    sources: Vec<&'static Source>,
    /// The other cards in the graveyard: whether each is a creature card.
    graveyard: Vec<bool>,
    /// The spell's card, or the permanent with the ability.
    src: ObjectId,
}

impl Board {
    fn random(seed: u64) -> Board {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            r.below(2);
        }
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P1, "Grizzly Bears");
        let cost = &COSTS[r.below(COSTS.len())];
        let test = |t: &mut TestGame, name: &str, ty: &str, pt, text: &str| {
            let def = card_from_text(name, "{1}", ty, pt, text);
            t.custom(P0, def, Zone::Battlefield)
        };
        let creature = "Creature — Zombie";
        let src = match cost.how {
            How::Breach => {
                t.battlefield(P0, "Underworld Breach");
                t.graveyard(P0, cost.name)
            }
            How::Delve => {
                t.battlefield(P0, "Teval, Arbiter of Virtue");
                t.hand(P0, cost.name)
            }
            How::Text(text) => test(&mut t, cost.name, creature, Some((2, 2)), text),
        };
        let that_apply: Vec<_> = CHANGERS
            .iter()
            .filter(|(_, of, _)| cost.of.contains(of))
            .collect();
        let changes: Vec<(&str, Change)> = (0..r.below(4))
            .map(|_| that_apply[r.below(that_apply.len())])
            .map(|(name, _, change)| (*name, *change))
            .collect();
        for (name, _) in &changes {
            if *name == "Test Prism" {
                let text = "Spells you cast cost {W}{U}{B}{R}{G} less to cast.";
                test(&mut t, name, "Artifact", None, text);
            } else {
                // (P1's Thalia as well: "Noncreature spells cost {1} more to cast.")
                let p = if name.starts_with("Thalia") { P1 } else { P0 };
                t.battlefield(p, name);
            }
        }
        let trinisphere = cost.of.contains(&Of::Spell) && r.below(5) == 0;
        if trinisphere {
            t.battlefield(P1, "Trinisphere");
        }
        let sources: Vec<&Source> = (0..1 + r.below(6))
            .map(|_| &SOURCES[r.below(SOURCES.len())])
            .collect();
        for s in &sources {
            if s.name == "Test Kindler" {
                let text = "Sacrifice this creature: Add {R}{R}. Spend this mana only to cast creature spells.";
                test(&mut t, s.name, creature, Some((1, 1)), text);
            } else {
                t.battlefield(P0, s.name);
            }
        }
        let most = if cost.how == How::Delve {
            3
        } else {
            cost.exile.0 + 2
        };
        let graveyard: Vec<bool> = (0..r.below(most)).map(|_| r.below(2) == 0).collect();
        for creature in &graveyard {
            t.graveyard(P0, if *creature { "Hill Giant" } else { "Forest" });
        }
        t.g.recompute();
        Board {
            t,
            cost,
            changes,
            trinisphere,
            sources,
            graveyard,
            src,
        }
    }

    fn describe(&self) -> String {
        format!(
            "{} ({:?}) with {:?}{}, {:?}, creature cards in the graveyard {:?}",
            self.cost.name,
            self.cost.how,
            self.changes.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
            if self.trinisphere {
                ", Trinisphere"
            } else {
                ""
            },
            self.sources.iter().map(|s| s.name).collect::<Vec<_>>(),
            self.graveyard,
        )
    }

    /// The total costs (its colored mana as letters, and its generic mana) that the halves,
    /// announced as `said` as far as that goes, and the orders of the reductions allow.
    fn totals(&self, said: &Said) -> BTreeSet<(String, usize)> {
        // The halves: the colors, then the generic one.
        let mut announced = vec![(String::new(), self.cost.generic, Said::new())];
        for symbol in self.cost.hybrid {
            let (colors, generic) = *symbol;
            let halves: Vec<(String, usize)> = colors
                .chars()
                .map(|c| (c.to_string(), 0))
                .chain((generic > 0).then(|| (String::new(), generic)))
                .collect();
            let with = |(c, n, said): &(String, usize, Said)| {
                let one = |(k, (color, generic)): (usize, &(String, usize))| {
                    let mut said = said.clone();
                    add(&mut said, *symbol, k);
                    (format!("{c}{color}"), n + generic, said)
                };
                halves.iter().enumerate().map(one).collect::<Vec<_>>()
            };
            announced = announced.iter().flat_map(with).collect();
        }
        // A Phyrexian symbol: a mana of its color, or 2 life.
        for color in self.cost.phyrexian.chars() {
            let with = |(c, n, said): (String, usize, Said)| {
                [(format!("{c}{color}"), n, said.clone()), (c, n, said)]
            };
            announced = announced.into_iter().flat_map(with).collect();
        }
        announced.retain(|(_, _, v)| {
            said.iter().all(|(s, n)| {
                let got = v.iter().find(|(x, _)| x == s).unwrap().1;
                got[0] >= n[0] && got[1] >= n[1]
            })
        });
        let of = |f: &dyn Fn(&Change) -> bool| -> Vec<Change> {
            let c = self.changes.iter().map(|(_, c)| *c);
            c.filter(|c| f(c)).collect()
        };
        let more = of(&|c| matches!(c, Change::More(_)));
        let less = of(&|c| !matches!(c, Change::More(_)));
        let mut out = BTreeSet::new();
        for (colored, mut generic, _) in announced {
            for c in &more {
                generic += if let Change::More(n) = c { *n } else { 0 };
            }
            in_every_order(&less, (colored, generic), &mut out);
        }
        let raised = |(c, n): (String, usize)| {
            let least = if self.trinisphere { 3 } else { 0 };
            let n = n.max(least - c.len().min(least));
            (c, n)
        };
        out.into_iter().map(raised).collect()
    }

    /// Whether the cost can be paid with the halves `said`, with mana spent only as it may be
    /// (or, without `restrictions`, on anything).
    fn payable(&self, said: &Said, restrictions: bool) -> bool {
        let c = self.cost;
        let totals = self.totals(said);
        (0..1u32 << self.sources.len()).any(|used| {
            let used = self
                .sources
                .iter()
                .enumerate()
                .filter(|(i, _)| used >> i & 1 == 1);
            let used: Vec<&Source> = used.map(|(_, s)| *s).collect();
            // (A permanent can be sacrificed for mana that can't be spent on the cost, too.)
            let may = |s: &&&Source| !restrictions || s.only.is_none_or(|o| c.of.contains(&o));
            let mana = used.iter().filter(may).flat_map(|s| s.mana);
            let mana: Vec<&str> = mana.copied().collect();
            let mut cards = self.graveyard.clone();
            cards.extend(used.iter().filter_map(|s| s.sacrificed));
            let (exiled, creatures) = c.exile;
            let can_be = cards.iter().filter(|is| **is || !creatures).count();
            let Some(spare) = can_be.checked_sub(exiled) else {
                return false;
            };
            totals.iter().any(|(colored, generic)| {
                // CR 601.2g: only "if the total cost includes a mana payment".
                if colored.len() + generic == 0 {
                    return used.is_empty();
                }
                let delved = if c.how == How::Delve { spare } else { 0 };
                let left = colored.len() + generic - delved.min(*generic);
                mana.len() >= left && pays(colored, &mana)
            })
        })
    }

    fn casts(&self) -> bool {
        !matches!(self.cost.how, How::Text(_))
    }

    fn method(&self) -> CastMethod {
        match self.cost.how {
            How::Breach => ESCAPE,
            _ => CastMethod::Normal,
        }
    }

    fn offered(&mut self) -> bool {
        if self.casts() {
            let method = self.method();
            return can_cast(&mut self.t, P0, self.src, method);
        }
        self.t.g.turn.priority = Some(P0);
        let abilities = &self.t.g.obj(self.src).chars.abilities;
        let activated = |a: &&ability::Ability| matches!(a.kind, AbilityKind::Activated(_));
        let action = Action::Activate {
            source: self.src,
            ability: abilities.iter().find(activated).unwrap().uid,
        };
        self.t.g.legal_actions(P0).contains(&action)
    }

    fn pay(&mut self) -> Result<(), String> {
        let r = if self.casts() {
            let method = self.method();
            let r = self.t.cast(P0, self.src).method(method).try_go();
            r.map(|_| ())
        } else {
            self.t.activate(P0, self.src, 0, &[]).map(|_| ())
        };
        r.map_err(|e| e.0)
    }
}

/// One more `symbol` announced with its half `k`.
fn add(said: &mut Said, symbol: (&'static str, usize), k: usize) {
    match said.iter_mut().find(|(s, _)| *s == symbol) {
        Some((_, n)) => n[k] += 1,
        None => said.push((symbol, if k == 0 { [1, 0] } else { [0, 1] })),
    }
}

/// CR 601.2f: "If multiple cost reductions apply, the player may apply them in any order."
fn in_every_order(left: &[Change], cost: (String, usize), out: &mut BTreeSet<(String, usize)>) {
    if left.is_empty() {
        out.insert(cost.clone());
    }
    for i in 0..left.len() {
        let mut rest = left.to_vec();
        let (mut colored, mut generic) = cost.clone();
        match rest.remove(i) {
            Change::More(_) => unreachable!("an increase"),
            Change::Less(n) => generic = generic.saturating_sub(n),
            Change::LessButOne(n) => {
                let most = (colored.len() + generic).saturating_sub(1);
                generic -= n.min(most).min(generic);
            }
            Change::Colors(colors, only_colored) => {
                for c in colors.chars() {
                    match colored.find(c) {
                        Some(i) => drop(colored.remove(i)),
                        // CR 118.7b-c.
                        None if !only_colored => generic = generic.saturating_sub(1),
                        None => {}
                    }
                }
            }
        }
        in_every_order(&rest, (colored, generic), out);
    }
}

/// Whether each letter of `colored` can be paid with a different one of `mana`.
fn pays(colored: &str, mana: &[&str]) -> bool {
    let Some(c) = colored.chars().next() else {
        return true;
    };
    (0..mana.len()).any(|i| {
        mana[i].contains(c) && {
            let mut rest = mana.to_vec();
            rest.remove(i);
            pays(&colored[1..], &rest)
        }
    })
}

/// Announces halves at random, and notes them.
struct Announcer {
    rng: Rng,
    said: Arc<Mutex<Vec<(String, usize)>>>,
}

impl Agent for Announcer {
    fn decide(&mut self, _g: &Game, _p: PlayerId, d: &Decision) -> Answer {
        match d {
            Decision::Priority { .. } => return Answer::Action(Action::Pass),
            Decision::ChooseOption { prompt, .. } => {
                let symbol = prompt.strip_prefix("How will you pay ");
                if let Some(s) = symbol.filter(|s| !s.contains("/P}")) {
                    let k = self.rng.below(3);
                    let symbol = s.trim_end_matches('?').to_string();
                    self.said.lock().unwrap().push((symbol, k));
                    return Answer::Index(k);
                }
            }
            _ => {}
        }
        Answer::Default
    }
}

/// The hybrid symbol written `s` ("{2/R}", "{B/R}"), as in [`COSTS`], and whether its first
/// half is the first there.
fn symbol(cost: &Cost, s: &str) -> ((&'static str, usize), bool) {
    let inside = s.trim_matches(['{', '}']);
    let (a, b) = inside.split_once('/').expect("a hybrid symbol");
    let is = |(colors, generic): &&(&str, usize)| {
        if *generic > 0 {
            a == "2" && *colors == b
        } else {
            colors.contains(a) && colors.contains(b)
        }
    };
    let found = *cost.hybrid.iter().find(is).expect("a symbol of the cost");
    (found, found.1 > 0 || found.0.starts_with(a))
}

#[test]
fn a_cost_is_offered_exactly_when_some_halves_and_sources_pay_it() {
    cr!(
        "106.6", "107.4e", "118.3", "118.7a", "118.7b", "601.2b", "601.2f", "601.2g", "601.2h",
        "602.2b", "702.66a"
    );
    interp!("hybrid-half-for-a-reduction");
    interp!("default-cost-helpers");
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_HYBRID_SEED").unwrap_or(1);
    let boards = from_env("MTG_HYBRID_BOARDS").unwrap_or(200);
    let (mut paid, mut fed, mut announced) = (0, 0, [0; 2]);
    let mut wrong: Vec<String> = Vec::new();
    for seed in first..first + boards {
        let mut b = Board::random(seed);
        let on = format!("seed {seed}: {}", b.describe());
        let offered = b.offered();
        let payable = b.payable(&vec![], true);
        // The check whether something can be cast or activated is optimistic about
        // restrictions on mana (register `castability-is-optimistic`).
        if payable && !offered || offered && !b.payable(&vec![], false) {
            wrong.push(format!("offered is {offered}: {on}"));
            continue;
        }
        let result = b.pay();
        if result.is_ok() != payable {
            wrong.push(format!("payable is {payable}, {result:?}: {on}"));
            continue;
        }
        paid += u32::from(payable);
        let sacrificed = b.sources.iter().filter(|s| s.sacrificed.is_some());
        let gone = sacrificed.filter(|s| b.t.in_exile(s.name)).count();
        fed += u32::from(gone > 0);
        // With the halves announced at random.
        let mut b = Board::random(seed);
        let log = Arc::new(Mutex::new(Vec::new()));
        let rng = Rng(!seed);
        let said = log.clone();
        b.t.g.set_agents(vec![
            Box::new(Announcer { rng, said }),
            Box::new(PassiveAgent),
        ]);
        let result = b.pay();
        let mut said = Said::new();
        for (s, k) in log.lock().unwrap().iter().filter(|(_, k)| *k > 0) {
            let (symbol, in_order) = symbol(b.cost, s);
            add(&mut said, symbol, if in_order { k - 1 } else { 2 - k });
        }
        let payable = b.payable(&said, true);
        if result.is_ok() != payable {
            wrong.push(format!(
                "payable is {payable}, {result:?} with {said:?}: {on}"
            ));
        }
        if !said.is_empty() {
            announced[usize::from(payable)] += 1;
        }
    }
    eprintln!(
        "{boards} boards: {paid} costs paid, {fed} with the card of a permanent sacrificed for \
         mana exiled; halves announced that could be paid {}, that couldn't {}",
        announced[1], announced[0]
    );
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
    if first == 1 && boards == 200 {
        assert!(paid >= 40 && fed >= 10, "{paid} paid, {fed} fed");
    }
}
