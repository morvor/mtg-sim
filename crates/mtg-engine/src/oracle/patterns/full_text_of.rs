//! "As long as the top card of your graveyard is a creature card, ~ has the full text of
//! that card and has the text "{2}: Discard a card."" (Volrath's Shapeshifter; CR 612.6):
//! a text-changing effect that gives the object the card's name, mana cost, color
//! indicator, type line, rules text and power and toughness, plus the quoted text; "that
//! card" is the card the condition names.

use super::{ConditionPattern, StaticPattern};
use crate::ability::*;
use crate::oracle::phrases::*;
use crate::oracle::CompileContext;

fn full_text_of(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let r = end(l).strip_prefix("as long as ")?;
    let (c, rest) = r.split_once(", ~ has the full text of that card")?;
    let cond = crate::oracle::statics::parse_condition(c, ctx)?;
    let Condition::SelMatches(card, _) = &cond else {
        return None;
    };
    let mut mods = vec![Modification::FullTextOf(Box::new(card.clone()))];
    if !rest.is_empty() {
        // " and has the text "{2}: Discard a card."": quoted in the original text.
        rest.strip_prefix(" and has the text \"")?
            .strip_suffix('"')?;
        let (_, quoted) = text.split_once(" and has the text \"")?;
        let quoted = quoted.trim_end().trim_end_matches('.').trim_end();
        let quoted = quoted.strip_suffix('"')?;
        let abilities = crate::oracle::parse_ability(quoted, ctx)?;
        if abilities
            .iter()
            .any(|a| matches!(a.kind, AbilityKind::Unsupported(_)))
        {
            return None;
        }
        mods.push(Modification::AddText {
            abilities,
            text: quoted.into(),
        });
    }
    let mut s = StaticAbility::new(StaticEffect::Continuous {
        affected: Filter::Source,
        mods,
    });
    s.condition = Some(cond);
    Some(vec![AbilityDef::new(AbilityKind::Static(s), text)])
}

inventory::submit! { StaticPattern { name: "as long as [card condition], ~ has the full text of that card", priority: 70, parse: full_text_of } }

/// "the top card of your graveyard is a creature card": a card there that is (false with
/// an empty graveyard).
fn top_of_graveyard(c: &str) -> Option<Condition> {
    let d = end(c).strip_prefix("the top card of your graveyard is ")?;
    let d = d.strip_prefix("a ").or_else(|| d.strip_prefix("an "))?;
    let (f, plural, rest) = parse_object_phrase(d)?;
    if plural || !rest.trim().is_empty() || !d.ends_with(" card") {
        return None;
    }
    Some(Condition::SelMatches(
        Sel::TopOfGraveyard(PlayerRef::You),
        f,
    ))
}

inventory::submit! { ConditionPattern { name: "the top card of your graveyard is a [quality] card", priority: 100, parse: top_of_graveyard } }
