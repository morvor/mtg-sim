//! CR 601.2g-h, 602.2b, 605.3a: on random small boards, a cost can be paid exactly when some way of
//! using the mana abilities there pays for it, where one or two of them cost mana (filters: Izzet
//! Signet, Nykthos), permanents are sacrificed for mana, and the cost exiles cards from its
//! player's graveyard, for a part of it or for delve: the card of a permanent sacrificed for its
//! own mana may be one of them, also of one that paid a filter's cost. Mana that costs life and
//! Phyrexian symbols compete for the same life. A cost that's offered is paid by default, and if
//! a part of it lacks cards, giving up as little for its mana as it needs, in the order of the
//! register's `automatic-mana-payment` ([`Given`]). What each permanent makes is written out by
//! hand ([`ways`], [`filter`]) and every combination is tried; nothing of the engine's payment
//! planner is used. MTG_FED_SEED and MTG_FED_BOARDS try other boards (105217 is one known not to be
//! offered, for two shrines whose mana counts what's sacrificed for them: `docs/agents/engine-gaps.md`).

use crate::r105_util::card_from_text;
use crate::r601_audit_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::Action;
use mtg_engine::eval::Ctx;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::cell::RefCell;
use std::collections::HashSet;

/// The types one mana can be, or that can pay one symbol: letters of "WUBRGC".
type Types = &'static str;
const ANY: Types = "WUBRG";
const GENERIC: Types = "WUBRGC";
const COLORS: [Types; 5] = ["W", "U", "B", "R", "G"];

/// One way to use a permanent's mana abilities for one payment (its filter apart).
#[derive(Clone, Default)]
struct Way {
    makes: Vec<Types>,
    life: i32,
    /// It's sacrificed, or `exiled`.
    gone: bool,
    exiled: bool,
    /// ... for its own mana, by an ability that costs no mana: the payment plans to exile its card
    /// (register `default-cost-helpers`).
    fed: bool,
}

fn way(makes: &[Types]) -> Way {
    Way {
        makes: makes.to_vec(),
        ..Way::default()
    }
}

fn gone(makes: &[Types]) -> Way {
    Way {
        gone: true,
        fed: true,
        ..way(makes)
    }
}

/// What a payment gives up, the dearest first (register `automatic-mana-payment`): whether the
/// player dies of it, how many permanents that aren't made for their mana, how much life, and how
/// many that are.
type Given = (bool, usize, i32, usize);

/// Those neither creatures nor lands that do nothing but make mana by being sacrificed or exiled
/// (register `made-for-its-mana`). Skull of Ramos can be tapped for it too.
const MADE_FOR_MANA: [&str; 6] = [
    "Lotus Petal",
    "Ether",
    "Black Lotus",
    "Chromatic Star",
    "Guild Globe",
    "Kaleidostone",
];

/// The permanents on the boards.
const SOURCES: [&str; 28] = [
    "Swamp",
    "Island",
    "Mountain",
    "Forest",
    "Plains",
    "Wastes",
    "Tundra",
    "Llanowar Elves",
    "Birds of Paradise",
    "Oasis Ritualist",
    "Sol Ring",
    "Simic Growth Chamber",
    "Mana Confluence",
    "Crystal Vein",
    "Archaeological Dig",
    "Skull of Ramos",
    "Lotus Petal",
    "Lotus Petal",
    "Ether",
    "Black Lotus",
    "Blood Vassal",
    "Blood Vassal",
    "Basal Thrull",
    "Blood Pet",
    "Tinder Wall",
    "Reckless Barbarian",
    "Composite Golem",
    "Grizzly Bears",
];

/// Permanents Nykthos counts, and some mana for its cost.
const DEVOTED: [&str; 9] = [
    "Wastes",
    "Wastes",
    "Blood Vassal",
    "Blood Vassal",
    "Basal Thrull",
    "Blood Pet",
    "Reckless Barbarian",
    "Tinder Wall",
    "Vampire Nighthawk",
];

