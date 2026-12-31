//! Helpers for the tests of the "Name the Rule" quizzes (docs/question-sets/README.md).

use crate::r_s07_common::cast_methods;
use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::*;
use mtg_engine::*;

pub fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

pub fn counters(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.add_counters(o(id), kind, n, None);
    t.settle();
}

pub fn tap(t: &mut TestGame, id: ObjectId) -> ObjectId {
    t.g.objects[id.0 as usize].tapped = true;
    t.g.recompute();
    id
}

/// Whether `p` could begin casting the card with the keyword's cost now.
pub fn offered(t: &mut TestGame, p: PlayerId, card: ObjectId, kw: KeywordKind) -> bool {
    cast_methods(t, p, card).contains(&CastMethod::Keyword(kw))
}

/// Runs the game to the active player's next main phase of the given kind, up to when its
/// turn-based actions are done and what triggered is on the stack.
pub fn main_step(t: &mut TestGame, p: PlayerId, step: Step) {
    t.advance_to(p, step);
    t.settle();
}

/// Declares `blocks` for `p` and runs the game to the next damage step in which the active
/// player would get priority: the damage is dealt, and nothing settled since.
pub fn block_to_damage(t: &mut TestGame, p: PlayerId, blocks: &[(ObjectId, ObjectId)]) {
    t.answer(p, DecisionKind::Blockers, Answer::Blockers(blocks.to_vec()));
    let ap = t.g.turn.active;
    t.advance_to(ap, Step::DeclareBlockers);
    t.settle();
    let ok = t.g.run_until(10_000, |g| {
        matches!(g.turn.step, Step::FirstStrikeDamage | Step::CombatDamage)
            && g.turn.stage == Stage::Priority
    });
    assert!(ok, "no combat damage step");
}

/// The modes offered for the last modal ability since decision `from`.
pub fn modes_offered(t: &TestGame, from: usize) -> Vec<usize> {
    let mut found = t
        .offered_since(from)
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseModes { available, .. } => Some(available),
            _ => None,
        });
    found.next_back().expect("modes to choose")
}

/// The candidates of every choice of targets offered to `p` since decision `from`.
pub fn target_choices(t: &TestGame, p: PlayerId, from: usize) -> Vec<Vec<Entity>> {
    (t.offered_since(from).into_iter())
        .filter_map(|(q, d)| match d {
            Decision::ChooseTargets { candidates, .. } if q == p => Some(candidates),
            _ => None,
        })
        .collect()
}

/// Whether the object (followed across zone changes) is legendary now.
pub fn legendary(t: &mut TestGame, id: ObjectId) -> bool {
    t.g.recompute();
    let supertypes = &t.obj_now(id).chars.supertypes;
    supertypes.contains(mtg_engine::types::Supertype::Legendary)
}

/// `p` pays `mana` and taps `crew` to crew the Vehicle; the ability resolves.
pub fn crew(t: &mut TestGame, p: PlayerId, vehicle: ObjectId, crew: ObjectId) {
    t.answer_choose(p, &[o(crew)]);
    crate::r_s06_common::activate_containing(t, p, vehicle, "Crew").unwrap();
    assert!(t.obj_now(crew).tapped);
    t.resolve();
}

/// Each combat damage event since the turn began: source, target, amount.
pub fn combat_damage(t: &TestGame) -> Vec<(ObjectId, Entity, u32)> {
    (t.g.turn_events.iter())
        .filter_map(|e| match e {
            mtg_engine::events::Event::Damage {
                source,
                target,
                amount,
                combat: true,
                ..
            } => Some((*source, *target, *amount)),
            _ => None,
        })
        .collect()
}

/// A creature token of `p`'s, without abilities: named `kind`, of that creature type, of the
/// colors of `mana` ("BG").
pub fn creature_token(
    t: &mut TestGame,
    p: PlayerId,
    kind: &str,
    mana: &str,
    pt: (i32, i32),
) -> ObjectId {
    let mut colors = ColorSet::NONE;
    for (c, letter) in Color::ALL.iter().zip("WUBRG".chars()) {
        if mana.contains(letter) {
            colors.insert(*c);
        }
    }
    let def = CardDef::custom(mtg_engine::object::Characteristics {
        name: kind.into(),
        color_indicator: Some(colors),
        colors,
        card_types: CardTypeSet::single(CardType::Creature),
        subtypes: std::iter::once(Subtype::new(kind)).collect(),
        power: Some(pt.0),
        toughness: Some(pt.1),
        ..Default::default()
    });
    let id = t.custom(p, def, mtg_engine::object::Zone::Battlefield);
    crate::rulesguru_rg07_common::make_token(t, id);
    id
}

