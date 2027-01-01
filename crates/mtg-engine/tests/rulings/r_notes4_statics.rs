//! Notes on cards of Mystery Booster Commander Edition, Reality Fracture and Star Trek (item
//! rulings-notes-4): combat, face-down creatures, life totals, and what cards are outside the
//! game.

use crate::r_notes1_common::*;
use crate::r_s01_common::{attack_with, block_and_finish, supported};
use crate::r_s02_common::target_candidates;
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{activate_containing, attach_new, give_control, has_kw};
use crate::r_s09_common::{declare, declare_in_next_combat, legal_attack, to_combat};
use crate::r_s11_common::*;
use crate::r_s13_common::{commander, commander_game};
use crate::r_s16_common::set_speed;
use mtg_engine::ability::Modification;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

// --- Istvan, Lyna ------------------------------------------------------------------------------------

const ISTVAN: &str = "Istvan, Butcher of Eln";

#[test]
fn istvan_attacks_only_if_he_can_for_nothing() {
    cr!("508.1c", "508.1d", "508.1a", "302.6");
    release_note!("Istvan, Butcher of Eln", "17f7838a");
    supported(ISTVAN);
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Why {
        Able,
        Tapped,
        Sick,
        Pacified,
        Taxed,
        TaxedByOne,
        TaxedTwice,
        TaxedWithPlaneswalker,
    }
    use Why::*;
    // (Why, must he attack, could he attack P1.)
    for (why, must, can) in [
        (Able, true, true),
        (Tapped, false, false),
        (Sick, false, false),
        (Pacified, false, false),
        (Taxed, false, true),
        // P2 asks for nothing.
        (TaxedByOne, true, true),
        (TaxedTwice, false, true),
        // Propaganda doesn't protect planeswalkers.
        (TaxedWithPlaneswalker, true, true),
    ] {
        let three = matches!(why, TaxedByOne | TaxedTwice);
        let mut t = TestGame::new(if three { 3 } else { 2 });
        let istvan = match why {
            Sick => t.battlefield_sick(P0, ISTVAN),
            _ => t.battlefield(P0, ISTVAN),
        };
        // Mana enough to pay.
        t.lands(P0, "Swamp", 6);
        match why {
            Able | Sick => {}
            Tapped => t.g.objects[istvan.0 as usize].tapped = true,
            Pacified => {
                attach_new(&mut t, P1, "Pacifism", istvan);
            }
            _ => {
                t.battlefield(P1, "Propaganda");
            }
        }
        if why == TaxedTwice {
            t.battlefield(P2, "Ghostly Prison");
        }
        let sorin = (why == TaxedWithPlaneswalker).then(|| t.battlefield(P1, "Sorin Markov"));
        to_combat(&mut t, P0);
        assert_eq!(legal_attack(&mut t, &[]), !must, "{why:?}");
        assert_eq!(legal_attack(&mut t, &[(istvan, P1.into())]), can, "{why:?}");
        if three {
            assert!(legal_attack(&mut t, &[(istvan, P2.into())]));
        }
        if let Some(s) = sorin {
            assert!(legal_attack(&mut t, &[(istvan, e(s))]));
        }
        // Staying home.
        let attacks = declare(&mut t, P0, &[]);
        assert_eq!(attacks.is_empty(), !must, "{why:?}");
    }
}

const LYNA: &str = "Lyna, Veil of Vengeance";

