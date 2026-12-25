//! CR 601.2g-h, 602.2b: on random small boards, a cost that exiles cards from its player's
//! graveyard can be paid exactly when some way of using the mana abilities there, and of
//! choosing what the cost's other parts sacrifice and discard, pays for it: a permanent
//! sacrificed for its own mana, a permanent sacrificed or a card discarded for another part
//! may be among the cards exiled, and no card or permanent pays for two parts (nor for two
//! that sacrifice). Foraging and collecting evidence exile cards from there too. A cost that's
//! offered is paid, by default and with random choices. What each permanent and each cost
//! needs is written out by hand ([`ways`], [`COSTS`]) and every combination is tried; nothing
//! of the engine's payment planner is used. MTG_EXILE_SEED and MTG_EXILE_BOARDS try other boards.

use crate::r105_util::card_from_text;
use crate::r601_audit_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::agents::RandomAgent;
use mtg_engine::decision::Action;
use mtg_engine::eval::Ctx;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// One mana: the types it can be, each a letter of "WUBRGC".
pub(crate) type Mana = &'static str;
const ANY: Mana = "WUBRG";

/// What a card is, as far as the costs here ask.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Is {
    Any,
    Creature,
    Artifact,
    ArtifactOrCreature,
    Food,
}

/// Whether the card `name` is a card of that kind.
pub(crate) fn is(name: &str, what: Is) -> bool {
    let (creature, artifact) = match name {
        "Reckless Barbarian" | "Blood Vassal" | "Basal Thrull" | "Tinder Wall"
        | "Grizzly Bears" | "Hill Giant" | "Llanowar Elves" => (true, false),
        "Composite Golem" | "Gingerbrute" => (true, true),
        "Lotus Petal" | "Skull of Ramos" => (false, true),
        "Swamp" | "Island" | "Mountain" | "Forest" | "Wastes" | "Crystal Vein" | "Fiery Temper" => {
            (false, false)
        }
        n => panic!("{n}"),
    };
    match what {
        Is::Any => true,
        Is::Creature => creature,
        Is::Artifact => artifact,
        Is::ArtifactOrCreature => creature || artifact,
        Is::Food => name == "Gingerbrute",
    }
}

/// The mana value of `name`, one of the cards in the graveyards ([`Board::random`]).
fn mana_value(name: &str) -> u32 {
    match name {
        "Forest" | "Lotus Petal" => 0,
        "Grizzly Bears" => 2,
        "Hill Giant" => 4,
        n => panic!("{n}"),
    }
}

/// The permanents on the boards.
const SOURCES: [&str; 17] = [
    "Swamp",
    "Island",
    "Mountain",
    "Forest",
    "Wastes",
    "Llanowar Elves",
    "Crystal Vein",
    "Skull of Ramos",
    "Lotus Petal",
    "Blood Vassal",
    "Basal Thrull",
    "Tinder Wall",
    "Reckless Barbarian",
    "Reckless Barbarian",
    "Composite Golem",
    "Grizzly Bears",
    "Gingerbrute",
];

/// What a permanent's mana abilities can give one payment, each with whether it's
/// sacrificed.
pub(crate) fn ways(name: &str, tapped: bool) -> Vec<(Vec<Mana>, bool)> {
    let tap = |v: Vec<(Vec<Mana>, bool)>| if tapped { vec![] } else { v };
    match name {
        "Swamp" => tap(vec![(vec!["B"], false)]),
        "Island" => tap(vec![(vec!["U"], false)]),
        "Forest" | "Llanowar Elves" => tap(vec![(vec!["G"], false)]),
        "Mountain" => tap(vec![(vec!["R"], false)]),
        "Wastes" => tap(vec![(vec!["C"], false)]),
        // "{T}: Add {C}." "{T}, Sacrifice this land: Add {C}{C}."
        "Crystal Vein" => tap(vec![(vec!["C"], false), (vec!["C", "C"], true)]),
        // "{T}: Add {B}." "Sacrifice this artifact: Add {B}." Both can be used.
        "Skull of Ramos" => {
            let mut v = tap(vec![(vec!["B"], false), (vec!["B", "B"], true)]);
            v.push((vec!["B"], true));
            v
        }
        // "{T}, Sacrifice this artifact: Add one mana of any color."
        "Lotus Petal" => tap(vec![(vec![ANY], true)]),
        // "Sacrifice this creature: Add {B}{B}."
        "Blood Vassal" => vec![(vec!["B", "B"], true)],
        // "{T}, Sacrifice this creature: Add {B}{B}."
        "Basal Thrull" => tap(vec![(vec!["B", "B"], true)]),
        // "Sacrifice this creature: Add {R}{R}."
        "Tinder Wall" | "Reckless Barbarian" => vec![(vec!["R", "R"], true)],
        // "Sacrifice this creature: Add {W}{U}{B}{R}{G}."
        "Composite Golem" => vec![(vec!["W", "U", "B", "R", "G"], true)],
        "Grizzly Bears" | "Gingerbrute" => vec![],
        n => panic!("{n}"),
    }
}

