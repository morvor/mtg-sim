//! CR 734.1's exceptions: "Players may not reverse actions that moved cards to a library,
//! moved cards from a library to any zone other than the stack, caused a library to be
//! shuffled, or caused cards from a library to be revealed." The engine reverses an
//! illegal action by restoring the whole game, then performs those library actions again,
//! with the whole of the mana abilities that did them (`reversal.rs`, register entries
//! `illegal-action-reversal-restores-libraries`, `reversal-undoes-mana-abilities`); a cost's
//! library actions are paid after everything that can make the action illegal, so only
//! replacement effects, rules applied in the middle of a payment and triggered mana
//! abilities make them while an action can still turn out illegal. Which fully supported
//! cards can reach the exceptions (through replacement effects, and rules the engine
//! applies in the middle of a payment) is checked on every test run by
//! `r733_001_reversal_reachability.rs`; `r733_001_kept_library_actions.rs` tests what a
//! reversal keeps.

use crate::r506_common::custom_card;
use mtg_engine::events::Event;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn library_costs_are_paid_after_every_other_cost() {
    cr!("601.2h", "602.2b");
    interp!("illegal-action-reversal-restores-libraries");
    let mut t = TestGame::new(2);
    // "{B}, Pay 1 life, Mill a card, Discard a card, Sacrifice ~: Destroy target creature."
    let concoction = t.battlefield(P0, "Sinister Concoction");
    t.lands(P0, "Swamp", 1);
    let discard = t.hand(P0, "Grizzly Bears");
    let bear = t.battlefield(P1, "Grizzly Bears");
    let top = t.g.library_top(P0).unwrap();
    let start = t.g.turn_events.len();
    t.activate(P0, concoction, 0, &[Entity::Object(bear)])
        .expect("activates");
    let events = &t.g.turn_events[start..];
    let pos = |f: &dyn Fn(&Event) -> bool| events.iter().position(f);
    let moved = |id: ObjectId| {
        pos(&|e| matches!(e, Event::ZoneChange { old, to: Zone::Graveyard(_), .. } if *old == id))
    };
    let life = pos(&|e| matches!(e, Event::LifeLost { player, amount: 1 } if *player == P0));
    let (discarded, sacrificed, milled) = (moved(discard), moved(concoction), moved(top));
    assert!(life.is_some() && discarded.is_some() && sacrificed.is_some());
    // The mill (moving a card from the library to a public zone) is paid last.
    assert!(milled > life && milled > discarded && milled > sacrificed);
    assert_eq!(t.g.player(P0).graveyard.len(), 3);
}

#[test]
fn a_reversed_action_keeps_a_draw_made_while_attempting_it() {
    cr!("605.1b", "734.1");
    interp!("illegal-action-reversal-restores-libraries");
    interp!("reversal-undoes-mana-abilities");
    let mut t = TestGame::new(2);
    // A triggered mana ability may move cards from a library (CR 605.1b, unlike an
    // activated one, 605.1a).
    let insight = custom_card(
        "Fertile Insight",
        "Enchantment",
        None,
        "Whenever you tap a creature for mana, add an additional {G} and draw a card.",
    );
    t.custom(P0, insight, Zone::Battlefield);
    // "{T}: Add {W}." — P0's only creature.
    let pilgrim = t.battlefield(P0, "Avacyn's Pilgrim");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.g.objects[bear.0 as usize].tapped = true;
    let mut swallow = custom_card(
        "Swallowing Maw",
        "Instant",
        None,
        "As an additional cost to cast this spell, tap an untapped creature you control.\nExile target tapped creature.",
    );
    let cost = mtg_engine::mana::ManaCost::parse("{W}").unwrap();
    swallow.faces[0].chars.colors = cost.colors();
    swallow.faces[0].chars.mana_cost = Some(cost);
    let spell = t.custom(P0, swallow, Zone::Hand(P0));
    let top = t.g.library_top(P0).unwrap();
    let (hand, library) = (t.hand_size(P0), t.library_size(P0));
    // Paying {W} taps the Pilgrim for mana, and the triggered mana ability draws a card;
    // then the additional cost can't be paid, so casting the spell is illegal.
    let r = t
        .cast(P0, spell)
        .target(Entity::Object(bear))
        .method(CastMethod::Normal)
        .try_go();
    assert!(r.is_err());
    // CR 734.1: the draw can't be reversed. The card stays in the hand, and the mana ability
    // whose triggered mana ability drew it isn't reversed: the Pilgrim stays tapped, with
    // both mana in the pool. The cast is reversed.
    let drawn = t.g.current(top);
    assert_eq!(t.g.obj(drawn).zone, Zone::Hand(P0));
    assert_eq!(
        (t.hand_size(P0), t.library_size(P0)),
        (hand + 1, library - 1)
    );
    assert!(t.g.obj(pilgrim).tapped);
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), 2);
    assert_eq!(t.g.obj(spell).zone, Zone::Hand(P0));
    // With the Pilgrim untapped, no mana left over and a second creature to tap, the same
    // payment is legal and draws the next card.
    t.g.untap(pilgrim);
    t.g.player_mut(P0).mana_pool.mana.clear();
    t.battlefield(P0, "Grizzly Bears");
    let next = t.g.library_top(P0).unwrap();
    t.cast(P0, spell)
        .target(Entity::Object(bear))
        .method(CastMethod::Normal)
        .go();
    assert_eq!(t.g.obj(t.g.current(next)).zone, Zone::Hand(P0));
    assert_eq!(t.library_size(P0), library - 2);
}

