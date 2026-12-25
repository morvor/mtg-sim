//! CR 608.2h: an effect that needs information from the object a trigger event was about
//! uses its last known information once that object has left the zone it was expected
//! in, also when it went to a hidden zone (a library, another player's hand), where
//! the ability can't find it (CR 400.7, 603.6).

use super::r603_audit_common::supported;
use super::r703_common::run_effect;
use mtg_engine::ability::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0 controls Narci, Fable Singer and History of Benalia (owned by `owner`), whose
/// final chapter ability is on the stack; the Saga is then moved to `to`.
fn narci_with_saga_moved(owner: PlayerId, to: Zone) -> TestGame {
    supported("Narci, Fable Singer");
    supported("History of Benalia");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Narci, Fable Singer");
    let saga = t.battlefield(owner, "History of Benalia");
    if owner != P0 {
        run_effect(
            &mut t,
            P0,
            None,
            Effect::GainControl {
                what: Sel::Target(0),
                who: PlayerRef::You,
                duration: Duration::Permanent,
            },
            &[Entity::Object(saga)],
        );
    }
    t.g.objects[saga.0 as usize].counters.clear();
    t.g.add_counters(Entity::Object(saga), "lore", 2, None);
    t.resolve_all();
    t.g.add_counters(Entity::Object(saga), "lore", 1, None);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.g.move_object(saga, to, events::MoveCause::Effect, Some(P0))
        .unwrap();
    t.g.flush_events();
    t.resolve_all();
    // The chapter ability resolved all the same (CR 113.7a): P0's two Knights got +2/+1.
    let knights = t.named_on_battlefield("Knight Token");
    assert_eq!(knights.len(), 2, "{}", t.dump_log());
    for k in knights {
        assert_eq!(t.pt(k), (4, 3), "{}", t.dump_log());
    }
    t
}

#[test]
fn narci_reads_the_mana_value_of_a_saga_put_into_a_library() {
    cr!("608.2h", "113.7a", "715.2d");
    ruling!(
        "History of Benalia",
        "if the Saga gains or loses counters, or if it leaves the battlefield"
    );
    // The Saga is put on top of its owner's library while its final chapter ability is on
    // the stack. Narci's ability triggers as that ability resolves; X is the Saga's mana
    // value as it last existed on the battlefield, 3, though the card is now hidden.
    let t = narci_with_saga_moved(P0, Zone::Library(P0));
    assert_eq!((t.life(P0), t.life(P1)), (23, 17), "{}", t.dump_log());
}

#[test]
fn narci_reads_the_mana_value_of_a_stolen_saga_returned_to_its_owners_hand() {
    cr!("608.2h", "113.7a", "715.2d");
    // A Saga P0 controls and P1 owns is returned to P1's hand, hidden from P0.
    let t = narci_with_saga_moved(P1, Zone::Hand(P1));
    assert_eq!((t.life(P0), t.life(P1)), (23, 17), "{}", t.dump_log());
}

/// A context whose trigger event was about `obj` (with `lki` as its last known
/// information), as an ability that triggered on it resolves.
fn event_ctx(obj: ObjectId, lki: Option<ObjectId>) -> eval::Ctx {
    let mut c = eval::Ctx::new(None, P0);
    c.event = Some(object::EventInfo {
        object: Some(obj),
        lki,
        ..Default::default()
    });
    c
}

#[test]
fn aggregates_over_the_trigger_object_use_its_last_known_information() {
    cr!("608.2h", "400.7");
    // Grizzly Bears (a 2/2 creature with mana value 2) is put into its owner's library,
    // hidden from the ability's controller: "the number of card types among it", "the
    // greatest mana value among it" and "the number of those objects" read the Bears as
    // they last existed on the battlefield, as power and mana value do.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let card =
        t.g.move_object(
            bears,
            Zone::Library(P0),
            events::MoveCause::Effect,
            Some(P0),
        )
        .unwrap();
    t.g.flush_events();
    // The event's object is the card in the library; its last known information is the
    // permanent.
    let ctx = event_ctx(card, Some(bears));
    assert_eq!(
        t.g.eval_value(&Value::ManaValueOf(Box::new(Sel::TriggerObject)), &ctx),
        2
    );
    let v = |v: Value| t.g.eval_value(&v, &ctx);
    let card_types = v(Value::DistinctAmong(
        Among::CardTypes,
        Box::new(Sel::TriggerObject),
    ));
    let greatest_mana_value = v(Value::Extreme(
        Box::new(Value::ManaValueOf(Box::new(Sel::Var(vars::TESTED)))),
        Box::new(Sel::TriggerObject),
        true,
    ));
    let count = v(Value::CountSel(Box::new(Sel::TriggerObject)));
    assert_eq!((card_types, greatest_mana_value, count), (1, 2, 1));
}

