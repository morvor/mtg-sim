//! CR 616.1c: The Mimeoplasm's "As ~ enters, you may exile two creature cards from
//! graveyards. If you do, it enters as a copy of one of those cards ..." is a replacement
//! effect that makes it enter as a copy of another object, so it's applied before the
//! effects that modify how it enters otherwise (616.1e), such as Metallic Mimic's, and is
//! chosen among the other copy effects, such as Essence of the Wild's.

use crate::r614_audit_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn the_mimeoplasm_copying_a_bear_gets_no_counter_from_a_mimic_naming_ooze() {
    cr!("616.1c", "616.1e", "616.1f", "614.12");
    ruling!(
        "Metallic Mimic",
        "It won't get a +1/+1 counter if it enters the battlefield as a copy of a non-Shapeshifter"
    );
    supported("Metallic Mimic");
    let mut t = TestGame::new(2);
    // Metallic Mimic naming Ooze (The Mimeoplasm is an Ooze).
    let ooze = mtg_engine::types::subtype_lists()
        .creature
        .iter()
        .position(|x| x == "Ooze")
        .expect("Ooze");
    t.answer(P0, DecisionKind::Option, Answer::Index(ooze));
    let mimic = t.enter(P0, "Metallic Mimic");
    t.settle();
    assert!(t.obj_now(mimic).chars.has_subtype("Ooze"));
    let bears = t.graveyard(P1, "Grizzly Bears");
    let giant = t.graveyard(P0, "Hill Giant");
    // Were P0 asked to order the effects, the Mimic's first would give an Ooze its counter.
    t.answer(P0, DecisionKind::Replacement, Answer::Index(1));
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(bears), obj(giant)]);
    t.answer_choose(P0, &[obj(bears)]);
    let m = t.enter(P0, "The Mimeoplasm");
    t.resolve_all();
    let m = t.g.current(m);
    assert_eq!(t.obj_now(m).chars.name, "Grizzly Bears", "{}", t.dump_log());
    // The copy effect is applied first: it's a Bear, so the Mimic's effect doesn't apply.
    assert!(
        replacement_choices(&t).is_empty(),
        "{:?}",
        replacement_choices(&t)
    );
    assert_eq!(t.counters(m, "+1/+1"), 3);
    assert_eq!(t.pt(m), (5, 5));
}

/// The Mimeoplasm entering under Essence of the Wild ("Creatures you control enter as a
/// copy of this creature."), with Grizzly Bears and Hill Giant in graveyards; P0 answers
/// `pick` to the choice between the two copy effects and, if The Mimeoplasm's applies,
/// exiles both cards and copies the Bears. Returns (name, +1/+1 counters, power and
/// toughness, whether the two cards were exiled) and the options P0 was offered.
fn the_mimeoplasm_under_essence_of_the_wild(
    pick: usize,
) -> (
    (String, u32, (i32, i32), bool),
    Vec<(PlayerId, Vec<String>)>,
) {
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Essence of the Wild");
    let bears = t.graveyard(P1, "Grizzly Bears");
    let giant = t.graveyard(P0, "Hill Giant");
    t.answer(P0, DecisionKind::Replacement, Answer::Index(pick));
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(bears), obj(giant)]);
    t.answer_choose(P0, &[obj(bears)]);
    let m = t.enter(P0, "The Mimeoplasm");
    t.resolve_all();
    let m = t.g.current(m);
    let exiled = t.in_exile("Grizzly Bears") && t.in_exile("Hill Giant");
    let outcome = (
        t.obj_now(m).chars.name.to_string(),
        t.counters(m, "+1/+1"),
        t.pt(m),
        exiled,
    );
    (outcome, replacement_choices(&t))
}

#[test]
fn the_mimeoplasm_and_essence_of_the_wild_are_copy_effects_applied_in_either_order() {
    cr!("616.1c", "616.1f", "707.9e");
    interp!("enters-with-if-it-copied-lost-to-a-later-copy-effect");
    ruling!(
        "Essence of the Wild",
        "first control-changing effects (such as Gather Specimens), then copy effects (such as the abilities of Essence of the Wild and Clone), then all other effects"
    );
    ruling!(
        "Essence of the Wild",
        "If a creature such as Clone is entering under your control, there will be two copy effects to apply: the creature's own and Essence of the Wild's. No matter what order these effects are applied, the creature will be a copy of Essence of the Wild when it enters."
    );
    supported("Essence of the Wild");
    let mut outcomes = Vec::new();
    for pick in [0, 1] {
        let (outcome, asked) = the_mimeoplasm_under_essence_of_the_wild(pick);
        // Both copy effects are offered together (CR 616.1c).
        assert_eq!(asked.len(), 1, "{asked:?}");
        assert_eq!(asked[0].1.len(), 2, "{asked:?}");
        assert!(asked[0].1.iter().any(|o| o.contains("Essence of the Wild")));
        assert!(asked[0].1.iter().any(|o| o.contains("The Mimeoplasm")));
        outcomes.push(outcome);
    }
    outcomes.sort();
    let essence = "Essence of the Wild".to_string();
    assert_eq!(
        outcomes,
        vec![
            // Essence of the Wild's first: an Essence, without The Mimeoplasm's ability.
            (essence.clone(), 0, (6, 6), false),
            // The Mimeoplasm's first: it exiles the two cards, then Essence of the Wild's still
            // applies (616.1f). The counters equal to the Hill Giant's power went with the
            // copy effect that no longer has it enter as the Bears (707.9e).
            (essence, 0, (6, 6), true),
        ]
    );
}

/// The Mimeoplasm copies another, whose ability it then has: only the counters of the last
/// copy effect are put on it.
#[test]
fn the_mimeoplasm_copying_another_gets_the_counters_of_its_last_copy_only() {
    cr!("707.9e", "614.12", "616.1f");
    interp!("enters-with-if-it-copied-lost-to-a-later-copy-effect");
    let mut t = TestGame::new(2);
    let ooze = t.graveyard(P0, "The Mimeoplasm");
    let giant = t.graveyard(P0, "Hill Giant");
    let bears = t.graveyard(P1, "Grizzly Bears");
    let angel = t.graveyard(P1, "Serra Angel");
    for (copied, other) in [(ooze, angel), (giant, bears)] {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(copied), obj(other)]);
        t.answer_choose(P0, &[obj(copied)]);
    }
    let m = t.enter(P0, "The Mimeoplasm");
    t.resolve_all();
    let m = t.g.current(m);
    assert_eq!(t.obj_now(m).chars.name, "Hill Giant", "{}", t.dump_log());
    assert_eq!(t.counters(m, "+1/+1"), 2);
    assert_eq!(t.pt(m), (5, 5));
}
