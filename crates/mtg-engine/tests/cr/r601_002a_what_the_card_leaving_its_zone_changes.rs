//! CR 601.2a: the card is on the stack before its targets are chosen and its costs paid. The
//! legal actions offer a spell for what's possible then, with one card fewer in the hand or
//! graveyard it's cast from, whatever reads that zone.

use crate::r506_common::{bf, custom_card};
use crate::r601_audit_common::*;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::*;

/// Whether `card` is offered to P0 with `method`, which must be so exactly if casting it works.
fn cast_as_offered(
    t: &mut TestGame,
    card: ObjectId,
    method: CastMethod,
    at: &[ObjectId],
    what: &str,
) -> bool {
    let offered = can_cast(t, P0, card, method.clone());
    let mut cast = t.cast(P0, card).method(method);
    for o in at {
        cast = cast.target(*o);
    }
    assert_eq!(cast.try_go().is_ok(), offered, "{what}: offered {offered}");
    offered
}

/// Strangling Soot ("Destroy target creature with toughness 3 or less.") has a black mana symbol
/// that Umbra Stalker counts while the card is in its controller's graveyard, not once it's cast
/// from there.
#[test]
fn umbra_stalker_is_smaller_once_strangling_soot_has_left_the_graveyard() {
    cr!("601.2a", "601.2c", "604.3");
    supported("Umbra Stalker");
    supported("Strangling Soot");
    for (others, legal) in [(2, true), (3, true), (4, false)] {
        let mut t = TestGame::new(2);
        let stalker = t.battlefield(P0, "Umbra Stalker");
        for _ in 0..others {
            t.graveyard(P0, "Blood Pet");
        }
        let soot = t.graveyard(P0, "Strangling Soot");
        t.lands(P0, "Mountain", 6);
        assert_eq!(t.pt(stalker), (others + 1, others + 1));
        let flashback = options(&mut t, P0, soot)
            .into_iter()
            .map(|o| o.method)
            .find(|m| *m != CastMethod::Normal)
            .expect("flashback");
        let what = format!("{others} other black symbols");
        let cast = cast_as_offered(&mut t, soot, flashback, &[stalker], &what);
        assert_eq!(cast, legal, "{what}");
        if cast {
            assert_eq!(t.pt(stalker), (others, others));
            t.resolve_all();
            assert!(!t.on_battlefield(stalker));
        }
    }
}

/// Tasigur, the Golden Fang ({5}{B}, delve), a Blood Pet to sacrifice for {B}, and four other cards
/// in the graveyard: it can be cast only if the Pet's card gets there too, to be the fifth.
fn tasigur(t: &mut TestGame) -> (ObjectId, ObjectId) {
    supported("Tasigur, the Golden Fang");
    supported("Blood Pet");
    let pet = t.battlefield(P0, "Blood Pet");
    for _ in 0..4 {
        t.graveyard(P0, "Shock");
    }
    (t.hand(P0, "Tasigur, the Golden Fang"), pet)
}

/// Permanents that replace moves, and some that only set a maximum hand size.
#[test]
fn a_replaced_move_decides_whether_delve_can_be_paid() {
    cr!("601.2g", "601.2h", "614.6", "702.66a");
    for (name, controller, payable) in [
        ("Rest in Peace", P1, false),
        ("Leyline of the Void", P1, false),
        ("Leyline of the Void", P0, true),
        ("Wheel of Sun and Moon", P1, false),
        ("Dryad Militant", P1, true),
        ("Reliquary Tower", P0, true),
        ("Recycle", P0, true),
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        let id = t.battlefield(controller, name);
        if name == "Wheel of Sun and Moon" {
            assert!(t.g.attach(id, Entity::Player(P0)));
        }
        let (tasigur, _) = tasigur(&mut t);
        let cast = cast_as_offered(&mut t, tasigur, CastMethod::Normal, &[], name);
        assert_eq!(cast, payable, "{name}");
    }
}