fn ways(name: &str, tapped: bool) -> Vec<Way> {
    let tap = |v: Vec<Way>| if tapped { vec![] } else { v };
    match name {
        "Swamp" => tap(vec![way(&["B"])]),
        "Island" => tap(vec![way(&["U"])]),
        "Mountain" => tap(vec![way(&["R"])]),
        "Forest" | "Llanowar Elves" => tap(vec![way(&["G"])]),
        "Plains" => tap(vec![way(&["W"])]),
        "Wastes" => tap(vec![way(&["C"])]),
        "Tundra" => tap(vec![way(&["WU"])]),
        "Birds of Paradise" => tap(vec![way(&[ANY])]),
        // "{T}: Add one mana of any color." The payment never uses "{T}, Exert this creature: Add
        // two mana of any one color." (register `never-exerted-for-mana-automatically`).
        "Oasis Ritualist" => tap(vec![way(&[ANY])]),
        "Sol Ring" => tap(vec![way(&["C", "C"])]),
        "Simic Growth Chamber" => tap(vec![way(&["G", "U"])]),
        // "{T}, Pay 1 life: Add one mana of any color."
        "Mana Confluence" => tap(vec![Way {
            life: 1,
            ..way(&[ANY])
        }]),
        // "{T}: Add {C}." "{T}, Sacrifice this land: Add {C}{C}."
        "Crystal Vein" => tap(vec![way(&["C"]), gone(&["C", "C"])]),
        // "{T}: Add {C}." "{T}, Sacrifice this land: Add one mana of any color."
        "Archaeological Dig" => tap(vec![way(&["C"]), gone(&[ANY])]),
        // "{T}: Add {B}." "Sacrifice this artifact: Add {B}." Both can be used.
        "Skull of Ramos" => {
            let mut v = tap(vec![way(&["B"]), gone(&["B", "B"])]);
            v.push(gone(&["B"]));
            v
        }
        // "{T}, Sacrifice this artifact: Add one mana of any color."
        "Lotus Petal" => tap(vec![gone(&[ANY])]),
        // "{T}, Exile this artifact: Add {U}. ..."
        "Ether" => tap(vec![Way {
            gone: true,
            exiled: true,
            ..way(&["U"])
        }]),
        // "{T}, Sacrifice this artifact: Add three mana of any one color."
        "Black Lotus" => tap(COLORS.iter().map(|c| gone(&[c, c, c])).collect()),
        // "Sacrifice this creature: Add {B}{B}." With {T} too, Basal Thrull.
        "Blood Vassal" => vec![gone(&["B", "B"])],
        "Basal Thrull" => tap(vec![gone(&["B", "B"])]),
        "Blood Pet" => vec![gone(&["B"])],
        // "Sacrifice this creature: Add {R}{R}."
        "Tinder Wall" | "Reckless Barbarian" => vec![gone(&["R", "R"])],
        // "Sacrifice this creature: Add {W}{U}{B}{R}{G}."
        "Composite Golem" => vec![gone(&COLORS)],
        "Grizzly Bears" | "Vampire Nighthawk" => vec![],
        // The filters' other abilities: "{T}: Add {C}."
        "Cascade Bluffs" | "Shimmering Grotto" | "Nykthos, Shrine to Nyx" => tap(vec![way(&["C"])]),
        "Crypt of Agadeem" => tap(vec![way(&["B"])]),
        "Izzet Signet" | "Golgari Signet" | "Celestial Prism" | "Energy Refractor"
        | "Chromatic Star" | "Guild Globe" | "Kaleidostone" => vec![],
        n => panic!("{n}"),
    }
}

/// The filters.
const FILTERS: [&str; 12] = [
    "Izzet Signet",
    "Golgari Signet",
    "Golgari Signet",
    "Celestial Prism",
    "Energy Refractor",
    "Kaleidostone",
    "Cascade Bluffs",
    "Shimmering Grotto",
    "Chromatic Star",
    "Guild Globe",
    "Nykthos, Shrine to Nyx",
    "Crypt of Agadeem",
];

/// How often Energy Refractor's ability is activated for one payment at most (the payment plans no
/// more: register `repeatable-mana-abilities-planned-per-activation`).
const AGAIN: usize = 3;

/// What a filter's ability that costs mana adds.
enum Makes {
    /// One of these.
    Of(Vec<Vec<Types>>),
    /// "Choose a color. Add an amount of mana of that color equal to your devotion to that color."
    Devotion,
    /// "Add {B} for each black creature card in your graveyard."
    BlackCreatureCards,
}

