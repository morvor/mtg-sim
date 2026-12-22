//! CR 110.5b: a permanent enters the battlefield unflipped "unless a spell or ability says
//! otherwise"; CR 110.5c: it keeps that status even when it's irrelevant to it; CR 707.3: a
//! copy's copiable values are the copied information "as modified by the copy's status".
//! Homura, Human Ascendant's "When Homura dies, return it to the battlefield flipped." on a
//! permanent that is a copy of Homura returns a card that isn't a flip card: it enters
//! flipped all the same, with its normal characteristics (710.2 is about flip cards), also
//! when it enters transformed (a daybound card at night), and as a copy of a flip card it
//! has that card's flipped characteristics (the 110.5c and 707.3 examples). (mutation-2,
//! actions.rs `644:76`: the engine put any card that isn't a flip card onto the battlefield
//! unflipped, and the mutant kept a double-faced card's face as "flipped", so it never
//! transformed; its review: a card entering both flipped and transformed lost the flipped
//! status.)

use mtg_engine::object::FaceState;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const HOMURA: &str = "Homura, Human Ascendant // Homura's Essence";
const RUFFIAN: &str = "Tavern Ruffian // Tavern Smasher";

#[test]
fn a_clone_returned_flipped_enters_as_a_flipped_copy_of_homura() {
    cr!("110.5b", "707.3", "710.2");
    interp!("put-onto-the-battlefield-flipped-any-card");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    // P1's Homura (so no legend rule between the two).
    let homura = t.battlefield(P1, HOMURA);
    // Clone: "You may have this creature enter as a copy of any creature on the
    // battlefield." Twice: as it's cast, and as Homura's ability returns it.
    for _ in 0..2 {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(homura)]);
    }
    let clone = t.hand(P0, "Clone");
    t.lands(P0, "Island", 4);
    t.cast(P0, clone).go();
    t.resolve();
    let copy = t.g.current(clone);
    assert_eq!(t.obj_now(copy).chars.name, "Homura, Human Ascendant");
    assert!(!t.obj_now(copy).flipped);
    // It dies: its copied Homura ability returns the Clone card to the battlefield
    // flipped. It enters flipped, as a copy of Homura: Homura's Essence.
    t.g.destroy(copy, None);
    t.resolve_all();
    let back = t.g.current(clone);
    assert!(t.on_battlefield(back));
    assert_ne!(back, copy);
    let o = t.obj_now(back);
    assert!(o.flipped, "it enters flipped (CR 110.5b)");
    assert_eq!(o.chars.name, "Homura's Essence");
    assert_eq!(o.controller, P0);
    // Homura's Essence: "Creatures you control get +2/+2 ..."; P1's unflipped Homura is
    // still Homura.
    let bear = t.battlefield(P0, "Grizzly Bears");
    assert_eq!(t.pt(bear), (4, 4));
    assert_eq!(t.obj_now(homura).chars.name, "Homura, Human Ascendant");
}

#[test]
fn a_double_faced_card_returned_flipped_is_front_face_up_and_still_transforms() {
    cr!("110.5b", "110.5c", "702.145b");
    interp!("put-onto-the-battlefield-flipped-any-card");
    ruling!(
        "Tavern Ruffian // Tavern Smasher",
        "Double-faced permanents with daybound transform to their nightbound faces as it becomes night."
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let homura = t.battlefield(P1, HOMURA);
    let ruffian = t.battlefield(P0, RUFFIAN);
    t.settle();
    assert_eq!(t.g.day, Some(true));
    // Polymorphous Rush: "Choose a creature on the battlefield. Any number of target
    // creatures you control each become a copy of that creature until end of turn."
    t.answer_choose(P0, &[Entity::Object(homura)]);
    t.lands(P0, "Island", 3);
    let rush = t.hand(P0, "Polymorphous Rush");
    t.cast(P0, rush).target(Entity::Object(ruffian)).go();
    t.resolve_all();
    assert_eq!(t.obj_now(ruffian).chars.name, "Homura, Human Ascendant");
    // It dies as a copy of Homura: the Tavern Ruffian card returns flipped, front face up
    // (it's day), with its own characteristics.
    let copy = t.g.current(ruffian);
    t.g.destroy(copy, None);
    t.resolve_all();
    let back = t.g.current(ruffian);
    assert!(t.on_battlefield(back));
    let o = t.obj_now(back);
    assert!(o.flipped);
    assert_eq!(o.face, FaceState::Front);
    assert_eq!(o.chars.name, "Tavern Ruffian");
    assert!(o.is_creature());
    // As it becomes night, the front-face-up daybound permanent transforms. Transforming
    // doesn't change its flipped status, irrelevant to it as it is (CR 110.5c).
    t.g.set_day(false);
    t.settle();
    assert_eq!(t.obj_now(back).face, FaceState::Back);
    assert_eq!(t.obj_now(back).chars.name, "Tavern Smasher");
    assert!(t.obj_now(back).flipped);
}

#[test]
fn a_daybound_card_returned_flipped_at_night_enters_transformed_and_flipped() {
    cr!("110.5b", "110.5c", "702.145b", "707.3");
    interp!("put-onto-the-battlefield-flipped-any-card");
    ruling!(
        "Tavern Ruffian // Tavern Smasher",
        "If it is night, permanents with daybound that enter the battlefield without being cast will enter with their nightbound faces up."
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let homura = t.battlefield(P1, HOMURA);
    let ruffian = t.battlefield(P0, RUFFIAN);
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.settle();
    // Polymorphous Rush makes the Ruffian a copy of Homura until end of turn; as it becomes
    // night, the copy has no daybound and doesn't transform.
    t.answer_choose(P0, &[Entity::Object(homura)]);
    t.lands(P0, "Island", 3);
    let rush = t.hand(P0, "Polymorphous Rush");
    t.cast(P0, rush).target(Entity::Object(ruffian)).go();
    t.resolve_all();
    t.g.set_day(false);
    t.settle();
    let copy = t.g.current(ruffian);
    assert_eq!(t.obj_now(copy).chars.name, "Homura, Human Ascendant");
    // It dies: the Tavern Ruffian card returns flipped, and as it's night it enters
    // transformed (daybound): Tavern Smasher, flipped.
    t.g.destroy(copy, None);
    t.resolve_all();
    let back = t.g.current(ruffian);
    assert!(t.on_battlefield(back));
    assert_ne!(back, copy);
    let o = t.obj_now(back);
    assert_eq!(o.face, FaceState::Back);
    assert_eq!(o.chars.name, "Tavern Smasher");
    assert!(
        o.flipped,
        "entering transformed doesn't undo entering flipped"
    );
    assert_eq!(t.pt(bear), (2, 2));
    // The status, irrelevant to Tavern Smasher, becomes relevant as it becomes a copy of a
    // flip card: a copy of Homura that's flipped is Homura's Essence ("Creatures you control
    // get +2/+2 ...").
    t.answer_choose(P0, &[Entity::Object(homura)]);
    t.lands(P0, "Island", 3);
    let rush = t.hand(P0, "Polymorphous Rush");
    t.cast(P0, rush).target(Entity::Object(back)).go();
    t.resolve_all();
    assert_eq!(t.obj_now(back).chars.name, "Homura's Essence");
    assert_eq!(t.pt(bear), (4, 4));
}
