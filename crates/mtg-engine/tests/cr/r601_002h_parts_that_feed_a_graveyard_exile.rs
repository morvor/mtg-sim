//! CR 118.3, 601.2h, 602.2b: a cost with a part that exiles cards from its player's
//! graveyard is offered only if all its parts can be paid between them, and what's chosen
//! for one part leaves the later ones payable: the card discarded or the creature
//! sacrificed is one the exile part can then take, if it needs it. No card pays for two
//! parts, or for a part and delve. (Found by comparing small boards with brute force,
//! `r601_002g_graveyard_exile_costs_on_small_boards.rs`, in the review of item
//! leftovers-dec23-1.)

use crate::r105_util::card_from_text;
use crate::r601_audit_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Action, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const ESCAPE: CastMethod = CastMethod::Keyword(KeywordKind::Escape);

/// P0's main phase, with Underworld Breach ("Each nonland card in your graveyard has escape.
/// The escape cost is equal to the card's mana cost plus exile three other cards from your
/// graveyard.") and `others` other cards in the graveyard.
fn breach(others: &[&str]) -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Underworld Breach");
    for c in others {
        t.graveyard(P0, c);
    }
    t
}

fn zone_now(t: &TestGame, o: ObjectId) -> Zone {
    t.g.obj(t.g.current(o)).zone
}

/// Whether `source`'s first activated ability is among `P0`'s legal actions.
fn offered(t: &mut TestGame, source: ObjectId) -> bool {
    t.g.recompute();
    t.g.turn.priority = Some(P0);
    let abilities = &t.g.obj(source).chars.abilities;
    let ability = abilities
        .iter()
        .find(|a| matches!(a.kind, AbilityKind::Activated(_)))
        .unwrap()
        .uid;
    t.g.legal_actions(P0)
        .contains(&Action::Activate { source, ability })
}

/// Tormenting Voice ("As an additional cost to cast this spell, discard a card.") escaping
/// with two other cards in the graveyard: the third is the card discarded, so that isn't
/// Fiery Temper, which has madness ("If you discard this card, discard it into exile."). With
/// three others there either card can be discarded.
#[test]
fn the_card_discarded_is_one_that_can_be_exiled_if_it_must_be() {
    cr!("601.2h", "702.35a", "702.138a");
    ruling!(
        "Underworld Breach",
        "you may exile cards discarded or sacrificed this way to pay that part of its escape cost"
    );
    for (others, chosen, discarded) in [
        (2, None, "Forest"),
        (2, Some("Fiery Temper"), "Forest"),
        (2, Some("Forest"), "Forest"),
        (3, None, "Fiery Temper"),
        (3, Some("Fiery Temper"), "Fiery Temper"),
        (3, Some("Forest"), "Forest"),
    ] {
        let what = format!("{others} {chosen:?}");
        let mut t = breach(&vec!["Island"; others]);
        t.lands(P0, "Mountain", 2);
        let voice = t.graveyard(P0, "Tormenting Voice");
        let temper = t.hand(P0, "Fiery Temper");
        let forest = t.hand(P0, "Forest");
        if let Some(c) = chosen {
            let c = if c == "Forest" { forest } else { temper };
            choose_objects(&mut t, P0, &[c]);
        }
        t.cast(P0, voice).method(ESCAPE).go();
        let kept = if discarded == "Forest" {
            temper
        } else {
            forest
        };
        assert_eq!(zone_now(&t, kept), Zone::Hand(P0), "{what}");
        assert_eq!(t.hand_size(P0), 1, "{what}");
        // The three others, and Fiery Temper by its madness.
        let exiled = 3 + (discarded == "Fiery Temper") as usize;
        assert_eq!(t.g.exile.len(), exiled, "{what}");
        assert_eq!(
            t.graveyard_size(P0),
            others + 1 - 3 - (exiled - 3),
            "{what}"
        );
    }
}

