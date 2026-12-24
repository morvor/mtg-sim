//! CR 601.2g-h, 602.2b: mana abilities are activated before the total cost is paid, so a
//! permanent sacrificed for its own mana ("Sacrifice this creature: Add {R}{R}.") is in the
//! graveyard by then, and an "exile [cards] from your graveyard" part of the same cost can
//! take its card. Such a payment is planned, and so offered, when the graveyard lacks the
//! cards (leftovers-dec23-1; found by the comparison with the clean-room costs reference,
//! item diff-triage-1).

use crate::r105_util::card_from_text;
use crate::r601_audit_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, ObjKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::time::{Duration, Instant};

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// Whether `source`'s first activated ability is among `P0`'s legal actions.
fn offered(t: &mut TestGame, source: ObjectId) -> bool {
    t.g.recompute();
    t.g.turn.priority = Some(P0);
    let ability =
        t.g.obj(source)
            .chars
            .abilities
            .iter()
            .find(|a| matches!(a.kind, AbilityKind::Activated(_)))
            .unwrap()
            .uid;
    t.g.legal_actions(P0)
        .contains(&Action::Activate { source, ability })
}

fn zone_now(t: &TestGame, o: ObjectId) -> Zone {
    t.g.obj(t.g.current(o)).zone
}

/// Vault Robber ("{1}, {T}, Exile a creature card from your graveyard: Create a Treasure
/// token.") with no card in the graveyard: Reckless Barbarian ("Sacrifice this creature: Add
/// {R}{R}.") pays the {1} and is then the creature card exiled.
#[test]
fn a_creature_sacrificed_for_the_mana_is_then_exiled() {
    cr!("601.2g", "601.2h", "602.2b");
    supported("Vault Robber");
    supported("Reckless Barbarian");
    let mut t = main_phase();
    let robber = t.battlefield(P0, "Vault Robber");
    assert!(!offered(&mut t, robber));
    let barbarian = t.battlefield(P0, "Reckless Barbarian");
    assert!(offered(&mut t, robber));
    t.activate(P0, robber, 0, &[]).unwrap();
    assert_eq!(zone_now(&t, barbarian), Zone::Exile);
    assert_eq!(pool_total(&t, P0), 1);
    assert!(is_tapped(&t, robber));
    t.resolve();
    assert_eq!(t.named_on_battlefield("Treasure Token").len(), 1);
}

/// The mana may come from elsewhere: the Barbarian is sacrificed for mana all the same, as
/// the cost couldn't be paid without its card.
#[test]
fn the_creature_is_sacrificed_even_if_other_mana_could_pay() {
    cr!("601.2g", "602.2b");
    let mut t = main_phase();
    let robber = t.battlefield(P0, "Vault Robber");
    let barbarian = t.battlefield(P0, "Reckless Barbarian");
    t.lands(P0, "Forest", 1);
    // Mana already in the pool pays; the mana ability is activated for the card alone.
    add_mana(&mut t, P0, ManaType::G, 1);
    assert!(offered(&mut t, robber));
    t.activate(P0, robber, 0, &[]).unwrap();
    assert_eq!(zone_now(&t, barbarian), Zone::Exile);
    assert_eq!(untapped_lands(&t, P0), 1);
    assert_eq!(pool_total(&t, P0), 2);
}

/// With a creature card in the graveyard and other mana the Barbarian stays.
#[test]
fn the_creature_stays_when_the_graveyard_has_the_card() {
    cr!("601.2g", "602.2b");
    interp!("default-cost-helpers");
    let mut t = main_phase();
    let robber = t.battlefield(P0, "Vault Robber");
    let barbarian = t.battlefield(P0, "Reckless Barbarian");
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 1);
    t.activate(P0, robber, 0, &[]).unwrap();
    assert!(t.on_battlefield(barbarian));
    assert_eq!(zone_now(&t, bears), Zone::Exile);
}

