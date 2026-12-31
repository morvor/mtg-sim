//! Melding (CR 701.42, 713): the melded permanent enters from exile, where it's two cards until
//! then and stays two cards if it doesn't enter; and which objects an ability that melds means as
//! it resolves.

use crate::merged_permanents_second_look::{melded, RATS};
use crate::r105_util::{card_with, static_ab};
use crate::r614_audit_common::{obj, plus_counters};
use mtg_engine::ability::{Filter, Restriction, StaticEffect, ZoneKind};
use mtg_engine::card::card;
use mtg_engine::events::Event;
use mtg_engine::game::GameConfig;
use mtg_engine::merge;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const HOST: &str = "Chittering Host";

/// The beginning of combat on P0's turn: "if you both own and control this creature and a
/// creature named Midnight Scavengers, exile them, then meld them into Chittering Host." (Graf
/// Rats) has triggered and is on the stack.
fn rats_ability(t: &mut TestGame) {
    t.set_step(P0, Step::PrecombatMain);
    t.advance_to_step(Step::BeginningOfCombat);
    t.settle();
    assert_eq!(t.g.stack.len(), 1, "{}", t.dump_log());
}

fn rats_and_scavengers(t: &mut TestGame) -> [ObjectId; 2] {
    RATS.map(|c| t.battlefield(P0, c))
}

/// Whose libraries were shuffled since event `from`.
fn shuffles(t: &TestGame, from: usize) -> Vec<PlayerId> {
    let of = |e: &Event| match e {
        Event::Shuffled { player } => Some(*player),
        Event::ShuffledByAnother { library, .. } => Some(*library),
        _ => None,
    };
    t.g.turn_events[from..].iter().filter_map(of).collect()
}

/// `p` casts Ray of Command ("Untap target creature an opponent controls and gain control of it
/// until end of turn. ...") on `creature`.
fn ray_of_command(t: &mut TestGame, p: PlayerId, creature: ObjectId) {
    t.lands(p, "Island", 4);
    let ray = t.hand(p, "Ray of Command");
    t.g.turn.priority = Some(p);
    t.cast(p, ray).target(creature).go();
    t.resolve();
    assert_eq!(t.obj(creature).controller, p);
}

// --- From exile ----------------------------------------------------------------------------------

#[test]
fn a_melded_permanent_enters_from_exile() {
    cr!("701.42a", "713.1a", "713.6");
    let mut t = TestGame::new(2);
    rats_and_scavengers(&mut t);
    // "... whenever a permanent you control enters from exile, put a +1/+1 counter on each
    // creature you control."
    let zuko = t.battlefield(P0, "Fire Lord Zuko");
    // "Whenever one or more nontoken creatures enter, if one or more of them entered from exile
    // or was cast from exile, you draw a card."
    t.battlefield(P0, "Extraordinary Journey");
    rats_ability(&mut t);
    let hand = t.hand_size(P0);
    t.resolve_all();
    // The two cards were in exile, and entered as a single permanent.
    let host = t.named_on_battlefield(HOST);
    assert_eq!(host.len(), 1, "{}", t.dump_log());
    assert_eq!(plus_counters(&t, zuko), 1);
    assert_eq!(plus_counters(&t, host[0]), 1);
    assert_eq!(t.hand_size(P0), hand + 1);
    assert!(t.g.exile.is_empty());
}

#[test]
fn the_two_cards_are_exiled_if_the_melded_permanent_would_be_exiled_instead() {
    cr!("406.7", "614.6", "713.1b", "713.5a");
    // Containment Priest: "If a nontoken creature would enter and it wasn't cast, exile it
    // instead."
    for p in [P0, P1] {
        let mut t = TestGame::new(2);
        let cards = rats_and_scavengers(&mut t);
        t.battlefield(p, "Containment Priest");
        rats_ability(&mut t);
        t.resolve_all();
        // In exile they are two cards, each with the characteristics of its front face.
        assert!(t.named_on_battlefield(HOST).is_empty());
        assert_eq!(t.g.exile.len(), 2, "{}", t.dump_log());
        for (was, name, mv) in [(cards[0], RATS[0], 2), (cards[1], RATS[1], 5)] {
            let now = t.g.find_in_zone(Zone::Exile, name);
            assert_eq!(now.len(), 1, "{name}");
            assert_eq!(t.g.mana_value_of(now[0]), mv);
            assert!(!merge::is_merged(&t.g, now[0]));
            // Exiled to be melded, and exiled again instead of entering.
            let first = t.obj(was).next.expect("exiled");
            assert_eq!(t.obj(first).next, Some(now[0]), "{name}");
        }
    }
}

