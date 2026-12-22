//! CR 603.2, 603.3b, 800.4a, 800.4d: a triggered ability that triggered for a player who then
//! leaves the game before it's put on the stack is never put on the stack (800.4d), but it
//! did trigger (603.2): an ability that triggers on an ability triggering (Aboleth Spawn,
//! Strict Proctor) triggers all the same, and goes on the stack in the second part of
//! 603.3b's process. Aboleth Spawn copies the ability from its last known information
//! (707.10: the copy is controlled by the player who put it on the stack). Found by
//! nversion-settle-2's review (the engine dropped the leaver's waiting abilities unseen).

use crate::r603_audit_common::*;
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// A three-player game in P1's precombat main phase: P1, at life equal to the creature
/// card's mana value, casts Reanimate ("Put target creature card from a graveyard onto the
/// battlefield under your control. You lose life equal to that card's mana value.") on
/// `creature` in their graveyard (Elvish Visionary: "When this creature enters, draw a
/// card.", mana value 2). As Reanimate resolves, the creature's enters ability triggers and
/// P1 goes to 0 life; in the check that follows P1 loses and leaves the game, before the
/// ability would be put on the stack.
fn reanimate_into_leaving(t: &mut TestGame, creature: &str, mana_value: i32) {
    supported("Reanimate");
    supported(creature);
    t.set_step(P1, Step::PrecombatMain);
    let card = t.graveyard(P1, creature);
    let reanimate = t.hand(P1, "Reanimate");
    t.lands(P1, "Swamp", 1);
    t.g.players[1].life = mana_value;
    t.cast(P1, reanimate).target(card).go();
    t.resolve();
    assert!(t.has_lost(P1), "{}", t.dump_log());
    assert!(!t.g.player(P1).in_game());
    // The creature left the game with its owner (800.4a); its ability isn't on the stack
    // (800.4d).
    assert!(t.named_on_battlefield(creature).is_empty());
    assert_eq!(triggers_of(t, creature), 0, "{}", t.dump_log());
}

#[test]
fn aboleth_spawn_copies_an_enters_ability_its_leaving_controller_never_put_on_the_stack() {
    cr!("603.2", "603.3b", "800.4a", "800.4d", "707.10");
    interp!("copy-of-a-trigger-never-put-on-the-stack");
    ruling!(
        "Reanimate",
        "If any abilities trigger on the creature entering the battlefield, those abilities resolve after you lose life. If losing life results in you losing the game, those abilities won't resolve."
    );
    ruling!(
        "Reanimate",
        "In a multiplayer game, if a player leaves the game, all cards that player owns leave as well."
    );
    ruling!(
        "Aboleth Spawn",
        "Aboleth Spawn's ability cares only about triggered abilities of the creature that's entering"
    );
    supported("Aboleth Spawn");
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    // Aboleth Spawn — "Whenever a creature entering under an opponent's control causes a
    // triggered ability of that creature to trigger, you may copy that ability. You may
    // choose new targets for the copy."
    t.battlefield(P2, "Aboleth Spawn");
    t.answer_yes(P2, true);
    let hands = (t.hand_size(P0), t.hand_size(P2));
    reanimate_into_leaving(&mut t, "Elvish Visionary", 2);
    // The Visionary's ability triggered as it entered under P1's control, an opponent of
    // P2's: Aboleth Spawn's ability triggered too, and is put on the stack.
    assert_eq!(
        trigger_controllers(&t, "Aboleth Spawn"),
        vec![P2],
        "{}",
        t.dump_log()
    );
    t.resolve_all();
    // The copy is P2's: P2 draws a card.
    assert_eq!(
        (t.hand_size(P0), t.hand_size(P2)),
        (hands.0, hands.1 + 1),
        "{}",
        t.dump_log()
    );
    assert_eq!(t.stack_len(), 0);
}

#[test]
fn strict_proctor_triggers_on_an_enters_ability_its_leaving_controller_never_put_on_the_stack() {
    cr!("603.2", "603.3b", "800.4d");
    interp!("copy-of-a-trigger-never-put-on-the-stack");
    ruling!(
        "Strict Proctor",
        "Abilities that trigger when something else causes an ability to trigger will always go on the stack after the ability that caused them to trigger."
    );
    supported("Strict Proctor");
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    // Strict Proctor — "Whenever a permanent entering causes a triggered ability to
    // trigger, counter that ability unless its controller pays {2}."
    t.battlefield(P0, "Strict Proctor");
    reanimate_into_leaving(&mut t, "Elvish Visionary", 2);
    // The Visionary's ability triggered: so did Strict Proctor's.
    assert_eq!(
        trigger_controllers(&t, "Strict Proctor"),
        vec![P0],
        "{}",
        t.dump_log()
    );
    let from = t.asked().len();
    t.resolve_all();
    // There's nothing to counter, and nobody is asked to pay.
    assert_eq!(t.stack_len(), 0);
    assert!(
        t.asked()[from..].iter().all(|(p, _)| *p != P1),
        "{:?}",
        &t.asked()[from..]
    );
}

#[test]
fn aboleth_spawns_copy_of_a_targeted_ability_never_put_on_the_stack_has_no_target() {
    // No target was ever chosen for the ability (603.3c-d: targets are chosen as it's put
    // on the stack), so its copy has none, and there's no target to change.
    cr!("603.2", "800.4d", "707.10", "707.10c", "115.7d");
    interp!("copy-of-a-trigger-never-put-on-the-stack");
    ruling!(
        "Aboleth Spawn",
        "The copy will have the same targets as the ability it's copying unless you choose new ones."
    );
    supported("Aboleth Spawn");
    supported("Man-o'-War");
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    t.battlefield(P2, "Aboleth Spawn");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_yes(P2, true);
    // Man-o'-War: "When this creature enters, return target creature to its owner's hand."
    // (mana value 3).
    reanimate_into_leaving(&mut t, "Man-o'-War", 3);
    assert_eq!(trigger_controllers(&t, "Aboleth Spawn"), vec![P2]);
    let from = t.asked().len();
    // Aboleth Spawn's ability resolves: P2 copies the ability.
    t.resolve();
    assert_eq!(
        trigger_controllers(&t, "Man-o'-War"),
        vec![P2],
        "{}",
        t.dump_log()
    );
    t.resolve_all();
    // The copy has no target: it returns nothing, and P2 chose no targets for it.
    assert!(t.on_battlefield(bears), "{}", t.dump_log());
    assert!(
        !t.asked()[from..]
            .iter()
            .any(|(_, d)| matches!(d, mtg_engine::decision::Decision::ChooseTargets { .. })),
        "{:?}",
        &t.asked()[from..]
    );
    assert_eq!(t.stack_len(), 0);
}
