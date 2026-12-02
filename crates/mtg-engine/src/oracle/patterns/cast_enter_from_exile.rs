//! "Until end of turn, if one or more creatures would enter from exile or after being cast
//! from exile, their owners shuffle them into their libraries instead." (Don't Blink): a
//! replacement of entering the battlefield (CR 614.1c) for objects in exile and spells
//! cast from exile (`Filter::CastFrom`), for a duration.

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::{end, parse_object_phrase, without_probe_card};

fn enter_from_exile_shuffled(l: &str, _b: &mut Builder) -> Option<Effect> {
    let r = end(l)
        .trim()
        .strip_prefix("until end of turn, if one or more ")?;
    let (noun, r) = r.split_once(" would enter from exile or after being cast from exile, ")?;
    if r != "their owners shuffle them into their libraries instead" {
        return None;
    }
    let (f, plural, tail) = parse_object_phrase(noun)?;
    if !plural || !end(tail).trim().is_empty() {
        return None;
    }
    let mut to = Destination::zone(ZoneKind::Library);
    to.position = LibraryPosition::Shuffled;
    Some(Effect::AddReplacement {
        def: ReplacementDef {
            event: ReplacementEvent::ZoneChange {
                filter: Filter::and(vec![
                    without_probe_card(f),
                    Filter::Or(vec![
                        Filter::InZone(ZoneKind::Exile),
                        Filter::CastFrom(ZoneKind::Exile),
                    ]),
                ]),
                from: None,
                to: Some(ZoneKind::Battlefield),
            },
            action: ReplacementAction::MoveInstead(to),
            self_replacement: false,
            optional: false,
        },
        duration: Duration::EndOfTurn,
        uses: None,
    })
}

inventory::submit! { EffectPattern { name: "until end of turn, [creatures] entering from exile or cast from exile are shuffled into libraries", priority: 100, parse: enter_from_exile_shuffled } }