/// Village Rites ("As an additional cost to cast this spell, sacrifice a creature.") with two
/// other cards in the graveyard: of P1's Grizzly Bears that P0 controls and a Bears of P0's
/// own, only the second goes to P0's graveyard (CR 400.3), so it's the one to sacrifice.
#[test]
fn the_creature_sacrificed_is_one_that_can_be_exiled_if_it_must_be() {
    cr!("400.3", "601.2h", "702.138a");
    supported("Village Rites");
    for (others, own, castable) in [(2, true, true), (2, false, false), (3, false, true)] {
        let mut t = breach(&vec!["Island"; others]);
        t.lands(P0, "Swamp", 1);
        let rites = t.graveyard(P0, "Village Rites");
        let theirs = t.battlefield(P1, "Grizzly Bears");
        t.g.objects[theirs.0 as usize].base_controller = P0;
        t.g.dirty = true;
        let bears = own.then(|| t.battlefield(P0, "Grizzly Bears"));
        assert_eq!(can_cast(&mut t, P0, rites, ESCAPE), castable, "{others}");
        if !castable {
            assert!(t.cast(P0, rites).method(ESCAPE).try_go().is_err());
            continue;
        }
        choose_objects(&mut t, P0, &[theirs]);
        t.cast(P0, rites).method(ESCAPE).go();
        assert_eq!(t.on_battlefield(theirs), own);
        if let Some(bears) = bears {
            assert_eq!(zone_now(&t, bears), Zone::Exile);
        }
        assert_eq!(t.g.exile.len(), 3);
    }
}

/// Two creatures that can be sacrificed for mana: one pays Village Rites' {B}, the other is
/// sacrificed for its additional cost, and both are then exiled with the card already there.
#[test]
fn one_creature_pays_the_mana_and_another_the_sacrifice() {
    cr!("118.3", "601.2g", "601.2h", "702.138a");
    interp!("default-cost-helpers");
    for (creatures, castable) in [
        (vec!["Blood Vassal", "Reckless Barbarian"], true),
        (vec!["Reckless Barbarian", "Blood Vassal"], true),
        (vec!["Blood Vassal"], false),
        (vec!["Reckless Barbarian", "Reckless Barbarian"], false),
    ] {
        let mut t = breach(&["Island"]);
        let rites = t.graveyard(P0, "Village Rites");
        for c in &creatures {
            t.battlefield(P0, c);
        }
        assert_eq!(
            can_cast(&mut t, P0, rites, ESCAPE),
            castable,
            "{creatures:?}"
        );
        let cast = t.cast(P0, rites).method(ESCAPE).try_go();
        assert_eq!(cast.is_ok(), castable, "{creatures:?}");
        if castable {
            assert!(t.in_exile("Blood Vassal") && t.in_exile("Reckless Barbarian"));
            assert_eq!(t.graveyard_size(P0), 0);
        }
    }
}

/// Makeshift Mauler ("As an additional cost to cast this spell, exile a creature card from
/// your graveyard.") escaping exiles four cards: a creature card, and three others for its
/// escape cost. With only one creature card among four, that's not one of the three.
#[test]
fn two_parts_dont_exile_the_same_card() {
    cr!("118.3", "601.2h", "702.138a");
    ruling!(
        "Skaab Ruinator",
        "You must exile three creature cards from your graveyard no matter what zone you're casting Skaab Ruinator from."
    );
    for (others, castable) in [
        (vec!["Grizzly Bears", "Forest", "Forest"], false),
        (vec!["Forest", "Forest", "Forest", "Forest"], false),
        (vec!["Grizzly Bears", "Forest", "Forest", "Forest"], true),
        (vec!["Forest", "Forest", "Forest", "Grizzly Bears"], true),
    ] {
        let mut t = breach(&others);
        t.lands(P0, "Island", 4);
        let mauler = t.graveyard(P0, "Makeshift Mauler");
        assert_eq!(can_cast(&mut t, P0, mauler, ESCAPE), castable, "{others:?}");
        let cast = t.cast(P0, mauler).method(ESCAPE).try_go();
        assert_eq!(cast.is_ok(), castable, "{others:?}");
        assert_eq!(t.g.exile.len(), if castable { 4 } else { 0 });
    }
    // Three creature cards and three others.
    for creatures in [2, 3, 6] {
        let others: Vec<&str> = (0..6)
            .map(|i| {
                if i < creatures {
                    "Grizzly Bears"
                } else {
                    "Forest"
                }
            })
            .collect();
        let mut t = breach(&others);
        t.lands(P0, "Island", 3);
        let ruinator = t.graveyard(P0, "Skaab Ruinator");
        assert_eq!(can_cast(&mut t, P0, ruinator, ESCAPE), creatures >= 3);
        let cast = t.cast(P0, ruinator).method(ESCAPE).try_go();
        assert_eq!(cast.is_ok(), creatures >= 3);
    }
}

