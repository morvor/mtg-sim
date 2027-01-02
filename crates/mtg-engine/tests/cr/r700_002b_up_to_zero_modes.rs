//! CR 700.2b: "choose up to X" with X = 0 chooses no mode, and the triggered ability is
//! removed from the stack, whatever answer the player gives (the engine's fallback for an
//! invalid answer chose one mode; found by the differential harness against the clean-room
//! stack reference, nversion-stack-2).

use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn bumi_with_no_lesson_chooses_no_mode_even_when_asked_for_one() {
    cr!("700.2b", "603.3c");
    // "When Bumi enters, choose up to X, where X is the number of Lesson cards in your
    // graveyard — • Put three +1/+1 counters on Bumi. • Target player scries 3. •
    // Earthbend 3."
    let mut t = TestGame::new(2);
    // An answer naming a mode is invalid with X = 0.
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
    let bumi = t.enter(P0, "Bumi, King of Three Trials");
    t.settle();
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.counters(bumi, "+1/+1"), 0);
    // With one Lesson the same answer is valid.
    let mut t = TestGame::new(2);
    t.graveyard(P0, "Containment Breach");
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
    let bumi = t.enter(P0, "Bumi, King of Three Trials");
    t.g.flush_events();
    t.resolve_all();
    assert_eq!(t.counters(bumi, "+1/+1"), 3);
}
