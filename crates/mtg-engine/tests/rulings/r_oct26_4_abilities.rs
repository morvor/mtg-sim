//! Rulings item rulings-oct26-4 — activated and static abilities of Star Trek Commander's
//! cards (and Animate Artifact): costs that tap permanents, "can't be blocked" after blocks,
//! Command Chair, Seven of Nine's reflexive trigger, Spock, Data, Q, Maturation Chamber,
//! Benjamin Sisko, Lt. Arex, Optimization Annex, Pavel Chekov and Planet Killer.

use crate::r_oct26_1_common::e;
use crate::r_oct26_2_common::{asked_for_targets, can_respond, named_lands};
use crate::r_oct26_3_common::{dies, FOE};
use crate::r_oct26_4_common::could_attack;
use crate::r_p114_common::commander_on_battlefield;
use crate::r_p143_common::{library_top_first, set_library};
use crate::r_s01_common::{
    asked_since, attack_with, block_and_finish, stack_library, supported, tokens, watch,
};
use crate::r_s02_common::{can_activate, can_cast, can_play_land, create_token};
use crate::r_s03_common::{respond, to_blockers};
use crate::r_s04_common::{add_mana, hand_names, top_of_stack};
use crate::r_s05_common::enter;
use crate::r_s06_common::{activate_containing, attach_new, give_control};
use crate::r_s08_common::is_tapped;
use crate::r_s10_common::{attacking, blocking};
use crate::r_s24_common::choose_creature_type;
use crate::r_s25_common::{abilities_from, cast_new, name_now, targets_of};
use crate::r_s29_common::put_counters;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::facedown::can_look_at;
use mtg_engine::game::Game;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;
use rand::SeedableRng;
use std::collections::BTreeSet;

const P2E: Entity = Entity::Player(P2);

fn charge(t: &TestGame, id: ObjectId) -> u32 {
    t.counters(id, counters::CHARGE)
}

