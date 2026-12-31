//! Notes on Marvel Super Heroes (item rulings-notes-3): targets that become illegal, and
//! abilities that trigger "when you do", whose targets are chosen only then.

use crate::r_notes1_common::*;
use crate::r_s01_common::{attack_with, supported};
use crate::r_s02_common::{destroy, target_candidates};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{give_control, has_kw};
use crate::r_s07_common::damage_on;
use crate::r_s26_common::modify_until_eot;
use mtg_engine::ability::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The permanent gains hexproof until end of turn by a spell of its controller's (Ranger's
/// Guile: "Target creature you control gets +1/+1 and gains hexproof until end of turn."), or
/// it leaves the battlefield.
fn dodge(t: &mut TestGame, id: ObjectId, leaves: bool) {
    let p = t.obj_now(id).controller;
    if leaves {
        move_to(t, id, Zone::Hand(p));
    } else {
        cast_rich(t, p, "Ranger's Guile", &[e(id)]);
        t.resolve();
    }
}

#[test]
fn a_spell_whose_only_target_is_illegal_does_nothing_else() {
    cr!("608.2b");
    release_note!("Captain's Defense", "c4a6ead2");
    release_note!("Fall to Earth", "a0857cb2");
    release_note!("Nova Flame", "fe0c0175");
    supported("Captain's Defense");
    supported("Fall to Earth");
    supported("Nova Flame");
    // Captain's Defense: P0's blocking Giant, still blocking or not.
    for blocking in [true, false] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, "Hill Giant");
        let wurm = t.battlefield(P1, "Craw Wurm");
        t.set_step(P1, Step::BeginningOfCombat);
        attack_with(&mut t, &[(wurm, P0.into())]);
        t.answer(
            P0,
            DecisionKind::Blockers,
            Answer::Blockers(vec![(giant, wurm)]),
        );
        t.advance_to(P1, Step::DeclareBlockers);
        cast_rich(&mut t, P0, "Captain's Defense", &[e(giant)]);
        if !blocking {
            mtg_engine::combat::remove_from_combat(&mut t.g, giant);
        }
        let hand = t.hand_size(P0);
        t.resolve();
        assert!(t.in_graveyard(P0, "Captain's Defense"));
        assert_eq!(t.hand_size(P0), hand + usize::from(blocking));
        assert_eq!(t.pt(giant), if blocking { (5, 5) } else { (3, 3) });
    }
    // Fall to Earth.
    for dodges in [None, Some(true), Some(false)] {
        let mut t = TestGame::new(3);
        let giant = t.battlefield(P1, "Hill Giant");
        cast_rich(&mut t, P0, "Fall to Earth", &[e(giant)]);
        if let Some(leaves) = dodges {
            dodge(&mut t, giant, leaves);
        }
        t.resolve();
        assert!(t.in_graveyard(P0, "Fall to Earth"));
        let n = if dodges.is_none() { 23 } else { 20 };
        assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (n, n, n));
        assert_eq!(t.in_exile("Hill Giant"), dodges.is_none());
    }
    // Nova Flame for 2: the target leaves, or is another player's now.
    for case in ["stays", "leaves", "stolen"] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let others = [
            t.battlefield(P0, "Colossal Dreadmaw"),
            t.battlefield(P1, "Colossal Dreadmaw"),
        ];
        rich(&mut t, P0);
        let card = t.hand(P0, "Nova Flame");
        t.cast(P0, card).x(2).target(bears).go();
        match case {
            "leaves" => destroy(&mut t, bears),
            "stolen" => give_control(&mut t, bears, P1),
            _ => {}
        }
        t.resolve();
        let done = case == "stays";
        for c in others {
            assert_eq!(damage_on(&t, c), if done { 4 } else { 0 }, "{case}");
        }
        assert_eq!(plus1(&t, bears), if done { 2 } else { 0 }, "{case}");
        assert_eq!(damage_on(&t, bears), 0);
        assert_eq!(t.life(P1), 20);
    }
}

