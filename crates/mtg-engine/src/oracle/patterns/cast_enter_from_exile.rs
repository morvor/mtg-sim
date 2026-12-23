//! "Until end of turn, if one or more creatures would enter from exile or after being cast
//! from exile, their owners shuffle them into their libraries instead." (Don't Blink): a
//! replacement of entering the battlefield (CR 614.1a), for a duration. What enters
//! ("creatures") is checked as it would exist on the battlefield (CR 614.12; register
//! `would-enter-checks-the-permanent-as-it-would-exist`, as Containment Priest's ruling
//! does), where it enters from where it is: in exile, or a spell cast from exile
//! (`Filter::CastFrom`). Compiled as Containment Priest's "if a nontoken creature would
//! enter and it wasn't cast": an entering event with a condition on the moving object.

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
    to.owner_shuffles = true;
    Some(Effect::AddReplacement {
        def: ReplacementDef {
            event: ReplacementEvent::Where {
                event: Box::new(ReplacementEvent::EntersBattlefield(without_probe_card(f))),
                cond: Condition::SelMatches(Sel::TriggerObject, from_exile()),
            },
            action: ReplacementAction::MoveInstead(to),
            self_replacement: false,
            optional: false,
        },
        duration: Duration::EndOfTurn,
        uses: None,
    })
}

/// "from exile or after being cast from exile": the entering object is in exile, or is a
/// spell cast from exile.
pub(crate) fn from_exile() -> Filter {
    Filter::Or(vec![
        Filter::InZone(ZoneKind::Exile),
        Filter::CastFrom(ZoneKind::Exile),
    ])
}

inventory::submit! { EffectPattern { name: "until end of turn, [creatures] entering from exile or cast from exile are shuffled into libraries", priority: 100, parse: enter_from_exile_shuffled } }
