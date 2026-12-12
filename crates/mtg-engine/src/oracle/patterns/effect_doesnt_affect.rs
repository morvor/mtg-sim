//! "Prevent all combat damage that would be dealt this turn. If ~'s additional cost was
//! paid, this effect doesn't affect combat damage that would be dealt by red creatures."
//! (Undergrowth; CR 615.1): a following sentence that, under a condition checked as the
//! spell resolves, exempts some sources' damage from the prevention shield the previous
//! instruction creates (its ruling: "red creatures still deal damage if you pay the
//! additional cost"). Whether a source is a red creature is checked as the damage would be
//! dealt, as for any prevention shield's sources.

use super::FollowupPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;

/// The shield with `except`'s damage left out.
fn excepting(e: &Effect, combat: bool, except: &Filter) -> Option<Effect> {
    let Effect::AddReplacement {
        def,
        duration,
        uses,
    } = e
    else {
        return None;
    };
    let mut def = def.clone();
    let ReplacementEvent::Damage {
        source,
        combat_only,
        ..
    } = &mut def.event
    else {
        return None;
    };
    if !matches!(def.action, ReplacementAction::Prevent) || *combat_only != combat {
        return None;
    }
    *source = Filter::And(vec![source.clone(), Filter::Not(Box::new(except.clone()))]);
    Some(Effect::AddReplacement {
        def,
        duration: duration.clone(),
        uses: *uses,
    })
}

/// "if [condition], this effect doesn't affect [combat] damage that would be dealt by
/// [objects]".
fn doesnt_affect(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let Some(r) = end(l).strip_prefix("if ") else {
        return false;
    };
    let Some((c, r)) = r.split_once(", this effect doesn't affect ") else {
        return false;
    };
    let (combat, r) = match r.strip_prefix("combat damage that would be dealt by ") {
        Some(r) => (true, r),
        None => match r.strip_prefix("damage that would be dealt by ") {
            Some(r) => (false, r),
            None => return false,
        },
    };
    let Some(cond) = crate::oracle::statics::parse_condition(c, b.ctx) else {
        return false;
    };
    let Some((f, true, rest)) = parse_object_phrase(r) else {
        return false;
    };
    if !end(rest).is_empty() {
        return false;
    }
    let Some(except) = excepting(prev, combat, &f) else {
        return false;
    };
    let original = std::mem::take(prev);
    *prev = Effect::If {
        cond,
        then: Box::new(except),
        otherwise: Box::new(original),
    };
    true
}

inventory::submit! { FollowupPattern { name: "if [condition], this effect doesn't affect damage that would be dealt by [objects]", priority: 100, apply: doesnt_affect } }
