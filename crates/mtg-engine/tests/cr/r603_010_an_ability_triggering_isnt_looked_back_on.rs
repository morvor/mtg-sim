//! CR 603.10: "Normally, objects that exist immediately after an event are checked to see if
//! the event matched any trigger conditions". An ability triggering isn't among the events
//! triggered abilities look back in time for (603.10a–g), so an ability that triggers on it
//! ("Whenever a permanent entering causes a triggered ability to trigger, ...") does so only
//! if its permanent is on the battlefield then: not if it left as the other permanent entered,
//! nor if it enters later during the same resolution (review of work item
//! engine-fixes-dec23).

use crate::r603_audit_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_strict_proctor_devoured_by_the_creature_entering_sees_nothing_trigger() {
    cr!("603.2", "603.10", "702.82a");
    // Tocasia's Welcome: "Whenever one or more creatures you control with mana value 3 or less
    // enter, draw a card. This ability triggers only once each turn."; Thunder-Thrash Elder
    // (mana value 3): devour 3.
    for name in [
        "Tocasia's Welcome",
        "Strict Proctor",
        "Thunder-Thrash Elder",
    ] {
        supported(name);
    }
    for devoured in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Tocasia's Welcome");
        let proctor = t.battlefield(P0, "Strict Proctor");
        let elder = t.hand(P0, "Thunder-Thrash Elder");
        t.lands(P0, "Mountain", 3);
        let devours = if devoured {
            vec![Entity::Object(proctor)]
        } else {
            vec![]
        };
        t.answer_choose(P0, &devours);
        t.cast(P0, elder).go();
        t.resolve();
        let elder = t.named_on_battlefield("Thunder-Thrash Elder")[0];
        assert_eq!(
            t.counters(elder, "+1/+1"),
            3 * devours.len() as u32,
            "{}",
            t.dump_log()
        );
        assert_eq!(t.on_battlefield(proctor), !devoured);
        assert_eq!(triggers_of(&t, "Tocasia's Welcome"), 1);
        assert_eq!(
            triggers_of(&t, "Strict Proctor"),
            usize::from(!devoured),
            "devoured: {devoured}\n{}",
            t.dump_log()
        );
    }
}

#[test]
fn a_strict_proctor_sacrificed_as_another_permanent_enters_sees_nothing_trigger() {
    cr!("603.2", "603.10");
    // Goblin Welder: "{T}: Choose target artifact a player controls and target artifact card in
    // that player's graveyard. If both targets are still legal as this ability resolves, that
    // player simultaneously sacrifices the artifact and returns the artifact card to the
    // battlefield." Mycosynth Lattice makes the Proctor an artifact.
    for name in ["Goblin Welder", "Mycosynth Lattice", "Memnite"] {
        supported(name);
    }
    for sacrificed in ["Strict Proctor", "Mind Stone"] {
        let mut t = TestGame::new(2);
        let welder = t.battlefield(P0, "Goblin Welder");
        t.battlefield(P0, "Mycosynth Lattice");
        for name in ["Tocasia's Welcome", "Strict Proctor", "Mind Stone"] {
            t.battlefield(P1, name);
        }
        let memnite = t.graveyard(P1, "Memnite");
        t.settle();
        let artifact = t.named_on_battlefield(sacrificed)[0];
        let targets = [Entity::Object(artifact), Entity::Object(memnite)];
        t.activate(P0, welder, 0, &targets).expect("weld");
        t.resolve();
        assert!(t.in_graveyard(P1, sacrificed), "{}", t.dump_log());
        assert_eq!(t.named_on_battlefield("Memnite").len(), 1);
        assert_eq!(triggers_of(&t, "Tocasia's Welcome"), 1);
        assert_eq!(
            triggers_of(&t, "Strict Proctor"),
            usize::from(sacrificed != "Strict Proctor"),
            "{sacrificed}\n{}",
            t.dump_log()
        );
    }
}

#[test]
fn a_permanent_put_onto_the_battlefield_later_sees_no_ability_trigger_before_it() {
    cr!("603.2", "603.3b", "603.10");
    ruling!(
        "Hypergenesis",
        "This means that ones put onto the battlefield earlier may affect how later ones enter and later ones may cause triggered abilities of earlier ones to trigger, but not vice versa."
    );
    // Hypergenesis: "Starting with you, each player may put an artifact, creature, enchantment,
    // or land card from their hand onto the battlefield. Repeat this process until no one puts a
    // card onto the battlefield."
    for name in [
        "Hypergenesis",
        "Strict Proctor",
        "Aboleth Spawn",
        "Elvish Visionary",
    ] {
        supported(name);
    }
    for watcher in ["Strict Proctor", "Aboleth Spawn"] {
        for watcher_first in [true, false] {
            let mut t = TestGame::new(2);
            t.set_step(P1, Step::PrecombatMain);
            // P0 puts the Visionary ("When this creature enters, draw a card."), P1 the watcher,
            // P0 first in each round: P0 puts nothing in the first one for P1 to be first.
            let visionary = t.hand(P0, "Elvish Visionary");
            let theirs = t.hand(P1, watcher);
            if watcher_first {
                t.answer_choose(P0, &[]);
            }
            t.answer_choose(P0, &[Entity::Object(visionary)]);
            t.answer_choose(P1, &[Entity::Object(theirs)]);
            // Suspended with one time counter: cast in P0's upkeep.
            let hyper = t.exile(P0, "Hypergenesis");
            t.g.obj_mut(hyper).counters.insert("time".into(), 1);
            t.answer_yes(P0, true);
            t.advance_to(P0, Step::Upkeep);
            for _ in 0..3 {
                t.resolve();
            }
            assert!(t.in_graveyard(P0, "Hypergenesis"), "{}", t.dump_log());
            assert_eq!(t.named_on_battlefield("Elvish Visionary").len(), 1);
            assert_eq!(t.named_on_battlefield(watcher).len(), 1);
            assert_eq!(triggers_of(&t, "Elvish Visionary"), 1, "{}", t.dump_log());
            assert_eq!(
                triggers_of(&t, watcher),
                usize::from(watcher_first),
                "{watcher} first: {watcher_first}\n{}",
                t.dump_log()
            );
        }
    }
}
