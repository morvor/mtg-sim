//! Magar of the Magic Strings (formerly hand-written; compiled by
//! `src/oracle/patterns/noted_name_face_down.rs`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn setup(t: &mut TestGame) -> ObjectId {
    let magar = t.battlefield(P0, "Magar of the Magic Strings");
    t.lands(P0, "Swamp", 2);
    t.lands(P0, "Mountain", 1);
    let bolt = t.graveyard(P0, "Lightning Bolt");
    t.activate(P0, magar, 0, &[Entity::Object(bolt)]).unwrap();
    t.resolve_all();
    t.g.current(bolt)
}

#[test]
fn the_card_becomes_a_face_down_3_3_that_casts_copies_of_itself() {
    cr!("707.14", "708.2");
    ruling!(
        "Magar of the Magic Strings",
        "It has no name, no mana cost, no creature types"
    );
    let mut t = TestGame::new(2);
    let fd = setup(&mut t);
    assert!(t.on_battlefield(fd) && t.obj(fd).face_down);
    assert_eq!(t.pt(fd), (3, 3));
    assert!(t.obj(fd).chars.name.is_empty());
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    // Create the copy, cast it, and aim it at P1.
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.attack(&[(fd, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 20 - 3 - 3);
    // The card itself is still on the battlefield face down.
    assert!(t.on_battlefield(fd));
}

#[test]
fn leaving_the_battlefield_exiles_it() {
    cr!("614.1a");
    ruling!(
        "Magar of the Magic Strings",
        "the card is exiled and remains in exile"
    );
    let mut t = TestGame::new(2);
    let fd = setup(&mut t);
    t.g.destroy(fd, None);
    t.resolve_all();
    assert!(t.in_exile("Lightning Bolt"));
}

#[test]
fn each_face_down_permanent_copies_its_own_noted_card() {
    cr!("707.14");
    // Two activations: the face-down Lightning Bolt copies Lightning Bolt and the
    // face-down Divination copies Divination, each the card it was.
    let mut t = TestGame::new(2);
    let bolt = setup(&mut t);
    let magar = t.named_on_battlefield("Magar of the Magic Strings")[0];
    t.g.untap(magar);
    t.lands(P0, "Swamp", 2);
    t.lands(P0, "Mountain", 1);
    let div = t.graveyard(P0, "Divination");
    t.activate(P0, magar, 0, &[Entity::Object(div)]).unwrap();
    t.resolve_all();
    let div = t.g.current(div);
    assert!(t.on_battlefield(div) && t.obj(div).face_down);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    // Only the face-down Divination attacks: its copy is Divination (draw two).
    let hand = t.hand_size(P0);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.attack(&[(div, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 20 - 3);
    assert_eq!(t.hand_size(P0), hand + 2);
    assert!(t.on_battlefield(bolt));
    // Next turn only the face-down Lightning Bolt attacks: its copy is Lightning Bolt.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    let hand = t.hand_size(P0);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.attack(&[(bolt, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 20 - 3 - 3 - 3);
    assert_eq!(t.hand_size(P0), hand);
}
