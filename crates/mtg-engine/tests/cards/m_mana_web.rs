//! Mana Web (formerly hand-written; compiled by `src/oracle/patterns/could_produce_mana_type.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn taps_the_lands_that_could_produce_the_same_type() {
    cr!("106.7", "603.2");
    ruling!(
        "Mana Web",
        "The lands that are tapped by Mana Web’s ability don’t produce mana"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mana Web");
    let f1 = t.battlefield(P1, "Forest");
    let f2 = t.battlefield(P1, "Forest");
    let m = t.battlefield(P1, "Mountain");
    // A Taiga could produce green too.
    let taiga = t.battlefield(P1, "Taiga");
    t.activate(P1, f1, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(f1).tapped);
    assert!(t.obj_now(f2).tapped);
    assert!(t.obj_now(taiga).tapped);
    assert!(!t.obj_now(m).tapped);
    // The lands it tapped produced no mana: only the first Forest's {G} is in the pool.
    assert_eq!(t.g.player(P1).mana_pool.total(), 1);
}

#[test]
fn your_own_lands_dont_trigger_it() {
    cr!("603.2");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mana Web");
    let f1 = t.battlefield(P0, "Forest");
    let f2 = t.battlefield(P0, "Forest");
    t.activate(P0, f1, 0, &[]).unwrap();
    t.resolve_all();
    assert!(!t.obj_now(f2).tapped);
}

#[test]
fn any_type_the_tapped_land_could_produce_counts() {
    cr!("106.7", "603.2");
    ruling!(
        "Mana Web",
        "checks which types of mana (white, blue, black, red, green, or colorless) that land could produce using any of its mana abilities, not merely the one the player just used"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mana Web");
    let taiga = t.battlefield(P1, "Taiga");
    let forest = t.battlefield(P1, "Forest");
    let mountain = t.battlefield(P1, "Mountain");
    let island = t.battlefield(P1, "Island");
    // Tapped for {R} (its first ability): it could produce {G} too.
    t.activate(P1, taiga, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(forest).tapped);
    assert!(t.obj_now(mountain).tapped);
    assert!(!t.obj_now(island).tapped);
}
