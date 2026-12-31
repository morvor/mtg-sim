//! "All names of nonlegendary creature cards" (Spy Kit, CR 612.7) includes the names of cards
//! that aren't in the game, wherever a name is asked for.

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn with_spy_kit(t: &mut TestGame, creature: ObjectId) {
    let kit = t.battlefield(P0, "Spy Kit");
    t.lands(P0, "Wastes", 2);
    t.activate(P0, kit, 0, &[creature.into()]).unwrap();
    t.resolve_all();
}

#[test]
fn names_originally_printed_in_an_expansion_are_among_them() {
    cr!("612.7", "206.3a", "603.8");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let other = t.battlefield(P0, "Hill Giant");
    with_spy_kit(&mut t, bears);
    assert!(t.on_battlefield(bears));
    t.enter(P1, "City in a Bottle");
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
    assert!(t.on_battlefield(other));
}

/// "A creature named Hanweir Garrison": both are exiled, and as one isn't a meld card of the
/// pair, they stay there (CR 701.42b, 701.42c).
#[test]
fn a_meld_ability_finds_a_creature_with_its_partners_name() {
    cr!("612.7", "701.42b", "701.42c");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    with_spy_kit(&mut t, bears);
    let land = t.battlefield(P0, "Hanweir Battlements");
    t.lands(P0, "Mountain", 5);
    t.activate(P0, land, 2, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_exile("Hanweir Battlements") && t.in_exile("Grizzly Bears"));
}

/// The creature two cards would meld into is put elsewhere instead of entering: only a permanent
/// is represented by two cards, so the two cards are put there.
#[test]
fn a_meld_that_is_replaced_moves_two_cards() {
    cr!("614.6", "701.42a", "713.1");
    let mut t = TestGame::new(2);
    let land = t.battlefield(P0, "Hanweir Battlements");
    t.battlefield(P0, "Hanweir Garrison");
    t.battlefield(P1, "Containment Priest");
    t.lands(P0, "Mountain", 5);
    t.activate(P0, land, 2, &[]).unwrap();
    t.resolve_all();
    assert!(t
        .named_on_battlefield("Hanweir, the Writhing Township")
        .is_empty());
    assert!(t.in_exile("Hanweir Battlements") && t.in_exile("Hanweir Garrison"));
}

/// Don't Blink shuffles a creature that would enter from exile into its owner's library instead:
/// what two cards melded in exile would enter as is such a creature.
#[test]
fn a_melded_creature_would_enter_from_exile() {
    cr!("614.6", "701.42a", "701.24a");
    let mut t = TestGame::new(2);
    t.set_step(P0, turn::Step::PrecombatMain);
    let blink = t.hand(P0, "Don't Blink");
    t.lands(P0, "Island", 2);
    t.cast(P0, blink).go();
    t.resolve_all();
    let land = t.battlefield(P0, "Hanweir Battlements");
    let garrison = t.battlefield(P0, "Hanweir Garrison");
    t.lands(P0, "Mountain", 5);
    t.activate(P0, land, 2, &[]).unwrap();
    t.resolve_all();
    assert_eq!([land, garrison].map(|o| t.zone(o)), [Zone::Library(P0); 2]);
}
