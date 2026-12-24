//! CR 601.2b, 601.2f-h: on random small boards, a spell whose controller chooses among
//! additional costs is offered each choice with which some way of using the mana abilities
//! there pays for the whole spell, and no other: a cost one of which must be paid ("forage or
//! pay {B}"); an optional cost, paid once, any number of times (squad, multikicker) or to make
//! the spell cheaper; the X of "exile X cards" or of a spell that costs {X}; the modes of a
//! spell with spree. The spell is among the legal actions exactly when there's such a choice.
//! Most of these costs exile cards from the graveyard, and a permanent sacrificed for its own
//! mana may be one of them, but only if there's mana to pay (CR 601.2g), so a dearer choice may
//! be the only one. Each choice that can be paid is then made, and by default one of them is.
//! What the permanents make is written out by hand (`ways`) and every combination is tried;
//! nothing of the engine's payment planner is used. MTG_CHOICE_SEED and MTG_CHOICE_BOARDS try
//! other boards.

use crate::r105_util::card_from_text;
use crate::r601_002g_graveyard_exile_costs_on_small_boards::{
    exilable, is, random_permanents, ways, Is, Mana, Perm, Rng,
};
use crate::r601_audit_common::*;
use mtg_engine::ability::*;
use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::game::Game;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::sync::{Arc, Mutex};

/// A choice for the spell.
#[derive(Clone, Debug, PartialEq)]
enum Pick {
    /// The cost in this position of those one of which must be paid.
    Option(usize),
    /// The optional cost, paid this many times.
    Times(u32),
    X(u32),
    /// The modes chosen, in order.
    Modes(Vec<usize>),
}

/// The most times a cost is paid, or the greatest X: five Composite Golems make 25 mana.
const MOST: u32 = 25;

/// What the spell costs in all with a choice.
#[derive(Clone, Debug, Default)]
struct Total {
    /// For each mana symbol but the generic ones, the types of mana that can pay it (with a P:
    /// or 2 life).
    symbols: Vec<Mana>,
    /// (Less than 0 for a choice that makes the spell cheaper.)
    generic: i32,
    /// The cards exiled from the graveyard.
    exile: Vec<(usize, Is)>,
    forage: bool,
    evidence: u32,
}

impl Total {
    /// This and `more`.
    fn with(&self, more: Total) -> Total {
        Total {
            symbols: [&self.symbols[..], &more.symbols].concat(),
            generic: self.generic + more.generic,
            exile: [&self.exile[..], &more.exile].concat(),
            forage: more.forage,
            evidence: more.evidence,
        }
    }
}

fn mana(symbols: &[Mana], generic: i32) -> Total {
    Total {
        symbols: symbols.to_vec(),
        generic,
        ..Total::default()
    }
}

fn exile(n: usize, what: Is) -> Total {
    Total {
        exile: vec![(n, what)],
        ..Total::default()
    }
}

const SYMBOLS: [(&str, Mana); 9] = [
    ("{B}", "B"),
    ("{B}", "B"),
    ("{R}", "R"),
    ("{G}", "G"),
    ("{U}", "U"),
    ("{C}", "C"),
    ("{B/R}", "BR"),
    ("{B/P}", "BP"),
    ("{U/P}", "UP"),
];

/// Costs of mana alone: for modes, and to kick a spell.
const MANA_COSTS: [(&str, &[Mana], i32); 6] = [
    ("{1}", &[], 1),
    ("{2}", &[], 2),
    ("{B}", &["B"], 0),
    ("{R}", &["R"], 0),
    ("{1}{B}", &["B"], 1),
    ("{1}{G}", &["G"], 1),
];

/// Every nonempty set of three modes.
fn sets_of_modes() -> Vec<Vec<usize>> {
    let sets: [&[usize]; 7] = [&[0], &[1], &[2], &[0, 1], &[0, 2], &[1, 2], &[0, 1, 2]];
    sets.iter().map(|s| s.to_vec()).collect()
}