#[test]
fn doctor_doom_neither_draws_nor_discards_without_his_target() {
    cr!("608.2b");
    release_note!("Doctor Doom, King of Latveria", "d1b31638");
    const DOOM: &str = "Doctor Doom, King of Latveria";
    supported(DOOM);
    for case in ["stays", "leaves", "stolen", "no longer a Villain"] {
        let mut t = TestGame::new(2);
        let doom = t.battlefield(P0, DOOM);
        let zemo = t.battlefield(P0, "Helmut Zemo, Mastermind");
        let card = t.hand(P0, "Shock");
        t.answer_targets(P0, &[e(zemo)]);
        t.advance_to(P0, Step::BeginningOfCombat);
        t.settle();
        assert_eq!(abilities(&t), vec![(doom, vec![e(zemo)])]);
        match case {
            "leaves" => destroy(&mut t, zemo),
            "stolen" => give_control(&mut t, zemo, P1),
            "no longer a Villain" => modify_until_eot(
                &mut t,
                zemo,
                vec![Modification::SetSubtypes(vec!["Human".into()])],
            ),
            _ => {}
        }
        let done = case == "stays";
        let library = t.library_size(P0);
        t.answer_choose(P0, &[e(card)]);
        t.resolve();
        assert_eq!(t.library_size(P0), library - usize::from(done), "{case}");
        assert_eq!(t.in_graveyard(P0, "Shock"), done, "{case}");
        assert_eq!(plus1(&t, zemo), u32::from(done), "{case}");
        assert_eq!(connives(&t), usize::from(done), "{case}");
        assert_eq!(has_kw(&t, zemo, KeywordKind::Menace), done, "{case}");
    }
}

#[test]
fn thing_swing_needs_both_creatures() {
    cr!("608.2b");
    release_note!("Thing Swing", "bc4e9fa2");
    const SWING: &str = "Thing Swing";
    supported(SWING);
    for (whose, how) in [
        (None, "stays"),
        (Some(P0), "leaves"),
        (Some(P0), "stolen"),
        (Some(P1), "leaves"),
        (Some(P1), "hexproof"),
    ] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let wurm = t.battlefield(P1, "Craw Wurm");
        grow(&mut t, P1, wurm, 1);
        cast_rich(&mut t, P0, SWING, &[e(bears), e(wurm)]);
        let target = if whose == Some(P0) { bears } else { wurm };
        match how {
            "leaves" => dodge(&mut t, target, true),
            "hexproof" => dodge(&mut t, target, false),
            "stolen" => give_control(&mut t, target, P1),
            _ => {}
        }
        let before = t.turn_events.len();
        t.resolve();
        assert!(t.in_graveyard(P0, SWING));
        let dealt = (t.turn_events[before..].iter())
            .filter(|ev| matches!(ev, mtg_engine::events::Event::Damage { .. }))
            .count();
        assert_eq!(dealt, usize::from(whose.is_none()), "{whose:?} {how}");
        assert_eq!(damage_on(&t, wurm), if whose.is_none() { 4 } else { 0 });
    }
}

// --- Fight for the Throne ----------------------------------------------------------------------

const THRONE: &str = "Fight for the Throne";

/// P0 (whose commander Isamaru is on the battlefield, if `commander`) casts Fight for the
/// Throne with a Hill Giant and P1's Craw Wurm as targets.
fn throne(commander: bool) -> (TestGame, ObjectId, ObjectId, ObjectId) {
    supported(THRONE);
    let mut t = crate::r_s13_common::commander_game();
    let isamaru = crate::r_s13_common::commander(&mut t, P0, "Isamaru, Hound of Konda");
    let isamaru = if commander {
        let i = move_to(&mut t, isamaru, Zone::Battlefield).unwrap();
        assert!(t.obj(i).is_commander);
        i
    } else {
        isamaru
    };
    let giant = t.battlefield(P0, "Hill Giant");
    let wurm = t.battlefield(P1, "Craw Wurm");
    cast_rich(&mut t, P0, THRONE, &[e(giant), e(wurm)]);
    (t, isamaru, giant, wurm)
}

#[test]
fn fight_for_the_throne_with_one_legal_target_or_none() {
    cr!("608.2b", "701.14b", "603.7");
    release_note!("Fight for the Throne", "c2851f1f");
    release_note!("Fight for the Throne", "8788f71f");
    for (mine_gone, theirs_gone) in [(false, false), (false, true), (true, false), (true, true)] {
        // An illegal target of P1's either left, or has hexproof.
        for leaves in [true, false] {
            let (mut t, _, giant, wurm) = throne(true);
            if mine_gone {
                move_to(&mut t, giant, Zone::Hand(P0));
            }
            if theirs_gone {
                dodge(&mut t, wurm, leaves);
            }
            t.resolve();
            let case = format!("{mine_gone} {theirs_gone} {leaves}");
            assert!(t.in_graveyard(P0, THRONE), "{case}");
            let fight = !mine_gone && !theirs_gone;
            // The Giant gets its counter if it's a legal target; then 4 damage and 6.
            if !mine_gone {
                assert_eq!(t.on_battlefield(giant), !fight, "{case}");
                if !fight {
                    assert_eq!(plus1(&t, giant), 1, "{case}");
                    assert_eq!(damage_on(&t, giant), 0, "{case}");
                }
            }
            let hurt = if fight { 4 } else { 0 };
            assert_eq!(damage_on(&t, wurm), hurt, "{case}");
            if !t.on_battlefield(wurm) {
                continue;
            }
            // The Wurm dies later this turn: with it as a legal target, P0 becomes the monarch
            // (whether or not there was a fight).
            destroy(&mut t, wurm);
            assert_eq!(t.stack_len(), usize::from(!theirs_gone), "{case}");
            t.resolve_all();
            assert_eq!(t.g.monarch, (!theirs_gone).then_some(P0), "{case}");
        }
    }
}