/// CR 601.2h: "...they first pay all costs that don't involve random elements ..., in any
/// order. Then they pay all remaining costs". The card Sonic Burst discards at random is
/// discarded after the three others are exiled.
#[test]
fn a_card_discarded_at_random_is_not_exiled() {
    cr!("601.2h", "702.138a");
    supported("Sonic Burst");
    for (others, castable) in [(2, false), (3, true)] {
        let mut t = breach(&vec!["Island"; others]);
        t.lands(P0, "Mountain", 2);
        let burst = t.graveyard(P0, "Sonic Burst");
        t.hand(P0, "Forest");
        assert_eq!(can_cast(&mut t, P0, burst, ESCAPE), castable);
        let cast = t.cast(P0, burst).method(ESCAPE).target(P1).try_go();
        assert_eq!(cast.is_ok(), castable);
        assert_eq!(t.in_graveyard(P0, "Forest"), castable);
    }
}

/// Treasure Cruise ({7}{U}, delve) escaping: three of the cards in the graveyard are exiled
/// for the escape cost, and only the others for delve.
#[test]
fn delve_leaves_the_cards_the_escape_cost_needs() {
    cr!("118.3", "601.2h", "702.66a", "702.138a");
    for (others, lands, castable) in [
        (5, 3, false),
        (5, 5, false),
        (5, 6, true),
        (9, 1, false),
        (9, 2, true),
        (10, 1, true),
        (12, 1, true),
        // Not even the escape cost can be paid.
        (2, 8, false),
    ] {
        let what = format!("{others} others, {lands} lands");
        let mut t = breach(&vec!["Forest"; others]);
        t.lands(P0, "Island", lands);
        let cruise = t.graveyard(P0, "Treasure Cruise");
        assert_eq!(can_cast(&mut t, P0, cruise, ESCAPE), castable, "{what}");
        // The player tries to exile all of them for delve.
        let there = t.g.player(P0).graveyard.iter().copied();
        let all: Vec<ObjectId> = there.filter(|c| *c != cruise).take(7).collect();
        choose_objects(&mut t, P0, &all);
        let cast = t.cast(P0, cruise).method(ESCAPE).try_go();
        assert_eq!(cast.is_ok(), castable, "{what}");
        if castable {
            let delved = t.g.exile.len() - 3;
            assert!(delved <= others - 3 && delved + lands >= 8, "{what}");
            let offered = t.asked().into_iter().find_map(|(_, d)| match d {
                Decision::ChooseEntities { prompt, max, .. } if prompt.contains("delve") => {
                    Some(max as usize)
                }
                _ => None,
            });
            assert_eq!(offered, Some((others - 3).min(7)), "{what}");
        }
    }
}

/// Molt Tender ("{T}, Exile a card from your graveyard: Add one mana of any color.") doesn't
/// take the card of the Barbarian, sacrificed for mana because Hill Giant's escape cost needs
/// it, nor one of those there that it needs.
#[test]
fn a_mana_ability_doesnt_exile_what_the_cost_needs() {
    cr!("118.3", "601.2g", "601.2h", "702.138a");
    interp!("default-cost-helpers");
    supported("Molt Tender");
    for (others, castable) in [(1, false), (2, false), (3, true), (4, true)] {
        let mut t = breach(&vec!["Island"; others]);
        t.lands(P0, "Forest", 1);
        t.battlefield(P0, "Molt Tender");
        let barbarian = t.battlefield(P0, "Reckless Barbarian");
        // {3}{R}: {R}{R} from the Barbarian, {G}, and one from Molt Tender, which exiles a
        // fourth card.
        let giant = t.graveyard(P0, "Hill Giant");
        assert_eq!(can_cast(&mut t, P0, giant, ESCAPE), castable, "{others}");
        let cast = t.cast(P0, giant).method(ESCAPE).try_go();
        assert_eq!(cast.is_ok(), castable, "{others}");
        if castable {
            assert_eq!(t.g.exile.len(), 4);
            let exiled = zone_now(&t, barbarian) == Zone::Exile;
            assert!(exiled || others == 4, "{others}");
        }
    }
}

