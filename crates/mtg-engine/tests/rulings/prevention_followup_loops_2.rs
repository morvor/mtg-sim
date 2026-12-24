//! Loops of prevention effects (register `prevention-followup-loops`) that go back to an
//! instruction from before the first loop noticed: the choices made there are still open (CR
//! 104.4b, 733.3). And one whose damage doubles each time around, which has to end while the
//! numbers can still be worked with.

use crate::r_s01_common::supported;
use crate::r_s25_common::lands_for_cost;
use mtg_engine::decision::Answer;
use mtg_engine::events::Event;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// `p` casts `name` with lands for its cost and lets it resolve; returns the spell.
fn cast_resolve(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity]) -> ObjectId {
    supported(name);
    lands_for_cost(t, p, name);
    let c = t.hand(p, name);
    t.g.turn.priority = Some(p);
    if !targets.is_empty() {
        t.answer_targets(p, targets);
    }
    let spell = t.cast(p, c).go();
    t.resolve_all();
    spell
}

/// P0 has Purity and two Comeuppances, P1 has one. P0 applies the first Comeuppance, the
/// second one twice and, told to choose differently, the first again: they can still apply
/// Purity, so the game isn't a draw.
#[test]
fn a_player_who_can_still_end_a_loop_that_goes_further_back_must_do_so() {
    cr!("104.4b", "616.1", "733.3");
    interp!("prevention-followup-loops");
    supported("Purity");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Purity");
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    // Purity, the first Comeuppance, the second one; the fourth time the second one isn't
    // offered. Then Purity.
    for pick in [1, 2, 2, 1] {
        t.answer(P0, DecisionKind::Replacement, Answer::Index(pick));
    }
    cast_resolve(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    assert_eq!((t.life(P0), t.life(P1)), (23, 20));
}

/// Two Channel Harms of P0 and one of P1, each targeting the other player's creature: "either
/// player can break [the loop] by choosing to not have Channel Harm try to deal damage", so
/// it's never a draw, whichever of the two P0 applies when.
#[test]
fn channel_harms_are_never_a_loop_of_mandatory_actions() {
    cr!("104.4b", "616.1", "733.3");
    interp!("prevention-followup-loops");
    ruling!(
        "Channel Harm",
        "This forms a loop that either player can break by choosing to not have Channel Harm try to deal damage."
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let mine = t.battlefield(P0, "Hill Giant");
    let theirs = t.battlefield(P1, "Hill Giant");
    let first = cast_resolve(&mut t, P0, "Channel Harm", &[Entity::Object(theirs)]);
    let second = cast_resolve(&mut t, P0, "Channel Harm", &[Entity::Object(theirs)]);
    cast_resolve(&mut t, P1, "Channel Harm", &[Entity::Object(mine)]);
    for pick in [0, 1, 1] {
        t.answer(P0, DecisionKind::Replacement, Answer::Index(pick));
    }
    for _ in 0..100 {
        t.answer_yes(P0, true);
        t.answer_yes(P1, true);
    }
    cast_resolve(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    let log = t.dump_log();
    assert_eq!(t.g.result, None, "{log}");
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    assert!(t.on_battlefield(mine) && t.on_battlefield(theirs));
    assert_eq!((t.obj_now(mine).damage, t.obj_now(theirs).damage), (0, 0));
    // P0 applied the first, then the second twice, as they chose; then they had to choose
    // differently.
    let applied: Vec<ObjectId> = (t.g.turn_events.iter())
        .filter_map(|e| match e {
            Event::DamagePrevented { target, by, .. } if *target == Entity::Object(mine) => *by,
            _ => None,
        })
        .collect();
    assert_eq!(applied[..3], [first, second, second], "{log}");
    let told = |p: PlayerId| log.contains(&format!("{p} must choose differently to end a loop"));
    assert_eq!((told(P0), told(P1)), (true, false), "{log}");
}

/// Each player has a Channel Harm targeting the other's Hill Giant, P0 also Vigor ("If damage
/// would be dealt to another creature you control, prevent that damage. Put a +1/+1 counter on
/// that creature for each 1 damage prevented this way.") and Furnace of Rath. They go on as long
/// as they may.
#[test]
fn vigor_ends_a_loop_whose_damage_doubles() {
    cr!("615.5", "616.1", "733.3");
    interp!("prevention-followup-loops");
    for name in ["Vigor", "Furnace of Rath"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let mine = t.battlefield(P0, "Hill Giant");
    let theirs = t.battlefield(P1, "Hill Giant");
    t.battlefield(P0, "Vigor");
    t.battlefield(P0, "Furnace of Rath");
    cast_resolve(&mut t, P0, "Channel Harm", &[Entity::Object(theirs)]);
    cast_resolve(&mut t, P1, "Channel Harm", &[Entity::Object(mine)]);
    // Lightning Bolt's damage: Furnace of Rath first, too.
    t.answer(P0, DecisionKind::Replacement, Answer::Index(0));
    for _ in 0..2_000 {
        // P0: Furnace of Rath among [Vigor, Furnace of Rath, Channel Harm], then Channel Harm
        // among [Vigor, Channel Harm]. P1: Furnace of Rath, which comes first.
        t.answer(P0, DecisionKind::Replacement, Answer::Index(1));
        t.answer(P1, DecisionKind::Replacement, Answer::Index(0));
        t.answer_yes(P0, true);
        t.answer_yes(P1, true);
    }
    cast_resolve(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    // P0, the active player, had to choose differently before the damage grew without bound:
    // Vigor's counters, or none if they chose not to have Channel Harm deal damage.
    let power = t.obj_now(mine).power();
    assert!(
        t.on_battlefield(mine) && (3..1_000_000).contains(&power),
        "power {power}\n{}",
        t.dump_log()
    );
}
