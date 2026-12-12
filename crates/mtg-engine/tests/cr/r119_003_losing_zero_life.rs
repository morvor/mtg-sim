//! Losing 0 life is no life-loss event, as gaining 0 life is no life-gain event (CR 119.9);
//! no rule says it for losing life (register `losing-zero-life-is-no-event`, provisional;
//! reading 21 of the clean-room stack reference, checked against the engine by
//! nversion-stack-2).

use mtg_engine::decision::Answer;
use mtg_engine::events::Event;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn exsanguinate_with_x_zero_loses_and_gains_no_life() {
    cr!("119.3", "119.9");
    ruling!("Exsanguinate", "Players can lose more life than they have.");
    interp!("losing-zero-life-is-no-event");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.g.players[0].mana_pool.add_type(ManaType::B, 2);
    let spell = t.hand(P0, "Exsanguinate");
    t.answer(P0, DecisionKind::X, Answer::Number(0));
    t.cast(P0, spell).go();
    let start = t.g.turn_events.len();
    t.resolve_all();
    let events = &t.g.turn_events[start..];
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::LifeLost { .. } | Event::LifeGained { .. })),
        "{events:?}"
    );
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
}