/// Makes the choice `pick`, or the default one, and records the choices offered.
struct Chooser {
    pick: Option<Pick>,
    /// The names of the costs one of which must be paid.
    names: Vec<String>,
    offered: Arc<Mutex<Option<Vec<Pick>>>>,
}

impl Agent for Chooser {
    fn decide(&mut self, _: &Game, _: PlayerId, d: &Decision) -> Answer {
        let (offered, answer): (Vec<Pick>, Option<Answer>) = match d {
            Decision::OptionalCost {
                repeatable,
                min,
                max,
                ..
            } => {
                let max = if *repeatable { max.unwrap_or(99) } else { 1 };
                let answer = match &self.pick {
                    Some(Pick::Times(n)) if *repeatable => Some(Answer::Number(*n as i64)),
                    Some(Pick::Times(n)) => Some(Answer::Bool(*n > 0)),
                    _ => None,
                };
                ((*min..=max).map(Pick::Times).collect(), answer)
            }
            Decision::ChooseOption {
                prompt, options, ..
            } if prompt.contains("additional cost") => {
                let name = |o: &String| self.names.iter().position(|n| n == o).unwrap();
                let offered: Vec<Pick> = options.iter().map(|o| Pick::Option(name(o))).collect();
                let at = offered.iter().position(|o| Some(o) == self.pick.as_ref());
                (offered, at.map(Answer::Index))
            }
            Decision::ChooseModes {
                min,
                max,
                available,
                combinations,
                ..
            } => {
                let sets = combinations.clone().unwrap_or_else(|| {
                    let mut sets = sets_of_modes();
                    sets.retain(|s| (*min..=*max).contains(&(s.len() as u32)));
                    sets.retain(|s| s.iter().all(|m| available.contains(m)));
                    sets
                });
                let answer = match &self.pick {
                    Some(Pick::Modes(v)) => Some(Answer::Indices(v.clone())),
                    _ => None,
                };
                (sets.into_iter().map(Pick::Modes).collect(), answer)
            }
            Decision::ChooseX { min, max, .. } => {
                let answer = match &self.pick {
                    Some(Pick::X(n)) => Some(Answer::Number(*n as i64)),
                    _ => None,
                };
                ((*min..=*max).map(|n| Pick::X(n as u32)).collect(), answer)
            }
            _ => return Answer::Default,
        };
        *self.offered.lock().unwrap() = Some(offered);
        answer.unwrap_or(Answer::Default)
    }
}

