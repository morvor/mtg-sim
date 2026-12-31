//! Rulings item rulings-oct26-4 — situations next to the rulings of Star Trek Commander's
//! cards: draws that can't happen or that two effects would replace (Pavel Chekov), shield
//! counters and phased-out creatures (Join the Collective), tokens, commanders and back faces
//! that are exiled for a while (Temporal Tribulation), phasing (Spock, Collective Override),
//! and two copies of Right of Vengeance.

use crate::r_oct26_1_common::e;
use crate::r_oct26_3_common::YOU;
use crate::r_p114_common::{commander_game_n, commander_on_battlefield};
use crate::r_p143_common::set_library;
use crate::r_s01_common::{attack_with, tokens, with_subtype};
use crate::r_s03_common::respond;
use crate::r_s04_common::{add_mana, top_of_stack};
use crate::r_s05_common::enter;
use crate::r_s06_common::attach_new;
use crate::r_s17_common::{enter_transformed, token_copy};
use crate::r_s25_common::{cast_new, lands_for_cost};
use crate::r_s26_common::modes_on_stack;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keyword_impls::{phase_in, phase_out};
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const CHEKOV: &str = "Pavel Chekov, First Posting";

fn hand(t: &TestGame) -> Vec<String> {
    let mut names: Vec<String> = (t.g.players[0].hand.iter())
        .map(|id| t.obj(*id).chars.name.to_string())
        .collect();
    names.sort();
    names
}

/// How often P0 was asked whether to replace a draw.
fn asked_to_replace(t: &TestGame) -> usize {
    (t.asked().iter())
        .filter(|(p, k)| *p == P0 && matches!(k, Decision::YesNo { .. }))
        .count()
}

/// Narset: "Each opponent can't draw more than one card each turn." A draw that can't happen
/// can't be replaced (614.17c), and a replaced draw isn't one of the cards drawn.
#[test]
fn chekov_cant_replace_a_draw_that_cant_happen() {
    cr!("614.17c", "614.6", "121.2");
    let top = ["Forest", "Shock", "Mountain", "Sol Ring", "Island"];
    // The first of three draws happens: the others can't.
    let mut t = TestGame::new(2);
    t.battlefield(P0, CHEKOV);
    t.battlefield(P1, "Narset, Parter of Veils");
    set_library(&mut t, P0, &top);
    respond(&mut t, P0, |_, d| match d {
        Decision::YesNo { .. } => Some(Answer::Bool(false)),
        _ => None,
    });
    t.g.draw_cards(P0, 3);
    t.settle();
    assert_eq!(hand(&t), ["Forest"]);
    assert_eq!(asked_to_replace(&t), 1);
    // All three are replaced: no card was drawn, and the fourth draw happens. The fifth can't.
    let mut t = TestGame::new(2);
    t.battlefield(P0, CHEKOV);
    t.battlefield(P1, "Narset, Parter of Veils");
    set_library(&mut t, P0, &top);
    for _ in 0..3 {
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::Option, Answer::Index(0));
    }
    t.g.draw_cards(P0, 3);
    t.settle();
    assert_eq!(hand(&t), ["Forest", "Island", "Mountain"]);
    t.answer_yes(P0, false);
    t.g.draw_cards(P0, 1);
    t.settle();
    assert_eq!(t.hand_size(P0), 4);
    let asked = asked_to_replace(&t);
    t.g.draw_cards(P0, 1);
    t.settle();
    assert_eq!((t.hand_size(P0), asked_to_replace(&t)), (4, asked));
}

/// The answer that applies the replacement effect of the permanent with this name first.
fn named(d: &Decision, name: &str) -> Option<Answer> {
    match d {
        Decision::ChooseReplacement { options } => {
            let found = options.iter().position(|o| o.contains(name));
            assert!(found.is_some(), "{name}: {options:?}");
            found.map(Answer::Index)
        }
        _ => None,
    }
}