#[test]
fn the_two_cards_are_shuffled_into_the_library_if_the_melded_permanent_would_be() {
    cr!("614.6", "701.24a", "713.5a");
    let mut t = TestGame::new(2);
    rats_and_scavengers(&mut t);
    t.set_step(P0, Step::PrecombatMain);
    // "Until end of turn, if one or more creatures would enter from exile or after being cast
    // from exile, their owners shuffle them into their libraries instead."
    t.lands(P1, "Island", 2);
    let blink = t.hand(P1, "Don't Blink");
    t.g.turn.priority = Some(P1);
    t.cast(P1, blink).go();
    t.resolve();
    rats_ability(&mut t);
    let (library, from) = (t.library_size(P0), t.g.turn_events.len());
    t.resolve_all();
    assert!(t.named_on_battlefield(HOST).is_empty());
    assert!(t.g.exile.is_empty(), "{}", t.dump_log());
    assert_eq!(t.library_size(P0), library + 2);
    for name in RATS {
        assert_eq!(t.g.find_in_zone(Zone::Library(P0), name).len(), 1, "{name}");
    }
    assert_eq!(shuffles(&t, from), vec![P0]);
}

#[test]
fn a_commander_about_to_meld_goes_to_the_command_zone_instead_of_the_library() {
    cr!("903.3b", "903.9b", "903.9c");
    // Either card is P0's commander. Gisela, the Broken Blade: "At the beginning of your end
    // step, if you both own and control Gisela and a creature named Bruna, the Fading Light,
    // exile them, then meld them into Brisela, Voice of Nightmares."
    let pair = ["Gisela, the Broken Blade", "Bruna, the Fading Light"];
    for commander in 0..2 {
        let mut t = TestGame::with_config(2, GameConfig::commander_game());
        t.set_step(P0, Step::PrecombatMain);
        let ids = pair.map(|c| t.battlefield(P0, c));
        t.g.objects[ids[commander].0 as usize].is_commander = true;
        let name = pair[commander].into();
        t.g.players[P0.idx()].commander_names.push(name);
        t.lands(P1, "Island", 2);
        let blink = t.hand(P1, "Don't Blink");
        t.g.turn.priority = Some(P1);
        t.cast(P1, blink).go();
        t.resolve();
        let library = t.library_size(P0);
        t.advance_to_step(Step::End);
        t.settle();
        // (Exiled first, it stays in exile until state-based actions are checked, CR 903.9a.)
        t.answer_yes(P0, true);
        t.resolve_all();
        let from = t.g.obj(t.g.command[0]).chars.name.clone();
        assert_eq!(from.as_str(), pair[commander], "{}", t.dump_log());
        let other = pair[1 - commander];
        assert_eq!(t.g.find_in_zone(Zone::Library(P0), other).len(), 1);
        assert_eq!(t.library_size(P0), library + 1);
        assert!(t.g.exile.is_empty() && t.g.battlefield.iter().all(|o| !ids.contains(o)));
    }
}

#[test]
fn meld_cards_that_cant_enter_from_exile_stay_there() {
    cr!("614.17", "701.42c");
    // "Cards can't enter from exile" (as an effect of the plane Bad Wolf Bay says).
    let cant = StaticEffect::Restriction(Restriction::CantEnterFrom {
        what: Filter::Card,
        zones: vec![ZoneKind::Exile],
    });
    let cage = card_with(
        "Cage of Exile",
        "{1}",
        "Artifact",
        None,
        vec![static_ab(cant)],
    );
    let mut t = TestGame::new(2);
    t.custom(P1, cage, Zone::Battlefield);
    rats_and_scavengers(&mut t);
    rats_ability(&mut t);
    t.resolve_all();
    assert!(t.named_on_battlefield(HOST).is_empty());
    assert!(RATS.iter().all(|c| t.in_exile(c)), "{}", t.dump_log());
    assert_eq!(t.g.exile.len(), 2);
    // Nothing else is left of the permanent they'd have been: the game has the two cards.
    let there = |o: &&mtg_engine::object::GameObject| o.next.is_none() && o.zone == Zone::Exile;
    assert_eq!(t.g.objects.iter().filter(there).count(), 2);
}

