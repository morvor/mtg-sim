//! The static replacement effects that exist as a simultaneous batch of zone changes is
//! proposed apply to all its events (CR 614.4, 614.6), also once an earlier event's
//! replacement has carried out instructions that moved their source (register
//! `replacing-instructions-run-as-the-effect-applies`: the instructions run as the effect
//! applies). Found by nversion-replacement-3's review in the comparison with the clean-room
//! reference (corpus-deck games: two Kalitases, two Anafenzas dying together): the engine
//! exiled the first Kalitas before the other events were offered, and its effect no longer
//! reached the creatures dying with it.

use crate::r614_audit_common::{option_index, replacement_choices};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn zombies(t: &TestGame, p: PlayerId) -> usize {
    t.named_on_battlefield("Zombie Token")
        .iter()
        .filter(|z| t.g.obj(**z).controller == p)
        .count()
}

#[test]
fn two_kalitases_dying_together_each_exile_the_other_players_creatures() {
    cr!("614.4", "614.6", "614.1a");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Kalitas, Traitor of Ghet: "If a nontoken creature an opponent controls would die,
    // instead exile that card and create a 2/2 black Zombie creature token." Day of
    // Judgment destroys each player's Kalitas and Grizzly Bears at the same time: each
    // Kalitas's effect replaces the other player's creatures dying, the other Kalitas
    // included, whichever of the events is replaced first. (Before the fix, the Kalitas
    // offered first was exiled as the other's effect applied, so its own effect no longer
    // applied to the other player's creatures: they died, and its controller got no
    // Zombies.)
    for p0_first in [true, false] {
        let mut t = TestGame::new(2);
        let mut objs = Vec::new();
        for p in if p0_first { [P0, P1] } else { [P1, P0] } {
            objs.push(t.battlefield(p, "Kalitas, Traitor of Ghet"));
            objs.push(t.battlefield(p, "Grizzly Bears"));
        }
        t.lands(P0, "Plains", 4);
        let doj = t.hand(P0, "Day of Judgment");
        t.cast(P0, doj).go();
        t.resolve_all();
        for o in &objs {
            assert_eq!(t.zone(t.g.current(*o)), Zone::Exile, "p0_first={p0_first}");
        }
        assert_eq!(zombies(&t, P0), 2, "p0_first={p0_first}");
        assert_eq!(zombies(&t, P1), 2, "p0_first={p0_first}");
    }
}

/// P1 (active) casts Day of Judgment over P0's Kalitas and Grizzly Bears and P1's Kalitas
/// and Leyline of the Void; P0 answers its choices with `answers`.
fn kalitases_and_leyline(answers: &[usize]) -> TestGame {
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kalitas, Traitor of Ghet");
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, "Kalitas, Traitor of Ghet");
    t.battlefield(P1, "Leyline of the Void");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Plains", 4);
    for a in answers {
        t.answer(P0, DecisionKind::Replacement, Answer::Index(*a));
    }
    let doj = t.hand(P1, "Day of Judgment");
    t.cast(P1, doj).go();
    t.resolve_all();
    t
}

#[test]
fn a_kalitas_exiled_by_the_other_still_applies_to_the_creatures_dying_with_it() {
    cr!("614.4", "616.1", "616.1e");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // P1's events are offered first (APNAP): P0's Kalitas replaces P1's Kalitas dying
    // (exile, and a Zombie for P0). P1's Kalitas existed as the event was proposed, so its
    // effect still applies to P0's creatures dying at the same time, as Leyline of the
    // Void's ("If a card would be put into an opponent's graveyard from anywhere, exile it
    // instead.") does: P0 chooses which one applies to each (CR 616.1).
    let t = kalitases_and_leyline(&[]);
    let asked = replacement_choices(&t);
    assert_eq!(asked.len(), 2, "{asked:?}");
    let opts = asked[0].1.clone();
    assert_eq!(asked[0].0, P0);
    let kalitas = option_index(&opts, "Kalitas");
    let leyline = option_index(&opts, "Leyline of the Void");
    // Kalitas's effect for both: P1 gets two Zombies.
    let t = kalitases_and_leyline(&[kalitas, kalitas]);
    assert_eq!(zombies(&t, P0), 1);
    assert_eq!(zombies(&t, P1), 2);
    // Leyline's for both: exiled, and no Zombie for P1.
    let t = kalitases_and_leyline(&[leyline, leyline]);
    assert_eq!(zombies(&t, P0), 1);
    assert_eq!(zombies(&t, P1), 0);
    assert!(t.g.players[0].graveyard.is_empty());
}
