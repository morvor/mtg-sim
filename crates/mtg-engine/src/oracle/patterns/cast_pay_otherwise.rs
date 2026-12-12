//! Paying part of an activation cost other than with mana ([`CostRule`], CR 602.1e):
//!
//! - "[cost]: [effect]. For each mana in this ability's activation cost, you may tap an
//!   untapped creature you control rather than pay that mana. [Activate only ...]"
//!   ([`CostRule::TapRatherThanPayMana`]).

use super::AbilityPattern;
use crate::ability::*;
use crate::oracle::phrases::{end, parse_object_phrase, without_probe_card};
use crate::oracle::CompileContext;

const HEAD: &str = " For each mana in this ability's activation cost, you may tap an untapped ";
const TAIL: &str = " rather than pay that mana.";

fn tap_rather_than_pay(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if block.contains('\n') || !ctx.is_permanent() {
        return None;
    }
    let block = block.trim();
    let i = block.find(HEAD)?;
    let rest = &block[i + HEAD.len()..];
    let j = rest.find(TAIL)?;
    let noun = rest[..j].to_lowercase();
    // "creature you control": permanents the activator controls.
    let (f, plural, tail) = parse_object_phrase(&noun)?;
    if plural || !end(tail).trim().is_empty() || !noun.ends_with(" you control") {
        return None;
    }
    let f = Filter::and(vec![Filter::Permanent, without_probe_card(f)]);
    let head = format!("{}{}", &block[..i], &rest[j + TAIL.len()..]);
    let out = crate::oracle::parse_ability(&head, ctx)?;
    let [a] = out.as_slice() else {
        return None;
    };
    let AbilityKind::Activated(act) = &a.kind else {
        return None;
    };
    let mut act = act.clone();
    // The cost must have mana for it to apply to.
    act.cost.mana.as_ref().filter(|m| !m.symbols.is_empty())?;
    act.own_cost_changes.push(OwnCostChange {
        change: CostChange::Rule(CostRule::TapRatherThanPayMana(f)),
        condition: None,
    });
    Some(vec![AbilityDef::new(AbilityKind::Activated(act), block)])
}

inventory::submit! { AbilityPattern { name: "pay otherwise: for each mana in this ability's activation cost, you may tap an untapped creature you control rather than pay that mana", priority: 60, parse: tap_rather_than_pay } }
