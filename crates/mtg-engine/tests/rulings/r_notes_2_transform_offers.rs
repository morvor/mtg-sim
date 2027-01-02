//! "You may transform it" and "you may convert it" for a permanent that wouldn't: a player can't
//! choose what's impossible (CR 608.2d), so nothing is asked and "if you do" and "when you do"
//! find nothing done. Found reviewing item rulings-notes-2 (Nick Fury's recruits with daybound).
//! Also merged permanents, which what stops a permanent from transforming stops too.

use crate::r_notes_2_common::{abilities_of, next_turn};
use crate::r_oct26_1_common::{cast_resolve, e};
use crate::r_oct26_3_common::{gain, FOE};
use crate::r_s01_common::{attack_with, custom_card, supported, tokens};
use crate::r_s04_common::add_mana;
use crate::r_s05_common::enter;
use crate::r_s06_common::{activate_containing, attached_to};
use crate::r_s17_common::{become_copy, enter_transformed, name_of};
use crate::r_s25_common::cast_new;
use crate::rulesguru_common::mutate_onto;
use mtg_engine::decision::Decision;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn asked_yes_no(t: &TestGame, from: usize) -> bool {
    let asked = t.offered_since(from);
    let yes_no = |(_, d): &(PlayerId, Decision)| matches!(d, Decision::YesNo { .. });
    asked.iter().any(yes_no)
}

/// `of`, or (`copy`) P0's Hill Giant, a card with one face, that is a copy of it and is kept as
/// the legend rule applies.
fn itself_or_a_copy(t: &mut TestGame, of: ObjectId, copy: bool) -> ObjectId {
    if !copy {
        return of;
    }
    let (giant, name) = (t.battlefield(P0, "Hill Giant"), name_of(t, of));
    t.answer_choose(P0, &[e(giant)]);
    become_copy(t, giant, of);
    assert_eq!(name_of(t, giant), name);
    t.clear_answers();
    giant
}

#[test]
fn a_copy_of_aang_on_a_single_faced_card_gives_nothing() {
    cr!("608.2d", "701.27d");
    let name = "Avatar Aang // Aang, Master of Elements";
    supported(name);
    for copy in [false, true] {
        let mut t = TestGame::new(2);
        let aang = enter_transformed(&mut t, P0, name);
        let aang = itself_or_a_copy(&mut t, aang, copy);
        t.set_step(P0, Step::PostcombatMain);
        t.advance_to(P1, Step::Upkeep);
        t.settle();
        assert_eq!(abilities_of(&t, aang).len(), 1);
        let (from, hand) = (t.asked().len(), t.hand_size(P0));
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(asked_yes_no(&t, from), !copy, "{}", t.dump_log());
        let n = if copy { 0 } else { 4 };
        assert_eq!((t.life(P0), t.life(P1)), (20 + n, 20 - n));
        assert_eq!(t.hand_size(P0), hand + n as usize);
        let now = if copy {
            "Aang, Master of Elements"
        } else {
            "Avatar Aang"
        };
        assert_eq!(name_of(&t, aang), now);
        assert_eq!(crate::r_oct26_1_common::plus1(&t, aang), n as u32);
    }
}

#[test]
fn a_copy_of_megatron_on_a_single_faced_card_gives_no_mana() {
    cr!("608.2d", "701.28d");
    let name = "Megatron, Tyrant // Megatron, Destructive Force";
    supported(name);
    for copy in [false, true] {
        let mut t = TestGame::new(2);
        let megatron = t.battlefield(P0, name);
        itself_or_a_copy(&mut t, megatron, copy);
        cast_resolve(&mut t, P0, "Lightning Bolt", &[FOE]);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.advance_to(P0, Step::PostcombatMain);
        t.resolve_all();
        assert_eq!(asked_yes_no(&t, from), !copy);
        let mana = t.g.player(P0).mana_pool.total();
        assert_eq!(mana, if copy { 0 } else { 3 });
    }
}