/// Permanents whose mana abilities `ways` doesn't describe, so that a cost offered with one of
/// them is only checked to be paid: those that sacrifice any of a kind, with which the payment
/// plans to exile the card of one permanent, and some it doesn't plan such a cost with (register
/// `default-cost-helpers`).
const OTHERS: [&str; 9] = [
    "Phyrexian Altar",
    "Ashnod's Altar",
    "Skirk Prospector",
    "Thermopod",
    "Krark-Clan Ironworks",
    "Molt Tender",
    "Chromatic Star",
    "Overeager Apprentice",
    "Mana Flare",
];

/// How a cost is paid: to activate an ability, or to cast a spell.
#[derive(Clone, Copy, PartialEq, Debug)]
enum How {
    /// The first activated ability of this permanent.
    Ability,
    /// The ability of a test permanent with this text.
    Text(&'static str),
    Cast,
    /// From the graveyard, for the escape cost Underworld Breach gives it.
    Breach,
    /// From the graveyard, foraging as well: Osteomancer Adept's ability was activated.
    Adept,
    Escape,
}

/// A cost, written out by hand: the mana symbols other than generic, the generic mana, what
/// it sacrifices, how many cards it discards, and which cards it exiles from the graveyard,
/// those to forage or collect evidence aside.
struct Cost {
    name: &'static str,
    how: How,
    symbols: &'static str,
    generic: usize,
    sacrifice: &'static [(usize, Is)],
    discard: usize,
    /// Discarded at random: that's paid last (CR 601.2h), so none of those cards is exiled.
    at_random: bool,
    exile: &'static [(usize, Is)],
    /// "Forage": exile three cards from the graveyard or sacrifice a Food.
    forage: bool,
    /// "Collect evidence N": exile cards with total mana value N or greater from the graveyard.
    evidence: u32,
}

const fn cost(
    name: &'static str,
    how: How,
    (symbols, generic): (&'static str, usize),
    sacrifice: &'static [(usize, Is)],
    discard: usize,
    exile: &'static [(usize, Is)],
) -> Cost {
    Cost {
        name,
        how,
        symbols,
        generic,
        sacrifice,
        discard,
        at_random: false,
        exile,
        forage: false,
        evidence: 0,
    }
}

const ONE_CREATURE: &[(usize, Is)] = &[(1, Is::Creature)];

const COSTS: [Cost; 42] = [
    cost("Vault Robber", How::Ability, ("", 1), &[], 0, &[(1, Is::Creature)]),
    cost("Cryptwailing", How::Ability, ("", 1), &[], 0, &[(2, Is::Creature)]),
    cost("Drudge Spell", How::Ability, ("B", 0), &[], 0, &[(2, Is::Creature)]),
    cost("Bearscape", How::Ability, ("G", 1), &[], 0, &[(2, Is::Any)]),
    cost("Rust Harvester", How::Ability, ("", 2), &[], 0, &[(1, Is::Artifact)]),
    cost("Stonerise Spirit", How::Ability, ("", 4), &[], 0, &[(1, Is::Any)]),
    cost("Skaab Ruinator", How::Cast, ("UU", 1), &[], 0, &[(3, Is::Creature)]),
    cost("Makeshift Mauler", How::Cast, ("U", 3), &[], 0, &[(1, Is::Creature)]),
    cost("Lightning Bolt", How::Breach, ("R", 0), &[], 0, &[(3, Is::Any)]),
    cost("Hill Giant", How::Breach, ("R", 3), &[], 0, &[(3, Is::Any)]),
    cost("Village Rites", How::Breach, ("B", 0), ONE_CREATURE, 0, &[(3, Is::Any)]),
    cost(
        "Costly Plunder",
        How::Breach,
        ("B", 1),
        &[(1, Is::ArtifactOrCreature)],
        0,
        &[(3, Is::Any)],
    ),
    cost("Tormenting Voice", How::Breach, ("R", 1), &[], 1, &[(3, Is::Any)]),
    cost("Cathartic Reunion", How::Breach, ("R", 1), &[], 2, &[(3, Is::Any)]),
    Cost {
        at_random: true,
        ..cost("Sonic Burst", How::Breach, ("R", 1), &[], 1, &[(3, Is::Any)])
    },
    // Two parts exile cards, no card for both of them (CR 118.3).
    cost(
        "Cobbled Lancer",
        How::Breach,
        ("U", 0),
        &[],
        0,
        &[(1, Is::Creature), (3, Is::Any)],
    ),
    cost(
        "Makeshift Mauler",
        How::Breach,
        ("U", 3),
        &[],
        0,
        &[(1, Is::Creature), (3, Is::Any)],
    ),
    cost(
        "Skaab Ruinator",
        How::Breach,
        ("UU", 1),
        &[],
        0,
        &[(3, Is::Creature), (3, Is::Any)],
    ),
    cost("Underworld Rage-Hound", How::Escape, ("R", 3), &[], 0, &[(3, Is::Any)]),
    cost("Sentinel's Eyes", How::Escape, ("W", 0), &[], 0, &[(2, Is::Any)]),
    cost(
        "Test Altar",
        How::Text("{1}, Sacrifice a creature, Exile two creature cards from your graveyard: You gain 1 life."),
        ("", 1),
        ONE_CREATURE,
        0,
        &[(2, Is::Creature)],
    ),
    cost(
        "Test Pyre",
        How::Text("{B}, Sacrifice two creatures, Exile three creature cards from your graveyard: You gain 1 life."),
        ("B", 0),
        &[(2, Is::Creature)],
        0,
        &[(3, Is::Creature)],
    ),
    cost(
        "Test Crypt",
        How::Text("{2}, Discard a card, Exile two creature cards from your graveyard: You gain 1 life."),
        ("", 2),
        &[],
        1,
        &[(2, Is::Creature)],
    ),
    cost(
        "Test Forge",
        How::Text("{2}, Sacrifice an artifact, Exile an artifact card from your graveyard: You gain 1 life."),
        ("", 2),
        &[(1, Is::Artifact)],
        0,
        &[(1, Is::Artifact)],
    ),
    cost(
        "Test Tomb",
        How::Text("{1}, Sacrifice a creature, Discard a card, Exile four cards from your graveyard: You gain 1 life."),
        ("", 1),
        ONE_CREATURE,
        1,
        &[(4, Is::Any)],
    ),
    cost(
        "Test Vault",
        How::Text("{1}, Sacrifice a creature, Exile an artifact card from your graveyard, Exile two creature cards from your graveyard: You gain 1 life."),
        ("", 1),
        ONE_CREATURE,
        0,
        &[(1, Is::Artifact), (2, Is::Creature)],
    ),
    // No mana to pay: no mana ability is activated (CR 601.2g).
    cost(
        "Test Shrine",
        How::Text("Exile a creature card from your graveyard: You gain 1 life."),
        ("", 0),
        &[],
        0,
        &[(1, Is::Creature)],
    ),
    cost(
        "Test Shrine of Loss",
        How::Text("Sacrifice a creature, Exile two cards from your graveyard: You gain 1 life."),
        ("", 0),
        ONE_CREATURE,
        0,
        &[(2, Is::Any)],
    ),
    cost(
        "Test Well",
        How::Text("{U}{U}, Exile four cards from your graveyard: You gain 1 life."),
        ("UU", 0),
        &[],
        0,
        &[(4, Is::Any)],
    ),
    Cost {
        forage: true,
        ..cost("Camellia, the Seedmiser", How::Ability, ("", 2), &[], 0, &[])
    },
    Cost {
        forage: true,
        ..cost(
            "Test Oven",
            How::Text("{2}, Sacrifice an artifact, Forage: You gain 1 life."),
            ("", 2),
            &[(1, Is::Artifact)],
            0,
            &[],
        )
    },
    Cost {
        forage: true,
        ..cost(
            "Test Thicket",
            How::Text("{1}, Discard a card, Exile a creature card from your graveyard, Forage: You gain 1 life."),
            ("", 1),
            &[],
            1,
            &[(1, Is::Creature)],
        )
    },
    Cost {
        forage: true,
        ..cost("Stitched Drake", How::Adept, ("UU", 1), &[], 0, &[(1, Is::Creature)])
    },
    Cost {
        evidence: 3,
        ..cost("Polygraph Orb", How::Ability, ("", 2), &[], 0, &[])
    },
    Cost {
        evidence: 6,
        ..cost("Kylox's Voltstrider", How::Ability, ("", 0), &[], 0, &[])
    },
    Cost {
        evidence: 4,
        ..cost(
            "Test Archive",
            How::Text("{1}, Exile two cards from your graveyard, Collect evidence 4: You gain 1 life."),
            ("", 1),
            &[],
            0,
            &[(2, Is::Any)],
        )
    },
    Cost {
        evidence: 4,
        ..cost(
            "Test Lab",
            How::Text("{2}, Sacrifice a creature, Exile a creature card from your graveyard, Collect evidence 4: You gain 1 life."),
            ("", 2),
            ONE_CREATURE,
            0,
            &[(1, Is::Creature)],
        )
    },
    Cost {
        forage: true,
        evidence: 2,
        ..cost(
            "Test Den",
            How::Text("{1}, Forage, Collect evidence 2: You gain 1 life."),
            ("", 1),
            &[],
            0,
            &[],
        )
    },
    Cost {
        forage: true,
        evidence: 4,
        ..cost(
            "Test Warren",
            How::Text("Exile a creature card from your graveyard, Forage, Collect evidence 4: You gain 1 life."),
            ("", 0),
            &[],
            0,
            &[(1, Is::Creature)],
        )
    },
    // Two parts sacrifice permanents, no permanent for both of them (CR 118.3).
    cost(
        "Test Kiln",
        How::Text("{1}, Sacrifice an artifact and a creature: You gain 1 life."),
        ("", 1),
        &[(1, Is::Artifact), (1, Is::Creature)],
        0,
        &[],
    ),
    cost(
        "Test Furnace",
        How::Text("Sacrifice two creatures and an artifact: You gain 1 life."),
        ("", 0),
        &[(2, Is::Creature), (1, Is::Artifact)],
        0,
        &[],
    ),
    cost(
        "Test Barrow",
        How::Text("{B}, Sacrifice a creature and an artifact, Exile three cards from your graveyard: You gain 1 life."),
        ("B", 0),
        &[(1, Is::Creature), (1, Is::Artifact)],
        0,
        &[(3, Is::Any)],
    ),
];

/// A small deterministic generator (xorshift).
pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new(seed: u64) -> Rng {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            r.below(2);
        }
        r
    }
    pub(crate) fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % n as u64) as usize
    }
    pub(crate) fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
}

