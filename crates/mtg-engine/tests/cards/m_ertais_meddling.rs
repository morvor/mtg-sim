//! Ertai's Meddling (compiled: `oracle/patterns/delayed_spell_copy.rs`,
//! `kw/put_onto_stack_as_copy.rs`).

use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

#[test]
fn the_spell_comes_back_when_its_delay_counters_run_out() {
    cr!("603.7", "608.2n", "707.10");
    ruling!(
        "Ertai's Meddling",
        "it does not have its controller cast the spell again"
    );
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    // "Whenever you cast a spell, you gain 1 life."
    t.battlefield(P1, "Contemplation");
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    let spell = t.cast(P1, bolt).target(P0).go();
    t.resolve();
    assert_eq!(t.life(P1), 21);
    t.lands(P0, "Island", 2);
    let em = t.hand(P0, "Ertai's Meddling");
    t.cast(P0, em).x(1).target(spell).go();
    t.resolve();
    assert!(t.in_exile("Lightning Bolt"));
    assert_eq!(t.life(P0), 20);
    // P1's next upkeep: the last delay counter comes off and the Bolt is put back (it isn't
    // cast again).
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.life(P0), 17);
    assert!(t.in_graveyard(P1, "Lightning Bolt"));
    assert_eq!(t.life(P1), 21);
}

/// A modal double-faced card cast as its back face comes back as a copy of that face, and is put
/// into the graveyard as it resolves.
#[test]
fn a_back_face_comes_back_as_that_face() {
    cr!("707.2", "712.6e", "608.2n");
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Swamp", 8);
    let wurm = t.battlefield(P0, "Craw Wurm");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let card = t.hand(P1, "Selfless Glyphweaver // Deadly Vanity");
    let spell = t.cast(P1, card).method(CastMethod::Half(1)).go();
    assert_eq!(t.obj(spell).chars.name, "Deadly Vanity");
    t.lands(P0, "Island", 2);
    let em = t.hand(P0, "Ertai's Meddling");
    t.cast(P0, em).x(1).target(spell).go();
    t.resolve();
    assert!(t.in_exile("Selfless Glyphweaver"));
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    t.resolve();
    let back = *t.g.stack.last().expect("put back");
    let o = t.obj(back);
    assert_eq!(o.chars.name, "Deadly Vanity");
    assert!(o.chars.is(CardType::Sorcery) && !o.chars.is(CardType::Creature));
    assert_eq!(t.g.mana_value_of(back), 8);
    // "Choose a creature or planeswalker, then destroy all other creatures and planeswalkers."
    t.answer_choose(P1, &[wurm.into()]);
    t.resolve_all();
    assert!(t.on_battlefield(wurm) && !t.on_battlefield(bears));
    assert!(t.in_graveyard(P1, "Selfless Glyphweaver"));
}

#[test]
fn more_counters_wait_more_upkeeps() {
    // "At the beginning of each of that player's upkeeps": the delayed triggered ability
    // triggers more than once (CR 603.7b: it would trigger only once without that).
    cr!("603.7b");
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    let spell = t.cast(P1, bolt).target(P0).go();
    t.lands(P0, "Island", 3);
    let em = t.hand(P0, "Ertai's Meddling");
    t.cast(P0, em).x(2).target(spell).go();
    t.resolve();
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    assert!(t.in_exile("Lightning Bolt"));
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.life(P0), 17);
}

/// A counter comes off only at the beginning of that player's upkeeps, and only while the
/// card is still exiled (an intervening "if", CR 603.4): once it has left exile, it's a new
/// object (CR 400.7) and nothing happens to it.
#[test]
fn counters_come_off_at_that_players_upkeeps_while_the_card_is_exiled() {
    cr!("603.4", "603.7c", "400.7");
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    let spell = t.cast(P1, bolt).target(P0).go();
    t.lands(P0, "Island", 4);
    let em = t.hand(P0, "Ertai's Meddling");
    t.cast(P0, em).x(3).target(spell).go();
    t.resolve();
    let card =
        t.g.zone_objects(Zone::Exile)
            .into_iter()
            .find(|o| t.obj_now(*o).chars.name == "Lightning Bolt")
            .expect("the Bolt in exile");
    assert_eq!(t.counters(card, "delay"), 3);
    // P0's own upkeep: nothing.
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(card, "delay"), 3);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(card, "delay"), 2);
    // The card leaves exile: the ability doesn't trigger any more.
    t.g.move_object(
        card,
        Zone::Graveyard(P1),
        mtg_engine::events::MoveCause::Effect,
        None,
    );
    let back = t.g.current(card);
    t.g.move_object(
        back,
        Zone::Exile,
        mtg_engine::events::MoveCause::Effect,
        None,
    );
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 0);
    let again = t.g.current(back);
    assert_eq!(t.counters(again, "delay"), 0);
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
}

