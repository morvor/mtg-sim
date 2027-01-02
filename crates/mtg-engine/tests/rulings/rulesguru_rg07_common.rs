//! Shared helpers for the tests of RulesGuru's batch rg-07 (`rulesguru_rg07_*.rs`,
//! docs/rulesguru/README.md): spells cast in response, and what was asked and triggered.

#![allow(dead_code)]

use crate::r_s01_common::supported;
use crate::rulesguru_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// A two-player game in P0's precombat main phase, asserting that every card named is
/// fully supported.
pub fn game(cards: &[&str]) -> TestGame {
    for c in cards {
        supported(c);
    }
    main_phase(2)
}

/// `p` casts `name` at `targets` in response, and only it resolves.
pub fn respond(t: &mut TestGame, p: PlayerId, name: &str, mana: &str, targets: &[Entity]) {
    let c = t.hand(p, name);
    cast_for(t, p, c, mana, targets);
    t.resolve();
    t.settle();
}

/// `p` casts `name` in their own main phase, and it resolves (what triggered is put on
/// the stack and stays there). Returns the card's object now.
pub fn sorcery(
    t: &mut TestGame,
    p: PlayerId,
    name: &str,
    mana: &str,
    targets: &[Entity],
) -> ObjectId {
    t.set_step(p, Step::PrecombatMain);
    let c = t.hand(p, name);
    cast_for(t, p, c, mana, targets);
    t.resolve();
    t.settle();
    t.g.current(c)
}

/// The object is a token (a card's object made one, for a token that is a copy of a card).
pub fn make_token(t: &mut TestGame, id: ObjectId) {
    t.g.objects[id.0 as usize].kind = mtg_engine::object::ObjKind::Token;
    t.g.recompute();
}

/// How many decisions of the given kind `p` has been asked since decision `from`.
pub fn asked_of(t: &TestGame, p: PlayerId, from: usize, kind: fn(&Decision) -> bool) -> usize {
    t.asked()[from..]
        .iter()
        .filter(|(q, d)| *q == p && kind(d))
        .count()
}

/// Untaps every permanent, ends every summoning sickness and empties the mana pools.
pub fn fresh(t: &mut TestGame) {
    for id in t.g.battlefield.clone() {
        let o = &mut t.g.objects[id.0 as usize];
        o.tapped = false;
        o.summoning_sick = false;
    }
    t.g.recompute();
}

/// The number of cards named `name` in `p`'s zone.
pub fn count_in(t: &TestGame, zone: Zone, name: &str) -> usize {
    t.g.find_in_zone(zone, name).len()
}

/// How many of the object's abilities have `text` in their text.
pub fn ability_count_of(t: &mut TestGame, id: ObjectId, text: &str) -> usize {
    t.g.recompute();
    let abilities = t.obj_now(id).chars.abilities.iter();
    abilities.filter(|a| a.text.contains(text)).count()
}

/// `p` activates the source's ability with `needle` in its text, aimed at `targets`.
pub fn activate_containing_at(
    t: &mut TestGame,
    p: PlayerId,
    source: ObjectId,
    needle: &str,
    targets: &[Entity],
) -> Result<Option<ObjectId>, mtg_engine::casting::Illegal> {
    t.answer_targets(p, targets);
    crate::r_s06_common::activate_containing(t, p, source, needle)
}

/// The targets offered for the first target chosen since decision `from`.
pub fn targets_offered(t: &TestGame, from: usize) -> Vec<Entity> {
    let asked = t.asked();
    let mut choices = asked[from..].iter().filter_map(|(_, d)| match d {
        Decision::ChooseTargets { candidates, .. } => Some(candidates.clone()),
        _ => None,
    });
    choices.next().expect("a target to choose")
}

/// How many triggered abilities are on the stack.
pub fn waiting(t: &TestGame) -> usize {
    crate::r_s01_common::triggers_on_stack(t, "")
}