#[test]
fn fight_for_the_throne_looks_for_the_commander_as_the_creature_dies() {
    cr!("603.4", "603.7", "903.3");
    release_note!("Fight for the Throne", "cb1d2033");
    // Whether P0 controls their commander as the spell resolves, as the creature dies, and as
    // the ability resolves.
    for (cast, dies, resolves) in [
        (true, true, true),
        (false, true, true),
        (true, false, false),
        (true, false, true),
        (false, false, false),
        (true, true, false),
    ] {
        let (mut t, isamaru, _, wurm) = throne(cast);
        t.resolve();
        assert_eq!(damage_on(&t, wurm), 4);
        let there = |t: &mut TestGame, want: bool| {
            if t.on_battlefield(isamaru) != want {
                let zone = if want { Zone::Battlefield } else { Zone::Exile };
                t.answer_yes(P0, false);
                move_to(t, isamaru, zone);
                t.clear_answers();
            }
            assert_eq!(t.on_battlefield(isamaru), want);
        };
        there(&mut t, dies);
        destroy(&mut t, wurm);
        let case = format!("{cast} {dies} {resolves}");
        assert_eq!(t.stack_len(), usize::from(dies), "{case}");
        there(&mut t, resolves);
        t.resolve_all();
        let done = dies && resolves;
        assert_eq!(t.g.monarch, done.then_some(P0), "{case}");
    }
    // After this turn, its death means nothing; nor does another creature's.
    let (mut t, _, _, wurm) = throne(true);
    t.resolve();
    let other = t.battlefield(P1, "Craw Wurm");
    destroy(&mut t, other);
    assert_eq!(t.stack_len(), 0);
    t.advance_to(P1, Step::Upkeep);
    destroy(&mut t, wurm);
    assert_eq!(t.stack_len(), 0);
}

// --- When you do ---------------------------------------------------------------------------------

#[test]
fn invisible_woman_and_the_thing_choose_targets_once_they_have_paid() {
    cr!("603.12", "603.3d", "117.7");
    release_note!("Invisible Woman", "db53db5d");
    release_note!("The Thing", "e832650e");
    for name in ["Invisible Woman", "The Thing"] {
        supported(name);
        for pays in [true, false] {
            let mut t = TestGame::new(2);
            let id = t.battlefield(P0, name);
            let giant = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            grow(&mut t, P0, giant, 2);
            t.g.add_counters(e(giant), "shield", 1, None);
            t.g.add_counters(e(ring), "charge", 3, None);
            t.settle();
            let from = t.asked().len();
            attack_with(&mut t, &[(id, P1.into())]);
            only_mana(&mut t, P0, "RGWU");
            // The first ability has no target.
            assert_eq!(abilities(&t), vec![(id, vec![])], "{name}");
            assert!(target_candidates(&t, P0, from).is_empty(), "{name}");
            t.answer_yes(P0, pays);
            let thing = name == "The Thing";
            let targets = if thing {
                vec![e(giant), e(ring)]
            } else {
                vec![e(giant)]
            };
            t.answer_targets(P0, &targets);
            t.resolve();
            assert_eq!(yes_no(&t, P0, from).len(), 1, "{name}");
            assert_eq!(mana_left(&t, P0), if pays { 0 } else { 4 }, "{name}");
            if !pays {
                assert!(t.g.stack.is_empty() && target_candidates(&t, P0, from).is_empty());
                continue;
            }
            assert_eq!(abilities(&t), vec![(id, targets)], "{name}");
            assert_eq!((t.pt(giant), plus1(&t, giant)), ((5, 5), 2));
            // P1 responds before it resolves.
            cast_rich(&mut t, P1, "Opt", &[]);
            t.resolve();
            assert_eq!((t.pt(giant), plus1(&t, giant)), ((5, 5), 2));
            t.resolve();
            if thing {
                assert_eq!((plus1(&t, giant), t.counters(giant, "shield")), (4, 2));
                assert_eq!(t.counters(ring, "charge"), 6);
            } else {
                // +1/+0 for each creature P0 controls: herself and the Giant.
                assert_eq!(t.pt(giant), (7, 5));
                assert_eq!(t.g.stack.len(), 0);
            }
        }
    }
    // Unable to pay, there's nothing to do.
    let mut t = TestGame::new(2);
    let id = t.battlefield(P0, "Invisible Woman");
    attack_with(&mut t, &[(id, P1.into())]);
    only_mana(&mut t, P0, "RGWW");
    t.answer_yes(P0, true);
    t.resolve();
    assert!(t.g.stack.is_empty());
    assert_eq!(mana_left(&t, P0), 4);
}

