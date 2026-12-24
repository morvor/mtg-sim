//! CR 603.8: a state-triggered ability can trigger again once it "has otherwise left the
//! stack", and so can one that triggered and is never put on the stack: ending the turn makes
//! it cease to exist (725.1a), and one whose controller has left the game isn't put there
//! (800.4d; register `state-trigger-never-put-on-the-stack-triggers-again`). The same for one
//! on the stack when its controller leaves the game (800.4a: it ceases to exist). The
//! permanent it's an ability of is still there each time, with the same ability. Found by
//! judge audit 3 (the engine kept such an ability from ever triggering again).

use crate::r603_audit_common::*;
use mtg_engine::decision::Action;
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Veiled Crocodile — "When a player has no cards in hand, if this permanent is an
/// enchantment, it becomes a 4/4 Crocodile creature." It triggers while Day's Undoing has the
/// players' hands shuffled into their libraries; that ability ceases to exist as Day's Undoing
/// ends the turn. Next turn a player has no cards in hand again.
#[test]
fn a_state_trigger_that_ceased_to_exist_as_the_turn_ended_triggers_again() {
    cr!("603.8", "725.1a");
    interp!("state-trigger-never-put-on-the-stack-triggers-again");
    ruling!(
        "Day's Undoing",
        "If any abilities trigger while players are shuffling cards into their library or drawing seven cards, those abilities cease to exist when the turn ends."
    );
    ruling!(
        "Veiled Crocodile",
        "It can trigger even if a player's hand is empty momentarily during the middle of the resolution of a spell or ability."
    );
    supported("Day's Undoing");
    supported("Veiled Crocodile");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let crocodile = t.battlefield(P0, "Veiled Crocodile");
    for p in [P0, P1] {
        for _ in 0..10 {
            t.library_top(p, "Plains");
        }
        t.hand(p, "Plains");
    }
    t.settle();
    assert_eq!(t.stack_len(), 0);
    let undoing = t.hand(P0, "Day's Undoing");
    t.lands(P0, "Island", 3);
    t.cast(P0, undoing).go();
    t.resolve();
    assert_eq!((t.hand_size(P0), t.hand_size(P1)), (7, 7));
    // Its ability was never put on the stack: it's still an enchantment on P1's turn.
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(triggers_of(&t, "Veiled Crocodile"), 0);
    assert!(t.obj_now(crocodile).is(CardType::Enchantment));
    // P1's hand is empty: it triggers again.
    for c in t.g.player(P1).hand.clone() {
        t.g.discard(P1, c, None);
    }
    t.settle();
    assert_eq!(triggers_of(&t, "Veiled Crocodile"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert!(t.obj_now(crocodile).is(CardType::Creature));
}

/// Emperor Crocodile — "When you control no other creatures, sacrifice this creature." P1
/// took control of P2's Emperor Crocodile and leaves the game with its ability on the stack
/// (`on_the_stack`), or triggered but not put there yet: P2 controls it again, and it triggers
/// for P2, who controls no other creatures either.
#[test]
fn a_state_trigger_of_a_player_who_left_triggers_again_for_the_next_controller() {
    cr!("603.8", "800.4a", "800.4d");
    interp!("state-trigger-never-put-on-the-stack-triggers-again");
    ruling!(
        "Emperor Crocodile",
        "will trigger if you don’t control another creature, even if it’s only for a brief moment"
    );
    supported("Emperor Crocodile");
    supported("Control Magic");
    for on_the_stack in [true, false] {
        let mut t = TestGame::with_config(3, GameConfig::free_for_all());
        t.set_step(P0, Step::PrecombatMain);
        let crocodile = t.battlefield(P2, "Emperor Crocodile");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let giant = t.battlefield(P2, "Hill Giant");
        let aura = t.battlefield(P1, "Control Magic");
        t.g.attach(aura, Entity::Object(crocodile));
        t.settle();
        assert_eq!(t.g.obj(crocodile).controller, P1);
        assert_eq!(t.stack_len(), 0);
        // P2 has no other creature now, and P1's other creature dies.
        t.g.destroy(giant, None);
        t.g.destroy(bears, None);
        if on_the_stack {
            t.settle();
            assert_eq!(trigger_controllers(&t, "Emperor Crocodile"), vec![P1]);
        } else {
            t.g.flush_events();
            t.g.check_state_triggers();
            assert_eq!((t.g.pending_triggers.len(), t.stack_len()), (1, 0));
        }
        t.g.take_action(P1, Action::Concede);
        t.settle();
        assert!(!t.g.player(P1).in_game());
        assert_eq!(t.g.obj(crocodile).controller, P2, "{}", t.dump_log());
        assert_eq!(
            trigger_controllers(&t, "Emperor Crocodile"),
            vec![P2],
            "on the stack: {on_the_stack}\n{}",
            t.dump_log()
        );
        t.resolve_all();
        assert!(t.in_graveyard(P2, "Emperor Crocodile"));
    }
}
