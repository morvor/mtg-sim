//! "Create a tapped and attacking token that's a copy of that card, except ... At the
//! beginning of the next end step, exile that token unless ~ is your Ring-bearer."
//! (Sauron, the Necromancer): right after creating a token, "that token" is the token
//! created (not the card it copies), and the condition is part of the delayed
//! instruction, checked as it resolves at that step (CR 603.7, 608.2c).
//!
//! "Create a tapped and attacking token that's a copy of up to one other target nontoken
//! creature you control. You get {E}{E}. At the beginning of the next end step, sacrifice
//! that token unless you pay an amount of {E} equal to its mana value." (Satya, Aetherflux
//! Genius), "... For each creature card exiled this way, create a token that's a copy of
//! it. At the beginning of your next end step, sacrifice those tokens." (Foggy Swamp
//! Visions): "that token" and "those tokens" are the tokens the text created, though "it"
//! is still the target or the card they copy.

use super::FollowupPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;

fn f_created_token_delayed_unless(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    if super::tokens_copies_create::last_create(prev).is_none() {
        return false;
    }
    let Some((verb, r, step)) = super::damage_removal::delayed_parts(end(l)) else {
        return false;
    };
    let Some(c) = ["that token unless ", "the token unless "]
        .iter()
        .find_map(|p| r.strip_prefix(p))
    else {
        return false;
    };
    let Some(cond) = crate::oracle::statics::parse_condition(c, b.ctx) else {
        return false;
    };
    let Some(mut e) =
        super::damage_removal::delayed_removal(verb, Sel::Var(vars::CREATED), "", step)
    else {
        return false;
    };
    // The removal happens unless the condition is true then.
    let Effect::Seq(v) = &mut e else {
        return false;
    };
    let Some(Effect::AtNext { effect, .. }) = v.last_mut() else {
        return false;
    };
    let inner = std::mem::replace(effect.as_mut(), Effect::Noop);
    **effect = Effect::If {
        cond: Condition::Not(Box::new(cond)),
        then: Box::new(inner),
        otherwise: Box::new(Effect::Noop),
    };
    super::tokens_copies_create::append_after_create(prev, e)
}

inventory::submit! { FollowupPattern { name: "created token: delayed removal unless", priority: 44, apply: f_created_token_delayed_unless } }

/// Remembers, after an instruction that created tokens of one kind, what "it" means then.
pub(crate) fn note_created(last: Option<&Effect>, b: &mut Builder) {
    use super::tokens_copies_create::{has_create, several_kinds};
    if let Some(e) = last.filter(|e| has_create(e)) {
        b.it_at_creation = (!several_kinds(e)).then(|| b.it.clone());
    }
}

/// Whether the text created tokens of one kind and has named nothing else since: "it"
/// still means what it did then.
pub(crate) fn nothing_named_since_creation(b: &Builder) -> bool {
    b.it_at_creation
        .as_ref()
        .is_some_and(|it| format!("{it:?}") == format!("{:?}", b.it))
}

/// "That token" after an instruction created one: that token, which "it" means from then
/// on ("sacrifice that token unless you pay an amount of {E} equal to its mana value").
pub(crate) fn that_token(s: &str, b: &mut Builder) -> Option<(Sel, String)> {
    let rest = s.strip_prefix("that token")?;
    let whole = rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\'');
    if !whole || !nothing_named_since_creation(b) {
        return None;
    }
    b.it = Sel::Var(vars::CREATED);
    Some((b.it.clone(), rest.to_string()))
}
