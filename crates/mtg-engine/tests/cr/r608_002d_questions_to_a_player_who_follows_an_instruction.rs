//! CR 608.2d: a player asked what they may do, or pay, reads what another player's spell or
//! ability has them do as "you", and only what concerns them.

use crate::r614_audit_common::{cast_resolve, supported};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The questions answered yes or no that `p` was asked.
fn asked(t: &TestGame, p: PlayerId) -> Vec<String> {
    let of = |(q, d)| match d {
        Decision::YesNo { prompt, .. } if q == p => Some(prompt.to_string()),
        _ => None,
    };
    t.asked().into_iter().filter_map(of).collect()
}

#[test]
fn each_player_who_may_take_part_reads_what_happens_to_them() {
    cr!("608.2d", "608.2e");
    // Snort: "Each player may discard their hand and draw five cards. Then Snort deals 5
    // damage to each opponent who discarded their hand this way."
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    cast_resolve(&mut t, P0, "Snort", &[]);
    // (Each in turn, before anyone does so.)
    let order = |(p, d): (PlayerId, Decision)| matches!(d, Decision::YesNo { .. }).then_some(p);
    let order: Vec<PlayerId> = t.asked().into_iter().filter_map(order).collect();
    assert_eq!(order, [P0, P1, P2]);
    let own = "You may discard your hand, then draw five cards";
    assert_eq!(asked(&t, P0), [format!("{own}.")]);
    for p in [P1, P2] {
        let all = format!("{own}. Snort deals 5 damage to you.");
        assert_eq!(asked(&t, p), [all]);
    }
}

#[test]
fn a_player_other_than_the_controller_reads_what_follows_as_you() {
    cr!("608.2d", "118.12");
    // Chain of Silence: "That creature's controller may sacrifice a land of their choice. If
    // the player does, they may copy this spell and may choose a new target for that copy."
    // Whoever casts it, P1 reads the same.
    for by in [P0, P1] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.lands(P1, "Island", 1);
        t.set_step(by, Step::PrecombatMain);
        t.answer_yes(P1, true);
        cast_resolve(&mut t, by, "Chain of Silence", &[Entity::Object(bears)]);
        assert_eq!(
            asked(&t, P1)[..2],
            [
                "You may sacrifice a land. If you do, you may copy Chain of Silence, then you \
                 may choose new targets for the copy.",
                "You may copy Chain of Silence. You may choose new targets for the copy.",
            ],
            "{by}"
        );
    }
    // Horn of Plenty: "Whenever a player casts a spell, they may pay {1}. If the player does,
    // they draw a card at the beginning of the next end step."
    supported("Horn of Plenty");
    for by in [P0, P1] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Horn of Plenty");
        t.set_step(by, Step::PrecombatMain);
        t.lands(by, "Island", 1);
        cast_resolve(&mut t, by, "Opt", &[]);
        let horn = "Pay {1}? If you do, at the beginning of the next end step, draw a card";
        let asked = asked(&t, by);
        assert!(asked.iter().any(|s| s == horn), "{by}: {asked:?}");
    }
}
