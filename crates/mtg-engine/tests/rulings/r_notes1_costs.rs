//! Notes on Marvel Super Heroes (item rulings-notes-1): power-up abilities (CR 702.193) and
//! spells cast using teamwork (CR 702.194).

use crate::r_notes1_common::*;
use crate::r_s01_common::{attack_with, supported};
use crate::r_s02_common::{can_activate, destroy};
use crate::r_s06_common::give_control;
use crate::r_s25_common::{cast_new, spell_copies};
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

// --- Power-up ------------------------------------------------------------------------------

/// Whether `p` can pay for the first activated ability of `id` with exactly `mana`.
fn payable(t: &mut TestGame, p: PlayerId, id: ObjectId, mana: &str) -> bool {
    only_mana(t, p, mana);
    let ok = can_activate(t, p, id);
    only_mana(t, p, "");
    ok
}

#[test]
fn power_up_costs_less_by_the_permanents_mana_cost_the_turn_it_enters() {
    cr!("702.193a", "702.193b", "118.7");
    release_note!("Captain Marvel, Earth's Protector", "c7803cc3");
    release_note!("Captain Marvel, Earth's Protector", "cf0ec706");
    // Captain Marvel ({3}{W}{W}), "Power-up — {5}{W}{W}": {2} the turn she enters. Aerial
    // Doombot ({U}), "Power-up — {5}{U}": {5}, the {U} being gone.
    for (name, now, enough, short, later) in [
        ("Captain Marvel, Earth's Protector", 2, "CC", "C", "CCCCCWW"),
        ("Aerial Doombot", 5, "CCCCC", "CCCC", "CCCCCU"),
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        let id = t.enter(P0, name);
        assert!(!payable(&mut t, P0, id, short), "{name}");
        assert!(payable(&mut t, P0, id, enough), "{name}");
        rich(&mut t, P0);
        let before = mana_left(&t, P0);
        t.activate(P0, id, 0, &[]).unwrap();
        assert_eq!(before - mana_left(&t, P0), now, "{name}");
        t.resolve_all();
        assert!(plus1(&t, id) > 0, "{name}");
        // Only once, this turn and on later ones.
        rich(&mut t, P0);
        assert!(!can_activate(&mut t, P0, id), "{name}");
        t.advance_to(P1, Step::PrecombatMain);
        rich(&mut t, P0);
        assert!(!can_activate(&mut t, P0, id), "{name}");
        // One that entered on an earlier turn: the whole cost.
        let mut t = TestGame::new(2);
        let id = old(&mut t, P0, name);
        assert!(!payable(&mut t, P0, id, &later[1..]), "{name}");
        assert!(payable(&mut t, P0, id, later), "{name}");
    }
}