/// What costs offered `p` to tap (or otherwise choose) since decision `from`.
fn entities_offered(t: &TestGame, p: PlayerId, from: usize) -> Vec<Entity> {
    t.offered_since(from)
        .iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseEntities { candidates, .. } if *q == p => Some(candidates.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

// ---------------------------------------------------------------------------------------
// "can't be blocked this turn" after blocks; costs that tap a permanent without {T}
// ---------------------------------------------------------------------------------------

const JANEWAY: &str = "Captain Janeway, Endgame";

/// P0 makes `attacker` unblockable: with Jefferies Tube, Transwarp Hub, or (for Janeway
/// herself) her own ability.
fn make_unblockable(t: &mut TestGame, how: &str, attacker: ObjectId) {
    add_mana(t, P0, ManaType::C, 3);
    match how {
        JANEWAY => {
            let bears = t.battlefield_sick(P0, "Grizzly Bears");
            t.answer_choose(P0, &[e(bears)]);
            activate_containing(t, P0, attacker, "can't be blocked").unwrap();
            assert!(is_tapped(t, bears));
        }
        _ => {
            let source = t.battlefield(P0, how);
            put_counters(t, source, counters::CHARGE, 3);
            t.answer_targets(P0, &[e(attacker)]);
            activate_containing(t, P0, source, "can't be blocked").unwrap();
        }
    }
    t.resolve_all();
}

#[test]
fn a_blocked_creature_stays_blocked() {
    cr!("509.1h", "509.1b", "510.1c");
    ruling!(
        "Captain Janeway, Endgame",
        "Once Captain Janeway has been blocked, activating her last ability won't cause her to become unblocked."
    );
    ruling!(
        "Jefferies Tube",
        "Once a creature has been blocked, activating the second ability of Jefferies Tube targeting that creature won't cause it to become unblocked."
    );
    ruling!(
        "Transwarp Hub",
        "Once a creature has been blocked, activating Transwarp Hub's last ability targeting that creature won't cause it to become unblocked."
    );
    for how in [JANEWAY, "Jefferies Tube", "Transwarp Hub"] {
        supported(how);
        for blocked_first in [true, false] {
            let mut t = TestGame::new(2);
            let attacker = t.battlefield(P0, if how == JANEWAY { how } else { "Hill Giant" });
            let wall = t.battlefield(P1, "Wall of Stone");
            if blocked_first {
                to_blockers(&mut t, &[(attacker, FOE)], &[(wall, attacker)]);
                make_unblockable(&mut t, how, attacker);
                assert!(blocking(&t, wall));
                t.advance_to(P0, Step::EndOfCombat);
            } else {
                attack_with(&mut t, &[(attacker, FOE)]);
                make_unblockable(&mut t, how, attacker);
                block_and_finish(&mut t, P1, &[(wall, attacker)]);
            }
            let (life, marked) = if blocked_first { (20, 3) } else { (17, 0) };
            assert_eq!(t.life(P1), life, "{how}");
            assert_eq!(t.obj_now(wall).damage, marked, "{how}");
        }
    }
}

#[test]
fn costs_without_the_tap_symbol_tap_any_untapped_permanent() {
    cr!("302.6", "118.3", "602.5a");
    ruling!(
        "Captain Janeway, Endgame",
        "You can tap any untapped creature you control to activate Captain Janeway's last ability, including Captain Janeway herself or one you haven't controlled continuously since the beginning of your most recent turn."
    );
    ruling!(
        "Scotty, Chief Engineer",
        "You can tap any untapped artifact you control to activate Scotty's ability, including one you haven't controlled continuously since the beginning of your most recent turn. If Scotty is somehow himself an artifact, you could even tap Scotty this way. Miracle worker, indeed."
    );
    // Janeway came this turn, as did the Bears; the tapped Giant, the Sol Ring and P1's Bears
    // can't pay.
    let mut t = TestGame::new(2);
    let janeway = t.battlefield_sick(P0, JANEWAY);
    let bears = t.battlefield_sick(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.g.tap(giant);
    t.battlefield(P0, "Sol Ring");
    t.battlefield(P1, "Grizzly Bears");
    for payer in [bears, janeway] {
        add_mana(&mut t, P0, ManaType::C, 2);
        assert!(can_activate(&mut t, P0, janeway));
        let from = t.asked().len();
        t.answer_choose(P0, &[e(payer)]);
        activate_containing(&mut t, P0, janeway, "can't be blocked").unwrap();
        assert!(is_tapped(&t, payer));
        let offered = entities_offered(&t, P0, from);
        assert!(offered.contains(&e(janeway)));
        assert!(!offered.contains(&e(giant)));
        t.resolve_all();
    }
    add_mana(&mut t, P0, ManaType::C, 2);
    assert!(!can_activate(&mut t, P0, janeway));
    // Scotty: an artifact that just came, a noncreature one included; not a creature.
    const SCOTTY: &str = "Scotty, Chief Engineer";
    supported(SCOTTY);
    let mut t = TestGame::new(2);
    let scotty = t.battlefield_sick(P0, SCOTTY);
    let bears = t.battlefield(P0, "Grizzly Bears");
    assert!(!can_activate(&mut t, P0, scotty));
    let ring = t.battlefield_sick(P0, "Sol Ring");
    let memnite = t.battlefield_sick(P0, "Memnite");
    for payer in [ring, memnite] {
        t.answer_choose(P0, &[e(payer)]);
        t.activate(P0, scotty, 0, &[e(bears)]).unwrap();
        assert!(is_tapped(&t, payer));
        t.resolve_all();
    }
    assert!(!can_activate(&mut t, P0, scotty));
    // Himself, once he's an artifact ("Creatures you control are artifacts in addition ...").
    t.battlefield(P0, "Biotransference");
    t.g.tap(bears);
    assert!(can_activate(&mut t, P0, scotty));
    t.activate(P0, scotty, 0, &[e(scotty)]).unwrap();
    assert!(is_tapped(&t, scotty));
}

// ---------------------------------------------------------------------------------------
// Q, Your Illustrious Host: "Tap three untapped Faeries you control: Exile cards from the top
// of your library until you exile a nonland card. You may cast that card without paying its
// mana cost."
// ---------------------------------------------------------------------------------------

const Q: &str = "Q, Your Illustrious Host";

#[test]
fn q_taps_any_three_faeries() {
    cr!("302.6", "118.3", "205.3m");
    ruling!(
        "Q, Your Illustrious Host",
        "You can tap any untapped Faeries you control to activate Q's last ability, including ones you haven't controlled continuously since the beginning of your most recent turn. If Q is somehow himself a Faerie, you could even tap Q this way."
    );
    supported(Q);
    let mut t = TestGame::new(2);
    let q = t.battlefield_sick(P0, Q);
    let mut payers = vec![
        t.battlefield_sick(P0, "Faerie Miscreant"),
        t.battlefield_sick(P0, "Faerie Miscreant"),
    ];
    t.battlefield(P0, "Hill Giant");
    t.battlefield(P1, "Faerie Miscreant");
    assert!(!can_activate(&mut t, P0, q));
    // A Faerie that isn't a creature: Bitterblossom, a Kindred Enchantment — Faerie.
    payers.push(t.battlefield(P0, "Bitterblossom"));
    assert!(can_activate(&mut t, P0, q));
    let ids: Vec<Entity> = payers.iter().map(|p| e(*p)).collect();
    t.answer_choose(P0, &ids);
    stack_library(&mut t, P0, &["Shock"]);
    t.activate(P0, q, 0, &[]).unwrap();
    assert!(payers.iter().all(|p| is_tapped(&t, *p)));
    assert_eq!(t.stack_len(), 1);
    // Q and the Giant as Faeries, and one untapped Miscreant.
    let mut t = TestGame::new(2);
    let q = t.battlefield_sick(P0, Q);
    let giant = t.battlefield_sick(P0, "Hill Giant");
    let one = t.battlefield_sick(P0, "Faerie Miscreant");
    choose_creature_type(&mut t, P0, "Faerie");
    enter(&mut t, P0, "Arcane Adaptation");
    assert!(can_activate(&mut t, P0, q));
    t.answer_choose(P0, &[e(q), e(giant), e(one)]);
    t.activate(P0, q, 0, &[]).unwrap();
    assert!([q, giant, one].iter().all(|p| is_tapped(&t, *p)));
}

#[test]
fn cards_q_exiled_stay_in_exile() {
    cr!("608.2g", "608.2c", "406.3");
    ruling!(
        "Q, Your Illustrious Host",
        "If you choose to not cast the card, it remains in exile, along with any land cards you exiled due to Q's ability."
    );
    for cast in [true, false] {
        let mut t = TestGame::new(2);
        let q = t.battlefield(P0, Q);
        for _ in 0..3 {
            t.battlefield(P0, "Faerie Miscreant");
        }
        let top = stack_library(&mut t, P0, &["Forest", "Mountain", "Divination", "Island"]);
        let size = t.library_size(P0);
        t.answer_yes(P0, cast);
        t.activate(P0, q, 0, &[]).unwrap();
        t.resolve();
        assert_eq!(t.library_size(P0), size - 3);
        assert_eq!(t.zone(top[0]), Zone::Exile);
        assert_eq!(t.zone(top[1]), Zone::Exile);
        let spell = if cast { Zone::Stack } else { Zone::Exile };
        assert_eq!(t.zone(top[2]), spell);
        t.resolve_all();
        // The lands can't be played, nor the card cast later.
        t.lands(P0, "Island", 3);
        for id in &top[..3] {
            let id = t.g.current(*id);
            if t.zone(id) == Zone::Exile {
                assert!(!t.obj(id).face_down && can_look_at(&t.g, P1, id));
                assert!(!can_play_land(&mut t, P0, id));
                assert!(!can_cast(&mut t, P0, id, CastMethod::Normal));
            }
        }
        assert_eq!(t.in_graveyard(P0, "Divination"), cast);
    }
    // No nonland card in the library: all of it is exiled.
    let mut t = TestGame::new(2);
    let q = t.battlefield(P0, Q);
    for _ in 0..3 {
        t.battlefield(P0, "Faerie Miscreant");
    }
    set_library(&mut t, P0, &["Forest", "Island"]);
    t.activate(P0, q, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.library_size(P0), 0);
    assert!(t.in_exile("Forest") && t.in_exile("Island"));
}

// ---------------------------------------------------------------------------------------
// Fleet Captain Christopher Pike: "Yes — {1}, {T}: Untap two other target creatures." /
// "No — {2}, {T}: Tap two other target creatures."
// ---------------------------------------------------------------------------------------

#[test]
fn pikes_targets_can_be_tapped_or_untapped() {
    cr!("115.1", "601.2c", "701.26a", "701.26b");
    const PIKE: &str = "Fleet Captain Christopher Pike";
    ruling!(
        "Fleet Captain Christopher Pike",
        "Although you must choose two target creatures for either ability, those targets can be tapped or untapped."
    );
    supported(PIKE);
    for (ability, tapped_after) in [(0, false), (1, true)] {
        for states in [[false, false], [true, false], [true, true]] {
            let mut t = TestGame::new(2);
            let pike = t.battlefield(P0, PIKE);
            let ids = [
                t.battlefield(P0, "Grizzly Bears"),
                t.battlefield(P1, "Hill Giant"),
            ];
            for (id, tap) in ids.iter().zip(states) {
                if tap {
                    t.g.tap(*id);
                }
            }
            add_mana(&mut t, P0, ManaType::C, 2);
            t.answer_targets(P0, &[e(ids[0]), e(ids[1])]);
            t.activate(P0, pike, ability, &[]).unwrap();
            assert_eq!(targets_of(&t, top_of_stack(&t)), vec![e(ids[0]), e(ids[1])]);
            t.resolve_all();
            assert!(ids.iter().all(|id| is_tapped(&t, *id) == tapped_after));
        }
    }
    // Two targets, other than Pike: with one other creature neither can be activated.
    let mut t = TestGame::new(2);
    let pike = t.battlefield(P0, PIKE);
    t.battlefield(P1, "Hill Giant");
    add_mana(&mut t, P0, ManaType::C, 2);
    assert!(!can_activate(&mut t, P0, pike));
}

// ---------------------------------------------------------------------------------------
// Command Chair: "{T}: Add X mana of any one color, where X is the greatest mana value among
// commanders you control."
// ---------------------------------------------------------------------------------------

/// The mana P0's Command Chair makes with its last ability, which never uses the stack.
fn chair_mana(t: &mut TestGame) -> usize {
    supported("Command Chair");
    let chair = t.battlefield(P0, "Command Chair");
    let before = t.g.player(P0).mana_pool.total();
    let from = t.asked().len();
    t.activate(P0, chair, 1, &[]).unwrap();
    // A mana ability: it has resolved, and nobody had priority in between.
    assert_eq!(t.stack_len(), 0);
    assert_eq!(crate::r_oct26_1_common::priorities_since(t, from), 0);
    assert!(is_tapped(t, chair));
    t.g.player(P0).mana_pool.total() - before
}

#[test]
fn command_chair_considers_every_commander_you_control() {
    cr!("605.1a", "605.3b", "903.3", "202.3");
    ruling!(
        "Command Chair",
        "Command Chair's last ability considers any commanders you control, not only your commander."
    );
    ruling!(
        "Command Chair",
        "Command Chair's last ability is a mana ability. It doesn't use the stack and can't be responded to. Notably, opponents can't try to remove commanders you control to reduce the value of X."
    );
    // P0's commander (mana value 1), P1's (6) and P0's other one (7), in P0's or P1's hands.
    for (own, theirs, lost, x) in [
        (false, false, false, 0),
        (true, false, false, 1),
        (false, true, false, 6),
        (true, true, false, 6),
        (true, true, true, 6),
        (true, false, true, 1),
    ] {
        let mut t = TestGame::new(2);
        // (A creature that isn't a commander, and one in the command zone, don't count.)
        t.battlefield(P0, "Craw Wurm");
        let zoned = t.command(P0, "Progenitus");
        crate::r_p114_common::make_commander(&mut t, zoned);
        if own {
            commander_on_battlefield(&mut t, P0, "Isamaru, Hound of Konda");
        }
        if theirs {
            let c = commander_on_battlefield(&mut t, P1, "Lathliss, Dragon Queen");
            give_control(&mut t, c, P0);
        }
        if lost {
            let c = commander_on_battlefield(&mut t, P0, "Etali, Primal Conqueror");
            give_control(&mut t, c, P1);
        }
        assert_eq!(chair_mana(&mut t), x, "{own} {theirs} {lost}");
    }
    // Mana of one color, which can pay for a spell as it's cast: Colossal Dreadmaw ({4}{G}{G})
    // with the Chair alone, and Serra Avatar ({4}{W}{W}{W}) not.
    let mut t = TestGame::new(2);
    commander_on_battlefield(&mut t, P0, "Lathliss, Dragon Queen");
    let chair = t.battlefield(P0, "Command Chair");
    let dreadmaw = t.hand(P0, "Colossal Dreadmaw");
    let avatar = t.hand(P0, "Serra Avatar");
    assert!(!can_cast(&mut t, P0, avatar, CastMethod::Normal));
    assert!(can_cast(&mut t, P0, dreadmaw, CastMethod::Normal));
    t.cast(P0, dreadmaw).go();
    assert!(is_tapped(&t, chair));
    assert_eq!(t.stack_len(), 1);
}

// ---------------------------------------------------------------------------------------
// Seven of Nine, Tertiary Adjunct: "{T}: Draw a card, then discard a card. When you discard a
// nonland card this way, put two charge counters on up to one target artifact."
// ---------------------------------------------------------------------------------------

#[test]
fn seven_of_nines_target_is_chosen_after_the_discard() {
    cr!("603.12", "602.2b", "115.1d");
    const SEVEN: &str = "Seven of Nine, Tertiary Adjunct";
    ruling!(
        "Seven of Nine, Tertiary Adjunct",
        "You don't choose a target for Seven of Nine's ability at the time you activate it. Rather, a second \"reflexive\" ability triggers when you discard a nonland card this way. You choose a target for that ability as it goes on the stack. Each player may respond to this triggered ability as normal."
    );
    supported(SEVEN);
    // The card discarded; a Leyline of the Void or not (the card is discarded into exile).
    for (card, leyline, triggers) in [
        ("Shock", false, true),
        ("Shock", true, true),
        ("Forest", false, false),
        // "discard it into exile" (madness)
        ("Kitchen Imp", false, true),
    ] {
        let mut t = TestGame::new(2);
        let seven = t.battlefield(P0, SEVEN);
        let ring = t.battlefield(P1, "Sol Ring");
        if leyline {
            t.battlefield(P1, "Leyline of the Void");
        }
        let discard = t.hand(P0, card);
        let from = t.asked().len();
        t.activate(P0, seven, 0, &[]).unwrap();
        assert!(!asked_for_targets(&t, P0, from));
        t.answer_choose(P0, &[e(discard)]);
        t.answer_targets(P0, &[e(ring)]);
        t.answer_yes(P0, false);
        t.resolve();
        assert!(!t.in_hand(P0, card));
        let reflexive = abilities_from(&t, seven);
        assert_eq!(reflexive.len(), usize::from(triggers), "{card}");
        assert_eq!(charge(&t, ring), 0);
        if triggers {
            assert!(asked_for_targets(&t, P0, from));
            assert_eq!(targets_of(&t, reflexive[0]), vec![e(ring)]);
            assert!(can_respond(&mut t, P1));
            // Seven leaves in response; it doesn't matter.
            dies(&mut t, seven);
        }
        t.resolve_all();
        assert_eq!(charge(&t, ring), if triggers { 2 } else { 0 }, "{card}");
    }
    // The artifact is destroyed in response: nothing.
    let mut t = TestGame::new(2);
    let seven = t.battlefield(P0, SEVEN);
    let ring = t.battlefield(P0, "Sol Ring");
    let shock = t.hand(P0, "Shock");
    t.activate(P0, seven, 0, &[]).unwrap();
    t.answer_choose(P0, &[e(shock)]);
    t.answer_targets(P0, &[e(ring)]);
    t.resolve();
    dies(&mut t, ring);
    t.resolve_all();
    assert_eq!(charge(&t, seven), 0);
}

// ---------------------------------------------------------------------------------------
// Spock, Voice of Reason: "{2}, {T}: Draw a card for each nontoken permanent you control that
// entered this turn."
// ---------------------------------------------------------------------------------------

#[test]
fn spock_counts_as_his_ability_resolves() {
    cr!("608.2h", "110.1", "111.1");
    const SPOCK: &str = "Spock, Voice of Reason";
    ruling!(
        "Spock, Voice of Reason",
        "Spock's ability considers only nontoken permanents you control as his ability resolves. If a nontoken permanent you controlled entered earlier in the turn but leaves the battlefield before that ability resolves, it won't count."
    );
    supported(SPOCK);
    let mut t = TestGame::new(2);
    let spock = t.battlefield(P0, SPOCK);
    t.battlefield(P0, "Forest");
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    // This turn: a land, two creatures, an enchantment, a token, and P1's Bears.
    let land = t.hand(P0, "Island");
    t.play_land(P0, land).unwrap();
    let giant = enter(&mut t, P0, "Hill Giant");
    let stays = enter(&mut t, P0, "Grizzly Bears");
    let anthem = enter(&mut t, P0, "Glorious Anthem");
    create_token(&mut t, P0, "Treasure");
    let theirs = enter(&mut t, P1, "Grizzly Bears");
    let to_lose = enter(&mut t, P0, "Memnite");
    add_mana(&mut t, P0, ManaType::C, 2);
    t.activate(P0, spock, 0, &[]).unwrap();
    // In response the Giant dies, P1 takes the Memnite, P0 the Bears that entered under P1's
    // control this turn, and the Anthem leaves and comes back.
    dies(&mut t, giant);
    give_control(&mut t, to_lose, P1);
    give_control(&mut t, theirs, P0);
    cast_new(&mut t, P1, "Disenchant", &[e(anthem)]);
    t.resolve();
    let anthem = t.g.current(anthem);
    crate::r_s17_common::put_onto_battlefield(&mut t, P0, anthem, false).unwrap();
    let hand = t.hand_size(P0);
    t.resolve_all();
    // The Island, the Bears, P1's Bears and the Anthem.
    assert_eq!(t.hand_size(P0) - hand, 4);
    assert!(t.on_battlefield(stays));
    // Spock himself counts in the turn he enters (he needs haste), but not once he has left.
    for leaves in [false, true] {
        let mut t = TestGame::new(2);
        let spock = enter(&mut t, P0, SPOCK);
        t.g.objects[spock.0 as usize].summoning_sick = false;
        add_mana(&mut t, P0, ManaType::C, 2);
        t.activate(P0, spock, 0, &[]).unwrap();
        if leaves {
            dies(&mut t, spock);
        }
        t.resolve_all();
        assert_eq!(t.hand_size(P0), usize::from(!leaves));
    }
}

// ---------------------------------------------------------------------------------------
// Data, Exploring Humanity: "Seek out — ... discover 4."
// ---------------------------------------------------------------------------------------

/// The parts of the discovered card that could be chosen as what to cast, if there was a choice.
fn parts_offered(t: &TestGame, from: usize) -> Vec<Vec<String>> {
    let offered = |d| match d {
        Decision::ChooseOption {
            prompt, options, ..
        } if prompt.contains("what to cast") => Some(options),
        _ => None,
    };
    let asked = asked_since(t, from).into_iter();
    asked.filter_map(|(_, d)| offered(d)).collect()
}

#[test]
fn data_casts_either_part_of_a_card_that_has_mana_value_4_or_less() {
    cr!("701.57a", "716.3", "721.3", "709.3", "709.4", "712.8b");
    const DATA: &str = "Data, Exploring Humanity";
    // "{T}, Exile a creature card from your graveyard: Discover X, where X is the mana value of
    // the exiled card. Activate only as a sorcery."
    const ELLIE_AND_ALAN: &str = "Ellie and Alan, Paleontologists";
    ruling!(
        "Data, Exploring Humanity",
        "If you discover an adventurer card, omen card, split card, or modal double-faced card, you might be able to cast that card with either set of characteristics depending on the effect's discover value. For example, if you discover 4 and reveal Galvanic Giant (an adventurer card from Wilds of Eldraine with a mana value of 4), you could cast Galvanic Giant, but not Storm Reading (its Adventure, which has a mana value of 7). If you discover 7 and reveal Galvanic Giant, you could cast either Galvanic Giant or Storm Reading."
    );
    supported(DATA);
    supported(ELLIE_AND_ALAN);
    // The card on top of the library, its parts, and how many of them (from the first) can be
    // cast with discover 4 and with discover 7.
    let cards: [(&str, &[&str], usize, usize); 6] = [
        ("Galvanic Giant", &["Galvanic Giant", "Storm Reading"], 1, 2),
        ("Fire // Ice", &["Fire", "Ice"], 2, 2),
        (
            "Scavenger Regent",
            &["Scavenger Regent", "Exude Toxin"],
            2,
            2,
        ),
        // (Mana value 2, and 7.)
        (
            "Valki, God of Lies",
            &["Valki, God of Lies", "Tibalt, Cosmic Impostor"],
            1,
            2,
        ),
        (
            "Toralf, God of Fury",
            &["Toralf, God of Fury", "Toralf's Hammer"],
            2,
            2,
        ),
        // The back face is a land: it isn't cast.
        ("Kazandu Mammoth", &["Kazandu Mammoth"], 1, 1),
    ];
    for (card, parts, with_4, with_7) in cards {
        for (discover, castable) in [(4, with_4), (7, with_7)] {
            for (i, part) in parts[..castable].iter().enumerate() {
                let mut t = TestGame::new(2);
                t.battlefield(P1, "Hill Giant");
                t.answer_yes(P0, true);
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
                let from = t.asked().len();
                if discover == 4 {
                    t.battlefield(P0, DATA);
                    stack_library(&mut t, P0, &["Island", "Island", "Forest", card]);
                    t.g.draw_cards(P0, 2);
                    t.g.flush_events();
                } else {
                    let both = t.battlefield(P0, ELLIE_AND_ALAN);
                    // {4}{G}{G}{G}
                    t.graveyard(P0, "Pelakka Wurm");
                    stack_library(&mut t, P0, &["Forest", card]);
                    t.activate(P0, both, 0, &[]).unwrap();
                }
                t.resolve();
                let case = format!("{card}: {part} with discover {discover}");
                let options = parts[..castable].iter().map(|p| format!("Cast {p}"));
                let choice = vec![options.collect::<Vec<_>>()];
                let expected = if castable == 1 { vec![] } else { choice };
                assert_eq!(parts_offered(&t, from), expected, "{case}");
                let spell = *t.g.stack.last().expect(&case);
                assert_eq!(t.obj(spell).chars.name, *part, "{case}");
                let printed = &t.obj(spell).card.as_ref().unwrap().name;
                assert!(printed.starts_with(card), "{case}: {printed}");
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// Maturation Chamber: "{4}, {T}: Create a 1/1 colorless Borg artifact creature token for each
// charge counter on this artifact. Activate only as a sorcery."
// ---------------------------------------------------------------------------------------

#[test]
fn maturation_chamber_that_left_counts_its_last_counters() {
    cr!("608.2h", "113.7a", "122.2");
    ruling!(
        "Maturation Chamber",
        "If Maturation Chamber isn't on the battlefield as its last ability resolves, use the number of charge counters that were on it the last time it was on the battlefield to determine how many Borg creature tokens to create."
    );
    const CHAMBER: &str = "Maturation Chamber";
    supported(CHAMBER);
    // Counters as it's activated, counters added in response, whether it's destroyed then.
    for (had, more, leaves) in [(3, 0, true), (2, 2, true), (0, 0, true), (2, 1, false)] {
        let mut t = TestGame::new(2);
        let chamber = t.battlefield(P0, CHAMBER);
        put_counters(&mut t, chamber, counters::CHARGE, had);
        add_mana(&mut t, P0, ManaType::C, 4);
        t.activate(P0, chamber, 0, &[]).unwrap();
        put_counters(&mut t, chamber, counters::CHARGE, more);
        if leaves {
            cast_new(&mut t, P1, "Disenchant", &[e(chamber)]);
            t.resolve();
            assert_eq!(charge(&t, chamber), 0);
        }
        t.resolve_all();
        let made = tokens(&t, P0);
        assert_eq!(made.len() as u32, had + more);
        for id in made {
            assert_eq!(t.pt(id), (1, 1));
            assert!(t.obj(id).is(CardType::Artifact) && t.obj(id).is(CardType::Creature));
            assert!(t.obj(id).chars.has_subtype("Borg"));
        }
    }
}

// ---------------------------------------------------------------------------------------
// Benjamin Sisko, Besieged: "Play with the top card of your library revealed. / You may play
// lands and cast creature spells from the top of your library."
// ---------------------------------------------------------------------------------------

/// Whether the top card of P0's library is revealed (P1 may see it) now.
fn top_revealed(g: &Game) -> bool {
    g.library_top(P0).is_some_and(|top| {
        mtg_engine::zones::revealed_top(g, P0) == Some(top) && can_look_at(g, P1, top)
    })
}

#[test]
fn siskos_next_card_isnt_revealed_until_the_spell_is_cast() {
    cr!("401.5", "601.2i", "305.1", "614.12a", "602.2b");
    const SISKO: &str = "Benjamin Sisko, Besieged";
    ruling!(
        "Benjamin Sisko, Besieged",
        "If the top card of your library changes while you're casting a spell, playing a land, or activating an ability, you don't reveal the new top card until you finish doing so. This means that if you cast the top card of your library, you can't look at the next one until you're done paying for that spell."
    );
    supported(SISKO);
    // Endless One ({X}) is cast from the top: as X is chosen, the Giant is the top card.
    let mut t = TestGame::new(2);
    let next = t.library_top(P0, "Hill Giant");
    let one = t.library_top(P0, "Endless One");
    t.battlefield(P0, SISKO);
    t.lands(P0, "Wastes", 2);
    assert!(top_revealed(&t.g));
    let seen = watch(
        &mut t,
        P0,
        |d| matches!(d, Decision::ChooseX { .. }),
        |g| (top_revealed(g), g.library_top(P0)),
    );
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.cast(P0, one).go();
    assert_eq!(*seen.lock().unwrap(), vec![(false, Some(next))]);
    assert!(top_revealed(&t.g));
    t.resolve_all();
    assert_eq!(t.pt(t.named_on_battlefield("Endless One")[0]), (2, 2));
    // "As an additional cost to cast this spell, sacrifice a creature.": as it's paid.
    let choice = |d: &Decision| matches!(d, Decision::ChooseEntities { .. });
    let top = |g: &Game| (top_revealed(g), g.library_top(P0));
    let mut t = TestGame::new(2);
    let next = t.library_top(P0, "Hill Giant");
    let demon = t.library_top(P0, "Demon of Catastrophes");
    t.battlefield(P0, SISKO);
    let memnite = t.battlefield(P0, "Memnite");
    t.lands(P0, "Swamp", 4);
    let seen = watch(&mut t, P0, choice, top);
    t.answer_choose(P0, &[e(memnite)]);
    t.cast(P0, demon).go();
    assert_eq!(*seen.lock().unwrap(), vec![(false, Some(next))]);
    assert!(!t.on_battlefield(memnite) && top_revealed(&t.g));
    // An ability whose cost changes the top card, Sinister Concoction: "{B}, Pay 1 life, Mill a
    // card, Discard a card, Sacrifice this enchantment: Destroy target creature." The card to
    // discard is chosen before the first is milled, and the next is revealed after all is paid.
    let mut t = TestGame::new(2);
    let next = t.library_top(P0, "Hill Giant");
    let milled = t.library_top(P0, "Craw Wurm");
    t.battlefield(P0, SISKO);
    let concoction = t.battlefield(P0, "Sinister Concoction");
    let bears = t.battlefield(P1, "Grizzly Bears");
    for name in ["Shock", "Opt"] {
        t.hand(P0, name);
    }
    t.lands(P0, "Swamp", 1);
    let seen = watch(&mut t, P0, choice, top);
    t.activate(P0, concoction, 0, &[e(bears)]).unwrap();
    assert_eq!(*seen.lock().unwrap(), vec![(true, Some(milled))]);
    assert_eq!(t.zone(milled), Zone::Graveyard(P0));
    assert_eq!(
        (top_revealed(&t.g), t.g.library_top(P0)),
        (true, Some(next))
    );
    // A land played from the top: "As this land enters, choose a creature type" is chosen before
    // it enters (CR 614.12a), while it's still the top card, which was revealed before. The next
    // one is revealed once the land has been played.
    let mut t = TestGame::new(2);
    let next = t.library_top(P0, "Hill Giant");
    let cavern = t.library_top(P0, "Cavern of Souls");
    t.battlefield(P0, SISKO);
    t.g.recompute();
    let seen = watch(
        &mut t,
        P0,
        |d| matches!(d, Decision::ChooseOption { .. } | Decision::NameCard { .. }),
        |g| (top_revealed(g), g.library_top(P0)),
    );
    let cavern = t.g.current(cavern);
    let from = t.g.turn_events.len();
    t.play_land(P0, cavern).unwrap();
    assert_eq!(*seen.lock().unwrap(), vec![(true, Some(cavern))]);
    let when = |f: &dyn Fn(&Event) -> bool| t.g.turn_events[from..].iter().position(f);
    let played = when(&|ev| matches!(ev, Event::LandPlayed { .. }));
    let revealed = when(&|ev| match ev {
        Event::Custom { name, obj, .. } => {
            name == mtg_engine::zones::TOP_REVEALED && *obj == Some(next)
        }
        _ => false,
    });
    assert!(played.is_some() && played < revealed);
    assert_eq!(
        (top_revealed(&t.g), t.g.library_top(P0)),
        (true, Some(next))
    );
}

// ---------------------------------------------------------------------------------------
// Lt. Arex, Ever-Adapting: "Lt. Arex's power and toughness are each equal to the number of
// differently named lands you control."
// ---------------------------------------------------------------------------------------

#[test]
fn lt_arexs_power_is_defined_in_every_zone() {
    cr!("604.3", "604.3a", "208.2a");
    const AREX: &str = "Lt. Arex, Ever-Adapting";
    ruling!(
        "Lt. Arex, Ever-Adapting",
        "The ability that defines Lt. Arex's power and toughness functions in all zones, not just the battlefield."
    );
    supported(AREX);
    let mut t = TestGame::new(2);
    let mut lands = named_lands(&mut t, P0, 3);
    lands.push(t.battlefield(P0, "Andoria"));
    t.lands(P1, "Swamp", 1);
    let cards = [
        t.hand(P0, AREX),
        t.graveyard(P0, AREX),
        t.exile(P0, AREX),
        t.library_top(P0, AREX),
        t.command(P0, AREX),
    ];
    t.g.recompute();
    for id in cards {
        assert_eq!(t.pt(id), (3, 3), "{:?}", t.zone(id));
    }
    let theirs = t.hand(P1, AREX);
    t.g.recompute();
    assert_eq!(t.pt(theirs), (1, 1));
    // On the stack, and on the battlefield under either player's control.
    let spell = cast_new(&mut t, P0, AREX, &[]);
    t.g.recompute();
    // (Forest, Island and Wastes were added for the mana.)
    let names = |t: &TestGame| {
        let mut names: Vec<_> = (t.g.permanents())
            .filter(|o| o.controller == P0 && o.is(CardType::Land))
            .map(|o| o.chars.name.clone())
            .collect();
        names.sort();
        names.dedup();
        names.len() as i32
    };
    assert_eq!(names(&t), 6);
    assert_eq!((t.zone(spell), t.pt(spell)), (Zone::Stack, (6, 6)));
    t.resolve();
    assert_eq!(t.pt(spell), (6, 6));
    give_control(&mut t, spell, P1);
    assert_eq!(t.pt(spell), (1, 1));
    // "search your library for a creature card with power 2 or less" (Imperial Recruiter):
    // with three names Lt. Arex isn't one, with two he is.
    for (n, found) in [(3, false), (2, true)] {
        let mut t = TestGame::new(2);
        named_lands(&mut t, P0, n);
        let cards = set_library(&mut t, P0, &["Memnite", AREX, "Hill Giant"]);
        t.answer_choose(P0, &[e(cards[1])]);
        let from = t.asked().len();
        enter(&mut t, P0, "Imperial Recruiter");
        t.resolve_all();
        let offered = entities_offered(&t, P0, from);
        assert_eq!(offered.contains(&e(cards[1])), found);
        assert_eq!(t.in_hand(P0, AREX), found);
    }
}

// ---------------------------------------------------------------------------------------
// Optimization Annex: "If one or more charge counters would be put on an artifact you control,
// that many plus one charge counters are put on it instead."
// ---------------------------------------------------------------------------------------

#[test]
fn each_optimization_annex_adds_a_charge_counter() {
    cr!("614.1a", "614.5", "614.12", "616.1", "122.6a");
    const ANNEX: &str = "Optimization Annex";
    ruling!(
        "Optimization Annex",
        "If an artifact you control would enter with a number of charge counters on it, it enters with that many charge counters plus one instead."
    );
    ruling!(
        "Optimization Annex",
        "If you control two Optimization Annexes, the number of charge counters put on an artifact you control is increased by two. If you control three Optimization Annexes, the number is increased by three, and so on."
    );
    supported(ANNEX);
    for n in 0..=3 {
        let mut t = TestGame::new(2);
        for _ in 0..n {
            t.battlefield(P0, ANNEX);
        }
        // Astral Cornucopia with X = 2, and with X = 0 (no counters would be put).
        t.lands(P0, "Wastes", 6);
        for x in [2, 0] {
            let card = t.hand(P0, "Astral Cornucopia");
            t.cast(P0, card).x(x).go();
            t.resolve_all();
            let expected = if x == 0 { 0 } else { 2 + n };
            assert_eq!(charge(&t, card), expected, "{n}");
        }
        // Tumble Magnet: "This artifact enters with three charge counters on it." P1's doesn't
        // get more.
        for (p, expected) in [(P0, 3 + n), (P1, 3)] {
            let magnet = t.enter(p, "Tumble Magnet");
            t.settle();
            assert_eq!(charge(&t, magnet), expected, "{n}");
        }
        // Jefferies Tube: "{2}, {T}: Put two charge counters on target artifact." P0's artifact
        // gets more whoever puts them; P1's artifact doesn't.
        for putter in [P0, P1] {
            for of in [P0, P1] {
                let ring = t.battlefield(of, "Sol Ring");
                let tube = t.battlefield(putter, "Jefferies Tube");
                add_mana(&mut t, putter, ManaType::C, 2);
                t.activate(putter, tube, 0, &[e(ring)]).unwrap();
                t.resolve_all();
                assert_eq!(charge(&t, ring), if of == P0 { 2 + n } else { 2 });
            }
        }
        // Other counters, and charge counters on what isn't an artifact.
        let memnite = t.battlefield(P0, "Memnite");
        put_counters(&mut t, memnite, counters::PLUS1, 1);
        assert_eq!(t.counters(memnite, counters::PLUS1), 1);
        let bears = t.battlefield(P0, "Grizzly Bears");
        put_counters(&mut t, bears, counters::CHARGE, 1);
        assert_eq!(charge(&t, bears), 1);
    }
    // Station: "Put charge counters equal to its power on this Spacecraft": none for power 0.
    for (creature, expected) in [("Hill Giant", 4), ("Ornithopter", 0)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, ANNEX);
        let hub = t.battlefield(P0, "Transwarp Hub");
        let crew = t.battlefield(P0, creature);
        t.answer_choose(P0, &[e(crew)]);
        activate_containing(&mut t, P0, hub, "tation").unwrap();
        t.resolve_all();
        assert_eq!(charge(&t, hub), expected);
    }
}

// ---------------------------------------------------------------------------------------
// Pavel Chekov, First Posting: "If you would draw a card, you may instead choose land or
// nonland and reveal cards from the top of your library until you reveal a card of the chosen
// kind. Put that card into your hand and put all other cards revealed this way on the bottom
// of your library in a random order."
// ---------------------------------------------------------------------------------------

const CHEKOV: &str = "Pavel Chekov, First Posting";
const LAND: Answer = Answer::Index(0);
const NONLAND: Answer = Answer::Index(1);

/// P0 replaces the next draw, choosing the kind.
fn navigate(t: &mut TestGame, kind: Answer) {
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Option, kind);
}

#[test]
fn chekov_replaces_each_draw_or_not() {
    cr!("121.2", "121.6", "614.11", "614.11a");
    ruling!(
        "Pavel Chekov, First Posting",
        "If an effect would cause you to draw multiple cards while you control Pavel Chekov, each individual draw may be replaced by Pavel Chekov's effect. For each of those draws, you can choose whether or not to apply the replacement effect, and you'll choose land or nonland for each draw you replace. You don't have to make the same choices for every draw."
    );
    supported(CHEKOV);
    let mut t = TestGame::new(2);
    t.battlefield(P0, CHEKOV);
    // P1: "Whenever an opponent draws a card, this enchantment deals 1 damage to that player."
    t.battlefield(P1, "Underworld Dreams");
    let top = [
        "Forest",
        "Shock",
        "Mountain",
        "Grizzly Bears",
        "Sol Ring",
        "Island",
        "Swamp",
    ];
    set_library(&mut t, P0, &top);
    // "Draw three cards": a nonland card (past the Forest), a draw, a land card (past the
    // Bears and the Ring).
    navigate(&mut t, NONLAND);
    t.answer_yes(P0, false);
    navigate(&mut t, LAND);
    t.lands(P0, "Island", 5);
    let card = t.hand(P0, "Jace's Ingenuity");
    t.cast(P0, card).go();
    t.resolve_all();
    let mut hand = hand_names(&t, P0);
    hand.sort();
    assert_eq!(hand, ["Island", "Mountain", "Shock"]);
    // One of them was a draw.
    assert_eq!(t.life(P0), 19);
    let left: Vec<String> = (t.g.players[0].library.iter().rev())
        .map(|id| t.obj(*id).chars.name.to_string())
        .collect();
    assert_eq!(left.len(), 4);
    // The Swamp is on top; the Forest went below it first, then the other two in any order.
    assert_eq!(left[0], "Swamp");
    assert_eq!(left[1], "Forest");
    // P1's draws aren't replaced.
    let from = t.asked().len();
    t.g.draw_cards(P1, 1);
    assert!(asked_since(&t, from).is_empty());
}

#[test]
fn chekov_finding_nothing_or_an_empty_library() {
    cr!("614.11", "121.4", "704.5b", "608.2d", "701.20d");
    ruling!(
        "Pavel Chekov, First Posting",
        "If no card of the chosen type is found in your library, you don't get a card. You'll just randomize your library after revealing each of the cards in it."
    );
    ruling!(
        "Pavel Chekov, First Posting",
        "If your library is empty, you can still choose to replace card draws with Pavel Chekov's effect. You won't put any cards into your hand, but you won't draw a card and thus won't lose the game for drawing a card while your library is empty."
    );
    let names = ["Shock", "Grizzly Bears", "Sol Ring", "Hill Giant"];
    let mut orders = BTreeSet::new();
    for seed in 0..8 {
        let mut t = TestGame::new(2);
        t.g.rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
        t.battlefield(P0, CHEKOV);
        let revealed = set_library(&mut t, P0, &names);
        navigate(&mut t, LAND);
        t.g.draw_cards(P0, 1);
        t.settle();
        assert_eq!(t.hand_size(P0), 0);
        let library = library_top_first(&t, P0);
        // Each was revealed: reordered, it's a new object (CR 701.20d).
        assert!(library.iter().all(|id| !revealed.contains(id)));
        let mut order: Vec<String> = library.iter().map(|id| name_now(&t, *id)).collect();
        orders.insert(order.clone());
        order.sort();
        assert_eq!(order, ["Grizzly Bears", "Hill Giant", "Shock", "Sol Ring"]);
    }
    assert!(orders.len() > 1, "never in another order");
    // An empty library: the draw can be replaced (either kind), or lose the game.
    for replaced in [Some(LAND), Some(NONLAND), None] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, CHEKOV);
        set_library(&mut t, P0, &[]);
        let loses = replaced.is_none();
        match replaced {
            Some(kind) => navigate(&mut t, kind),
            None => {
                t.answer_yes(P0, false);
            }
        }
        t.g.draw_cards(P0, 1);
        t.settle();
        assert_eq!(t.has_lost(P0), loses);
        assert_eq!(t.hand_size(P0), 0);
    }
    // Two draws with one card left: the first takes it, the second is replaced.
    let mut t = TestGame::new(2);
    t.battlefield(P0, CHEKOV);
    set_library(&mut t, P0, &["Shock"]);
    t.answer_yes(P0, false);
    navigate(&mut t, NONLAND);
    t.g.draw_cards(P0, 2);
    t.settle();
    assert!(!t.has_lost(P0) && t.in_hand(P0, "Shock"));
}

#[test]
fn two_chekovs_replace_a_draw_once() {
    cr!("614.5", "616.1", "614.6");
    // Once one effect has replaced the draw there's no draw left for the other.
    let mut t = TestGame::new(2);
    // ("The "legend rule" doesn't apply.")
    t.battlefield(P0, "Mirror Gallery");
    t.battlefield(P0, CHEKOV);
    t.battlefield(P0, CHEKOV);
    set_library(&mut t, P0, &["Forest", "Shock", "Mountain", "Sol Ring"]);
    respond(&mut t, P0, |_, d| match d {
        Decision::YesNo { .. } => Some(Answer::Bool(true)),
        Decision::ChooseOption { .. } => Some(Answer::Index(1)),
        _ => None,
    });
    t.g.draw_cards(P0, 1);
    t.settle();
    assert_eq!(hand_names(&t, P0), ["Shock"]);
}

// ---------------------------------------------------------------------------------------
// Planet Killer: "This creature attacks each combat if able."
// ---------------------------------------------------------------------------------------

#[test]
fn planet_killer_attacks_if_it_can_for_free() {
    cr!("508.1d", "508.1a", "302.6");
    const KILLER: &str = "Planet Killer";
    ruling!(
        "Planet Killer",
        "If Planet Killer can't attack for any reason (such as being tapped or having come under your control that turn), then it doesn't attack. If there's a cost associated with having it attack, you're not forced to pay that cost, so it doesn't have to attack in that case either."
    );
    supported(KILLER);
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Case {
        Free,
        Tapped,
        Sick,
        /// "Enchanted creature can't attack or block."
        Pacified,
        /// "Creatures can't attack you unless their controller pays {2} ..."
        Propaganda,
    }
    for players in [2, 3] {
        for case in [
            Case::Free,
            Case::Tapped,
            Case::Sick,
            Case::Pacified,
            Case::Propaganda,
        ] {
            let mut t = TestGame::new(players);
            let killer = if case == Case::Sick {
                t.battlefield_sick(P0, KILLER)
            } else {
                t.battlefield(P0, KILLER)
            };
            t.lands(P0, "Forest", 4);
            match case {
                Case::Tapped => {
                    t.g.tap(killer);
                }
                Case::Pacified => {
                    attach_new(&mut t, P1, "Pacifism", e(killer));
                }
                Case::Propaganda => {
                    t.battlefield(P1, "Propaganda");
                }
                _ => {}
            };
            // No attack is declared.
            t.answer(P0, DecisionKind::Attackers, Answer::Attackers(vec![]));
            if case == Case::Propaganda {
                t.answer_yes(P0, false);
            }
            let could = could_attack(&mut t, killer);
            t.advance_to(P0, Step::BeginningOfCombat);
            let turn = t.g.turn.number;
            t.g.run_until(10_000, |g| {
                g.turn.number != turn
                    || g.turn.step > Step::DeclareAttackers
                    || (g.turn.step == Step::DeclareAttackers
                        && g.turn.stage == mtg_engine::turn::Stage::Priority)
            });
            // With a third player there's someone to attack for free.
            let must = case == Case::Free || (case == Case::Propaganda && players == 3);
            assert_eq!(attacking(&t, killer), must, "{case:?} {players}");
            assert_eq!(could, matches!(case, Case::Free | Case::Propaganda));
            if case == Case::Propaganda && must {
                let combat = t.g.combat.as_ref().unwrap();
                assert_eq!(combat.attacker(killer).unwrap().target, Some(P2E));
            }
        }
    }
    // Paying is allowed.
    let mut t = TestGame::new(2);
    let killer = t.battlefield(P0, KILLER);
    t.lands(P0, "Forest", 2);
    t.battlefield(P1, "Propaganda");
    t.answer_yes(P0, true);
    attack_with(&mut t, &[(killer, FOE)]);
    assert!(attacking(&t, killer));
}

// ---------------------------------------------------------------------------------------
// Animate Artifact: "As long as enchanted artifact isn't a creature, it's an artifact creature
// with power and toughness each equal to its mana value."
// ---------------------------------------------------------------------------------------

#[test]
fn an_animated_artifact_attacks_if_it_was_there_as_the_turn_began() {
    cr!("302.6", "508.1a", "602.5a");
    ruling!(
        "Animate Artifact",
        "A noncreature permanent that turns into a creature can attack, and its {T} abilities can be activated, only if its controller has continuously controlled that permanent since the beginning of their most recent turn. It doesn't matter how long the permanent has been a creature."
    );
    supported("Animate Artifact");
    // Icy Manipulator ({4}): "{1}, {T}: Tap target artifact, creature, or land."
    for sick in [false, true] {
        let mut t = TestGame::new(2);
        let icy = if sick {
            t.battlefield_sick(P0, "Icy Manipulator")
        } else {
            t.battlefield(P0, "Icy Manipulator")
        };
        t.battlefield(P1, "Grizzly Bears");
        t.lands(P0, "Forest", 1);
        // Before it's a creature the {T} ability works either way.
        assert!(can_activate(&mut t, P0, icy));
        cast_new(&mut t, P0, "Animate Artifact", &[e(icy)]);
        t.resolve_all();
        assert_eq!(t.pt(icy), (4, 4));
        assert_eq!(can_activate(&mut t, P0, icy), !sick);
        assert_eq!(could_attack(&mut t, icy), !sick);
        // On P0's next turn it has been there since the turn began.
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::PrecombatMain);
        assert!(can_activate(&mut t, P0, icy));
        assert!(could_attack(&mut t, icy));
    }
}
