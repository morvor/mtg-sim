//! CR 603.7: a delayed triggered ability that waits for an event, with a time at the end of
//! what it does ("Whenever a creature you control dies this turn, return that card to its
//! owner's hand at the beginning of the next end step."). The ability is created at once and
//! triggers on the event; what it does then is create another one for that time. Read the
//! other way round (an ability that begins to watch at the next end step), it would miss the
//! event. The one real card with it is Dr. Leonard "Bones" McCoy (`tests/cards/names_7.rs`),
//! so these are made-up cards, compiled from their texts.

use crate::r600_common::compile_def;
use mtg_engine::ability::AbilityKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// A 2/2 creature with "When this creature enters, [text]".
fn creature(text: &str) -> CardDef {
    let text = format!("When this creature enters, {text}");
    let mut def = compile_def("Test Creature", "Creature — Human", "{1}", &text);
    let chars = &mut def.faces[0].chars;
    (chars.power, chars.toughness) = (Some(2), Some(2));
    def
}

fn understood(def: &CardDef) -> bool {
    let abilities = &def.faces[0].chars.abilities;
    !abilities
        .iter()
        .any(|a| matches!(a.kind, AbilityKind::Unsupported(_)))
}

/// P0 casts the creature with `text` in their main phase, beside Grizzly Bears.
fn cast(text: &str) -> (TestGame, ObjectId) {
    let def = creature(text);
    assert!(understood(&def), "{text}");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Wastes", 1);
    let c = t.custom(P0, def, Zone::Hand(P0));
    t.answer_targets(P0, &[bears.into()]);
    t.cast(P0, c).go();
    t.resolve_all();
    (t, bears)
}

#[test]
fn what_happens_at_the_time_is_what_the_event_set_up() {
    cr!("603.7", "603.7a", "603.7b");
    for text in [
        "whenever a creature you control dies this turn, return that card to its owner's hand at the beginning of the next end step.",
        "until end of turn, whenever a creature you control dies, return that card to its owner's hand at the beginning of the next end step.",
        "when target creature dies this turn, return it to its owner's hand at the beginning of the next end step.",
        "choose target creature. When it dies this turn, return that card to its owner's hand at the beginning of the next end step.",
    ] {
        let (mut t, bears) = cast(text);
        t.g.destroy(bears, None);
        t.resolve_all();
        t.advance_to(P0, Step::PostcombatMain);
        assert!(t.in_graveyard(P0, "Grizzly Bears"), "{text}");
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert!(t.in_hand(P0, "Grizzly Bears"), "{text}");
        // No creature dies during the turn: nothing begins at the end step.
        let (mut t, bears) = cast(text);
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(t.stack_len(), 0, "{text}");
        t.advance_to(P1, Step::PrecombatMain);
        t.g.destroy(bears, None);
        t.advance_to(P1, Step::End);
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Grizzly Bears"), "{text}");
    }
}

#[test]
fn the_next_spell_draws_a_card_at_the_time() {
    cr!("603.7", "603.7b");
    let (mut t, _) = cast(
        "when you next cast a creature spell this turn, draw a card at the beginning of the next end step.",
    );
    for _ in 0..2 {
        t.lands(P0, "Forest", 2);
        let c = t.hand(P0, "Grizzly Bears");
        t.cast(P0, c).go();
        t.resolve_all();
    }
    assert_eq!(t.hand_size(P0), 0);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1, "only the next one");
}

/// Whether a delayed ability did what it says is known only as it resolves, and the object it
/// puts onto the battlefield exists only then: a sentence about either must be part of that
/// ability. As an instruction of the ability that creates it, it would be about nothing or
/// about another object, so where the grammar doesn't put it into the delayed ability, the
/// text isn't understood.
#[test]
fn a_sentence_about_a_delayed_ability_is_part_of_it_or_not_understood() {
    cr!("603.7", "608.2c");
    for event in [
        "choose target creature. When it dies this turn, ",
        "whenever a creature you control dies this turn, ",
        "until end of turn, whenever a creature you control dies, ",
    ] {
        for rest in [
            "you may pay {2}. If you do, draw a card.",
            "you may pay {2}. If you don't, you lose 2 life.",
            "you may discard a card. If you do, draw a card.",
            "return that card to its owner's hand at the beginning of the next end step. When you do, draw a card.",
            "return that card to the battlefield under its owner's control. It gains haste.",
            "return that card to the battlefield under its owner's control at the beginning of the next end step. It gains haste.",
            "return that card to the battlefield under its owner's control at the beginning of the next end step. Put a +1/+1 counter on that creature.",
        ] {
            let text = format!("{event}{rest}");
            assert!(!understood(&creature(&text)), "{text}");
        }
        // Without the second sentence, or with one about something else, it's understood.
        for rest in [
            "you may draw a card.",
            "return that card to its owner's hand at the beginning of the next end step.",
            "return that card to the battlefield under its owner's control at the beginning of the next end step.",
            "return that card to the battlefield under its owner's control at the beginning of the next end step. You gain 2 life.",
        ] {
            let text = format!("{event}{rest}");
            assert!(understood(&creature(&text)), "{text}");
        }
    }
}

#[test]
fn if_you_do_after_a_time_asks_what_the_delayed_ability_did() {
    cr!("603.7", "603.7c", "608.2c");
    let text = "exile it at the beginning of the next end step. If you do, draw a card.";
    let (mut t, _) = cast(text);
    assert_eq!(t.hand_size(P0), 0, "not as the first ability resolves");
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.in_exile("Test Creature"));
    assert_eq!(t.hand_size(P0), 1);
    // It died before: there's nothing to exile, and no card.
    let (mut t, _) = cast(text);
    let c = t.named_on_battlefield("Test Creature")[0];
    t.g.destroy(c, None);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Test Creature"));
    assert_eq!(t.hand_size(P0), 0);
}
