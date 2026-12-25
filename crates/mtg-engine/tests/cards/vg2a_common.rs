//! Helpers for the `vg2a_*` table-driven structure tests (work item verified-gap-2, chunk
//! A: activated, mana and keyword structures — pumps and grants, tap/untap with riders,
//! damage, keyword and mana structures — that alone kept a round-trip card from being
//! verified). Each row names a real card, sets up a game, uses that card's ability and
//! asserts the result its Oracle text and the CR give, with a decoy wherever a target
//! restriction, filter, cost or activation restriction could be wrong. The rows run with
//! `vg1a_common::run_rows`, which names each failing row's card.

#![allow(dead_code)]

pub use super::structure_activated_2::{act, next_turn, target_choices};
pub use super::structure_seed_common::{block, declare, go_to};
pub use super::vg1a_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The candidates of the last target choice asked of `p`.
pub fn offered(t: &TestGame, p: PlayerId) -> Vec<Entity> {
    target_choices(t, p).pop().expect("a target choice")
}

/// The last target choice asked of `p` offered every one of `yes` and none of `no`.
pub fn offers(t: &TestGame, p: PlayerId, yes: &[ObjectId], no: &[ObjectId]) {
    let c = offered(t, p);
    for y in yes {
        assert!(
            c.contains(&Entity::Object(*y)),
            "{} offered",
            t.obj_now(*y).chars.name
        );
    }
    for n in no {
        assert!(
            !c.contains(&Entity::Object(*n)),
            "{} not offered",
            t.obj_now(*n).chars.name
        );
    }
}

/// The candidates of the most recent choice among objects (a cost's sacrifice or tap
/// choice, say) that offered `chosen`: what a scripted answer chose among.
pub fn choice_offering(t: &TestGame, chosen: ObjectId) -> Vec<Entity> {
    t.offered()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. }
                if candidates.contains(&Entity::Object(chosen)) =>
            {
                Some(candidates)
            }
            _ => None,
        })
        .expect("a choice offering it")
}

/// The choice that offered `chosen` offered every one of `yes` and none of `no`.
pub fn chose_among(t: &TestGame, chosen: ObjectId, yes: &[ObjectId], no: &[ObjectId]) {
    let c = choice_offering(t, chosen);
    for y in yes {
        assert!(
            c.contains(&Entity::Object(*y)),
            "{} offered",
            t.obj_now(*y).chars.name
        );
    }
    for n in no {
        assert!(
            !c.contains(&Entity::Object(*n)),
            "{} not offered",
            t.obj_now(*n).chars.name
        );
    }
}

/// Whether `id` has every keyword of `kws`.
pub fn has_all(t: &TestGame, id: ObjectId, kws: &[K]) -> bool {
    kws.iter().all(|k| t.obj_now(id).has_keyword(*k))
}

/// Whether `id` has none of the keywords of `kws`.
pub fn has_none(t: &TestGame, id: ObjectId, kws: &[K]) -> bool {
    kws.iter().all(|k| !t.obj_now(id).has_keyword(*k))
}

/// Activates `src`'s ability containing `text` for `p` targeting `target` (its cost
/// already payable); checks the choice offered `target` and none of `decoys`, that
/// `target` gets `d` and gains `kws` until end of turn, running `check` while it lasts.
#[allow(clippy::too_many_arguments)]
pub fn pump_target_and(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    target: ObjectId,
    decoys: &[ObjectId],
    d: (i32, i32),
    kws: &[K],
    check: fn(&mut TestGame, ObjectId),
) {
    assert!(has_none(t, target, kws), "keywords already");
    let before = t.pt(target);
    act(t, p, src, text, &[Entity::Object(target)]).expect("activating");
    offers(t, p, &[target], decoys);
    t.resolve_all();
    assert_eq!(t.pt(target), (before.0 + d.0, before.1 + d.1), "the pump");
    for k in kws {
        assert!(t.obj_now(target).has_keyword(*k), "gains {k:?}");
    }
    check(t, target);
    next_turn(t);
    assert_eq!(t.pt(target), before, "until end of turn");
    assert!(has_none(t, target, kws), "keywords until end of turn");
}

/// `pump_target_and` without an extra check.
pub fn pump_target(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    target: ObjectId,
    decoys: &[ObjectId],
    d: (i32, i32),
    kws: &[K],
) {
    pump_target_and(t, p, src, text, target, decoys, d, kws, |_, _| {});
}

/// Activates `src`'s ability containing `text` for P0 (its cost already payable) and
/// checks it gives `src` `d` and `kws` until end of turn.
pub fn pump_self(t: &mut TestGame, src: ObjectId, text: &str, d: (i32, i32), kws: &[K]) {
    pump_self_and(t, src, text, d, kws, |_, _| {});
}

/// `pump_self`, running `check` while the effect lasts.
pub fn pump_self_and(
    t: &mut TestGame,
    src: ObjectId,
    text: &str,
    d: (i32, i32),
    kws: &[K],
    check: fn(&mut TestGame, ObjectId),
) {
    assert!(has_none(t, src, kws), "keywords already");
    let before = t.pt(src);
    act(t, P0, src, text, &[]).expect("activating");
    t.resolve_all();
    assert_eq!(t.pt(src), (before.0 + d.0, before.1 + d.1), "the pump");
    for k in kws {
        assert!(t.obj_now(src).has_keyword(*k), "gains {k:?}");
    }
    check(t, src);
    next_turn(t);
    assert_eq!(t.pt(src), before, "until end of turn");
    assert!(has_none(t, src, kws), "keywords until end of turn");
}