/// Titans' Nest ("Exile a card from your graveyard: Add {C}. ...") leaves the cards that
/// Nethergoyf's escape cost needs ("{2}{B}, Exile any number of other cards from your graveyard
/// with four or more card types among them"): the spell isn't offered with only those there.
#[test]
fn a_mana_ability_leaves_a_set_of_cards_with_four_types() {
    cr!("118.3", "601.2g", "601.2h", "702.138a");
    supported("Nethergoyf");
    supported("Titans' Nest");
    let four = ["Grizzly Bears", "Shock", "Sol Ring", "Forest"];
    for (more, castable) in [
        (vec![], false),
        (vec!["Forest"], false),
        (vec!["Forest", "Forest"], true),
        (vec!["Shock", "Forest", "Sol Ring"], true),
    ] {
        for more_first in [false, true] {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            t.lands(P0, "Swamp", 1);
            t.battlefield(P0, "Titans' Nest");
            let cards = match more_first {
                true => [&more[..], &four].concat(),
                false => [&four, &more[..]].concat(),
            };
            for c in &cards {
                t.graveyard(P0, c);
            }
            let goyf = t.graveyard(P0, "Nethergoyf");
            assert_eq!(can_cast(&mut t, P0, goyf, ESCAPE), castable, "{cards:?}");
            let cast = t.cast(P0, goyf).method(ESCAPE).try_go();
            assert_eq!(cast.is_ok(), castable, "{cards:?}");
            if castable {
                // Two for the {2}, and at least four for the escape cost.
                assert!(t.g.exile.len() >= 6, "{cards:?}");
            }
        }
    }
}

/// Back from the Brink ("Exile a creature card from your graveyard and pay its mana cost:
/// ..."): Molt Tender can't exile the same card for mana.
#[test]
fn a_mana_ability_doesnt_exile_the_card_whose_mana_cost_is_paid() {
    cr!("118.3", "602.2b");
    supported("Back from the Brink");
    for (others, payable) in [(vec![], false), (vec!["Shock"], true)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let brink = t.battlefield(P0, "Back from the Brink");
        t.battlefield(P0, "Molt Tender");
        t.lands(P0, "Forest", 1);
        t.graveyard(P0, "Grizzly Bears");
        for c in &others {
            t.graveyard(P0, c);
        }
        assert_eq!(offered(&mut t, brink), payable, "{others:?}");
        assert_eq!(t.activate(P0, brink, 0, &[]).is_ok(), payable);
        assert_eq!(t.g.exile.len(), 2 * payable as usize);
    }
}

/// Only as many creatures as the cost needs are sacrificed for their mana: here one, though
/// three could be and the mana needs none of them.
#[test]
fn no_more_creatures_are_sacrificed_than_it_takes() {
    cr!("601.2g", "602.2b");
    interp!("default-cost-helpers");
    supported("Cryptwailing");
    for lands in [0, 1] {
        for there in [0, 1, 2] {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            // "{1}, Exile two creature cards from your graveyard: Target player discards a
            // card. Activate only as a sorcery."
            let crypt = t.battlefield(P0, "Cryptwailing");
            for c in ["Blood Vassal", "Reckless Barbarian", "Composite Golem"] {
                t.battlefield(P0, c);
            }
            t.lands(P0, "Forest", lands);
            for _ in 0..there {
                t.graveyard(P0, "Grizzly Bears");
            }
            t.activate(P0, crypt, 0, &[Entity::Player(P1)]).unwrap();
            let left = t.g.battlefield.iter();
            let left = left.filter(|o| t.g.obj(**o).is_creature()).count();
            let needed = if there == 2 { 1 - lands } else { 2 - there };
            assert_eq!(left, 3 - needed, "{lands} lands, {there} there");
        }
    }
}

