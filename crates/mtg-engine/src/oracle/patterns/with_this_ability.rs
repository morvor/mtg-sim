//! "[Trigger], if it wasn't put onto the battlefield with this ability, [you may] put [a
//! card] onto the battlefield." (Kodama of the East Tree): the ability remembers the
//! permanents it puts onto the battlefield (CR 607.2c-style linked information of an ability
//! about itself) and doesn't trigger for them (an intervening "if" clause, CR 603.4).
//!
//! Compiled as the plain triggered ability with
//! * its own link ([`THIS_ABILITY_LINK`]): its notes are kept for its source and that link
//!   (`linked_notes.rs`), so they belong to the object (CR 400.7: a new object has none);
//! * an [`Effect::NoteLinked`] after the instruction putting the cards onto the battlefield
//!   (which stores them as "it"), noting the permanents they became;
//! * the intervening "if" clause: the triggering object isn't one of the noted ones.

use super::AbilityPattern;
use crate::ability::*;
use crate::oracle::CompileContext;

/// The link of an ability whose own instructions note what it did, for "with this ability".
pub const THIS_ABILITY_LINK: u16 = 0x3fc1;

const CLAUSE: &str = ", if it wasn't put onto the battlefield with this ability, ";

/// The intervening "if": the triggering object wasn't noted by this ability.
pub fn not_put_with_this_ability() -> Condition {
    Condition::Not(Box::new(Condition::SelMatches(
        Sel::TriggerObject,
        Filter::In(Box::new(Sel::LinkedNoted)),
    )))
}

/// `e` with the cards an instruction putting cards onto the battlefield put there noted
/// right after it (under "you may", only if it was done).
fn note_put(e: Effect) -> Option<Effect> {
    match e {
        Effect::May { who, effect } => Some(Effect::May {
            who,
            effect: Box::new(note_put(*effect)?),
        }),
        Effect::Seq(mut v) => {
            let i = v.iter().position(onto_battlefield)?;
            v.insert(i + 1, note());
            Some(Effect::Seq(v))
        }
        e if onto_battlefield(&e) => Some(Effect::Seq(vec![e, note()])),
        _ => None,
    }
}

fn note() -> Effect {
    Effect::NoteLinked {
        what: Sel::Var(vars::IT),
        replace: false,
    }
}

/// An instruction moving objects onto the battlefield (storing them as "it").
fn onto_battlefield(e: &Effect) -> bool {
    matches!(e, Effect::Move { to, .. } if to.zone == ZoneKind::Battlefield)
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
    {
        return None;
    }
    let mut t = t.clone();
    t.body.effect = note_put(t.body.effect)?;
    t.intervening_if = Some(not_put_with_this_ability());
    Some(vec![AbilityDef::with_link(
        AbilityKind::Triggered(t),
        text,
        THIS_ABILITY_LINK,
    )])
}

inventory::submit! { AbilityPattern { name: "[trigger], if it wasn't put onto the battlefield with this ability, [put onto the battlefield]", priority: 100, parse: with_this_ability } }
