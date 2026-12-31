//! Shared helpers for the tests of the question set No Mercy (`no_mercy_*.rs`,
//! docs/question-sets/README.md). (The helpers of `rulesguru_common.rs` are used too.)

#![allow(dead_code)]

use crate::r_s01_common::supported;
use crate::r_s06_common::activate_containing;
use crate::rulesguru_common::*;
use mtg_engine::casting::Illegal;
use mtg_engine::decision::{Action, Answer};
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

pub fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

pub fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

/// A two-player game in P0's precombat main phase; every card named is fully supported.
pub fn game(cards: &[&str]) -> TestGame {
    for c in cards {
        supported(c);
    }
    main_phase(2)
}

/// The one permanent named `name`.
pub fn the(t: &TestGame, name: &str) -> ObjectId {
    let all = t.named_on_battlefield(name);
    assert_eq!(all.len(), 1, "{name}: {}", t.dump_log());
    all[0]
}

/// `p`'s next upkeep, in a turn of theirs that isn't the game's first.
pub fn upkeep(t: &mut TestGame, p: PlayerId, before: PlayerId) {
    t.set_step(before, Step::End);
    t.advance_to(p, Step::Upkeep);
}

/// Whether `p`, given priority, could cast `card` in some way now.
pub fn castable(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    let saved = t.g.turn.priority;
    t.g.turn.priority = Some(p);
    t.g.recompute();
    let actions = t.g.legal_actions(p);
    t.g.turn.priority = saved;
    actions
        .iter()
        .any(|a| matches!(a, Action::Cast { card: c, .. } if *c == card))
}

/// `p` casts `name` for `mana` with the method given; it stays on the stack.
pub fn cast_method(
    t: &mut TestGame,
    p: PlayerId,
    name: &str,
    mana: &str,
    method: CastMethod,
    targets: &[Entity],
) -> ObjectId {
    let card = t.hand(p, name);
    add_mana(t, p, mana);
    t.g.turn.priority = Some(p);
    for e in targets {
        t.answer_targets(p, &[*e]);
    }
    t.cast(p, card).method(method).go()
}

/// `p` casts `name` for `mana` aimed at `targets`; it stays on the stack.
pub fn put_on_stack(
    t: &mut TestGame,
    p: PlayerId,
    name: &str,
    mana: &str,
    targets: &[Entity],
) -> ObjectId {
    let card = t.hand(p, name);
    cast_for(t, p, card, mana, targets)
}

/// `p` activates `source`'s ability containing `needle` for `mana` at `targets`; it stays
/// on the stack.
pub fn use_ability(
    t: &mut TestGame,
    p: PlayerId,
    source: ObjectId,
    needle: &str,
    mana: &str,
    targets: &[Entity],
) -> Result<(), Illegal> {
    add_mana(t, p, mana);
    for e in targets {
        t.answer_targets(p, &[*e]);
    }
    activate_containing(t, p, source, needle).map(|_| ())
}

/// `p`'s next choice among options is the one at `i`.
pub fn pick(t: &mut TestGame, p: PlayerId, i: usize) {
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

/// How many counters of `kind` the object has.
pub fn count(t: &TestGame, id: ObjectId, kind: &str) -> u32 {
    t.counters(t.g.current(id), kind)
}