#[test]
fn soundwave_creates_a_token_only_when_he_converts() {
    // "Whenever you cast a spell with an odd mana value, convert Soundwave. If you do, create
    // Ravage": not "you may", but an instruction that does nothing to a copy of him on a card
    // with one face, nor for the second of two such abilities on the stack.
    cr!("701.28d", "701.28f");
    let name = "Soundwave, Sonic Spy // Soundwave, Superior Captain";
    supported(name);
    for copy in [false, true] {
        let mut t = TestGame::new(2);
        let captain = enter_transformed(&mut t, P0, name);
        let captain = itself_or_a_copy(&mut t, captain, copy);
        assert_eq!(name_of(&t, captain), "Soundwave, Superior Captain");
        for _ in 0..2 {
            cast_new(&mut t, P0, "Lightning Bolt", &[FOE]);
            t.settle();
        }
        assert_eq!(abilities_of(&t, captain).len(), 2);
        t.resolve_all();
        assert_eq!(tokens(&t, P0).len(), usize::from(!copy), "{}", t.dump_log());
    }
}

#[test]
fn a_copy_of_ratchet_on_a_single_faced_card_returns_no_artifact() {
    // "When you do, return target artifact card ... from your graveyard".
    cr!("608.2d", "701.28d", "603.12");
    let name = "Ratchet, Field Medic // Ratchet, Rescue Racer";
    supported(name);
    for copy in [false, true] {
        let mut t = TestGame::new(2);
        let ratchet = t.battlefield(P0, name);
        let ratchet = itself_or_a_copy(&mut t, ratchet, copy);
        let ingot = t.graveyard(P0, "Darksteel Ingot");
        gain(&mut t, P0, 3);
        assert_eq!(abilities_of(&t, ratchet).len(), 1);
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[e(ingot)]);
        let from = t.asked().len();
        t.resolve_all();
        assert_eq!(asked_yes_no(&t, from), !copy);
        assert_eq!(t.on_battlefield(ingot), !copy, "{}", t.dump_log());
    }
}

#[test]
fn a_copy_of_soul_seizer_on_a_single_faced_card_isnt_attached() {
    cr!("608.2d", "701.27d");
    let name = "Soul Seizer // Ghastly Haunting";
    supported(name);
    for copy in [false, true] {
        let mut t = TestGame::new(2);
        let seizer = t.battlefield(P0, name);
        let seizer = itself_or_a_copy(&mut t, seizer, copy);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.answer_targets(P0, &[e(bears)]);
        attack_with(&mut t, &[(seizer, FOE)]);
        t.advance_to(P0, Step::CombatDamage);
        t.settle();
        let from = t.asked().len();
        assert_eq!(abilities_of(&t, seizer).len(), 1);
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(asked_yes_no(&t, from), !copy);
        assert_eq!(attached_to(&t, seizer), (!copy).then_some(e(bears)));
        assert!(t.on_battlefield(seizer), "{}", t.dump_log());
        let controller = if copy { P1 } else { P0 };
        assert_eq!(t.obj_now(bears).controller, controller);
    }
}

#[test]
fn a_copy_of_primal_amulet_on_a_single_faced_card_may_lose_its_counters() {
    // "Then if there are four or more charge counters on it, you may remove those counters and
    // transform it.": the first of the two can be done.
    cr!("608.2d", "609.3", "701.27d");
    interp!("impossible-choice-options-not-offered");
    let name = "Primal Amulet // Primal Wellspring";
    supported(name);
    for copy in [false, true] {
        let mut t = TestGame::new(2);
        let amulet = t.battlefield(P0, name);
        let it = itself_or_a_copy(&mut t, amulet, copy);
        t.g.add_counters(e(it), "charge", 3, None);
        cast_new(&mut t, P0, "Lightning Bolt", &[FOE]);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve_all();
        assert!(asked_yes_no(&t, from));
        assert_eq!(t.counters(it, "charge"), 0);
        let now = ["Primal Wellspring", "Primal Amulet"][usize::from(copy)];
        assert_eq!(name_of(&t, it), now);
    }
}

#[test]
fn vildin_pack_alpha_and_werewolves_that_cant_transform() {
    cr!("608.2d", "701.27d", "702.145b");
    ruling!(
        "Bird Admirer // Wing Shredder",
        "can't transform via any means other than their daybound and nightbound abilities"
    );
    supported("Geier Reach Bandit // Vildin-Pack Alpha");
    for (card, back) in [
        ("Village Ironsmith // Ironfang", Some("Ironfang")),
        // It has daybound.
        ("Bird Admirer // Wing Shredder", None),
        // A card with one face.
        ("Werewolf Pack Leader", None),
    ] {
        supported(card);
        let mut t = TestGame::new(2);
        let alpha = enter_transformed(&mut t, P0, "Geier Reach Bandit // Vildin-Pack Alpha");
        // (Its own ability, as it entered as a Werewolf.)
        t.answer_yes(P0, false);
        t.resolve_all();
        assert_eq!(name_of(&t, alpha), "Vildin-Pack Alpha");
        t.clear_answers();
        let wolf = enter(&mut t, P0, card);
        assert_eq!(abilities_of(&t, alpha).len(), 1, "{card}");
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(asked_yes_no(&t, from), back.is_some(), "{card}");
        let front = card.split(" // ").next().unwrap();
        assert_eq!(name_of(&t, wolf), back.unwrap_or(front));
    }
}

