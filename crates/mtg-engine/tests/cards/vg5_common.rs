//! Helpers for the `vg5_*` structure-coverage tests (item `verified-gap-5`: spell, static,
//! activated and mana structures that alone keep round-trip cards from being verified).
//! Tables of cases as in `vg3_common`: each case names a real card and is a small test of
//! its own, with a decoy wherever a filter, restriction, condition or choice could be wrong.

#![allow(dead_code)]

pub use super::vg3_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// Power and toughness after recomputing characteristics.
pub fn pt(t: &mut TestGame, id: ObjectId) -> (i32, i32) {
    t.g.recompute();
    t.pt(id)
}

/// Whether `id` has the keyword `k` after recomputing characteristics.
pub fn kw(t: &mut TestGame, id: ObjectId, k: KeywordKind) -> bool {
    t.g.recompute();
    t.obj_now(id).has_keyword(k)
}

/// Whether `id` is tapped.
pub fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

/// Whether `id` has the card type `ty` after recomputing characteristics.
pub fn is_a(t: &mut TestGame, id: ObjectId, ty: CardType) -> bool {
    t.g.recompute();
    t.obj_now(id).is(ty)
}

/// Puts `name` (an Equipment or Aura) onto P0's battlefield attached to `to`.
pub fn on(t: &mut TestGame, name: &str, to: ObjectId) -> ObjectId {
    let e = t.battlefield(P0, name);
    assert!(t.g.attach(e, obj(to)), "{name} can be attached");
    t.g.recompute();
    e
}

/// The targets offered by P0's most recent target choice.
pub fn offered(t: &TestGame) -> Vec<Entity> {
    target_choices(t, P0).pop().expect("no target choice")
}

/// Asserts that P0's most recent target choice offered every one of `yes` and none of `no`.
pub fn offers(t: &TestGame, yes: &[Entity], no: &[Entity]) {
    let o = offered(t);
    for e in yes {
        assert!(o.contains(e), "{e:?} is a legal target");
    }
    for e in no {
        assert!(!o.contains(e), "{e:?} isn't a legal target");
    }
}

/// Casts `name` from P0's hand (paid with the lands `pay` adds) choosing `modes`, one
/// target per slot, and resolves the stack.
pub fn cast_modes(t: &mut TestGame, name: &str, modes: &[usize], targets: &[Entity]) {
    let c = pay(t, P0, name);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    t.cast(P0, c).modes(modes).go();
    t.resolve_all();
}

/// Casts `name` with X = `x` (paid with `x` extra Wastes), one target per slot, and
/// resolves the stack.
pub fn cast_x(t: &mut TestGame, name: &str, x: i64, targets: &[Entity]) {
    let c = pay(t, P0, name);
    t.lands(P0, "Wastes", x as usize);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    t.cast(P0, c).x(x).go();
    t.resolve_all();
}

/// P0 declares `attackers` attacking P1; stops in the declare attackers step with its
/// triggers resolved.
pub fn declared(t: &mut TestGame, attackers: &[ObjectId]) {
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P1))).collect();
    declare(t, &a);
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve_all();
}

/// Moves to the next turn's upkeep: every "until end of turn" effect has ended.
pub fn after_turn(t: &mut TestGame) {
    next_turn(t);
    t.g.recompute();
}
