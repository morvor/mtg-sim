//! "Then they put all cards exiled with ~ on the bottom of their library in a random
//! order." (Possibility Storm): every card exiled with the source that is still in exile
//! goes to the bottom of its owner's library (CR 400.3), in a random order (CR 401.4).
//! The cards exiled with it are those its linked exile instructions exiled (CR 607.2a): the
//! spell and the cards exiled until one shared a card type, including that one if it
//! wasn't cast (Possibility Storm's ruling).

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;

fn exiled_with_to_bottom(l: &str, _b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let l = l.strip_prefix("then ").unwrap_or(l);
    // The player who puts them: "they" (the player the ability is about), or nobody named.
    let r = l
        .strip_prefix("they put ")
        .or_else(|| l.strip_prefix("that player puts "))
        .or_else(|| l.strip_prefix("put "))?;
    let r = r.strip_prefix("all ")?;
    let (what, rest) = r.split_once(" on the bottom of ")?;
    if !matches!(
        rest,
        "their library in a random order"
            | "their owner's library in a random order"
            | "their owners' libraries in a random order"
            | "its owner's library in a random order"
    ) {
        return None;
    }
    let kind = what.strip_suffix(" exiled with ~")?;
    let (f, plural, tail) = parse_object_phrase(kind)?;
    if !plural || !end(tail).is_empty() || f.zone().is_some() {
        return None;
    }
    let sel = Sel::All(Filter::And(vec![
        f,
        Filter::In(Box::new(Sel::Linked)),
        Filter::InZone(ZoneKind::Exile),
    ]));
    let mut to = Destination::zone(ZoneKind::Library);
    to.position = LibraryPosition::BottomRandom;
    Some(Effect::Move { what: sel, to })
}

inventory::submit! { EffectPattern { name: "put all cards exiled with ~ on the bottom of their library in a random order", priority: 100, parse: exiled_with_to_bottom } }
