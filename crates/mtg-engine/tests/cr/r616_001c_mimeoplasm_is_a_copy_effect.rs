//! CR 616.1c: The Mimeoplasm's "As ~ enters, you may exile two creature cards from
//! graveyards. If you do, it enters as a copy of one of those cards ..." is a replacement
//! effect that makes it enter as a copy of another object, so it's applied before the
//! effects that modify how it enters otherwise (616.1e), such as Metallic Mimic's, and is
//! chosen among the other copy effects, such as Essence of the Wild's. A copy effect applied
//! after it undoes the +1/+1 counters that go with it (707.9e; register
//! `enters-with-if-it-copied-lost-to-a-later-copy-effect`).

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
            // The Mimeoplasm's first: it exiles the two cards, then Essence of the Wild's
            // still applies (616.1f) and the counters for the Hill Giant's power, which went
            // with the copy effect before it, aren't put on it (707.9e).
            (essence, 0, (6, 6), true),
        ]
    );
}

/// The Mimeoplasm entering as a copy of a Clone card, with Hill Giant as the other card: the
/// Clone's ability then lets it enter as a copy of a creature on the battlefield (CR 707.5).
/// If it does, that copy effect undoes the counters of the first (CR 707.9e, as in its example
/// with Altered Ego and Clone); if not, it's a Clone with three +1/+1 counters.
#[test]
fn the_mimeoplasms_counters_are_lost_if_the_clone_it_copies_copies_something() {
    cr!("707.5", "707.9e", "616.1f");
    interp!("enters-with-if-it-copied-lost-to-a-later-copy-effect");
    supported("Clone");
    for (copies, name, counters, pt) in
        [(true, "Craw Wurm", 0, (6, 4)), (false, "Clone", 3, (3, 3))]
    {
        let mut t = TestGame::new(2);
        let wurm = t.battlefield(P1, "Craw Wurm");
        let clone = t.graveyard(P1, "Clone");
        let giant = t.graveyard(P0, "Hill Giant");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(clone), obj(giant)]);
        t.answer_choose(P0, &[obj(clone)]);
        // What the Clone's ability copies ("you may").
        let what: &[Entity] = if copies { &[obj(wurm)] } else { &[] };
        t.answer_choose(P0, what);
        let m = t.enter(P0, "The Mimeoplasm");
        t.resolve_all();
        let m = t.g.current(m);
        assert!(t.on_battlefield(m), "{name}: {}", t.dump_log());
        assert_eq!(t.obj_now(m).chars.name, name);
        assert_eq!(t.counters(m, "+1/+1"), counters, "{name}");
        assert_eq!(t.pt(m), pt, "{name}");
        assert!(t.in_exile("Clone") && t.in_exile("Hill Giant"), "{name}");
    }
}

/// The Mimeoplasm entering as a copy of another The Mimeoplasm card, with Hill Giant as the
/// other: the ability it copied lets its controller exile two more cards, and if they do, the
/// counters are those of that copy effect only (CR 707.5, 707.9e).
#[test]
fn the_mimeoplasm_copying_the_mimeoplasm_has_the_counters_of_the_last_copy_effect() {
    cr!("707.5", "707.9e", "616.1f");
    interp!("enters-with-if-it-copied-lost-to-a-later-copy-effect");
    for (again, name, counters, pt) in [
        (true, "Grizzly Bears", 6, (8, 8)),
        (false, "The Mimeoplasm", 3, (3, 3)),
    ] {
        let mut t = TestGame::new(2);
        let other = t.graveyard(P1, "The Mimeoplasm");
        let giant = t.graveyard(P0, "Hill Giant");
        let bears = t.graveyard(P0, "Grizzly Bears");
        let wurm = t.graveyard(P1, "Craw Wurm");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(other), obj(giant)]);
        t.answer_choose(P0, &[obj(other)]);
        t.answer_yes(P0, again);
        t.answer_choose(P0, &[obj(bears), obj(wurm)]);
        t.answer_choose(P0, &[obj(bears)]);
        let m = t.enter(P0, "The Mimeoplasm");
        t.resolve_all();
        let m = t.g.current(m);
        assert!(t.on_battlefield(m), "{name}: {}", t.dump_log());
        assert_eq!(t.obj_now(m).chars.name, name);
        assert_eq!(t.counters(m, "+1/+1"), counters, "{name}");
        assert_eq!(t.pt(m), pt, "{name}");
        assert!(t.in_exile("The Mimeoplasm") && t.in_exile("Hill Giant"));
        assert_eq!(
            t.in_exile("Grizzly Bears") && t.in_exile("Craw Wurm"),
            again
        );
    }
}

/// A power below 0 gives no counters (CR 107.1b): Char-Rumbler is a -1/3 card.
#[test]
fn the_mimeoplasm_has_no_counters_for_a_power_below_zero() {
    cr!("107.1b", "616.1c");
    let mut t = TestGame::new(2);
    let bears = t.graveyard(P1, "Grizzly Bears");
    let rumbler = t.graveyard(P0, "Char-Rumbler");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(bears), obj(rumbler)]);
    t.answer_choose(P0, &[obj(bears)]);
    let m = t.enter(P0, "The Mimeoplasm");
    t.resolve_all();
    let m = t.g.current(m);
    assert_eq!(t.obj_now(m).chars.name, "Grizzly Bears");
    assert_eq!(t.counters(m, "+1/+1"), 0);
    assert_eq!(t.pt(m), (2, 2));
}

/// Altered Ego ("..., except it enters with X additional +1/+1 counters on it."), the card of
/// 707.9e's example, beside The Mimeoplasm: whether the counters are in an exception or not
/// makes no difference to what Essence of the Wild leaves of them.
#[test]
fn altered_egos_counters_are_lost_to_essence_of_the_wild_too() {
    cr!("707.9e", "616.1c");
    supported("Altered Ego");
    for pick in [0, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Essence of the Wild");
        let wurm = t.battlefield(P1, "Craw Wurm");
        t.lands(P0, "Forest", 4);
        t.lands(P0, "Island", 4);
        t.answer(P0, DecisionKind::Replacement, Answer::Index(pick));
        t.answer_choose(P0, &[obj(wurm)]);
        let ego = t.hand(P0, "Altered Ego");
        let spell = t.cast(P0, ego).x(4).go();
        t.resolve_all();
        let m = t.g.current(spell);
        assert_eq!(t.obj_now(m).chars.name, "Essence of the Wild");
        assert_eq!(t.counters(m, "+1/+1"), 0, "{pick}");
    }
}
