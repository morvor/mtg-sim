//! "At the beginning of the next end step, put a +0/+1 counter on that creature for each
//! 1 damage prevented this way." (Sacred Boon; Scars of the Veteran): one delayed
//! triggered ability, created as the spell resolves (CR 603.7a), puts all the counters at
//! once (one event, CR 122.1), however many times the shield prevented damage (CR 615.7).

use crate::combat2_common::supported;
use crate::td_next_turn_durations::mana;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn sacred_boon_one_delayed_trigger_puts_every_counter_at_once() {
    cr!("603.7a", "615.7", "122.1", "614.1a");
    interp!("delayed-counters-for-damage-prevented-this-way");
    supported("Sacred Boon");
    // Pir, Imaginative Rascal: "If one or more counters would be put on a permanent your
    // team controls, that many plus one of each of those kinds of counters are put on it
    // instead." One counter event: 3 + 1.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Pir, Imaginative Rascal");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.advance_to(P0, Step::PrecombatMain);
    let boon = t.hand(P0, "Sacred Boon");
    mana(&mut t, P0);
    t.cast_with(P0, boon, &[Entity::Object(bears)]).unwrap();
    t.resolve_all();
    assert_eq!(
        t.g.delayed_triggers.len(),
        1,
        "created as the spell resolves"
    );
    // The shield prevents 1, then 2 (two damage events).
    t.g.deal_damage(giant, Entity::Object(bears), 1, false);
    t.g.flush_events();
    t.resolve_all();
    t.g.deal_damage(giant, Entity::Object(bears), 2, false);
    t.g.flush_events();
    t.resolve_all();
    assert_eq!(t.obj_now(bears).damage, 0);
    assert_eq!(t.g.delayed_triggers.len(), 1, "still one delayed trigger");
    assert_eq!(t.counters(bears, "+0/+1"), 0, "not before the end step");
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.counters(bears, "+0/+1"), 4, "{}", t.dump_log());
    assert!(t.g.delayed_triggers.is_empty());
}

#[test]
fn sacred_boon_with_nothing_prevented_puts_no_counter() {
    cr!("603.7a", "615.7");
    interp!("delayed-counters-for-damage-prevented-this-way");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Pir, Imaginative Rascal");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.advance_to(P0, Step::PrecombatMain);
    let boon = t.hand(P0, "Sacred Boon");
    mana(&mut t, P0);
    t.cast_with(P0, boon, &[Entity::Object(bears)]).unwrap();
    t.resolve_all();
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.counters(bears, "+0/+1"), 0, "{}", t.dump_log());
}

#[test]
fn scars_of_the_veteran_one_delayed_trigger_for_two_preventions() {
    cr!("603.7a", "615.7", "122.1");
    interp!("delayed-counters-for-damage-prevented-this-way");
    supported("Scars of the Veteran");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Pir, Imaginative Rascal");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.advance_to(P0, Step::PrecombatMain);
    let scars = t.hand(P0, "Scars of the Veteran");
    mana(&mut t, P0);
    t.cast_with(P0, scars, &[Entity::Object(bears)]).unwrap();
    t.resolve_all();
    for n in [2, 3] {
        t.g.deal_damage(giant, Entity::Object(bears), n, false);
        t.g.flush_events();
        t.resolve_all();
    }
    assert_eq!(t.g.delayed_triggers.len(), 1);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    // 5 prevented, one counter event: 5 + 1.
    assert_eq!(t.counters(bears, "+0/+1"), 6, "{}", t.dump_log());
}

#[test]
fn scars_of_the_veteran_asks_if_its_a_creature_as_it_resolves() {
    cr!("603.7a", "608.2c");
    interp!("delayed-counters-for-damage-prevented-this-way");
    ruling!(
        "Jade Statue",
        "A delayed triggered ability that refers to Jade Statue still affects it even if it's no longer a creature."
    );
    // "{2}: This artifact becomes a 3/6 Golem artifact creature until end of
    // combat. Activate only during combat." A creature as Scars resolves, not in the end
    // step: the counters are put on it all the same.
    let mut t = TestGame::new(2);
    let statue = t.battlefield(P0, "Jade Statue");
    let giant = t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Plains", 2);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.activate(P0, statue, 0, &[]).expect("animated");
    t.resolve_all();
    assert!(t.obj_now(statue).is_creature());
    let scars = t.hand(P0, "Scars of the Veteran");
    mana(&mut t, P0);
    t.cast_with(P0, scars, &[Entity::Object(statue)]).unwrap();
    t.resolve_all();
    t.g.deal_damage(giant, Entity::Object(statue), 4, false);
    t.g.flush_events();
    t.resolve_all();
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(!t.obj_now(statue).is_creature());
    assert_eq!(t.counters(statue, "+0/+1"), 4, "{}", t.dump_log());
}

#[test]
fn scars_of_the_veteran_sets_up_no_delayed_trigger_for_a_player() {
    cr!("603.7a", "608.2c");
    interp!("delayed-counters-for-damage-prevented-this-way");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.advance_to(P0, Step::PrecombatMain);
    let scars = t.hand(P0, "Scars of the Veteran");
    mana(&mut t, P0);
    t.cast_with(P0, scars, &[Entity::Player(P0)]).unwrap();
    t.resolve_all();
    assert!(t.g.delayed_triggers.is_empty());
    t.g.deal_damage(giant, Entity::Player(P0), 4, false);
    t.g.flush_events();
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
}
