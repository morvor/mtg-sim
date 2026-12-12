//! "You may choose two" (Shadrix Silverquill, the only card printing an optional number of
//! modes) answered with the default: the first available modes, two of them, or none when
//! two can't be chosen (CR 700.2b; `default-first-listed-choice`, `default-yes-no`).

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn inklings(t: &TestGame, p: PlayerId) -> usize {
    t.g.permanents()
        .filter(|o| o.controller == p && o.is_token() && o.chars.has_subtype("Inkling"))
        .count()
}

/// Shadrix's trigger at P0's beginning of combat, its modes and targets answered with the
/// default; whether the modes were asked for.
fn combat_by_default(t: &mut TestGame) -> bool {
    t.battlefield(P0, "Shadrix Silverquill");
    t.answer(P0, DecisionKind::Modes, Answer::Default);
    t.answer(P0, DecisionKind::Targets, Answer::Default);
    t.answer(P0, DecisionKind::Targets, Answer::Default);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.settle();
    t.asked()
        .iter()
        .any(|(_, d)| matches!(d, Decision::ChooseModes { .. }))
}

#[test]
fn by_default_shadrix_silverquill_chooses_its_first_two_modes() {
    cr!("700.2b", "603.3c");
    interp!("default-first-listed-choice");
    interp!("default-yes-no");
    ruling!(
        "Shadrix Silverquill",
        "You may choose exactly zero modes or two modes. You can't choose only one mode."
    );
    // Two players, each a legal target: the default takes the first two modes, the first
    // with the first legal target (P0, who creates an Inkling), the second with a
    // different player (P1, who draws a card and loses 1 life).
    let mut t = TestGame::new(2);
    t.library_top(P1, "Island");
    let hand = t.hand_size(P1);
    assert!(combat_by_default(&mut t));
    assert_eq!(
        t.stack_len(),
        1,
        "the trigger is on the stack with two modes"
    );
    let top = *t.g.stack.last().unwrap();
    let modes: Vec<Option<usize>> = t
        .obj(top)
        .stack
        .as_ref()
        .unwrap()
        .chosen
        .iter()
        .map(|cm| cm.mode)
        .collect();
    assert_eq!(modes, vec![Some(0), Some(1)]);
    t.resolve_all();
    assert_eq!(inklings(&t, P0), 1);
    assert_eq!(t.hand_size(P1), hand + 1);
    assert_eq!(t.life(P1), 19);
    assert_eq!(t.life(P0), 20);
}

#[test]
fn by_default_shadrix_silverquill_chooses_no_mode_when_two_cant_be_chosen() {
    cr!("700.2b", "603.3c", "702.11c");
    interp!("default-first-listed-choice");
    ruling!(
        "Shadrix Silverquill",
        "You may choose exactly zero modes or two modes. You can't choose only one mode."
    );
    // P1 has hexproof (Leyline of Sanctity): only P0 can be targeted, and each mode must
    // target a different player, so only one mode could be chosen: no mode is, and the
    // ability is removed from the stack.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Leyline of Sanctity");
    t.library_top(P1, "Island");
    let hand = t.hand_size(P1);
    assert!(combat_by_default(&mut t), "the trigger asked for its modes");
    assert_eq!(t.stack_len(), 0);
    t.resolve_all();
    assert_eq!(inklings(&t, P0), 0);
    assert_eq!(t.hand_size(P1), hand);
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.life(P1), 20);
}