/// The mana cost of a filter's ability, what it adds and whether it sacrifices the filter.
fn filter(name: &str) -> (Vec<Types>, Makes, bool) {
    let two: Vec<Vec<Types>> = (0..5)
        .flat_map(|i| (i + 1..5).map(move |j| vec![COLORS[i], COLORS[j]]))
        .collect();
    match name {
        // "{1}, {T}: Add {U}{R}." "{1}, {T}: Add {B}{G}."
        "Izzet Signet" => (vec![GENERIC], Makes::Of(vec![vec!["U", "R"]]), false),
        "Golgari Signet" => (vec![GENERIC], Makes::Of(vec![vec!["B", "G"]]), false),
        // "{2}, {T}: Add one mana of any color."
        "Celestial Prism" => (vec![GENERIC; 2], Makes::Of(vec![vec![ANY]]), false),
        // "{2}: Add one mana of any color."
        "Energy Refractor" => (vec![GENERIC; 2], Makes::Of(vec![vec![ANY]]), false),
        // "{5}, {T}, Sacrifice this artifact: Add {W}{U}{B}{R}{G}."
        "Kaleidostone" => (vec![GENERIC; 5], Makes::Of(vec![COLORS.to_vec()]), true),
        // "{U/R}, {T}: Add {U}{U}, {U}{R}, or {R}{R}."
        "Cascade Bluffs" => (vec!["UR"], Makes::Of(vec![vec!["UR", "UR"]]), false),
        // "{1}, {T}: Add one mana of any color."
        "Shimmering Grotto" => (vec![GENERIC], Makes::Of(vec![vec![ANY]]), false),
        // "{1}, {T}, Sacrifice this artifact: Add one mana of any color."
        "Chromatic Star" => (vec![GENERIC], Makes::Of(vec![vec![ANY]]), true),
        // "{2}, {T}, Sacrifice this artifact: Add two mana of different colors."
        "Guild Globe" => (vec![GENERIC; 2], Makes::Of(two), true),
        // "{2}, {T}: ..."
        "Nykthos, Shrine to Nyx" => (vec![GENERIC; 2], Makes::Devotion, false),
        "Crypt of Agadeem" => (vec![GENERIC; 2], Makes::BlackCreatureCards, false),
        n => panic!("{n}"),
    }
}

/// Whether a card is a creature, or black and a creature.
fn creature(name: &str) -> bool {
    matches!(
        name,
        "Llanowar Elves"
            | "Birds of Paradise"
            | "Oasis Ritualist"
            | "Blood Vassal"
            | "Basal Thrull"
            | "Blood Pet"
            | "Tinder Wall"
            | "Reckless Barbarian"
            | "Composite Golem"
            | "Grizzly Bears"
            | "Vampire Nighthawk"
    )
}

fn black_creature(name: &str) -> bool {
    matches!(
        name,
        "Blood Vassal" | "Basal Thrull" | "Blood Pet" | "Vampire Nighthawk"
    )
}

/// A symbol of the cost other than generic: what pays it, or 2 life, or two generic mana.
#[derive(Clone, Copy)]
struct Symbol {
    types: Types,
    or_life: bool,
    or_two: bool,
}