/// What a player set with [`choose_option`] and [`resolves_first`] wants.
#[derive(Default)]
struct Wants {
    options: Vec<&'static str>,
    first: Vec<&'static str>,
}

struct Directed {
    inner: Box<dyn Agent>,
    wants: Wants,
    script: std::sync::Arc<std::sync::Mutex<Script>>,
}

impl Agent for Directed {
    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        let at = |items: &[String], wanted: &[&'static str]| {
            let named = |w: &&str| items.iter().position(|o| o.eq_ignore_ascii_case(w));
            let with = |w: &&str| {
                let w = w.to_lowercase();
                items.iter().position(|o| o.to_lowercase().contains(&w))
            };
            wanted.iter().find_map(|w| named(w).or_else(|| with(w)))
        };
        let answer = match d {
            Decision::ChooseOption { options, .. }
            | Decision::ChooseCastingMethod { options, .. }
            | Decision::ChooseReplacement { options } => {
                at(options, &self.wants.options).map(Answer::Index)
            }
            // The last one put on the stack resolves first.
            Decision::Order { items, .. } => at(items, &self.wants.first).map(|i| {
                let mut order: Vec<usize> = (0..items.len()).filter(|j| *j != i).collect();
                order.push(i);
                Answer::Indices(order)
            }),
            _ => None,
        };
        match answer {
            Some(a) => {
                self.script.lock().unwrap().asked.push((p, d.clone()));
                a
            }
            None => self.inner.decide(g, p, d),
        }
    }

    fn only_choice(&mut self, g: &Game, p: PlayerId, d: &Decision) {
        self.inner.only_choice(g, p, d);
    }
}

fn direct(t: &mut TestGame, p: PlayerId, wants: Wants) {
    let script = t.script.clone();
    let mut agents = t.g.agents.0.lock().unwrap();
    let passive = Box::new(mtg_engine::decision::PassiveAgent);
    let inner = std::mem::replace(&mut agents[p.idx()], passive);
    agents[p.idx()] = Box::new(Directed {
        inner,
        wants,
        script,
    });
}

/// Whenever `p` chooses an option, a way to cast a card or a replacement effect to apply, they
/// take the first of `options` that's offered (named by its text or a part of it).
pub fn choose_option(t: &mut TestGame, p: PlayerId, options: &[&'static str]) {
    let options = options.to_vec();
    direct(
        t,
        p,
        Wants {
            options,
            ..Default::default()
        },
    );
}

/// Whenever `p` puts several triggered abilities on the stack, the one whose source and text
/// contain one of `texts` goes on last, to resolve first.
pub fn resolves_first(t: &mut TestGame, p: PlayerId, texts: &[&'static str]) {
    let first = texts.to_vec();
    direct(
        t,
        p,
        Wants {
            first,
            ..Default::default()
        },
    );
}

/// The options of every choice of an option, a way to cast a card or a replacement effect
/// offered to `p` since decision `from`.
pub fn options_offered(t: &TestGame, p: PlayerId, from: usize) -> Vec<Vec<String>> {
    (t.offered_since(from).into_iter())
        .filter_map(|(q, d)| match d {
            Decision::ChooseOption { options, .. }
            | Decision::ChooseCastingMethod { options, .. }
            | Decision::ChooseReplacement { options }
                if q == p =>
            {
                Some(options)
            }
            _ => None,
        })
        .collect()
}

/// The candidates of every choice of objects or players (targets aside) offered to `p` since
/// decision `from`.
pub fn choices_offered(t: &TestGame, p: PlayerId, from: usize) -> Vec<Vec<Entity>> {
    (t.offered_since(from).into_iter())
        .filter_map(|(q, d)| match d {
            Decision::ChooseEntities { candidates, .. } if q == p => Some(candidates),
            _ => None,
        })
        .collect()
}

/// Whether `p` could begin casting the card in some way now.
pub fn castable(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    !cast_methods(t, p, card).is_empty()
}

/// Runs the declare blockers step's start: the attackers are declared, `p` blocks as given,
/// and the active player would get priority.
pub fn attack_and_block(
    t: &mut TestGame,
    attackers: &[(ObjectId, Entity)],
    p: PlayerId,
    blocks: &[(ObjectId, ObjectId)],
) {
    crate::r_s01_common::attack_with(t, attackers);
    t.resolve_all();
    t.answer(p, DecisionKind::Blockers, Answer::Blockers(blocks.to_vec()));
    let ap = t.g.turn.active;
    t.advance_to(ap, Step::DeclareBlockers);
    t.settle();
}
