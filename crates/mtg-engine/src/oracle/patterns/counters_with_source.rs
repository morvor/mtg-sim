//! Cyclopean Tomb: "When ~ is put into a graveyard from the battlefield, at the beginning
//! of each of your upkeeps for the rest of the game, remove all mire counters from a land
//! that a mire counter was put onto with ~ but that a mire counter has not been removed
//! from with ~."
//!
//! * "at the beginning of each of your upkeeps for the rest of the game, [effect]": a
//!   delayed triggered ability lasting for the rest of the game
//!   ([`TriggerCond::ForRestOfGame`], CR 603.7b).
//! * "a [permanent] that a [kind] counter was put onto with ~ but that a [kind] counter
//!   has not been removed from with ~": the counters the source's abilities put and
//!   removed (`kw/counters_with_source.rs`).

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::{parse_clause, Builder};
use crate::oracle::phrases::end;

fn each_upkeep_for_the_rest_of_the_game(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l)
        .strip_prefix("at the beginning of each of your upkeeps for the rest of the game, ")?;
    let first = b.targets.len();
    let e = parse_clause(r, b)?;
    if b.targets.len() != first {
        b.targets.truncate(first);
        return None;
    }
    Some(Effect::DelayedTrigger {
        trigger: TriggerCond::ForRestOfGame(Box::new(TriggerCond::BeginningOf {
            step: TriggerStep::Upkeep,
            whose: PlayerRel::You,
        })),
        body: Box::new(Body::simple(vec![], e)),
        once: false,
    })
}

inventory::submit! { EffectPattern { name: "at the beginning of each of your upkeeps for the rest of the game, [effect]", priority: 100, parse: each_upkeep_for_the_rest_of_the_game } }

/// "remove all [kind] counters from a [permanent] that a [kind] counter was put onto with
/// ~ but that a [kind] counter has not been removed from with ~".
fn remove_from_one_put_with_source(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let (head, tail) = l
        .split_once(" that a ")
        .or_else(|| l.split_once(" that an "))?;
    let (kind, rest) = tail.split_once(" counter was put onto with ~ but that ")?;
    let rest = rest
        .strip_prefix("a ")
        .or_else(|| rest.strip_prefix("an "))?;
    let k2 = rest.strip_suffix(" counter has not been removed from with ~")?;
    if k2 != kind || !head.starts_with("remove all ") {
        return None;
    }
    let mut e = parse_clause(head, b)?;
    let Effect::RemoveCounters {
        what: Sel::Choose { filter, .. },
        kind: Some(k),
        ..
    } = &mut e
    else {
        return None;
    };
    if k.as_str() != kind {
        return None;
    }
    // Which lands may be chosen is the quality's (those with such counters, or all of them
    // if none has any), not only those with counters.
    let mut parts = match std::mem::replace(filter, Filter::Any) {
        Filter::And(v) => v,
        f => vec![f],
    };
    parts.retain(|f| !matches!(f, Filter::HasCounter(Some(c)) if c.as_str() == kind));
    parts.push(Filter::Custom(
        crate::kw::counters_with_source::with_source_filter(kind).into(),
    ));
    *filter = Filter::and(parts);
    Some(e)
}

inventory::submit! { EffectPattern { name: "remove all [kind] counters from a [permanent] that a [kind] counter was put onto with ~ but not removed from with ~", priority: 100, parse: remove_from_one_put_with_source } }