#[test]
fn power_up_looks_at_whether_the_permanent_entered_not_at_whose_turn_or_control() {
    cr!("702.193a", "602.5b");
    release_note!("Captain Marvel, Earth's Protector", "c7803cc3");
    const MARVEL: &str = "Captain Marvel, Earth's Protector";
    // Cast with flash on the opponent's turn: she entered this turn.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::End);
    cast_rich(&mut t, P0, MARVEL, &[]);
    t.resolve_all();
    let marvel = t.named_on_battlefield(MARVEL)[0];
    assert!(payable(&mut t, P0, marvel, "CC"));
    // The turn after, she didn't.
    t.advance_to(P0, Step::PrecombatMain);
    assert!(!payable(&mut t, P0, marvel, "CCCCCC"));
    assert!(payable(&mut t, P0, marvel, "CCCCCWW"));
    // A permanent that only changed controllers this turn didn't enter this turn, and one
    // whose power-up was activated stays that object for its new controller.
    let mut t = TestGame::new(2);
    let theirs = old(&mut t, P1, MARVEL);
    give_control(&mut t, theirs, P0);
    assert!(!payable(&mut t, P0, theirs, "CCCCCC"));
    rich(&mut t, P0);
    t.activate(P0, theirs, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(plus1(&t, theirs), 1);
    assert_eq!(t.counters(theirs, "indestructible"), 1);
    give_control(&mut t, theirs, P1);
    rich(&mut t, P1);
    assert!(!can_activate(&mut t, P1, theirs));
}

#[test]
fn a_power_up_ability_whose_targets_are_all_illegal_is_used_up() {
    cr!("608.2b", "702.193a", "115.6");
    release_note!("Captain Marvel, Earth's Protector", "463bf764");
    // Extremis Elite: "Put two +1/+1 counters on this creature. It deals 1 damage to any
    // target." Abomination: "Put a +1/+1 counter on Abomination. He fights up to one target
    // creature an opponent controls."
    for (name, optional) in [
        ("Extremis Elite", false),
        ("Abomination, Terrifying Titan", true),
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        // Captain Marvel stands by: her own power-up ability isn't used up.
        let marvel = old(&mut t, P0, "Captain Marvel, Earth's Protector");
        let id = old(&mut t, P0, name);
        let bears = t.battlefield(P1, "Grizzly Bears");
        rich(&mut t, P0);
        t.activate(P0, id, 0, &[e(bears)]).unwrap();
        destroy(&mut t, bears);
        t.resolve_all();
        assert_eq!(plus1(&t, id), 0, "{name}");
        rich(&mut t, P0);
        assert!(!can_activate(&mut t, P0, id), "{name}");
        assert!(can_activate(&mut t, P0, marvel));
        // With no target chosen for "up to one", it resolves.
        if optional {
            let mut t = TestGame::new(2);
            let id = old(&mut t, P0, name);
            t.battlefield(P1, "Grizzly Bears");
            rich(&mut t, P0);
            t.answer_targets(P0, &[]);
            t.activate(P0, id, 0, &[]).unwrap();
            t.resolve_all();
            assert_eq!(plus1(&t, id), 1, "{name}");
            assert_eq!(t.obj_now(id).damage, 0, "{name}");
        }
    }
}

#[test]
fn a_power_up_ability_without_targets_does_what_it_can_once_its_source_is_gone() {
    cr!("608.2h", "115.10a");
    release_note!("Bold Biochemist", "cdb0519d");
    supported("Bold Biochemist");
    // "Put a +1/+1 counter on this creature and draw two cards."
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let chemist = old(&mut t, P0, "Bold Biochemist");
        rich(&mut t, P0);
        t.activate(P0, chemist, 0, &[]).unwrap();
        assert!(abilities(&t)[0].1.is_empty());
        if gone {
            destroy(&mut t, chemist);
        }
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + 2);
        assert_eq!(plus1(&t, chemist), u32::from(!gone));
    }
}

#[test]
fn hulk_reduces_only_the_generic_mana_of_a_power_up_cost() {
    cr!("118.7", "118.7c", "702.193b");
    release_note!("Hulk, Gamma Goliath", "08ea0911");
    supported("Hulk, Gamma Goliath");
    // "Power-up abilities of other creatures you control cost {3} less to activate."
    // Ultron Drone's {6} becomes {3}; a power-up ability with only colored mana costs all of it.
    let colors = crate::r_s01_common::custom_card(
        "Five Alarm",
        "Creature — Human Hero",
        "{W}{U}{B}{R}{G}",
        Some((2, 2)),
        "Power-up — {W}{U}{B}{R}{G}: Put a +1/+1 counter on this creature.",
    );
    let mut t = TestGame::new(2);
    let hulk = old(&mut t, P0, "Hulk, Gamma Goliath");
    let drone = old(&mut t, P0, "Ultron Drone");
    let five = t.custom(P0, colors, mtg_engine::object::Zone::Battlefield);
    t.g.objects[five.0 as usize].entered_turn = 1;
    assert!(payable(&mut t, P0, drone, "CCC"));
    assert!(!payable(&mut t, P0, drone, "CC"));
    assert!(payable(&mut t, P0, five, "WUBRG"));
    assert!(!payable(&mut t, P0, five, "WUBR"));
    assert!(!payable(&mut t, P0, five, "WUBRC"));
    // His own ({6}{R}{G}) isn't reduced.
    assert!(payable(&mut t, P0, hulk, "CCCCCCRG"));
    assert!(!payable(&mut t, P0, hulk, "CCCCCRG"));
}

// --- Teamwork ------------------------------------------------------------------------------

const STRIKE: &str = "Helicarrier Strike";

/// P1's 5/5 attacks P0, who has two 2/2s and a 1/1 and can block. Returns P1's attacker and
/// P0's creatures.
fn under_attack(t: &mut TestGame) -> (ObjectId, [ObjectId; 3]) {
    supported(STRIKE);
    let attacker = t.battlefield(P1, "Rumbling Baloth");
    let mine = [
        t.battlefield(P0, "Grizzly Bears"),
        t.battlefield(P0, "Grizzly Bears"),
        t.battlefield(P0, "Llanowar Elves"),
    ];
    t.g.turn.number = 2;
    t.set_step(P1, Step::BeginningOfCombat);
    attack_with(t, &[(attacker, Entity::Player(P0))]);
    (attacker, mine)
}