// --- What the ability means as it resolves ---------------------------------------------------------

#[test]
fn a_meld_ability_whose_creature_has_left_does_nothing() {
    cr!("400.7", "701.42a");
    let mut t = TestGame::new(2);
    let [rats, scavengers] = rats_and_scavengers(&mut t);
    rats_ability(&mut t);
    t.g.destroy(rats, None);
    t.resolve_all();
    assert!(t.in_graveyard(P0, RATS[0]));
    assert!(t.g.is_live(scavengers) && t.g.exile.is_empty());
}

#[test]
fn a_meld_ability_means_permanents_you_control_as_it_resolves() {
    cr!("603.4", "701.42a");
    // P1 gains control of either creature in response.
    for taken in 0..2 {
        let mut t = TestGame::new(2);
        let both = rats_and_scavengers(&mut t);
        rats_ability(&mut t);
        ray_of_command(&mut t, P1, both[taken]);
        t.resolve_all();
        assert!(t.named_on_battlefield(HOST).is_empty());
        assert!(t.g.is_live(both[0]) && t.g.is_live(both[1]), "{taken}");
        assert!(t.g.exile.is_empty());
    }
}

#[test]
fn a_partner_that_isnt_a_creature_isnt_exiled_to_meld() {
    cr!("205.1b", "603.4", "701.42a");
    // Gisela, the Broken Blade: "... if you both own and control Gisela and a creature named
    // Bruna, the Fading Light, ..." Song of the Dryads: "Enchanted permanent is a colorless
    // Forest land."
    for song in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let gisela = t.battlefield(P0, "Gisela, the Broken Blade");
        let bruna = t.battlefield(P0, "Bruna, the Fading Light");
        if song {
            let aura = t.battlefield(P1, "Song of the Dryads");
            t.g.attach(aura, obj(bruna));
            t.g.recompute();
            assert_eq!(t.obj(bruna).chars.name, "Bruna, the Fading Light");
        }
        t.advance_to_step(Step::End);
        t.settle();
        t.resolve_all();
        let melded = t.named_on_battlefield("Brisela, Voice of Nightmares");
        assert_eq!(melded.len(), usize::from(!song), "{}", t.dump_log());
        assert_eq!(t.g.is_live(gisela) && t.g.is_live(bruna), song);
    }
}

#[test]
fn a_meld_card_isnt_its_own_partner() {
    cr!("612.7", "713.1a");
    // "Equipped creature gets +1/+1 and has all names of nonlegendary creature cards in addition
    // to its name.": Graf Rats is named Midnight Scavengers, but the ability "exiles both that
    // object and its counterpart".
    let mut t = TestGame::new(2);
    let rats = t.battlefield(P0, "Graf Rats");
    let kit = t.battlefield(P0, "Spy Kit");
    t.g.attach(kit, obj(rats));
    t.g.recompute();
    assert!(t.obj(rats).chars.has_name("Midnight Scavengers"));
    t.set_step(P0, Step::PrecombatMain);
    t.advance_to_step(Step::BeginningOfCombat);
    t.settle();
    t.resolve_all();
    assert!(t.g.is_live(rats) && t.g.exile.is_empty());
}

