//! Readings settled or decided on Dec 25: what triggers on cards milled sees The Mindskinner's
//! effect once for each source and each opponent.

use crate::r_s01_common::{stack_library, supported, triggers_on_stack};
use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::*;

/// P0's Hill Giants deal `damage` at once, one Giant for each amount; returns how many times
/// The Wise Mothman triggers, how many targets each trigger allows and how many cards each
/// opponent milled.
fn mothman_triggers(damage: &[(PlayerId, u32)]) -> (usize, Vec<usize>, [usize; 2]) {
    let mut t = TestGame::new(3);
    t.battlefield(P0, "The Mindskinner");
    t.battlefield(P0, "The Wise Mothman");
    for p in [P1, P2] {
        stack_library(&mut t, p, &["Grizzly Bears"; 5]);
    }
    for _ in 0..12 {
        t.battlefield(P0, "Grizzly Bears");
    }
    let events = damage.iter().map(|(p, n)| {
        let giant = t.battlefield(P0, "Hill Giant");
        (giant, Entity::Player(*p), *n)
    });
    let events = events.collect::<Vec<_>>();
    t.g.deal_damage_batch(events, true);
    t.settle();
    assert_eq!([t.life(P1), t.life(P2)], [20, 20]);
    let triggers = triggers_on_stack(&t, "nonland cards are milled");
    let asked = t.asked().into_iter();
    let mut most: Vec<usize> = asked
        .filter_map(|(_, d)| match d {
            Decision::ChooseTargets { max, .. } => Some(max as usize),
            _ => None,
        })
        .collect();
    most.sort();
    let milled = [t.graveyard_size(P1), t.graveyard_size(P2)];
    (triggers, most, milled)
}

#[test]
fn the_wise_mothman_triggers_for_each_source_the_mindskinner_prevents() {
    cr!("603.2c", "615.5", "701.17a");
    interp!("prevention-of-a-sources-damage-happens-for-each");
    ruling!(
        "The Wise Mothman",
        "as long as at least one nonland card is milled, The Wise Mothman’s last ability will trigger just once"
    );
    // The Mindskinner: "If a source you control would deal damage to an opponent, prevent that
    // damage and each opponent mills that many cards." The Wise Mothman: "Whenever one or more
    // nonland cards are milled, put a +1/+1 counter on each of up to X target creatures, where
    // X is the number of nonland cards milled this way."
    supported("The Mindskinner");
    supported("The Wise Mothman");
    // One source: both opponents mill at the same time, five cards each.
    assert_eq!(mothman_triggers(&[(P1, 5)]), (1, vec![10], [5, 5]));
    // Two sources, whether they'd damage one opponent or two: two cards each, then three.
    for other in [P1, P2] {
        let got = mothman_triggers(&[(P1, 2), (other, 3)]);
        assert_eq!(got, (2, vec![4, 6], [5, 5]), "{other:?}");
    }
}
