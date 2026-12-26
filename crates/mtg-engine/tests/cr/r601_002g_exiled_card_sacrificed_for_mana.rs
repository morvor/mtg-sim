//! CR 601.2g-h, 602.2b: mana abilities are activated before the total cost is paid, so a
//! permanent sacrificed for its own mana ("Sacrifice this creature: Add {R}{R}.") is in the
//! graveyard by then, and an "exile [cards] from your graveyard" part of the same cost can
//! take its card. Such a payment is planned, and so offered, when the graveyard lacks the
//! cards (leftovers-dec23-1; found by the comparison with the clean-room costs reference,
//! item diff-triage-1).

use crate::r105_util::card_from_text;
use crate::r601_audit_common::*;
use mtg_engine::ability::{Ability, AbilityKind};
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

/// The permanent whose ability is activated can be the one sacrificed for its mana and exiled: an
/// activated ability doesn't need its source any more (CR 113.7a). After Rain of Filth ("Until
/// end of turn, lands you control gain "Sacrifice this land: Add {B}."") Hostile Desert, tapped for
/// {C} and then sacrificed for {B}, pays for its own "{2}, Exile a land card from your
/// graveyard: ...". Mines of Moria can't, as the {T} of its "{3}{R}, {T}, Exile three cards from
/// your graveyard: ..." is paid later (601.2h). (Found on random boards by the review of
/// property-tests-3 after its merge; the Desert's ability wasn't offered.)
#[test]
fn a_permanent_sacrificed_for_mana_is_exiled_for_its_own_ability() {
    cr!("113.7a", "601.2g", "601.2h", "602.2b");
    ruling!("Rain of Filth", "can be used while the land is tapped");
    interp!("default-cost-helpers");
    // The ability of `land` that isn't a mana ability, `P0` controlling the lands `with` it.
    let pays = |land: &str, with: &[&str], rain: bool, red: u32| {
        supported(land);
        let mut t = main_phase();
        let land = t.battlefield(P0, land);
        for l in with {
            t.battlefield(P0, l);
        }
        if rain {
            add_mana(&mut t, P0, ManaType::B, 1);
            let rain = t.hand(P0, "Rain of Filth");
            t.cast(P0, rain).go();
            t.resolve();
        }
        t.graveyard(P0, "Grizzly Bears");
        add_mana(&mut t, P0, ManaType::R, red);
        t.g.recompute();
        t.g.turn.priority = Some(P0);
        let act = |a: &&Ability| matches!(&a.kind, AbilityKind::Activated(x) if !x.is_mana_ability);
        let ability = t.g.obj(land).chars.abilities.iter().find(act).unwrap().uid;
        let activate = Action::Activate {
            source: land,
            ability,
        };
        let offered = t.g.legal_actions(P0).contains(&activate);
        assert_eq!(t.g.perform_action(P0, activate).is_ok(), offered);
        offered.then(|| zone_now(&t, land))
    };
    assert_eq!(pays("Hostile Desert", &[], true, 0), Some(Zone::Exile));
    assert_eq!(pays("Hostile Desert", &[], false, 0), None);
    // With the Bears and Rain of Filth there, one card is missing.
    assert_eq!(pays("Mines of Moria", &[], true, 4), None);
    let other = pays("Mines of Moria", &["Mountain"], true, 4);
    assert_eq!(other, Some(Zone::Battlefield));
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

/// `P0` with Underworld Breach ("... The escape cost is equal to the card's mana cost plus exile
/// three other cards from your graveyard."), `permanents`, and `spell` with `others` Forests in
/// the graveyard: the game and the spell's card.
fn escaping(spell: &str, permanents: &[&str], others: usize) -> (TestGame, ObjectId) {
    supported(spell);
    let mut t = main_phase();
    t.battlefield(P0, "Underworld Breach");
    for name in permanents {
        supported(name);
        t.battlefield(P0, name);
    }
    for _ in 0..others {
        t.graveyard(P0, "Forest");
    }
    let card = t.graveyard(P0, spell);
    (t, card)
}

/// Escaping with Underworld Breach and two other cards in the graveyard, Lotus Petal being the
/// third: Memnite ({0}) can't be cast, but a spell that costs {X} can with an X that leaves mana
/// to pay, though not with X = 0. For Stonecoil Serpent that's 1, or 2 with Foundry Inspector
/// ("Artifact spells you cast cost {1} less to cast."); Walking Ballista ({X}{X}) needs one more
/// mana than the Petal's. So too Corrosive Gale ({X}{G/P}), whose Phyrexian symbol Blood Vassal's
/// {B}{B} can't pay.
#[test]
fn a_spell_that_costs_only_x_is_fed_with_some_x() {
    cr!("601.2b", "601.2f", "601.2g", "702.138a");
    interp!("castability-is-optimistic");
    let escape = CastMethod::Keyword(KeywordKind::Escape);
    let rows: [(&str, &[&str], Option<i32>); 7] = [
        ("Memnite", &["Lotus Petal"], None),
        ("Stonecoil Serpent", &["Lotus Petal"], Some(1)),
        (
            "Stonecoil Serpent",
            &["Lotus Petal", "Foundry Inspector"],
            Some(2),
        ),
        ("Walking Ballista", &["Lotus Petal"], None),
        ("Walking Ballista", &["Lotus Petal", "Forest"], Some(1)),
        ("Corrosive Gale", &["Blood Vassal"], Some(2)),
        ("Mutagenic Growth", &["Blood Vassal"], None),
    ];
    for (spell, permanents, x) in rows {
        let what = format!("{spell}, {permanents:?}");
        let (mut t, card) = escaping(spell, permanents, 1);
        assert!(!can_cast(&mut t, P0, card, escape.clone()), "{what}");
        let (mut t, card) = escaping(spell, permanents, 2);
        let castable = can_cast(&mut t, P0, card, escape.clone());
        assert_eq!(castable, x.is_some(), "{what}");
        let cast = t.cast(P0, card).method(escape.clone()).try_go();
        assert_eq!(cast.is_ok(), x.is_some(), "{what}");
        if let (Ok(id), Some(_)) = (cast, x) {
            assert_eq!(t.obj(id).stack.as_ref().unwrap().x, x, "{what}");
            let fed = t.named_on_battlefield(permanents[0]);
            assert_eq!((fed.len(), t.g.exile.len()), (0, 3), "{what}");
        }
    }
}

/// Nor is the cheapest way to cast a spell the easiest to pay for when only another choice leaves
/// mana to pay: an optional additional cost (Everflowing Chalice's multikicker {2}; offspring {2},
/// which Zinnia gives Memnite; "you may pay any amount of mana", Chorus of the Conclave), which
/// then must be paid, or not to pay Defiler of Instinct's 2 life for {R} less, which isn't
/// offered then. With a third other card in the graveyard they're a free choice.
#[test]
fn a_dearer_way_to_cast_a_spell_can_be_the_only_one() {
    cr!("601.2b", "601.2f", "601.2g", "702.138a");
    interp!(
        "castability-is-optimistic",
        "unaffordable-choices-arent-offered"
    );
    let escape = CastMethod::Keyword(KeywordKind::Escape);
    let rows: [(&str, &[&str], (Option<u32>, u32)); 4] = [
        (
            "Everflowing Chalice",
            &["Lotus Petal", "Forest"],
            (Some(1), 1),
        ),
        (
            "Memnite",
            &["Lotus Petal", "Forest", "Zinnia, Valley's Voice"],
            (Some(1), 1),
        ),
        (
            "Memnite",
            &["Lotus Petal", "Chorus of the Conclave"],
            (Some(1), 1),
        ),
        (
            "Goblin Guide",
            &["Lotus Petal", "Defiler of Instinct"],
            (None, 0),
        ),
    ];
    for (spell, permanents, (least, times)) in rows {
        for others in 1..=3 {
            let what = format!("{spell}, {permanents:?}, {others} other cards");
            let (mut t, card) = escaping(spell, permanents, others);
            let castable = can_cast(&mut t, P0, card, escape.clone());
            assert_eq!(castable, others > 1, "{what}");
            let cast = t.cast(P0, card).method(escape.clone()).try_go();
            assert_eq!(cast.is_ok(), others > 1, "{what}");
            let Ok(id) = cast else {
                continue;
            };
            let min = t.asked().into_iter().find_map(|(_, d)| match d {
                Decision::OptionalCost { min, .. } => Some(min),
                _ => None,
            });
            let needed = others == 2;
            assert_eq!(min, if needed { least } else { Some(0) }, "{what}");
            let paid = &t.obj(id).stack.as_ref().unwrap().cast.paid;
            let own =
                |n: &&smol_str::SmolStr| !matches!(n.as_str(), "escape" | "kicker" | "kicked");
            let paid = paid.iter().filter(own).count() as u32;
            assert_eq!(
                paid,
                if needed { times } else { 0 },
                "{what}: {:?}",
                t.asked()
            );
            let petal = t.named_on_battlefield("Lotus Petal").len();
            // (The Guide's {R} takes the Petal in any case.)
            let used = needed || spell == "Goblin Guide";
            assert_eq!((petal, t.g.exile.len()), (usize::from(!used), 3), "{what}");
            assert_eq!(t.life(P0), 20, "{what}");
        }
    }
}

/// With both Zinnia and Defiler of Instinct, offspring {2} isn't said to be needed for Goblin
/// Guide, which can be cast for {R} if the 2 life isn't paid either. Once offspring is chosen, the
/// 2 life is needed: Lotus Petal and a Forest make only {2}.
#[test]
fn a_cost_isnt_needed_if_a_dearer_way_does_without_it() {
    cr!("601.2b", "601.2f", "601.2g", "702.138a");
    interp!("unaffordable-choices-arent-offered");
    let escape = CastMethod::Keyword(KeywordKind::Escape);
    let permanents = [
        "Lotus Petal",
        "Forest",
        "Zinnia, Valley's Voice",
        "Defiler of Instinct",
    ];
    for (offspring, asked, life) in [
        (Answer::Default, vec![0], 20),
        (Answer::Bool(false), vec![0], 20),
        (Answer::Bool(true), vec![0, 1], 18),
    ] {
        let (mut t, card) = escaping("Goblin Guide", &permanents, 2);
        t.answer(P0, DecisionKind::OptionalCost, offspring);
        t.cast(P0, card).method(escape.clone()).go();
        let mins = t.asked().into_iter().filter_map(|(_, d)| match d {
            Decision::OptionalCost { min, .. } => Some(min),
            _ => None,
        });
        assert_eq!((mins.collect::<Vec<_>>(), t.life(P0)), (asked, life));
        assert_eq!(t.g.exile.len(), 3);
    }
}

/// What makes a spell cheaper can be its target too: with two other cards in the graveyard, Not
/// of This World ({7}; "This spell costs {7} less to cast if it targets a spell or ability that
/// targets a creature you control with power 7 or greater.") can only target the spell for which
/// it costs {7}, paid with Lotus Petal's mana among other. That's the target offered.
#[test]
fn a_target_that_makes_the_spell_free_can_leave_it_unpayable() {
    cr!("601.2c", "601.2f", "601.2g", "702.138a");
    interp!("castability-is-optimistic");
    let escape = CastMethod::Keyword(KeywordKind::Escape);
    for (others, forests, to_bears, to_baloth) in [
        (2, 6, true, false),
        (2, 5, false, false),
        (3, 0, false, true),
        (3, 6, true, true),
    ] {
        let what = format!("{others} other cards, {forests} Forests");
        let mut permanents = vec!["Lotus Petal", "Grizzly Bears", "Enormous Baloth"];
        permanents.resize(3 + forests, "Forest");
        let (mut t, card) = escaping("Not of This World", &permanents, others);
        t.set_step(P1, Step::PrecombatMain);
        t.lands(P1, "Mountain", 2);
        let bolts = ["Grizzly Bears", "Enormous Baloth"].map(|name| {
            let target = t.named_on_battlefield(name)[0];
            let bolt = t.hand(P1, "Lightning Bolt");
            t.cast(P1, bolt).target(target).go()
        });
        let castable = can_cast(&mut t, P0, card, escape.clone());
        assert_eq!(castable, to_bears || to_baloth, "{what}");
        let cast = t.cast(P0, card).method(escape.clone()).try_go();
        assert_eq!(cast.is_ok(), castable, "{what}");
        if castable {
            let targets = t.asked().into_iter().rev().find_map(|(_, d)| match d {
                Decision::ChooseTargets { candidates, .. } => Some(candidates),
                _ => None,
            });
            let expected = bolts.iter().zip([to_bears, to_baloth]);
            let expected = expected
                .filter(|(_, b)| *b)
                .map(|(id, _)| Entity::Object(*id));
            assert_eq!(targets.unwrap(), expected.collect::<Vec<_>>(), "{what}");
            assert_eq!(t.g.exile.len(), 3, "{what}");
        }
    }
}

/// Gorex, the Tombshell ({6}{B}{B}; "As an additional cost to cast this spell, you may exile any
/// number of creature cards from your graveyard. This spell costs {2} less to cast for each card
/// exiled this way.") with no creature card in the graveyard: how many can be exiled depends on
/// the Blood Vassals sacrificed for the mana. With five mana, two Vassals' included, it can only
/// be cast with both exiled: one exiled isn't enough.
#[test]
fn a_cost_that_exiles_any_number_of_cards() {
    cr!("601.2b", "601.2f", "601.2g", "601.2h");
    interp!("unaffordable-choices-arent-offered", "default-cost-helpers");
    supported("Gorex, the Tombshell");
    for (swamps, vassals, offered) in [
        (5, 0, None),
        (4, 1, Some((1, 1))),
        (1, 2, Some((2, 2))),
        (2, 2, Some((1, 2))),
        (6, 1, Some((0, 1))),
    ] {
        let what = format!("{swamps} Swamps and {vassals} Blood Vassals");
        let mut t = main_phase();
        t.lands(P0, "Swamp", swamps);
        for _ in 0..vassals {
            t.battlefield(P0, "Blood Vassal");
        }
        let gorex = t.hand(P0, "Gorex, the Tombshell");
        let castable = can_cast(&mut t, P0, gorex, CastMethod::Normal);
        assert_eq!(castable, offered.is_some(), "{what}");
        let cast = t.cast(P0, gorex).try_go();
        assert_eq!(cast.is_ok(), offered.is_some(), "{what}");
        let asked = t.asked().into_iter().find_map(|(_, d)| match d {
            Decision::OptionalCost { min, max, .. } => Some((min, max.unwrap())),
            _ => None,
        });
        assert_eq!(asked, offered, "{what}");
        let exiled = offered.map_or(0, |(min, _)| min as usize);
        assert_eq!(t.g.exile.len(), exiled, "{what}");
    }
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
