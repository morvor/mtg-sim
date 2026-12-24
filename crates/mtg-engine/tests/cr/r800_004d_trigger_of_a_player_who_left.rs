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

#[test]
fn an_aboleth_spawn_that_leaves_with_the_leaving_player_triggered_for_its_controller() {
    // The Spawn is P1's, under P2's control: it leaves the game with its owner (800.4a), but
    // it triggered as the Visionary's ability triggered (603.2), under the control of the
    // player who controlled it then (603.3a).
    cr!("603.2", "603.3a", "603.3b", "800.4a", "800.4d", "707.10");
    interp!("copy-of-a-trigger-never-put-on-the-stack");
    ruling!(
        "Reanimate",
        "In a multiplayer game, if a player leaves the game, all cards that player owns leave as well."
    );
    supported("Aboleth Spawn");
    supported("Control Magic");
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    let spawn = t.battlefield(P1, "Aboleth Spawn");
    // Control Magic: "Enchant creature. You control enchanted creature."
    let magic = t.battlefield(P2, "Control Magic");
    assert!(t.g.attach(magic, Entity::Object(spawn)));
    t.settle();
    t.g.recompute();
    assert_eq!(t.obj_now(spawn).controller, P2);
    t.answer_yes(P2, true);
    let hands = (t.hand_size(P0), t.hand_size(P2));
    reanimate_into_leaving(&mut t, "Elvish Visionary", 2);
    assert!(!t.on_battlefield(spawn), "{}", t.dump_log());
    assert_eq!(
        trigger_controllers(&t, "Aboleth Spawn"),
        vec![P2],
        "{}",
        t.dump_log()
    );
    t.resolve_all();
    assert_eq!(
        (t.hand_size(P0), t.hand_size(P2)),
        (hands.0, hands.1 + 1),
        "{}",
        t.dump_log()
    );
}

/// P1 casts Twilight's Call ("Each player returns all creature cards from their graveyard to
/// the battlefield.") with Elvish Visionary and Elesh Norn, Grand Cenobite in their graveyard,
/// and returns what P2 drew.
fn twilights_call(t: &mut TestGame) -> i64 {
    supported("Twilight's Call");
    supported("Elesh Norn, Grand Cenobite");
    supported("Elvish Visionary");
    t.set_step(P1, Step::PrecombatMain);
    t.graveyard(P1, "Elvish Visionary");
    t.graveyard(P1, "Elesh Norn, Grand Cenobite");
    let call = t.hand(P1, "Twilight's Call");
    t.lands(P1, "Swamp", 6);
    t.answer_yes(P2, true);
    let hand = t.hand_size(P2) as i64;
    t.cast(P1, call).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Elvish Visionary").len(), 1);
    t.hand_size(P2) as i64 - hand
}

#[test]
fn an_aboleth_spawn_that_dies_before_the_ability_is_put_on_the_stack_triggered() {
    // Elesh Norn ("Creatures your opponents control get -2/-2.") enters with the Visionary:
    // the damaged Spawn dies in the check that precedes putting the Visionary's ability on
    // the stack, after that ability triggered.
    cr!("603.2", "603.3", "603.3b", "704.3", "704.5g");
    supported("Aboleth Spawn");
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    let spawn = t.battlefield(P2, "Aboleth Spawn");
    t.g.obj_mut(spawn).damage = 1;
    let drew = twilights_call(&mut t);
    assert!(!t.on_battlefield(spawn), "{}", t.dump_log());
    assert_eq!(drew, 1, "{}", t.dump_log());
}

#[test]
fn a_strict_proctor_that_dies_at_once_saw_an_ability_of_one_or_more_entering_trigger() {
    // Tocasia's Welcome: "Whenever one or more creatures you control with mana value 3 or less
    // enter, draw a card. This ability triggers only once each turn." The Bears enter with Elesh
    // Norn, which the damaged Proctor doesn't survive.
    cr!("603.2", "603.3", "603.3b", "704.3", "704.5g");
    for name in [
        "Twilight's Call",
        "Elesh Norn, Grand Cenobite",
        "Strict Proctor",
        "Tocasia's Welcome",
    ] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Tocasia's Welcome");
    let proctor = t.battlefield(P1, "Strict Proctor");
    t.g.obj_mut(proctor).damage = 1;
    t.graveyard(P0, "Grizzly Bears");
    t.graveyard(P0, "Elesh Norn, Grand Cenobite");
    let call = t.hand(P0, "Twilight's Call");
    t.lands(P0, "Swamp", 6);
    t.cast(P0, call).go();
    let hand = t.hand_size(P0);
    t.resolve();
    assert!(t.in_graveyard(P1, "Strict Proctor"), "{}", t.dump_log());
    assert_eq!(triggers_of(&t, "Tocasia's Welcome"), 1);
    assert_eq!(triggers_of(&t, "Strict Proctor"), 1, "{}", t.dump_log());
    // P0 has no {2} left to pay: the ability is countered.
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand);
}