/// A permanent of P0's.
pub(crate) struct Perm {
    pub(crate) id: ObjectId,
    pub(crate) name: &'static str,
    pub(crate) tapped: bool,
    /// Its card would be put into P0's graveyard: it isn't a token, and P0 owns it.
    pub(crate) card: bool,
}

impl Perm {
    pub(crate) fn describe(&self) -> String {
        let marks = [(self.tapped, " (tapped)"), (!self.card, " (token or P1's)")];
        let marks = marks.iter().filter(|(b, _)| *b).map(|(_, m)| *m);
        format!("{}{}", self.name, marks.collect::<String>())
    }
}

/// One to five of [`SOURCES`] on the battlefield, a few of them tapped, tokens or P1's.
pub(crate) fn random_permanents(t: &mut TestGame, r: &mut Rng) -> Vec<Perm> {
    let mut perms = Vec::new();
    for _ in 0..1 + r.below(5) {
        let name = SOURCES[r.below(SOURCES.len())];
        let (token, theirs) = (r.one_in(9), r.one_in(11));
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
        perms.push(Perm {
            id,
            name,
            tapped: o.tapped,
            card: !token && !theirs,
        });
    }
    perms
}

struct Board {
    t: TestGame,
    cost: &'static Cost,
    perms: Vec<Perm>,
    others: Vec<&'static str>,
    /// "If a card or token would be put into a graveyard from anywhere, exile it instead."
    rest_in_peace: bool,
    graveyard: Vec<&'static str>,
    hand: Vec<&'static str>,
    /// The spell's card, or the permanent with the ability.
    src: ObjectId,
}

