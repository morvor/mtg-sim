//! CR 800.4i: "If an effect requires information from the game about actions players have
//! taken during their 'last turn,' it can find the actions that were taken by a player who
//! has left the game only until that player's next turn after leaving the game would have
//! begun." (Their next turn doesn't begin, CR 800.4k.)

use super::r800_common::*;
use mtg_engine::decision::Action;
use mtg_engine::game::GameConfig;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Whether casting `card` is among `p`'s legal actions.
fn offered(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    t.g.turn.priority = Some(p);
    let card = t.g.current(card);
    t.g.legal_actions(p).contains(&Action::Cast {
        card,
        method: CastMethod::Normal,
    })
}

#[test]
fn a_departed_players_last_turn_is_found_until_their_next_turn_would_have_begun() {
    cr!("800.4i", "800.4k");
    release_note!("Avenge", "9c7b5e8e");
    // Avenge: "This spell costs {2} less to cast if a player attacked you during their last
    // turn." P1 attacks P0, then leaves the game during that turn.
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    for p in [P0, P1, P2] {
        for _ in 0..6 {
            t.library_top(p, "Island");
        }
    }
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P0, Step::End);
    t.advance_to(P1, Step::BeginningOfCombat);
    t.attack(&[(bears, Entity::Player(P0))], &[]);
    concede(&mut t, P1);
    // P2's turn, then P0's: P1's last turn can still be found, so with four Plains P0 can
    // cast Avenge for {2}{W}{W}.
    to_step(&mut t, P0, Step::PrecombatMain);
    t.lands(P0, "Plains", 4);
    let avenge = t.hand(P0, "Avenge");
    assert!(offered(&mut t, P0, avenge));
    // P1's next turn would have begun after P0's (it didn't, and P2's began): P0's next
    // turn, Avenge costs {4}{W}{W} again.
    to_turn_of(&mut t, P2);
    assert_eq!(t.g.turn.previous_active, Some(P0));
    to_step(&mut t, P0, Step::PrecombatMain);
    assert!(!offered(&mut t, P0, avenge));
}