#[test]
fn a_blocker_gets_past_every_evasion_ability_lyna_adds_shadow_to() {
    cr!("702.28b", "702.9b", "702.17b", "702.36b", "509.1b", "122.1b");
    release_note!("Lyna, Veil of Vengeance", "16e37097");
    supported(LYNA);
    // (Attacker, with a shadow counter; blocker, with one; an Aura on the blocker; whether
    // it can block.)
    for (attacker, shadow, blocker, theirs, aura, can) in [
        ("Wind Drake", true, "Dauthi Slayer", false, None, false),
        ("Wind Drake", true, "Giant Spider", false, None, false),
        ("Wind Drake", true, "Wind Drake", false, None, false),
        ("Wind Drake", true, "Giant Spider", true, None, true),
        ("Wind Drake", true, "Wind Drake", true, None, true),
        ("Wind Drake", true, "Grizzly Bears", true, None, false),
        // Reach, and shadow is no obstacle.
        (
            "Wind Drake",
            true,
            "Grizzly Bears",
            false,
            Some("Aether Web"),
            true,
        ),
        // Shadow keeps a creature from blocking those without.
        ("Wind Drake", false, "Giant Spider", false, None, true),
        ("Wind Drake", false, "Giant Spider", true, None, false),
        // Fear and shadow: a black creature with shadow.
        ("Shriekmaw", true, "Dauthi Slayer", false, None, true),
        (
            "Shriekmaw",
            true,
            "Soltari Foot Soldier",
            false,
            None,
            false,
        ),
        ("Shriekmaw", true, "Walking Corpse", false, None, false),
        // Shadow alone.
        (
            "Grizzly Bears",
            true,
            "Soltari Foot Soldier",
            false,
            None,
            true,
        ),
        ("Grizzly Bears", true, "Giant Spider", false, None, false),
    ] {
        let case = format!("{attacker} {shadow} {blocker} {theirs} {aura:?}");
        let mut t = TestGame::new(2);
        let lyna = t.battlefield(P0, LYNA);
        let a = t.battlefield(P0, attacker);
        let b = t.battlefield(P1, blocker);
        if let Some(name) = aura {
            attach_new(&mut t, P1, name, b);
        }
        rich(&mut t, P0);
        for (wanted, id) in [(shadow, a), (theirs, b)] {
            if wanted {
                let from = t.asked().len();
                t.answer_targets(P0, &[e(id)]);
                activate_containing(&mut t, P0, lyna, "shadow counter").unwrap();
                assert!(!target_candidates(&t, P0, from)[0].contains(&e(lyna)));
                t.resolve_all();
                assert!(has_kw(&t, id, KeywordKind::Shadow), "{case}");
            }
        }
        attack_with(&mut t, &[(a, P1.into())]);
        assert_eq!(crate::r_p180_common::can_block(&mut t, b, a), can, "{case}");
        let (life, hand) = (t.life(P1), t.hand_size(P0));
        block_and_finish(&mut t, P1, &[(b, a)]);
        t.resolve_all();
        assert_eq!(t.life(P1) == life, can, "{case}");
        // Lyna draws for the damage of a creature with shadow.
        let drew = t.hand_size(P0) - hand;
        assert_eq!(drew, usize::from(shadow && !can), "{case}");
    }
}

// --- Sash and Waistcoat ------------------------------------------------------------------------------------

const SASH: &str = "Sash and Waistcoat, Unmen";

