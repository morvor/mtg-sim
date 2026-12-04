//! CR 608.2c, 603.12: "if you do" and "when you do" after an instruction that puts or
//! removes counters: whether it did, and how many times it did (the `resolve.rs` fresh
//! mutation sample of mutation-2; no card in the pool has these wordings, so the cards are
//! custom ones with compiled text).

use crate::r506_common::custom_card;
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// Puts the custom card `text` onto the battlefield under P0's control, as entering.
fn enter_custom(t: &mut TestGame, name: &str, text: &str) -> ObjectId {
    let c = custom_card(name, "Creature — Human Soldier", Some((1, 1)), text);
    let id = t.custom(P0, c, Zone::Graveyard(P0));
    t.g.move_object(id, Zone::Battlefield, MoveCause::Effect, Some(P0));
    t.g.current(id)
}

#[test]
fn putting_counters_on_several_creatures_triggers_when_you_do_once() {
    // One instruction putting a counter on each of three creatures is one event: the
    // reflexive ability triggers once, not once for each creature (or each counter).
    cr!("603.12", "603.12a");
    interp!("reflexive-per-counters-put");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let banner = enter_custom(
        &mut t,
        "Rallying Banneret",
        "When this creature enters, put a +1/+1 counter on each creature you control. When you do, you gain 1 life.",
    );
    t.resolve_all();
    for c in [bears, giant, banner] {
        assert_eq!(t.counters(c, "+1/+1"), 1);
    }
    assert_eq!(t.life(P0), 21, "the reflexive ability triggered once");
}

#[test]
fn if_you_do_after_removing_up_to_two_counters_follows_whether_any_were_removed() {
    cr!("608.2c");
    let mut t = TestGame::new(2);
    let c = custom_card(
        "Draining Husk",
        "Creature — Construct",
        Some((1, 1)),
        "At the beginning of your upkeep, you may remove up to two +1/+1 counters from this creature. If you do, you gain 3 life.",
    );
    let husk = t.custom(P0, c, Zone::Battlefield);
    t.g.add_counters(obj(husk), "+1/+1", 2, None);
    t.g.recompute();
    // P1's turn, then P0's upkeep: P0 removes both counters.
    t.advance_to(P1, Step::Upkeep);
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Number, Answer::Number(2));
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(husk, "+1/+1"), 0);
    assert_eq!(
        t.life(P0),
        23,
        "two counters removed: P0 did, and gains 3 life"
    );
}

#[test]
fn if_you_do_after_putting_the_same_counters_follows_whether_any_were_put() {
    cr!("608.2c", "122.6");
    let mut t = TestGame::new(2);
    let mimic = t.custom(
        P0,
        custom_card(
            "Mimicking Squire",
            "Creature — Human Soldier",
            Some((1, 1)),
            "Whenever you put one or more counters on another creature, you may put the same number and kind of counters on this creature. If you do, you gain 1 life.",
        ),
        Zone::Battlefield,
    );
    let rod = t.custom(
        P0,
        custom_card(
            "Growth Rod",
            "Artifact",
            None,
            "{0}: Put a +1/+1 counter on target creature.",
        ),
        Zone::Battlefield,
    );
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.activate(P0, rod, 0, &[obj(bears)]).expect("activated");
    t.resolve_all();
    assert_eq!(t.counters(bears, "+1/+1"), 1);
    assert_eq!(t.counters(mimic, "+1/+1"), 1);
    assert_eq!(
        t.life(P0),
        21,
        "a counter was put: P0 did, and gains 1 life"
    );
}