/// The text of a spell and the choices it gives with what each costs, for a mana cost of `{X}`
/// this many times.
fn text_and_choices(kind: usize, x: usize, r: &mut Rng) -> (String, Vec<(Pick, Total)>) {
    let (n, creatures) = (1 + r.below(3), r.one_in(2));
    let of = if creatures { Is::Creature } else { Is::Any };
    let cards = if creatures { "creature cards" } else { "cards" };
    let some = match n {
        1 if creatures => "a creature card".into(),
        1 => "a card".into(),
        n => format!("{} {cards}", ["two", "three"][n - 2]),
    };
    let forage = Total {
        forage: true,
        ..Total::default()
    };
    let times = |most: u32, each: &dyn Fn(usize) -> Total| -> Vec<(Pick, Total)> {
        (0..=most)
            .map(|k| (Pick::Times(k), each(k as usize)))
            .collect()
    };
    let as_cost = "As an additional cost to cast this spell,";
    match kind {
        0 => (
            format!("{as_cost} forage or pay {{B}}.\nYou gain 1 life."),
            vec![
                (Pick::Option(0), forage),
                (Pick::Option(1), mana(&["B"], 0)),
            ],
        ),
        1 => (
            format!(
                "{as_cost} exile {some} from your graveyard or pay {{1}}{{R}}.\nYou gain 1 life."
            ),
            vec![
                (Pick::Option(0), exile(n, of)),
                (Pick::Option(1), mana(&["R"], 1)),
            ],
        ),
        2 => (
            format!("{as_cost} you may exile {some} from your graveyard.\nYou gain 1 life."),
            times(1, &|k| exile(n * k, of)),
        ),
        // Gorex, the Tombshell.
        3 => (
            format!(
                "{as_cost} you may exile any number of {cards} from your graveyard. This spell \
                 costs {{2}} less to cast for each card exiled this way.\nYou gain 1 life."
            ),
            times(MOST, &|k| exile(k, of).with(mana(&[], -2 * k as i32))),
        ),
        // Bite Down on Crime.
        4 => {
            let evidence = 2 + 2 * r.below(2) as u32;
            (
                format!(
                    "{as_cost} you may collect evidence {evidence}. This spell costs {{2}} less \
                     to cast if evidence was collected.\nYou gain 1 life."
                ),
                times(1, &|k| Total {
                    generic: -2 * k as i32,
                    evidence: evidence * k as u32,
                    ..Total::default()
                }),
            )
        }
        5 => (
            "Kicker—Forage.\nYou gain 1 life.".into(),
            times(1, &|k| Total {
                forage: k > 0,
                ..Total::default()
            }),
        ),
        6 | 7 => {
            let (cost, symbols, generic) = MANA_COSTS[r.below(MANA_COSTS.len())];
            let (kicker, most) = [("Kicker", 1), ("Multikicker", MOST)][kind - 6];
            (
                format!("{kicker} {cost}\nYou gain 1 life."),
                times(most, &|k| mana(&symbols.repeat(k), generic * k as i32)),
            )
        }
        // Ruthless Radrat.
        8 => (
            format!("Squad—Exile {some} from your graveyard."),
            times(MOST, &|k| exile(n * k, of)),
        ),
        // The number exiled is X, or it's that of a mana cost of {X} alone.
        9 | 10 => {
            let (which, each): (String, &dyn Fn(usize) -> Total) = if kind == 9 {
                (format!("X {cards}"), &|k| exile(k, of))
            } else {
                (some, &|_| exile(n, of))
            };
            (
                format!("{as_cost} exile {which} from your graveyard.\nYou gain 1 life."),
                (0..=MOST)
                    .map(|k| {
                        let cost = each(k as usize).with(mana(&[], k as i32 * x as i32));
                        (Pick::X(k), cost)
                    })
                    .collect(),
            )
        }
        _ => {
            let modes: Vec<_> = (0..3)
                .map(|_| MANA_COSTS[r.below(MANA_COSTS.len())])
                .collect();
            let mut text = String::new();
            let mut more = Total::default();
            if r.one_in(2) {
                text += &format!("{as_cost} exile {some} from your graveyard.\n");
                more = exile(n, of);
            }
            text += "Spree (Choose one or more additional costs.)";
            for (i, (cost, ..)) in modes.iter().enumerate() {
                text += &format!("\n+ {cost} — You gain {} life.", i + 1);
            }
            let costs = |v: &Vec<usize>| {
                let of_mode = |i: &usize| mana(modes[*i].1, modes[*i].2);
                v.iter().fold(more.clone(), |cost, i| cost.with(of_mode(i)))
            };
            let sets = sets_of_modes().into_iter();
            (
                text,
                sets.map(|v| (Pick::Modes(v.clone()), costs(&v))).collect(),
            )
        }
    }
}

struct Board {
    t: TestGame,
    spell: String,
    /// Each choice for the spell and what it costs with it.
    choices: Vec<(Pick, Total)>,
    names: Vec<String>,
    escaping: bool,
    perms: Vec<Perm>,
    graveyard: Vec<&'static str>,
    rest_in_peace: bool,
    card: ObjectId,
}