#[test]
fn a_creature_turned_face_up_in_response_to_sash_and_waistcoat_cant_be_blocked() {
    cr!("509.1b", "701.40b", "116.2b", "708.8");
    release_note!("Sash and Waistcoat, Unmen", "8fb845a7");
    release_note!("Sash and Waistcoat, Unmen", "2fda44b7");
    supported(SASH);
    // (Turned face up before the attack, in response, after the ability resolved, never.)
    for when in 0..4 {
        for sash_gone in [false, true] {
            let mut t = TestGame::new(2);
            let sash = t.battlefield(P0, SASH);
            let warden = t.battlefield(P1, "Soul Warden");
            let m = manifest_card(&mut t, P0, "Elvish Visionary");
            t.resolve_all();
            t.g.objects[m.0 as usize].summoning_sick = false;
            let bears = t.battlefield(P1, "Grizzly Bears");
            let hand = t.hand_size(P0);
            let up = |t: &mut TestGame| {
                only_mana(t, P0, "GC");
                let stack = t.g.stack.clone();
                assert!(turn_face_up(t, P0, m));
                // No use of the stack, and it enters nothing.
                assert_eq!(t.g.stack, stack);
                assert_eq!(mana_left(t, P0), 0);
                assert_eq!(t.obj(m).chars.name, "Elvish Visionary");
                t.settle();
                assert_eq!((waiting(t, m), waiting(t, warden)), (0, 0));
            };
            if when == 0 {
                up(&mut t);
            }
            attack_with(&mut t, &[(m, P1.into())]);
            assert_eq!(waiting(&t, sash), usize::from(when != 0));
            if when == 1 {
                up(&mut t);
            }
            if sash_gone {
                move_to(&mut t, sash, Zone::Hand(P0));
            }
            t.resolve_all();
            if when == 2 {
                up(&mut t);
            }
            let can = crate::r_p180_common::can_block(&mut t, bears, m);
            assert_eq!(can, when == 0, "{when}");
            // In another combat of the turn it can be blocked, if it's face up.
            if when != 3 && !sash_gone {
                block_and_finish(&mut t, P1, &[]);
                t.advance_to(P0, Step::PostcombatMain);
                cast_rich(&mut t, P0, "Relentless Assault", &[]);
                t.resolve_all();
                let again = declare_in_next_combat(&mut t, P0, &[(m, P1.into())]);
                assert_eq!(again.len(), 1);
                t.settle();
                t.resolve_all();
                assert!(crate::r_p180_common::can_block(&mut t, bears, m), "{when}");
            }
            assert_eq!(t.hand_size(P0), hand + usize::from(sash_gone));
        }
    }
    // Whoever's creature it is, it attacks an opponent of P0's: not P0, and not a
    // planeswalker.
    for (attacker, at, walker, triggers) in [
        (P0, P1, false, true),
        (P0, P1, true, false),
        (P1, P0, false, false),
        (P1, P2, false, true),
        (P2, P1, false, true),
    ] {
        let mut t = TestGame::new(3);
        let sash = t.battlefield(P0, SASH);
        let m = manifest_card(&mut t, attacker, "Hill Giant");
        t.g.objects[m.0 as usize].summoning_sick = false;
        let at: Entity = match walker {
            true => e(t.battlefield(at, "Sorin Markov")),
            false => at.into(),
        };
        let attacks = declare(&mut t, attacker, &[(m, at)]);
        assert_eq!(attacks, vec![(m, at)]);
        t.settle();
        assert_eq!(
            waiting(&t, sash),
            usize::from(triggers),
            "{attacker} {at:?}"
        );
    }
}

#[test]
fn whoever_activates_sash_and_waistcoats_ability_manifests_a_card_of_their_own() {
    cr!("109.5", "602.2", "701.40a", "701.40b", "708.10", "307.5");
    release_note!("Sash and Waistcoat, Unmen", "ad2e2117");
    release_note!("Sash and Waistcoat, Unmen", "5b61785f");
    for p in [P0, P1] {
        let mut t = TestGame::new(2);
        let sash = t.battlefield(P0, SASH);
        let other = if p == P0 { P1 } else { P0 };
        t.set_step(p, Step::PrecombatMain);
        let top = t.library_top(p, "Hill Giant");
        let size = t.library_size(other);
        rich(&mut t, other);
        activate_containing(&mut t, other, sash, "Manifest").unwrap_err();
        only_mana(&mut t, p, "CCC");
        activate_containing(&mut t, p, sash, "Manifest").unwrap();
        // Whoever controls Sash and Waistcoat by then, or if nobody does.
        if p == P1 {
            move_to(&mut t, sash, Zone::Graveyard(P0));
        }
        t.resolve();
        let m = t.g.current(top);
        assert!(is_plain_face_down_2_2(&t, m));
        assert_eq!(t.obj(m).controller, p);
        assert_eq!(t.library_size(other), size);
        // Its controller turns it face up, whenever they have priority.
        rich(&mut t, P0);
        rich(&mut t, P1);
        assert!(can_turn_face_up(&mut t, p, m) && !can_turn_face_up(&mut t, other, m));
        let shock = cast_rich(&mut t, other, "Shock", &[e(m)]);
        only_mana(&mut t, p, "RCCC");
        assert!(turn_face_up(&mut t, p, m));
        assert_eq!(t.g.stack, vec![shock]);
        assert_eq!((t.pt(m), mana_left(&t, p)), ((3, 3), 0));
        t.resolve_all();
        assert!(t.on_battlefield(m));
    }
    // What matters is the card: its type and its mana cost, whatever it is now.
    for (name, creature) in [("Hill Giant", true), ("Forest", false), ("Shock", false)] {
        for disguise in ["", "Song of the Dryads", "Cytoshape"] {
            let mut t = TestGame::new(2);
            let m = manifest_card(&mut t, P0, name);
            let bears = t.battlefield(P1, "Grizzly Bears");
            match disguise {
                "" => {}
                "Cytoshape" => {
                    cast_rich(&mut t, P1, disguise, &[e(m)]);
                    t.answer_choose(P1, &[e(bears)]);
                    t.resolve();
                    assert!(is_plain_face_down_2_2(&t, m));
                }
                _ => {
                    attach_new(&mut t, P1, disguise, m);
                }
            }
            let case = format!("{name} {disguise}");
            only_mana(&mut t, P0, "GC");
            assert!(!can_turn_face_up(&mut t, P0, m), "{case}");
            only_mana(&mut t, P0, "RCCC");
            assert_eq!(can_turn_face_up(&mut t, P0, m), creature, "{case}");
            if !creature {
                continue;
            }
            assert!(turn_face_up(&mut t, P0, m));
            assert_eq!(mana_left(&t, P0), 0);
            let now = match disguise {
                "Cytoshape" => "Grizzly Bears",
                _ => "Hill Giant",
            };
            assert_eq!(t.obj_now(m).chars.name, now, "{case}");
        }
    }
}

