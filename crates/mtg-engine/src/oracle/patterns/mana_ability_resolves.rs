//! "Whenever a mana ability of [object] resolves" (CR 605.3b: a mana ability resolves
//! immediately after it's activated), with "the amount of mana [it] produced" as the
//! event's amount (Tyvar the Bellicose's granted ability: "Whenever a mana ability of this
//! creature resolves, put a number of +1/+1 counters on it equal to the amount of mana
//! this creature produced."). [`TriggerCond::ManaAbilityResolves`].

use super::TriggerPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;

fn mana_ability_resolves(t: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    let r = end(t.trim()).strip_prefix("a mana ability of ")?;
    let o = r.strip_suffix(" resolves")?;
    let f = if o == "~" {
        Filter::Source
    } else {
        let x = o.strip_prefix("a ").or_else(|| o.strip_prefix("an "))?;
        let (f, false, tail) = parse_object_phrase(x)? else {
            return None;
        };
        if !tail.trim().is_empty() {
            return None;
        }
        f
    };
    let it = if matches!(f, Filter::Source) {
        Sel::This
    } else {
        Sel::TriggerObject
    };
    Some((
        TriggerCond::ManaAbilityResolves(f),
        it,
        PlayerRef::TriggerPlayer,
    ))
}

inventory::submit! { TriggerPattern { name: "a mana ability of [object] resolves", priority: 100, parse: mana_ability_resolves } }

/// "the amount of mana ~ produced", "the amount of mana it produced" in a triggered
/// ability whose event is a mana ability resolving: the event's amount. Read by the value
/// grammar (`value_grammar`).
pub fn amount_produced(s: &str, b: &Builder) -> Option<(Value, String)> {
    if !b.in_trigger {
        return None;
    }
    for p in [
        "the amount of mana ~ produced",
        "the amount of mana it produced",
    ] {
        if let Some(rest) = s.strip_prefix(p) {
            if rest.is_empty() || rest.starts_with([' ', ',', '.']) {
                return Some((Value::EventAmount, rest.to_string()));
            }
        }
    }
    None
}