/// An effect that has the Pet exiled instead as long as its controller has a card in hand doesn't
/// apply any more once Tasigur, the last one, is on the stack.
#[test]
fn a_replaced_move_that_depends_on_the_hand_is_judged_without_the_card() {
    cr!("601.2a", "601.2g", "611.3a", "614.6", "702.66a");
    for (condition, others, payable) in [
        ("As long as you have a card in hand, if", 0, true),
        ("As long as you have a card in hand, if", 1, false),
        ("If", 0, false),
    ] {
        let mut t = TestGame::new(2);
        let text = format!("{condition} a creature would die, exile it instead.");
        bf(
            &mut t,
            P0,
            custom_card("Test Shroud", "Enchantment", None, &text),
        );
        let (tasigur, pet) = tasigur(&mut t);
        for _ in 0..others {
            t.hand(P0, "Darksteel Colossus");
        }
        let what = format!("{text} {others} other cards in hand");
        let cast = cast_as_offered(&mut t, tasigur, CastMethod::Normal, &[], &what);
        assert_eq!(cast, payable, "{what}");
        if cast {
            assert_eq!(t.zone(tasigur), Zone::Stack);
            assert_eq!(t.zone(pet), Zone::Exile);
            assert!(t.g.player(P0).graveyard.is_empty());
        }
    }
}

/// Wilt in the Heat ({2}{R}{W}) "costs {2} less to cast if one or more cards left your graveyard
/// this turn". Its cost is determined once it has left the graveyard Snapcaster Mage gives it
/// flashback in, so {R}{W} is enough. It isn't if it's cast from a hand or, with Coram, from the
/// graveyard of its caster's opponent, unless another card left the caster's.
#[test]
fn wilt_in_the_heat_is_a_card_that_left_your_graveyard() {
    cr!("601.2a", "601.2f", "702.34a");
    for name in [
        "Wilt in the Heat",
        "Snapcaster Mage",
        "Coram, the Undertaker",
    ] {
        supported(name);
    }
    for (from, another_left, mountains, plains, legal) in [
        (Zone::Graveyard(P0), false, 1, 0, false),
        (Zone::Graveyard(P0), false, 1, 1, true),
        (Zone::Graveyard(P1), false, 1, 1, false),
        (Zone::Graveyard(P1), false, 2, 2, true),
        (Zone::Graveyard(P1), true, 1, 1, true),
        (Zone::Hand(P0), false, 1, 1, false),
        (Zone::Hand(P0), true, 1, 1, true),
    ] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let wilt = match from {
            Zone::Graveyard(P0) => {
                let card = t.graveyard(P0, "Wilt in the Heat");
                let mage = t.hand(P0, "Snapcaster Mage");
                t.lands(P0, "Island", 2);
                t.cast(P0, mage).go();
                t.resolve_all();
                card
            }
            Zone::Graveyard(_) => {
                t.battlefield(P0, "Coram, the Undertaker");
                t.library_top(P1, "Wilt in the Heat");
                t.g.mill(P1, 1)[0]
            }
            _ => t.hand(P0, "Wilt in the Heat"),
        };
        if another_left {
            let shock = t.graveyard(P0, "Shock");
            t.g.move_object(shock, Zone::Exile, events::MoveCause::Effect, None);
        }
        t.lands(P0, "Mountain", mountains);
        t.lands(P0, "Plains", plains);
        let what = format!("{from:?}, another left: {another_left}, {mountains} Mountains");
        assert_eq!(t.zone(wilt), from);
        let method = options(&mut t, P0, wilt).pop().expect(&what).method;
        let cast = cast_as_offered(&mut t, wilt, method, &[bears], &what);
        assert_eq!(cast, legal, "{what}");
        if cast {
            // {R}{W} or {2}{R}{W}: all of them.
            assert_eq!(untapped_lands(&t, P0), 0, "{what}");
        }
    }
}
