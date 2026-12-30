//! Helpers for the `vg6b_*` structure-coverage tests (item `verified-gap-6`): triggered
//! abilities that put or remove counters other than +1/+1 counters, and that draw cards.

#![allow(dead_code)]

pub use super::vg4a_common::{fork, last_modes, modes, modes_asked};
pub use super::vg4b_common::{die_rolls, mutate, only, only_of, roll, saddle, treasures};
pub use super::vg4f_common::{choices, one_at, quiet};
pub use super::vg6_common::*;

use mtg_engine::object::StackKind;

/// Each player's life total and number of cards in hand, library and graveyard.
pub fn have_now(t: &TestGame) -> Vec<[i32; 4]> {
    let zones = |p: &mtg_engine::game::Player| [p.hand.len(), p.library.len(), p.graveyard.len()];
    let one = |p: &mtg_engine::game::Player| {
        let [h, l, g] = zones(p).map(|n| n as i32);
        [p.life, h, l, g]
    };
    t.g.players.iter().map(one).collect()
}

/// How each player's life total, hand, library and graveyard have changed since `old`.
pub fn change(t: &TestGame, old: &[[i32; 4]]) -> Vec<[i32; 4]> {
    let now = have_now(t);
    let diff = |(a, b): (&[i32; 4], &[i32; 4])| [0, 1, 2, 3].map(|i| a[i] - b[i]);
    now.iter().zip(old).map(diff).collect()
}

/// The `kind` counters on each of `ids`.
pub fn cs<const N: usize>(t: &TestGame, kind: &str, ids: [ObjectId; N]) -> [u32; N] {
    ids.map(|i| t.counters(i, kind))
}

/// Puts `n` more `kind` counters on `id` (setup); what that triggers waits.
pub fn put(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.add_counters(obj(id), kind, n, None);
    t.g.recompute();
}

/// Gives player `p` `n` more `kind` counters (setup).
pub fn put_on_player(t: &mut TestGame, p: PlayerId, kind: &str, n: u32) {
    t.g.add_counters(pl(p), kind, n, None);
}

/// Asserts that no player was asked a yes/no question.
#[track_caller]
pub fn unasked(t: &TestGame) {
    assert_eq!(super::vg4b_common::yn(t), 0, "nobody is asked");
}

/// How many triggered abilities of `src` are on the stack.
pub fn on_stack_from(t: &TestGame, src: ObjectId) -> usize {
    let theirs = |id: &&ObjectId| {
        let info = t.g.obj(**id).stack.as_ref();
        matches!(info.map(|s| &s.kind), Some(StackKind::Triggered { source, .. }) if *source == src)
    };
    t.g.stack.iter().filter(theirs).count()
}

/// `p` discards `id`; exactly `n` abilities trigger and resolve.
pub fn discards_n(t: &mut TestGame, p: PlayerId, ids: &[ObjectId], n: usize) {
    let v: Vec<_> = ids.iter().map(|i| (p, *i)).collect();
    t.g.discard_together(&v, None);
    stacked(t, n, &format!("{p:?} discarded {}", ids.len()));
    t.resolve_all();
}

/// Everything that is asked, for a failing case's message.
pub fn log(t: &TestGame) -> String {
    let asked = t.offered().into_iter();
    let choices = asked.filter(|(_, d)| !matches!(d, Decision::Priority { .. }));
    let v: Vec<String> = choices.map(|x| format!("{x:?}")).collect();
    v.join("\n")
}

/// The last "choose a number": who was asked, the least and the most.
pub fn number_asked(t: &TestGame) -> (PlayerId, i64, i64) {
    let asked = t.asked().into_iter().rev();
    let mut n = asked.filter_map(|(p, d)| match d {
        Decision::ChooseNumber { min, max, .. } => Some((p, min, max)),
        _ => None,
    });
    n.next().expect("no number was asked")
}

/// Combat ends, and it's the first main phase of the same turn again with `id` untapped: it
/// can attack once more this turn.
pub fn again(t: &mut TestGame, id: ObjectId) {
    end_combat(t);
    untap(t, id);
    let ap = t.g.turn.active;
    jump(t, ap);
}

/// It's P1's main phase (a jump) for what `f` does, then P0's again: "you" isn't the active
/// player.
pub fn their_turn(t: &mut TestGame, f: impl Fn(&mut TestGame)) {
    jump(t, P1);
    f(t);
    jump(t, P0);
}

/// `src` deals 1 combat damage to P0, its controller (redirected, say), in P1's turn: "a
/// player" is you too. Exactly `n` abilities trigger; they stay on the stack.
pub fn hits_you(t: &mut TestGame, src: ObjectId, n: usize) {
    jump(t, P1);
    t.g.deal_damage(src, pl(P0), 1, true);
    stacked(t, n, "combat damage was dealt to its controller");
}

/// The player who made the last choice (a yes/no question, or a choice among objects).
pub fn last_asked(t: &TestGame) -> PlayerId {
    let choice = |d: &Decision| {
        matches!(
            d,
            Decision::YesNo { .. }
                | Decision::ChooseEntities { .. }
                | Decision::ChooseOption { .. }
        )
    };
    let v = t.offered();
    v.iter().rev().find(|(_, d)| choice(d)).expect("a choice").0
}
