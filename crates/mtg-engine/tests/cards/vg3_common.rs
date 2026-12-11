//! Helpers for the `vg3_*` structure-coverage tests (item `verified-gap-3`: spell,
//! triggered and static structures that alone keep round-trip cards from being verified).
//! Most tests are tables of cases: each case names a real card and is a small test of its
//! own (its setup, the event that provokes the ability, and assertions of what the card's
//! Oracle text and the rules say happens, with a decoy wherever a filter, restriction or
//! choice could be wrong). A failing case names its card.

#![allow(dead_code)]

pub use super::vg1b_common::*;
use mtg_engine::events::MoveCause;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

/// A case: a real card's name and its test (given a fresh two-player game in P0's first
/// main phase and the card's name).
pub type Case = (&'static str, fn(&mut TestGame, &str));

/// Runs every case (after checking its card is fully supported), naming the card of each
/// failing case.
pub fn cases(cs: &[Case]) {
    rows(
        cs,
        |c| c.0,
        |c| {
            supported(c.0);
            let mut t = TestGame::new(2);
            (c.1)(&mut t, c.0);
        },
    );
}

/// Puts `name` onto P0's battlefield and has it die (destroyed), resolving its triggers.
/// Answers for its dies trigger must be queued first.
pub fn dies(t: &mut TestGame, name: &str) -> ObjectId {
    let c = t.battlefield(P0, name);
    kill(t, c);
    c
}

/// The tokens `p` controls.
pub fn all_tokens(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    t.g.battlefield
        .iter()
        .copied()
        .filter(|id| t.obj_now(*id).controller == p && t.obj_now(*id).is_token())
        .collect()
}

/// Asserts that `p` controls exactly `n` tokens, each with subtype `sub`, the power and
/// toughness `pt` (if a creature), exactly the colors `colors`, and card type `ty`;
/// returns them.
pub fn assert_tokens(
    t: &TestGame,
    p: PlayerId,
    n: usize,
    sub: &str,
    pt: Option<(i32, i32)>,
    colors: &[Color],
    ty: CardType,
) -> Vec<ObjectId> {
    let ts = all_tokens(t, p);
    assert_eq!(ts.len(), n, "{p:?}'s tokens");
    for id in &ts {
        let o = t.obj_now(*id);
        assert!(o.chars.has_subtype(sub), "a {sub} token");
        assert!(o.chars.is(ty), "a {ty:?} token");
        let cs: Vec<Color> = o.chars.colors.iter().collect();
        assert_eq!(cs, colors, "the token's colors");
        if let Some(pt) = pt {
            assert_eq!(t.pt(*id), pt, "the token's power and toughness");
        }
    }
    ts
}

/// The cards in `p`'s graveyard.
pub fn gy(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    t.g.player(p).graveyard.clone()
}

/// The cards in `p`'s hand.
pub fn hand_ids(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    t.g.player(p).hand.clone()
}

/// The top card of `p`'s library.
pub fn top(t: &TestGame, p: PlayerId) -> ObjectId {
    *t.g.player(p).library.last().expect("empty library")
}

/// Whether `id` (followed through its zone changes) is in `z`.
pub fn is_in(t: &TestGame, id: ObjectId, z: Zone) -> bool {
    t.zone(id) == z
}

/// Moves to P0's upkeep of the next turn and resolves what triggers there.
pub fn p0_upkeep(t: &mut TestGame) {
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
}

/// Moves to P0's end step and resolves what triggers there.
pub fn p0_end(t: &mut TestGame) {
    t.advance_to(P0, Step::End);
    t.resolve_all();
}

/// P0 attacks P1 with `attackers`; combat runs to its end step.
pub fn attack_p1(t: &mut TestGame, attackers: &[ObjectId]) {
    let a: Vec<_> = attackers.iter().map(|c| (*c, Entity::Player(P1))).collect();
    t.attack(&a, &[]);
    t.resolve_all();
}

pub fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

/// Casts `name` from P0's hand (paid with the lands `pay` adds) at `target`, exiles the
/// target before the spell resolves, and resolves the stack: its only target is illegal,
/// so the spell doesn't resolve and none of its effects happen (CR 608.2b).
pub fn cast_losing_target(t: &mut TestGame, name: &str, target: ObjectId) {
    let c = pay(t, P0, name);
    let s = t.cast(P0, c).target(target).go();
    let targeted = t.obj_now(s).stack.as_ref().is_some_and(|si| {
        si.chosen
            .iter()
            .any(|cm| cm.targets.iter().any(|v| v.contains(&obj(target))))
    });
    assert!(targeted, "{name} is cast targeting it");
    t.g.move_object(target, Zone::Exile, MoveCause::Effect, None);
    t.resolve_all();
    assert!(t.in_graveyard(P0, name), "{name} is put into the graveyard");
}

/// Activates `id`'s "Sacrifice this token: Add {C}." (its first activated ability) for P0
/// and checks it: the token is sacrificed and P0 gets {C}.
pub fn sac_for_c(t: &mut TestGame, id: ObjectId) {
    let before = t.g.player(P0).mana_pool.count(ManaType::C);
    t.activate(P0, id, 0, &[])
        .expect("the token's mana ability");
    assert!(!t.on_battlefield(id), "the token is sacrificed");
    assert_eq!(
        t.g.player(P0).mana_pool.count(ManaType::C),
        before + 1,
        "the token adds {{C}}"
    );
}