impl Board {
    fn random(seed: u64) -> Board {
        let mut r = Rng::new(seed);
        let mut t = TestGame::new(2);
        let rest_in_peace = r.one_in(25) && t.battlefield(P1, "Rest in Peace").0 > 0;
        let perms = random_permanents(&mut t, &mut r);
        let kind = r.below(13);
        // (An escape cost of no mana is what a dearer choice can be easier to pay than.)
        let escaping = r.one_in(if matches!(kind, 2..=7 | 11..) { 2 } else { 4 });
        // The mana cost.
        let x = match kind {
            9 => r.below(2),
            10 => 1 + r.below(2),
            _ => 0,
        };
        let (mut cost, mut base) = ("{X}".repeat(x), Total::default());
        let free = kind == 10 || kind < 8 && r.one_in(4);
        if !free {
            base.generic = r.below(if kind == 3 { 8 } else { 4 }) as i32;
            if base.generic > 0 {
                cost += &format!("{{{}}}", base.generic);
            }
            for _ in 0..r.below(3) {
                let (symbol, paid_by) = SYMBOLS[r.below(SYMBOLS.len())];
                cost += symbol;
                base.symbols.push(paid_by);
            }
            // (No printed spell with spree can cost no mana at all.)
            if kind > 10 {
                cost += "{B}";
                base.symbols.push("B");
            }
        }
        if cost.is_empty() {
            cost = "{0}".into();
        }
        if escaping {
            base.exile.push((3, Is::Any));
        }
        let (text, mut choices) = text_and_choices(kind, x, &mut r);
        for (_, c) in &mut choices {
            *c = base.with(c.clone());
            c.generic = c.generic.max(0);
        }
        let (types, pt) = if kind == 8 {
            ("Creature — Rat", Some((3, 3)))
        } else {
            ("Sorcery", None)
        };
        let def = card_from_text("Test Rite", &cost, types, pt, &text);
        let mut names = Vec::new();
        for a in &def.faces[0].chars.abilities {
            if let AbilityKind::Static(StaticAbility {
                effect:
                    StaticEffect::CostModifier(CostModifier {
                        change: CostChange::AdditionalCostChoice(options),
                        ..
                    }),
                ..
            }) = &a.kind
            {
                names = options.iter().map(|(n, _)| n.to_string()).collect();
            }
        }
        let card = if escaping {
            t.battlefield(P0, "Underworld Breach");
            t.custom(P0, def, Zone::Graveyard(P0))
        } else {
            t.custom(P0, def, Zone::Hand(P0))
        };
        let kinds = ["Grizzly Bears", "Forest", "Lotus Petal", "Hill Giant"];
        let most = 3 + 3 * usize::from(escaping);
        let graveyard: Vec<&str> = (0..r.below(most + 1))
            .map(|_| kinds[r.below(kinds.len())])
            .collect();
        for c in &graveyard {
            t.graveyard(P0, c);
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
            spell: format!("{cost} {}", text.trim_end_matches("\nYou gain 1 life.")),
            choices,
            names,
            escaping,
            perms,
            graveyard,
            rest_in_peace,
            card,
        }
    }

