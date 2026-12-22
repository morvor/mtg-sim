//! "If a card that has a cycling ability would be put into your graveyard from anywhere
//! and it wasn't cycled, exile it instead." (Abandoned Sarcophagus): the compiled "If a
//! card would be put into your graveyard from anywhere, exile it instead." for cards with
//! cycling (typecycling included, CR 702.29f; tokens aren't cards), unless the card is
//! being cycled (`kw/cycled_event.rs`).

use super::StaticPattern;
use crate::ability::*;
use crate::keywords::KeywordKind;
use crate::oracle::phrases::end;
use crate::oracle::CompileContext;

fn unless_cycled(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if ctx.is_spell() {
        return None;
    }
    let l = end(l).trim();
    let r = l.strip_prefix("if a card that has a cycling ability would ")?;
    let (event, instead) = r.split_once(" and it wasn't cycled, ")?;
    let plain = format!("If a card would {event}, {instead}.");
    let v = crate::oracle::statics::parse_static(&plain, ctx)?;
    let [a] = v.as_slice() else {
        return None;
    };
    let mut kind = a.kind.clone();
    let AbilityKind::Static(s) = &mut kind else {
        return None;
    };
    let StaticEffect::Replacement(def) = &mut s.effect else {
        return None;
    };
    let ReplacementEvent::ZoneChange { filter, .. } = &mut def.event else {
        return None;
    };
    *filter = Filter::and(vec![
        filter.clone(),
        Filter::HasKeyword(KeywordKind::Cycling),
    ]);
    def.event = ReplacementEvent::Where {
        event: Box::new(def.event.clone()),
        cond: Condition::Not(Box::new(Condition::Custom(
            crate::kw::cycled_event::CYCLED.into(),
        ))),
    };
    Some(vec![AbilityDef::new(kind, text)])
}

inventory::submit! { StaticPattern { name: "replacement: a card with cycling that wasn't cycled", priority: 100, parse: unless_cycled } }
