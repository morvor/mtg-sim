//! "Whenever a creature dealt damage by enchanted creature this turn dies, put a +1/+1
//! counter on that creature." (Vampiric Embrace): the condition names two creatures, and the
//! one that died is no longer a permanent a counter could be put on (it's a new object in a
//! graveyard, CR 400.7), so "that creature" is the enchanted (equipped) creature.

use super::AbilityPattern;
use crate::ability::*;
use crate::oracle::CompileContext;

fn counters_on_the_attached_creature(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let head = block.strip_suffix(" on that creature.")?;
    let (when, put) = head.split_once(" this turn dies, put ")?;
    if put.contains(['.', ',', '\n']) || !(put.ends_with(" counter") || put.ends_with(" counters"))
    {
        return None;
    }
    let host = ["enchanted creature", "equipped creature"]
        .into_iter()
        .find(|h| when.ends_with(&format!(" dealt damage by {h}")))?;
    let mut v = crate::oracle::parse_ability(&format!("{head} on {host}."), ctx)?;
    let a = v.pop().filter(|_| v.is_empty())?;
    Some(vec![AbilityDef::new(a.kind.clone(), block)])
}

inventory::submit! { AbilityPattern { name: "whenever a creature dealt damage by enchanted creature this turn dies, put counters on that creature", priority: 100, parse: counters_on_the_attached_creature } }