#[test]
fn meld_cards_of_two_pairs_stay_in_exile() {
    cr!("701.42b", "701.42c");
    ruling!(
        "Mishra, Claimed by Gix",
        "meld cards that don't form a meld pair can't be melded. If an effect instructs a player to meld cards that can't be melded, those cards remain in exile."
    );
    // Hanweir Garrison, equipped with Spy Kit, is named Midnight Scavengers.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Graf Rats");
    let garrison = t.battlefield(P0, "Hanweir Garrison");
    let kit = t.battlefield(P0, "Spy Kit");
    t.g.attach(kit, obj(garrison));
    rats_ability(&mut t);
    t.resolve_all();
    assert!(t.in_exile("Graf Rats") && t.in_exile("Hanweir Garrison"));
    assert_eq!(t.g.exile.len(), 2);
    // (Nor as what either of them melds into.)
    let cards = ["Graf Rats", "Hanweir Garrison"].map(|c| t.g.find_in_zone(Zone::Exile, c)[0]);
    for result in [HOST, "Hanweir, the Writhing Township"] {
        for [a, b] in [cards, [cards[1], cards[0]]] {
            assert!(merge::meld(&mut t.g, a, b, card(result), P0).is_none());
        }
    }
    assert_eq!(t.g.exile.len(), 2);
    // The same for Mishra: the Garrison, so equipped, attacks as "a creature named Phyrexian
    // Dragon Engine".
    let mut t = TestGame::new(2);
    let mishra = t.battlefield(P0, "Mishra, Claimed by Gix");
    let garrison = t.battlefield(P0, "Hanweir Garrison");
    let kit = t.battlefield(P0, "Spy Kit");
    t.g.attach(kit, obj(garrison));
    t.set_step(P0, Step::BeginningOfCombat);
    let at = |c| (c, Entity::Player(P1));
    t.attack(&[at(mishra), at(garrison)], &[]);
    t.resolve_all();
    for name in ["Mishra, Claimed by Gix", "Hanweir Garrison"] {
        assert!(t.in_exile(name), "{name}: {}", t.dump_log());
    }
    assert_eq!(t.g.exile.len(), 2);
}

#[test]
fn two_cards_meld_only_into_what_they_form() {
    cr!("701.42a", "701.42b", "701.42c");
    let mut t = TestGame::new(2);
    let [a, b] = RATS.map(|c| t.exile(P0, c));
    let other = card("Brisela, Voice of Nightmares");
    assert_eq!(merge::meld(&mut t.g, a, b, other, P0), None);
    assert!(t.g.is_live(a) && t.g.is_live(b) && t.g.battlefield.is_empty());
    let host = merge::meld(&mut t.g, a, b, card(HOST), P0);
    assert_eq!(t.g.battlefield, [host.expect("the melded permanent")]);
}

#[test]
fn the_player_chooses_which_of_the_exiled_cards_are_melded() {
    cr!("701.42a", "701.42c", "713.8c");
    interp!("any-meld-pair-among-the-exiled-cards-melds");
    // Chittering Host, equipped with Spy Kit, is named Midnight Scavengers: another Graf Rats is
    // exiled with it. Of the three cards, either Graf Rats is melded with the Scavengers.
    for lone in [false, true] {
        for scavengers_first in [false, true] {
            let mut t = TestGame::new(2);
            let host = melded(&mut t, P0, RATS, HOST);
            let kit = t.battlefield(P0, "Spy Kit");
            t.g.attach(kit, obj(host));
            let rats = t.battlefield(P0, "Graf Rats");
            rats_ability(&mut t);
            // (Asked for the first card, and if that's the Scavengers for the other.)
            let part = merge::physical_components(&t.g, host)[1];
            if scavengers_first {
                t.answer_choose_moved(P0, &[obj(part)]);
            }
            t.answer_choose_moved(P0, &[obj(if lone { rats } else { host })]);
            t.resolve_all();
            assert_eq!(t.named_on_battlefield(HOST).len(), 1, "{}", t.dump_log());
            let left = t.g.exile.clone();
            assert_eq!(left.len(), 1);
            assert_eq!(t.obj(left[0]).chars.name, "Graf Rats");
            let was = if lone { host } else { rats };
            assert_eq!(t.obj(left[0]).prev, Some(was), "{lone} {scavengers_first}");
        }
    }
}

#[test]
fn mishra_melds_only_if_it_attacks_too() {
    cr!("701.42a");
    // "Whenever you attack, ... If Mishra, Claimed by Gix and a creature named Phyrexian Dragon
    // Engine are attacking, and you both own and control them, exile them, then meld them ..."
    let mut t = TestGame::new(2);
    let mishra = t.battlefield(P0, "Mishra, Claimed by Gix");
    let engine = t.battlefield(P0, "Phyrexian Dragon Engine");
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(engine, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert!(
        t.g.is_live(mishra) && t.g.is_live(engine),
        "{}",
        t.dump_log()
    );
    // (The ability resolved: X is 1.)
    assert_eq!(t.life(P0), 21);
}
