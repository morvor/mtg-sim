//! Dead Ringers (formerly hand-written; compiled by `src/oracle/patterns/share_a_color_groups.rs`): destroys the two targets
//! only if they're exactly the same colors.

use mtg_engine::testing::*;
use mtg_engine::*;

fn ringers(t: &mut TestGame, a: ObjectId, b: ObjectId) {
    t.lands(P0, "Swamp", 5);
    let s = t.hand(P0, "Dead Ringers");
    t.cast(P0, s).targets(&[a.into(), b.into()]).go();
    t.resolve();
}

#[test]
fn same_colors_are_destroyed() {
    cr!("608.2b", "701.8a");
    ruling!(
        "Dead Ringers",
        "Both of the target creatures must be exactly the same color"
    );
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Llanowar Elves");
    ringers(&mut t, a, b);
    assert!(!t.on_battlefield(a));
    assert!(!t.on_battlefield(b));
    assert_eq!(t.graveyard_size(P1), 2);
}

#[test]
fn different_colors_do_nothing() {
    cr!("608.2b");
    ruling!(
        "Dead Ringers",
        "If they differ in any way, you can still cast the spell, but it does not do anything"
    );
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Grizzly Bears");
    // Green and white: has a color the other doesn't.
    let b = t.battlefield(P1, "Watchwolf");
    ringers(&mut t, a, b);
    assert!(t.on_battlefield(a));
    assert!(t.on_battlefield(b));
}

#[test]
fn an_illegal_target_means_nothing_is_destroyed() {
    // The colors of a target that became illegal can't be determined, so the destruction,
    // which depends on comparing them, doesn't happen.
    cr!("608.2b");
    interp!("comparison-with-an-illegal-target-fails");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Llanowar Elves");
    t.lands(P0, "Swamp", 5);
    let s = t.hand(P0, "Dead Ringers");
    t.cast(P0, s).targets(&[a.into(), b.into()]).go();
    // The Elves leave before Dead Ringers resolves.
    t.lands(P1, "Island", 1);
    let bounce = t.hand(P1, "Unsummon");
    t.cast(P1, bounce).target(b).go();
    t.resolve();
    assert!(t.in_hand(P1, "Llanowar Elves"));
    t.resolve();
    assert!(t.on_battlefield(a));
}

#[test]
fn two_colorless_creatures_are_the_same_colors() {
    cr!("105.2c", "701.8a");
    ruling!("Dead Ringers", "Both being colorless is also okay");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Ulamog's Crusher");
    let b = t.battlefield(P1, "Ulamog's Crusher");
    ringers(&mut t, a, b);
    assert!(!t.on_battlefield(a));
    assert!(!t.on_battlefield(b));
    assert_eq!(t.graveyard_size(P1), 2);
}

#[test]
fn they_cant_be_regenerated() {
    cr!("701.19c", "701.8a");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    // "{1}{G}: Regenerate this creature."
    let ape = t.battlefield(P1, "Gorilla Chieftain");
    t.lands(P1, "Forest", 4);
    t.activate(P1, ape, 0, &[]).unwrap();
    t.resolve_all();
    // Its shield saves it from being destroyed otherwise ...
    t.g.destroy(ape, None);
    t.settle();
    assert!(t.on_battlefield(ape));
    // ... but another one isn't applied to Dead Ringers' destruction.
    t.activate(P1, ape, 0, &[]).unwrap();
    t.resolve_all();
    ringers(&mut t, bears, ape);
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    assert!(t.in_graveyard(P1, "Gorilla Chieftain"));
}
