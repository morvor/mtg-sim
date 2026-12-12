//! Shambling Swarm (formerly hand-written; compiled by `src/oracle/patterns/results_5.rs` and `src/kw/counters_put_this_way.rs`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn the_counters_are_removed_at_the_next_end_step() {
    cr!("601.2d", "603.7");
    let mut t = TestGame::new(2);
    let swarm = t.battlefield(P0, "Shambling Swarm");
    let wurm = t.battlefield(P1, "Craw Wurm");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[Entity::Object(wurm), Entity::Object(giant)]);
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![2, 1]));
    t.g.destroy(swarm, None);
    t.resolve_all();
    assert_eq!(t.counters(wurm, "-1/-1"), 2);
    assert_eq!(t.counters(giant, "-1/-1"), 1);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.counters(wurm, "-1/-1"), 0);
    assert_eq!(t.counters(giant, "-1/-1"), 0);
    assert_eq!(t.pt(wurm), (6, 4));
}

#[test]
fn the_counters_removed_need_not_be_the_ones_it_put() {
    cr!("704.5q", "603.7");
    ruling!("Shambling Swarm", "don’t have to be the same counters");
    let mut t = TestGame::new(2);
    let swarm = t.battlefield(P0, "Shambling Swarm");
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.answer_targets(P0, &[Entity::Object(wurm)]);
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![3]));
    t.g.destroy(swarm, None);
    t.resolve_all();
    assert_eq!(t.counters(wurm, "-1/-1"), 3);
    // Three +1/+1 counters: as a state-based action they and the Swarm's three -1/-1
    // counters are removed (CR 704.5q).
    let cause = mtg_engine::event_causes::CounterPut::default();
    t.g.put_counters(Entity::Object(wurm), "+1/+1", 3, cause);
    t.settle();
    assert_eq!(t.counters(wurm, "-1/-1"), 0);
    assert_eq!(t.counters(wurm, "+1/+1"), 0);
    // Two -1/-1 counters from elsewhere: at the next end step the Swarm's ability removes
    // them, though they aren't the counters it put.
    t.g.put_counters(Entity::Object(wurm), "-1/-1", 2, cause);
    t.settle();
    assert_eq!(t.pt(wurm), (4, 2));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.counters(wurm, "-1/-1"), 0);
    assert_eq!(t.pt(wurm), (6, 4));
}
