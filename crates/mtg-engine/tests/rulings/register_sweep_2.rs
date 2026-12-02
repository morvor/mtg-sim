//! Checks from the register sweep of Dec 2026 (docs/agents/items/register-sweep-2.md,
//! report docs/agents/reports/register-sweep-2.md): permanents entering together whose
//! would-be controller an effect changes while their effects are applied (item
//! ruling-conflicts-12's remaining gap), pinned with the register entry the sweep added.

use crate::r_residue_counters_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The options of every "which replacement effect first" question asked to `p`.
fn replacement_questions(t: &TestGame, p: PlayerId) -> Vec<Vec<String>> {
    t.asked()
        .into_iter()
        .filter(|(q, _)| *q == p)
        .filter_map(|(_, d)| match d {
            Decision::ChooseReplacement { options } => Some(options),
            _ => None,
        })
        .collect()
}

/// Gather Specimens ("If a creature would enter the battlefield under an opponent's
/// control this turn, it enters under your control instead.") cast by P1, then P0's Rise
/// of the Dark Realms on P0's Thief of Blood and Sin, Unending Cataclysm: both would enter
/// under P0's control, and Gather Specimens has them enter under P1's. Which of the two
/// has its effects applied first (Thief of Blood's and Sin's "remove all counters from all
/// permanents" read and change the game, so the order matters) is asked of P0, the player
/// they would enter under the control of as the event is proposed, not of P1, under whose
/// control both enter.
#[test]
fn entering_together_under_gather_specimens_the_first_would_be_controller_orders_them() {
    cr!("616.1", "616.1f");
    interp!("entry-order-chosen-before-control-changes");
    interp!("entering-would-be-controller-chooses");
    ruling!(
        "Gather Specimens",
        "The Gather Specimens replacement effect is applied before any other replacement effects that would also modify how the creature enters."
    );
    supported("Gather Specimens");
    supported("Rise of the Dark Realms");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = with_counters(&mut t, P1, "Grizzly Bears", 3);
    t.graveyard(P0, "Thief of Blood");
    t.graveyard(P0, "Sin, Unending Cataclysm");
    cast_new(&mut t, P1, "Gather Specimens", &[]);
    t.resolve();
    t.answer_choose(P0, &[obj(bears)]);
    cast_new(&mut t, P0, "Rise of the Dark Realms", &[]);
    t.resolve_all();
    let thief = t.named_on_battlefield("Thief of Blood");
    let sin = t.named_on_battlefield("Sin, Unending Cataclysm");
    assert_eq!((thief.len(), sin.len()), (1, 1), "{}", t.dump_log());
    assert_eq!(controller(&mut t, thief[0]), P1);
    assert_eq!(controller(&mut t, sin[0]), P1);
    // One question, to P0, naming both permanents with their effects (Gather Specimens'
    // among them); none to P1.
    let p0 = replacement_questions(&t, P0);
    assert_eq!(p0.len(), 1, "{p0:?}");
    assert_eq!(p0[0].len(), 2, "{p0:?}");
    assert!(
        p0[0][0].starts_with("Thief of Blood") && p0[0][1].starts_with("Sin, Unending Cataclysm"),
        "{p0:?}"
    );
    assert!(
        p0[0].iter().all(|o| o.contains("Gather Specimens")),
        "{p0:?}"
    );
    assert!(replacement_questions(&t, P1).is_empty());
    // By default the first in the order of the moves, Thief of Blood, takes the Bears'
    // three counters; Sin, applied second, finds none to remove.
    assert_eq!(plus1(&t, thief[0]), 3);
    assert_eq!(plus1(&t, sin[0]), 0);
    assert_eq!(plus1(&t, bears), 0);
}
