//! Biomancer's Familiar (compiled; was hand-written): "the next time" rule for the turn
//! (`GameRule::AdaptsAsThoughNoCounters`, once).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn the_next_adapt_ignores_counters() {
    cr!("701.46a");
    ruling!(
        "Biomancer's Familiar",
        "It just lets the creature adapt despite already having +1/+1 counters"
    );
    let mut t = TestGame::new(2);
    let fam = t.battlefield(P0, "Biomancer's Familiar");
    // Growth-Chamber Guardian: "{2}{G}: Adapt 2."
    let g = t.battlefield(P0, "Growth-Chamber Guardian");
    t.g.add_counters(Entity::Object(g), "+1/+1", 1, None);
    t.activate(P0, fam, 0, &[Entity::Object(g)]).unwrap();
    t.resolve_all();
    t.lands(P0, "Forest", 3);
    t.activate(P0, g, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(g, "+1/+1"), 3);
    // Only the next time.
    t.activate(P0, g, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(g, "+1/+1"), 3);
}

#[test]
fn the_rule_ends_with_the_turn() {
    cr!("701.46a", "611.2a");
    let mut t = TestGame::new(2);
    let fam = t.battlefield(P0, "Biomancer's Familiar");
    let g = t.battlefield(P0, "Growth-Chamber Guardian");
    t.g.add_counters(Entity::Object(g), "+1/+1", 1, None);
    t.activate(P0, fam, 0, &[Entity::Object(g)]).unwrap();
    t.resolve_all();
    // Not adapted this turn: on the next turn it adapts as usual (nothing happens).
    t.advance_to(P1, Step::Upkeep);
    t.lands(P0, "Forest", 3);
    t.g.turn.priority = Some(P0);
    t.activate(P0, g, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(g, "+1/+1"), 1);
}

#[test]
fn only_the_target_creature_is_affected() {
    cr!("701.46a", "115.1");
    let mut t = TestGame::new(2);
    let fam = t.battlefield(P0, "Biomancer's Familiar");
    let g = t.battlefield(P0, "Growth-Chamber Guardian");
    let other = t.battlefield(P0, "Growth-Chamber Guardian");
    t.g.add_counters(Entity::Object(g), "+1/+1", 1, None);
    t.g.add_counters(Entity::Object(other), "+1/+1", 1, None);
    t.activate(P0, fam, 0, &[Entity::Object(g)]).unwrap();
    t.resolve_all();
    t.lands(P0, "Forest", 3);
    t.activate(P0, other, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(other, "+1/+1"), 1);
    // The target's next adapt still ignores its counters.
    t.lands(P0, "Forest", 3);
    t.activate(P0, g, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(g, "+1/+1"), 3);
}

#[test]
fn two_familiars_next_time_is_the_same_adapt() {
    cr!("701.46a");
    interp!("next-adapt-effects-all-used-by-that-adapt");
    let mut t = TestGame::new(2);
    let f1 = t.battlefield(P0, "Biomancer's Familiar");
    let f2 = t.battlefield(P0, "Biomancer's Familiar");
    let g = t.battlefield(P0, "Growth-Chamber Guardian");
    t.g.add_counters(Entity::Object(g), "+1/+1", 1, None);
    for f in [f1, f2] {
        t.activate(P0, f, 0, &[Entity::Object(g)]).unwrap();
        t.resolve_all();
    }
    t.lands(P0, "Forest", 3);
    t.activate(P0, g, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(g, "+1/+1"), 3);
    // Both effects applied to that adapt and are used up.
    t.lands(P0, "Forest", 3);
    t.activate(P0, g, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(g, "+1/+1"), 3);
}

#[test]
fn an_adapt_without_counters_is_the_next_time_too() {
    cr!("701.46a");
    interp!("next-adapt-effects-all-used-by-that-adapt");
    let mut t = TestGame::new(2);
    let fam = t.battlefield(P0, "Biomancer's Familiar");
    let g = t.battlefield(P0, "Growth-Chamber Guardian");
    t.activate(P0, fam, 0, &[Entity::Object(g)]).unwrap();
    t.resolve_all();
    // It has no counters: it adapts as usual, and that was the next time.
    t.lands(P0, "Forest", 3);
    t.activate(P0, g, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(g, "+1/+1"), 2);
    t.activate(P0, g, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(g, "+1/+1"), 2);
}
