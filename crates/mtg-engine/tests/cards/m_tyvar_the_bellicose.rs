//! Tyvar the Bellicose (formerly hand-written; compiled by `src/oracle/patterns/mana_ability_resolves.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn creatures_get_counters_for_mana_they_produce_once_each_turn() {
    cr!("605.3b", "603.2");
    ruling!(
        "Tyvar the Bellicose",
        "the ability can trigger once each turn for each creature you control"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Tyvar the Bellicose");
    let elf = t.battlefield(P0, "Llanowar Elves");
    t.activate(P0, elf, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(elf, "+1/+1"), 1);
    // Again this turn: no more.
    t.g.objects[elf.0 as usize].tapped = false;
    t.activate(P0, elf, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(elf, "+1/+1"), 1);
    // Another creature's ability can still trigger this turn.
    let other = t.battlefield(P0, "Llanowar Elves");
    t.activate(P0, other, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(other, "+1/+1"), 1);
}

#[test]
fn as_many_counters_as_the_mana_produced() {
    cr!("605.3b", "605.5a", "603.2");
    // Palladium Myr: "{T}: Add {C}{C}."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Tyvar the Bellicose");
    let myr = t.battlefield(P0, "Palladium Myr");
    t.activate(P0, myr, 0, &[]).unwrap();
    // The mana ability resolved without using the stack; the ability that triggered on it
    // produces no mana, so it does use the stack.
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.g.player(P0).mana_pool.total(), 2);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    assert_eq!(t.counters(myr, "+1/+1"), 0);
    t.resolve_all();
    assert_eq!(t.counters(myr, "+1/+1"), 2);
}

#[test]
fn an_opponents_creature_doesnt_have_it() {
    cr!("605.3b", "611.3a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Tyvar the Bellicose");
    let elf = t.battlefield(P1, "Llanowar Elves");
    t.activate(P1, elf, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(elf, "+1/+1"), 0);
}

#[test]
fn attacking_elves_gain_deathtouch() {
    cr!("702.2a", "508.3a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Tyvar the Bellicose");
    let elf = t.battlefield(P0, "Llanowar Elves");
    t.advance_to(P0, mtg_engine::turn::Step::BeginningOfCombat);
    t.attack(&[(elf, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert!(t
        .obj_now(elf)
        .chars
        .has_keyword(mtg_engine::keywords::KeywordKind::Deathtouch));
}
