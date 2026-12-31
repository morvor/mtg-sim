//! CR 608.2d: a player who "may put a counter" on something that "can't have counters put on it"
//! (Blossombind, Melira's Keepers, Solemnity) can't choose to, so they aren't asked and "if you
//! do" is false; nor is it one of the instructions they can choose between. As a later
//! instruction it does nothing (609.3), and what comes before it can still be chosen. Found by the
//! review of item rulings-notes-1, beside "you may untap" (`r608_002d_tap_or_untap_one_permanent.rs`):
//! Blossombind's ruling is about both.

use crate::r506_common::custom_card;
use crate::r603_audit_common::supported;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

fn e(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// How many yes/no questions and choices between options P0 was asked since decision `from`.
fn asked(t: &TestGame, from: usize) -> (usize, usize) {
    let count = |f: fn(&Decision) -> bool| {
        (t.asked()[from..].iter())
            .filter(|(p, d)| *p == P0 && f(d))
            .count()
    };
    (
        count(|d| matches!(d, Decision::YesNo { .. })),
        count(|d| matches!(d, Decision::ChooseOption { .. })),
    )
}

/// What stops counters from being put on a creature.
#[derive(Clone, Copy, PartialEq, Debug)]
enum By {
    Nothing,
    /// "Enchanted creature can't become untapped and can't have counters put on it."
    Blossombind,
    /// "Counters can't be put on artifacts, creatures, enchantments, or lands."
    Solemnity,
}

fn stop(t: &mut TestGame, id: ObjectId, by: By) {
    match by {
        By::Nothing => {}
        By::Blossombind => {
            supported("Blossombind");
            let aura = t.battlefield(P1, "Blossombind");
            assert!(t.g.attach(aura, e(id)));
        }
        By::Solemnity => {
            supported("Solemnity");
            t.battlefield(P1, "Solemnity");
        }
    }
    t.g.recompute();
}

#[test]
fn you_may_put_a_counter_isnt_offered_for_what_cant_have_it() {
    cr!("608.2d", "614.17", "118.12");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Blossombind",
        "If a resolving spell or ability says that a player may untap or put counters on that creature, that player can't choose to do so."
    );
    ruling!(
        "Solemnity",
        "If a resolving spell or ability says that a player may put counters on one of those objects, that player can’t choose to do so."
    );
    // Algae Gharial: "Whenever another creature dies, you may put a +1/+1 counter on this
    // creature." Or it has left the battlefield itself.
    supported("Algae Gharial");
    for (by, left) in [
        (By::Nothing, false),
        (By::Blossombind, false),
        (By::Solemnity, false),
        (By::Nothing, true),
    ] {
        let mut t = TestGame::new(2);
        let gharial = t.battlefield(P0, "Algae Gharial");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.g.destroy(bears, None);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        stop(&mut t, gharial, by);
        if left {
            t.g.destroy(gharial, None);
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve_all();
        let can = by == By::Nothing && !left;
        assert_eq!(asked(&t, from), (usize::from(can), 0), "{by:?} {left}");
        assert_eq!(t.counters(gharial, counters::PLUS1), u32::from(can));
    }
    // Sanctuary Wall: "{2}{W}, {T}: Tap target creature. You may put a stun counter on it. If you
    // do, put a stun counter on this creature." The creature is tapped all the same.
    supported("Sanctuary Wall");
    for by in [By::Nothing, By::Blossombind] {
        let mut t = TestGame::new(2);
        let wall = t.battlefield(P0, "Sanctuary Wall");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.lands(P0, "Plains", 3);
        stop(&mut t, bears, by);
        t.activate(P0, wall, 0, &[e(bears)]).unwrap();
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve_all();
        let n = u32::from(by == By::Nothing);
        assert_eq!(asked(&t, from), (n as usize, 0), "{by:?}");
        assert!(t.obj_now(bears).tapped);
        for id in [wall, bears] {
            assert_eq!(t.counters(id, counters::STUN), n, "{by:?}");
        }
    }
    // Aven Mimeomancer: "At the beginning of your upkeep, you may put a feather counter on target
    // creature. If you do, that creature has base power and toughness 3/1 and has flying for as
    // long as it has a feather counter on it." Melira's Keepers (4/4): "This creature can't have
    // counters put on it."
    supported("Aven Mimeomancer");
    supported("Melira's Keepers");
    for (name, pt, can) in [
        ("Hill Giant", (3, 1), true),
        ("Melira's Keepers", (4, 4), false),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Aven Mimeomancer");
        let id = t.battlefield(P1, name);
        t.set_step(P1, Step::End);
        t.answer_targets(P0, &[e(id)]);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(asked(&t, from), (usize::from(can), 0), "{name}");
        assert_eq!(t.counters(id, "feather"), u32::from(can), "{name}");
        assert_eq!(t.pt(id), pt, "{name}");
    }
    // Kazuul Warlord: "Whenever this creature or another Ally you control enters, you may put a
    // +1/+1 counter on each Ally creature you control.": while one of them can have it.
    supported("Kazuul Warlord");
    for by in [By::Nothing, By::Blossombind, By::Solemnity] {
        let mut t = TestGame::new(2);
        let blade = t.battlefield(P0, "Hada Freeblade");
        stop(&mut t, blade, by);
        let warlord = t.enter(P0, "Kazuul Warlord");
        t.settle();
        // The Freeblade's own ability ("you may put a +1/+1 counter on this creature") too.
        assert_eq!(t.stack_len(), 2);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.resolve_all();
        let (questions, on_blade, on_warlord) = match by {
            By::Nothing => (2, 2, 1),
            By::Blossombind => (1, 0, 1),
            By::Solemnity => (0, 0, 0),
        };
        assert_eq!(asked(&t, from), (questions, 0), "{by:?}");
        assert_eq!(t.counters(blade, counters::PLUS1), on_blade, "{by:?}");
        assert_eq!(t.counters(warlord, counters::PLUS1), on_warlord, "{by:?}");
    }
}

#[test]
fn you_may_put_a_counter_on_a_card_the_ability_can_find() {
    cr!("608.2d", "400.7e", "400.7j");
    // The card in the graveyard, or the one the ability has just exiled itself, can have a
    // counter. But it can't be tapped: it's no permanent (CR 110.1, 701.26a).
    for (text, zone, can) in [
        (
            "When this creature dies, you may put a time counter on it.",
            Zone::Graveyard(P0),
            true,
        ),
        (
            "When this creature dies, exile it. You may put a time counter on it.",
            Zone::Exile,
            true,
        ),
        (
            "When this creature dies, you may tap it.",
            Zone::Graveyard(P0),
            false,
        ),
    ] {
        let mut t = TestGame::new(2);
        let def = custom_card("Test Shade", "Creature — Shade", Some((2, 2)), text);
        let shade = t.custom(P0, def, Zone::Battlefield);
        t.g.destroy(shade, None);
        t.settle();
        assert_eq!(t.stack_len(), 1, "{text}");
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(asked(&t, from), (usize::from(can), 0), "{text}");
        let shade = t.g.current(shade);
        assert_eq!(t.zone(shade), zone, "{text}");
        assert_eq!(t.counters(shade, "time"), u32::from(can), "{text}");
        assert!(!t.obj_now(shade).tapped, "{text}");
    }
}

#[test]
fn a_counter_that_cant_be_put_isnt_one_of_the_things_to_choose_from() {
    cr!("608.2d", "614.17");
    interp!("impossible-choice-options-not-offered");
    // Jinxed Choker: "{3}: Put a charge counter on this artifact or remove one from it."
    supported("Jinxed Choker");
    for by in [By::Nothing, By::Solemnity] {
        for choice in [0, 1] {
            let mut t = TestGame::new(2);
            let choker = t.battlefield(P0, "Jinxed Choker");
            t.g.add_counters(e(choker), "charge", 2, None);
            stop(&mut t, choker, by);
            t.lands(P0, "Wastes", 3);
            t.activate(P0, choker, 0, &[]).unwrap();
            if by == By::Nothing {
                t.answer(P0, DecisionKind::Option, Answer::Index(choice));
            }
            let from = t.asked().len();
            t.resolve();
            let free = by == By::Nothing;
            assert_eq!(asked(&t, from), (0, usize::from(free)), "{by:?}");
            let left = if free && choice == 0 { 3 } else { 1 };
            assert_eq!(t.counters(choker, "charge"), left, "{by:?} {choice}");
        }
    }
    // Lavabrink Floodgates: "At the beginning of each player's upkeep, that player may put a doom
    // counter on this artifact or remove a doom counter from it." With none on it there's none to
    // remove, so under Solemnity there's nothing P0 may do then.
    supported("Lavabrink Floodgates");
    for (by, before, questions, after) in [
        (By::Nothing, 0, (1, 0), 1),
        (By::Nothing, 1, (1, 1), 2),
        (By::Solemnity, 0, (0, 0), 0),
        (By::Solemnity, 1, (1, 0), 0),
    ] {
        let mut t = TestGame::new(2);
        let gates = t.battlefield(P0, "Lavabrink Floodgates");
        t.g.add_counters(e(gates), "doom", before, None);
        stop(&mut t, gates, by);
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::Option, Answer::Index(0));
        t.resolve();
        assert_eq!(asked(&t, from), questions, "{by:?} {before}");
        assert_eq!(t.counters(gates, "doom"), after, "{by:?} {before}");
    }
    // Staff Room: "Whenever a creature you control deals combat damage to a player, turn that
    // creature face up or put a +1/+1 counter on it."
    const LAB: &str = "Experimental Lab // Staff Room";
    supported(LAB);
    let mut t = TestGame::new(2);
    let room = t.battlefield(P0, LAB);
    mtg_engine::rooms::unlock(&mut t.g, room, 1, P0);
    t.settle();
    let bears = t.battlefield(P0, "Grizzly Bears");
    mtg_engine::facedown::turn_face_down(&mut t.g, bears);
    stop(&mut t, bears, By::Solemnity);
    let from = t.asked().len();
    t.attack(&[(bears, P1.into())], &[]);
    assert_eq!(t.life(P1), 18);
    assert_eq!(asked(&t, from), (0, 0));
    assert!(!t.obj_now(bears).face_down);
    assert_eq!(t.counters(bears, counters::PLUS1), 0);
}

