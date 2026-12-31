//! Notes on Marvel Super Heroes (item rulings-notes-1): targets that become illegal, and
//! Cloak and Dagger's two targets.

use crate::r_notes1_common::*;
use crate::r_s01_common::supported;
use crate::r_s02_common::destroy;
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::give_control;
use crate::r_s07_common::damage_on;
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// Makes the permanent hexproof for its controller, or takes it away.
fn dodge(t: &mut TestGame, id: ObjectId, leaves: bool) {
    if leaves {
        move_to(t, id, Zone::Hand(P1));
    } else {
        // Ranger's Guile: "Target creature you control gets +1/+1 and gains hexproof until end
        // of turn."
        cast_rich(t, P1, "Ranger's Guile", &[e(id)]);
        t.resolve();
    }
}

#[test]
fn a_spell_whose_only_target_is_illegal_does_nothing_else() {
    cr!("608.2b");
    release_note!("Cruel Alliance", "25c63733");
    release_note!("Depower", "e99ec192");
    release_note!("Hour of Defeat", "b35d57aa");
    for name in ["Cruel Alliance", "Depower", "Hour of Defeat"] {
        supported(name);
        for leaves in [Some(true), Some(false), None] {
            let mut t = TestGame::new(2);
            let giant = t.battlefield(P1, "Hill Giant");
            let top = t.library_top(P0, "Island");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let card = t.hand(P0, name);
            rich(&mut t, P0);
            let teamwork = name == "Cruel Alliance";
            if teamwork {
                // With teamwork the target is any creature, and P0 gains 3 life.
                t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
                t.answer_choose(P0, &[e(bears)]);
            }
            t.cast(P0, card).target(giant).go();
            assert_eq!(tapped(&t, bears), teamwork);
            if let Some(leaves) = leaves {
                dodge(&mut t, giant, leaves);
            }
            let hand = t.hand_size(P0);
            t.answer(P0, DecisionKind::Surveil, Answer::Entities(vec![e(top)]));
            let from = t.asked().len();
            t.resolve();
            assert!(t.g.stack.is_empty());
            let done = leaves.is_none();
            let surveiled = t.asked()[from..]
                .iter()
                .any(|(_, d)| matches!(d, Decision::Surveil { .. }));
            assert_eq!(surveiled, done && name == "Hour of Defeat", "{name}");
            assert_eq!(t.life(P0), if done && teamwork { 23 } else { 20 }, "{name}");
            let drawn = usize::from(done && name == "Depower");
            assert_eq!(t.hand_size(P0), hand + drawn, "{name}");
            assert_eq!(t.zone(card), Zone::Graveyard(P0), "{name}");
            if leaves == Some(false) {
                assert_eq!(t.pt(giant), (4, 4), "{name}");
            } else if done {
                match name {
                    "Depower" => assert_eq!(t.pt(giant), (-1, 3)),
                    _ => assert!(!t.on_battlefield(giant), "{name}"),
                }
            }
        }
    }
}

#[test]
fn hulk_smash_needs_both_targets_of_its_last_mode() {
    cr!("608.2b");
    release_note!("HULK SMASH!", "ca0f54c7");
    const SMASH: &str = "HULK SMASH!";
    supported(SMASH);
    // P0's Giant and P1's Wurm; which of them is gone; and with teamwork, an artifact to
    // destroy, which happens all the same.
    for teamwork in [false, true] {
        for (mine_gone, theirs_gone) in [(true, false), (false, true), (true, true), (false, false)]
        {
            let mut t = TestGame::new(2);
            let giant = t.battlefield(P0, "Hill Giant");
            let team = t.battlefield(P0, "Air Elemental");
            let wurm = t.battlefield(P1, "Colossal Dreadmaw");
            let ring = t.battlefield(P1, "Sol Ring");
            let card = t.hand(P0, SMASH);
            rich(&mut t, P0);
            if teamwork {
                t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
                t.answer_choose(P0, &[e(team)]);
                t.cast(P0, card)
                    .modes(&[0, 1])
                    .target(ring)
                    .target(giant)
                    .target(wurm)
                    .go();
            } else {
                t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(false));
                t.cast(P0, card).modes(&[1]).target(giant).target(wurm).go();
            }
            if mine_gone {
                // Under P1's control it isn't a creature P0 controls.
                give_control(&mut t, giant, P1);
            }
            if theirs_gone {
                move_to(&mut t, wurm, Zone::Hand(P1));
            }
            t.resolve();
            let dealt = !mine_gone && !theirs_gone;
            let events = (t.turn_events.iter())
                .filter(|ev| matches!(ev, mtg_engine::events::Event::Damage { .. }))
                .count();
            assert_eq!(events, usize::from(dealt), "{mine_gone} {theirs_gone}");
            if !theirs_gone {
                assert_eq!(damage_on(&t, wurm), if dealt { 3 } else { 0 });
            }
            assert_eq!(t.on_battlefield(ring), !teamwork);
        }
    }
}

