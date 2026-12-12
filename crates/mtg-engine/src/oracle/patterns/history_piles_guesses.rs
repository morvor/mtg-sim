//! "[the number of] spells or abilities that caused one or more players to guess or to
//! group cards or permanents into a pile this turn" (The Celestial Toymaker): the
//! different spells and abilities this turn whose effects made a player separate objects
//! into piles (CR 700.3, reported by `piles.rs` as [`crate::piles::GROUPED_INTO_PILES`])
//! or guess (reported by `choices.rs` as [`crate::choices::GUESSED`]), each counted once
//! however many times it did either ([`Sel::ThisTurn`] gives each object once).

use crate::ability::*;

/// The trigger conditions of the events, in the order of the wording's verbs.
fn caused(verbs: &str) -> Option<Vec<TriggerCond>> {
    let guess = || TriggerCond::PlayerAction {
        name: crate::choices::GUESSED.into(),
        who: PlayerRel::Any,
    };
    let piles = || TriggerCond::PlayerAction {
        name: crate::piles::GROUPED_INTO_PILES.into(),
        who: PlayerRel::Any,
    };
    let group = "group cards or permanents into a pile";
    Some(match verbs {
        v if v == format!("guess or to {group}") => vec![guess(), piles()],
        v if v == group => vec![piles()],
        "guess" => vec![guess()],
        _ => return None,
    })
}

/// The selection the phrase names, from its trigger conditions.
pub fn selection(conds: Vec<TriggerCond>) -> Sel {
    let cond = if conds.len() == 1 {
        conds
            .into_iter()
            .next()
            .unwrap_or(TriggerCond::AnyOf(vec![]))
    } else {
        TriggerCond::AnyOf(conds)
    };
    Sel::ThisTurn(Box::new(cond))
}

/// Whether `c` is one of the conditions this module makes, and which verbs it words:
/// (guess, group).
pub fn verbs_of(c: &TriggerCond) -> Option<(bool, bool)> {
    let one = |c: &TriggerCond| match c {
        TriggerCond::PlayerAction {
            name,
            who: PlayerRel::Any,
        } if name == crate::choices::GUESSED => Some((true, false)),
        TriggerCond::PlayerAction {
            name,
            who: PlayerRel::Any,
        } if name == crate::piles::GROUPED_INTO_PILES => Some((false, true)),
        _ => None,
    };
    match c {
        TriggerCond::AnyOf(v) if v.len() == 2 => {
            let (a, b) = (one(&v[0])?, one(&v[1])?);
            (a == (true, false) && b == (false, true)).then_some((true, true))
        }
        c => one(c),
    }
}

/// The count phrase after "the number of" (and "for each"): the value and the rest.
pub fn count_phrase(r: &str) -> Option<(Value, String)> {
    let r2 = r
        .strip_prefix("spells or abilities that caused one or more players to ")
        .or_else(|| r.strip_prefix("spell or ability that caused one or more players to "))?;
    let (verbs, rest) = r2.split_once(" this turn")?;
    if !(rest.is_empty() || rest.starts_with([' ', ',', '.'])) {
        return None;
    }
    let sel = selection(caused(verbs)?);
    Some((Value::CountSel(Box::new(sel)), rest.to_string()))
}
