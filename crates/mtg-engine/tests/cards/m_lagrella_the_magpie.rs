//! Lagrella, the Magpie (formerly hand-written; compiled by `src/oracle/patterns/enters_this_way.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn returning_cards_under_your_control_get_two_counters() {
    cr!("603.7", "610.3");
    ruling!("Lagrella, the Magpie", "\"This way\" refers to cards entering the battlefield as a result of Lagrella leaving the battlefield");
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[Entity::Object(mine), Entity::Object(theirs)]);
    let lag = t.enter(P0, "Lagrella, the Magpie");
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears"));
    assert!(t.in_exile("Hill Giant"));
    t.g.destroy(lag, None);
    t.resolve_all();
    let bear = t.named_on_battlefield("Grizzly Bears")[0];
    let giant = t.named_on_battlefield("Hill Giant")[0];
    assert_eq!(t.counters(bear, "+1/+1"), 2);
    // The Giant returned under its owner's (an opponent's) control.
    assert_eq!(t.counters(giant, "+1/+1"), 0);
}

#[test]
fn counters_also_when_lagrella_leaves_on_a_later_turn() {
    cr!("603.7");
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Object(mine)]);
    let lag = t.enter(P0, "Lagrella, the Magpie");
    t.resolve_all();
    t.advance_to(P1, mtg_engine::turn::Step::Upkeep);
    t.g.destroy(lag, None);
    t.resolve_all();
    let bear = t.named_on_battlefield("Grizzly Bears")[0];
    assert_eq!(t.counters(bear, "+1/+1"), 2);
}

#[test]
fn a_card_you_own_another_player_controlled_returns_under_your_control_too() {
    cr!("603.7b", "610.3c");
    interp!("delayed-this-way-triggers-once");
    // P0 owns both creatures; P1 controls the Hill Giant. Both return under P0's control
    // at the same time: the delayed triggered ability has no stated duration, so it
    // triggers once (CR 603.7b), for the card its controller chooses: here the second one
    // offered.
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Grizzly Bears");
    let stolen = t.battlefield(P0, "Hill Giant");
    t.g.objects[stolen.0 as usize].controller = P1;
    t.g.objects[stolen.0 as usize].base_controller = P1;
    t.g.recompute();
    t.answer_targets(P0, &[Entity::Object(mine), Entity::Object(stolen)]);
    let lag = t.enter(P0, "Lagrella, the Magpie");
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears"));
    assert!(t.in_exile("Hill Giant"));
    let from = t.asked().len();
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.g.destroy(lag, None);
    t.resolve_all();
    let bear = t.named_on_battlefield("Grizzly Bears")[0];
    let giant = t.named_on_battlefield("Hill Giant")[0];
    assert_eq!(t.g.obj(giant).controller, P0);
    let offered: Vec<String> = t.asked()[from..]
        .iter()
        .find_map(|(_, d)| match d {
            mtg_engine::decision::Decision::ChooseOption { options, .. } => Some(options.clone()),
            _ => None,
        })
        .expect("P0 chose the event");
    assert_eq!(offered.len(), 2, "{offered:?}");
    let (chosen, other) = if offered[1].contains("Hill Giant") {
        (giant, bear)
    } else {
        (bear, giant)
    };
    assert_eq!(t.counters(chosen, "+1/+1"), 2);
    assert_eq!(t.counters(other, "+1/+1"), 0);
}

#[test]
fn another_effect_putting_an_exiled_card_onto_the_battlefield_doesnt_trigger_it() {
    cr!("603.7", "610.3");
    ruling!("Lagrella, the Magpie", "\"This way\" refers to cards entering the battlefield as a result of Lagrella leaving the battlefield");
    interp!("delayed-this-way-triggers-once");
    // Another effect (not Lagrella leaving) puts the exiled Bears onto the battlefield
    // under P0's control: not "this way", so the delayed ability doesn't trigger, and it's
    // still waiting when the Hill Giant (P0's, controlled by P1) returns under P0's
    // control because Lagrella left.
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Grizzly Bears");
    let stolen = t.battlefield(P0, "Hill Giant");
    t.g.objects[stolen.0 as usize].controller = P1;
    t.g.objects[stolen.0 as usize].base_controller = P1;
    t.g.recompute();
    t.answer_targets(P0, &[Entity::Object(mine), Entity::Object(stolen)]);
    let lag = t.enter(P0, "Lagrella, the Magpie");
    t.resolve_all();
    let exiled =
        t.g.find_in_zone(mtg_engine::object::Zone::Exile, "Grizzly Bears")[0];
    t.g.move_object(
        exiled,
        mtg_engine::object::Zone::Battlefield,
        mtg_engine::events::MoveCause::Effect,
        Some(P0),
    );
    t.resolve_all();
    let bear = t.named_on_battlefield("Grizzly Bears")[0];
    assert_eq!(t.g.obj(bear).controller, P0);
    assert_eq!(t.counters(bear, "+1/+1"), 0);
    t.g.destroy(lag, None);
    t.resolve_all();
    let giant = t.named_on_battlefield("Hill Giant")[0];
    assert_eq!(t.g.obj(giant).controller, P0);
    assert_eq!(t.counters(giant, "+1/+1"), 2);
    assert_eq!(t.counters(bear, "+1/+1"), 0);
}
