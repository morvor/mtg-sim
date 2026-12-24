//! Kodama of the East Tree (formerly hand-written; compiled by `src/oracle/patterns/with_this_ability.rs`).

use mtg_engine::card::card;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn a_permanent_it_put_onto_the_battlefield_doesnt_trigger_it_again() {
    cr!("603.4");
    let mut t = TestGame::new(2);
    let kodama = t.battlefield(P0, "Kodama of the East Tree");
    let ogre = t.hand(P0, "Gray Ogre");
    t.hand(P0, "Grizzly Bears");
    // A 3-drop enters: put the Ogre (3) in; it doesn't trigger the ability to put the
    // Bears in.
    t.enter(P0, "Hill Giant");
    t.settle();
    assert_eq!(trigger_sources(&t), [kodama]);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(ogre)]);
    t.resolve();
    assert_eq!(t.named_on_battlefield("Gray Ogre").len(), 1);
    assert!(trigger_sources(&t).is_empty());
    assert!(t.in_hand(P0, "Grizzly Bears"));
}

#[test]
fn a_lotus_vale_it_put_onto_the_battlefield_doesnt_trigger_it_again() {
    cr!("603.4", "614.6");
    // Lotus Vale: "If this land would enter, sacrifice two untapped lands instead. If you do,
    // put this land onto the battlefield." Its entering is still Kodama's doing, as modified:
    // the Ornithopter isn't put onto the battlefield too.
    assert!(card("Lotus Vale").is_fully_supported());
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kodama of the East Tree");
    t.lands(P0, "Forest", 2);
    let vale = t.hand(P0, "Lotus Vale");
    t.hand(P0, "Ornithopter");
    t.enter(P0, "Hill Giant");
    t.settle();
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(vale)]);
    t.resolve();
    assert_eq!(t.named_on_battlefield("Lotus Vale").len(), 1);
    assert!(trigger_sources(&t).is_empty());
    assert!(t.in_hand(P0, "Ornithopter"));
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

/// The sources of the triggered abilities on the stack, bottom first.
fn trigger_sources(t: &TestGame) -> Vec<ObjectId> {
    t.g.stack
        .iter()
        .filter_map(|id| match t.g.obj(*id).stack.as_deref().map(|s| &s.kind) {
            Some(mtg_engine::object::StackKind::Triggered { source, .. }) => Some(*source),
            _ => None,
        })
        .collect()
}

#[test]
fn another_kodamas_ability_triggers_for_what_this_one_put_there() {
    cr!("603.4", "607.2c");
    interp!("with-this-ability-is-this-objects-ability");
    // Two Kodamas (Mirror Gallery: "The "legend rule" doesn't apply."): a permanent one of
    // them put onto the battlefield triggers the other's ability, not its own (each remembers
    // only what its own ability did).
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mirror Gallery");
    let k1 = t.battlefield(P0, "Kodama of the East Tree");
    let k2 = t.battlefield(P0, "Kodama of the East Tree");
    let ogre = t.hand(P0, "Gray Ogre");
    t.hand(P0, "Grizzly Bears");
    t.enter(P0, "Hill Giant");
    t.settle();
    // The Giant triggers both.
    let sources = trigger_sources(&t);
    assert_eq!(sources.len(), 2);
    let top = sources[1];
    let other = if top == k1 { k2 } else { k1 };
    // The top one resolves: it puts the Ogre onto the battlefield.
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(ogre)]);
    t.resolve();
    t.settle();
    assert_eq!(t.named_on_battlefield("Gray Ogre").len(), 1);
    // The Ogre triggers only the other Kodama: its ability for the Giant is still waiting,
    // and its new one for the Ogre is on top.
    assert_eq!(trigger_sources(&t), vec![other, other]);
    assert!(t.on_battlefield(k1) && t.on_battlefield(k2));
}
