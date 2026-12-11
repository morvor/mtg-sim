//! CR 608.2c ("read the whole text and apply the rules of English to the text"): "that
//! player", "they", "their" in a triggered ability refer to a player the text names. A
//! trigger condition with several events naming different players ("Whenever a source an
//! opponent controls deals damage to you or a permanent you control") names no single
//! player, so such a pronoun in its effect has no antecedent and the ability isn't
//! understood: the compiler leaves it unsupported rather than guessing a player. The
//! trigger grammar marks that case `PlayerRef::NoSinglePlayer`, distinct from a "for each
//! player" loop's `PlayerRef::Iterated` (referent-sweep-1: the two used to share
//! `Iterated`, so a pronoun with no antecedent could pass for the loop's player, as in Elesh
//! Norn's "unless they pay {1}", forge-compare-2).

use mtg_engine::ability::{AbilityDef, AbilityKind, Body, Effect, PlayerRef, TriggerCond};
use mtg_engine::oracle::{self, CompileContext, Compiled};
use mtg_engine::types::TypeLine;
use mtg_engine::*;
use serde_json::Value as Json;

fn compile(text: &str) -> Compiled {
    let tl = TypeLine::parse("Creature — Bear");
    let ctx = CompileContext {
        card_name: "Probe",
        full_name: "Probe",
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: Some("2"),
        toughness: Some("2"),
    };
    oracle::compile(text, &ctx)
}

fn unsupported(text: &str) -> Vec<String> {
    compile(text).unsupported
}

/// The player offered each optional payment (`Effect::PayOptional`) of the compiled
/// abilities of `text`, read through the instructions around it: "you" in an instruction
/// performed as another player (`Effect::AsPlayer`) is that player, and a loop's player
/// (`Iterated` in `Effect::ForEachPlayer`) is "each of" the players looped over.
fn payers(text: &str) -> Vec<String> {
    fn walk(v: &Json, around: &mut Vec<(bool, Json)>, out: &mut Vec<String>) {
        match v {
            Json::Object(m) => {
                for (k, x) in m {
                    if k == "PayOptional" {
                        let mut who = x["who"].clone();
                        let mut each = None;
                        for (is_loop, outer) in around.iter().rev() {
                            if !is_loop && who == "You" {
                                who = outer.clone();
                            } else if *is_loop && who == "Iterated" {
                                each = Some(outer.clone());
                                break;
                            }
                        }
                        out.push(match each {
                            Some(players) => format!("each of {players}"),
                            None => who.to_string(),
                        });
                    }
                    let frame = match k.as_str() {
                        "AsPlayer" => Some((false, x["who"].clone())),
                        "ForEachPlayer" => Some((true, x["who"].clone())),
                        _ => None,
                    };
                    let pushed = frame.map(|f| around.push(f)).is_some();
                    walk(x, around, out);
                    if pushed {
                        around.pop();
                    }
                }
            }
            Json::Array(a) => a.iter().for_each(|x| walk(x, around, out)),
            _ => {}
        }
    }
    let abilities = serde_json::to_value(&compile(text).abilities).unwrap();
    let mut out = Vec::new();
    walk(&abilities, &mut Vec::new(), &mut out);
    out
}

const NO_SINGLE: &str =
    "Whenever a source an opponent controls deals damage to you or a permanent you control, ";

#[test]
fn a_pronoun_after_a_trigger_naming_no_single_player_isnt_understood() {
    cr!("608.2c");
    for effect in [
        // (Read as the loop's player before the trigger's mark had its own value: the
        // payment was offered to no one.)
        "you draw a card unless they pay {1}.",
        "put a +1/+1 counter on this creature unless they pay {1}.",
        "you draw a card unless that player pays {1}.",
        "that player loses 2 life.",
        "they lose 2 life.",
        "that player may draw a card.",
        "that player's life total becomes 1.",
        "look at the top card of that player's library.",
        "you gain life equal to the number of cards in their hand.",
    ] {
        let text = format!("{NO_SINGLE}{effect}");
        assert_eq!(unsupported(&text).len(), 1, "{text}");
    }
}

#[test]
fn a_player_the_text_names_after_such_a_trigger_is_the_one_offered_the_payment() {
    // 118.12a: "[Do something] unless [a player does something else]" is "[A player may
    // do something else]. If [that player doesn't], [do something]": the player offered the
    // payment is the one the clause names, whatever the trigger condition is about.
    cr!("608.2c", "118.12", "118.12a");
    for (effect, payer) in [
        // The clause's subject (Elesh Norn's wording): that source's controller.
        (
            "that source's controller loses 2 life unless they pay {1}.",
            r#"{"ControllerOf":"TriggerOtherObject"}"#,
        ),
        // A loop's player: "they" is each player in turn (CR 608.2e's "each player").
        (
            "each player discards a card unless they pay {1}.",
            r#"each of "EachPlayer""#,
        ),
        // "Any player may [pay]. If no one does" (118.12): every player is offered it.
        (
            "any player may pay {2}. If no one does, draw a card.",
            r#"each of "EachPlayer""#,
        ),
    ] {
        let text = format!("{NO_SINGLE}{effect}");
        assert_eq!(unsupported(&text), Vec::<String>::new(), "{text}");
        assert_eq!(payers(&text), vec![payer.to_string()], "{text}");
    }
}

#[test]
fn an_ability_naming_no_single_player_is_rejected_whatever_built_it() {
    cr!("608.2c");
    // The safety net behind every pattern: a compiled ability that still holds the mark
    // isn't understood, even where a pattern copied the trigger's player into its body.
    let body = |who| {
        Body::effect(Effect::LoseLife {
            who,
            n: mtg_engine::ability::Value::Const(2),
        })
    };
    let def = |who| {
        AbilityDef::new(
            AbilityKind::Triggered(mtg_engine::ability::TriggeredAbility::new(
                TriggerCond::Dies(mtg_engine::ability::Filter::Source),
                body(who),
            )),
            "test",
        )
    };
    use oracle::patterns::oracle_hardening_referents::has_no_referent;
    assert!(has_no_referent(&def(PlayerRef::NoSinglePlayer)));
    assert!(!has_no_referent(&def(PlayerRef::Iterated)));
    assert!(!has_no_referent(&def(PlayerRef::TriggerPlayer)));
}