const SYMBOLS: [(&str, Types, bool, bool); 16] = [
    ("{W}", "W", false, false),
    ("{U}", "U", false, false),
    ("{U}", "U", false, false),
    ("{B}", "B", false, false),
    ("{B}", "B", false, false),
    ("{B}", "B", false, false),
    ("{R}", "R", false, false),
    ("{R}", "R", false, false),
    ("{G}", "G", false, false),
    ("{G}", "G", false, false),
    ("{C}", "C", false, false),
    ("{W/U}", "WU", false, false),
    ("{B/R}", "BR", false, false),
    ("{G/P}", "G", true, false),
    ("{R/P}", "R", true, false),
    ("{2/G}", "G", false, true),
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

/// How the cost is paid.
#[derive(Clone, Copy, PartialEq, Debug)]
enum How {
    Cast,
    /// From the graveyard with Underworld Breach: three other cards are exiled.
    Breach,
    /// An activated ability of a test permanent.
    Ability,
}

/// A permanent of P0's.
struct Perm {
    id: ObjectId,
    name: &'static str,
    tapped: bool,
    /// Its card would be put into P0's graveyard: it isn't a token, and P0 owns it.
    card: bool,
}

/// Ways to use the mana abilities.
#[derive(Clone, Copy, PartialEq)]
enum Ways {
    All,
    /// Those the payment is said to plan (register `default-cost-helpers`): of the cards put into
    /// the graveyard on the way, those of permanents sacrificed for their own mana by an
    /// ability that costs none pay; none for a part of the cost if the spell has delve; and
    /// no filter is counted on to make more for them.
    Planned,
    /// Those without any such card.
    Unfed,
}

struct Board {
    t: TestGame,
    how: How,
    cost: String,
    symbols: Vec<Symbol>,
    generic: usize,
    delve: bool,
    /// How many cards the cost exiles, and whether they must be creature cards.
    exile: (usize, bool),
    perms: Vec<Perm>,
    altar: bool,
    pool: Vec<Types>,
    life: i32,
    graveyard: Vec<&'static str>,
    rest_in_peace: bool,
    /// The spell's card, or the permanent with the ability.
    src: ObjectId,
}

fn mana_type(t: Types) -> ManaType {
    match t {
        "W" => ManaType::W,
        "U" => ManaType::U,
        "B" => ManaType::B,
        "R" => ManaType::R,
        "G" => ManaType::G,
        _ => ManaType::C,
    }
}

impl Board {
    fn random(seed: u64) -> Board {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            r.below(2);
        }
        let mut t = TestGame::new(2);
        let how = [How::Cast, How::Cast, How::Breach, How::Ability][r.below(4)];
        let delve = how != How::Ability && r.one_in(3);
        let exile = match how {
            How::Breach => (3, false),
            How::Cast if delve && !r.one_in(4) => (0, false),
            How::Cast if r.one_in(8) => (0, false),
            _ => (1 + r.below(3), r.one_in(2)),
        };
        // The permanents: any, or for one board in three Nykthos and what it counts.
        let devoted = r.one_in(3);
        let sources = if devoted { &DEVOTED[..] } else { &SOURCES[..] };
        let mut names: Vec<&str> = (0..1 + r.below(5))
            .map(|_| sources[r.below(sources.len())])
            .collect();
        for _ in 0..[1, 1, 1, 1, 1, 0, 2][r.below(7)] {
            let any = FILTERS[r.below(FILTERS.len())];
            names.push(if devoted {
                "Nykthos, Shrine to Nyx"
            } else {
                any
            });
        }
        let altar = r.one_in(7);
        if altar {
            t.battlefield(P0, "Ashnod's Altar");
        }
        let rest_in_peace = r.one_in(20) && t.battlefield(P1, "Rest in Peace").0 > 0;
        let mut perms = Vec::new();
        for name in names {
            let (token, theirs) = (r.one_in(12), r.one_in(14));
            let owner = if theirs { P1 } else { P0 };
            let id = if token && !FILTERS.contains(&name) {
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
            o.tapped = r.one_in(12);
            perms.push(Perm {
                id,
                name,
                tapped: o.tapped,
                card: !o.is_token() && !theirs,
            });
        }
        // The cost.
        let mut symbols = Vec::new();
        let mut cost = String::new();
        let generic = r.below(if delve { 8 } else { 5 });
        if generic > 0 {
            cost = format!("{{{generic}}}");
        }
        for _ in 0..r.below(5) + usize::from(generic == 0) {
            // (For Nykthos's, those of the colors its mana is of.)
            let of_devotion = SYMBOLS.iter().filter(|s| s.1.contains(['B', 'R']));
            let symbol = match of_devotion.collect::<Vec<_>>() {
                v if devoted => v[r.below(v.len())],
                _ => &SYMBOLS[r.below(SYMBOLS.len())],
            };
            let &(s, types, or_life, or_two) = symbol;
            // (Delve doesn't pay the generic half of {2/G}: docs/agents/engine-gaps.md.)
            if or_two && delve {
                continue;
            }
            cost += s;
            symbols.push(Symbol {
                types,
                or_life,
                or_two,
            });
        }
        if cost.is_empty() {
            cost = "{B}".into();
            symbols.push(Symbol {
                types: "B",
                or_life: false,
                or_two: false,
            });
        }
        let number = ["", "a", "two", "three"][exile.0];
        let what = match exile {
            (1, true) => "creature card",
            (_, true) => "creature cards",
            (1, false) => "card",
            _ => "cards",
        };
        let mut text = String::new();
        if how == How::Ability {
            text = format!("{cost}, Exile {number} {what} from your graveyard: You gain 1 life.");
        } else if exile.0 > 0 && how == How::Cast {
            text = format!("As an additional cost to cast this spell, exile {number} {what} from your graveyard.");
        }
        if delve {
            text = format!("Delve\n{text}").trim().to_string();
        }
        let src = match how {
            How::Ability => {
                let def = card_from_text("Test Shrine", "{1}", "Enchantment", None, &text);
                t.custom(P0, def, Zone::Battlefield)
            }
            How::Cast => {
                let def =
                    card_from_text("Test Giant", &cost, "Creature — Giant", Some((3, 3)), &text);
                t.custom(P0, def, Zone::Hand(P0))
            }
            How::Breach => {
                // (Not a creature: whether it can be cast is judged while it's in the graveyard,
                // where Crypt of Agadeem would count it, register `castability-is-optimistic`.)
                let text = format!("{text}\nYou gain 1 life.").trim().to_string();
                let def = card_from_text("Test Rite", &cost, "Sorcery", None, &text);
                t.battlefield(P0, "Underworld Breach");
                t.custom(P0, def, Zone::Graveyard(P0))
            }
        };
        let kinds = ["Grizzly Bears", "Forest", "Blood Pet"];
        let graveyard: Vec<&str> = (0..r.below(exile.0 + 1 + 2 * usize::from(delve)))
            .map(|_| kinds[r.below(3)])
            .collect();
        for c in &graveyard {
            t.graveyard(P0, c);
        }
        let mut pool = Vec::new();
        for _ in 0..r.below(6).saturating_sub(3) {
            pool.push(["W", "U", "B", "R", "G", "C"][r.below(6)]);
        }
        t.g.dirty = true;
        t.set_step(P0, Step::PrecombatMain);
        t.g.recompute();
        for ty in &pool {
            t.g.player_mut(P0).mana_pool.add_type(mana_type(ty), 1);
        }
        let life = [20, 20, 5, 4, 3, 2, 1][r.below(7)];
        t.g.players[P0.idx()].life = life;
        // P0 has controlled them all since the turn began.
        for s in &perms {
            t.g.objects[s.id.0 as usize].summoning_sick = false;
        }
        Board {
            t,
            how,
            cost,
            symbols,
            generic,
            delve,
            exile,
            perms,
            altar,
            pool,
            life,
            graveyard,
            rest_in_peace,
            src,
        }
    }

    /// The devotion P0's permanents give, but for those of `without`.
    fn devotion(&self, color: Types, without: &[usize]) -> usize {
        let c = color.chars().next().unwrap();
        let g = &self.t.g;
        let out: Vec<ObjectId> = without.iter().map(|&i| self.perms[i].id).collect();
        g.battlefield
            .iter()
            .filter(|o| g.obj(**o).controller == P0 && !out.contains(o))
            .filter_map(|o| g.obj(*o).chars.mana_cost.as_ref())
            .map(|m| m.to_string().chars().filter(|x| *x == c).count())
            .sum()
    }

    /// Whether some of the `ways` to use the mana abilities pays the cost.
    fn payable(&self, ways: Ways) -> bool {
        let mut filters = self.filters().into_iter();
        filters.any(|f| self.payable_with(&f, ways))
    }

    /// The filters a payment could activate, in order, fewer first: each once, but for Energy
    /// Refractor, whose ability doesn't tap it (up to [`AGAIN`] times).
    fn filters(&self) -> Vec<Vec<usize>> {
        let mut orders: Vec<Vec<usize>> = vec![vec![]];
        let mut from = 0;
        while from < orders.len() {
            for i in 0..self.perms.len() {
                let p = &self.perms[i];
                let refractor = p.name == "Energy Refractor";
                let times = orders[from].iter().filter(|f| **f == i).count();
                let more = if refractor {
                    times < AGAIN
                } else {
                    times == 0 && !p.tapped
                };
                if FILTERS.contains(&p.name) && more {
                    orders.push([&orders[from][..], &[i]].concat());
                }
            }
            from += 1;
        }
        orders
    }

    /// Whether a payment could use several filters, or one of them more than once: "{2}: Add one
    /// mana of any color."
    fn several_filters(&self) -> bool {
        self.filters().len() > 2 || self.perms.iter().any(|p| p.name == "Energy Refractor")
    }

    /// Whether the graveyard has too few cards for the part of the cost that exiles some.
    fn short_of_cards(&self) -> bool {
        let (n, creatures) = self.exile;
        let there = |c: &&&str| !creatures || creature(c);
        self.graveyard.iter().filter(there).count() < n
    }

    fn payable_with(&self, filters: &[usize], allowed: Ways) -> bool {
        self.each_payable(filters, allowed, &mut |_| false)
    }

    /// The least that mana abilities give up in a payment the engine plans, if there's one.
    fn least_given(&self) -> Option<Given> {
        let mut least: Option<Given> = None;
        for f in self.filters() {
            self.each_payable(&f, Ways::Planned, &mut |n| {
                least = Some(least.map_or(n, |m| m.min(n)));
                n > Given::default()
            });
        }
        least
    }

    /// What giving up these permanents for their mana costs, with so much life.
    fn given(&self, gone: impl Iterator<Item = usize>, life: i32) -> Given {
        let (made, others): (Vec<usize>, Vec<usize>) =
            gone.partition(|i| MADE_FOR_MANA.contains(&self.perms[*i].name));
        let dead = life > 0 && life >= self.life;
        (dead, others.len(), life, made.len())
    }

    /// Tries every way to use the mana abilities with `filters` in this order; `more`, given what
    /// one that pays gives up, says whether to look on. Whether one pays.
    fn each_payable(
        &self,
        filters: &[usize],
        allowed: Ways,
        more: &mut dyn FnMut(Given) -> bool,
    ) -> bool {
        let all: Vec<Vec<Way>> = (0..self.perms.len())
            .map(|i| {
                let p = &self.perms[i];
                let mut v = if filters.contains(&i) {
                    vec![]
                } else {
                    ways(p.name, p.tapped)
                };
                v.push(Way::default());
                // "Sacrifice a creature: Add {C}{C}." Before that it's tapped for its mana.
                if self.altar && creature(p.name) {
                    let to_altar: Vec<Way> = v
                        .iter()
                        .filter(|w| !w.gone)
                        .map(|w| Way {
                            makes: [&w.makes[..], &["C", "C"]].concat(),
                            life: w.life,
                            gone: true,
                            fed: false,
                            exiled: false,
                        })
                        .collect();
                    v.extend(to_altar);
                }
                v
            })
            .collect();
        // (The most life that may be paid for symbols.)
        let most = 2 * self.symbols.iter().filter(|s| s.or_life).count() as i32;
        let mut choice = vec![0; all.len()];
        let mut found = false;
        loop {
            let used: Vec<&Way> = all.iter().zip(&choice).map(|(w, c)| &w[*c]).collect();
            let pays = |for_symbols: i32| self.pays_with(filters, &used, allowed, for_symbols);
            if pays(most) {
                found = true;
                let by_filter = filters.iter().filter(|f| filter(self.perms[**f].name).2);
                let by_own = (0..used.len()).filter(|i| used[*i].fed || used[*i].exiled);
                let by_own = by_filter.copied().chain(by_own);
                let for_symbols = (0..most).step_by(2).find(|l| pays(*l)).unwrap_or(most);
                let life = used.iter().map(|w| w.life).sum::<i32>() + for_symbols;
                if !more(self.given(by_own, life)) {
                    return true;
                }
            }
            let Some(i) = (0..all.len()).find(|&i| choice[i] + 1 < all[i].len()) else {
                return found;
            };
            choice[i] += 1;
            choice[..i].iter_mut().for_each(|c| *c = 0);
        }
    }

    /// Whether these ways to use them pay, with no more than so much life `for_symbols`.
    fn pays_with(&self, filters: &[usize], used: &[&Way], allowed: Ways, for_symbols: i32) -> bool {
        let planned = allowed != Ways::All;
        let life = self.life - used.iter().map(|w| w.life).sum::<i32>();
        if life < 0 {
            return false;
        }
        let life = life.min(for_symbols);
        // The cards there for the part that exiles some, and for delve.
        let fed = |i: usize| {
            let p = &self.perms[i];
            let by_filter = filters.contains(&i) && filter(p.name).2;
            let goes = match allowed {
                Ways::All => used[i].gone && !used[i].exiled || by_filter,
                Ways::Planned => used[i].fed,
                Ways::Unfed => false,
            };
            goes && p.card && !self.rest_in_peace
        };
        let fed: Vec<&str> = (0..used.len())
            .filter(|&i| fed(i))
            .map(|i| self.perms[i].name)
            .collect();
        let (n, creatures) = self.exile;
        let there = |c: &&&str| !creatures || creature(c);
        let mut for_part = self.graveyard.iter().filter(there).count();
        if !planned || !self.delve {
            for_part += fed.iter().filter(there).count();
        }
        if for_part < n {
            return false;
        }
        let cards = if self.delve {
            self.graveyard.len() + fed.len() - n
        } else {
            0
        };
        let mut units: Vec<Unit> = self.pool.iter().map(|t| (*t, None)).collect();
        for (i, w) in used.iter().enumerate() {
            units.extend(w.makes.iter().map(|t| (*t, Some(i))));
        }
        let made = |f: &usize| match filter(self.perms[*f].name).1 {
            Makes::Of(v) => v.iter().map(Vec::len).max().unwrap_or(0),
            _ => 20,
        };
        let made: usize = filters.iter().map(made).sum();
        let least = self.symbols.iter().filter(|s| !s.or_life).count() + self.generic;
        if units.len() + made + cards < least {
            return false;
        }
        let activated = !filters.is_empty() || used.iter().any(|w| !w.makes.is_empty());
        let rest = Rest {
            used,
            planned,
            pays: &|units| finish(&self.symbols, self.generic, units, life, cards, activated),
            tried: RefCell::default(),
        };
        self.pays_after(filters, units, &[], &rest)
    }

    /// Whether, `filters` activated in this order with `units` of mana, what's left then pays for
    /// the `rest`. The permanents `before` made mana that paid for earlier ones.
    fn pays_after(
        &self,
        filters: &[usize],
        mut units: Vec<Unit>,
        before: &[usize],
        rest: &Rest,
    ) -> bool {
        units.sort();
        // (Whose mana it is matters for the filters alone.)
        let last = filters.is_empty();
        let of = |u: &Unit| (u.0, if last { None } else { u.1 });
        let state: State = (
            filters.len(),
            units.iter().map(of).collect(),
            if last { vec![] } else { before.to_vec() },
        );
        if !rest.tried.borrow_mut().insert(state) {
            return false;
        }
        let Some((&f, filters)) = filters.split_first() else {
            return (rest.pays)(&units.iter().map(|u| u.0).collect::<Vec<_>>());
        };
        let (used, planned) = (rest.used, rest.planned);
        let (own, makes, _) = filter(self.perms[f].name);
        // What pays the filter's cost, and whose mana that is.
        let mut found = false;
        each_payment(&own, &units, &mut vec![], &mut |left, by| {
            if found {
                return;
            }
            let mut before: Vec<usize> = before.to_vec();
            before.extend(by.iter().flatten().filter(|i| used[**i].gone));
            before.sort();
            before.dedup();
            let options: Vec<Vec<Types>> = match &makes {
                Makes::Of(v) => v.clone(),
                Makes::Devotion => COLORS
                    .iter()
                    .map(|c| vec![*c; self.devotion(c, &before)])
                    .collect(),
                Makes::BlackCreatureCards => {
                    let more = |i: &usize| {
                        let p = &self.perms[*i];
                        let dies = used[*i].gone && !used[*i].exiled;
                        dies && p.card && !self.rest_in_peace && black_creature(p.name)
                    };
                    let mut n = self.graveyard.iter().filter(|c| black_creature(c)).count();
                    if !planned {
                        n += (0..used.len()).filter(more).count();
                    }
                    vec![vec!["B"; n]]
                }
            };
            found = options.iter().any(|o| {
                let mut units = left.to_vec();
                units.extend(o.iter().map(|t| (*t, None)));
                self.pays_after(filters, units, &before, rest)
            });
        });
        found
    }

    fn describe(&self) -> String {
        let of = |s: &Perm| {
            let marks = [(s.tapped, " (tapped)"), (!s.card, " (token or P1's)")];
            let marks = marks.iter().filter(|(b, _)| *b).map(|(_, m)| *m);
            format!("{}{}", s.name, marks.collect::<String>())
        };
        let mut s = format!("{:?} {}", self.how, self.cost);
        if self.delve {
            s += " delve";
        }
        if self.exile.0 > 0 {
            let what = if self.exile.1 {
                "creature cards"
            } else {
                "cards"
            };
            s += &format!(" exile {} {what}", self.exile.0);
        }
        s += &format!(
            " with {:?} in the graveyard, {:?}, pool {:?}, life {}",
            self.graveyard,
            self.perms.iter().map(of).collect::<Vec<_>>(),
            self.pool,
            self.life
        );
        if self.altar {
            s += ", Ashnod's Altar";
        }
        if self.rest_in_peace {
            s += ", Rest in Peace";
        }
        s
    }

    fn method(&self) -> CastMethod {
        match self.how {
            How::Breach => CastMethod::Keyword(KeywordKind::Escape),
            _ => CastMethod::Normal,
        }
    }

    fn offered(&mut self) -> bool {
        if self.how != How::Ability {
            let method = self.method();
            return can_cast(&mut self.t, P0, self.src, method);
        }
        self.t.g.turn.priority = Some(P0);
        let abilities = &self.t.g.obj(self.src).chars.abilities;
        let ability = abilities
            .iter()
            .find(|a| matches!(a.kind, AbilityKind::Activated(_)))
            .unwrap()
            .uid;
        self.t.g.legal_actions(P0).contains(&Action::Activate {
            source: self.src,
            ability,
        })
    }

    fn pay(&mut self) -> Result<(), String> {
        let r = if self.how != How::Ability {
            let method = self.method();
            let r = self.t.cast(P0, self.src).method(method).try_go();
            r.map(|_| ())
        } else {
            self.t.activate(P0, self.src, 0, &[]).map(|_| ())
        };
        r.map_err(|e| e.0)
    }
}

/// A mana of one of these types, and the permanent it's of.
type Unit = (Types, Option<usize>);

/// How many filters are still to be activated, the mana there, and the permanents whose mana paid
/// for the filters before.
type State = (usize, Vec<Unit>, Vec<usize>);

/// What the mana left once some filters are activated has to pay for ([`Board::pays_after`]).
struct Rest<'a> {
    used: &'a [&'a Way],
    planned: bool,
    /// Whether this mana pays for the rest of the cost.
    pays: &'a dyn Fn(&[Types]) -> bool,
    /// The states tried: none of them paid.
    tried: RefCell<HashSet<State>>,
}