#[test]
fn what_sash_and_waistcoat_manifested_is_shown_at_the_end() {
    cr!("708.9", "104.3a");
    release_note!("Sash and Waistcoat, Unmen", "d78666b5");
    let manifest = |t: &mut TestGame, sash: ObjectId, p: PlayerId| -> ObjectId {
        t.set_step(p, Step::PrecombatMain);
        let top = t.library_top(p, "Hill Giant");
        only_mana(t, p, "CCC");
        activate_containing(t, p, sash, "Manifest").unwrap();
        t.resolve();
        t.g.current(top)
    };
    // To any zone.
    for to in [
        Zone::Hand(P1),
        Zone::Graveyard(P1),
        Zone::Exile,
        Zone::Library(P1),
    ] {
        let mut t = TestGame::new(3);
        let sash = t.battlefield(P0, SASH);
        let m = manifest(&mut t, sash, P1);
        assert!(revealed_this_turn(&t).is_empty());
        move_to(&mut t, m, to);
        assert_eq!(revealed_this_turn(&t), vec![m], "{to:?}");
    }
    // P1 leaves the game: what P1 has. Then P2, which ends it: everything.
    let mut t = TestGame::new(3);
    let sash = t.battlefield(P0, SASH);
    let first = manifest(&mut t, sash, P1);
    let second = manifest(&mut t, sash, P2);
    let third = manifest(&mut t, sash, P0);
    crate::r_p079_common::concede(&mut t, P1);
    let shown = revealed_this_turn(&t);
    assert!(shown.contains(&first) && !shown.contains(&second) && !shown.contains(&third));
    crate::r_p079_common::concede(&mut t, P2);
    assert!(t.g.result.is_some());
    let shown = revealed_this_turn(&t);
    assert!(shown.contains(&second) && shown.contains(&third));
    // Spells cast face down as well: P1's as P1 leaves, and P0's only as the game ends.
    for (players, p, shows) in [(3, P1, true), (3, P0, false), (2, P0, true)] {
        let mut t = TestGame::new(players);
        t.set_step(p, Step::PrecombatMain);
        let card = t.hand(p, "Hooded Hydra");
        only_mana(&mut t, p, "CCC");
        let morph = CastMethod::FaceDown(KeywordKind::Morph);
        let spell = t.cast(p, card).method(morph).go();
        assert!(revealed_this_turn(&t).is_empty());
        crate::r_p079_common::concede(&mut t, P1);
        assert_eq!(t.g.result.is_some(), players == 2);
        let shown = revealed_this_turn(&t).contains(&spell);
        assert_eq!(shown, shows, "{players} {p}");
    }
}