#[test]
fn thraben_sentry_transforms_once_though_its_told_to_twice() {
    // Two creatures die at once: the second ability finds that the Sentry has transformed since
    // it was put onto the stack. To tell it to transform isn't impossible then, only ignored (Matt
    // Tabak of Wizards on Aang, Nov 19, 2025: the rule doesn't stop the player from choosing it,
    // https://bsky.app/profile/wotcmatt.bsky.social/post/3m5wzglbgmc2p).
    cr!("608.2d", "701.27g");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    let mut t = TestGame::new(2);
    let sentry = t.battlefield(P0, "Thraben Sentry // Thraben Militia");
    let others = ["Grizzly Bears", "Hill Giant"].map(|n| t.battlefield(P0, n));
    t.g.destroy_all(others.to_vec(), None, false);
    t.g.flush_events();
    t.settle();
    assert_eq!(abilities_of(&t, sentry).len(), 2);
    let from = t.asked().len();
    for _ in 0..2 {
        t.answer_yes(P0, true);
    }
    t.resolve();
    assert_eq!(name_of(&t, sentry), "Thraben Militia");
    assert!(asked_yes_no(&t, from));
    let from = t.asked().len();
    t.resolve_all();
    assert!(asked_yes_no(&t, from));
    assert_eq!(name_of(&t, sentry), "Thraben Militia");
    // Declined the first time, it may transform the second.
    let mut t = TestGame::new(2);
    let sentry = t.battlefield(P0, "Thraben Sentry // Thraben Militia");
    let others = ["Grizzly Bears", "Hill Giant"].map(|n| t.battlefield(P0, n));
    t.g.destroy_all(others.to_vec(), None, false);
    t.g.flush_events();
    t.settle();
    t.answer_yes(P0, false);
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(name_of(&t, sentry), "Thraben Sentry");
    t.resolve();
    assert_eq!(name_of(&t, sentry), "Thraben Militia");
}

#[test]
fn nick_fury_transforms_a_modal_recruit_only_into_a_permanent() {
    cr!("608.2d", "701.27a", "701.27e");
    // (Maskwood Nexus makes the creature cards in his library Heroes.)
    for (card, back, can) in [
        (
            "Halvar, God of Battle // Sword of the Realms",
            "Sword of the Realms",
            true,
        ),
        (
            "Augmenter Pugilist // Echoing Equation",
            "Echoing Equation",
            false,
        ),
    ] {
        supported(card);
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Maskwood Nexus");
        let c = t.library_top(P0, card);
        let fury = t.battlefield(P0, "Nick Fury, Agent of S.H.I.E.L.D.");
        for ty in [
            ManaType::W,
            ManaType::U,
            ManaType::B,
            ManaType::R,
            ManaType::G,
        ] {
            add_mana(&mut t, P0, ty, 1);
        }
        activate_containing(&mut t, P0, fury, "Put two +1/+1").unwrap();
        t.answer_choose(P0, &[e(c)]);
        t.answer_yes(P0, true);
        let from = t.asked().len();
        t.resolve_all();
        assert_eq!(asked_yes_no(&t, from), can, "{card}");
        let front = card.split(" // ").next().unwrap();
        assert_eq!(name_of(&t, c), if can { back } else { front });
    }
}

// ---------------------------------------------------------------------------------------
// Merged permanents.
// ---------------------------------------------------------------------------------------

/// P0's Wing Shredder (Bird Admirer at night, with nightbound), merged with a Gemrazer that is on
/// top of it or under it.
fn shredder_and_gemrazer(t: &mut TestGame, on_top: bool) -> ObjectId {
    t.g.set_day(false);
    let shredder = t.battlefield(P0, "Bird Admirer // Wing Shredder");
    t.settle();
    assert_eq!(name_of(t, shredder), "Wing Shredder");
    t.set_step(P0, Step::PrecombatMain);
    mutate_onto(t, P0, "Gemrazer", "GGC", shredder, on_top);
    shredder
}

