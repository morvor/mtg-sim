//! CR 122.5 (found with the CR 702.26 phasing audit): moving a counter removes it from one
//! object and puts it onto another; if either can't be done — the second object can't have
//! counters put onto it — no counter is removed or put anywhere. "You may move a counter ..." is
//! no option then (CR 608.2d).

use mtg_engine::card::card;
use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn no_counter_moves_onto_a_creature_that_cant_have_counters_put_on_it() {
    cr!("122.5", "702.58a");
    ruling!(
        "Melira's Keepers",
        "Melira's Keepers can't have any kind of counters placed on it, not just -1/-1 counters."
    );
    for name in ["Simic Initiate", "Melira's Keepers"] {
        assert!(card(name).is_fully_supported(), "{name}");
    }
    let mut t = TestGame::new(2);
    // Graft 1: a 0/0 that enters with a +1/+1 counter, and "whenever another creature
    // enters, you may move a +1/+1 counter from this creature onto it".
    let initiate = t.enter(P0, "Simic Initiate");
    t.resolve_all();
    assert_eq!(t.counters(initiate, counters::PLUS1), 1);
    // "This creature can't have counters put on it."
    t.answer_yes(P0, true);
    let keepers = t.enter(P0, "Melira's Keepers");
    t.resolve_all();
    assert_eq!(t.counters(keepers, counters::PLUS1), 0);
    assert!(
        t.on_battlefield(initiate),
        "the Initiate keeps its counter and lives"
    );
    assert_eq!(t.counters(initiate, counters::PLUS1), 1);
}

/// How many yes/no questions have been asked.
fn questions(t: &TestGame) -> usize {
    let yes_no = |d: &Decision| matches!(d, Decision::YesNo { .. });
    t.asked().iter().filter(|(_, d)| yes_no(d)).count()
}

/// "You may move a +1/+1 counter from this creature onto target creature" (Steel Dromedary),
/// "you may move a counter from this artifact onto that creature" (Agent's Toolkit).
#[test]
fn a_counter_that_cant_be_moved_isnt_offered_to_be() {
    cr!("122.5", "608.2d");
    let combat = |kind: &str, onto: &str| {
        let mut t = TestGame::new(2);
        let d = t.battlefield(P0, "Steel Dromedary");
        t.g.add_counters(Entity::Object(d), kind, 1, None);
        let to = match onto {
            "itself" => d,
            c => t.battlefield(P0, c),
        };
        t.answer_targets(P0, &[Entity::Object(to)]);
        t.advance_to(P0, Step::BeginningOfCombat);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.answer_yes(P0, true);
        t.resolve_all();
        (questions(&t), t.counters(d, kind), t.counters(to, kind))
    };
    assert_eq!(combat(counters::PLUS1, "Grizzly Bears"), (1, 0, 1));
    assert_eq!(
        combat("charge", "Grizzly Bears"),
        (0, 1, 0),
        "none of those"
    );
    assert_eq!(combat(counters::PLUS1, "itself"), (0, 1, 1), "onto itself");
    // "This creature can't have counters put on it."
    assert_eq!(combat(counters::PLUS1, "Melira's Keepers"), (0, 1, 0));

    // Any kind of counter: there's a +1/+1 counter, a flying counter, ... on it.
    let mut t = TestGame::new(2);
    let kit = t.battlefield(P0, "Agent's Toolkit");
    t.g.add_counters(Entity::Object(kit), "flying", 1, None);
    t.answer_yes(P0, true);
    let keepers = t.enter(P0, "Melira's Keepers");
    t.resolve_all();
    assert_eq!((questions(&t), t.counters(keepers, "flying")), (0, 0));
    let a = t.enter(P0, "Grizzly Bears");
    t.resolve_all();
    assert_eq!((questions(&t), t.counters(a, "flying")), (1, 1));
    t.answer_yes(P0, true);
    let b = t.enter(P0, "Grizzly Bears");
    t.resolve_all();
    assert_eq!(
        (questions(&t), t.counters(b, "flying")),
        (1, 0),
        "none left"
    );
}