impl Board {
    fn random(seed: u64) -> Board {
        let mut r = Rng::new(seed);
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Grizzly Bears");
        let cost = &COSTS[r.below(COSTS.len())];
        let rest_in_peace = r.one_in(14) && t.battlefield(P1, "Rest in Peace").0 > 0;
        let src = match cost.how {
            How::Ability => t.battlefield(P0, cost.name),
            How::Text(text) => {
                let def = card_from_text(cost.name, "{1}", "Enchantment", None, text);
                t.custom(P0, def, Zone::Battlefield)
            }
            How::Cast => t.hand(P0, cost.name),
            How::Breach => {
                t.battlefield(P0, "Underworld Breach");
                t.graveyard(P0, cost.name)
            }
            How::Adept => {
                let adept = t.battlefield(P0, "Osteomancer Adept");
                t.activate(P0, adept, 0, &[]).unwrap();
                t.resolve_all();
                t.graveyard(P0, cost.name)
            }
            How::Escape => t.graveyard(P0, cost.name),
        };
        let perms = random_permanents(&mut t, &mut r);
        let mut others = Vec::new();
        if r.one_in(4) {
            others = vec![OTHERS[r.below(OTHERS.len())]];
            t.battlefield(P0, others[0]);
        }
        let in_graveyard = [
            "Grizzly Bears",
            "Grizzly Bears",
            "Forest",
            "Lotus Petal",
            "Hill Giant",
        ];
        let kinds = if cost.evidence > 0 { 5 } else { 4 };
        let mut exiled: usize = cost.exile.iter().map(|(n, _)| n).sum();
        exiled += 3 * usize::from(cost.forage) + (cost.evidence as usize).div_ceil(2);
        let graveyard: Vec<&str> = (0..r.below(exiled + 2))
            .map(|_| in_graveyard[r.below(kinds)])
            .collect();
        for c in &graveyard {
            t.graveyard(P0, c);
        }
        let in_hand = ["Fiery Temper", "Grizzly Bears", "Forest"];
        let hand: Vec<&str> = (0..r.below(4)).map(|_| in_hand[r.below(3)]).collect();
        for c in &hand {
            t.hand(P0, c);
        }
        t.g.dirty = true;
        t.set_step(P0, Step::PrecombatMain);
        t.g.recompute();
        // P0 has controlled them all since the turn began.
        for s in &perms {
            t.g.objects[s.id.0 as usize].summoning_sick = false;
        }
        Board {
            t,
            cost,
            perms,
            others,
            rest_in_peace,
            graveyard,
            hand,
            src,
        }
    }

