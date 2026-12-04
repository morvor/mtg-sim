//! Lifeline (formerly hand-written; compiled by "the first card" in `oracle::effects::object_ref`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn any_players_creature_returns_at_the_next_end_step() {
    cr!("603.4", "603.7");
    ruling!("Lifeline", "It works for all players");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lifeline");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P0, "Hill Giant");
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(bear).go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let back = t.named_on_battlefield("Grizzly Bears");
    assert_eq!(back.len(), 1);
    assert_eq!(t.g.obj(back[0]).controller, P1);
}

#[test]
fn nothing_returns_if_no_other_creature_is_on_the_battlefield() {
    cr!("603.4");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lifeline");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(bear).go();
    t.resolve_all();
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
}

#[test]
fn the_condition_is_checked_again_as_the_ability_resolves() {
    // The Bears die while the Giant is on the battlefield, so the ability triggers; the
    // Giant leaves before it resolves, so its intervening "if" is false then and nothing
    // returns (CR 603.4).
    cr!("603.4");
    ruling!(
        "Lifeline",
        "there must be at least one creature on the battlefield at the time the ability resolves"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lifeline");
    let bear = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(bear).go();
    t.resolve();
    t.settle();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    assert_eq!(t.stack_len(), 1, "Lifeline's ability");
    t.g.destroy(giant, None);
    t.g.flush_events();
    t.resolve_all();
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
    assert!(t.named_on_battlefield("Hill Giant").is_empty());
}

#[test]
fn creatures_dying_all_at_once_dont_return() {
    cr!("603.4");
    ruling!("Lifeline", "If more than one creature is on the battlefield and all the creatures on the battlefield go to the graveyard at once, then none of them are returned at end of turn.");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lifeline");
    t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P0, "Hill Giant");
    t.lands(P0, "Plains", 4);
    let wrath = t.hand(P0, "Wrath of God");
    t.cast(P0, wrath).go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    assert!(t.in_graveyard(P0, "Hill Giant"));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
    assert!(t.named_on_battlefield("Hill Giant").is_empty());
}

#[test]
fn creatures_dying_all_at_once_trigger_it_and_return_if_a_creature_entered_in_response() {
    // CR 603.10a: a dies ability looks back in time, and so does the check of its
    // intervening "if" as it triggers: immediately before Wrath of God's destruction there
    // was another creature for each of them, so Lifeline triggers twice. The ruling has it
    // do nothing on resolution because no creature is left then (CR 603.4); with a creature
    // put onto the battlefield in response, the condition is true then too, and both
    // creatures return.
    cr!("603.10", "603.10a", "603.4");
    interp!("lookback-intervening-if-sees-the-board-before");
    ruling!(
        "Lifeline",
        "This is because Lifeline’s ability has an intervening-if clause"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lifeline");
    t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P0, "Hill Giant");
    t.lands(P0, "Plains", 4);
    let wrath = t.hand(P0, "Wrath of God");
    t.cast(P0, wrath).go();
    t.resolve();
    t.settle();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    assert!(t.in_graveyard(P0, "Hill Giant"));
    assert_eq!(t.stack_len(), 2, "{}", t.dump_log());
    t.battlefield(P1, "Llanowar Elves");
    t.resolve_all();
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
}

#[test]
fn the_only_creature_dying_doesnt_trigger_it() {
    // Immediately before it died there was no other creature (the dying creature, as it
    // was then, isn't "another creature"): the ability doesn't trigger (CR 603.4).
    cr!("603.10a", "603.4");
    interp!("lookback-intervening-if-sees-the-board-before");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lifeline");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(bear).go();
    t.resolve();
    t.settle();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    assert_eq!(t.stack_len(), 0, "{}", t.dump_log());
}
