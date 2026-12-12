//! The differential harnesses' recorders (`settle_export`, work item harness-robustness-1):
//! a panic caught while a settle loop is recorded leaves no record open on the thread.

use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::{Game, PlayerId};
use std::sync::{Arc, Mutex};

/// An agent whose every decision panics (a bug of an agent or of the engine mid-check).
struct Panics;

impl Agent for Panics {
    fn decide(&mut self, _: &Game, _: PlayerId, _: &Decision) -> Answer {
        panic!("a decision asked mid-check panics");
    }
}

#[test]
fn a_panic_caught_mid_check_leaves_no_settle_record_open() {
    use mtg_engine::settle_export;
    let records: Arc<Mutex<Vec<serde_json::Value>>> = Arc::default();
    let sink = records.clone();
    settle_export::set_sink(Some(Box::new(move |r| sink.lock().unwrap().push(r))));
    let mut t = TestGame::new(2);
    // Two legendary permanents with the same name: the legend rule asks their controller
    // which to keep, during the check of state-based actions.
    t.battlefield(P0, "Isamaru, Hound of Konda");
    t.battlefield(P0, "Isamaru, Hound of Konda");
    t.g.set_agents(vec![Box::new(Panics), Box::new(Panics)]);
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| t.g.settle()));
    assert!(caught.is_err(), "the decision mid-check panicked");
    assert!(
        !settle_export::is_recording(),
        "the record of the settle that panicked is still open on the thread"
    );
    drop(t);
    // The next settle on this thread is recorded on its own.
    records.lock().unwrap().clear();
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.destroy(bears, None);
    t.settle();
    assert!(!settle_export::is_recording());
    settle_export::set_sink(None);
    let got = records.lock().unwrap();
    assert!(!got.is_empty());
    for r in got.iter() {
        // A record of its own: the state triggers found as the loop started (CR 603.8),
        // then its first top.
        assert_eq!(r["steps"][0]["at"], "state_triggers", "{r}");
        assert_eq!(r["steps"][0]["start"], true, "{r}");
        assert_eq!(r["steps"][1]["at"], "top", "{r}");
    }
}