/// A card that never reaches the payer's graveyard can't be exiled from there: Rest in Peace
/// exiles it, a token ceases to exist, another player's card goes to that player's graveyard.
#[test]
fn a_creature_that_doesnt_reach_your_graveyard_doesnt_count() {
    cr!("614.6", "111.7", "400.3", "601.2g");
    ruling!(
        "Rest in Peace",
        "cards and tokens are never put into a player's graveyard"
    );
    interp!("default-cost-helpers");
    let mut t = main_phase();
    let robber = t.battlefield(P0, "Vault Robber");
    t.battlefield(P0, "Reckless Barbarian");
    t.battlefield(P1, "Rest in Peace");
    assert!(!offered(&mut t, robber));

    let mut t = main_phase();
    let robber = t.battlefield(P0, "Vault Robber");
    let b = t.battlefield(P0, "Reckless Barbarian");
    t.g.objects[b.0 as usize].kind = ObjKind::Token;
    t.g.dirty = true;
    assert!(!offered(&mut t, robber));

    let mut t = main_phase();
    let robber = t.battlefield(P0, "Vault Robber");
    let b = t.battlefield(P1, "Reckless Barbarian");
    t.g.objects[b.0 as usize].base_controller = P0;
    t.g.dirty = true;
    assert!(!offered(&mut t, robber));
}

/// The card is judged as the card it is in the graveyard: Crystal Vein ("{T}, Sacrifice this
/// land: Add {C}{C}.") is a creature under Nature's Revolt but not a creature card.
#[test]
fn the_card_is_judged_as_it_will_be_in_the_graveyard() {
    cr!("601.2g", "400.7");
    supported("Nature's Revolt");
    let mut t = main_phase();
    let robber = t.battlefield(P0, "Vault Robber");
    t.battlefield(P0, "Crystal Vein");
    t.battlefield(P0, "Nature's Revolt");
    assert!(!offered(&mut t, robber));
}

/// Cryptwailing exiles two creature cards: one there and one sacrificed for mana, or two
/// sacrificed for mana, but no more than there are.
#[test]
fn two_cards_exiled() {
    cr!("601.2g", "602.2b", "118.3");
    supported("Cryptwailing");
    for (there, barbarians, payable) in [(1, 1, true), (0, 2, true), (0, 1, false), (1, 0, false)] {
        let mut t = main_phase();
        let c = t.battlefield(P0, "Cryptwailing");
        t.lands(P0, "Swamp", 1);
        for _ in 0..there {
            t.graveyard(P0, "Grizzly Bears");
        }
        let b: Vec<ObjectId> = (0..barbarians)
            .map(|_| t.battlefield(P0, "Reckless Barbarian"))
            .collect();
        assert_eq!(offered(&mut t, c), payable, "{there} {barbarians}");
        if payable {
            t.activate(P0, c, 0, &[P1.into()]).unwrap();
            for b in b {
                assert_eq!(zone_now(&t, b), Zone::Exile);
            }
            assert_eq!(t.graveyard_size(P0), 0);
        }
    }
}

/// Mana abilities are activated only if the total cost includes a mana payment (CR 601.2g):
/// without one, the Barbarian's card isn't there. The player can sacrifice it with priority
/// first.
#[test]
fn a_cost_without_mana_isnt_fed() {
    cr!("601.2g", "602.2b");
    let mut t = main_phase();
    let def = card_from_text(
        "Test Shrine",
        "{1}",
        "Artifact",
        None,
        "Exile a creature card from your graveyard: You gain 1 life.",
    );
    let shrine = t.custom(P0, def, Zone::Battlefield);
    let barbarian = t.battlefield(P0, "Reckless Barbarian");
    assert!(!offered(&mut t, shrine));
    t.activate(P0, barbarian, 0, &[]).unwrap();
    assert!(offered(&mut t, shrine));
}

