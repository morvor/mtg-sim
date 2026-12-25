//! Bomb Squad (formerly hand-written; compiled by `src/oracle/patterns/state_of_objects.rs`, `TriggerCond::StateOf`).

use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn a_creature_with_four_fuse_counters_is_destroyed_and_deals_4_to_its_controller() {
    cr!("603.8");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bomb Squad");
    let giant = t.battlefield(P1, "Craw Wurm");
    t.g.add_counters(Entity::Object(giant), "fuse", 4, None);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Craw Wurm"));
    assert_eq!(t.life(P1), 16);
}

#[test]
fn three_counters_do_nothing() {
    cr!("603.8");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bomb Squad");
    let giant = t.battlefield(P1, "Craw Wurm");
    t.g.add_counters(Entity::Object(giant), "fuse", 3, None);
    t.resolve_all();
    assert!(t.on_battlefield(giant));
    assert_eq!(t.life(P1), 20);
}

#[test]
fn each_bomb_squad_triggers() {
    cr!("603.8");
    ruling!(
        "Bomb Squad",
        "both Bomb Squad abilities will trigger causing 4 damage each"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bomb Squad");
    t.battlefield(P0, "Bomb Squad");
    let giant = t.battlefield(P1, "Craw Wurm");
    t.g.add_counters(Entity::Object(giant), "fuse", 4, None);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Craw Wurm"));
    assert_eq!(t.life(P1), 12);
}

#[test]
fn regeneration_doesnt_stop_the_damage() {
    cr!("701.19a");
    ruling!(
        "Bomb Squad",
        "the fuse counters are still removed and the four damage is still dealt"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bomb Squad");
    let troll = t.battlefield(P1, "River Boa");
    t.lands(P1, "Forest", 1);
    t.g.add_counters(Entity::Object(troll), "fuse", 4, None);
    t.settle();
    // P1 regenerates the Boa in response.
    t.activate(P1, troll, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.on_battlefield(troll));
    assert_eq!(t.counters(troll, "fuse"), 0);
    assert_eq!(t.life(P1), 16);
}

#[test]
fn it_triggers_for_one_creature_at_a_time() {
    cr!("603.8");
    interp!("state-trigger-one-at-a-time");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bomb Squad");
    let wurm = t.battlefield(P1, "Craw Wurm");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.add_counters(Entity::Object(wurm), "fuse", 4, None);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    // The Bears come to the state too, and the Wurm gets another counter, while the ability is
    // on the stack: it doesn't trigger again.
    t.g.add_counters(Entity::Object(bears), "fuse", 5, None);
    t.g.add_counters(Entity::Object(wurm), "fuse", 1, None);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve();
    assert!(t.in_graveyard(P1, "Craw Wurm"));
    assert_eq!((t.life(P0), t.life(P1)), (20, 16));
    // It has left the stack, and the Bears are still in the state: it triggers again.
    assert_eq!(t.counters(bears, "fuse"), 5);
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert_eq!((t.life(P0), t.life(P1)), (16, 16));
}

/// Bomb Squad's own ability can bring several creatures to the state at the same moment: its
/// controller chooses which one the state trigger is about. If Bomb Squad has left the
/// battlefield by the time that ability has left the stack, the other creature is safe.
#[test]
fn its_controller_chooses_among_creatures_that_come_to_the_state_together() {
    cr!("603.8");
    interp!("state-trigger-one-at-a-time");
    for pick in [0, 1] {
        let mut t = TestGame::new(2);
        let squad = t.battlefield(P0, "Bomb Squad");
        let creatures = ["Craw Wurm", "Hill Giant"].map(|c| t.battlefield(P1, c));
        for c in creatures {
            t.g.add_counters(Entity::Object(c), "fuse", 3, None);
        }
        t.set_step(P1, mtg_engine::turn::Step::End);
        t.advance_to(P0, mtg_engine::turn::Step::Upkeep);
        t.answer(P0, DecisionKind::Option, Answer::Index(pick));
        t.resolve();
        assert_eq!(creatures.map(|c| t.counters(c, "fuse")), [4, 4]);
        assert_eq!(t.stack_len(), 1);
        // P1 answers with a Shock for Bomb Squad.
        t.lands(P1, "Mountain", 1);
        let shock = t.hand(P1, "Shock");
        t.g.turn.priority = Some(P1);
        t.cast(P1, shock).target(squad).go();
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Bomb Squad"));
        let (chosen, other) = (creatures[pick], creatures[1 - pick]);
        assert!(!t.on_battlefield(chosen) && t.on_battlefield(other));
        assert_eq!(t.counters(other, "fuse"), 4);
        assert_eq!((t.life(P0), t.life(P1)), (20, 16));
    }
}

/// Strionic Resonator — "{2}, {T}: Copy target triggered ability you control. You may choose
/// new targets for the copy." The copy didn't trigger: what counts is whether the ability
/// that did has left the stack.
#[test]
fn a_copy_of_the_ability_doesnt_count_as_the_ability() {
    cr!("603.8", "707.10");
    interp!("state-trigger-one-at-a-time");
    for original_countered in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
        let squad = t.battlefield(P0, "Bomb Squad");
        let resonator = t.battlefield(P0, "Strionic Resonator");
        let wurm = t.battlefield(P1, "Craw Wurm");
        let giant = t.battlefield(P1, "Hill Giant");
        t.g.add_counters(Entity::Object(wurm), "fuse", 4, None);
        t.settle();
        let ability = t.g.stack[0];
        t.lands(P0, "Mountain", 2);
        t.activate(P0, resonator, 0, &[Entity::Object(ability)])
            .unwrap();
        t.resolve();
        assert_eq!(t.stack_len(), 2);
        t.g.add_counters(Entity::Object(giant), "fuse", 4, None);
        t.settle();
        assert_eq!(t.stack_len(), 2);
        if original_countered {
            // Stifle: "Counter target activated or triggered ability." The ability has left the
            // stack, and triggers again although its copy is still there.
            t.lands(P1, "Island", 1);
            let stifle = t.hand(P1, "Stifle");
            t.g.turn.priority = Some(P1);
            t.cast(P1, stifle).target(ability).go();
            t.resolve();
            assert_eq!(t.stack_len(), 2);
            assert!(!t.g.stack.contains(&ability));
            continue;
        }
        // The copy resolves; the ability is still on the stack, so it doesn't trigger for the
        // Giant, which is safe once Bomb Squad is gone.
        t.resolve();
        assert!(t.in_graveyard(P1, "Craw Wurm"));
        assert_eq!(t.life(P1), 16);
        assert_eq!(t.g.stack, vec![ability]);
        t.g.destroy(squad, None);
        t.resolve_all();
        assert!(t.on_battlefield(giant));
        assert_eq!(t.life(P1), 12);
    }
}

/// Delney, Streetwise Lookout — "If a triggered ability of a creature you control with power 2
/// or less triggers, that ability triggers an additional time." Bomb Squad (1/1) triggers twice
/// for one creature, and for another one only once both abilities have left the stack.
#[test]
fn an_effect_can_have_it_trigger_an_additional_time() {
    cr!("603.2d", "603.8");
    interp!("state-trigger-one-at-a-time");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bomb Squad");
    t.battlefield(P0, "Delney, Streetwise Lookout");
    let creatures = ["Craw Wurm", "Hill Giant"].map(|c| t.battlefield(P1, c));
    for c in creatures {
        t.g.add_counters(Entity::Object(c), "fuse", 4, None);
        t.settle();
        assert_eq!(t.stack_len(), 2);
    }
    t.resolve();
    assert_eq!((t.stack_len(), t.life(P1)), (1, 16));
    t.resolve();
    assert!(t.in_graveyard(P1, "Craw Wurm"));
    assert_eq!((t.stack_len(), t.life(P1)), (2, 12));
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Hill Giant"));
    assert_eq!((t.life(P0), t.life(P1)), (20, 4));
}

#[test]
fn it_puts_fuse_counters_and_they_grow_each_upkeep() {
    cr!("602.2", "503.1a");
    let mut t = TestGame::new(2);
    let squad = t.battlefield(P0, "Bomb Squad");
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.activate(P0, squad, 0, &[Entity::Object(wurm)]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(wurm, "fuse"), 1);
    // At the beginning of P0's upkeep: one more on each creature with a fuse counter.
    t.set_step(P1, mtg_engine::turn::Step::End);
    t.advance_to(P0, mtg_engine::turn::Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(wurm, "fuse"), 2);
}
