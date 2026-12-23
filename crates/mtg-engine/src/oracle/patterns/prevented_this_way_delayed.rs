//! "Prevent the next 3 damage that would be dealt to target creature this turn. At the
//! beginning of the next end step, put a +0/+1 counter on that creature for each 1 damage
//! prevented this way." (Sacred Boon), "Prevent the next 7 damage that would be dealt to
//! any target this turn. If it's a creature, put a +0/+1 counter on it for each 1 damage
//! prevented this way at the beginning of the next end step." (Scars of the Veteran; its
//! delay is moved to the front by `triggers_5`, and its condition is checked as the spell
//! resolves): the spell creates one delayed triggered
//! ability as it resolves (CR 603.7a), which puts all the counters at once, as many as
//! the shield has prevented by then (`kw/damage_prevented_this_way.rs`), rather than one
//! delayed ability for each 1 damage prevented, each putting one counter.

use super::FollowupPattern;
use crate::ability::*;
use crate::kw::damage_prevented_this_way::DAMAGE_PREVENTED_THIS_WAY;
use crate::oracle::effects::{parse_effect_text, Builder};
use crate::oracle::phrases::end;

/// The target slot the last prevention shield of `e` protects, if it protects one target.
fn shield_target(e: &Effect) -> Option<u8> {
    match e {
        Effect::Seq(v) => v.last().and_then(shield_target),
        Effect::PreventDamage {
            to: Sel::Target(k),
            amount: Some(_),
            ..
        } => Some(*k),
        Effect::AddReplacement { def, .. } => match (&def.event, &def.action) {
            (
                ReplacementEvent::Damage {
                    to_objects: Some(Filter::In(s)),
                    ..
                },
                ReplacementAction::PreventAmount(_),
            ) => match s.as_ref() {
                Sel::Target(k) => Some(*k),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

/// Makes the one counter `e` puts the damage prevented this way. Returns how many
/// instructions it changed.
fn count_prevented(e: &mut Effect) -> usize {
    match e {
        Effect::Seq(v) => v.iter_mut().map(count_prevented).sum(),
        Effect::If {
            then, otherwise, ..
        } => count_prevented(then) + count_prevented(otherwise),
        Effect::DelayedTrigger { body, .. } => count_prevented(&mut body.effect),
        Effect::AddCounters { n, .. } if matches!(n, Value::Const(1)) => {
            *n = Value::Custom(DAMAGE_PREVENTED_THIS_WAY.into());
            1
        }
        _ => 0,
    }
}

fn has_delayed(e: &Effect) -> bool {
    match e {
        Effect::Seq(v) => v.iter().any(has_delayed),
        Effect::If {
            then, otherwise, ..
        } => has_delayed(then) || has_delayed(otherwise),
        Effect::DelayedTrigger { .. } => true,
        _ => false,
    }
}

fn delayed_counters_for_each_prevented(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let l = end(l);
    let Some(head) = l.strip_suffix(" for each 1 damage prevented this way") else {
        return false;
    };
    let (cond, rest) = match head.strip_prefix("if ").and_then(|r| r.split_once(", ")) {
        Some((c, r)) => (Some(c), r),
        None => (None, head),
    };
    let delay = "at the beginning of the next end step, ";
    let Some(instruction) = rest.strip_prefix(delay) else {
        return false;
    };
    if !instruction.starts_with("put a ") || !instruction.contains(" counter on ") {
        return false;
    }
    let Some(k) = shield_target(prev) else {
        return false;
    };
    // "that creature", "it": the shield's target.
    let text = match cond {
        // The condition isn't part of the delayed instruction: it's checked as the spell
        // resolves (CR 608.2c), like Dragon Whelp's "If ..., sacrifice it at the beginning
        // of the next end step".
        Some(c) => format!("if {c}, {delay}{instruction}."),
        None => format!("{delay}{instruction}."),
    };
    let saved = b.targets.len();
    b.it = Sel::Target(k);
    let Some(mut delayed) = parse_effect_text(&text, b) else {
        return false;
    };
    if b.targets.len() != saved || !has_delayed(&delayed) || count_prevented(&mut delayed) != 1 {
        return false;
    }
    *prev = Effect::seq(vec![std::mem::take(prev), delayed]);
    true
}

inventory::submit! { FollowupPattern { name: "prevented this way: at the beginning of the next end step, put a counter for each 1 damage prevented this way", priority: 90, apply: delayed_counters_for_each_prevented } }