/// Phyrexian symbols all paid with 2 life (CR 601.2b) leave no mana payment in the total cost
/// either. Escaping with Underworld Breach, two other cards in the graveyard: Blood Vassal's
/// {B}{B} can't pay Mutagenic Growth's {G/P}, so the Vassal isn't sacrificed to be the third
/// card. Lotus Petal can be: its mana pays the {G/P}, or one {B/P} of the {B/P}{B/P} that
/// Dismember costs with Goblin Electromancer, whose other one costs 2 life.
#[test]
fn a_cost_paid_with_life_isnt_fed() {
    cr!("107.4f", "601.2b", "601.2g", "702.138a");
    let escape = CastMethod::Keyword(KeywordKind::Escape);
    let board = |spell: &str, source: &str| {
        let mut t = main_phase();
        t.battlefield(P0, "Underworld Breach");
        let goblin = t.battlefield(P0, "Goblin Electromancer");
        let source = t.battlefield(P0, source);
        let spell = t.graveyard(P0, spell);
        t.graveyard(P0, "Forest");
        t.graveyard(P0, "Forest");
        (t, spell, source, goblin)
    };
    let (mut t, growth, vassal, _) = board("Mutagenic Growth", "Blood Vassal");
    assert!(!can_cast(&mut t, P0, growth, escape.clone()));
    t.activate(P0, vassal, 0, &[]).unwrap();
    assert!(can_cast(&mut t, P0, growth, escape.clone()));
    for (spell, life) in [("Mutagenic Growth", 20), ("Dismember", 18)] {
        let (mut t, card, petal, goblin) = board(spell, "Lotus Petal");
        assert!(can_cast(&mut t, P0, card, escape.clone()), "{spell}");
        let cast = t.cast(P0, card).target(goblin).method(escape.clone());
        cast.go();
        assert_eq!(zone_now(&t, petal), Zone::Exile, "{spell}");
        assert_eq!((t.life(P0), t.graveyard_size(P0)), (life, 0), "{spell}");
    }
}

/// A spell's cost: Lightning Bolt escaping with Underworld Breach ({R} and exiling three
/// other cards), two other cards in the graveyard, the third the Barbarian sacrificed for {R}.
#[test]
fn an_escape_cost() {
    cr!("601.2g", "601.2h", "702.138a");
    let escape = CastMethod::Keyword(KeywordKind::Escape);
    for (others, payable) in [(2, true), (1, false)] {
        let mut t = main_phase();
        t.battlefield(P0, "Underworld Breach");
        let barbarian = t.battlefield(P0, "Reckless Barbarian");
        let bolt = t.graveyard(P0, "Lightning Bolt");
        for _ in 0..others {
            t.graveyard(P0, "Forest");
        }
        assert_eq!(can_cast(&mut t, P0, bolt, escape.clone()), payable);
        if payable {
            t.cast(P0, bolt).target(P1).method(escape.clone()).go();
            assert_eq!(zone_now(&t, barbarian), Zone::Exile);
            assert_eq!(t.graveyard_size(P0), 0);
        }
    }
}

/// Tormenting Voice ("As an additional cost to cast this spell, discard a card.") escaping
/// ({1}{R}, exiling three others) with two other cards there: the card discarded is the
/// third, also when a creature sacrificed for the mana could be among them. A card with
/// madness is exiled as it's discarded and doesn't count; the Barbarian's then does.
#[test]
fn a_discard_and_a_creature_sacrificed_for_mana() {
    cr!("601.2g", "601.2h", "614.6", "702.35a", "702.138a");
    ruling!(
        "Underworld Breach",
        "you may exile cards discarded or sacrificed this way to pay that part of its escape cost"
    );
    supported("Tormenting Voice");
    supported("Fiery Temper");
    let escape = CastMethod::Keyword(KeywordKind::Escape);
    // (other cards in the graveyard, card in hand, mana from the Barbarian, payable)
    for (others, hand, barbarian, payable) in [
        (2, "Grizzly Bears", false, true),
        (2, "Grizzly Bears", true, true),
        (1, "Grizzly Bears", false, false),
        (1, "Grizzly Bears", true, true),
        (2, "Fiery Temper", false, false),
        (2, "Fiery Temper", true, true),
        (3, "Fiery Temper", false, true),
        (1, "Fiery Temper", true, false),
    ] {
        let what = format!("{others} {hand} {barbarian}");
        let mut t = main_phase();
        t.battlefield(P0, "Underworld Breach");
        if barbarian {
            t.battlefield(P0, "Reckless Barbarian");
        } else {
            t.lands(P0, "Mountain", 2);
        }
        let voice = t.graveyard(P0, "Tormenting Voice");
        for _ in 0..others {
            t.graveyard(P0, "Forest");
        }
        t.hand(P0, hand);
        assert_eq!(
            can_cast(&mut t, P0, voice, escape.clone()),
            payable,
            "{what}"
        );
        if payable {
            t.cast(P0, voice).method(escape.clone()).go();
            assert_eq!(t.hand_size(P0), 0, "{what}");
            assert_eq!(t.named_on_battlefield("Reckless Barbarian").len(), 0);
        } else {
            assert!(
                t.cast(P0, voice).method(escape.clone()).try_go().is_err(),
                "{what}"
            );
        }
    }
}