/// Each way to pay `own` with different ones of `units`: what's left, and whose those were.
fn each_payment(
    own: &[Types],
    units: &[Unit],
    by: &mut Vec<Option<usize>>,
    f: &mut dyn FnMut(&[Unit], &[Option<usize>]),
) {
    let Some((s, own)) = own.split_first() else {
        return f(units, by);
    };
    for i in 0..units.len() {
        if units[..i].contains(&units[i]) || !units[i].0.contains(|c| s.contains(c)) {
            continue;
        }
        let mut rest = units.to_vec();
        by.push(rest.remove(i).1);
        each_payment(own, &rest, by, f);
        by.pop();
    }
}

/// Whether `units`, `life` and `cards` (for delve) pay `symbols` and `generic` more mana. If
/// mana abilities are `needed`, not with 2 life for each symbol: such a cost has no mana
/// payment, so there's no chance to activate them (CR 601.2b, 601.2g).
fn finish(
    symbols: &[Symbol],
    generic: usize,
    units: &[Types],
    life: i32,
    cards: usize,
    needed: bool,
) -> bool {
    let Some((s, symbols)) = symbols.split_first() else {
        return units.len() + cards >= generic && !(needed && generic == 0);
    };
    let with = |i: usize| {
        let mut rest = units.to_vec();
        rest.remove(i);
        finish(symbols, generic, &rest, life, cards, false)
    };
    (0..units.len()).any(|i| {
        !units[..i].contains(&units[i]) && units[i].contains(|c| s.types.contains(c)) && with(i)
    }) || s.or_life && life >= 2 && finish(symbols, generic, units, life - 2, cards, needed)
        || s.or_two && finish(symbols, generic + 2, units, life, cards, false)
}

