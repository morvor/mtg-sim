//! "Whenever another creature becomes the target of an ability of a land you control named
//! Labyrinth of Skophos, ..." (Skophos Maze-Warden): the "becomes the target" trigger
//! (CR 115.1, 603.2) limited to targeting by an activated or triggered ability whose source
//! matches ([`Filter::AbilityFrom`], the source as it last existed, CR 113.7a).

use super::TriggerPattern;
use crate::ability::*;
use crate::oracle::phrases::{end, parse_object_phrase};

fn target_of_ability_of(t: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    let t = end(t.trim());
    let (subj, src) = t.split_once(" becomes the target of an ability of ")?;
    let src = src.strip_prefix("a ").or_else(|| src.strip_prefix("an "))?;
    let (sf, false, tail) = parse_object_phrase(src)? else {
        return None;
    };
    if !tail.trim().is_empty() {
        return None;
    }
    let (base, it, player) = crate::oracle::triggers::parse_trigger_condition(&format!(
        "whenever {subj} becomes the target of a spell or ability"
    ))?;
    if !matches!(
        base,
        TriggerCond::BecomesTarget {
            by: PlayerRel::Any,
            ..
        }
    ) {
        return None;
    }
    Some((
        TriggerCond::Where {
            trigger: Box::new(base),
            cond: Condition::SelMatches(Sel::TriggerSpell, Filter::AbilityFrom(Box::new(sf))),
        },
        it,
        player,
    ))
}

inventory::submit! { TriggerPattern { name: "[object] becomes the target of an ability of [object]", priority: 100, parse: target_of_ability_of } }
