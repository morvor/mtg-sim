//! Chira, All In, where the count is a judgment call: parts of one cost that are each an act at
//! random, and a target reselected at random that could only be the old one.

use super::history_7_grants::{chira, custom_artifact, times};
use super::libraries_7::{casts, rich};
use mtg_engine::card::CardDef;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

/// An instant that costs no mana, with this text.
fn instant(text: &str) -> CardDef {
    let mut def = super::basic_effects_common::oracle_card("Test Instant", "Instant", text);
    def.faces[0].chars.mana_cost = mtg_engine::mana::ManaCost::parse("{0}");
    def
}

#[test]
fn chira_two_random_costs_of_one_spell_are_two_times() {
    // The parts of a total cost are paid one by one, "in any order" (601.2h), so a card
    // discarded at random for the spell's additional cost and one for its buyback are two
    // events (603.2c). So are the parts of one activation cost.
    cr!("601.2b", "601.2h", "602.2b", "603.2c", "118.1", "118.8");
    interp!("random-acts-of-costs-count");
    let text = "Buyback—Discard a card at random.\n\
                As an additional cost to cast this spell, discard a card at random.\n\
                Test Instant deals 1 damage to any target.";
    for (buyback, n) in [(true, 2), (false, 1)] {
        let (mut t, c) = chira();
        rich(&mut t, P0);
        for _ in 0..3 {
            t.hand(P0, "Opt");
        }
        let spell = t.custom(P0, instant(text), Zone::Hand(P0));
        t.cast(P0, spell).kicked(buyback).target(P1).go();
        t.settle();
        assert_eq!((t.stack_len(), t.hand_size(P0)), (1 + n, 3 - n));
        t.resolve_all();
        assert_eq!(times(&t, c), n as u32, "buyback: {buyback}");
        assert_eq!(t.life(P1), 19);
    }
    let (mut t, c) = chira();
    t.hand(P0, "Opt");
    let roll = custom_artifact("{T}, Discard a card at random, Roll a d6: You gain 1 life.");
    let roll = t.custom(P0, roll, Zone::Battlefield);
    t.activate(P0, roll, 0, &[]).unwrap();
    t.settle();
    assert_eq!((t.stack_len(), t.hand_size(P0)), (3, 0));
    t.resolve_all();
    assert_eq!(times(&t, c), 2);
}

#[test]
fn chira_grip_of_chaos_reselecting_the_only_legal_target() {
    // "... reselect its target at random. (Select from among all legal targets.)": with one
    // legal target that one is selected, at random, by the player following the instruction
    // (608.2c). Plummet: "Destroy target creature with flying."
    cr!("608.2c", "603.2", "115.7");
    interp!("random-acts-of-costs-count");
    ruling!(
        "Grip of Chaos",
        "If there are no other legal targets, it keeps its target."
    );
    let (mut t, c) = chira();
    t.battlefield(P0, "Grip of Chaos");
    let angel = t.battlefield(P0, "Serra Angel");
    casts(&mut t, P1, "Plummet", Some(angel.into()));
    t.settle();
    assert_eq!(t.stack_len(), 2, "Grip's above the Plummet");
    t.resolve();
    assert_eq!(t.stack_len(), 2, "Chira's above the Plummet");
    t.resolve();
    assert_eq!(times(&t, c), 1);
    t.resolve_all();
    assert!(!t.on_battlefield(angel));
    assert_eq!(times(&t, c), 1);
}
