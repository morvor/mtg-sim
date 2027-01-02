//! CR 611.2b, 400.7: "for as long as this Equipment remains attached to it" ends as the
//! Equipment leaves the battlefield, whatever it was attached to as it last existed, and
//! never begins if it has left before the ability resolves. It ends as the Equipment phases
//! out, too (CR 702.26f).

use mtg_engine::testing::*;
use mtg_engine::*;

fn obj(o: ObjectId) -> Entity {
    Entity::Object(o)
}

fn name(t: &TestGame, o: ObjectId) -> String {
    t.g.obj(o).chars.name.to_string()
}

/// P0's Blade of Shared Souls: "Whenever this Equipment becomes attached to a creature, for as
/// long as this Equipment remains attached to it, you may have that creature become a copy of
/// another target creature you control.", attached to Grizzly Bears, with the ability that
/// targets Hill Giant on the stack. Returns the Blade and the Bears.
fn blade_on_bears(t: &mut TestGame) -> (ObjectId, ObjectId) {
    let blade = t.battlefield(P0, "Blade of Shared Souls");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.answer_targets(P0, &[obj(giant)]);
    t.answer_yes(P0, true);
    assert!(t.g.attach(blade, obj(bears)));
    t.settle();
    assert_eq!(t.stack_len(), 1);
    (blade, bears)
}

#[test]
fn the_copy_ends_as_the_equipment_leaves_the_battlefield() {
    cr!("611.2b", "400.7");
    // Assimilation Aegis: "that creature becomes a copy of a creature card exiled with this
    // Equipment". The Aegis destroyed, the exiled card returns too.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[obj(giant)]);
    let aegis = t.enter(P0, "Assimilation Aegis");
    t.resolve_all();
    let bears = t.battlefield(P0, "Grizzly Bears");
    assert!(t.g.attach(aegis, obj(bears)));
    t.resolve_all();
    assert_eq!(
        (name(&t, bears).as_str(), t.pt(bears)),
        ("Hill Giant", (3, 3))
    );
    t.lands(P1, "Plains", 2);
    let disenchant = t.hand(P1, "Disenchant");
    t.cast(P1, disenchant).target(aegis).go();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Assimilation Aegis"));
    assert_eq!(
        (name(&t, bears).as_str(), t.pt(bears)),
        ("Grizzly Bears", (2, 2))
    );
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
    // The Blade returned to its owner's hand.
    let mut t = TestGame::new(2);
    let (blade, bears) = blade_on_bears(&mut t);
    t.resolve_all();
    assert_eq!(name(&t, bears), "Hill Giant");
    t.lands(P1, "Island", 2);
    let echoing = t.hand(P1, "Disperse");
    t.cast(P1, echoing).target(blade).go();
    t.resolve_all();
    assert!(t.in_hand(P0, "Blade of Shared Souls"));
    assert_eq!(name(&t, bears), "Grizzly Bears");
}

#[test]
fn the_copy_never_begins_once_the_equipment_has_left() {
    cr!("611.2b", "400.7", "113.7a");
    let mut t = TestGame::new(2);
    let (blade, bears) = blade_on_bears(&mut t);
    assert!(t.g.destroy(blade, None));
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Blade of Shared Souls"));
    assert_eq!(name(&t, bears), "Grizzly Bears");
}

#[test]
fn the_copy_ends_as_the_equipment_phases_out() {
    cr!("611.2b", "702.26d", "702.26f");
    // Reality Ripple: "Target artifact, creature, or land phases out."
    let mut t = TestGame::new(2);
    let (blade, bears) = blade_on_bears(&mut t);
    t.resolve_all();
    assert_eq!(name(&t, bears), "Hill Giant");
    t.lands(P1, "Island", 2);
    let ripple = t.hand(P1, "Reality Ripple");
    t.cast(P1, ripple).target(blade).go();
    t.resolve_all();
    assert_eq!(name(&t, bears), "Grizzly Bears");
    // It phases in still attached, which isn't becoming attached.
    t.advance_to(P1, turn::Step::Upkeep);
    t.advance_to(P0, turn::Step::Upkeep);
    t.resolve_all();
    assert!(!t.g.obj(blade).phased_out);
    assert_eq!(t.g.obj(blade).attached_to, Some(obj(bears)));
    assert_eq!(name(&t, bears), "Grizzly Bears");
}
