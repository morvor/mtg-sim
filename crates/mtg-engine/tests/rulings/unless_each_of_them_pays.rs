//! "[Each of several players does something] unless they pay" (CR 118.12a): the players decide
//! in APNAP order, each paying mana as they decide to; then what wasn't paid for is dealt with
//! at the same time (CR 101.4, 608.2e, 608.2f), as the rulings of Tariff, Fade Away, Whirlwind
//! Denial and Decoy Gambit say.

use crate::r_s01_common::{supported, watch};
use crate::r_s02_common::create_token;
use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn pays(d: &Decision) -> bool {
    matches!(d, Decision::YesNo { .. })
}

/// The nontoken creatures on the battlefield, and the number of cards in P0's hand.
fn creatures_and_p0s_hand(g: &Game) -> (usize, usize) {
    let creatures = g.battlefield.iter().map(|o| g.obj(*o));
    let creatures = creatures.filter(|o| o.is_card() && o.chars.is_creature());
    (creatures.count(), g.player(P0).hand.len())
}

/// How many triggered abilities of Blood Artist ("Whenever this creature or another creature
/// dies, target player loses 1 life and you gain 1 life.") resolved.
fn artist_triggers(t: &TestGame) -> usize {
    let resolved = |l: &&game::LogEntry| l.text.starts_with("Resolving Blood Artist ability");
    t.g.log.iter().filter(resolved).count()
}

#[test]
fn tariffs_creatures_are_all_sacrificed_once_every_player_has_decided() {
    cr!("101.4", "608.2e", "603.10a");
    ruling!(
        "Tariff",
        "All creatures sacrificed this way are sacrificed at the same time."
    );
    supported("Tariff");
    // Blood Artist sees both creatures die, whichever player controls it.
    for (first, second) in [
        ("Blood Artist", "Hill Giant"),
        ("Hill Giant", "Blood Artist"),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, first);
        t.battlefield(P1, second);
        t.lands(P1, "Badlands", 4);
        let as_p1_decides = watch(&mut t, P1, pays, creatures_and_p0s_hand);
        t.lands(P0, "Plains", 2);
        let tariff = t.hand(P0, "Tariff");
        t.cast(P0, tariff).go();
        let from = t.asked().len();
        t.resolve_all();
        assert_eq!(*as_p1_decides.lock().unwrap(), [(2, 0)]);
        assert_eq!(artist_triggers(&t), 2, "{first}, {second}");
        // Each player is asked about their own creature.
        for p in [P0, P1] {
            let question = t.offered_since(from).iter().find_map(|(q, d)| match d {
                Decision::ChooseEntities { prompt, .. } if *q == p => Some(prompt.clone()),
                _ => None,
            });
            assert_eq!(
                question.as_deref(),
                Some("Choose a creature with the greatest mana value among creatures you control. Sacrifice it unless you pay its mana cost"),
                "{p}"
            );
        }
    }
}

#[test]
fn fade_away_sacrifices_what_the_players_chose_at_the_same_time() {
    cr!("101.4", "608.2f", "603.10a");
    ruling!("Fade Away", "all the sacrifices are done at the same time");
    supported("Fade Away");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let artist = t.battlefield(P0, "Blood Artist");
    let giant = t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Island", 3);
    t.answer_choose(P0, &[Entity::Object(artist)]);
    t.answer_choose(P1, &[Entity::Object(giant)]);
    let fade = t.hand(P0, "Fade Away");
    t.cast(P0, fade).go();
    t.resolve_all();
    assert!(!t.on_battlefield(artist) && !t.on_battlefield(giant));
    assert_eq!(artist_triggers(&t), 2);
}

#[test]
fn a_creature_sacrificed_to_pay_for_another_still_has_to_be_paid_for() {
    cr!("608.2f", "608.2h", "118.12a");
    ruling!(
        "Fade Away",
        "you can’t sacrifice one creature in order to pay for another and thereby avoid payment for the first"
    );
    supported("Phyrexian Altar");
    // P0 pays for Grizzly Bears with Hill Giant ("Sacrifice a creature: Add one mana of any
    // color."), and sacrifices an Island for the Giant, which they no longer control.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let altar = t.battlefield(P0, "Phyrexian Altar");
    let islands = t.lands(P0, "Island", 3);
    let fade = t.hand(P0, "Fade Away");
    t.cast(P0, fade).go();
    t.answer_yes(P0, true).answer_yes(P0, false);
    for chosen in [giant, islands[0]] {
        t.answer_choose(P0, &[Entity::Object(chosen)]);
    }
    t.resolve_all();
    let there = [bears, giant, altar, islands[0], islands[1], islands[2]];
    let there = there.map(|o| t.on_battlefield(o));
    let expected = [true, false, true, false, true, true];
    assert_eq!(there, expected, "{}", t.dump_log());
}

