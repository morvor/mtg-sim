//! CR 616.1c: The Mimeoplasm's "As ~ enters, you may exile two creature cards from
//! graveyards. If you do, it enters as a copy of one of those cards ..." is a replacement
//! effect that makes it enter as a copy of another object, so it's applied before the
//! effects that modify how it enters otherwise (616.1e), such as Metallic Mimic's.

use crate::r614_audit_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn the_mimeoplasm_copying_a_bear_gets_no_counter_from_a_mimic_naming_ooze() {
    cr!("616.1c", "616.1e", "616.1f", "614.12");
    ruling!(
        "Essence of the Wild",
        "first control-changing effects (such as Gather Specimens), then copy effects (such as the abilities of Essence of the Wild and Clone), then all other effects"
    );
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
