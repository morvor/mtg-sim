//! Rulings item rulings-oct26-4 — Merciful Mandate: "Untap all creatures you control. If it's a
//! combat phase, you may end the combat phase. (Remove all attackers and blockers from combat.
//! Exile all spells and abilities from the stack, including this spell.)" (CR 725.2). The
//! first tests of its rulings are in `tests/cards/combat_7.rs`; here are more situations.

use crate::r_oct26_1_common::e;
use crate::r_oct26_3_common::{FOE, YOU};
use crate::r_s01_common::{attack_with, custom_card};
use crate::r_s03_common::to_blockers;
use crate::r_s04_common::on_stack;
use crate::r_s08_common::is_tapped;
use crate::r_s10_common::{attacking, blocking};
use crate::r_s25_common::{abilities_from, cast_new};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::*;
use mtg_engine::*;

const MANDATE: &str = "Merciful Mandate";

/// `p` casts Merciful Mandate, and it resolves, ending the combat phase or not. Returns the
/// card.
fn mandate(t: &mut TestGame, p: PlayerId, end: bool) -> ObjectId {
    t.lands(p, "Plains", 2);
    let card = t.hand(p, MANDATE);
    t.cast(p, card).go();
    resolves(t, p, end);
    card
}

/// Both players pass, and the top of the stack resolves; `p` chooses to end the phase or not.
fn resolves(t: &mut TestGame, p: PlayerId, end: bool) {
    t.answer_yes(p, end);
    let active = t.g.turn.active;
    let other = if active == P0 { P1 } else { P0 };
    t.g.turn.passes = 0;
    t.g.turn.priority = Some(active);
    t.g.pass_priority(active);
    t.g.pass_priority(other);
}

/// The step in which a player next has priority, with the triggers put on the stack.
fn next_priority(t: &mut TestGame) -> Step {
    assert!(t.g.run_until(100, |g| g.turn.stage == Stage::Priority));
    t.settle();
    t.g.turn.step
}

/// P0's two attackers, P1's Wall blocking the first; in the declare blockers step.
fn combat() -> (TestGame, [ObjectId; 2], ObjectId) {
    let mut t = TestGame::new(2);
    let attackers = [
        t.battlefield(P0, "Craw Wurm"),
        t.battlefield(P0, "Hill Giant"),
    ];
    let wall = t.battlefield(P1, "Wall of Stone");
    to_blockers(
        &mut t,
        &attackers.map(|a| (a, FOE)),
        &[(wall, attackers[0])],
    );
    (t, attackers, wall)
}

#[test]
fn merciful_mandate_ends_the_combat_phase_step_by_step() {
    cr!("725.2b", "725.2c", "725.2d", "500.5a", "701.6a");
    ruling!(
        "Merciful Mandate",
        "Ending the combat phase this way means the following things happen in order: (1) All spells and abilities on the stack are exiled. This includes spells and abilities that can't be countered. (2) State-based actions are performed."
    );
    // The stack: Murk Dwellers' ability has resolved (+2/+0 until end of combat); a spell that
    // can't be countered, an ability, and the Mandate, cast by either player.
    for caster in [P0, P1] {
        let (mut t, attackers, wall) = combat();
        let bolted = t.battlefield(P0, "Grizzly Bears");
        let tapped = t.battlefield(P1, "Hill Giant");
        t.g.tap(tapped);
        crate::r_p023_common::unsick(&mut t, bolted);
        let effect = mtg_engine::ability::Effect::Modify {
            what: mtg_engine::ability::Sel::Target(0),
            mods: vec![mtg_engine::ability::Modification::ModifyPT(
                mtg_engine::ability::Value::c(2),
                mtg_engine::ability::Value::c(0),
            )],
            duration: mtg_engine::ability::Duration::EndOfCombat,
        };
        crate::r_s05_common::run_from(&mut t, P0, None, effect, &[e(attackers[1])]);
        assert_eq!(t.pt(attackers[1]), (5, 3));
        let decay = cast_new(&mut t, P0, "Abrupt Decay", &[e(bolted)]);
        let sorcerer = t.battlefield(P0, "Prodigal Sorcerer");
        t.activate(P0, sorcerer, 0, &[FOE]).unwrap();
        // State-based actions are performed during the process: the Bears have lethal damage.
        t.g.objects[bolted.0 as usize].damage = 2;
        let card = mandate(&mut t, caster, true);
        // Both spells were exiled, not countered (nor put into a graveyard).
        assert!(t.g.stack.is_empty());
        assert_eq!(t.zone(decay), Zone::Exile);
        assert_eq!(t.zone(card), Zone::Exile);
        assert!(t.in_graveyard(P0, "Grizzly Bears"));
        // The caster's creatures were untapped first.
        for id in attackers {
            assert_eq!(is_tapped(&t, id), caster == P1);
        }
        assert_eq!(is_tapped(&t, tapped), caster == P0);
        assert_eq!(next_priority(&mut t), Step::PostcombatMain);
        assert!(!attackers.iter().any(|a| attacking(&t, *a)) && !blocking(&t, wall));
        assert_eq!(t.pt(attackers[1]), (3, 3));
        // No damage was dealt, by the creatures or by the Sorcerer.
        assert_eq!((t.life(P0), t.life(P1)), (20, 20));
        assert_eq!(t.obj_now(wall).damage, 0);
        for step in [Step::CombatDamage, Step::EndOfCombat] {
            assert!(!t.g.turn.step_log.contains(&step));
        }
    }
}