#[test]
fn a_card_that_was_never_public_isnt_read() {
    cr!("608.2h", "400.2");
    // An event about a card in P1's hand (it was drawn there: never public, no last known
    // information): an ability P0 controls can't find it, and doesn't read it either.
    let mut t = TestGame::new(2);
    let card = t.hand(P1, "Grizzly Bears");
    let ctx = event_ctx(card, None);
    assert!(t.g.info_sel(&Sel::TriggerObject, &ctx).is_empty());
    assert_eq!(
        t.g.eval_value(&Value::ManaValueOf(Box::new(Sel::TriggerObject)), &ctx),
        0
    );
    assert_eq!(
        t.g.eval_value(&Value::CountSel(Box::new(Sel::TriggerObject)), &ctx),
        0
    );
    // Its controller (P1's own ability) sees it.
    let mut own = ctx.clone();
    own.controller = P1;
    assert_eq!(
        t.g.eval_value(&Value::ManaValueOf(Box::new(Sel::TriggerObject)), &own),
        2
    );
}

#[test]
fn a_revealed_card_in_an_opponents_hand_is_read() {
    cr!("608.2h", "701.20a");
    // Telepathy ("Your opponents play with their hands revealed."): the card in P1's hand,
    // which an ability P0 controls can't find there, is known to every player, so its
    // information is read without last known information.
    supported("Telepathy");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Telepathy");
    let card = t.hand(P1, "Grizzly Bears");
    t.settle();
    let ctx = event_ctx(card, None);
    assert_eq!(
        t.g.eval_value(&Value::ManaValueOf(Box::new(Sel::TriggerObject)), &ctx),
        2
    );
    assert_eq!(
        t.g.eval_value(&Value::CountSel(Box::new(Sel::TriggerObject)), &ctx),
        1
    );
}

/// The same of a group: The Skullspore Nexus, "Whenever one or more nontoken creatures you
/// control die, create a green Fungus Dinosaur creature token with base power and toughness
/// each equal to the total power of those creatures."
#[test]
fn the_total_power_of_the_creatures_that_died_is_the_power_they_had() {
    cr!("603.10a", "608.2h", "731.3c");
    ruling!(
        "The Skullspore Nexus",
        "Use the power of the nontoken creatures that died as they last existed on the battlefield"
    );
    let size_after = |board: &dyn Fn(&mut TestGame)| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "The Skullspore Nexus");
        board(&mut t);
        t.lands(P0, "Plains", 4);
        let wrath = t.hand(P0, "Wrath of God");
        t.cast(P0, wrath).go();
        t.resolve_all();
        let made = t.named_on_battlefield("Fungus Dinosaur Token");
        assert_eq!(made.len(), 1, "{}", t.dump_log());
        t.pt(made[0])
    };
    // Grizzly Bears with a +1/+1 counter, and a Memnite with Bonesplitter.
    let one_and_one = |t: &mut TestGame| {
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.g.add_counters(Entity::Object(bears), "+1/+1", 1, None);
        let memnite = t.battlefield(P0, "Memnite");
        let splitter = t.battlefield(P0, "Bonesplitter");
        assert!(t.g.attach(splitter, Entity::Object(memnite)));
    };
    assert_eq!(size_after(&one_and_one), (6, 6));
    // Hanweir, the Writhing Township (7/4), melded of a 2/3 creature card and a land card, is
    // one creature.
    let melded = |t: &mut TestGame| {
        let cards = ["Hanweir Garrison", "Hanweir Battlements"].map(|c| t.exile(P0, c));
        let whole = card("Hanweir, the Writhing Township");
        merge::meld(&mut t.g, cards[0], cards[1], whole, P0).expect("melded");
    };
    assert_eq!(size_after(&melded), (7, 7));
}
