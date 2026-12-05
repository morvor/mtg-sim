//! "If it doesn't have \"[ability],\" it gains that ability." (Musician: "{T}: Put a music
//! counter on target creature. If it doesn't have \"At the beginning of your upkeep,
//! destroy this creature unless you pay {1} for each music counter on it,\" it gains that
//! ability."): the object gains the quoted ability (with no duration, CR 611.2a; its
//! ruling: "This ability has no duration") unless it already has an ability with those
//! words ([`Filter::HasAbilityText`]), so it has it only once however many times it's
//! granted (its ruling: "a creature can gain the triggered ability only once").

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::{parse_sentence, Builder};
use crate::oracle::phrases::end;

/// The text of the one ability a "gains [quoted ability]" instruction grants.
fn granted_text(e: &Effect) -> Option<String> {
    match e {
        Effect::Modify { mods, .. } => match mods.as_slice() {
            [Modification::AddAbility(a)] => Some(a.text.clone()),
            _ => None,
        },
        _ => None,
    }
}

fn unless_it_has(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("if it doesn't have \"")?;
    let q = r
        .strip_suffix(",\" it gains that ability")
        .or_else(|| r.strip_suffix(".\" it gains that ability"))?;
    if q.contains('"') {
        return None;
    }
    let it = b.it.clone();
    if super::oracle_hardening_referents::is_no_referent(&it) {
        return None;
    }
    // The grant reads the quoted ability's own words from the raw text (as a sentence
    // "It gains \"[ability].\"").
    let raw = crate::oracle::raw_text();
    let lower = raw.to_lowercase();
    let start = lower.find("doesn't have \"")? + "doesn't have \"".len();
    let len = lower[start..].find("\" it gains that ability")?;
    let quoted = raw[start..start + len].trim_end_matches([',', '.']);
    let saved = b.targets.len();
    let gain = crate::oracle::with_raw_text(&format!("It gains \"{quoted}.\""), || {
        parse_sentence(&format!("it gains \"{q}.\""), b)
    });
    let Some(gain) = gain else {
        b.targets.truncate(saved);
        return None;
    };
    let text = granted_text(&gain)?;
    Some(Effect::If {
        cond: Condition::Not(Box::new(Condition::SelMatches(
            it,
            Filter::HasAbilityText(text.into()),
        ))),
        then: Box::new(gain),
        otherwise: Box::new(Effect::Noop),
    })
}

inventory::submit! { EffectPattern { name: "if it doesn't have \"[ability],\" it gains that ability", priority: 100, parse: unless_it_has } }