#[test]
fn merciful_mandate_is_a_choice() {
    cr!("608.2d", "725.2g", "608.2n");
    // Declined in combat: the creatures are untapped, and combat goes on.
    let (mut t, attackers, wall) = combat();
    let card = mandate(&mut t, P0, false);
    assert!(!attackers.iter().any(|a| is_tapped(&t, *a)));
    assert!(attackers.iter().all(|a| attacking(&t, *a)));
    assert_eq!(t.zone(card), Zone::Graveyard(P0));
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 17);
    assert_eq!(t.obj_now(wall).damage, 6);
    // Outside combat nothing ends, and the card goes to the graveyard.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    t.g.tap(giant);
    cast_new(&mut t, P1, "Shock", &[YOU]);
    let from = t.asked().len();
    let card = mandate(&mut t, P0, true);
    // There's no choice to make.
    assert!(!(t.asked()[from..].iter()).any(|(_, d)| matches!(d, Decision::YesNo { .. })));
    assert!(!is_tapped(&t, giant));
    assert_eq!(t.zone(card), Zone::Graveyard(P0));
    assert_eq!(t.stack_len(), 1);
    assert_eq!(t.g.turn.step, Step::PrecombatMain);
}

#[test]
fn what_triggers_as_the_phase_ends_waits_for_the_next_phase() {
    cr!("725.2a", "725.2c", "725.2f", "603.3");
    ruling!(
        "Merciful Mandate",
        "If any triggered abilities trigger during this process, they're put onto the stack after the game skips to the appropriate phase or step."
    );
    // Doomed Traveler (1/1) has a damage on it: it dies while the phase ends, and its ability
    // is put on the stack in the main phase. Mesmeric Orb ("Whenever a permanent becomes
    // untapped, that permanent's controller mills a card.") triggered before the process
    // began, as the Mandate untapped the attackers: that ability ceases to exist.
    let (mut t, attackers, _) = combat();
    t.battlefield(P1, "Mesmeric Orb");
    let traveler = t.battlefield(P0, "Doomed Traveler");
    t.g.objects[traveler.0 as usize].damage = 1;
    let graveyard = t.graveyard_size(P0);
    mandate(&mut t, P0, true);
    assert!(!attackers.iter().any(|a| is_tapped(&t, *a)));
    assert!(!t.on_battlefield(traveler));
    assert!(t.g.stack.is_empty());
    assert_eq!(next_priority(&mut t), Step::PostcombatMain);
    assert_eq!(abilities_from(&t, traveler).len(), 1);
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!(crate::r_s01_common::tokens(&t, P0).len(), 1);
    assert_eq!(t.graveyard_size(P0), graveyard + 1);
    // Not ended, both would have been put on the stack at once.
    let (mut t, _, _) = combat();
    t.battlefield(P1, "Mesmeric Orb");
    mandate(&mut t, P0, false);
    t.settle();
    assert_eq!(on_stack(&t, "becomes untapped"), 2);
}

#[test]
fn abilities_that_trigger_at_end_of_combat_dont() {
    cr!("725.2e", "511.2", "603.7b");
    ruling!(
        "Merciful Mandate",
        "any \"at end of combat\" triggered abilities won't get the chance to trigger that combat because the end of combat step is skipped."
    );
    // Kjeldoran Frostbeast: "At end of combat, destroy all creatures blocking or blocked by
    // this creature." In the declare blockers step, and in the end of combat step itself, with
    // the ability on the stack or resolved.
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum When {
        Blockers,
        OnTheStack,
        Never,
    }
    for when in [When::Blockers, When::OnTheStack, When::Never] {
        let mut t = TestGame::new(2);
        let beast = t.battlefield(P0, "Kjeldoran Frostbeast");
        let wall = t.battlefield(P1, "Wall of Stone");
        to_blockers(&mut t, &[(beast, FOE)], &[(wall, beast)]);
        if when != When::Blockers {
            t.advance_to(P0, Step::EndOfCombat);
            t.settle();
            assert_eq!(abilities_from(&t, beast).len(), 1);
        }
        if when == When::Never {
            t.resolve_all();
        } else {
            mandate(&mut t, P1, true);
            assert_eq!(next_priority(&mut t), Step::PostcombatMain);
        }
        assert_eq!(t.stack_len(), 0);
        assert_eq!(t.on_battlefield(wall), when != When::Never, "{when:?}");
        assert!(t.on_battlefield(beast));
    }
    // A delayed ability (Glyph of Doom: "At this turn's next end of combat, destroy all
    // creatures that were blocked by target Wall this turn.") triggers at the end of the turn's
    // next combat phase if there is one.
    let (mut t, attackers, wall) = combat();
    cast_new(&mut t, P1, "Glyph of Doom", &[e(wall)]);
    t.resolve_all();
    mandate(&mut t, P1, true);
    assert_eq!(next_priority(&mut t), Step::PostcombatMain);
    assert!(t.on_battlefield(attackers[0]));
    cast_new(&mut t, P0, "Relentless Assault", &[]);
    t.resolve_all();
    t.advance_to(P0, Step::EndOfCombat);
    t.resolve_all();
    assert!(!t.on_battlefield(attackers[0]) && t.on_battlefield(attackers[1]));
}

