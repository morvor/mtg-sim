//! Helpers for the `vg2d_*` table-driven structure tests (work item verified-gap-2, chunk
//! D: activated structures that destroy, return (bounce, or from a graveyard to a hand or
//! the battlefield) or exile, and that alone kept a round-trip card from being verified).
//! Each row names a real card, sets up a game, uses that card's ability and asserts the
//! result its Oracle text and the CR give: the object in its owner's graveyard, hand or
//! the exile zone (a new object, CR 400.7), tokens ceasing to exist, the decoys left where
//! they were, and a decoy wherever a target restriction, a cost's filter or an activation
//! restriction could be wrong. The rows run with `vg1a_common::run_rows`, which names
//! each failing row's card.

#![allow(dead_code)]

pub use super::vg2c_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

/// Puts `name` onto the battlefield owned by `owner` and controlled by `ctl` (as if a
/// control-changing effect had given it to `ctl`).
pub fn owned_by(t: &mut TestGame, owner: PlayerId, ctl: PlayerId, name: &str) -> ObjectId {
    let id = t.battlefield(owner, name);
    let o = &mut t.g.objects[id.0 as usize];
    o.controller = ctl;
    o.base_controller = ctl;
    t.g.recompute();
    id
}

/// The owner of `id`.
pub fn owner(t: &TestGame, id: ObjectId) -> PlayerId {
    t.obj_now(id).owner
}

/// Asserts `id` (a card) was put into its owner's graveyard, `owner`.
pub fn in_yard(t: &TestGame, id: ObjectId, owner: PlayerId) {
    assert_eq!(
        t.zone(id),
        Zone::Graveyard(owner),
        "{} in its owner's graveyard",
        t.obj_now(id).chars.name
    );
}

/// Asserts `id` (a card) was returned to its owner's hand, `owner`.
pub fn in_hand_of(t: &TestGame, id: ObjectId, owner: PlayerId) {
    assert_eq!(
        t.zone(id),
        Zone::Hand(owner),
        "{} in its owner's hand",
        t.obj_now(id).chars.name
    );
}

/// Asserts `id` is in exile.
pub fn exiled(t: &TestGame, id: ObjectId) {
    assert_eq!(
        t.zone(id),
        Zone::Exile,
        "{} exiled",
        t.obj_now(id).chars.name
    );
}

/// Asserts each of `ids` is still on the battlefield.
pub fn kept(t: &TestGame, ids: &[ObjectId]) {
    for id in ids {
        assert!(
            t.on_battlefield(*id),
            "{} still on the battlefield",
            t.obj_now(*id).chars.name
        );
    }
}

/// Asserts the token `id` left the battlefield and ceased to exist (CR 111.7, 704.5d).
pub fn token_gone(t: &TestGame, id: ObjectId) {
    assert_eq!(t.zone(id), Zone::Nowhere, "the token ceased to exist");
}

/// Activates `src`'s ability containing `text` for `p` targeting `target` (its cost
/// already payable); checks the target choice offered `target` and every one of `also`
/// and none of `decoys`; resolves it; and checks `target` was put into its owner's
/// graveyard and `also` and `decoys` stayed on the battlefield.
pub fn destroys(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    target: ObjectId,
    also: &[ObjectId],
    decoys: &[ObjectId],
) {
    let o = owner(t, target);
    act(t, p, src, text, &[ob(target)]).expect("activating");
    let mut yes = vec![target];
    yes.extend_from_slice(also);
    offers(t, p, &yes, decoys);
    t.resolve_all();
    in_yard(t, target, o);
    kept(t, also);
    kept(t, decoys);
}

/// Like `destroys`, for "return target ... to its owner's hand": `target` ends in its
/// owner's hand.
pub fn bounces(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    target: ObjectId,
    also: &[ObjectId],
    decoys: &[ObjectId],
) {
    let o = owner(t, target);
    act(t, p, src, text, &[ob(target)]).expect("activating");
    let mut yes = vec![target];
    yes.extend_from_slice(also);
    offers(t, p, &yes, decoys);
    t.resolve_all();
    in_hand_of(t, target, o);
    kept(t, also);
    kept(t, decoys);
}

