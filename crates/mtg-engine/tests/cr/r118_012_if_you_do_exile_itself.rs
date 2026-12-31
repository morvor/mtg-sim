//! CR 118.12: "you may exile this card from your graveyard. If you do, ..." is a cost its
//! controller can't pay once the card has left the graveyard (CR 118.3), so nothing follows,
//! and nothing else the cost asks for is done. ("You may exile your hand. If you do" is one
//! they can pay with an empty hand.)

use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0 casts an Eldrazi Devastator with `card` in the graveyard, whose ability triggers; the
/// card moves to `to` in response, if given, and the ability resolves, P0 saying yes. P1 has a
/// Hill Giant. Returns the game, the card and the Giant.
fn devastator(card: &str, to: Option<Zone>) -> (TestGame, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let giant = t.battlefield(P1, "Hill Giant");
    let c = t.graveyard(P0, card);
    t.lands(P0, "Wastes", 8);
    let d = t.hand(P0, "Eldrazi Devastator");
    t.cast(P0, d).go();
    t.settle();
    assert_eq!(t.stack_len(), 2, "the spell and the ability");
    if let Some(z) = to {
        t.g.move_object(c, z, MoveCause::Effect, None);
    }
    t.answer_yes(P0, true);
    t.resolve_all();
    (t, c, giant)
}

#[test]
fn a_card_that_left_the_graveyard_cant_be_exiled_from_it() {
    cr!("118.3", "118.12", "603.12");
    for (card, z) in [
        // "... If you do, this card deals 5 damage to each creature."
        ("Kozilek's Return", Zone::Graveyard(P1)),
        // "... When you do, return each nonland permanent you don't control to its owner's hand."
        ("Ugin's Binding", Zone::Hand(P1)),
    ] {
        let (t, c, g) = devastator(card, None);
        assert_eq!((t.zone(c), t.zone(g)), (Zone::Exile, z), "{card}");
        for to in [Zone::Hand(P0), Zone::Library(P0), Zone::Exile] {
            let (t, c, g) = devastator(card, Some(to));
            assert_eq!(t.zone(c), to, "{card}");
            assert!(t.on_battlefield(g), "{card}: nothing was exiled");
        }
    }
}

#[test]
fn no_evidence_is_collected_for_a_card_that_left() {
    cr!("118.3", "118.12", "608.2d");
    // Lamplight Phoenix: "When this creature dies, you may exile it and collect evidence 4. If
    // you do, return this card to the battlefield tapped." P0 has a Hill Giant card (mana
    // value 4) to exile, and says yes.
    for to in [
        None,
        Some(Zone::Hand(P0)),
        Some(Zone::Library(P0)),
        Some(Zone::Exile),
    ] {
        let mut t = TestGame::new(2);
        let phoenix = t.battlefield(P0, "Lamplight Phoenix");
        let giant = t.graveyard(P0, "Hill Giant");
        t.g.destroy(phoenix, None);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        if let Some(z) = to {
            let card = t.g.current(phoenix);
            t.g.move_object(card, z, MoveCause::Effect, None);
        }
        t.answer_yes(P0, true);
        t.resolve_all();
        let (card, evidence) = match to {
            None => (Zone::Battlefield, Zone::Exile),
            Some(z) => (z, Zone::Graveyard(P0)),
        };
        assert_eq!(t.zone(t.g.current(phoenix)), card, "{to:?}");
        assert_eq!(t.zone(giant), evidence, "{to:?}: {}", t.dump_log());
    }
}
