//! Shared helpers for the tests of RulesGuru's batches rg-11 (last part) and rg-12 (first
//! part) (`rulesguru_rg11c_*.rs`, `rulesguru_rg12a_*.rs`, docs/rulesguru/README.md):
//! suspending a card, phasing, and what a choice offered.

#![allow(dead_code)]

use mtg_engine::decision::{Action, Decision, SpecialAction};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

pub fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// Whether suspending `card` is among the actions `p` has now.
pub fn can_suspend(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    t.g.turn.priority = Some(p);
    t.g.recompute();
    let card = t.g.current(card);
    let action = Action::Special(SpecialAction::Suspend { card });
    t.g.legal_actions(p).contains(&action)
}

/// `p` tries to suspend `card`; whether it worked.
pub fn suspend(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    t.g.turn.priority = Some(p);
    t.g.recompute();
    let card = t.g.current(card);
    let action = Action::Special(SpecialAction::Suspend { card });
    t.g.perform_action(p, action).is_ok()
}

pub fn phased_out(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).phased_out
}

/// Advances past `p`'s next untap step, through the next turn of the other player first,
/// and settles.
pub fn next_upkeep(t: &mut TestGame, p: PlayerId) {
    if t.g.turn.active == p {
        let other = t.g.next_player(p);
        t.advance_to(other, Step::Upkeep);
    }
    t.advance_to(p, Step::Upkeep);
    t.settle();
}

/// What `p` could choose in each choice among objects or players since decision `from`,
/// choices with one possible answer included.
pub fn choices(t: &TestGame, p: PlayerId, from: usize) -> Vec<Vec<Entity>> {
    let offered = t.offered_since(from).into_iter();
    offered
        .filter_map(|(q, d)| match d {
            Decision::ChooseEntities { candidates, .. } if q == p => Some(candidates),
            _ => None,
        })
        .collect()
}

/// The replacement effects `p` could choose between, each time they were asked since
/// decision `from` (CR 616.1).
pub fn replacements(t: &TestGame, p: PlayerId, from: usize) -> Vec<Vec<String>> {
    let asked = t.asked();
    let options = asked[from..].iter().filter_map(|(q, d)| match d {
        Decision::ChooseReplacement { options } if *q == p => Some(options.clone()),
        _ => None,
    });
    options.collect()
}

/// The names of the creatures on the battlefield, sorted.
pub fn creature_names(t: &TestGame) -> Vec<String> {
    let creatures = t.g.permanents().filter(|x| x.is_creature());
    let mut v: Vec<String> = creatures.map(|x| x.chars.name.to_string()).collect();
    v.sort();
    v
}