    /// Whether some way of using the permanents' mana abilities pays `cost`. (`fed`: with the
    /// cards of permanents sacrificed for their mana among those that can be exiled.)
    fn payable(&self, cost: &Total, fed: bool) -> bool {
        let all: Vec<Vec<(Vec<Mana>, bool)>> = self
            .perms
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
            let made: Vec<Mana> = used.iter().flat_map(|w| w.0.iter().copied()).collect();
            if self.rest_payable(cost, &used, fed) && mana_paid(cost, &made) {
                return true;
            }
            let Some(i) = (0..all.len()).find(|&i| choice[i] + 1 < all[i].len()) else {
                return false;
            };
            choice[i] += 1;
            choice[..i].iter_mut().for_each(|c| *c = 0);
        }
    }

    /// Whether the cards `cost` takes are there once each permanent was `used` so.
    fn rest_payable(&self, cost: &Total, used: &[&(Vec<Mana>, bool)], fed: bool) -> bool {
        let mut cards: Vec<(&str, bool)> = self.graveyard.iter().map(|n| (*n, true)).collect();
        let gone = self.perms.iter().zip(used).filter(|(_, w)| w.1);
        let card = |s: &Perm| fed && s.card && !self.rest_in_peace;
        cards.extend(gone.filter(|(s, _)| card(s)).map(|(s, _)| (s.name, false)));
        let food = self.perms.iter().any(|s| is(s.name, Is::Food));
        let foraging = [&cost.exile[..], &[(3, Is::Any)]].concat();
        ((!cost.forage || food) && exilable(&cost.exile, cost.evidence, &cards))
            || (cost.forage && exilable(&foraging, cost.evidence, &cards))
    }

    fn describe(&self) -> String {
        format!(
            "{}{}, with {:?} in the graveyard, {:?}{}",
            self.spell.replace('\n', " / "),
            if self.escaping {
                ", with Underworld Breach"
            } else {
                ""
            },
            self.graveyard,
            self.perms.iter().map(Perm::describe).collect::<Vec<_>>(),
            if self.rest_in_peace {
                ", Rest in Peace"
            } else {
                ""
            },
        )
    }

    fn method(&self) -> CastMethod {
        if self.escaping {
            CastMethod::Keyword(KeywordKind::Escape)
        } else {
            CastMethod::Normal
        }
    }

    /// Casts the spell with the choice `pick`, or the default one, on a copy of the game: the
    /// choices offered (if P0 was asked), and the choice the spell has and how many cards were
    /// exiled for it, or why it wasn't cast.
    fn cast(&self, pick: Option<&Pick>) -> (Option<Vec<Pick>>, Result<(Pick, usize), String>) {
        let mut g = self.t.g.clone();
        let offered = Arc::new(Mutex::new(None));
        g.set_agent(
            P0,
            Box::new(Chooser {
                pick: pick.cloned(),
                names: self.names.clone(),
                offered: offered.clone(),
            }),
        );
        let cast = g.cast_spell(P0, self.card, self.method());
        let made = cast.map_err(|e| e.0).map(|id| {
            let si = g.obj(id).stack.as_ref().unwrap();
            // (Those recorded with a kicker cost, and with how it's cast, apart.)
            let mut paid: Vec<&str> = si.cast.paid.iter().map(|n| n.as_str()).collect();
            paid.retain(|n| !matches!(*n, "escape" | "kicked") && !n.starts_with("kicker "));
            if paid.contains(&"multikicker") {
                paid.retain(|n| *n != "kicker");
            }
            let pick = match self.choices[0].0 {
                Pick::Option(_) => {
                    Pick::Option(self.names.iter().position(|n| paid == [n]).unwrap())
                }
                Pick::Times(_) => Pick::Times(paid.len() as u32),
                Pick::X(_) => Pick::X(si.x.unwrap_or(0) as u32),
                Pick::Modes(_) => Pick::Modes(si.chosen.iter().filter_map(|m| m.mode).collect()),
            };
            (pick, g.exile.len() - self.t.g.exile.len())
        });
        let offered = offered.lock().unwrap().clone();
        (offered, made)
    }
}

/// Whether `made` pays the mana of `cost`, with 2 life for some Phyrexian symbols. Mana abilities
/// are activated only "if the total cost includes a mana payment" (CR 601.2g).
fn mana_paid(cost: &Total, made: &[Mana]) -> bool {
    let (life, others): (Vec<Mana>, Vec<Mana>) = cost.symbols.iter().partition(|s| s.contains('P'));
    (0..1usize << life.len()).any(|bits| {
        let with_mana = life.iter().enumerate().filter(|(i, _)| bits >> i & 1 == 0);
        let mut symbols = others.clone();
        symbols.extend(with_mana.map(|(_, s)| *s));
        let mana_to_pay = !symbols.is_empty() || cost.generic > 0;
        (mana_to_pay || made.is_empty())
            && made.len() >= symbols.len() + cost.generic as usize
            && symbols_paid(&symbols, made)
    })
}

