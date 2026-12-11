//! CR 603.2, 603.3b, 603.3d: an ability that triggers on another ability triggering
//! (Historian's Boon's "Whenever the final chapter ability of a Saga you control triggers",
//! Firebender Ascension's "Whenever a creature you control attacking causes a triggered
//! ability of that creature to trigger") triggers when that ability triggers, and goes on
//! the stack in the second part of 603.3b's process. It triggered even if the ability it
//! saw is then removed from the stack for lack of a legal target (603.3d): its trigger
//! event happened. Found by the review of nversion-settle-2 (the engine made these
//! abilities trigger only once the other ability was on the stack with its targets).

use crate::r603_audit_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn historians_boon_triggers_on_a_final_chapter_ability_removed_for_lack_of_a_target() {
    cr!("603.2", "603.3b", "603.3d", "715.2e", "715.4");
    // The chapter ability triggers as the lore counter is put on, before it's put on the
    // stack (and found to have no legal target).
    ruling!(
        "The Eldest Reborn",
        "A chapter ability is a triggered ability that triggers when a lore counter that is put on the Saga causes the number of lore counters on the Saga to become equal to or greater than the ability's chapter number."
    );
    ruling!(
        "The Eldest Reborn",
        "the Saga's controller sacrifices it as soon as its chapter ability has left the stack"
    );
    supported("Historian's Boon");
    supported("The Eldest Reborn");
    for graveyard_creature in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Historian's Boon");
        // The Eldest Reborn — III: "Put target creature or planeswalker card from a
        // graveyard onto the battlefield under your control."
        let saga = t.battlefield(P0, "The Eldest Reborn");
        t.g.obj_mut(saga).counters.insert("lore".into(), 2);
        if graveyard_creature {
            t.graveyard(P1, "Grizzly Bears");
        }
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::PrecombatMain);
        t.settle();
        // With no creature or planeswalker card in a graveyard, the chapter ability is
        // removed as it would be put on the stack (603.3d); it triggered all the same, so
        // Historian's Boon's ability did too.
        assert_eq!(
            triggers_of(&t, "The Eldest Reborn"),
            usize::from(graveyard_creature),
            "a creature card in a graveyard: {graveyard_creature}"
        );
        assert_eq!(
            triggers_of(&t, "Historian's Boon"),
            1,
            "a creature card in a graveyard: {graveyard_creature}: {}",
            t.dump_log()
        );
        t.resolve_all();
        assert_eq!(tokens_named(&t, P0, "Angel"), 1, "{graveyard_creature}");
        let angel = t.named_on_battlefield("Angel Token")[0];
        assert_eq!(t.pt(angel), (4, 4));
        // The Saga's final chapter ability has left the stack either way: it's sacrificed
        // (714.4).
        assert!(
            t.in_graveyard(P0, "The Eldest Reborn"),
            "{graveyard_creature}"
        );
        assert_eq!(
            t.named_on_battlefield("Grizzly Bears").len(),
            usize::from(graveyard_creature)
        );
    }
}

#[test]
fn firebender_ascension_counts_an_attack_trigger_removed_for_lack_of_a_target() {
    cr!("603.2", "603.3b", "603.3d");
    supported("Firebender Ascension");
    supported("Fiend Binder");
    for defender_has_creature in [false, true] {
        let mut t = TestGame::new(2);
        let asc = t.battlefield(P0, "Firebender Ascension");
        // Fiend Binder: "Whenever this creature attacks, tap target creature defending
        // player controls."
        let binder = t.battlefield(P0, "Fiend Binder");
        if defender_has_creature {
            t.battlefield(P1, "Grizzly Bears");
        }
        t.answer(
            P0,
            DecisionKind::Attackers,
            Answer::Attackers(vec![(binder, Entity::Player(P1))]),
        );
        t.advance_to(P0, Step::DeclareAttackers);
        t.settle();
        assert_eq!(
            triggers_of(&t, "Fiend Binder"),
            usize::from(defender_has_creature)
        );
        // The Binder attacking caused its ability to trigger, whether or not it found a
        // target as it was put on the stack.
        assert_eq!(
            triggers_of(&t, "Firebender Ascension"),
            1,
            "P1 has a creature: {defender_has_creature}: {}",
            t.dump_log()
        );
        t.resolve_all();
        assert_eq!(t.counters(asc, "quest"), 1, "{defender_has_creature}");
    }
}

#[test]
fn an_ability_triggering_on_another_goes_on_the_stack_before_state_based_actions() {
    // 603.3b's second part comes before the game checks state-based actions again, and
    // before "abilities that triggered during this process" (ward, triggering as the first
    // ability is put on the stack targeting its permanent) go on the stack.
    cr!("603.3b", "702.21a");
    ruling!(
        "Strict Proctor",
        "Abilities that trigger when something else causes an ability to trigger will always go on the stack after the ability that caused them to trigger."
    );
    use mtg_engine::decision::Decision;
    supported("Strict Proctor");
    supported("Man-o'-War");
    supported("Tomakul Honor Guard");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Strict Proctor");
    // Tomakul Honor Guard: "Ward {2}".
    let guard = t.battlefield(P1, "Tomakul Honor Guard");
    // P0's Man-o'-War enters: "When this creature enters, return target creature to its
    // owner's hand." It targets the Guard.
    t.answer_targets(P0, &[Entity::Object(guard)]);
    let from = t.asked().len();
    t.enter(P0, "Man-o'-War");
    t.settle();
    let order: Vec<String> = stack_triggers(&t).into_iter().map(|x| x.2).collect();
    assert_eq!(
        order,
        vec!["Man-o'-War", "Strict Proctor", "Tomakul Honor Guard"],
        "{}",
        t.dump_log()
    );
    // P1's two abilities went on the stack at different times: no order to choose.
    let ordered = t.asked()[from..]
        .iter()
        .any(|(p, d)| *p == P1 && matches!(d, Decision::Order { .. }));
    assert!(!ordered);
}
