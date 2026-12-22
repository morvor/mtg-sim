//! "As long as a card exiled with ~ is a creature card, ~ has the power, toughness, and
//! creature types of the last creature card exiled with it. It's still a Shapeshifter."
//! (Duplicant, CR 607.2a): the cards its linked ability exiled ([`Sel::Linked`]), the last
//! of them that matches in the order they were exiled ([`Sel::Last`]); its base power and
//! toughness are set (layer 7b, CR 613.4b) and its creature types replaced
//! ([`Modification::CreatureTypesOf`], layer 4), both from the card's current
//! characteristics (Duplicant's rulings), keeping the subtype it's "still".

use super::StaticPattern;
use crate::ability::*;
use crate::oracle::phrases::{end, parse_object_phrase};
use crate::oracle::CompileContext;

/// "a card exiled with ~ is a creature card" → that some linked card is one.
fn linked_is(r: &str) -> Option<Condition> {
    let r = r.strip_prefix("a card exiled with ~ is ")?;
    let r = r.strip_prefix("a ").or_else(|| r.strip_prefix("an "))?;
    let (f, plural, rest) = parse_object_phrase(r)?;
    if plural || !end(rest).is_empty() {
        return None;
    }
    Some(Condition::SelNonEmpty(Sel::Matching(
        Box::new(Sel::Linked),
        f,
    )))
}

/// "the last creature card exiled with it" → the last linked card that matches.
fn last_exiled(r: &str) -> Option<Sel> {
    let r = r.strip_prefix("the last ")?;
    let noun = r
        .strip_suffix(" exiled with it")
        .or_else(|| r.strip_suffix(" exiled with ~"))?;
    let (f, plural, rest) = parse_object_phrase(noun)?;
    if plural || !end(rest).is_empty() {
        return None;
    }
    Some(Sel::Last(Box::new(Sel::Matching(Box::new(Sel::Linked), f))))
}

fn s_last_exiled_characteristics(
    l: &str,
    text: &str,
    _ctx: &CompileContext,
) -> Option<Vec<Ability>> {
    let l = end(l.trim());
    let (cond, r) = match l.strip_prefix("as long as ") {
        Some(r) => {
            let (c, r) = r.split_once(", ")?;
            (Some(linked_is(c)?), r)
        }
        None => (None, l),
    };
    // "It's still a Shapeshifter."
    let (r, still) = match r.split_once(". it's still a ") {
        Some((r, s)) => (r, Some(s)),
        None => (r, None),
    };
    let r = r.strip_prefix("~ has the ")?;
    let (what, of) = r.split_once(" of ")?;
    let of = last_exiled(of)?;
    // Only while such a card is exiled with it ("As long as a card exiled with ~ is a
    // creature card, ... of the last creature card exiled with it"): without one, there's
    // no card to take the characteristics from, and nothing to set its power and toughness
    // to (they'd become 0).
    match (&cond, &of) {
        (Some(Condition::SelNonEmpty(c)), Sel::Last(l)) if format!("{c:?}") == format!("{l:?}") => {
        }
        _ => return None,
    }
    let items: Vec<&str> = what
        .split(", ")
        .flat_map(|x| x.split(" and "))
        .map(|x| x.trim().trim_start_matches("and ").trim())
        .filter(|x| !x.is_empty())
        .collect();
    let (mut power, mut toughness, mut types) = (false, false, false);
    for i in &items {
        match *i {
            "power" if !power => power = true,
            "toughness" if !toughness => toughness = true,
            "creature types" if !types => types = true,
            _ => return None,
        }
    }
    let mut mods = Vec::new();
    if power || toughness {
        mods.push(Modification::SetPT(
            power.then(|| Value::PowerOf(Box::new(of.clone()))),
            toughness.then(|| Value::ToughnessOf(Box::new(of.clone()))),
        ));
    }
    if types {
        mods.push(Modification::CreatureTypesOf(Box::new(of.clone())));
    }
    if let Some(s) = still {
        if !types {
            return None;
        }
        let word = text
            .trim_end()
            .trim_end_matches('.')
            .rsplit(' ')
            .next()
            .filter(|w| w.to_lowercase() == s.trim())?;
        if !crate::types::is_creature_type(word) {
            return None;
        }
        mods.push(Modification::AddSubtypes(vec![word.into()]));
    }
    let mut s = StaticAbility::new(StaticEffect::Continuous {
        affected: Filter::Source,
        mods,
    });
    s.condition = cond;
    Some(vec![AbilityDef::new(AbilityKind::Static(s), text)])
}

inventory::submit! { StaticPattern { name: "~ has the power, toughness, and creature types of the last creature card exiled with it", priority: 100, parse: s_last_exiled_characteristics } }