/// Which of the keyword's two halves the permanent has.
fn bound(t: &TestGame, id: ObjectId) -> Vec<String> {
    let kws = t.obj_now(id).chars.keywords();
    let text = kws.filter_map(|k| k.text.as_ref().map(|x| x.to_string()));
    let text = text.map(|x| x.to_lowercase());
    text.filter(|x| x.ends_with("bound")).collect()
}

#[test]
fn a_merged_permanent_with_nightbound_transforms_only_by_day_and_night() {
    cr!("702.145b", "702.145e", "702.140e", "731.2i");
    interp!("merged-permanent-turns-with-day-and-night");
    for on_top in [false, true] {
        let mut t = TestGame::new(2);
        let it = shredder_and_gemrazer(&mut t, on_top);
        let (night, day) = match on_top {
            true => ("Gemrazer", "Gemrazer"),
            false => ("Wing Shredder", "Bird Admirer"),
        };
        assert_eq!(name_of(&t, it), night);
        assert_eq!(bound(&t, it), ["nightbound"]);
        // Neither Waxing Moon ("Transform up to one target Werewolf you control") nor another
        // effect turns it.
        if !on_top {
            cast_resolve(&mut t, P0, "Waxing Moon", &[e(it)]);
        }
        assert!(!mtg_engine::dfc::transform(&mut t.g, it));
        t.g.recompute();
        assert_eq!(name_of(&t, it), night);
        assert_eq!(bound(&t, it), ["nightbound"]);
        // Day and night do, back and forth.
        for (is_day, name, has) in [
            (true, day, "daybound"),
            (false, night, "nightbound"),
            (true, day, "daybound"),
        ] {
            t.g.set_day(is_day);
            t.settle();
            t.g.recompute();
            assert_eq!(name_of(&t, it), name);
            assert_eq!(bound(&t, it), [has]);
        }
        assert!(!mtg_engine::dfc::transform(&mut t.g, it));
    }
}

#[test]
fn megatron_under_or_over_gemrazer_converts() {
    // "At the beginning of each of your postcombat main phases, you may convert Megatron. If you
    // do, add {C} for each 1 life your opponents have lost this turn.": an ability of the merged
    // permanent, which isn't double-faced, but has a component that turns.
    cr!("608.2d", "731.2i", "702.140e", "701.28a");
    for on_top in [false, true] {
        let mut t = TestGame::new(2);
        let megatron = t.battlefield(P0, "Megatron, Tyrant // Megatron, Destructive Force");
        mutate_onto(&mut t, P0, "Gemrazer", "GGC", megatron, on_top);
        cast_resolve(&mut t, P0, "Lightning Bolt", &[FOE]);
        t.advance_to(P0, Step::PostcombatMain);
        t.settle();
        assert_eq!(abilities_of(&t, megatron).len(), 1);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve_all();
        assert!(asked_yes_no(&t, from), "Gemrazer on top: {on_top}");
        assert_eq!(t.g.player(P0).mana_pool.total(), 3);
        let now = ["Megatron, Destructive Force", "Gemrazer"][usize::from(on_top)];
        assert_eq!(name_of(&t, megatron), now);
        assert!(says(&t, megatron, "sacrifice another artifact"));
        assert!(!says(&t, megatron, "postcombat main phases"));
    }
}

/// Whether one of the permanent's abilities has these words.
fn says(t: &TestGame, id: ObjectId, words: &str) -> bool {
    let abilities = &t.obj_now(id).chars.abilities;
    abilities.iter().any(|a| a.text.contains(words))
}