/// Alhammarret's Archive: "If you would draw a card except the first one you draw in each of
/// your draw steps, draw two cards instead." The player who would draw chooses the order.
#[test]
fn chekov_and_a_doubled_draw() {
    cr!("616.1", "616.1f", "614.5", "121.6b");
    for first in ["Chekov", "Archive"] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, CHEKOV);
        t.battlefield(P0, "Alhammarret's Archive");
        set_library(
            &mut t,
            P0,
            &["Shock", "Forest", "Grizzly Bears", "Mountain", "Sol Ring"],
        );
        // Chekov's effect replaces the first draw it could, with a land card, and no other.
        t.answer_yes(P0, true);
        t.answer_yes(P0, false);
        t.answer(P0, DecisionKind::Option, Answer::Index(0));
        match first {
            "Chekov" => respond(&mut t, P0, |_, d| named(d, "Chekov")),
            _ => respond(&mut t, P0, |_, d| named(d, "Archive")),
        }
        t.g.draw_cards(P0, 1);
        t.settle();
        // Chekov's first: the draw is gone, with nothing to double. The Archive's first: two
        // draws, of which Chekov replaces the first; the other takes the Bears.
        let expected: &[&str] = match first {
            "Chekov" => &["Forest"],
            _ => &["Forest", "Grizzly Bears"],
        };
        assert_eq!(hand(&t), expected, "{first}");
    }
}

/// "If this permanent would be destroyed, instead remove a shield counter from it" (122.1c),
/// and a phased-out creature isn't among "all creatures".
#[test]
fn join_the_collective_and_creatures_it_doesnt_reach() {
    cr!("122.1c", "702.26b", "614.6");
    let mut t = TestGame::new(2);
    let shielded = t.battlefield(P1, "Hill Giant");
    cast_new(&mut t, P1, "Boon of Safety", &[e(shielded)]);
    t.resolve_all();
    assert_eq!(t.counters(shielded, "shield"), 1);
    let gone = t.battlefield(P1, "Grizzly Bears");
    phase_out(&mut t.g, vec![gone]);
    t.battlefield(P0, "Grizzly Bears");
    cast_new(&mut t, P0, "Join the Collective", &[]);
    t.resolve_all();
    assert!(t.on_battlefield(shielded));
    assert_eq!(t.counters(shielded, "shield"), 0);
    assert_eq!(t.obj_now(gone).zone, Zone::Battlefield);
    assert_eq!(with_subtype(&t, P0, "Borg").len(), 1);
}

/// "Return those cards": a token isn't a card (and has ceased to exist), and a commander that
/// was moved from exile isn't found any more. A double-faced card comes back front face up.
#[test]
fn what_temporal_tribulation_brings_back() {
    cr!("111.7", "603.7c", "903.9a", "712.11", "400.7");
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Case {
        Token,
        Commander,
        CommanderStays,
        BackFace,
    }
    for case in [
        Case::Token,
        Case::Commander,
        Case::CommanderStays,
        Case::BackFace,
    ] {
        let mut t = commander_game_n(2);
        let ring = t.battlefield(P0, "Sol Ring");
        let id = match case {
            Case::Token => {
                let giant = t.battlefield(P1, "Hill Giant");
                token_copy(&mut t, P0, giant)[0]
            }
            Case::Commander | Case::CommanderStays => {
                t.answer_yes(P0, case == Case::Commander);
                commander_on_battlefield(&mut t, P0, "Isamaru, Hound of Konda")
            }
            Case::BackFace => enter_transformed(&mut t, P0, "Delver of Secrets"),
        };
        lands_for_cost(&mut t, P0, "Temporal Tribulation");
        let card = t.hand(P0, "Temporal Tribulation");
        t.answer_targets(P0, &[e(id), e(ring)]);
        t.cast(P0, card).go();
        t.resolve_all();
        assert!(!t.on_battlefield(ring) && !t.on_battlefield(id));
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert!(t.on_battlefield(ring), "{case:?}");
        match case {
            Case::Token => assert!(tokens(&t, P0).is_empty()),
            Case::Commander => assert_eq!(t.zone(id), Zone::Command),
            Case::CommanderStays => assert!(t.on_battlefield(id)),
            Case::BackFace => {
                assert!(t.on_battlefield(id));
                assert_eq!(&*t.obj_now(id).chars.name, "Delver of Secrets");
            }
        }
    }
}