    /// Whether the cost can be paid: the fewest permanents that can be sacrificed for mana
    /// to pay it, and whether one of their cards must then be exiled for it.
    fn payable(&self) -> Option<(usize, bool)> {
        let c = self.cost;
        let mana_needed = c.symbols.len() + c.generic;
        let all: Vec<Vec<(Vec<Mana>, bool)>> = self
            .perms
            .iter()
            .map(|s| {
                let mut w = ways(s.name, s.tapped);
                // CR 601.2g: only "if the total cost includes a mana payment".
                w.retain(|_| mana_needed > 0);
                w.push((vec![], false));
                w
            })
            .collect();
        let mut best: Option<usize> = None;
        let mut must_feed = true;
        let mut choice = vec![0; all.len()];
        loop {
            let used: Vec<&(Vec<Mana>, bool)> =
                all.iter().zip(&choice).map(|(w, c)| &w[*c]).collect();
            let mana: Vec<Mana> = used.iter().flat_map(|w| w.0.iter().copied()).collect();
            if mana.len() >= mana_needed && pays(c.symbols, &mana) {
                let (gone, left): (Vec<_>, Vec<_>) =
                    self.perms.iter().zip(&used).partition(|(_, w)| w.1);
                let gone: Vec<&Perm> = gone.iter().map(|(s, _)| *s).collect();
                let left: Vec<&Perm> = left.iter().map(|(s, _)| *s).collect();
                if best.is_none_or(|b| gone.len() < b) && self.rest_payable(&gone, &left) {
                    best = Some(gone.len());
                }
                must_feed = must_feed && !self.rest_payable(&[], &left);
            }
            let Some(i) = (0..all.len()).find(|&i| choice[i] + 1 < all[i].len()) else {
                return best.map(|b| (b, must_feed));
            };
            choice[i] += 1;
            choice[..i].iter_mut().for_each(|c| *c = 0);
        }
    }

