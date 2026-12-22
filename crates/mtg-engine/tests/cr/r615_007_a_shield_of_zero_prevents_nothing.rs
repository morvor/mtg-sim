//! CR 615.7: "Once the shield has been reduced to 0, any remaining damage is dealt
//! normally." A prevention shield of 0 (Panacea's "Prevent the next X damage that would be
//! dealt to any target this turn." activated with X = 0) prevents nothing, so it isn't one
//! of the effects the affected permanent's controller chooses between (CR 616.1, 616.1e).
//! Found by nversion-replacement-4's review in the comparison with the clean-room reference
//! (corpus-biased random decks: Panacea shields of 7 and 0 on a Thing in the Ice, between
//! which the engine asked its controller to choose).

use crate::r614_audit_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

/// A Panacea of P0's ("{X}{X}, {T}: Prevent the next X damage that would be dealt to any
/// target this turn.") activated with X = `x` on `target`.
fn panacea(t: &mut TestGame, x: usize, target: ObjectId) {
    supported("Panacea");
    let panacea = t.battlefield(P0, "Panacea");
    t.lands(P0, "Wastes", 2 * x);
    t.answer(P0, DecisionKind::X, Answer::Number(x as i64));
    t.activate(P0, panacea, 0, &[Entity::Object(target)])
        .expect("Panacea's ability");
    t.resolve_all();
}

#[test]
fn a_shield_of_zero_isnt_among_the_effects_chosen_between() {
    cr!("615.7", "616.1", "616.1e");
    interp!("questions-only-for-a-choice");
    // Shields of 0 and 2 on P0's Grizzly Bears; 3 damage: the shield of 2 prevents 2 of it,
    // and P0 isn't asked to choose between the two (the shield of 0 doesn't apply).
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    panacea(&mut t, 0, bears);
    panacea(&mut t, 2, bears);
    let giant = t.battlefield(P1, "Hill Giant");
    t.g.deal_damage(giant, Entity::Object(bears), 3, false);
    t.settle();
    assert!(
        replacement_choices(&t).is_empty(),
        "{:?}",
        replacement_choices(&t)
    );
    assert_eq!(damage_on(&t, bears), 1);
    // The shield of 0 alone: all of the damage is dealt.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    panacea(&mut t, 0, bears);
    let giant = t.battlefield(P1, "Hill Giant");
    t.g.deal_damage(giant, Entity::Object(bears), 1, false);
    t.settle();
    assert_eq!(damage_on(&t, bears), 1);
}