#[test]
fn a_reversed_cast_reverses_its_mana_abilities() {
    cr!("734.1", "601.2g");
    interp!("reversal-undoes-mana-abilities");
    use mtg_engine::game::EventObserver;
    use std::sync::{Arc, Mutex};
    let mut t = TestGame::new(2);
    // "{T}, Sacrifice Lotus Petal: Add one mana of any color." P0 controls no creature.
    let petal = t.battlefield(P0, "Lotus Petal");
    let mut offering = custom_card(
        "Hollow Offering",
        "Instant",
        None,
        "As an additional cost to cast this spell, sacrifice a creature.\nYou gain 1 life.",
    );
    let cost = mtg_engine::mana::ManaCost::parse("{W}").unwrap();
    offering.faces[0].chars.colors = cost.colors();
    offering.faces[0].chars.mana_cost = Some(cost);
    let spell = t.custom(P0, offering, Zone::Hand(P0));
    let sacrificed: Arc<Mutex<bool>> = Arc::default();
    let s2 = sacrificed.clone();
    t.g.observer = Some(EventObserver::new(move |_, ev| {
        if matches!(ev, Event::ZoneChange { old, to: Zone::Graveyard(_), .. } if *old == petal) {
            *s2.lock().unwrap() = true;
        }
    }));
    let r = t.cast(P0, spell).method(CastMethod::Normal).try_go();
    assert!(r.is_err());
    // Paying {W} sacrificed the Petal for mana; then the creature to sacrifice was missing.
    assert!(*sacrificed.lock().unwrap());
    // The mana ability is reversed with the cast: the Petal is back, the mana is gone.
    assert!(t.on_battlefield(petal));
    assert!(t.g.player(P0).mana_pool.mana.is_empty());
    assert_eq!(t.g.obj(spell).zone, Zone::Hand(P0));
}

/// "Whenever you tap a creature for mana, add an additional {G} and mill a card." (a mana
/// ability, CR 605.1b), and P1's Zellix, Sanity Flayer ("Whenever a player mills one or more
/// creature cards, you create a 1/1 black Horror creature token.") and Lo and Li, Royal
/// Advisors, which are returned ("Whenever an opponent discards a card or mills one or more
/// cards, put a +1/+1 counter on each Advisor you control.").
fn mills_for_mana(t: &mut TestGame) -> ObjectId {
    let insight = custom_card(
        "Withering Insight",
        "Enchantment",
        None,
        "Whenever you tap a creature for mana, add an additional {G} and mill a card.",
    );
    t.custom(P0, insight, Zone::Battlefield);
    t.battlefield(P1, "Zellix, Sanity Flayer");
    t.battlefield(P1, "Lo and Li, Royal Advisors")
}

