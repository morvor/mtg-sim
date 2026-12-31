//! CR 608.2e, 608.2f: players instructed to mill at the same time put their cards into their
//! graveyards at once, as one event.

use crate::r614_audit_common::{cast_resolve, supported};
use mtg_engine::replace_log::{capture, EvSnap};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::collections::BTreeMap;

/// How many cards were milled in each simultaneous zone change, in order.
fn milled_at_once(run: impl FnOnce()) -> Vec<usize> {
    let (_, records) = capture("mill", run);
    let mut batches: BTreeMap<u64, usize> = BTreeMap::new();
    for r in &records {
        if matches!(&r.event, EvSnap::Move { cause, .. } if cause == "Mill") {
            *batches.entry(r.batch.expect("a batch")).or_default() += 1;
        }
    }
    batches.into_values().collect()
}

/// A game of three players, each with ten more cards in their library and one in hand. (With Rest
/// in Peace, which exiles the cards milled: only what an effect could apply to is logged.)
fn game() -> TestGame {
    let mut t = TestGame::new(3);
    for p in [P0, P1, P2] {
        for _ in 0..10 {
            t.library_top(p, "Forest");
        }
        t.hand(p, "Forest");
    }
    t.battlefield(P0, "Rest in Peace");
    t.set_step(P0, Step::PrecombatMain);
    t
}

#[test]
fn each_opponent_mills_at_the_same_time() {
    cr!("608.2f", "701.17a");
    // Vicious Rumors: "Vicious Rumors deals 1 damage to each opponent. Each opponent discards a
    // card, then mills a card. You gain 1 life." Fractured Sanity: "Each opponent mills fourteen
    // cards."
    for (name, each) in [("Vicious Rumors", 1), ("Fractured Sanity", 14)] {
        supported(name);
        let at_once = milled_at_once(|| {
            let mut t = game();
            cast_resolve(&mut t, P0, name, &[]);
        });
        assert_eq!(at_once, [2 * each], "{name}");
    }
}

#[test]
fn effects_on_how_many_each_mills_are_applied_before_any_does() {
    cr!("608.2f", "614.1a", "614.6", "701.17a");
    // The Water Crystal: "If an opponent would mill one or more cards, they mill that many
    // cards plus four instead."
    supported("The Water Crystal");
    let at_once = milled_at_once(|| {
        let mut t = game();
        t.battlefield(P0, "The Water Crystal");
        cast_resolve(&mut t, P0, "Vicious Rumors", &[]);
        assert_eq!([t.life(P1), t.life(P2)], [19, 19]);
    });
    assert_eq!(at_once, [10]);
}

#[test]
fn millings_of_two_triggers_are_events_of_their_own() {
    cr!("608.2f", "701.17a");
    // Mindcrank: "Whenever an opponent loses life, that player mills that many cards." Each
    // trigger is a milling of its own.
    supported("Mindcrank");
    let at_once = milled_at_once(|| {
        let mut t = game();
        t.battlefield(P0, "Mindcrank");
        cast_resolve(&mut t, P0, "Vicious Rumors", &[]);
        t.resolve_all();
    });
    assert_eq!(at_once, [2, 1, 1]);
}