// --- Overcooked, Flare of Fortitude ------------------------------------------------------------------------------

const OVERCOOKED: &str = "Overcooked";

#[test]
fn under_overcooked_the_rest_of_an_effect_happens() {
    cr!("101.2", "608.2c", "609.3", "702.15b", "119.9");
    release_note!("Overcooked", "a354459e");
    supported(OVERCOOKED);
    for there in [true, false] {
        for p in [P0, P1] {
            let mut t = TestGame::new(2);
            if there {
                t.battlefield(P0, OVERCOOKED);
            }
            t.set_step(p, Step::PrecombatMain);
            let other = if p == P0 { P1 } else { P0 };
            let mate = t.battlefield(p, "Archangel of Thune");
            let gain = |n: i32| if there { 0 } else { n };
            let hand = t.hand_size(p);
            cast_rich(&mut t, p, "Revitalize", &[]);
            t.resolve();
            assert_eq!(t.life(p), 20 + gain(3));
            assert_eq!(t.hand_size(p), hand + 1);
            // "Whenever you gain life".
            assert_eq!(waiting(&t, mate), usize::from(!there));
            t.resolve_all();
            cast_rich(&mut t, p, "Lightning Helix", &[other.into()]);
            t.resolve_all();
            assert_eq!((t.life(p), t.life(other)), (20 + gain(6), 17));
            // Lifelink.
            let n = t.pt(mate).0;
            declare(&mut t, p, &[(mate, other.into())]);
            block_and_finish(&mut t, other, &[]);
            t.resolve_all();
            assert_eq!((t.life(p), t.life(other)), (20 + gain(6 + n), 17 - n));
        }
    }
}

#[test]
fn under_overcooked_a_life_total_is_only_set_lower() {
    cr!("119.5", "119.7", "701.12a", "701.12c", "701.12g");
    release_note!("Overcooked", "914b176d");
    for there in [true, false] {
        for (life, name, to) in [
            (15, "Blessed Wind", 20),
            (20, "Blessed Wind", 20),
            (25, "Blessed Wind", 20),
            (5, "Magister Sphinx", 10),
            (20, "Magister Sphinx", 10),
            (5, "Sorin Markov", 10),
            (20, "Sorin Markov", 10),
            (5, "Tree of Perdition", 13),
            (20, "Tree of Perdition", 13),
        ] {
            let case = format!("{there} {life} {name}");
            let mut t = TestGame::new(2);
            if there {
                t.battlefield(P0, OVERCOOKED);
            }
            t.g.players[P1.idx()].life = life;
            let mut tree = None;
            match name {
                "Blessed Wind" => {
                    cast_rich(&mut t, P0, name, &[P1.into()]);
                }
                "Magister Sphinx" => {
                    t.answer_targets(P0, &[P1.into()]);
                    enter(&mut t, P0, name);
                }
                _ => {
                    let id = t.battlefield(P0, name);
                    t.answer_targets(P0, &[P1.into()]);
                    let text = if name == "Sorin Markov" {
                        "becomes 10"
                    } else {
                        "Exchange"
                    };
                    activate_containing(&mut t, P0, id, text).unwrap();
                    tree = Some(id);
                }
            }
            t.resolve_all();
            let barred = there && to > life;
            assert_eq!(t.life(P1), if barred { life } else { to }, "{case}");
            if let (Some(id), "Tree of Perdition") = (tree, name) {
                // No part of the exchange happens, or all of it.
                let toughness = if barred { 13 } else { life };
                assert_eq!(t.pt(id), (0, toughness), "{case}");
            }
        }
        // Two players' life totals: one of them would gain.
        let mut t = TestGame::new(2);
        if there {
            t.battlefield(P0, OVERCOOKED);
        }
        t.battlefield(P0, "Axis of Mortality");
        t.g.players[P1.idx()].life = 7;
        t.set_step(P1, Step::End);
        t.answer_targets(P0, &[P0.into(), P1.into()]);
        t.advance_to(P0, Step::Upkeep);
        t.answer_yes(P0, true);
        t.resolve_all();
        let want = if there { (20, 7) } else { (7, 20) };
        assert_eq!((t.life(P0), t.life(P1)), want);
    }
}