#[test]
fn a_permanent_used_to_pay_for_one_creature_isnt_sacrificed_for_another() {
    cr!("608.2f", "118.12a");
    // P0 chooses their Treasure for the first creature and an Island for the second, then
    // sacrifices the Treasure for the mana that pays for the third: they choose something else
    // for the first, not the Island again.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let creatures = ["Grizzly Bears", "Hill Giant", "Craw Wurm"].map(|c| t.battlefield(P0, c));
    let islands = t.lands(P0, "Island", 3);
    let treasure = create_token(&mut t, P0, "Treasure");
    for pays in [false, false, true] {
        t.answer_yes(P0, pays);
    }
    for chosen in [treasure, islands[0], islands[1]] {
        t.answer_choose(P0, &[Entity::Object(chosen)]);
    }
    let fade = t.hand(P0, "Fade Away");
    t.cast(P0, fade).go();
    let from = t.asked().len();
    t.resolve_all();
    let offered = t.asked()[from..].iter().rev().find_map(|(_, d)| match d {
        Decision::ChooseEntities { candidates, .. } => Some(candidates.clone()),
        _ => None,
    });
    let others = creatures.iter().chain(&islands[1..]).copied();
    let mut offered = offered.expect("a choice");
    offered.sort();
    let mut others: Vec<Entity> = others.map(Entity::Object).collect();
    others.sort();
    assert_eq!(offered, others);
    let gone = [treasure, islands[0], islands[1]];
    assert!(
        gone.iter().all(|o| !t.on_battlefield(*o)),
        "{}",
        t.dump_log()
    );
    let stay = creatures.iter().chain(&islands[2..]);
    assert!(stay.copied().all(|o| t.on_battlefield(o)));
}

#[test]
fn each_opponent_sacrifices_a_permanent_unless_they_pay_at_the_same_time() {
    cr!("101.4", "608.2e", "603.10a");
    supported("Rishadan Cutpurse");
    // "When this creature enters, each opponent sacrifices a permanent of their choice unless
    // they pay {1}." P1 can't pay, P2 doesn't: Blood Artist sees both creatures die.
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    let artist = t.battlefield(P1, "Blood Artist");
    let giant = t.battlefield(P2, "Hill Giant");
    t.lands(P2, "Mountain", 1);
    t.answer_choose(P1, &[Entity::Object(artist)]);
    t.answer_choose(P2, &[Entity::Object(giant)]);
    let as_p2_decides = watch(&mut t, P2, pays, creatures_and_p0s_hand);
    t.lands(P0, "Island", 3);
    let cutpurse = t.hand(P0, "Rishadan Cutpurse");
    t.cast(P0, cutpurse).go();
    t.resolve_all();
    // (With Rishadan Cutpurse.)
    assert_eq!(*as_p2_decides.lock().unwrap(), [(3, 0)]);
    assert!(!t.on_battlefield(artist) && !t.on_battlefield(giant));
    assert_eq!(artist_triggers(&t), 2);
}

#[test]
fn the_cards_drawn_instead_come_first_then_the_creatures_return_at_the_same_time() {
    cr!("101.4", "608.2e");
    ruling!(
        "Decoy Gambit",
        "After all choices are made, you draw the appropriate number of cards. After you’ve drawn, the appropriate creatures are all simultaneously returned to their owners’ hands."
    );
    supported("Decoy Gambit");
    let mut t = TestGame::new(4);
    t.set_step(P0, Step::PrecombatMain);
    let bears: Vec<ObjectId> = [P1, P2, P3]
        .into_iter()
        .map(|p| t.battlefield(p, "Grizzly Bears"))
        .collect();
    for b in &bears {
        t.answer_targets(P0, &[Entity::Object(*b)]);
    }
    t.lands(P0, "Island", 3);
    let gambit = t.hand(P0, "Decoy Gambit");
    // Only P2 has P0 draw a card.
    t.answer_yes(P2, true);
    t.cast(P0, gambit).go();
    let hand = t.hand_size(P0);
    let as_p3_decides = watch(&mut t, P3, pays, creatures_and_p0s_hand);
    let from = t.asked().len();
    t.resolve_all();
    let Decision::YesNo { prompt, .. } = &t.asked()[from].1 else {
        panic!("{:?}", t.asked()[from]);
    };
    let question = format!(
        "Have P0 draw a card? If you don't, return Grizzly Bears #{} to its owner's hand",
        bears[0].0
    );
    assert_eq!(prompt, &question);
    assert_eq!(*as_p3_decides.lock().unwrap(), [(3, hand)]);
    assert_eq!(t.hand_size(P0), hand + 1);
    let there: Vec<bool> = bears.iter().map(|b| t.on_battlefield(*b)).collect();
    assert_eq!(there, [false, true, false]);
    let at = |what: &str| t.g.log.iter().position(|l| l.text.contains(what));
    let (drawn, returned) = (at("(Draw)"), at("moves Battlefield -> Hand"));
    assert!(drawn.is_some() && drawn < returned, "{}", t.dump_log());
}