/// A creature that can't be sacrificed for the mana: Angel of Jubilation ("Players can't pay
/// life or sacrifice creatures to cast spells or activate abilities.").
#[test]
fn a_creature_that_cant_be_sacrificed_feeds_nothing() {
    cr!("118.3", "601.2g", "602.2b");
    for angel in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let robber = t.battlefield(P0, "Vault Robber");
        t.battlefield(P0, "Reckless Barbarian");
        t.lands(P0, "Forest", 1);
        if angel {
            t.battlefield(P1, "Angel of Jubilation");
        }
        assert_eq!(offered(&mut t, robber), !angel);
        assert_eq!(t.activate(P0, robber, 0, &[]).is_ok(), !angel);
    }
}

/// A part that puts nothing into the graveyard still takes what another part could: "Return
/// a creature you control to its owner's hand" can't return the only creature that can be
/// sacrificed, nor the one whose card must be exiled.
#[test]
fn a_creature_isnt_returned_when_another_part_needs_it() {
    cr!("118.3", "601.2h", "602.2b");
    let text = "Return a creature you control to its owner's hand, Sacrifice a creature, \
                Exile a creature card from your graveyard: You gain 1 life.";
    let def = card_from_text("Test Gate", "{1}", "Artifact", None, text);
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let gate = t.custom(P0, def, Zone::Battlefield);
    let own = t.battlefield(P0, "Grizzly Bears");
    assert!(!offered(&mut t, gate));
    // P1 owns the other creature: its card wouldn't reach P0's graveyard.
    let theirs = t.battlefield(P1, "Llanowar Elves");
    t.g.objects[theirs.0 as usize].base_controller = P0;
    t.g.dirty = true;
    assert!(offered(&mut t, gate));
    choose_objects(&mut t, P0, &[own]);
    t.activate(P0, gate, 0, &[]).unwrap();
    assert_eq!(zone_now(&t, theirs), Zone::Hand(P1));
    assert_eq!(zone_now(&t, own), Zone::Exile);
    // Only what leaves the other parts payable was offered.
    let returned = t.offered().into_iter().find_map(|(_, d)| match d {
        Decision::ChooseEntities {
            prompt, candidates, ..
        } if prompt.contains("return") => Some(candidates),
        _ => None,
    });
    assert_eq!(returned, Some(vec![Entity::Object(theirs)]));
}

/// Skaab Ruinator ({1}{U}{U}, "exile three creature cards from your graveyard") with a
/// creature card there, creatures that can be sacrificed for mana and Chromatic Star, whose
/// mana ability costs {1}: looking for a payment that sacrifices fewer creatures ends.
#[test]
fn a_mana_ability_that_costs_mana_pays_for_such_a_cost_too() {
    cr!("601.2g", "601.2h", "605.3a");
    supported("Skaab Ruinator");
    let mut t = breach(&["Grizzly Bears", "Lotus Petal"]);
    let vassals = [0, 1].map(|_| t.battlefield(P0, "Blood Vassal"));
    let wall = t.battlefield(P0, "Tinder Wall");
    let golem = t.battlefield(P1, "Composite Golem");
    t.g.objects[golem.0 as usize].base_controller = P0;
    t.g.dirty = true;
    let star = t.battlefield(P0, "Chromatic Star");
    let ruinator = t.hand(P0, "Skaab Ruinator");
    assert!(can_cast(&mut t, P0, ruinator, CastMethod::Normal));
    t.cast(P0, ruinator).go();
    // One {U} is the Golem's and the other the Star's, whose {1} a creature paid.
    assert!(!t.on_battlefield(golem) && !t.on_battlefield(star));
    let creatures = [vassals[0], vassals[1], wall];
    let gone = creatures.iter().filter(|c| !t.on_battlefield(**c)).count();
    assert!(gone >= 2);
    assert_eq!(t.g.exile.len(), 3);
}
