//! Don't Blink (compiled; was hand-written): a replacement of entering from exile or
//! after being cast from exile (`Filter::CastFrom`), until end of turn.

use mtg_engine::events::Event;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn creatures_entering_from_exile_are_shuffled_into_their_libraries() {
    cr!("614.1a");
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Island", 2);
    let s = t.hand(P0, "Don't Blink");
    t.cast(P0, s).go();
    t.resolve();
    let lib = t.library_size(P1);
    t.lands(P0, "Plains", 1);
    let cs = t.hand(P0, "Cloudshift");
    // Cloudshift targets a creature you control: flicker P0's own.
    let mine = t.battlefield(P0, "Hill Giant");
    t.cast(P0, cs).target(mine).go();
    t.resolve();
    assert!(t.named_on_battlefield("Hill Giant").is_empty());
    assert_eq!(t.library_size(P0), 31);
    assert_eq!(t.library_size(P1), lib);
    assert!(t.on_battlefield(bear));
}

#[test]
fn a_creature_spell_cast_from_the_hand_enters() {
    cr!("614.1a");
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 2);
    let s = t.hand(P0, "Don't Blink");
    t.cast(P0, s).go();
    t.resolve();
    // A creature cast from the hand, not from exile, enters.
    t.lands(P0, "Forest", 2);
    let b = t.hand(P0, "Grizzly Bears");
    t.cast(P0, b).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

#[test]
fn a_creature_spell_cast_from_exile_is_shuffled_in() {
    cr!("614.1a", "608.3", "701.24a");
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 2);
    let s = t.hand(P0, "Don't Blink");
    t.cast(P0, s).go();
    t.resolve();
    // Misthollow Griffin: "You may cast this card from exile."
    t.lands(P0, "Island", 4);
    let g = t.exile(P0, "Misthollow Griffin");
    t.cast(P0, g).go();
    t.resolve();
    assert!(t.named_on_battlefield("Misthollow Griffin").is_empty());
    assert_eq!(t.library_size(P0), 31);
    // It's in its owner's library, which was shuffled.
    let library = Zone::Library(P0);
    assert_eq!(t.g.find_in_zone(library, "Misthollow Griffin").len(), 1);
    assert!(t
        .g
        .turn_events
        .iter()
        .any(|e| matches!(e, Event::Shuffled { player: P0 })));
}

/// Resolves Don't Blink for P0.
fn dont_blink(t: &mut TestGame) {
    t.lands(P0, "Island", 2);
    let s = t.hand(P0, "Don't Blink");
    t.cast(P0, s).go();
    t.resolve();
}

/// Puts `card`, in exile, onto the battlefield under `p`'s control, as an effect would.
fn enter_from_exile(t: &mut TestGame, p: PlayerId, card: ObjectId) -> Option<ObjectId> {
    t.g.move_object_ev(mtg_engine::replacement::MoveEv {
        obj: card,
        to: mtg_engine::object::Zone::Battlefield,
        pos: mtg_engine::ability::LibraryPosition::Top,
        cause: mtg_engine::events::MoveCause::Effect,
        by: Some(p),
        etb: mtg_engine::replacement::EtbInfo {
            controller: Some(p),
            ..Default::default()
        },
        source: None,
    })
}

#[test]
fn a_noncreature_card_that_would_enter_from_exile_as_a_creature_is_shuffled_in() {
    // "Creatures" are the objects as they would exist on the battlefield (CR 614.12; as
    // for Containment Priest, whose ruling exiles a noncreature card entering as a
    // creature under March of the Machines).
    cr!("614.12", "614.1a");
    interp!("would-enter-checks-the-permanent-as-it-would-exist");
    for march in [false, true] {
        let mut t = TestGame::new(2);
        if march {
            // "Each noncreature artifact is an artifact creature ..." (permanents only).
            t.battlefield(P1, "March of the Machines");
        }
        dont_blink(&mut t);
        let lib = t.library_size(P0);
        let stone = t.exile(P0, "Mind Stone");
        assert!(!t.obj_now(stone).is_creature());
        enter_from_exile(&mut t, P0, stone);
        t.settle();
        assert_eq!(
            t.named_on_battlefield("Mind Stone").len(),
            usize::from(!march),
            "march {march}"
        );
        assert_eq!(
            t.library_size(P0),
            lib + usize::from(march),
            "march {march}"
        );
    }
}

#[test]
fn a_creature_card_that_would_enter_from_exile_as_a_noncreature_isnt() {
    cr!("614.12", "614.1a");
    interp!("would-enter-checks-the-permanent-as-it-would-exist");
    // Heliod, Sun-Crowned is a creature card in exile, but with P0's devotion to white
    // less than five it isn't a creature on the battlefield; Grizzly Bears is.
    for (name, shuffled) in [("Heliod, Sun-Crowned", false), ("Grizzly Bears", true)] {
        let mut t = TestGame::new(2);
        dont_blink(&mut t);
        let lib = t.library_size(P0);
        let card = t.exile(P0, name);
        assert!(t.obj_now(card).is_creature(), "{name} in exile");
        let now = enter_from_exile(&mut t, P0, card);
        t.settle();
        assert_eq!(
            t.named_on_battlefield(name).len(),
            usize::from(!shuffled),
            "{name}"
        );
        assert_eq!(t.library_size(P0), lib + usize::from(shuffled), "{name}");
        if !shuffled {
            assert!(!t.obj_now(now.unwrap()).is_creature());
        }
    }
}