#[test]
fn avengers_disassembled_does_nothing_without_its_land() {
    cr!("608.2b", "702.12b", "701.23a");
    release_note!("Avengers Disassembled", "2ee40b9b");
    const DISASSEMBLED: &str = "Avengers Disassembled";
    supported(DISASSEMBLED);
    // The land leaves in response; it is indestructible; or neither.
    for both in [true, false] {
        for case in ["gone", "indestructible", "destroyed"] {
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let name = if case == "indestructible" {
                "Darksteel Citadel"
            } else {
                "Forest"
            };
            let land = t.battlefield(P1, name);
            let plains = t.library_top(P1, "Plains");
            let card = t.hand(P0, DISASSEMBLED);
            rich(&mut t, P0);
            let modes: &[usize] = if both { &[0, 1] } else { &[1] };
            t.cast(P0, card).modes(modes).target(land).go();
            if case == "gone" {
                move_to(&mut t, land, Zone::Hand(P1));
            }
            t.answer_yes(P1, true);
            t.answer_choose(P1, &[e(plains)]);
            let from = t.asked().len();
            t.resolve();
            let resolves = case != "gone";
            assert_eq!(t.on_battlefield(bears), !(both && resolves), "{case}");
            assert_eq!(t.on_battlefield(plains), resolves, "{case} {both}");
            if resolves {
                assert!(tapped(&t, plains));
            } else {
                assert!(t.asked()[from..].iter().all(|(p, _)| *p != P1));
            }
            assert_eq!(t.on_battlefield(land), case == "indestructible");
        }
    }
}

// --- Cloak and Dagger ------------------------------------------------------------------------------

const CLOAK: &str = "Cloak and Dagger, Entwined";

struct Cloak {
    t: TestGame,
    cloak: ObjectId,
    giant: ObjectId,
    bolt: ObjectId,
    land: ObjectId,
}

/// P0's Cloak and Dagger have entered: their ability is on the stack, with P1 and P1's Hill
/// Giant as targets. P1's hand is a Lightning Bolt and a Mountain.
fn cloak(players: usize) -> Cloak {
    supported(CLOAK);
    let mut t = TestGame::new(players);
    let giant = t.battlefield(P1, "Hill Giant");
    let bolt = t.hand(P1, "Lightning Bolt");
    let land = t.hand(P1, "Mountain");
    t.answer_targets(P0, &[P1.into()]);
    t.answer_targets(P0, &[e(giant)]);
    let cloak = enter(&mut t, P0, CLOAK);
    assert_eq!(abilities(&t), vec![(cloak, vec![P1.into(), e(giant)])]);
    Cloak {
        t,
        cloak,
        giant,
        bolt,
        land,
    }
}

/// Whether P1's hand was revealed this turn.
fn revealed(t: &TestGame) -> bool {
    use mtg_engine::events::Event;
    let n = (t.turn_events.iter())
        .filter(
            |ev| matches!(ev, Event::Custom { name, .. } if name == mtg_engine::reveal::REVEALED),
        )
        .count();
    assert!(n == 0 || n == 2);
    n == 2
}

/// P0 answers for the ability: exile something, and the creature or a card of the hand if there
/// is a choice.
fn take(t: &mut TestGame, creature: bool) {
    t.answer_yes(P0, true);
    t.answer(
        P0,
        DecisionKind::Option,
        Answer::Index(usize::from(creature)),
    );
}

#[test]
fn what_cloak_and_dagger_exiled_returns_as_they_leave() {
    cr!("610.3", "610.3c", "400.7");
    release_note!("Cloak and Dagger, Entwined", "85790cf0");
    // The creature: under its owner's control. It is P2's, which P1 controlled.
    let Cloak {
        mut t,
        cloak: id,
        giant,
        ..
    } = cloak(3);
    t.g.objects[giant.0 as usize].owner = P2;
    take(&mut t, true);
    t.resolve();
    assert_eq!(t.zone(giant), Zone::Exile);
    t.g.destroy(id, None);
    // At once: nothing goes on the stack.
    t.settle();
    assert!(t.g.stack.is_empty());
    assert!(t.on_battlefield(giant));
    assert_eq!(t.obj_now(giant).controller, P2);
    // The card: to its owner's hand.
    let Cloak {
        mut t,
        cloak: id,
        giant,
        bolt,
        ..
    } = cloak(2);
    take(&mut t, false);
    t.resolve();
    assert_eq!(t.zone(bolt), Zone::Exile);
    assert!(t.on_battlefield(giant));
    assert_eq!(t.hand_size(P1), 1);
    move_to(&mut t, id, Zone::Hand(P0));
    assert!(t.g.stack.is_empty());
    assert_eq!(t.zone(bolt), Zone::Hand(P1));
}