    /// Whether the cost's other parts can be paid with the permanents `left`, the cards of
    /// `gone`, sacrificed for mana, in the graveyard.
    fn rest_payable(&self, gone: &[&Perm], left: &[&Perm]) -> bool {
        let c = self.cost;
        let foods = left.iter().filter(|s| is(s.name, Is::Food)).count();
        let mut foraging = c.exile.to_vec();
        foraging.push((3, Is::Any));
        let mut reach: Vec<(&str, bool)> = self.graveyard.iter().map(|n| (*n, true)).collect();
        let card = |s: &&Perm| (s.card && !self.rest_in_peace).then_some((s.name, false));
        reach.extend(gone.iter().filter_map(card));
        sacrifices(c.sacrifice, left).iter().any(|sacrificed| {
            let sacrificed = sacrificed.iter().copied();
            // (The card of a Food sacrificed to forage isn't among those to exile: register
            // `default-cost-helpers`.)
            let eaten = sacrificed.clone().filter(|s| is(s.name, Is::Food)).count();
            subsets(self.hand.len(), c.discard).iter().any(|discarded| {
                let mut cards = reach.clone();
                cards.extend(sacrificed.clone().filter_map(|s| card(&s)));
                // Madness: "If you discard this card, discard it into exile."
                let there = |n: &&str| *n != "Fiery Temper" && !self.rest_in_peace && !c.at_random;
                let discarded = discarded.iter().map(|&i| self.hand[i]).filter(there);
                cards.extend(discarded.map(|n| (n, false)));
                ((!c.forage || foods > eaten) && exilable(c.exile, c.evidence, &cards))
                    || (c.forage && exilable(&foraging, c.evidence, &cards))
            })
        })
    }

    fn describe(&self) -> String {
        let how = match self.cost.how {
            How::Breach => " with Underworld Breach",
            How::Adept => " with Osteomancer Adept",
            _ => "",
        };
        format!(
            "{}{how} with {:?} in the graveyard, {:?} in hand, {:?}, others {:?}{}",
            self.cost.name,
            self.graveyard,
            self.hand,
            self.perms.iter().map(Perm::describe).collect::<Vec<_>>(),
            self.others,
            if self.rest_in_peace {
                ", Rest in Peace"
            } else {
                ""
            },
        )
    }

    fn method(&self) -> CastMethod {
        match self.cost.how {
            How::Breach | How::Escape => CastMethod::Keyword(KeywordKind::Escape),
            _ => CastMethod::Normal,
        }
    }

    /// Whether the cost is a spell's.
    fn casts(&self) -> bool {
        !matches!(self.cost.how, How::Ability | How::Text(_))
    }

    fn offered(&mut self) -> bool {
        if self.casts() {
            let method = self.method();
            return can_cast(&mut self.t, P0, self.src, method);
        }
        self.t.g.turn.priority = Some(P0);
        let ability = self
            .t
            .g
            .obj(self.src)
            .chars
            .abilities
            .iter()
            .find(|a| matches!(a.kind, AbilityKind::Activated(_)))
            .unwrap()
            .uid;
        self.t.g.legal_actions(P0).contains(&Action::Activate {
            source: self.src,
            ability,
        })
    }

    /// Pays the cost (casts the spell or activates the ability), and returns how many
    /// permanents were sacrificed for mana.
    fn pay(&mut self) -> Result<usize, String> {
        let r = if self.casts() {
            let method = self.method();
            let r = self.t.cast(P0, self.src).method(method).try_go();
            r.map(|_| ())
        } else {
            self.t.activate(P0, self.src, 0, &[]).map(|_| ())
        };
        r.map_err(|e| e.0)?;
        let gone = self
            .perms
            .iter()
            .filter(|s| !self.t.on_battlefield(s.id))
            .count();
        // (Another permanent, one of `others`, may be what the cost sacrificed.)
        let sacrificed: usize = self.cost.sacrifice.iter().map(|(n, _)| n).sum();
        // A Food makes no mana. Foraging exiles three cards unless it sacrifices one.
        let gone_food = |s: &&Perm| is(s.name, Is::Food) && !self.t.on_battlefield(s.id);
        let foods = self.perms.iter().filter(gone_food).count();
        let g = &self.t.g;
        let exiled = g
            .exile
            .iter()
            .filter(|c| g.obj(**c).name() != "Fiery Temper");
        let eaten = if self.cost.sacrifice.is_empty() {
            foods
        } else {
            usize::from(self.cost.forage && exiled.count() < 3)
        };
        Ok(gone.saturating_sub(sacrificed + eaten))
    }
}