/// Whether each of `symbols` can be paid with a different one of `made`.
fn symbols_paid(symbols: &[Mana], made: &[Mana]) -> bool {
    let Some((s, later)) = symbols.split_first() else {
        return true;
    };
    (0..made.len()).any(|i| {
        made[i].contains(|c| s.contains(c)) && {
            let mut rest = made.to_vec();
            rest.remove(i);
            symbols_paid(later, &rest)
        }
    })
}

#[test]
fn every_choice_of_costs_that_can_be_paid_is_offered() {
    cr!("118.3", "118.8a", "118.8b", "601.2b", "601.2f", "601.2g", "601.2h");
    interp!(
        "castability-is-optimistic",
        "default-cost-helpers",
        "unaffordable-choices-arent-offered"
    );
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_CHOICE_SEED").unwrap_or(1);
    let boards = from_env("MTG_CHOICE_BOARDS").unwrap_or(100);
    let (mut castable, mut made, mut fed, mut dearer) = (0, 0, 0, 0);
    let mut wrong: Vec<String> = Vec::new();
    for seed in first..first + boards {
        let mut b = Board::random(seed);
        let on = format!("seed {seed}: {}", b.describe());
        let (card, method) = (b.card, b.method());
        let listed = can_cast(&mut b.t, P0, card, method);
        let payable: Vec<&(Pick, Total)> =
            b.choices.iter().filter(|c| b.payable(&c.1, true)).collect();
        let picks: Vec<Pick> = payable.iter().map(|c| c.0.clone()).collect();
        // (The list is optimistic about a reduction for a cost that may be paid.)
        let optimistic = b.spell.contains("evidence");
        if listed == picks.is_empty() && !(listed && optimistic) {
            wrong.push(format!("listed is {listed}, payable {picks:?}: {on}"));
        }
        let (offered, by_default) = b.cast(None);
        match &by_default {
            Ok((pick, _)) if picks.contains(pick) => {}
            Err(_) if picks.is_empty() => continue,
            r => wrong.push(format!("by default {r:?}, payable {picks:?}: {on}")),
        }
        castable += 1;
        dearer += u32::from(picks.first() != Some(&b.choices[0].0));
        // (Not asked when only one can be made: an optional cost isn't paid then. A value of X
        // that's too small to work is offered.)
        let mut offered = offered.unwrap_or_else(|| match by_default {
            Ok((pick, _)) => vec![pick],
            Err(_) => vec![],
        });
        if let Some(Pick::X(least)) = picks.first() {
            offered.retain(|p| !matches!(p, Pick::X(n) if n < least));
        }
        if offered != picks {
            wrong.push(format!("offered {offered:?}, payable {picks:?}: {on}"));
        }
        for (pick, cost) in payable {
            made += 1;
            fed += u32::from(!b.payable(cost, false));
            let exiled: usize = cost.exile.iter().map(|(n, _)| n).sum();
            match b.cast(Some(pick)).1 {
                // (With Rest in Peace, or cards of evidence, others are exiled too.)
                Ok((p, n))
                    if p == *pick
                        && (b.rest_in_peace
                            || cost.evidence > 0
                            || n == exiled
                            || cost.forage && n == exiled + 3) => {}
                r => wrong.push(format!("{pick:?} chosen: {r:?}: {on}")),
            }
        }
    }
    eprintln!(
        "{boards} boards: {castable} spells castable, {dearer} not with the first choice; {made} \
         choices made, {fed} only with the card of a permanent sacrificed for its mana"
    );
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
    if from_env("MTG_CHOICE_SEED").is_none() && boards == 100 {
        assert!(castable >= 40 && dearer >= 3 && fed >= 20);
    }
}
