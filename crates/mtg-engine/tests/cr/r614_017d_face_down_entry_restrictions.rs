//! CR 614.17d, 109.2a: "[Cards] in [zones] can't enter the battlefield" is about cards in
//! those zones, so a card an effect puts onto the battlefield face down is checked as it is
//! in the zone it leaves, whatever it would be on the battlefield. Yedora, Grave Gardener
//! ("... you may return it to the battlefield face down under its owner's control. It's a
//! Forest land.") can't return a creature card under Grafdigger's Cage; effects that put a
//! noncreature card onto the battlefield as a face-down creature (Magar of the Magic Strings;
//! Yarus, Roar of the Old Gods; Missy; Cybership) get past it. Manifest and cloak make the
//! card a 2/2 face-down creature card first (CR 701.40a, 701.58a), so the Cage stops them
//! (`grafdiggers_cage_makes_manifesting_from_a_library_impossible`).

use crate::r614_audit_common::*;
use mtg_engine::kwa::manifest::{put_face_down, MANIFESTED};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

#[test]
fn yedora_cant_return_a_creature_card_the_restriction_names() {
    cr!("614.17d", "109.2a");
    interp!("face-down-entry-checked-in-the-zone-it-leaves");
    ruling!(
        "Grafdigger's Cage",
        "Look at the card as it exists in your graveyard to determine whether it can enter the battlefield."
    );
    ruling!(
        "Weathered Runestone",
        "Look at the card as it exists in your graveyard or library to determine whether it can enter the battlefield."
    );
    ruling!(
        "Kunoros, Hound of Athreos",
        "Look at the card as it exists in your graveyard to determine whether it can enter the battlefield."
    );
    ruling!(
        "Soulless Jailer",
        "Putting a permanent card onto the battlefield from a graveyard is an impossible action while Soulless Jailer is on the battlefield."
    );
    supported("Yedora, Grave Gardener");
    for blocker in [
        "Grafdigger's Cage",
        "Weathered Runestone",
        "Kunoros, Hound of Athreos",
        "Soulless Jailer",
    ] {
        supported(blocker);
        let mut t = TestGame::new(2);
        t.battlefield(P1, blocker);
        t.battlefield(P0, "Yedora, Grave Gardener");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.answer_yes(P0, true);
        t.g.destroy(bears, None);
        t.resolve_all();
        let card = t.g.current(bears);
        assert_eq!(t.zone(card), Zone::Graveyard(P0), "{blocker}");
        assert!(!t.obj_now(card).face_down, "{blocker}");
    }
}

#[test]
fn yedoras_forest_enters_with_no_restriction() {
    cr!("708.2a", "708.3");
    ruling!(
        "Yedora, Grave Gardener",
        "The face-down card has no name or colors. Its only type is land, its only subtype is Forest"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Yedora, Grave Gardener");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.g.destroy(bears, None);
    t.resolve_all();
    let o = t.obj_now(bears);
    assert!(o.face_down && o.is(CardType::Land) && !o.is_creature());
}

#[test]
fn magar_puts_an_instant_card_past_restrictions_on_creature_and_permanent_cards() {
    cr!("614.17d", "109.2a");
    interp!("face-down-entry-checked-in-the-zone-it-leaves");
    for blocker in [
        "Grafdigger's Cage",
        "Weathered Runestone",
        "Kunoros, Hound of Athreos",
        "Soulless Jailer",
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, blocker);
        let magar = t.battlefield(P0, "Magar of the Magic Strings");
        t.lands(P0, "Swamp", 2);
        t.lands(P0, "Mountain", 1);
        let bolt = t.graveyard(P0, "Lightning Bolt");
        t.activate(P0, magar, 0, &[Entity::Object(bolt)]).unwrap();
        t.resolve_all();
        let o = t.obj_now(bolt);
        assert!(o.zone == Zone::Battlefield && o.face_down, "{blocker}");
        assert!(o.is_creature(), "{blocker}");
    }
}

/// Grafdigger's Cage and `source` on the battlefield; the card `name`, manifested by P0
/// (from the hand), dies. Where it ends.
fn a_manifested_card_dies(source: &str, name: &str) -> Zone {
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Grafdigger's Cage");
    t.battlefield(P0, source);
    let card = t.hand(P0, name);
    let fd = put_face_down(&mut t.g, card, P0, MANIFESTED, None).expect("manifested");
    t.g.destroy(fd, None);
    t.resolve_all();
    t.zone(t.g.current(card))
}

#[test]
fn yarus_and_missy_return_a_noncreature_card_that_died_face_down() {
    cr!("614.17d", "109.2a");
    interp!("face-down-entry-checked-in-the-zone-it-leaves");
    for source in ["Yarus, Roar of the Old Gods", "Missy"] {
        assert_eq!(a_manifested_card_dies(source, "Forest"), Zone::Battlefield);
        assert_eq!(
            a_manifested_card_dies(source, "Grizzly Bears"),
            Zone::Graveyard(P0),
            "{source}"
        );
    }
}

#[test]
fn cybership_puts_only_the_noncreature_card_onto_the_battlefield() {
    cr!("614.17d", "109.2a", "101.2");
    interp!("face-down-entry-checked-in-the-zone-it-leaves");
    ruling!(
        "Cybership",
        "Each creature turned face down this way or put onto the battlefield this way is a 2/2 Cyberman artifact creature with no name and no color."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Grafdigger's Cage");
    let ship = t.battlefield(P0, "Cybership");
    let crew = t.battlefield(P0, "Colossal Dreadmaw");
    let forest = t.library_top(P1, "Forest");
    let bears = t.library_top(P1, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    t.answer_choose(P0, &[Entity::Object(crew)]);
    t.activate(P0, ship, 0, &[]).expect("crewed");
    t.resolve_all();
    t.attack(&[(ship, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.life(P1), 12);
    let o = t.obj_now(forest);
    assert!(o.zone == Zone::Battlefield && o.face_down && o.is_creature());
    assert_eq!(t.pt(t.g.current(forest)), (2, 2));
    assert_eq!(t.zone(t.g.current(bears)), Zone::Library(P1));
}
