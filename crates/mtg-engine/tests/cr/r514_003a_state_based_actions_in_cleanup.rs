//! CR 514.3a: state-based actions performed in the cleanup step give the active player
//! priority, even when no ability triggers, and another cleanup step follows.

use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::*;

#[test]
fn a_creature_dying_in_cleanup_gives_priority_without_a_trigger() {
    cr!("514.3a", "514.2", "704.5f");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let growth = t.hand(P0, "Giant Growth");
    let zenith = t.hand(P0, "Black Sun's Zenith");
    t.lands(P0, "Forest", 1);
    t.lands(P0, "Swamp", 4);
    // Giant Growth (+3/+3 until end of turn), then two -1/-1 counters: a 3/3 until the
    // cleanup step ends the pump, when it's a 0/0 (CR 514.2).
    t.cast(P0, growth).target(bears).go();
    t.resolve();
    t.cast(P0, zenith).x(2).go();
    t.resolve();
    assert_eq!(t.counters(bears, "-1/-1"), 2);
    assert_eq!(t.pt(bears), (3, 3));
    // Nothing triggers on its death: only the state-based action happens in cleanup.
    let reached = t.g.run_until(10_000, |g| {
        (g.turn.step == Step::Cleanup && g.turn.stage == Stage::Priority) || g.turn.active == P1
    });
    assert!(reached);
    assert_eq!(t.g.turn.active, P0, "the active player gets priority in cleanup");
    assert_eq!(t.g.turn.step, Step::Cleanup);
    assert_eq!(t.g.turn.priority, Some(P0));
    assert!(t.in_graveyard(P0, "Grizzly Bears"), "704.5f: the 0/0 died");
    assert_eq!(t.stack_len(), 0, "no triggered ability is waiting");
    // Once all players pass, another cleanup step begins.
    t.g.run_until(10_000, |g| {
        g.turn.step_log.iter().filter(|s| **s == Step::Cleanup).count() >= 2
            || g.turn.active == P1
    });
    assert_eq!(t.g.turn.active, P0, "another cleanup step began");
    assert_eq!(t.g.turn.step, Step::Cleanup);
    // That one performs nothing, so no one gets priority and the turn ends.
    t.g.run_until(10_000, |g| g.turn.active == P1);
    assert_eq!(t.g.turn.step, Step::Untap);
}

#[test]
fn an_object_exiled_by_rule_in_cleanup_doesnt_give_priority() {
    cr!("514.3", "514.3a", "800.4c");
    ruling!(
        "Reanimate",
        "If you leave the game, the creature you control from Reanimate is exiled."
    );
    // P1 reanimates P2's Grizzly Bears under P1's control, P0 Threatens it, and P1 leaves
    // the game. As Threaten's effect ends in the cleanup step, the Bears are exiled (no
    // other effect gives them to a player in the game). That isn't a state-based action
    // and nothing triggers, so no one gets priority.
    let mut t = TestGame::with_config(3, mtg_engine::game::GameConfig::free_for_all());
    let card = t.graveyard(P2, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Swamp", 1);
    let reanimate = t.hand(P1, "Reanimate");
    t.cast(P1, reanimate).target(card).go();
    t.resolve();
    let bears = t.g.current(card);
    assert_eq!(t.obj_now(bears).controller, P1);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Mountain", 3);
    let threaten = t.hand(P0, "Threaten");
    t.cast(P0, threaten).target(bears).go();
    t.resolve();
    assert_eq!(t.obj_now(bears).controller, P0);
    t.g.take_action(P1, mtg_engine::decision::Action::Concede);
    t.g.flush_events();
    t.settle();
    assert!(t.on_battlefield(bears), "P1 controls nothing now");
    t.script.lock().unwrap().asked.clear();
    t.g.run_until(10_000, |g| g.turn.step == Step::Cleanup);
    t.script.lock().unwrap().asked.clear();
    t.g.run_until(10_000, |g| g.turn.active != P0);
    assert!(t.in_exile("Grizzly Bears"));
    let priority_in_cleanup = t
        .asked()
        .iter()
        .filter(|(_, d)| matches!(d, mtg_engine::decision::Decision::Priority { .. }))
        .count();
    assert_eq!(priority_in_cleanup, 0);
}