#[test]
fn cloak_and_dagger_gone_exile_nothing_but_the_hand_is_revealed() {
    cr!("610.3b");
    release_note!("Cloak and Dagger, Entwined", "bf3e66d2");
    for creature in [true, false] {
        let Cloak {
            mut t,
            cloak: id,
            giant,
            bolt,
            land,
        } = cloak(2);
        destroy(&mut t, id);
        take(&mut t, creature);
        t.resolve();
        assert!(revealed(&t), "{:?}", t.turn_events);
        assert!(t.on_battlefield(giant));
        assert!([bolt, land].iter().all(|c| t.zone(*c) == Zone::Hand(P1)));
        // Not even to return at once: they're the objects they were (CR 400.7).
        assert!([giant, bolt, land].iter().all(|c| t.g.is_live(*c)));
        assert_eq!(t.g.exile.len(), 0);
    }
}

#[test]
fn cloak_and_dagger_do_what_they_can_with_the_legal_target() {
    cr!("608.2b", "608.2d", "115.1");
    release_note!("Cloak and Dagger, Entwined", "bd84b9ad");
    release_note!("Cloak and Dagger, Entwined", "a40ae58d");
    // P2 controls the Giant now: it isn't a creature P1 controls. P1's hand is still revealed,
    // and the Bolt can be exiled.
    let Cloak {
        mut t, giant, bolt, ..
    } = cloak(3);
    give_control(&mut t, giant, P2);
    take(&mut t, true);
    t.resolve();
    assert!(revealed(&t));
    assert!(t.on_battlefield(giant));
    assert_eq!(t.zone(bolt), Zone::Exile);
    // The Giant has left: the same.
    let Cloak {
        mut t, giant, bolt, ..
    } = cloak(2);
    move_to(&mut t, giant, Zone::Graveyard(P1));
    take(&mut t, true);
    t.resolve();
    assert!(revealed(&t));
    assert_eq!(t.zone(bolt), Zone::Exile);
    assert_eq!(t.zone(giant), Zone::Graveyard(P1));
    // P1 has hexproof (Aegis of the Gods: "You have hexproof."): no hand is revealed, no card of
    // it exiled, but the Giant can be.
    for take_it in [true, false] {
        let Cloak {
            mut t, giant, bolt, ..
        } = cloak(2);
        t.battlefield(P1, "Aegis of the Gods");
        t.answer_yes(P0, take_it);
        t.resolve();
        assert!(!revealed(&t));
        assert_eq!(t.zone(bolt), Zone::Hand(P1));
        assert_eq!(t.zone(giant) == Zone::Exile, take_it, "{}", t.dump_log());
    }
    // Both legal, but only a land card in the hand: the Giant is all there is to exile.
    let Cloak {
        mut t, giant, bolt, ..
    } = cloak(2);
    move_to(&mut t, bolt, Zone::Graveyard(P1));
    t.answer_yes(P0, true);
    let from = t.asked().len();
    t.resolve();
    assert_eq!(t.zone(giant), Zone::Exile);
    assert_eq!(t.asked().len(), from + 1);
    // No nonland card in the hand and no legal creature: the hand is revealed, and there is
    // nothing P0 may exile (CR 608.2d).
    let Cloak {
        mut t,
        giant,
        bolt,
        land,
        ..
    } = cloak(3);
    move_to(&mut t, bolt, Zone::Graveyard(P1));
    t.hand(P1, "Forest");
    give_control(&mut t, giant, P2);
    take(&mut t, true);
    let from = t.asked().len();
    t.resolve();
    assert!(revealed(&t));
    assert_eq!(t.asked().len(), from);
    assert!(t.on_battlefield(giant));
    assert_eq!(t.zone(land), Zone::Hand(P1));
    // Both illegal: nothing.
    let Cloak {
        mut t, giant, bolt, ..
    } = cloak(2);
    t.battlefield(P1, "Aegis of the Gods");
    move_to(&mut t, giant, Zone::Hand(P1));
    take(&mut t, true);
    t.resolve();
    assert!(!revealed(&t));
    assert_eq!(t.zone(bolt), Zone::Hand(P1));
    assert_eq!(t.g.exile.len(), 0);
}
