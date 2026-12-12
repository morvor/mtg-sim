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

/// P0 controls Exquisite Blood ("Whenever an opponent loses life, you gain that much
/// life.") and casts Exsanguinate ("Each opponent loses X life. You gain life equal to the
/// life lost this way.") with this X; returns the life-loss and life-gain events of its
/// resolution, whether a triggered ability was put on the stack after it, and the life
/// totals once everything has resolved.
fn exsanguinate(x: i64) -> (Vec<Event>, bool, (i32, i32)) {
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Exquisite Blood");
    t.set_step(P0, Step::PrecombatMain);
    t.g.players[0].mana_pool.add_type(ManaType::B, 2);
    t.g.players[0].mana_pool.add_type(ManaType::C, x as u32);
    let spell = t.hand(P0, "Exsanguinate");
    t.answer(P0, DecisionKind::X, Answer::Number(x));
    t.cast(P0, spell).go();
    let start = t.g.turn_events.len();
    // Exsanguinate resolves; a "loses life" trigger would be put on the stack now.
    t.resolve();
    let events: Vec<Event> = t.g.turn_events[start..]
        .iter()
        .filter(|e| matches!(e, Event::LifeLost { .. } | Event::LifeGained { .. }))
        .cloned()
        .collect();
    let triggered = !t.g.stack.is_empty();
    t.resolve_all();
    (events, triggered, (t.life(P0), t.life(P1)))
}

#[test]
fn exsanguinate_with_x_zero_loses_and_gains_no_life() {
    cr!("119.3", "119.9");
    interp!("losing-zero-life-is-no-event");
    // X = 0: no life is lost or gained, and Exquisite Blood doesn't trigger.
    let (events, triggered, life) = exsanguinate(0);
    assert!(events.is_empty(), "{events:?}");
    assert!(!triggered);
    assert_eq!(life, (20, 20));
    // X = 1, for comparison: the opponent loses 1 life, Exquisite Blood triggers.
    let (events, triggered, life) = exsanguinate(1);
    assert_eq!(events.len(), 2, "{events:?}");
    assert!(triggered);
    assert_eq!(life, (22, 19));
}

#[test]
fn paying_zero_life_loses_none() {
    cr!("119.4", "119.4b");
    ruling!(
        "Exquisite Blood",
        "An opponent paying life also causes loss of life."
    );
    interp!("losing-zero-life-is-no-event");
    // Toxic Deluge: "As an additional cost to cast this spell, pay X life." P1 controls
    // Exquisite Blood. Paying 1 life is losing 1 life, and it triggers; paying 0 life (which
    // players can always do) loses none, and it doesn't.
    for (x, triggers, life) in [(0, false, (20, 20)), (1, true, (19, 21))] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Exquisite Blood");
        t.set_step(P0, Step::PrecombatMain);
        t.g.players[0].mana_pool.add_type(ManaType::B, 3);
        let spell = t.hand(P0, "Toxic Deluge");
        t.answer(P0, DecisionKind::X, Answer::Number(x));
        t.cast(P0, spell).go();
        t.g.settle();
        // Exquisite Blood's triggered ability would be on the stack above Toxic Deluge.
        assert_eq!(t.g.stack.len() > 1, triggers, "X = {x}");
        t.resolve_all();
        assert_eq!((t.life(P0), t.life(P1)), life, "X = {x}");
    }
}
