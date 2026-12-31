//! A state trigger is the same ability with other words (CR 603.8, 612): it doesn't trigger again
//! while it's on the stack.

use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn a_text_change_doesnt_make_a_waiting_state_trigger_trigger_again() {
    cr!("603.8", "612.1");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Dandân");
    t.settle();
    assert_eq!(t.stack_len(), 1);
    let fish = t.named_on_battlefield("Dandân")[0];
    t.lands(P1, "Island", 1);
    let hack = t.hand(P1, "Magical Hack");
    t.answer(P1, DecisionKind::Option, Answer::Index(1));
    t.answer(P1, DecisionKind::Option, Answer::Index(2));
    t.cast(P1, hack).target(fish).go();
    t.resolve();
    let text =
        t.g.obj(fish)
            .chars
            .abilities
            .iter()
            .map(|a| a.text.to_string());
    assert!(
        text.clone()
            .any(|t| t.contains("no Mountains") || t.contains("no Swamps")),
        "{:?}",
        text.collect::<Vec<_>>()
    );
    t.settle();
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
}
