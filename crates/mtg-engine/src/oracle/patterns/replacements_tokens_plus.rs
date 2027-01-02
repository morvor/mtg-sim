//! "If one or more tokens would be created under your control, those tokens plus a Clue
//! token are created instead." (Case of the Pilfered Proof, Peregrin Took, Queen Allenal of
//! Ruadach, Chatterfang's "plus that many 1/1 green Squirrel creature tokens"), "If you
//! would create one or more artifact tokens, instead create those tokens plus an additional
//! Map token." (Worldwalker Helm): the creation event is replaced with one that also creates
//! other tokens, by the same player and under the same player's control as the ones they're
//! added to (CR 614.1a, 111.1; `ReplacementAction::PlusTokens`). The first wording asks under
//! whose control the tokens would be created, the second who would create them: with Crafty
//! Cutpurse those are different players. The replacement doesn't apply to its own result
//! (CR 614.5), so the additional tokens don't make more. So does "If you would create one or
//! more Treasure tokens, instead create those tokens plus an additional Treasure token."
//! (Xorn): the additional one is the predefined token (CR 111.10a), whatever the others are
//! besides Treasures (Vraska, Soul of Stone's are creatures too).

use super::StaticPattern;
use crate::ability::*;
use crate::oracle::phrases::*;
use crate::oracle::CompileContext;

/// "a Clue token", "an additional Food token", "a 1/1 green Frog creature token", "that
/// many 1/1 green Squirrel creature tokens": the tokens and how many.
fn plus_tokens(s: &str) -> Option<(TokenSpec, Value)> {
    let s = end(s);
    let (count, rest) = if let Some(r) = s.strip_prefix("that many ") {
        (Value::EventAmount, r)
    } else if let Some(r) = s
        .strip_prefix("an additional ")
        .or_else(|| s.strip_prefix("a "))
        .or_else(|| s.strip_prefix("an "))
    {
        (Value::c(1), r.strip_prefix("additional ").unwrap_or(r))
    } else {
        return None;
    };
    let plural = matches!(count, Value::EventAmount);
    let (word, tail) = split_word(rest);
    if let Some(spec) = crate::tokens::predefined(word) {
        let ok = if plural {
            tail.trim() == "tokens"
        } else {
            tail.trim() == "token"
        };
        return ok.then_some((spec, count));
    }
    let desc = if plural {
        rest.strip_suffix(" tokens").map(|r| format!("{r} token"))?
    } else {
        rest.to_string()
    };
    Some((
        crate::oracle::effects::parse_token_description(&desc)?,
        count,
    ))
}

/// The tokens an event creates, as the replacement's condition describes them: "tokens"
/// (`Filter::Any`), "creature tokens", "artifact tokens".
fn created_tokens(kind: &str) -> Option<Filter> {
    if kind == "tokens" {
        return Some(Filter::Any);
    }
    let (tokens, plural, tail) = parse_object_phrase(kind)?;
    if !plural || !end(tail).is_empty() || matches!(tokens, Filter::Any) {
        return None;
    }
    Some(tokens)
}

fn tokens_plus(l: &str, text: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    let l = end(l);
    if let Some(r) = l.strip_prefix("if you would create a ") {
        return each_also(r, text);
    }
    let (event, plus) = if let Some(r) = l.strip_prefix("if one or more ") {
        let (kind, r) = r.split_once(" would be created under your control, those tokens plus ")?;
        let plus = r.strip_suffix(" are created instead")?;
        let who = PlayerFilter::You;
        let event = match created_tokens(kind)? {
            Filter::Any => ReplacementEvent::CreateTokens(who),
            tokens => ReplacementEvent::CreateTokensMatching { who, tokens },
        };
        (event, plus)
    } else {
        let r = l.strip_prefix("if you would create one or more ")?;
        let (kind, plus) = r.split_once(", instead create those tokens plus ")?;
        let event = ReplacementEvent::TokensCreatedBy {
            who: PlayerFilter::You,
            tokens: created_tokens(kind)?,
        };
        (event, plus)
    };
    let (spec, count) = plus_tokens(plus)?;
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Replacement(
            ReplacementDef {
                event,
                action: ReplacementAction::PlusTokens { spec, count },
                self_replacement: false,
                optional: false,
            },
        ))),
        text,
    )])
}

/// "If you would create a Food token, instead create a Food token and a Treasure token."
/// (Bilbo, Fellow Conspirator): creating some number of tokens of that predefined kind
/// creates that many of the other kind too (CR 614.1a). Each such effect applies once to
/// the event (CR 614.5), so two of them make twice that many of the other kind.
fn each_also(r: &str, text: &str) -> Option<Vec<Ability>> {
    let (kind, r) = r.split_once(" token, instead create a ")?;
    let (same, other) = r.split_once(" token and a ")?;
    let other = other.strip_suffix(" token")?;
    if same != kind || other == kind || kind.contains(' ') {
        return None;
    }
    let kind_spec = crate::tokens::predefined(kind)?;
    let spec = crate::tokens::predefined(other)?;
    let sub = kind_spec.subtypes.first()?.clone();
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Replacement(
            ReplacementDef {
                event: ReplacementEvent::TokensCreatedBy {
                    who: PlayerFilter::You,
                    tokens: Filter::Subtype(sub),
                },
                action: ReplacementAction::PlusTokens {
                    spec,
                    count: Value::EventAmount,
                },
                self_replacement: false,
                optional: false,
            },
        ))),
        text,
    )])
}

inventory::submit! { StaticPattern { name: "replacements: those tokens plus other tokens are created instead", priority: 80, parse: tokens_plus } }