/// The ways to choose `n` of `0..of`.
fn subsets(of: usize, n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for last in n - 1..of {
        for mut v in subsets(last, n - 1) {
            v.push(last);
            out.push(v);
        }
    }
    out
}

/// The ways to sacrifice different ones of `left` for `parts`.
fn sacrifices<'a>(parts: &[(usize, Is)], left: &[&'a Perm]) -> Vec<Vec<&'a Perm>> {
    let Some(((n, what), later)) = parts.split_first() else {
        return vec![vec![]];
    };
    let can_be: Vec<&Perm> = left.iter().copied().filter(|s| is(s.name, *what)).collect();
    let mut out = Vec::new();
    for v in subsets(can_be.len(), *n) {
        let now: Vec<&Perm> = v.iter().map(|&i| can_be[i]).collect();
        let other = |s: &&Perm| !now.iter().any(|o| o.id == s.id);
        let rest: Vec<&Perm> = left.iter().copied().filter(other).collect();
        for mut w in sacrifices(later, &rest) {
            w.extend(now.iter().copied());
            out.push(w);
        }
    }
    out
}

/// Whether `parts` can exile different ones of `cards` and leave some with total mana value
/// `evidence` or greater. Each card with whether it was in the graveyard before the cost was
/// paid: only those are evidence (register `default-cost-helpers`).
pub(crate) fn exilable(parts: &[(usize, Is)], evidence: u32, cards: &[(&str, bool)]) -> bool {
    let Some(((n, what), later)) = parts.split_first() else {
        let there = cards.iter().filter(|(_, before)| *before);
        return there.map(|(c, _)| mana_value(c)).sum::<u32>() >= evidence;
    };
    let can_be: Vec<usize> = (0..cards.len())
        .filter(|&i| is(cards[i].0, *what))
        .collect();
    subsets(can_be.len(), *n).iter().any(|v| {
        let left = (0..cards.len()).filter(|i| !v.iter().any(|&k| can_be[k] == *i));
        exilable(later, evidence, &left.map(|i| cards[i]).collect::<Vec<_>>())
    })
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
fn a_cost_is_offered_exactly_when_some_way_of_paying_it_leaves_the_cards_to_exile() {
    cr!("118.3", "601.2g", "601.2h", "602.2b");
    interp!("default-cost-helpers");
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_EXILE_SEED").unwrap_or(1);
    let boards = from_env("MTG_EXILE_BOARDS").unwrap_or(150);
    let (mut paid, mut fed, mut more) = (0, 0, 0);
    let mut wrong: Vec<String> = Vec::new();
    for seed in first..first + boards {
        let mut b = Board::random(seed);
        let on = format!("seed {seed}: {}", b.describe());
        let offered = b.offered();
        let expected = b.payable();
        // (With one of `OTHERS` there may be another way to pay.)
        if expected.is_some() != offered && (!offered || b.others.is_empty()) {
            wrong.push(format!("offered is {offered}: {on}"));
        }
        if !offered {
            continue;
        }
        match (b.pay(), expected) {
            // As few permanents as it can do with are sacrificed for their mana when one of
            // their cards must be exiled.
            (Ok(n), Some((fewest, true))) if b.others.is_empty() && n != fewest => {
                wrong.push(format!("{n} sacrificed for mana, not {fewest}: {on}"));
            }
            (Ok(_), Some((_, must_feed))) => {
                paid += 1;
                fed += must_feed as u32;
            }
            (Ok(_), None) => more += 1,
            (Err(e), _) => wrong.push(format!("not paid by default, {e}: {on}")),
        }
        for k in 0..3 {
            let mut b = Board::random(seed);
            let random = RandomAgent::new(seed * 10 + k);
            b.t.g.set_agent(P0, Box::new(random));
            if let Err(e) = b.pay() {
                wrong.push(format!("not paid with random choices, {e}: {on}"));
                break;
            }
        }
    }
    eprintln!(
        "{boards} boards: {paid} costs paid, {fed} only with the card of a permanent sacrificed \
         for its mana; {more} payable only with other abilities"
    );
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
    if from_env("MTG_EXILE_SEED").is_none() && boards == 150 {
        assert!(paid >= 40 && fed >= 10, "{paid} paid, {fed} fed");
    }
}