/// The delayed triggered ability is the Meddling's controller's (CR 603.7d), who follows
/// its instructions (CR 608.2c): P0 removes the delay counter from P1's card; "the player"
/// (P1, whose spell it was) puts the card onto the stack, and controls the spell.
#[test]
fn the_meddlings_controller_removes_the_counter_and_that_player_puts_it_back() {
    cr!("603.7d", "608.2c");
    ruling!(
        "Ertai's Meddling",
        "Ertai's Meddling has the spell's controller put the spell back onto the stack"
    );
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    let spell = t.cast(P1, bolt).target(P0).go();
    t.lands(P0, "Island", 2);
    let em = t.hand(P0, "Ertai's Meddling");
    t.cast(P0, em).x(1).target(spell).go();
    t.resolve();
    let card = t.g.current(bolt);
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    let trigger = t.g.stack[0];
    assert_eq!(t.obj_now(trigger).controller, P0);
    let from = t.g.turn_events.len();
    t.resolve();
    let events = &t.g.turn_events[from..];
    assert!(events.iter().any(|e| matches!(
        e,
        mtg_engine::events::Event::CountersRemoved { target, kind, by: Some(P0), .. }
            if *target == Entity::Object(card) && kind.as_str() == "delay"
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        mtg_engine::events::Event::ZoneChange { old, from: Zone::Exile, to: Zone::Stack, by: Some(P1), .. }
            if *old == card
    )));
    let back = t.g.current(card);
    assert_eq!(t.zone(back), Zone::Stack);
    assert_eq!(t.obj_now(back).controller, P1);
}

/// The card put back is a copy of the original spell, with the costs paid for that one (CR
/// 707.10), but it isn't cast: no mana was spent on it, it didn't escape, and a Dragon its
/// player controlled as they cast the original doesn't matter.
#[test]
fn the_card_put_back_has_the_costs_paid_but_wasnt_cast() {
    cr!("707.10", "702.138b", "702.175a");
    ruling!("Ertai's Meddling", "since the copy wasn't cast");
    // Painful Truths (converge: draws and loses 1 for each color of mana spent on it), an
    // escaped Phlage, Draconic Roar with a Dragon out, and Rust-Shield Rampager with offspring.
    for name in [
        "Painful Truths",
        "Phlage, Titan of Fire's Fury",
        "Draconic Roar",
        "Rust-Shield Rampager",
    ] {
        assert!(mtg_engine::card::card(name).is_fully_supported(), "{name}");
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        for land in ["Swamp", "Mountain", "Plains", "Forest"] {
            t.lands(P1, land, 2);
        }
        let golem = t.battlefield(P0, "Obsianus Golem");
        let spell = match name {
            "Phlage, Titan of Fire's Fury" => {
                let card = t.graveyard(P1, name);
                for _ in 0..5 {
                    t.graveyard(P1, "Shock");
                }
                let escape = CastMethod::Keyword(KeywordKind::Escape);
                t.cast(P1, card).method(escape).go()
            }
            "Draconic Roar" => {
                t.battlefield(P1, "Shivan Dragon");
                let card = t.hand(P1, name);
                t.cast(P1, card).target(golem).go()
            }
            _ => {
                let card = t.hand(P1, name);
                t.answer(P1, DecisionKind::OptionalCost, Answer::Bool(true));
                t.cast(P1, card).go()
            }
        };
        t.lands(P0, "Island", 2);
        let em = t.hand(P0, "Ertai's Meddling");
        t.cast(P0, em).x(1).target(spell).go();
        t.resolve();
        t.advance_to(P0, Step::Upkeep);
        t.advance_to(P1, Step::Upkeep);
        let (hand, life) = (t.hand_size(P1), t.life(P1));
        t.resolve();
        assert_eq!(t.g.stack, [t.g.current(spell)], "{name}");
        t.resolve_all();
        match name {
            "Painful Truths" => assert_eq!((t.hand_size(P1), t.life(P1)), (hand, life)),
            "Draconic Roar" => {
                assert_eq!(t.obj_now(golem).damage, 3);
                assert_eq!(t.life(P0), 20);
            }
            "Rust-Shield Rampager" => assert_eq!(t.named_on_battlefield(name).len(), 2),
            _ => assert!(t.in_graveyard(P1, name)),
        }
    }
}