#[test]
fn a_cost_is_offered_exactly_when_mana_filters_and_the_cards_fed_pay_for_it() {
    cr!("118.3", "601.2g", "601.2h", "602.2b", "605.3a", "702.66a");
    interp!("default-cost-helpers");
    interp!("automatic-mana-payment");
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_FED_SEED").unwrap_or(1);
    let boards = from_env("MTG_FED_BOARDS").unwrap_or(200);
    // Those that need the card of what paid for the first of two filters, or need two filters to
    // give up the least, or more permanents sacrificed than the fewest.
    let found = match from_env("MTG_FED_SEED") {
        None => vec![2002890, 2003907, 4002875, 4419, 1219],
        Some(_) => vec![],
    };
    let (mut paid, mut more, mut not) = (0, 0, 0);
    let (mut filtered, mut fed, mut both) = (0, 0, 0);
    let mut wrong: Vec<String> = Vec::new();
    for seed in found.into_iter().chain(first..first + boards) {
        let mut b = Board::random(seed);
        let on = format!("seed {seed}: {}", b.describe());
        let offered = b.offered();
        let planned = b.payable(Ways::Planned);
        let unplanned = !planned && b.payable(Ways::All);
        if planned && !offered {
            wrong.push(format!("missed: {on}"));
        }
        // (Where more than one use of a filter may pay, whether the cost is paid is seen below.)
        if offered && !planned && !unplanned && !b.several_filters() {
            wrong.push(format!("can't be paid: {on}"));
        }
        not += (!offered && unplanned) as u32;
        if !offered {
            continue;
        }
        let (without_filter, without_cards) =
            (b.payable_with(&[], Ways::Planned), b.payable(Ways::Unfed));
        // Where the cards there don't do for the part that exiles some, as little is given up for
        // mana as a payment needs.
        let least = (planned && !b.altar && !b.delve && b.short_of_cards())
            .then(|| b.least_given())
            .flatten();
        if let Err(e) = b.pay() {
            wrong.push(format!("not paid, {e}: {on}"));
            continue;
        }
        paid += 1;
        more += !planned as u32;
        let gone = (0..b.perms.len()).filter(|i| !b.t.on_battlefield(b.perms[*i].id));
        let given = b.given(gone, b.life - b.t.life(P0));
        if let Some(n) = least.filter(|n| given > *n) {
            wrong.push(format!("{given:?} given up, not {n:?}: {on}"));
        }
        if planned {
            filtered += !without_filter as u32;
            fed += !without_cards as u32;
            both += (!without_filter && !without_cards) as u32;
        }
    }
    eprintln!(
        "{boards} boards: {paid} costs paid, {filtered} only with a filter, {fed} only with the card \
         of a permanent sacrificed for its mana, {both} only with both; {more} paid in ways not \
         described, {not} payable only in such ways"
    );
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
}
