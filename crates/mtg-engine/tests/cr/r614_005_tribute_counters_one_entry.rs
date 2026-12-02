//! CR 614.5, 122.6, 122.6a: the +1/+1 counters a creature enters with are put on it in its
//! one entering event, whoever puts them: the opponent paying tribute (702.104a) and its
//! controller ("enters with" effects). Hardened Scales ("that many plus one") gets one
//! opportunity to modify it, so it adds one counter in all, not one per player.

use crate::r614_audit_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn hardened_scales_adds_one_counter_to_tribute_and_master_biomancers_counters() {
    cr!("614.5", "122.6", "122.6a", "702.104a");
    interp!("entering-counters-one-event");
    interp!("entering-counter-modifiers-after-enters-with");
    ruling!(
        "Hardened Scales",
        "If a creature you control would enter the battlefield with a number of +1/+1 counters on it, it enters with that many plus one instead."
    );
    supported("Hardened Scales");
    supported("Master Biomancer");
    supported("Fanatic of Xenagos");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Hardened Scales");
    t.battlefield(P0, "Master Biomancer");
    // P1 pays tribute 1: P1 puts one counter, Master Biomancer's effect two (its power).
    t.answer_yes(P1, true);
    let f = cast_resolve(&mut t, P0, "Fanatic of Xenagos", &[]);
    let f = t.g.current(f);
    assert_eq!(t.counters(f, "+1/+1"), 4, "{}", t.dump_log());
}

#[test]
fn hardened_scales_adds_one_counter_to_tribute_alone() {
    cr!("614.5", "702.104a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Hardened Scales");
    t.answer_yes(P1, true);
    let f = cast_resolve(&mut t, P0, "Fanatic of Xenagos", &[]);
    let f = t.g.current(f);
    assert_eq!(t.counters(f, "+1/+1"), 2, "{}", t.dump_log());
}
