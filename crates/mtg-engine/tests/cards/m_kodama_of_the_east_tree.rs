//! Kodama of the East Tree (formerly hand-written; compiled by `src/oracle/patterns/with_this_ability.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn a_permanent_it_put_onto_the_battlefield_doesnt_trigger_it_again() {
    cr!("603.4");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kodama of the East Tree");
    let ogre = t.hand(P0, "Gray Ogre");
    let bear = t.hand(P0, "Grizzly Bears");
    // A 3-drop enters: put the Ogre (3) in; it doesn't trigger the ability to put the
    // Bears in.
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(ogre)]);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(bear)]);
    t.enter(P0, "Hill Giant");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Gray Ogre").len(), 1);
    assert!(t.in_hand(P0, "Grizzly Bears"));
}

#[test]
fn a_permanent_put_onto_the_battlefield_another_way_triggers_it() {
    cr!("603.4", "607.2c");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kodama of the East Tree");
    let ogre = t.hand(P0, "Gray Ogre");
    let bear = t.hand(P0, "Grizzly Bears");
    // The Ogre is put onto the battlefield by the ability; the Bears it then puts in
    // aren't (the trigger for the Ogre doesn't happen), but a Hill Giant entering on its
    // own later does trigger it again.
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(ogre)]);
    t.enter(P0, "Hill Giant");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Gray Ogre").len(), 1);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(bear)]);
    t.enter(P0, "Hill Giant");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

#[test]
fn another_kodamas_ability_triggers_for_what_this_one_put_there() {
    cr!("603.4", "607.2c");
    interp!("with-this-ability-is-this-objects-ability");
    // Two Kodamas: a permanent one of them put onto the battlefield triggers the other's
    // ability (each remembers only what its own ability did).
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kodama of the East Tree");
    t.battlefield(P0, "Kodama of the East Tree");
    let ogre = t.hand(P0, "Gray Ogre");
    let bear = t.hand(P0, "Grizzly Bears");
    // The Giant triggers both; the first to resolve puts the Ogre in, which triggers the
    // other Kodama (not the one that put it there): it puts the Bears in.
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(ogre)]);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(bear)]);
    t.enter(P0, "Hill Giant");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Gray Ogre").len(), 1);
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}
