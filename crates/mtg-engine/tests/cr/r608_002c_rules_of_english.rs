//! CR 608.2c ("read the whole text and apply the rules of English to the text"): what "it",
//! "that creature", "that opponent" and "its controller" are, and how far "unless" and a
//! delayed ability reach, in texts that no card has yet. The cards that have a wording like
//! these are played in `cards/cards7_review.rs`; every other wording has to be read right or
//! refused.

use mtg_engine::ability::{AbilityKind, Effect};
use mtg_engine::oracle::{self, CompileContext};
use mtg_engine::types::TypeLine;
use mtg_engine::*;

/// The effect of the only ability with this text on a card of this type; `None` if it isn't
/// understood.
fn compiled(type_line: &str, text: &str) -> Option<Effect> {
    let tl = TypeLine::parse(type_line);
    let creature = type_line.contains("Creature");
    let ctx = CompileContext {
        card_name: "Probe",
        full_name: "Probe",
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: creature.then_some("2"),
        toughness: creature.then_some("2"),
    };
    let c = oracle::compile(text, &ctx);
    if !c.unsupported.is_empty() {
        return None;
    }
    assert_eq!(c.abilities.len(), 1, "{text}");
    match &c.abilities[0].kind {
        AbilityKind::Triggered(t) => Some(t.body.effect.clone()),
        AbilityKind::Spell(s) => Some(s.body.effect.clone()),
        k => panic!("{text}: {k:?}"),
    }
}

fn json(e: &Effect) -> String {
    serde_json::to_value(e).unwrap().to_string()
}

/// The effect of the triggered ability with this text, as JSON.
fn effect(text: &str) -> Option<String> {
    compiled("Artifact Creature — Vehicle", text).map(|e| json(&e))
}

/// The instructions of a sorcery with this text, by name, without those that only remember
/// something for another one.
fn instructions(text: &str) -> Option<Vec<String>> {
    let parts = match compiled("Sorcery", text)? {
        Effect::Seq(v) => v,
        e => vec![e],
    };
    let name = |e: &Effect| match serde_json::to_value(e).unwrap() {
        serde_json::Value::Object(m) => m.keys().next().unwrap().clone(),
        v => v.to_string(),
    };
    Some(
        parts
            .iter()
            .map(name)
            .filter(|n| !n.starts_with("Store"))
            .collect(),
    )
}

/// Each text's effect contains each of the parts.
fn check(cases: &[(&str, &[&str])]) {
    for (text, parts) in cases {
        let e = effect(text).unwrap_or_else(|| panic!("not understood: {text}"));
        for p in *parts {
            assert!(e.contains(p), "{text}\n  has no {p}\n  {e}");
        }
    }
}