/// Activates `src`'s ability containing `text` for `p` with `targets` (its cost already
/// payable); checks each of `affected` gets its delta and gains `kws`, and each of
/// `unaffected` gets nothing; and that it all ends with the turn.
pub fn group_effect(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    targets: &[Entity],
    kws: &[K],
    affected: &[(ObjectId, (i32, i32))],
    unaffected: &[ObjectId],
) {
    for (id, _) in affected {
        assert!(has_none(t, *id, kws), "keywords already");
    }
    let before: Vec<_> = affected.iter().map(|(id, _)| t.pt(*id)).collect();
    let before_u: Vec<_> = unaffected.iter().map(|id| t.pt(*id)).collect();
    act(t, p, src, text, targets).expect("activating");
    t.resolve_all();
    for (i, (id, d)) in affected.iter().enumerate() {
        let name = t.obj_now(*id).chars.name.clone();
        assert_eq!(
            t.pt(*id),
            (before[i].0 + d.0, before[i].1 + d.1),
            "{name} gets the pump"
        );
        assert!(has_all(t, *id, kws), "{name} gains {kws:?}");
    }
    for (i, id) in unaffected.iter().enumerate() {
        let name = t.obj_now(*id).chars.name.clone();
        assert_eq!(t.pt(*id), before_u[i], "{name} unaffected");
        assert!(has_none(t, *id, kws), "{name} gains nothing");
    }
    next_turn(t);
    for (i, (id, _)) in affected.iter().enumerate() {
        if t.on_battlefield(*id) {
            assert_eq!(t.pt(*id), before[i], "until end of turn");
            assert!(has_none(t, *id, kws), "keywords until end of turn");
        }
    }
}

/// Whether activating `src`'s ability containing `text` for `p` (with `targets`) is
/// refused; clears the answers queued for the attempt.
pub fn refused(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    targets: &[Entity],
) -> bool {
    let r = act(t, p, src, text, targets).is_err();
    t.clear_answers();
    r
}

/// P0 attacks P1 with `attackers`; stops in the declare attackers step with P0 to act.
pub fn attacking(t: &mut TestGame, attackers: &[ObjectId]) {
    let a: Vec<_> = attackers
        .iter()
        .map(|id| (*id, Entity::Player(P1)))
        .collect();
    declare(t, &a);
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve_all();
}

/// P0 attacks P1 with `attackers` and P1 blocks with `blocks` (blocker, attacker); stops
/// in the declare blockers step with P0 to act.
pub fn blocked(t: &mut TestGame, attackers: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) {
    let a: Vec<_> = attackers
        .iter()
        .map(|id| (*id, Entity::Player(P1)))
        .collect();
    declare(t, &a);
    block(t, P1, blocks);
    t.advance_to(P0, Step::DeclareBlockers);
    t.resolve_all();
}

/// P1 attacks P0 with `attackers` and P0 blocks with `blocks` (blocker, attacker); stops
/// in P1's declare blockers step with P1 to act (P0 may still activate abilities).
pub fn p0_blocks(t: &mut TestGame, attackers: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) {
    t.set_step(P1, Step::PrecombatMain);
    let a: Vec<_> = attackers
        .iter()
        .map(|id| (*id, Entity::Player(P0)))
        .collect();
    declare(t, &a);
    block(t, P0, blocks);
    t.advance_to(P1, Step::DeclareBlockers);
    t.resolve_all();
}

/// Queues `p`'s answer for X.
pub fn x_is(t: &mut TestGame, p: PlayerId, n: i64) {
    t.answer(p, DecisionKind::X, Answer::Number(n));
}

/// `p`'s energy counters.
pub fn energy(t: &TestGame, p: PlayerId) -> u32 {
    t.g.player(p).counters.get("energy").copied().unwrap_or(0)
}

/// Gives `p` `n` energy counters.
pub fn set_energy(t: &mut TestGame, p: PlayerId, n: u32) {
    t.g.players[p.idx()].counters.insert("energy".into(), n);
}

/// Gives `p` `n` poison counters.
pub fn set_poison(t: &mut TestGame, p: PlayerId, n: u32) {
    t.g.players[p.idx()].counters.insert("poison".into(), n);
}

/// Puts `n` cards (Doom Blade) into `p`'s graveyard.
pub fn fill_yard(t: &mut TestGame, p: PlayerId, n: usize) {
    for _ in 0..n {
        t.graveyard(p, "Doom Blade");
    }
}

/// Damage marked on `id` (it must still be on the battlefield).
pub fn marked(t: &TestGame, id: ObjectId) -> u32 {
    assert!(
        t.on_battlefield(id),
        "{} is still on the battlefield",
        t.obj_now(id).chars.name
    );
    t.obj_now(id).damage
}

/// Attaches the Aura `aura` (already on the battlefield) to `host`.
pub fn attach(t: &mut TestGame, aura: ObjectId, host: ObjectId) {
    t.g.attach(aura, Entity::Object(host));
    t.g.recompute();
}

/// Creates a token that's a copy of the real card `name` for `p` (not summoning sick).
pub fn token(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let def = card(name);
    let spec = mtg_engine::replacement::TokenCreate {
        chars: def.faces[0].chars.clone(),
        card: Some(def),
        tapped: false,
        attacking: None,
        copy_of: None,
        copy_exceptions: vec![],
    };
    let made = t.g.create_tokens(p, spec, 1, None);
    t.g.objects[made[0].0 as usize].summoning_sick = false;
    t.g.recompute();
    made[0]
}

/// Whether `blocker` could block `attacker` now.
pub fn can_block(t: &mut TestGame, blocker: ObjectId, attacker: ObjectId) -> bool {
    t.g.recompute();
    t.g.can_block(blocker, attacker)
}