#[test]
fn lockjaw_chooses_his_target_once_he_has_the_counter() {
    cr!("603.12", "603.3d", "608.2b", "117.7");
    release_note!("Lockjaw, Slobbering Teleporter", "28ad94e2");
    release_note!("Lockjaw, Slobbering Teleporter", "b7c51cd4");
    const LOCKJAW: &str = "Lockjaw, Slobbering Teleporter";
    supported(LOCKJAW);
    // The target, what happens to it, and whether Lockjaw himself can't be blocked.
    for (target, dodges, done) in [
        (false, false, true),
        (true, false, true),
        (true, true, false),
    ] {
        let mut t = TestGame::new(2);
        let lockjaw = t.battlefield(P0, LOCKJAW);
        let giant = t.battlefield(P0, "Hill Giant");
        let wurm = t.battlefield(P1, "Craw Wurm");
        cast_rich(&mut t, P0, "Opt", &[]);
        t.resolve_all();
        let from = t.asked().len();
        t.advance_to(P0, Step::BeginningOfCombat);
        t.settle();
        assert_eq!(abilities(&t), vec![(lockjaw, vec![])]);
        assert!(target_candidates(&t, P0, from).is_empty());
        let targets = if target { vec![e(giant)] } else { vec![] };
        t.answer_targets(P0, &targets);
        t.resolve();
        // The counter is there, and the second ability has its target.
        assert_eq!(plus1(&t, lockjaw), 1);
        assert_eq!(abilities(&t), vec![(lockjaw, targets)]);
        let offered = target_candidates(&t, P0, from);
        assert_eq!(offered, vec![vec![e(giant)]]);
        // P1 responds.
        cast_rich(&mut t, P1, "Opt", &[]);
        assert_eq!(t.stack_len(), 2);
        t.resolve();
        if dodges {
            give_control(&mut t, giant, P1);
        }
        t.resolve();
        assert!(t.g.stack.is_empty());
        let mut team = vec![(lockjaw, P1.into())];
        if !dodges {
            team.push((giant, P1.into()));
        }
        attack_with(&mut t, &team);
        assert_eq!(t.g.can_block(wurm, lockjaw), !done, "{target} {dodges}");
        if !dodges {
            assert_eq!(t.g.can_block(wurm, giant), !target);
        }
        t.answer(
            P1,
            DecisionKind::Blockers,
            Answer::Blockers(vec![(wurm, lockjaw)]),
        );
        t.advance_to(P0, Step::EndOfCombat);
        let hit = if done { 2 } else { 0 } + if dodges { 0 } else { 3 };
        assert_eq!(t.life(P1), 20 - hit);
    }
    // Without the counter (Solemnity: "Counters can't be put on artifacts, creatures,
    // enchantments, or lands."), nothing more happens.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Solemnity");
    let lockjaw = t.battlefield(P0, LOCKJAW);
    cast_rich(&mut t, P0, "Opt", &[]);
    t.resolve_all();
    t.advance_to(P0, Step::BeginningOfCombat);
    t.settle();
    assert_eq!(waiting(&t, lockjaw), 1);
    t.resolve();
    assert_eq!((plus1(&t, lockjaw), t.stack_len()), (0, 0));
}

#[test]
fn spider_mans_target_must_be_small_only_until_the_ability_resolves() {
    cr!("608.2b", "611.2c");
    release_note!("Spider-Man, Hometown Hero", "e579e23f");
    const SPIDEY: &str = "Spider-Man, Hometown Hero";
    supported(SPIDEY);
    for (before, after, unblockable) in [
        (0, 0, true),
        (1, 0, false),
        (0, 1, true),
        (0, 5, true),
    ] {
        let mut t = TestGame::new(2);
        let bears = old(&mut t, P0, "Grizzly Bears");
        let wurm = t.battlefield(P1, "Craw Wurm");
        t.answer_targets(P0, &[e(bears)]);
        let spidey = enter(&mut t, P0, SPIDEY);
        assert_eq!(abilities(&t), vec![(spidey, vec![e(bears)])]);
        if before > 0 {
            grow(&mut t, P0, bears, before);
        }
        t.resolve();
        if after > 0 {
            grow(&mut t, P0, bears, after);
        }
        attack_with(&mut t, &[(bears, P1.into())]);
        assert_eq!(t.g.can_block(wurm, bears), !unblockable);
        t.answer(
            P1,
            DecisionKind::Blockers,
            Answer::Blockers(vec![(wurm, bears)]),
        );
        t.advance_to(P0, Step::EndOfCombat);
        let hit = if unblockable { 2 + after } else { 0 };
        assert_eq!(t.life(P1), 20 - hit, "{before} {after}");
    }
}
