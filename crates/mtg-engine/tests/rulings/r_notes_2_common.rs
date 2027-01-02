//! Shared helpers for the release-note item rulings-notes-2 (`r_notes_2_*.rs`): notes on
//! Marvel Super Heroes cards that Scryfall's rulings lack. (The helpers of earlier batches
//! are used too.)

#![allow(dead_code)]

use crate::r_s25_common::abilities_from;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::*;

/// Queues `p`'s answer to "Choose odd or even."
pub fn choose_parity(t: &mut TestGame, p: PlayerId, odd: bool) {
    t.answer(p, DecisionKind::Option, Answer::Index(usize::from(!odd)));
}

/// `source` deals `n` damage (not combat damage) to `to`; nothing has triggered yet.
pub fn hurt(t: &mut TestGame, source: ObjectId, to: Entity, n: i32) {
    let source = t.g.current(source);
    t.g.deal_damage(source, to, n as _, false);
    t.g.flush_events();
}

/// The abilities on the stack whose source is `source`: the object it is now (after the
/// zone changes since) or the one given.
pub fn abilities_of(t: &TestGame, source: ObjectId) -> Vec<ObjectId> {
    let mut v = abilities_from(t, source);
    let now = t.g.current(source);
    if now != source {
        v.extend(abilities_from(t, now));
    }
    v
}

/// Goes on to `step` of `p`'s next turn (not this one).
pub fn next_turn(t: &mut TestGame, p: PlayerId, step: Step) {
    let turn = t.g.turn.number;
    let ok = t.g.run_until(10_000, |g| {
        g.turn.number > turn
            && g.turn.active == p
            && g.turn.step == step
            && g.turn.stage == Stage::Priority
            && g.turn.priority == Some(p)
    });
    assert!(ok, "did not reach {step:?} of {p}'s next turn");
}
