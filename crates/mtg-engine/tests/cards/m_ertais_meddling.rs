//! Ertai's Meddling (compiled: `oracle/patterns/delayed_spell_copy.rs`,
//! `kw/put_onto_stack_as_copy.rs`).

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn the_spell_comes_back_when_its_delay_counters_run_out() {
    cr!("608.2", "707.10");
    ruling!(
        "Ertai's Meddling",
        "it does not have its controller cast the spell again"
    );
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    let spell = t.cast(P1, bolt).target(P0).go();
    t.lands(P0, "Island", 2);
    let em = t.hand(P0, "Ertai's Meddling");
    t.cast(P0, em).x(1).target(spell).go();
    t.resolve();
    assert!(t.in_exile("Lightning Bolt"));
    assert_eq!(t.life(P0), 20);
    // P1's next upkeep: the last delay counter comes off and the Bolt is put back.
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.life(P0), 17);
    assert!(t.in_graveyard(P1, "Lightning Bolt"));
}

#[test]
fn more_counters_wait_more_upkeeps() {
    cr!("608.2");
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    let spell = t.cast(P1, bolt).target(P0).go();
    t.lands(P0, "Island", 3);
    let em = t.hand(P0, "Ertai's Meddling");
    t.cast(P0, em).x(2).target(spell).go();
    t.resolve();
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    assert!(t.in_exile("Lightning Bolt"));
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.life(P0), 17);
}

/// A counter comes off only at the beginning of that player's upkeeps, and only while the
/// card is still exiled (an intervening "if", CR 603.4): once it has left exile, it's a new
/// object (CR 400.7) and nothing happens to it.
#[test]
fn counters_come_off_at_that_players_upkeeps_while_the_card_is_exiled() {
    cr!("603.4", "603.7b", "400.7");
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    let spell = t.cast(P1, bolt).target(P0).go();
    t.lands(P0, "Island", 4);
    let em = t.hand(P0, "Ertai's Meddling");
    t.cast(P0, em).x(3).target(spell).go();
    t.resolve();
    let card =
        t.g.zone_objects(Zone::Exile)
            .into_iter()
            .find(|o| t.obj_now(*o).chars.name == "Lightning Bolt")
            .expect("the Bolt in exile");
    assert_eq!(t.counters(card, "delay"), 3);
    // P0's own upkeep: nothing.
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(card, "delay"), 3);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(card, "delay"), 2);
    // The card leaves exile: the ability doesn't trigger any more.
    t.g.move_object(
        card,
        Zone::Graveyard(P1),
        mtg_engine::events::MoveCause::Effect,
        None,
    );
    let back = t.g.current(card);
    t.g.move_object(
        back,
        Zone::Exile,
        mtg_engine::events::MoveCause::Effect,
        None,
    );
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 0);
    let again = t.g.current(back);
    assert_eq!(t.counters(again, "delay"), 0);
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
}
