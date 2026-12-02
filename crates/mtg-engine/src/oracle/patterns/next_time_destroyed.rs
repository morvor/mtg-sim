//! "The next time target land would be destroyed this turn, remove all damage marked on it
//! instead." (Pyramids; CR 614.1a, 615 doesn't apply: it isn't regeneration, so the
//! permanent isn't tapped or removed from combat, CR 701.19): a one-use replacement
//! effect lasting until end of turn. Removing the damage is umbra armor's instruction
//! (CR 702.89a), the replaced event's permanent losing all damage marked on it.

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;

fn next_time_destroyed(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("the next time ")?;
    let (who, rest) = r.split_once(" would be destroyed this turn, ")?;
    let instead = rest.strip_suffix(" instead")?;
    if !matches!(
        instead,
        "remove all damage marked on it" | "remove all damage from it"
    ) {
        return None;
    }
    let before = b.targets.len();
    let (what, tail) = match crate::oracle::effects::object_ref(who, b) {
        Some((w @ Sel::Target(_), t)) if end(&t).is_empty() => (w, t),
        _ => {
            b.targets.truncate(before);
            return None;
        }
    };
    let _ = tail;
    Some(Effect::AddReplacement {
        def: ReplacementDef {
            event: ReplacementEvent::Destroy(Filter::In(Box::new(what))),
            action: ReplacementAction::Instead(Box::new(Effect::Custom(
                crate::kw::umbra_armor::REMOVE_DAMAGE.into(),
            ))),
            self_replacement: false,
            optional: false,
        },
        duration: Duration::EndOfTurn,
        uses: Some(1),
    })
}

inventory::submit! { EffectPattern { name: "the next time [target] would be destroyed this turn, remove all damage marked on it instead", priority: 100, parse: next_time_destroyed } }