#[test]
fn the_phase_after_an_ended_combat_phase() {
    cr!("725.2d", "500.8", "505.1a", "500.11", "614.10");
    ruling!(
        "Merciful Mandate",
        "(In some unusual cases involving additional combats and main phases, the game may skip straight to the next combat, a third or subsequent postcombat main phase, or the end step.)"
    );
    let end = |t: &mut TestGame| {
        mandate(t, P1, true);
        next_priority(t)
    };
    // The next combat: Aurelia's first attack adds a combat phase right after this one.
    let mut t = TestGame::new(2);
    let aurelia = t.battlefield(P0, "Aurelia, the Warleader");
    attack_with(&mut t, &[(aurelia, FOE)]);
    t.resolve_all();
    assert_eq!(end(&mut t), Step::BeginningOfCombat);
    assert_eq!(t.g.turn.combat_phases, 2);
    // ... and ending that one leads to the main phase.
    attack_with(&mut t, &[(aurelia, FOE)]);
    assert_eq!(end(&mut t), Step::PostcombatMain);
    // A later main phase: Relentless Assault, "an additional combat phase followed by an
    // additional main phase".
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Craw Wurm");
    t.advance_to(P0, Step::PostcombatMain);
    cast_new(&mut t, P0, "Relentless Assault", &[]);
    t.resolve_all();
    t.advance_to(P0, Step::BeginningOfCombat);
    assert_eq!(end(&mut t), Step::PostcombatMain);
    assert_eq!(t.g.turn.main_phases, 3);
    // The end step: Full Throttle in the second main phase, "After this main phase, there are
    // two additional combat phases."
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P0, "Craw Wurm");
    t.advance_to(P0, Step::PostcombatMain);
    cast_new(&mut t, P0, "Full Throttle", &[]);
    t.resolve_all();
    t.advance_to(P0, Step::BeginningOfCombat);
    assert_eq!(end(&mut t), Step::BeginningOfCombat);
    t.resolve_all();
    attack_with(&mut t, &[(wurm, FOE)]);
    assert_eq!(end(&mut t), Step::End);
    assert_eq!(t.life(P1), 20);
}

#[test]
fn a_skipped_main_phase_after_the_ended_combat_phase() {
    cr!("725.2d", "614.10", "614.1b", "513.1", "514.1");
    ruling!(
        "Merciful Mandate",
        "In the rare case that the second main phase is skipped, the game skips to the end step of the ending phase. If that step is also skipped, the game skips straight to the turn's cleanup step."
    );
    // P1's Fatespinner: P0 "skips each instance of the chosen step or phase this turn", the
    // main phase. Kes's ability ("At the beginning of your end step, ...") triggers in the end
    // step, unless an effect skips that too.
    for skip_end in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Fatespinner");
        let kes = t.battlefield(P0, "Kes, Evolving Telepath");
        let wurm = t.battlefield(P0, "Craw Wurm");
        if skip_end {
            let def = custom_card(
                "No Tomorrow",
                "Enchantment",
                "{W}",
                None,
                "Players skip their end steps.",
            );
            t.custom(P1, def, Zone::Battlefield);
        }
        t.set_step(P1, Step::End);
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        t.advance_to(P0, Step::BeginningOfCombat);
        attack_with(&mut t, &[(wurm, FOE)]);
        mandate(&mut t, P1, true);
        if skip_end {
            // Straight to the cleanup step, then P1's turn. (No player gets priority in it.)
            let turn = t.g.turn.number;
            let mut steps = vec![];
            while t.g.turn.number == turn {
                steps = t.g.turn.step_log.clone();
                t.g.advance();
            }
            assert!(!steps.contains(&Step::End) && !steps.contains(&Step::PostcombatMain));
            assert_eq!(steps.last(), Some(&Step::Cleanup));
            assert_eq!(t.counters(kes, counters::TIME), 0);
        } else {
            assert_eq!(next_priority(&mut t), Step::End);
            assert_eq!(abilities_from(&t, kes).len(), 1);
        }
        assert_eq!(t.life(P1), 20);
    }
}