/// Another part of the cost that sacrifices a creature takes a different one.
#[test]
fn a_creature_isnt_both_sacrificed_for_mana_and_for_the_cost() {
    cr!("601.2g", "118.3");
    for creatures in [1, 2] {
        let mut t = main_phase();
        let def = card_from_text(
            "Test Altar",
            "{1}",
            "Artifact",
            None,
            "{1}, Sacrifice a creature, Exile two creature cards from your graveyard: You gain 1 life.",
        );
        let altar = t.custom(P0, def, Zone::Battlefield);
        t.battlefield(P0, "Reckless Barbarian");
        if creatures == 2 {
            t.battlefield(P0, "Grizzly Bears");
        }
        assert_eq!(offered(&mut t, altar), creatures == 2);
        if creatures == 2 {
            t.activate(P0, altar, 0, &[]).unwrap();
            assert_eq!(t.graveyard_size(P0), 0);
            assert!(t.in_exile("Grizzly Bears") && t.in_exile("Reckless Barbarian"));
        }
    }
}

/// As few permanents as a payment needs are sacrificed for their mana, also when a mana ability
/// that costs mana helps pay: Nykthos, Shrine to Nyx's "{2}, {T}: Choose a color. Add an amount
/// of mana of that color equal to your devotion to that color.", which makes less for what paid
/// its {2} if that was sacrificed.
#[test]
fn as_few_as_needed_are_sacrificed_with_a_mana_ability_that_costs_mana() {
    cr!("601.2g", "601.2h", "605.3a", "700.5");
    interp!("default-cost-helpers");
    // Underworld Breach: Phyrexian Obliterator ({B}{B}{B}{B}) escapes for its mana cost and
    // three other cards, one more than there are. If Reckless Barbarian pays Nykthos's {2}, it
    // makes {B}{B}{B}{B} for Vampire Nighthawk, Blood Vassal and Blood Pet. If the Vassal does,
    // it makes one less, and the Pet has to be sacrificed too.
    let mut t = main_phase();
    t.battlefield(P0, "Underworld Breach");
    let obliterator = t.graveyard(P0, "Phyrexian Obliterator");
    let others = [t.graveyard(P0, "Forest"), t.graveyard(P0, "Forest")];
    t.battlefield(P0, "Nykthos, Shrine to Nyx");
    t.battlefield(P0, "Vampire Nighthawk");
    let pet = t.battlefield(P0, "Blood Pet");
    let vassal = t.battlefield(P0, "Blood Vassal");
    let barbarian = t.battlefield(P0, "Reckless Barbarian");
    t.cast(P0, obliterator)
        .method(CastMethod::Keyword(KeywordKind::Escape))
        .go();
    assert_eq!(zone_now(&t, barbarian), Zone::Exile);
    assert_eq!(others.map(|o| zone_now(&t, o)), [Zone::Exile; 2]);
    assert!(t.on_battlefield(pet) && t.on_battlefield(vassal));

    // Skaab Goliath ({5}{U}, "As an additional cost to cast this spell, exile two creature cards
    // from your graveyard.") costs {1} more with Sphere of Resistance, and an Island makes the
    // {U}. One Blood Vassal pays Nykthos's {2}, which makes {B}{B}{B}{B} for the other and three
    // Blood Pets, and the other makes the last two. Any other way takes three creatures.
    let mut t = main_phase();
    t.battlefield(P0, "Sphere of Resistance");
    t.battlefield(P0, "Nykthos, Shrine to Nyx");
    t.battlefield(P0, "Island");
    let pets = [(); 3].map(|_| t.battlefield(P0, "Blood Pet"));
    let vassals = [(); 2].map(|_| t.battlefield(P0, "Blood Vassal"));
    let goliath = t.hand(P0, "Skaab Goliath");
    t.cast(P0, goliath).go();
    assert_eq!(vassals.map(|o| zone_now(&t, o)), [Zone::Exile; 2]);
    assert!(pets.iter().all(|o| t.on_battlefield(*o)));
    assert_eq!(pool_total(&t, P0), 0);
}

