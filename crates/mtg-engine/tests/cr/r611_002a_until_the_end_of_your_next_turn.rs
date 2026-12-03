//! CR 611.2a: a prevention effect "until the end of your next turn" lasts through the
//! other players' turns in between and through its controller's next turn, then ends.

use crate::r506_common::*;
use mtg_engine::ability::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn prevention_until_the_end_of_your_next_turn_lasts_through_that_turn() {
    cr!("611.2a", "615.1");
    // Hand-built: no card in the pool creates a replacement or prevention effect with this
    // duration (those that say it give permissions or control, or change the rules), and
    // the replacement grammar's leading durations stop at "until your next turn"
    // (Morningtide's Light).
    let mut t = TestGame::new(2);
    apply(
        &mut t,
        P0,
        Effect::PreventDamage {
            to: Sel::Players(PlayerRef::You),
            amount: None,
            duration: Duration::UntilEndOfYourNextTurn,
            combat_only: false,
            then: None,
        },
        &[],
    );
    let shock = |t: &mut TestGame| {
        let s = t.hand(P1, "Shock");
        t.lands(P1, "Mountain", 1);
        t.cast(P1, s).target(Entity::Player(P0)).go();
        t.resolve();
    };
    // The opponent's turn: prevented.
    t.advance_to(P1, Step::PrecombatMain);
    shock(&mut t);
    assert_eq!(t.life(P0), 20);
    // The controller's next turn: still prevented.
    t.advance_to(P0, Step::PrecombatMain);
    shock(&mut t);
    assert_eq!(t.life(P0), 20);
    // It ended with that turn.
    t.advance_to(P1, Step::PrecombatMain);
    shock(&mut t);
    assert_eq!(t.life(P0), 18);
}
