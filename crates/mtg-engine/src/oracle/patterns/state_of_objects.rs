//! "Whenever a creature has four or more fuse counters on it, ..." (Bomb Squad): a state
//! trigger for each permanent in that state (CR 603.8, [`TriggerCond::StateOf`]); "it" is
//! that permanent.

use super::TriggerPattern;
use crate::ability::*;
use crate::oracle::phrases::{end, parse_number, parse_object_phrase};

fn has_counters(t: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    let t = end(t.trim());
    let (subj, r) = t.split_once(" has ")?;
    let noun = subj
        .strip_prefix("a ")
        .or_else(|| subj.strip_prefix("an "))?;
    let (n, r) = parse_number(r)?;
    let r = r.trim_start().strip_prefix("or more ")?;
    let kind = r.strip_suffix(" counters on it")?;
    if kind.contains(' ') || kind.is_empty() {
        return None;
    }
    let (f, false, tail) = parse_object_phrase(noun)? else {
        return None;
    };
    if !tail.trim().is_empty() {
        return None;
    }
    let f = Filter::and(vec![
        f,
        Filter::CounterCount(Some(kind.into()), Cmp::Ge, Box::new(n)),
    ]);
    Some((
        TriggerCond::StateOf(f),
        Sel::TriggerObject,
        PlayerRef::ControllerOf(Box::new(Sel::TriggerObject)),
    ))
}

inventory::submit! { TriggerPattern { name: "a [permanent] has N or more [kind] counters on it (state trigger)", priority: 100, parse: has_counters } }