/// Ruthless Radrat ("Squad—Exile four cards from your graveyard.") with its squad cost paid seven
/// times: 28 cards, two of them Blood Pets' sacrificed for the mana. The seven parts, all alike,
/// are shared out as one. (Each multiplied the ways to do it by five, all kept in memory.)
#[test]
fn a_cost_that_exiles_cards_paid_many_times() {
    cr!("601.2b", "601.2g", "601.2h", "702.157a");
    supported("Ruthless Radrat");
    let mut t = main_phase();
    t.lands(P0, "Swamp", 1);
    let pets = [(); 5].map(|_| t.battlefield(P0, "Blood Pet"));
    for _ in 0..26 {
        t.graveyard(P0, "Forest");
    }
    let radrat = t.hand(P0, "Ruthless Radrat");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Number(7));
    let start = Instant::now();
    t.cast(P0, radrat).go();
    let time = start.elapsed();
    assert!(time < Duration::from_secs(2), "{time:?}");
    let most = t.asked().into_iter().find_map(|(_, d)| match d {
        Decision::OptionalCost { max, .. } => max,
        _ => None,
    });
    assert_eq!((most, t.graveyard_size(P0)), (Some(7), 0));
    let left = pets.iter().filter(|o| t.on_battlefield(**o)).count();
    assert_eq!((left, t.g.exile.len()), (3, 28));
}

/// That search ends in good time also with many permanents that could be sacrificed and several
/// mana abilities that cost mana, whose own cost is planned with the rest: Cascading Cataracts,
/// Crystal Quarry and Kaleidostone ("{5}, {T}: Add {W}{U}{B}{R}{G}." and the like). (It took
/// this cast most of a minute.)
#[test]
fn as_few_as_needed_isnt_looked_for_too_long() {
    cr!("601.2g", "601.2h", "605.3a");
    interp!("default-cost-helpers");
    let mut t = main_phase();
    for (name, n) in [
        ("Lotus Petal", 5),
        ("Skull of Ramos", 2),
        ("Basal Thrull", 3),
        ("Composite Golem", 1),
        ("Skyshroud Elf", 1),
        ("Sol Ring", 1),
        ("Bayou", 1),
        ("Taiga", 1),
        ("Plateau", 1),
        ("Savannah", 1),
        ("Scrubland", 1),
        ("Cascading Cataracts", 1),
        ("Kaleidostone", 1),
        ("Crystal Quarry", 1),
    ] {
        for _ in 0..n {
            t.battlefield(P0, name);
        }
    }
    let def = card_from_text(
        "Test Giant",
        "{14}{W}{U}{U}{B}{R}{G}{G}",
        "Creature — Giant",
        Some((3, 3)),
        "As an additional cost to cast this spell, exile a creature card from your graveyard.",
    );
    let giant = t.custom(P0, def, Zone::Hand(P0));
    let start = Instant::now();
    t.cast(P0, giant).go();
    let time = start.elapsed();
    assert!(time < Duration::from_secs(15), "{time:?}");
    let creatures = ["Basal Thrull", "Composite Golem"];
    assert!(creatures.iter().any(|c| t.in_exile(c)));
}