/// A mill kept by a reversal, with the mana ability that did it, still makes "whenever a
/// player mills" abilities trigger, for a card that was revealed and shuffled into the library
/// instead too.
#[test]
fn a_reversed_action_keeps_a_mill_of_a_card_shuffled_back() {
    cr!("605.1b", "734.1", "701.17a");
    interp!("illegal-action-reversal-restores-libraries");
    interp!("reversal-undoes-mana-abilities");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    let hollow = || {
        let mut spell = custom_card(
            "Hollow Offering",
            "Instant",
            None,
            "As an additional cost to cast this spell, sacrifice an artifact.\nYou gain 1 life.",
        );
        let cost = mtg_engine::mana::ManaCost::parse("{W}").unwrap();
        spell.faces[0].chars.colors = cost.colors();
        spell.faces[0].chars.mana_cost = Some(cost);
        spell
    };
    for top in ["Darksteel Colossus", "Grizzly Bears"] {
        let mut t = TestGame::new(2);
        let advisors = mills_for_mana(&mut t);
        let pilgrim = t.battlefield(P0, "Avacyn's Pilgrim");
        let card = t.library_top(P0, top);
        let library = t.library_size(P0);
        let spell = t.custom(P0, hollow(), Zone::Hand(P0));
        let r = t.cast(P0, spell).method(CastMethod::Normal).try_go();
        assert!(r.is_err(), "no artifact to sacrifice");
        assert_eq!(t.g.obj(spell).zone, Zone::Hand(P0));
        // The Pilgrim's mana ability and the one that milled aren't reversed: {W} and {G}.
        assert!(t.g.obj(pilgrim).tapped);
        assert_eq!(t.g.player(P0).mana_pool.mana.len(), 2);
        assert_ne!(t.g.current(card), card);
        let back = usize::from(top == "Darksteel Colossus");
        assert_eq!(t.library_size(P0), library - 1 + back);
        t.resolve_all();
        let horrors = t.g.permanents().filter(|o| o.is_token()).count();
        assert_eq!((horrors, t.counters(advisors, "+1/+1")), (1, 1), "{top}");
    }
}

/// The same when the mill stays alone, without its mana ability, which can't be performed
/// again (the test's doing: the Swamp it needs is there in the attempt only).
#[test]
fn a_mill_kept_without_its_mana_ability_counts_a_card_shuffled_back() {
    cr!("734.1", "701.17a");
    interp!("illegal-action-reversal-restores-libraries");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    for top in ["Darksteel Colossus", "Grizzly Bears"] {
        let mut t = TestGame::new(2);
        let advisors = mills_for_mana(&mut t);
        let acolyte = custom_card(
            "Tainted Acolyte",
            "Creature — Cleric",
            Some((1, 1)),
            "{T}: Add {B}. Activate only if you control a Swamp.",
        );
        let acolyte = t.custom(P0, acolyte, Zone::Battlefield);
        let card = t.library_top(P0, top);
        let library = t.library_size(P0);
        let before = t.g.clone();
        // The library, `None` for the card shuffled back, a new object.
        let known = t.g.objects.len() as u32;
        let order = |t: &TestGame| -> Vec<Option<ObjectId>> {
            let library = t.g.player(P0).library.iter();
            library.map(|o| (o.0 < known).then_some(*o)).collect()
        };
        t.lands(P0, "Swamp", 1);
        t.activate(P0, acolyte, 0, &[]).unwrap();
        let shuffled = order(&t);
        let random = (t.g.rng.clone(), t.g.player_rngs.clone());
        t.g.roll_back(before);
        assert!(!t.g.obj(acolyte).tapped);
        assert!(t.g.player(P0).mana_pool.mana.is_empty());
        assert_ne!(t.g.current(card), card);
        let back = usize::from(top == "Darksteel Colossus");
        assert_eq!(t.library_size(P0), library - 1 + back);
        assert_eq!(order(&t), shuffled, "{top}: as the attempt shuffled it");
        if top == "Darksteel Colossus" {
            // The next shuffle isn't the one the attempt made.
            assert!((t.g.rng.clone(), t.g.player_rngs.clone()) == random);
        }
        t.settle();
        t.resolve_all();
        let horrors = t.g.permanents().filter(|o| o.is_token()).count();
        assert_eq!((horrors, t.counters(advisors, "+1/+1")), (1, 1), "{top}");
    }
}