const FLARE: &str = "Flare of Fortitude";

#[test]
fn flare_of_fortitude_doesnt_keep_a_commanders_damage_from_counting() {
    cr!("903.10a", "704.6c", "120.3a");
    release_note!("Flare of Fortitude", "a85d0be2");
    supported(FLARE);
    // P1's commander deals this much to P0, under Flare of Fortitude or not; is it a
    // commander. P0 loses with 21.
    for (hits, is_commander, loses) in [
        (vec![(21, true)], true, true),
        (vec![(20, true)], true, false),
        (vec![(11, true), (10, false)], true, true),
        (vec![(11, false), (10, true)], true, true),
        (vec![(11, false), (9, true)], true, false),
        (vec![(21, true)], false, false),
    ] {
        let case = format!("{hits:?} {is_commander}");
        let mut t = commander_game();
        let isamaru = if is_commander {
            let c = commander(&mut t, P1, "Isamaru, Hound of Konda");
            move_to(&mut t, c, Zone::Battlefield).unwrap()
        } else {
            t.battlefield(P1, "Isamaru, Hound of Konda")
        };
        t.g.objects[isamaru.0 as usize].summoning_sick = false;
        let mut life = t.life(P0);
        assert_eq!(life, 40);
        for (i, (n, flare)) in hits.iter().enumerate() {
            if i > 0 {
                t.advance_to(P0, Step::Upkeep);
            }
            t.set_step(P1, Step::PrecombatMain);
            t.g.objects[isamaru.0 as usize].tapped = false;
            crate::r_s26_common::modify_until_eot(
                &mut t,
                isamaru,
                vec![Modification::ModifyPT(
                    mtg_engine::ability::Value::c(n - 2),
                    mtg_engine::ability::Value::c(0),
                )],
            );
            if *flare {
                cast_rich(&mut t, P0, FLARE, &[]);
                t.resolve_all();
            } else {
                life -= n;
            }
            declare(&mut t, P1, &[(isamaru, P0.into())]);
            // (Or the game ends first.)
            t.g.run_until(10_000, |g| g.turn.step == Step::EndOfCombat);
            assert_eq!(t.life(P0), life, "{case}");
        }
        assert_eq!(!t.g.player(P0).in_game(), loses, "{case}");
    }
}

// --- Tsagan, Feroz, Valko Indorian ----------------------------------------------------------------------------------

#[test]
fn tsagans_last_ability_is_there_at_max_speed() {
    cr!("702.178a", "702.179e");
    release_note!("Tsagan, Raider Warlord", "de605f36");
    const TSAGAN: &str = "Tsagan, Raider Warlord";
    supported(TSAGAN);
    for speed in 1..=4 {
        for (whose, theirs) in [(P0, 1), (P0, 4), (P1, 1), (P1, 4)] {
            let mut t = TestGame::new(2);
            let tsagan = t.battlefield(P0, TSAGAN);
            let mine = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P1, "Hill Giant");
            if whose == P1 {
                give_control(&mut t, tsagan, P1);
            }
            set_speed(&mut t, P0, speed);
            set_speed(&mut t, P1, theirs);
            t.g.recompute();
            let max = if whose == P0 { speed } else { theirs } == 4;
            assert_eq!(has_kw(&t, tsagan, KeywordKind::Deathtouch), max);
            assert!(!has_kw(&t, tsagan, KeywordKind::FirstStrike));
            let (with, without) = if whose == P0 {
                (mine, other)
            } else {
                (other, mine)
            };
            assert_eq!(has_kw(&t, with, KeywordKind::FirstStrike), max);
            assert!(!has_kw(&t, without, KeywordKind::FirstStrike));
        }
    }
    // The creatures it gives first strike count as Tsagan attacks.
    for (speed, n) in [(3, 1), (4, 2)] {
        let mut t = TestGame::new(2);
        let tsagan = t.battlefield(P0, TSAGAN);
        let giant = t.battlefield(P0, "Hill Giant");
        set_speed(&mut t, P0, speed);
        attack_with(&mut t, &[(tsagan, P1.into())]);
        t.resolve_all();
        assert_eq!((t.pt(tsagan), t.pt(giant)), ((1 + n, 4), (3 + n, 3)));
    }
}

