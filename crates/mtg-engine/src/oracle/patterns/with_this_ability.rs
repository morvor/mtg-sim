//! "[Trigger], if it wasn't put onto the battlefield with this ability, [you may] put [a
//! card] onto the battlefield." (Kodama of the East Tree): the ability remembers the
//! permanents it puts onto the battlefield (CR 607.2c-style linked information of an ability
//! about itself) and doesn't trigger for them (an intervening "if" clause, CR 603.4).
//!
//! Compiled as the plain triggered ability with
//! * its own link ([`THIS_ABILITY_LINK`]): what an instruction of the ability puts onto the
//!   battlefield is recorded for its source and that link ([`Sel::Linked`]), so it belongs to
//!   the object (CR 400.7: a new object has none). It's recorded with the move itself, before
//!   the entering is checked for triggers;
//! * the intervening "if" clause: the triggering object isn't one of those.

use super::AbilityPattern;
use crate::ability::*;
use crate::oracle::CompileContext;

/// The link of an ability that asks what its own instructions did ("with this ability").
pub const THIS_ABILITY_LINK: u16 = 0x3fc1;

const CLAUSE: &str = ", if it wasn't put onto the battlefield with this ability, ";

/// The intervening "if": this ability didn't put the triggering object there.
pub fn not_put_with_this_ability() -> Condition {
    Condition::Not(Box::new(Condition::SelMatches(
        Sel::TriggerObject,
        Filter::In(Box::new(Sel::Linked)),
    )))
}

/// Whether one of the instructions (under "you may") puts cards onto the battlefield.
fn puts_onto_battlefield(e: &Effect) -> bool {
    match e {
        Effect::May { effect, .. } => puts_onto_battlefield(effect),
        Effect::Seq(v) => v.iter().any(puts_onto_battlefield),
        Effect::Move { to, .. } => to.zone == ZoneKind::Battlefield,
        _ => false,
    }
}

fn with_this_ability(text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let i = text.find(CLAUSE)?;
    let plain = format!("{}, {}", &text[..i], &text[i + CLAUSE.len()..]);
    let parsed = crate::oracle::parse_ability(&plain, ctx)?;
    let [a] = parsed.as_slice() else {
        return None;
    };
    let AbilityKind::Triggered(t) = &a.kind else {
        return None;
    };
    // The triggering object is a permanent that entered (what "put onto the battlefield"
    // can be about).
    if t.intervening_if.is_some()
        || !matches!(&t.trigger, TriggerCond::EntersBattlefield(_))
        || !puts_onto_battlefield(&t.body.effect)
    {
        return None;
    }
    let mut t = t.clone();
    t.intervening_if = Some(not_put_with_this_ability());
    Some(vec![AbilityDef::with_link(
        AbilityKind::Triggered(t),
        text,
        THIS_ABILITY_LINK,
    )])
}

inventory::submit! { AbilityPattern { name: "[trigger], if it wasn't put onto the battlefield with this ability, [put onto the battlefield]", priority: 100, parse: with_this_ability } }