#[test]
fn owners_decide_in_turn_order_whoever_controls_their_permanents() {
    cr!("101.4", "608.2f", "118.12a");
    supported("Cut the Tethers");
    // "For each Spirit, return it to its owner's hand unless that player pays {3}.": P0 owns the
    // Spirit P1 controls, and the other way round.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    for (owner, controller) in [(P1, P0), (P0, P1)] {
        let spirit = t.battlefield(owner, "Gnarled Mass");
        t.g.objects[spirit.0 as usize].base_controller = controller;
        t.lands(owner, "Wastes", 3);
    }
    t.g.recompute();
    t.lands(P0, "Island", 4);
    let tethers = t.hand(P0, "Cut the Tethers");
    t.cast(P0, tethers).go();
    let from = t.asked().len();
    t.resolve_all();
    let asked: Vec<PlayerId> = t.asked()[from..]
        .iter()
        .filter(|(_, d)| pays(d))
        .map(|(p, _)| *p)
        .collect();
    assert_eq!(asked, [P0, P1]);
}

#[test]
fn a_second_player_cant_have_you_draw_more_cards_than_you_may() {
    cr!("121.2b", "121.3a");
    supported("Narset, Parter of Veils");
    // "Each opponent can't draw more than one card each turn." P1's choice has P0 draw their one
    // card, so P2 can't make the same choice, though P0 hasn't drawn it yet.
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P1, "Narset, Parter of Veils");
    let bears = [P1, P2].map(|p| t.battlefield(p, "Grizzly Bears"));
    for b in bears {
        t.answer_targets(P0, &[Entity::Object(b)]);
    }
    t.lands(P0, "Island", 3);
    let gambit = t.hand(P0, "Decoy Gambit");
    t.answer_yes(P1, true).answer_yes(P2, true);
    t.cast(P0, gambit).go();
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
    assert_eq!(bears.map(|b| t.on_battlefield(b)), [true, false]);
}

#[test]
fn lands_nobody_pays_for_are_destroyed_at_the_same_time() {
    cr!("608.2f", "118.12a", "603.10a");
    supported("Cleansing");
    supported("Ashaya, Soul of the Wild");
    // "For each land, destroy that land unless any player pays 1 life." "Nontoken creatures you
    // control are Forest lands in addition to their other types.": Blood Artist sees the other
    // creature that is a land die at the same time as it.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    for creature in ["Ashaya, Soul of the Wild", "Blood Artist", "Hill Giant"] {
        t.battlefield(P1, creature);
    }
    let there = watch(&mut t, P1, pays, creatures_and_p0s_hand);
    t.lands(P0, "Plains", 3);
    let cleansing = t.hand(P0, "Cleansing");
    t.cast(P0, cleansing).go();
    t.resolve_all();
    // (P1 is asked about each creature and each of P0's Plains.)
    assert_eq!(*there.lock().unwrap(), [(3, 0); 6]);
    assert!(t.g.battlefield.is_empty(), "{}", t.dump_log());
    assert_eq!(artist_triggers(&t), 3);
}

#[test]
fn a_spirit_sacrificed_to_pay_for_another_isnt_returned_from_the_graveyard() {
    cr!("400.7", "608.2f", "118.12a");
    supported("Verdant Eidolon");
    // "For each Spirit, return it to its owner's hand unless that player pays {3}." P1 doesn't
    // pay for Verdant Eidolon ("{G}, Sacrifice this creature: Add three mana of any one
    // color."), then pays for Gnarled Mass with it.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let eidolon = t.battlefield(P1, "Verdant Eidolon");
    let mass = t.battlefield(P1, "Gnarled Mass");
    t.battlefield(P1, "Forest");
    t.answer_yes(P1, false).answer_yes(P1, true);
    t.lands(P0, "Island", 4);
    let tethers = t.hand(P0, "Cut the Tethers");
    t.cast(P0, tethers).go();
    t.resolve_all();
    assert!(t.on_battlefield(mass), "{}", t.dump_log());
    assert!(t.in_graveyard(P1, "Verdant Eidolon"));
    assert!(!t.on_battlefield(eidolon) && t.hand_size(P1) == 0);
}