#[test]
fn x_is_0_in_the_hand_for_feroz() {
    cr!("202.3e", "107.3g", "202.3");
    release_note!("Feroz, Ulgrotha's Warden", "8deb21cc");
    const FEROZ: &str = "Feroz, Ulgrotha's Warden";
    supported(FEROZ);
    // {X}{X}; {X}{3}{G}, 4 with X = 0 and more with any other; {4}{U}; a sorcery with {X}.
    let names = [
        "Hangarback Walker",
        "Broodlord",
        "Mulldrifter",
        "Hill Giant",
        "Blaze",
    ];
    for (i, can) in [true, true, false, true, false].into_iter().enumerate() {
        let mut t = TestGame::new(2);
        let feroz = t.battlefield(P0, FEROZ);
        t.library_top(P0, "Forest");
        let cards = names.map(|n| t.hand(P0, n));
        activate_containing(&mut t, P0, feroz, "Draw a card").unwrap();
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[e(cards[i])]);
        t.resolve();
        let offered = (t.offered_since(from).iter())
            .find_map(|(_, d)| match d {
                Decision::ChooseEntities { candidates, .. } => Some(candidates.clone()),
                _ => None,
            })
            .expect("a choice of cards");
        assert_eq!(offered.contains(&e(cards[i])), can, "{}", names[i]);
        // With X = 0 they have no counters: Hangarback Walker dies.
        let there = t.named_on_battlefield(names[i]);
        assert_eq!(there.len(), usize::from(can && i != 0), "{}", names[i]);
        for o in there {
            assert_eq!(t.pt(o), (3, 3));
        }
        assert_eq!(t.in_graveyard(P0, names[i]), i == 0);
    }
}

#[test]
fn valkos_deck_can_have_cards_with_the_creature_type_phyrexian() {
    cr!("903.5e", "702.73a", "205.3m");
    release_note!("Valko Indorian", "0426e399");
    const VALKO: &str = "Valko Indorian";
    supported(VALKO);
    assert_eq!(
        kept_out_of(
            VALKO,
            "Swamp",
            &[
                "Blade Splicer",
                "Tyrranax Atrocity",
                "Vivisection Evangelist",
                "Cathedral Membrane",
                "Woodland Changeling",
                "Island",
                "Phyrexian Altar",
                "Dismember",
            ]
        ),
        [""; 0]
    );
    // Phyrexian mana in the cost or the text, the word in the name, or only on the back.
    let others = [
        "Gitaxian Probe",
        "Mutagenic Growth",
        "Birthing Pod",
        "Seraph of New Capenna",
        "Hill Giant",
        "Tundra",
    ];
    assert_eq!(kept_out_of(VALKO, "Swamp", &others), others);
    // In the game it's the type as well.
    let mut t = TestGame::new(2);
    t.battlefield(P0, VALKO);
    let splicer = t.battlefield(P0, "Blade Splicer");
    let pod = t.battlefield(P0, "Hill Giant");
    t.resolve_all();
    assert!(has_kw(&t, splicer, KeywordKind::Menace) && has_kw(&t, splicer, KeywordKind::Lifelink));
    assert!(!has_kw(&t, pod, KeywordKind::Menace));
}

/// Which of `cards` a deck of the commander `name` can't have, each tried in a deck of its own.
fn kept_out_of<'a>(name: &str, land: &str, cards: &[&'a str]) -> Vec<&'a str> {
    use mtg_engine::card::card;
    let c = card(name);
    let mut out = cards.to_vec();
    out.retain(|x| {
        let mut deck = vec![c.clone(), card(x)];
        deck.resize(100, card(land));
        !mtg_engine::deck::check_commander(&deck, &c, &[], false).is_empty()
    });
    out
}
