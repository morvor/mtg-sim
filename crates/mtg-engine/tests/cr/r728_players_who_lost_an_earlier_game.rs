//! CR 728.1, 104.5, 800.4a: a player who left the game before it was restarted isn't in the
//! new game, and hasn't lost it.

use mtg_engine::decision::Action;
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The power of Rampant Frogantua ("This creature gets +10/+10 for each player who has lost
/// the game.") on P0's side.
fn frog(t: &mut TestGame) -> i32 {
    let f = t.battlefield(P0, "Rampant Frogantua");
    t.settle();
    t.pt(f).0
}

#[test]
fn a_player_who_lost_before_the_restart_didnt_lose_the_new_game() {
    cr!("728.1", "104.3a", "800.4a");
    ruling!(
        "Rampant Frogantua",
        "Rampant Frogantua's second ability counts players who lost the game before Rampant Frogantua entered the battlefield."
    );
    ruling!(
        "Rampant Frogantua",
        "because your awesome might has left them with no choice other than concession"
    );
    assert!(card("Rampant Frogantua").is_fully_supported());
    let mut t = TestGame::with_config(
        4,
        GameConfig {
            skip_mulligans: true,
            ..Default::default()
        },
    );
    t.set_step(P0, Step::PrecombatMain);
    let karn = t.battlefield(P0, "Karn Liberated");
    t.g.objects[karn.0 as usize]
        .counters
        .insert("loyalty".into(), 14);
    t.g.take_action(P3, Action::Concede);
    t.g.flush_events();
    t.settle();
    assert_eq!(frog(&mut t), 13);
    t.activate(P0, karn, 2, &[]).unwrap();
    t.g.resolve_top();
    assert!(!t.g.player(P3).in_game());
    assert_eq!(frog(&mut t), 3);
    // One who loses the new game counts.
    t.g.take_action(P2, Action::Concede);
    t.g.flush_events();
    t.settle();
    assert_eq!(frog(&mut t), 13);
}