/// Like `destroys`, for "exile target ...": `target` ends in exile.
pub fn exiles(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    target: ObjectId,
    also: &[ObjectId],
    decoys: &[ObjectId],
) {
    act(t, p, src, text, &[ob(target)]).expect("activating");
    let mut yes = vec![target];
    yes.extend_from_slice(also);
    offers(t, p, &yes, decoys);
    t.resolve_all();
    exiled(t, target);
    kept(t, also);
    kept(t, decoys);
}

/// `src` deals `n` noncombat damage to `to` (a player or a permanent); then SBAs.
pub fn hit(t: &mut TestGame, src: ObjectId, to: Entity, n: u32) {
    t.g.deal_damage(src, to, n, false);
    t.g.flush_events();
    t.settle();
}

/// Loads the next coin flip: `true` = the flipper wins (calls heads, heads comes up).
pub fn coin(t: &mut TestGame, win: bool) {
    t.g.dice.loaded_coins.push_back(win);
}

/// Taps `id`.
pub fn tap1(t: &mut TestGame, id: ObjectId) {
    t.g.tap(id);
    t.g.recompute();
}

/// Moves P0's turn to its end step's beginning and resolves the triggers there ("at the
/// beginning of the next end step").
pub fn to_end_step(t: &mut TestGame) {
    t.advance_to(P0, mtg_engine::turn::Step::End);
    t.resolve_all();
}

/// Asserts `id` (followed through its zone changes) is in `p`'s graveyard.
pub fn yard_has(t: &TestGame, p: PlayerId, id: ObjectId) {
    in_yard(t, id, p);
}

/// Activates `src`'s ability containing `text` for `p` targeting the card `target` (in a
/// graveyard, its cost already payable); checks the target choice offered `target` and
/// every one of `also` and none of `decoys`; resolves it; and checks `target` is now in
/// its owner's hand and `also` and `decoys` are where they were.
pub fn returns(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    target: ObjectId,
    also: &[ObjectId],
    decoys: &[ObjectId],
) {
    let o = owner(t, target);
    let before: Vec<(ObjectId, Zone)> = also
        .iter()
        .chain(decoys)
        .map(|id| (*id, t.zone(*id)))
        .collect();
    act(t, p, src, text, &[ob(target)]).expect("activating");
    let mut yes = vec![target];
    yes.extend_from_slice(also);
    offers(t, p, &yes, decoys);
    t.resolve_all();
    in_hand_of(t, target, o);
    stayed(t, &before);
}

/// Asserts each object is still in the zone recorded with it.
pub fn stayed(t: &TestGame, before: &[(ObjectId, Zone)]) {
    for (id, z) in before {
        assert_eq!(
            t.zone(*id),
            *z,
            "{} stayed where it was",
            t.obj_now(*id).chars.name
        );
    }
}

/// Each of `ids` with the zone it's in now (for `stayed`).
pub fn zones(t: &TestGame, ids: &[ObjectId]) -> Vec<(ObjectId, Zone)> {
    ids.iter().map(|id| (*id, t.zone(*id))).collect()
}

/// Like `act`, for the `n`th (from 0) of `src`'s activated abilities whose text contains
/// `text` (a card with two abilities that differ only in their costs).
pub fn act_nth(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    n: usize,
    targets: &[Entity],
) -> Result<Option<ObjectId>, mtg_engine::casting::Illegal> {
    use mtg_engine::ability::AbilityKind;
    t.g.recompute();
    let i = t
        .obj_now(src)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
        .enumerate()
        .filter(|(_, a)| a.text.to_lowercase().contains(&text.to_lowercase()))
        .map(|(i, _)| i)
        .nth(n)
        .expect("no such ability");
    t.activate(p, src, i, targets)
}

/// Adds `n` colorless mana to P0's pool (to pay generic costs without lands).
pub fn colorless(t: &mut TestGame, n: usize) {
    use mtg_engine::mana::{Mana, ManaType};
    for _ in 0..n {
        t.g.player_mut(P0).mana_pool.add(Mana::new(ManaType::C));
    }
}
