//! "The last [object] ... this turn": the last of the objects this turn's events were
//! about ([`Sel::Last`] of [`Sel::ThisTurn`], in the order of the events):
//!
//! - "the last card you drew this turn" (Jandor's Ring's cost "Discard the last card you
//!   drew this turn"): the card drawn by your latest draw this turn, if it's still the
//!   same object (CR 121.1, 400.7: a card that left your hand is a new object);
//! - "the controller of the last [spells] that dealt damage to you this turn"
//!   (Suffocation): the spell of your latest damage event from such a spell this turn,
//!   as it was then, and its controller as it last existed (CR 120.3, 608.2h).

use super::CostPattern;
use crate::ability::*;
use crate::oracle::phrases::*;

/// Whether `r` ends a phrase.
fn ends(r: &str) -> bool {
    r.is_empty() || r.starts_with([' ', ',', '.', '\'', '"'])
}

/// "the last card you drew this turn", "the last red instant or sorcery spell that dealt
/// damage to you this turn": the selection and the rest of the text.
pub fn last_this_turn(s: &str) -> Option<(Sel, &str)> {
    let r = s.strip_prefix("the last ")?;
    if let Some(rest) = r.strip_prefix("card you drew this turn") {
        if !ends(rest) {
            return None;
        }
        let cond = TriggerCond::Draws {
            who: PlayerRel::You,
        };
        return Some((Sel::Last(Box::new(Sel::ThisTurn(Box::new(cond)))), rest));
    }
    let m = " that dealt damage to you this turn";
    let i = r.find(m)?;
    let rest = &r[i + m.len()..];
    if !ends(rest) {
        return None;
    }
    let (f, false, tail) = parse_object_phrase(&r[..i])? else {
        return None;
    };
    // Only spells: a permanent source's "last" damage needs damage-event order the
    // selection doesn't keep for a source that dealt damage again (each object once).
    if !tail.trim().is_empty() || !is_spell_filter(&f) {
        return None;
    }
    let cond = TriggerCond::DealsDamage {
        source: f,
        to: DamageRecipient::Player(PlayerRel::You),
        combat_only: false,
    };
    Some((Sel::Last(Box::new(Sel::ThisTurn(Box::new(cond)))), rest))
}

/// Whether the filter describes spells ("red instant or sorcery spell").
fn is_spell_filter(f: &Filter) -> bool {
    match f {
        Filter::Spell => true,
        Filter::And(v) => v.iter().any(is_spell_filter),
        _ => false,
    }
}

/// "Discard the last card you drew this turn" (a cost, CR 118.3): only that card, and
/// only while it's still in your hand.
fn discard_last_drawn(s: &str) -> Option<CostPart> {
    let r = s.strip_prefix("discard ")?;
    let (sel, rest) = last_this_turn(r)?;
    if !rest.trim().is_empty()
        || !matches!(&sel, Sel::Last(x) if matches!(x.as_ref(), Sel::ThisTurn(c) if matches!(c.as_ref(), TriggerCond::Draws { .. })))
    {
        return None;
    }
    Some(CostPart::Discard {
        filter: Filter::In(Box::new(sel)),
        count: Value::Const(1),
        random: false,
    })
}

inventory::submit! { CostPattern { name: "discard the last card you drew this turn", priority: 100, parse: discard_last_drawn } }