/// The optional costs offered since decision `from`: (name, repeatable).
fn optional_costs(t: &TestGame, from: usize) -> Vec<(String, bool)> {
    t.offered_since(from)
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::OptionalCost {
                name, repeatable, ..
            } => Some((name, repeatable)),
            _ => None,
        })
        .collect()
}

/// P0 casts Helicarrier Strike at `target`, tapping `team` for teamwork (if not empty).
fn strike(t: &mut TestGame, target: ObjectId, team: &[ObjectId]) -> ObjectId {
    let card = t.hand(P0, STRIKE);
    rich(t, P0);
    if !team.is_empty() {
        let team: Vec<Entity> = team.iter().map(|c| e(*c)).collect();
        t.answer_choose(P0, &team);
    }
    t.cast(P0, card)
        .kicked(!team.is_empty())
        .target(target)
        .go()
}

#[test]
fn a_spell_whose_teamwork_cost_was_paid_was_cast_using_teamwork_and_only_once() {
    cr!("702.194a", "702.194b", "601.2b");
    release_note!("Helicarrier Strike", "87b341db");
    release_note!("Helicarrier Strike", "0128d9e7");
    // "Helicarrier Strike deals 2 damage to target attacking or blocking creature. If this
    // spell was cast using teamwork, it deals 4 damage to that creature instead."
    let mut t = TestGame::new(2);
    let (attacker, _) = under_attack(&mut t);
    strike(&mut t, attacker, &[]);
    t.resolve_all();
    assert_eq!(t.obj_now(attacker).damage, 2);
    // Tapping creatures with power enough for two payments is one payment.
    for n in [1, 3] {
        let mut t = TestGame::new(2);
        let (attacker, mine) = under_attack(&mut t);
        // Air Elemental is a 4/4: another toughness keeps the damage on it.
        grow(&mut t, P1, attacker, 1);
        let from = t.asked().len();
        strike(&mut t, attacker, &mine[..n]);
        let offered = optional_costs(&t, from);
        assert_eq!(offered.len(), 1, "{offered:?}");
        assert!(!offered[0].1, "{offered:?}");
        for (i, c) in mine.iter().enumerate() {
            assert_eq!(tapped(&t, *c), i < n);
        }
        t.resolve_all();
        assert_eq!(t.obj_now(attacker).damage, 4);
    }
}

#[test]
fn a_permanent_with_teamwork_put_onto_the_battlefield_has_no_cost_to_pay() {
    cr!("702.194a", "601.2b");
    release_note!("Helicarrier Strike", "590fde82");
    supported("Quantum Reduction");
    // Quantum Reduction (an Aura with teamwork 2), returned from the graveyard by an effect.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let wurm = t.battlefield(P1, "Craw Wurm");
    let aura = t.graveyard(P0, "Quantum Reduction");
    let from = t.asked().len();
    t.answer_choose(P0, &[e(wurm)]);
    let moved = crate::r_s05_common::move_to(&mut t, aura, mtg_engine::object::Zone::Battlefield);
    let aura = moved.expect("it entered");
    assert_eq!(t.obj_now(aura).attached_to, Some(e(wurm)));
    assert_eq!(optional_costs(&t, from), vec![]);
    assert!(!tapped(&t, bears));
    let paid = |t: &TestGame, id| t.obj_now(id).cast.as_ref().map(|c| c.paid.clone());
    assert!(paid(&t, aura).unwrap_or_default().is_empty());
    // Cast, it offers the cost, and the permanent remembers it.
    let spell = t.hand(P0, "Quantum Reduction");
    rich(&mut t, P0);
    t.cast(P0, spell).kicked(true).target(wurm).go();
    assert!(tapped(&t, bears));
    t.resolve_all();
    assert!(!paid(&t, spell).unwrap_or_default().is_empty());
}

#[test]
fn a_copy_of_a_spell_cast_using_teamwork_was_too() {
    cr!("707.10", "707.2", "702.194b");
    release_note!("Helicarrier Strike", "fb759aa5");
    for teamwork in [false, true] {
        let mut t = TestGame::new(2);
        let (attacker, mine) = under_attack(&mut t);
        grow(&mut t, P1, attacker, 5);
        let team: &[ObjectId] = if teamwork { &mine[..1] } else { &[] };
        let spell = strike(&mut t, attacker, team);
        // The opponent copies it: nobody's creatures are tapped for the copy.
        let from = t.asked().len();
        let theirs = t.battlefield(P1, "Grizzly Bears");
        cast_new(&mut t, P1, "Twincast", &[e(spell)]);
        t.answer_yes(P1, false);
        t.resolve();
        let copy = spell_copies(&t);
        assert_eq!(copy.len(), 1);
        assert_eq!(optional_costs(&t, from), vec![]);
        assert!(!tapped(&t, theirs) && !tapped(&t, mine[1]));
        t.resolve();
        let each = if teamwork { 4 } else { 2 };
        assert_eq!(t.obj_now(attacker).damage, each);
        t.resolve();
        assert_eq!(t.obj_now(attacker).damage, 2 * each);
    }
}

