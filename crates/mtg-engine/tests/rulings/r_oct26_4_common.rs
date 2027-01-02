//! Shared helpers for the rulings item `rulings-oct26-4` (`r_oct26_4_*.rs`): the rulings of
//! Star Trek Commander's cards. (The helpers of earlier batches are used too.)

#![allow(dead_code)]

use crate::r_oct26_1_common::e;
use crate::r_oct26_3_common::FOE;
use crate::r_s01_common::{attack_with, supported};
use crate::r_s04_common::add_mana;
use crate::r_s25_common::{abilities_from, targets_of};
use crate::r_s26_common::new_tokens;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Whether the active player's `id` could be declared as an attacker if combat began now.
/// (The game stays in the main phase it is in.)
pub fn could_attack(t: &mut TestGame, id: ObjectId) -> bool {
    let (active, step) = (t.g.turn.active, t.g.turn.step);
    assert!(step.is_main());
    t.set_step(active, Step::BeginningOfCombat);
    let could = crate::r_s02_common::can_attack(t, id);
    t.set_step(active, step);
    could
}

/// P0's Shore Leave Planet ("{4}{U}: This land becomes a copy of target creature you control
/// until end of turn, except it isn't legendary and it's a Robot artifact in addition to its
/// other types.") becomes a copy of `of`; the ability resolves, and what it causes.
pub fn shore_leave(t: &mut TestGame, planet: ObjectId, of: ObjectId) {
    add_mana(t, P0, ManaType::U, 5);
    // The first activated ability is "{T}: Add {U}."
    t.activate(P0, planet, 1, &[e(of)]).unwrap();
    t.resolve_all();
}

pub const JURATI: &str = "Jurati, Cordial Queen";

/// P0's Jurati ("Whenever one or more artifact creatures you control deal combat damage to a
/// player, create a token that's a copy of target artifact token you control.") deals combat
/// damage to P1, and her ability copies the token `of`. Returns the new tokens.
pub fn jurati_copies(t: &mut TestGame, of: ObjectId) -> Vec<ObjectId> {
    supported(JURATI);
    let jurati = t.battlefield(P0, JURATI);
    attack_with(t, &[(jurati, FOE)]);
    t.answer_targets(P0, &[e(of)]);
    let before = t.g.battlefield.clone();
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    let ability = abilities_from(t, jurati);
    assert_eq!(ability.len(), 1);
    assert_eq!(targets_of(t, ability[0]), vec![e(of)]);
    t.resolve_all();
    new_tokens(t, P0, &before)
}

/// P0 draws two cards with Reg Barclay ("Whenever you draw your second card each turn, create a
/// token that's a copy of another target creature you control, except it isn't legendary, it's
/// an Illusion artifact in addition to its other types, and it has haste. ..."), whose ability
/// copies `of`. Returns the new token.
pub fn reg_copies(t: &mut TestGame, of: ObjectId) -> ObjectId {
    let before = t.g.battlefield.clone();
    t.answer_targets(P0, &[e(of)]);
    t.g.draw_cards(P0, 2);
    t.g.flush_events();
    t.resolve_all();
    let made = new_tokens(t, P0, &before);
    assert_eq!(made.len(), 1);
    made[0]
}