#[test]
fn it_is_the_source_the_condition_is_about() {
    cr!("608.2c", "603.4");
    check(&[
        (
            "Whenever a creature dies, if ~ isn't a creature, put a charge counter on it.",
            &[r#""AddCounters":{"kind":"charge","n":{"Const":1},"what":"This"}"#],
        ),
        (
            "Whenever another creature enters, if ~'s power is 4 or greater, put a +1/+1 counter on it.",
            &[r#""what":"This""#],
        ),
        (
            "Whenever a creature dies, if there are three or more soul counters on ~, sacrifice it and draw three cards.",
            &[r#""SacrificeObjects":{"what":"This"}"#],
        ),
        (
            "Whenever another creature dies, if ~ is untapped, put a +1/+1 counter on him.",
            &[r#""what":"This""#],
        ),
        (
            "Whenever a creature you control attacks, if ~ is tapped, untap her.",
            &[r#""Untap":{"what":"This"}"#],
        ),
    ]);
}

#[test]
fn that_noun_is_still_the_event_s_object() {
    cr!("608.2c", "603.4");
    check(&[
        // After "it": both are named.
        (
            "Whenever a creature dies, if ~ isn't a creature, put a charge counter on it. Exile that card.",
            &[r#""kind":"charge","n":{"Const":1},"what":"This""#, r#""Exile":"#, r#""what":"TriggerLki""#],
        ),
        (
            "Whenever a creature you control attacks alone, if ~ is untapped, tap it. If you do, that creature gets +2/+2 until end of turn.",
            &[r#""Tap":{"what":"This"}"#, r#""what":"TriggerObject""#],
        ),
        // Before any "it".
        (
            "Whenever a creature an opponent controls dies, if ~ has fewer than three charge counters on it, return that card to the battlefield under your control.",
            &[r#""what":"TriggerLki""#],
        ),
        (
            "Whenever a creature an opponent controls dies, if ~ has fewer than three charge counters on it, exile that card and put a charge counter on ~.",
            &[r#""Exile":"#, r#""what":"TriggerLki""#, r#""kind":"charge","n":{"Const":1},"what":"This""#],
        ),
    ]);
    // "That card" is one the effect named itself.
    let e = effect(
        "Whenever a creature dies, if ~ is tapped, untap it and exile the top card of your library. You may play that card this turn.",
    )
    .expect("understood");
    assert!(e.contains(r#""Untap":{"what":"This"}"#), "{e}");
    assert!(!e.contains("TriggerLki"), "{e}");
}

#[test]
fn it_is_the_event_s_object_where_it_cant_be_the_source() {
    cr!("608.2c", "603.4");
    check(&[
        // The source's controller is "you".
        (
            "Whenever a creature dies, if ~ is untapped, its controller loses 1 life.",
            &[r#""LoseLife":{"n":{"Const":1},"who":{"ControllerOf":"TriggerLki"}}"#],
        ),
        (
            "Whenever a creature attacks you, if ~ is untapped, tap it. It doesn't untap during its controller's next untap step.",
            &[r#""Tap":{"what":"TriggerObject"}"#],
        ),
        (
            "Whenever an opponent casts a spell, if ~ is untapped, counter it unless its controller pays {1}.",
            &[r#""CounterSpell":{"what":"TriggerSpell"}"#, r#""ControllerOf":"TriggerSpell""#],
        ),
        (
            "Whenever a creature an opponent controls dies, if ~ has three or more charge counters on it, exile it. Its controller loses 1 life.",
            &[r#""Exile":"#, r#""what":"TriggerLki""#, r#""ControllerOf":"TriggerLki""#],
        ),
        // It's countered, copied, fought, dealt damage or attached to by the source.
        (
            "Whenever an opponent casts a spell, if ~ is untapped, counter it.",
            &[r#""CounterSpell":{"what":"TriggerSpell"}"#],
        ),
        (
            "Whenever a creature an opponent controls enters, if ~ is untapped, ~ fights it.",
            &[r#""Fight":{"a":"This","b":"TriggerObject"}"#],
        ),
        (
            "Whenever a creature an opponent controls enters, if ~ is untapped, ~ deals 1 damage to it.",
            &[r#""source":"This","to":"TriggerObject""#],
        ),
        (
            "Whenever a creature you control attacks, if ~ is tapped, ~ becomes a copy of it until end of turn.",
            &[r#""of":"TriggerObject","what":"This""#],
        ),
        (
            "Whenever a creature enters under your control, if ~ isn't attached to a creature, attach ~ to it.",
            &[r#""Attach":{"to":"TriggerObject","what":"This"}"#],
        ),
        // The source is on the battlefield, under your control, already.
        (
            "Whenever a creature dies, if ~ is untapped, return it to the battlefield under your control.",
            &[r#""what":"TriggerLki""#],
        ),
        (
            "Whenever a creature an opponent controls attacks you, if ~ is untapped, gain control of it.",
            &[r#""GainControl":"#, r#""what":"TriggerObject""#],
        ),
    ]);
}

#[test]
fn a_text_that_means_two_objects_by_it_isnt_understood() {
    cr!("608.2c");
    for text in [
        // "It" can't be the dead creature and "its controller" can't be the source's.
        "Whenever a creature dies, if ~ is untapped, put a +1/+1 counter on it and its controller loses 1 life.",
        // Counters on a spell.
        "Whenever you cast a noncreature spell, if ~ isn't a creature, copy that spell. You may choose new targets for the copy. Put a charge counter on it.",
    ] {
        assert_eq!(effect(text), None, "{text}");
    }
}

#[test]
fn that_opponent_is_who_lost_the_permanent() {
    cr!("608.2c");
    // Each time the player is looked up before the permanent changes hands.
    for (text, control) in [
        (
            "Gain control of target creature an opponent controls until end of turn. Untap that creature. That opponent draws a card.",
            "GainControl",
        ),
        (
            "Gain control of target artifact an opponent controls. You draw a card. That opponent draws a card.",
            "GainControl",
        ),
        (
            "Gain control of target nonland permanent an opponent controls, then that opponent draws three cards.",
            "GainControl",
        ),
        (
            "Exchange control of target creature you control and target creature an opponent controls. That opponent draws a card.",
            "ExchangeControl",
        ),
        (
            "You may gain control of target creature an opponent controls until end of turn. If you do, that opponent draws a card.",
            "GainControl",
        ),
    ] {
        let e = json(&compiled("Sorcery", text).unwrap_or_else(|| panic!("not understood: {text}")));
        let looked_up = e.find("ControllerOf").unwrap_or_else(|| panic!("{text}\n  {e}"));
        assert!(looked_up < e.find(control).unwrap(), "{text}\n  {e}");
        assert_eq!(e.matches("ControllerOf").count(), 1, "{text}\n  {e}");
    }
    // The X of a sentence between is still determined where that sentence stands.
    let text = "Gain control of target creature an opponent controls. You gain X life, where X is that creature's power. That opponent loses X life.";
    let e = json(&compiled("Sorcery", text).unwrap_or_else(|| panic!("not understood: {text}")));
    let at = |part: &str| e.find(part).unwrap_or_else(|| panic!("no {part}: {e}"));
    assert!(at("ControllerOf") < at("GainControl"), "{e}");
    assert!(at("GainControl") < at("StoreValue"), "{e}");
}

#[test]
fn that_creature_is_not_a_card_in_another_zone() {
    cr!("608.2c");
    for text in [
        "Whenever another creature you control enters, exile up to one target card from a graveyard. If a card is put into exile this way, that creature gets +1/+1 until end of turn.",
        "Whenever another creature you control enters, exile up to one target creature card from a graveyard. If you exiled a creature card this way, that creature gets +1/+1 until end of turn.",
    ] {
        let e = effect(text).unwrap_or_else(|| panic!("not understood: {text}"));
        assert!(e.contains(r#""what":"TriggerObject""#), "{text}\n  {e}");
    }
    // A card put onto the battlefield is that creature.
    let text = "Whenever another creature you control enters, you may return target creature card from your graveyard to the battlefield. If a creature card is put onto the battlefield this way, that creature gains haste until end of turn.";
    let e = effect(text).unwrap_or_else(|| panic!("not understood: {text}"));
    assert!(e.contains(r#""kind":"Haste""#), "{text}\n  {e}");
    assert!(!e.contains("TriggerObject"), "{text}\n  {e}");
}

#[test]
fn sentences_about_what_a_delayed_ability_gives_you_belong_to_it() {
    cr!("608.2c", "603.7", "603.7c");
    interp!("sentences-after-a-delayed-gain-of-control");
    for (text, expected) in [
        (
            "At the beginning of the next combat phase this turn, gain control of target creature until end of turn. Untap it. It gains haste until end of turn. Draw a card.",
            &["DelayedTrigger", "Draw"][..],
        ),
        (
            "At the beginning of your next upkeep, gain control of target creature an opponent controls. Untap it. It gains haste until end of turn.",
            &["DelayedTrigger"][..],
        ),
        (
            "Exile target creature you control. At the beginning of the next end step, return it to the battlefield under its owner's control. It gains haste.",
            &["Exile", "AtNext"][..],
        ),
        (
            "Exile target creature you control. At the beginning of the next end step, return it to the battlefield under its owner's control. Draw a card.",
            &["Exile", "AtNext", "Draw"][..],
        ),
    ] {
        assert_eq!(
            instructions(text).as_deref(),
            Some(expected.iter().map(|s| s.to_string()).collect::<Vec<_>>().as_slice()),
            "{text}"
        );
    }
}

#[test]
fn if_you_do_after_a_delayed_instruction_is_about_that_instruction() {
    cr!("608.2c", "603.7", "603.12");
    for text in [
        "Untap target creature you control. At the beginning of the next end step, return it to its owner's hand. If you do, create a Treasure token.",
        "Untap target creature you control. At the beginning of the next end step, return it to its owner's hand. When you do, draw a card.",
        "Untap target creature you control. At the beginning of the next end step, sacrifice it. When you do, destroy target creature.",
        "Untap target creature you control. At the beginning of the next end step, put it on the bottom of its owner's library. When you do, draw a card.",
    ] {
        let i = instructions(text).unwrap_or_else(|| panic!("not understood: {text}"));
        assert_eq!(i.len(), 2, "{text}: {i:?}");
        assert_eq!(i[0], "Untap");
        assert!(["AtNext", "DelayedTrigger"].contains(&i[1].as_str()), "{text}: {i:?}");
    }
}

#[test]
fn unless_offers_everything_its_player_would_do() {
    cr!("608.2c", "118.12a");
    // One payment, or another instruction for the spell's controller.
    for (text, expected) in [
        (
            "Counter target spell unless its controller pays {1} and 1 life.",
            &["PayOptional"][..],
        ),
        (
            "Counter target spell unless its controller pays {2} and draw a card.",
            &["PayOptional", "Draw"][..],
        ),
        (
            "Destroy target creature unless its controller pays 3 life, then draw a card.",
            &["PayOptional", "Draw"][..],
        ),
    ] {
        assert_eq!(
            instructions(text).as_deref(),
            Some(
                expected
                    .iter()
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
                    .as_slice()
            ),
            "{text}"
        );
    }
    // A draw is part of what's offered (Tresserhorn's Lord, Returned).
    let e = effect("When ~ enters, sacrifice it unless you pay 3 life and have target opponent draw two cards.")
        .expect("understood");
    assert!(e.starts_with(r#"{"PayOptional":"#), "{e}");
    // What isn't a cost the engine can offer yet: never "do it whether or not you pay".
    for text in [
        "When ~ enters, sacrifice it unless you sacrifice a land and lose 3 life.",
        "At the beginning of your upkeep, sacrifice ~ unless you pay {2} and draw a card.",
        "When ~ enters, sacrifice it unless you pay 3 life, then have target opponent draw two cards.",
    ] {
        assert_eq!(effect(text), None, "{text}");
    }
    for text in [
        "Destroy target creature unless any opponent has you draw a card and gain 2 life.",
        "Destroy target creature unless its controller sacrifices a land and that player loses 2 life.",
    ] {
        assert_eq!(instructions(text), None, "{text}");
    }
}