#[test]
fn a_creature_that_just_arrived_can_be_tapped_for_teamwork() {
    cr!("702.194a", "302.6");
    release_note!("Helicarrier Strike", "016a553a");
    let mut t = TestGame::new(2);
    let (attacker, mine) = under_attack(&mut t);
    grow(&mut t, P1, attacker, 1);
    for c in mine {
        t.g.tap(c);
    }
    let new = t.battlefield_sick(P0, "Hill Giant");
    strike(&mut t, attacker, &[new]);
    assert!(tapped(&t, new));
    t.resolve_all();
    assert_eq!(t.obj_now(attacker).damage, 4);
}

#[test]
fn a_creature_tapped_for_teamwork_goes_on_attacking_or_blocking() {
    cr!("506.4b", "509.1g", "510.1c", "702.194a");
    release_note!("Helicarrier Strike", "42770491");
    // Attacking: Serra Angel (vigilance, 4/4) attacks untapped, is tapped for teamwork while
    // the Strike kills the blocker, and stays attacking.
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P0, "Serra Angel");
    let elves = t.battlefield(P0, "Llanowar Elves");
    let bears = t.battlefield(P1, "Grizzly Bears");
    attack_with(
        &mut t,
        &[(angel, Entity::Player(P1)), (elves, Entity::Player(P1))],
    );
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(bears, elves)]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    assert!(!tapped(&t, angel));
    strike(&mut t, bears, &[angel]);
    assert!(tapped(&t, angel));
    assert!(t.g.is_attacking(angel));
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 16);
    // Blocking: tapped for teamwork, the Bears still block and still deal their damage.
    let mut t = TestGame::new(2);
    let (attacker, mine) = under_attack(&mut t);
    grow(&mut t, P1, attacker, 3);
    t.answer(
        P0,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(mine[0], attacker)]),
    );
    t.advance_to(P1, Step::DeclareBlockers);
    strike(&mut t, attacker, &[mine[0]]);
    assert!(tapped(&t, mine[0]));
    assert!(t.g.is_blocking(mine[0]));
    t.resolve_all();
    assert_eq!(t.obj_now(attacker).damage, 4);
    t.advance_to(P1, Step::EndOfCombat);
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.obj_now(attacker).damage, 6);
}

#[test]
fn a_spell_cast_for_free_can_use_teamwork() {
    cr!("118.9d", "601.2b", "702.194a");
    release_note!("Helicarrier Strike", "1db42b7b");
    let mut t = TestGame::new(2);
    let (attacker, mine) = under_attack(&mut t);
    grow(&mut t, P1, attacker, 1);
    t.battlefield(P0, "Omniscience");
    let card = t.hand(P0, STRIKE);
    assert_eq!(mana_left(&t, P0), 0);
    let free = crate::r_s07_common::cast_methods(&mut t, P0, card)
        .into_iter()
        .find(|m| *m != CastMethod::Keyword(KeywordKind::Teamwork) && *m != CastMethod::Normal)
        .expect("castable for free");
    t.answer_choose(P0, &[e(mine[0])]);
    t.cast(P0, card)
        .method(free)
        .kicked(true)
        .target(attacker)
        .go();
    assert!(tapped(&t, mine[0]));
    t.resolve_all();
    assert_eq!(t.obj_now(attacker).damage, 4);
}

#[test]
fn blinked_a_permanent_has_a_new_power_up_ability_at_the_reduced_cost() {
    cr!("702.193a", "400.7");
    release_note!("Captain Marvel, Earth's Protector", "c7803cc3");
    // Blinked, she is a new permanent that entered this turn: reduced, and not yet used.
    let mut t = TestGame::new(2);
    let marvel = old(&mut t, P0, "Captain Marvel, Earth's Protector");
    rich(&mut t, P0);
    t.activate(P0, marvel, 0, &[]).unwrap();
    t.resolve_all();
    cast_rich(&mut t, P0, "Cloudshift", &[e(marvel)]);
    t.resolve_all();
    let again = t.g.current(marvel);
    assert_ne!(again, marvel);
    assert!(payable(&mut t, P0, again, "CC"));
}
