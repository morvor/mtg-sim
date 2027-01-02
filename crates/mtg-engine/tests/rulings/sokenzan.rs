//! Sokenzan ("Whenever chaos ensues, untap all creatures that attacked this turn. If it's a
//! main phase, there is an additional combat phase after this phase, followed by an
//! additional main phase.") and Valor's Reach, whose chaos ability adds the same phases.

use crate::r_s02_common::can_attack;
use crate::r_s19_common::{chaos, planechase_game, start_planar_deck};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::*;

/// The game goes on until the `n`th time `step` begins this turn, and the active player
/// has priority in it.
fn to_nth(t: &mut TestGame, step: Step, n: usize) {
    let turn = t.g.turn.number;
    let ok = t.g.run_until(10_000, |g| {
        g.turn.number != turn
            || (g.turn.step == step
                && g.turn.stage == Stage::Priority
                && g.turn.step_log.iter().filter(|s| **s == step).count() == n)
    });
    assert!(ok && t.g.turn.number == turn, "no {step:?} #{n} this turn");
}

/// The combat phases and postcombat main phases of the rest of this turn, in order: the
/// first step of each.
fn phases_left(t: &mut TestGame) -> Vec<Step> {
    let turn = t.g.turn.number;
    let from = t.g.turn.step_log.len();
    let mut log = Vec::new();
    for _ in 0..1000 {
        t.g.advance();
        if t.g.turn.number != turn {
            break;
        }
        log = t.g.turn.step_log[from..].to_vec();
    }
    log.retain(|s| {
        matches!(
            s,
            Step::PrecombatMain | Step::BeginningOfCombat | Step::PostcombatMain
        )
    });
    log
}

fn attack_with(t: &mut TestGame, id: ObjectId) {
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(id, Entity::Player(P1))]),
    );
}

#[test]
fn chaos_twice_in_one_main_phase_untaps_at_once_and_adds_two_combats() {
    cr!("500.8", "505.1a", "311.7", "608.2c");
    ruling!(
        "Sokenzan",
        "If you roll {CHAOS} twice in the same main phase, two new combat phases will be created. However, all creatures that attacked this turn untap as the chaos abilities resolve, not as the combat phases start. Any creature that attacks in the second combat phase will remain tapped during the third combat phase (unless you roll {CHAOS} again)."
    );
    let mut t = planechase_game(2);
    start_planar_deck(&mut t, P0, &["Sokenzan"]);
    assert!(card("Sokenzan").faces[0].unsupported.is_empty());
    // "All creatures get +1/+1 and have haste."
    let giant = t.battlefield_sick(P0, "Hill Giant");
    let idle = t.battlefield(P0, "Grizzly Bears");
    t.g.recompute();
    assert_eq!(t.pt(giant), (4, 4));
    t.set_step(P0, Step::PrecombatMain);
    attack_with(&mut t, giant);
    to_nth(&mut t, Step::PostcombatMain, 1);
    assert_eq!(t.life(P1), 16);
    // The Bears didn't attack: it stays tapped.
    t.g.objects[idle.0 as usize].tapped = true;
    assert!(t.obj_now(giant).tapped);
    for _ in 0..2 {
        chaos(&mut t, P0);
        t.resolve_all();
        assert!(!t.obj_now(giant).tapped && t.obj_now(idle).tapped);
    }
    // It attacks in the second combat phase, and is tapped in the third.
    to_nth(&mut t, Step::BeginningOfCombat, 2);
    assert!(can_attack(&mut t, giant));
    attack_with(&mut t, giant);
    to_nth(&mut t, Step::PostcombatMain, 2);
    assert_eq!(t.life(P1), 12);
    to_nth(&mut t, Step::BeginningOfCombat, 3);
    assert!(t.obj_now(giant).tapped && !can_attack(&mut t, giant));
    // Each combat phase is followed by a main phase, and then the turn ends.
    assert_eq!(phases_left(&mut t), vec![Step::PostcombatMain]);
}

#[test]
fn chaos_outside_a_main_phase_adds_no_phases() {
    cr!("608.2c", "505.1", "506.1", "500.8");
    // Whether it's a main phase is asked as the ability resolves. Chaos can ensue in another
    // phase through an effect (CR 311.7).
    for name in ["Sokenzan", "Valor's Reach"] {
        for (step, more) in [
            (Step::PrecombatMain, true),
            (Step::BeginningOfCombat, false),
            (Step::EndOfCombat, false),
            (Step::PostcombatMain, true),
            (Step::End, false),
        ] {
            let mut t = planechase_game(2);
            start_planar_deck(&mut t, P0, &[name]);
            t.set_step(P0, step);
            let usual = phases_left(&mut t);
            let mut t = planechase_game(2);
            start_planar_deck(&mut t, P0, &[name]);
            t.set_step(P0, step);
            chaos(&mut t, P0);
            assert_eq!(t.stack_len(), 1);
            t.resolve_all();
            let mut expected = if more {
                vec![Step::BeginningOfCombat, Step::PostcombatMain]
            } else {
                vec![]
            };
            expected.extend(usual);
            assert_eq!(phases_left(&mut t), expected, "{name} {step:?}");
        }
    }
}

#[test]
fn valors_reach_untaps_up_to_two_creatures_of_your_team() {
    cr!("115.1", "115.6", "311.7", "608.2c");
    // "Whenever chaos ensues, untap up to two target creatures your team controls. ..." P0
    // plays alone, so P0's creatures.
    let mut t = planechase_game(2);
    start_planar_deck(&mut t, P0, &["Valor's Reach"]);
    let mine = ["Grizzly Bears", "Hill Giant", "Craw Wurm"].map(|n| t.battlefield(P0, n));
    let theirs = t.battlefield(P1, "Grizzly Bears");
    for x in mine.iter().chain([&theirs]) {
        t.g.objects[x.0 as usize].tapped = true;
    }
    t.set_step(P0, Step::PrecombatMain);
    let from = t.offered().len();
    t.answer_targets(P0, &[Entity::Object(mine[0]), Entity::Object(mine[2])]);
    chaos(&mut t, P0);
    let choices: Vec<_> = t.offered()[from..]
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseTargets {
                candidates,
                min,
                max,
                ..
            } => Some((*p, candidates.clone(), *min, *max)),
            _ => None,
        })
        .collect();
    assert_eq!(choices, vec![(P0, mine.map(Entity::Object).to_vec(), 0, 2)]);
    t.resolve_all();
    assert_eq!(
        mine.map(|x| t.obj_now(x).tapped),
        [false, true, false],
        "the two targets"
    );
    assert!(t.obj_now(theirs).tapped);
    assert_eq!(
        phases_left(&mut t),
        vec![
            Step::BeginningOfCombat,
            Step::PostcombatMain,
            Step::BeginningOfCombat,
            Step::PostcombatMain
        ]
    );
}