#[test]
fn what_stops_a_permanent_from_transforming_stops_a_merged_one() {
    // Conduit of Storms, a Werewolf Horror: "{3}{R}{R}: Transform this creature." Immerwolf:
    // "Non-Human Werewolves you control can't transform." (A Gemrazer on top makes it a Beast.)
    // And one that phased out is treated as though it doesn't exist.
    cr!("731.2i", "701.27a", "702.26b", "101.2");
    for name in ["Conduit of Storms // Conduit of Emrakul", "Immerwolf"] {
        supported(name);
    }
    for (on_top, immerwolf, phased_out, turns) in [
        (false, false, false, true),
        (true, false, false, true),
        (false, true, false, false),
        (true, true, false, true),
        (false, false, true, false),
        (true, false, true, false),
    ] {
        let case = format!("{on_top} {immerwolf} {phased_out}");
        let mut t = TestGame::new(2);
        let conduit = t.battlefield(P0, "Conduit of Storms // Conduit of Emrakul");
        mutate_onto(&mut t, P0, "Gemrazer", "GGC", conduit, on_top);
        if immerwolf {
            t.battlefield(P0, "Immerwolf");
        }
        add_mana(&mut t, P0, ManaType::R, 5);
        activate_containing(&mut t, P0, conduit, "Transform").unwrap();
        if phased_out {
            cast_new(&mut t, P0, "Slip Out the Back", &[e(conduit)]);
            t.resolve();
            assert!(t.obj_now(conduit).phased_out);
        }
        t.resolve_all();
        if phased_out {
            next_turn(&mut t, P0, Step::Upkeep);
            assert!(!t.obj_now(conduit).phased_out);
        }
        t.g.recompute();
        assert_eq!(says(&t, conduit, "Transform"), !turns, "{case}");
        assert_eq!(says(&t, conduit, "add {C}{C}"), turns, "{case}");
        let now = match (on_top, turns) {
            (true, _) => "Gemrazer",
            (false, true) => "Conduit of Emrakul",
            (false, false) => "Conduit of Storms",
        };
        assert_eq!(name_of(&t, conduit), now, "{case}");
    }
}

#[test]
fn a_face_down_component_doesnt_transform() {
    // Conduit of Storms, manifested, under a Gemrazer: while it's face down it can't transform,
    // and the permanent, which is face up, has no other component that could. Moonmist:
    // "Transform all Humans. ...", with Maskwood Nexus: "Creatures you control are every creature
    // type. ...". Corruption of Towashi sees it: "Whenever a permanent you control transforms
    // ..., you may draw a card. ...".
    cr!("712.12a", "731.2e", "731.2i");
    for name in ["Moonmist", "Maskwood Nexus", "Corruption of Towashi"] {
        supported(name);
    }
    let card = "Conduit of Storms // Conduit of Emrakul";
    for face_down in [true, false] {
        let mut t = TestGame::new(2);
        t.library_top(P0, "Forest");
        let conduit = if face_down {
            let conduit = t.library_top(P0, card);
            cast_resolve(&mut t, P0, "Soul Summons", &[]);
            t.g.current(conduit)
        } else {
            t.battlefield(P0, card)
        };
        assert_eq!(t.obj_now(conduit).face_down, face_down);
        mutate_onto(&mut t, P0, "Gemrazer", "GGC", conduit, true);
        assert!(!t.obj_now(conduit).face_down);
        assert_eq!(name_of(&t, conduit), "Gemrazer");
        assert_eq!(says(&t, conduit, "Transform"), !face_down);
        t.battlefield(P0, "Maskwood Nexus");
        t.battlefield(P0, "Corruption of Towashi");
        let (hand, from) = (t.hand_size(P0), t.asked().len());
        t.answer_yes(P0, true);
        cast_resolve(&mut t, P0, "Moonmist", &[]);
        t.resolve_all();
        assert_eq!(asked_yes_no(&t, from), !face_down);
        assert_eq!(t.hand_size(P0) - hand, usize::from(!face_down));
        assert_eq!(name_of(&t, conduit), "Gemrazer");
        assert_eq!(says(&t, conduit, "add {C}{C}"), !face_down);
    }
}

#[test]
fn if_you_do_after_an_instruction_to_transform_what_cant() {
    // No card has this without "you may": "Transform target creature. If you do, ...", for a card
    // with another face, for one without, and for one with daybound.
    cr!("701.27d", "702.145b", "608.2c");
    let text = "Transform target creature. If you do, you gain 2 life.";
    for (on, life) in [
        ("Conduit of Storms // Conduit of Emrakul", 22),
        ("Grizzly Bears", 20),
        ("Bird Admirer // Wing Shredder", 20),
    ] {
        let mut t = TestGame::new(2);
        let it = t.battlefield(P0, on);
        let def = custom_card("Turn Around", "Sorcery", "{0}", None, text);
        let card = t.custom(P0, def, Zone::Hand(P0));
        t.cast(P0, card).target(it).go();
        t.resolve_all();
        assert_eq!(t.life(P0), life, "{on}");
    }
}