/// Phasing in isn't entering the battlefield (702.26d), and a phased-out permanent isn't there
/// to be counted; one that entered this turn, and phased out and in since, is.
#[test]
fn spock_and_permanents_that_phase() {
    cr!("702.26b", "702.26d");
    let mut t = TestGame::new(2);
    let spock = t.battlefield(P0, "Spock, Voice of Reason");
    let old = t.battlefield(P0, "Hill Giant");
    t.advance_to(P1, Step::Upkeep);
    phase_out(&mut t.g, vec![old]);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(t.on_battlefield(old));
    let away = enter(&mut t, P0, "Grizzly Bears");
    let back = enter(&mut t, P0, "Memnite");
    phase_out(&mut t.g, vec![away, back]);
    phase_in(&mut t.g, back);
    add_mana(&mut t, P0, ManaType::C, 2);
    t.activate(P0, spock, 0, &[]).unwrap();
    let before = t.hand_size(P0);
    t.resolve_all();
    assert_eq!(t.hand_size(P0) - before, 1);
}

/// A phased-out commander isn't one its player controls, and an attacker that phased out is
/// no longer attacking. Every player's attackers count, with those put onto the battlefield
/// attacking.
#[test]
fn collective_override_counts_what_attacks_now() {
    cr!("702.26b", "506.4", "508.4", "608.2h");
    for phased in [false, true] {
        let mut t = commander_game_n(2);
        let commander = commander_on_battlefield(&mut t, P0, "Isamaru, Hound of Konda");
        let attackers = [
            t.battlefield(P1, "Grizzly Bears"),
            t.battlefield(P1, "Hill Giant"),
            // "Whenever Hero of Bladehold attacks, create two 1/1 white Soldier creature
            // tokens that are tapped and attacking."
            t.battlefield(P1, "Hero of Bladehold"),
        ];
        t.set_step(P1, Step::BeginningOfCombat);
        attack_with(&mut t, &attackers.map(|a| (a, YOU)));
        t.resolve_all();
        if phased {
            phase_out(&mut t.g, vec![commander]);
        }
        lands_for_cost(&mut t, P0, "Collective Override");
        let card = t.hand(P0, "Collective Override");
        t.cast(P0, card).modes(&[0, 1]).go();
        let spell = top_of_stack(&t);
        assert_eq!(modes_on_stack(&t, spell).len(), if phased { 1 } else { 2 });
        phase_out(&mut t.g, vec![attackers[0]]);
        let hand = t.hand_size(P0);
        t.resolve_all();
        // The Giant, the Hero and the two Soldiers.
        let borg = with_subtype(&t, P0, "Borg").len();
        let drawn = t.hand_size(P0) - hand;
        if phased {
            assert_eq!(borg + drawn, 4);
        } else {
            assert_eq!((borg, drawn), (4, 4));
        }
    }
}

/// Each Right of Vengeance triggers. The second finds nothing to destroy, and an indestructible
/// creature isn't destroyed: the token comes anyway.
#[test]
fn two_rights_of_vengeance() {
    cr!("603.2", "608.2d", "702.12b", "101.3");
    for indestructible in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        if indestructible {
            attach_new(&mut t, P1, "Darksteel Plate", e(bears));
        }
        t.set_step(P1, Step::BeginningOfCombat);
        for _ in 0..2 {
            cast_new(&mut t, P0, "Right of Vengeance", &[]);
            t.resolve_all();
        }
        attack_with(&mut t, &[(bears, YOU)]);
        t.advance_to(P1, Step::CombatDamage);
        t.settle();
        assert_eq!(t.stack_len(), 2);
        t.resolve_all();
        assert_eq!(t.on_battlefield(bears), indestructible);
        assert_eq!(with_subtype(&t, P0, "Klingon").len(), 2);
    }
}
