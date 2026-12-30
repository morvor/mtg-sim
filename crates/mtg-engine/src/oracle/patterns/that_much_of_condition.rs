//! "That much" and "that many" in an ability whose event has no amount.
//!
//! "At the beginning of your end step, if you sacrificed one or more permanents this turn,
//! ~ deals that much damage to any target." (Sawblade Skinripper): the amount its
//! intervening "if one or more" condition counted (CR 603.4), determined as the ability
//! resolves (CR 608.2h).
//!
//! "Whenever chaos ensues, you may sacrifice any number of creatures. If you do, ~ deals that
//! much damage to target creature." (Kharasha Foothills): the number of the instruction
//! before it (CR 608.2c), which `hand_graveyard_grammar` notes.

use crate::ability::*;
use crate::kw::hand_graveyard_actions::{THAT_MANY, THAT_MANY_VAR};
use serde_json::Value as J;

/// What has an event of its own, whose amount is what "that much" in it means: an ability a
/// permanent gets, those of an emblem or token ("abilities"), a replacement effect, a delayed
/// trigger, an effect that waits for damage to prevent. (Not a reflexive trigger: "when you do"
/// has no amount, and reads that of the ability that made it.)
const OWN_EVENT: [&str; 5] = [
    "AddAbility",
    "abilities",
    "AddReplacement",
    "DelayedTrigger",
    "PreventDamage",
];

/// Replaces the event amount in the body of a trigger whose event has none with the number of
/// the instruction before it, or else with the amount a step trigger's "one or more"
/// intervening condition counts. Leaves other triggers alone. `None` if the body still uses an
/// event amount: "that much" is then an amount of another instruction, which wasn't understood
/// ("Choose an opponent with the highest number. They lose that much life.").
pub(crate) fn that_much_of_condition(
    body: &mut Body,
    trigger: &TriggerCond,
    intervening: Option<&Condition>,
) -> Option<()> {
    if !no_amount(trigger) || !uses_event_amount(body) {
        return Some(());
    }
    replace(body, &Value::Custom(THAT_MANY.into()), true);
    match (trigger, intervening) {
        // "One or more": the condition is that the counted amount isn't 0.
        (
            TriggerCond::BeginningOf { .. },
            Some(Condition::Compare(counted, Cmp::Ge, Value::Const(1)))
            | Some(Condition::Compare(counted, Cmp::Gt, Value::Const(0))),
        ) => replace(body, counted, false),
        _ => {}
    }
    (!uses_event_amount(body)).then_some(())
}

/// Whether `a` is a spell or activated ability, so with no event, that uses the amount of one.
pub(crate) fn misread(a: &AbilityDef) -> bool {
    match &a.kind {
        AbilityKind::Spell(s) => uses_event_amount(&s.body),
        AbilityKind::Activated(x) => uses_event_amount(&x.body),
        _ => false,
    }
}

/// Whether the trigger's event has no amount that "that much" could be.
fn no_amount(t: &TriggerCond) -> bool {
    match t {
        TriggerCond::BeginningOf { .. }
        | TriggerCond::EntersBattlefield(_)
        | TriggerCond::Attacks(_) => true,
        TriggerCond::PlayerAction { name, .. } => name == crate::planechase::CHAOS_ENSUES,
        TriggerCond::AnyOf(v) => v.iter().all(no_amount),
        _ => false,
    }
}

/// How the event's amount is written in an ability's JSON.
fn event_amount() -> J {
    serde_json::to_value(Value::EventAmount).unwrap_or_default()
}

fn uses_event_amount(body: &Body) -> bool {
    fn uses(v: &J, amount: &J) -> bool {
        match v {
            J::Object(m) => m
                .iter()
                .any(|(k, x)| !OWN_EVENT.contains(&k.as_str()) && uses(x, amount)),
            J::Array(a) => a.iter().any(|x| uses(x, amount)),
            v => v == amount,
        }
    }
    serde_json::to_value(body).is_ok_and(|b| uses(&b, &event_amount()))
}

/// Replaces the event's amount with `to`, only `after` an instruction whose number was noted
/// ("sacrifice any number of creatures") or everywhere.
fn replace(body: &mut Body, to: &Value, after: bool) {
    fn walk(v: &mut J, amount: &J, to: &J, on: &mut bool) {
        match v {
            J::Object(m) => {
                let noted = m.get("StoreValue").and_then(|s| s.get("var"));
                *on |= noted == Some(&J::from(THAT_MANY_VAR));
                for (k, x) in m {
                    if !OWN_EVENT.contains(&k.as_str()) {
                        walk(x, amount, to, on);
                    }
                }
            }
            J::Array(a) => a.iter_mut().for_each(|x| walk(x, amount, to, on)),
            v if *on && v == amount => *v = to.clone(),
            _ => {}
        }
    }
    let (Ok(mut json), Ok(to)) = (serde_json::to_value(&body.effect), serde_json::to_value(to))
    else {
        return;
    };
    walk(&mut json, &event_amount(), &to, &mut !after);
    if let Ok(e) = serde_json::from_value(json) {
        body.effect = e;
    }
}
