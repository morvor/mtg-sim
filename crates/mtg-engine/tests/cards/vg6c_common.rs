//! Helpers for the `vg6c_*` structure-coverage tests (item `verified-gap-6`): triggered
//! abilities that gain or lose life, and that search a library.

#![allow(dead_code)]

pub use super::vg4a_common::{fork, last_modes, made, made1, modes, only_asked};
pub use super::vg4b_common::die_rolls;
pub use super::vg6_common::*;

/// The main phase of P0's turn in a three-player game.
pub fn three() -> TestGame {
    TestGame::new(3)
}

/// Every player's life total, in turn order, is what `want` says.
#[track_caller]
pub fn life_is(t: &TestGame, want: &[i32]) {
    assert_eq!(lives(t), want, "life totals");
}

/// Nobody was asked a yes/no question: what happened isn't optional.
#[track_caller]
pub fn unasked(t: &TestGame) {
    let q: Vec<_> = t
        .asked()
        .into_iter()
        .filter(|(_, d)| matches!(d, Decision::YesNo { .. }))
        .collect();
    assert!(q.is_empty(), "there's no \"may\": {q:?}");
}

/// Exactly `n` yes/no questions were asked, all of `p`.
#[track_caller]
pub fn only_may(t: &TestGame, p: PlayerId, n: usize) {
    let all = t.g.players.len() as u8;
    let asked: Vec<usize> = (0..all).map(|q| asked_yes(t, PlayerId(q))).collect();
    let want: Vec<usize> = (0..all).map(|q| if q == p.0 { n } else { 0 }).collect();
    assert_eq!(asked, want, "who was asked \"you may ...\"");
}

/// P0's last target choice was of exactly one target and offered exactly these players.
#[track_caller]
pub fn only_players(t: &TestGame, ps: &[PlayerId]) {
    assert_eq!(bounds(t), (1, 1), "how many targets");
    let c = target_choices(t, P0).pop().expect("no target was chosen");
    let want: Vec<Entity> = ps.iter().map(|p| pl(*p)).collect();
    assert!(exactly(&c, &want), "offered {c:?}, not {want:?}");
}

/// Queues P0's choice of the player `p` as the target.
pub fn aim_at(t: &mut TestGame, p: PlayerId) {
    t.answer_targets(P0, &[pl(p)]);
}

/// `p`'s hand becomes exactly `n` Islands (setup).
pub fn hand_of(t: &mut TestGame, p: PlayerId, n: usize) {
    for c in hand_ids(t, p) {
        t.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
    }
    for _ in 0..n {
        t.hand(p, "Island");
    }
    assert_eq!(t.hand_size(p), n);
}

/// In `step` of `p`'s turn exactly `n` abilities trigger; they resolve.
#[track_caller]
pub fn step_n(t: &mut TestGame, p: PlayerId, step: Step, n: usize) {
    trigger_at(t, p, step, n);
    t.resolve_all();
}

/// The last mode choice was "choose one" of the two modes, both of them possible.
#[track_caller]
pub fn one_of_two(t: &TestGame) {
    assert_eq!(last_modes(t), (vec![0, 1], 1, 1), "choose one");
}

/// How many of `p`'s lands named `name` are tapped.
pub fn tapped_named(t: &TestGame, p: PlayerId, name: &str) -> usize {
    count_named(t, p, name) - untapped(t, p, name)
}

/// P0 casts `card` from their hand (the mana must be there), aiming what triggers as queued;
/// exactly `n` abilities trigger. The spell and the abilities stay on the stack.
pub fn cast_it(t: &mut TestGame, card: ObjectId, n: usize) {
    cast_card_as(t, P0, card, CastMethod::Normal, &[], n);
}

/// P0 plays a new `name` as their land for the turn; exactly `n` abilities trigger and
/// resolve.
#[track_caller]
pub fn plays_n(t: &mut TestGame, name: &str, n: usize) -> ObjectId {
    let c = t.hand(P0, name);
    t.play_land(P0, c).expect("a land for the turn");
    stacked(t, n, &format!("P0 played {name}"));
    t.resolve_all();
    t.g.current(c)
}

/// How many of these lands of anyone's are tapped.
pub fn tapped_of(t: &TestGame, ids: &[ObjectId]) -> usize {
    ids.iter().filter(|i| tapped(t, **i)).count()
}

/// `p` casts a new `name` at `targets` in their own main phase (a jump); exactly `n` abilities
/// trigger. Nothing resolves.
#[track_caller]
pub fn casts_on_turn(
    t: &mut TestGame,
    p: PlayerId,
    name: &str,
    targets: &[Entity],
    n: usize,
) -> ObjectId {
    jump(t, p);
    cast_n(t, p, name, targets, n)
}

/// "You may pay ... If you do, ..." of an ability of P0's that has just triggered (it's on top
/// of the stack): it resolves with P0 answering `yes`, tapping `cost` of the untapped `lands`
/// and nothing else.
#[track_caller]
pub fn may_pay(t: &mut TestGame, yes: bool, lands: &[ObjectId], cost: usize) {
    t.answer_yes(P0, yes);
    let all = |t: &TestGame| t.g.permanents().filter(|o| o.tapped).count();
    let before = (tapped_of(t, lands), all(t));
    t.resolve();
    let paid = if yes { cost } else { 0 };
    let after = (tapped_of(t, lands), all(t));
    assert_eq!(after, (before.0 + paid, before.1 + paid), "what was paid");
}

/// A new `name` enters under P0's control and exactly `n` abilities trigger and resolve; then,
/// with it there, other creatures enter and nothing triggers: "when this enters".
#[track_caller]
pub fn self_enters(t: &mut TestGame, name: &str, n: usize) -> ObjectId {
    let c = enters(t, P0, name, n);
    only_itself(t);
    c
}

/// Other creatures enter under P0's control, a colorless artifact and a white one, and nothing
/// triggers; they're exiled again.
#[track_caller]
pub fn only_itself(t: &mut TestGame) {
    for other in ["Memnite", "Savannah Lions"] {
        let m = enters(t, P0, other, 0);
        vanish(t, m);
    }
}

/// The life each player gained and lost this turn.
pub fn life_moved(t: &TestGame) -> Vec<(u32, u32)> {
    let h = &t.g.history;
    let of = |m: &std::collections::BTreeMap<PlayerId, u32>, p| m.get(&p).copied().unwrap_or(0);
    (0..t.g.players.len() as u8)
        .map(PlayerId)
        .map(|p| (of(&h.life_gained, p), of(&h.life_lost, p)))
        .collect()
}