#[test]
fn a_kind_of_counter_that_cant_be_put_isnt_one_of_the_kinds_to_choose_from() {
    cr!("608.2d", "614.17");
    interp!("impossible-choice-options-not-offered");
    interp!("questions-only-for-a-choice");
    ruling!(
        "Blightbeetle",
        "If a resolving spell or ability says that a player may put +1/+1 counters on that creature, that player can’t choose to do so."
    );
    // Blightbeetle: "Creatures your opponents control can't have +1/+1 counters put on them."
    supported("Blightbeetle");
    // The options P0 has been offered since decision `from`.
    let options = |t: &TestGame, from: usize| -> Vec<Vec<String>> {
        (t.asked()[from..].iter())
            .filter_map(|(p, d)| match d {
                Decision::ChooseOption { options, .. } if *p == P0 => Some(options.clone()),
                _ => None,
            })
            .collect()
    };
    // Reluctant Role Model: "At the beginning of your second main phase, if this creature is
    // tapped, put a flying, lifelink, or +1/+1 counter on it."
    supported("Reluctant Role Model");
    // Elspeth Conquers Death: "III — Return target creature or planeswalker card from your
    // graveyard to the battlefield. Put a +1/+1 counter or a loyalty counter on it."
    supported("Elspeth Conquers Death");
    // Whose Blightbeetle it is, if there's one.
    for beetle in [None, Some(P0), Some(P1)] {
        let mut t = TestGame::new(2);
        if let Some(p) = beetle {
            t.battlefield(p, "Blightbeetle");
        }
        let model = t.battlefield(P0, "Reluctant Role Model");
        t.g.tap(model);
        t.set_step(P0, Step::EndOfCombat);
        t.advance_to(P0, Step::PostcombatMain);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
        t.resolve();
        let mut want = vec!["flying counter", "lifelink counter", "+1/+1 counter"];
        if beetle == Some(P1) {
            want.pop();
        }
        assert_eq!(options(&t, from), vec![want], "{beetle:?}");
        assert_eq!(t.counters(model, "lifelink"), 1, "{beetle:?}");
        // With only the loyalty counter possible there's nothing to choose.
        let mut t = TestGame::new(2);
        if let Some(p) = beetle {
            t.battlefield(p, "Blightbeetle");
        }
        let bears = t.graveyard(P0, "Grizzly Bears");
        let saga = t.battlefield(P0, "Elspeth Conquers Death");
        t.g.obj_mut(saga).counters.insert("lore".into(), 2);
        t.set_step(P0, Step::Draw);
        t.answer_targets(P0, &[e(bears)]);
        t.advance_to(P0, Step::PrecombatMain);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        t.resolve();
        let one = beetle == Some(P1);
        let want = vec![vec!["+1/+1 counter", "loyalty counter"]; usize::from(!one)];
        assert_eq!(options(&t, from), want, "{beetle:?}");
        assert!(t.on_battlefield(bears));
        assert_eq!(t.counters(bears, counters::PLUS1), u32::from(!one));
        assert_eq!(t.counters(bears, "loyalty"), u32::from(one));
    }
}

#[test]
fn a_counter_that_cant_be_put_doesnt_stop_what_comes_before_it() {
    cr!("608.2d", "609.3");
    interp!("impossible-choice-options-not-offered");
    // First Responder: "At the beginning of your end step, you may return another creature you
    // control to its owner's hand, then put a number of +1/+1 counters equal to that creature's
    // power on this creature."
    supported("First Responder");
    for by in [By::Nothing, By::Blossombind, By::Solemnity] {
        let mut t = TestGame::new(2);
        let responder = t.battlefield(P0, "First Responder");
        let giant = t.battlefield(P0, "Hill Giant");
        stop(&mut t, responder, by);
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(asked(&t, from), (1, 0), "{by:?}");
        assert_eq!(t.zone(giant), Zone::Hand(P0), "{by:?}");
        let n = if by == By::Nothing { 3 } else { 0 };
        assert_eq!(t.counters(responder, counters::PLUS1), n, "{by:?}");
    }
}
