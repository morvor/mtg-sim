//! Oracle pattern for reflexive triggered abilities keyed to a discarded card (CR 603.12):
//! "When you discard a [quality] card this way, [effect]" (Evie Frye: "Draw a card, then
//! discard a card. When you discard a creature card this way, target creature you control
//! can't be blocked this turn."). The ability triggers only if the preceding instruction
//! discarded a card with that quality; it has its own targets, chosen as it's put on the
//! stack. "That card" in it refers to the discarded card.
//!
//! "Discard a card, then draw a card. When you discard a nonland card this way, ..." (Fiery
//! Encore): the instruction after the discard has an outcome of its own, which says nothing
//! about the discard (a draw replaced by Underrealm Lich's "look at the top three cards
//! ..." doesn't undo it), so the ability asks what was discarded
//! ([`crate::discard_rules::DISCARDED`]), not whether the last instruction was done.

use super::r600_triggers::reflexive_body;
use super::{EffectPattern, FollowupPattern};
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::{end, parse_object_phrase};

/// The quality the discarded card has to have ("a nonland card"; none for "a card"), and the
/// reflexive ability.
fn parse(l: &str, b: &mut Builder) -> Option<(Option<Filter>, Body)> {
    let r = end(l).strip_prefix("when you discard ")?;
    let (card, effect) = r.split_once(" this way, ")?;
    let card = card
        .strip_prefix("a ")
        .or_else(|| card.strip_prefix("an "))?;
    let filter = if card == "card" {
        None
    } else {
        let (f, _, tail) = parse_object_phrase(card)?;
        if !end(tail).is_empty() {
            return None;
        }
        Some(f)
    };
    // "... equal to that card's mana value" (Narset of the Ancient Way): its mana value.
    let rewritten = effect.contains("that card's");
    let effect = effect
        .replace("that card's", "its")
        .replace("that card", "it");
    // The rewritten "its" still means that card (see `Builder::its_is_it`).
    let saved = b.its_is_it;
    b.its_is_it = saved || rewritten;
    let body = reflexive_body(&effect, b);
    b.its_is_it = saved;
    Some((filter, body?))
}

fn when_you_discard_this_way(l: &str, b: &mut Builder) -> Option<Effect> {
    let (filter, body) = parse(l, b)?;
    // The discard just performed stored the discarded cards as "it" and recorded whether
    // anything was discarded (an optional discard that was declined discards nothing).
    let discarded = Sel::Var(vars::IT);
    let mut conds = vec![
        Condition::PrevHappened,
        Condition::SelNonEmpty(discarded.clone()),
    ];
    if let Some(f) = filter {
        conds.push(Condition::SelMatches(discarded, f));
    }
    Some(Effect::If {
        cond: Condition::And(conds),
        then: Box::new(Effect::Reflexive {
            body: Box::new(body),
        }),
        otherwise: Box::new(Effect::Noop),
    })
}

inventory::submit! { EffectPattern { name: "reflexive: when you discard a card this way", priority: 0, parse: when_you_discard_this_way } }

/// Whether `e` is "discard a card, then [other instructions]": a discard by you that is
/// performed whenever `e` is (so it always records what it discarded), with an instruction
/// after it.
fn discards_then_continues(e: &Effect) -> bool {
    let Effect::Seq(v) = e else {
        return false;
    };
    let discard = v.iter().rposition(|x| {
        matches!(
            x,
            Effect::Discard {
                who: PlayerRef::You,
                ..
            }
        )
    });
    discard.is_some_and(|i| {
        v[i + 1..]
            .iter()
            .any(|x| !crate::trigger_timing::is_bookkeeping(x))
    })
}

/// "Discard a card, then draw a card. When you discard a [quality] card this way, ...".
fn when_you_discard_before_the_last(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    if !discards_then_continues(prev) {
        return false;
    }
    let Some((filter, body)) = parse(l, b) else {
        return false;
    };
    let discarded = Sel::Var(crate::discard_rules::DISCARDED);
    let mut conds = vec![Condition::SelNonEmpty(discarded.clone())];
    if let Some(f) = filter {
        conds.push(Condition::SelMatches(discarded.clone(), f));
    }
    let reflexive = Effect::If {
        cond: Condition::And(conds),
        // "That card" in the ability is the discarded one, not what a later instruction
        // moved.
        then: Box::new(Effect::Seq(vec![
            Effect::Store {
                var: vars::IT,
                sel: discarded,
            },
            Effect::Reflexive {
                body: Box::new(body),
            },
        ])),
        otherwise: Box::new(Effect::Noop),
    };
    let old = std::mem::take(prev);
    *prev = Effect::seq(vec![old, reflexive]);
    true
}

inventory::submit! { FollowupPattern { name: "reflexive: when you discard a card this way (discard, then ...)", priority: 0, apply: when_you_discard_before_the_last } }
