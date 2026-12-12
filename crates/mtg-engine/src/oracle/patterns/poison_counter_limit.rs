//! "If you would get one or more poison counters, instead you get one poison counter and
//! you can't get additional poison counters this turn." (Melira, the Living Cure;
//! CR 614.1a, 122.1f)
//!
//! A replacement effect on the event that gives the player poison counters: the event is
//! modified to give one counter (rather than replaced by a new event, which replacement
//! effects already applied to the original event would get another chance at, CR 614.5),
//! then the player can't get poison counters for the rest of the turn (a player effect,
//! the one "You can't get poison counters." gives; CR 810.10's Two-Headed Giant form
//! included). Once it has applied, further poison counters don't happen whatever other
//! replacement effects apply (Melira's ruling).

use super::StaticPattern;
use crate::ability::*;
use crate::multiplayer::two_headed::CANT_GET_POISON;
use crate::oracle::phrases::*;
use crate::oracle::CompileContext;
use crate::types::counters;

/// The replacement: one poison counter, then none for the rest of the turn.
pub(crate) fn one_poison_counter_then_none() -> ReplacementDef {
    ReplacementDef {
        event: ReplacementEvent::PutCounters {
            on_objects: None,
            on_players: Some(PlayerFilter::You),
            kind: Some(counters::POISON.into()),
        },
        action: ReplacementAction::Then(
            Box::new(ReplacementAction::Subtract(Value::Diff(
                Box::new(Value::EventAmount),
                Box::new(Value::Const(1)),
            ))),
            Box::new(Effect::AddPlayerEffect {
                who: PlayerRef::You,
                effect: PlayerModification::Custom(CANT_GET_POISON.into()),
                duration: Duration::EndOfTurn,
            }),
        ),
        self_replacement: false,
        optional: false,
    }
}

/// Whether `l` says "if you would get one or more poison counters, instead you get one
/// poison counter and you can't get additional poison counters this turn" (or with
/// "instead" after the counter).
pub(crate) fn is_one_poison_counter_then_none(l: &str) -> bool {
    let Some(r) = end(l).strip_prefix("if you would get one or more poison counters, ") else {
        return false;
    };
    let r = r
        .strip_prefix("instead you get one poison counter and ")
        .or_else(|| r.strip_prefix("you get one poison counter instead and "));
    matches!(
        r,
        Some("you can't get additional poison counters this turn")
            | Some("you can't get any more poison counters this turn")
    )
}

fn s_poison_limit(l: &str, text: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    if !is_one_poison_counter_then_none(l) {
        return None;
    }
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Replacement(
            one_poison_counter_then_none(),
        ))),
        text,
    )])
}

inventory::submit! { StaticPattern { name: "if you would get poison counters, instead one and no more this turn", priority: 70, parse: s_poison_limit } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wordings() {
        assert!(is_one_poison_counter_then_none("if you would get one or more poison counters, instead you get one poison counter and you can't get additional poison counters this turn."));
        assert!(is_one_poison_counter_then_none("if you would get one or more poison counters, you get one poison counter instead and you can't get any more poison counters this turn"));
        assert!(!is_one_poison_counter_then_none(
            "if you would get one or more poison counters, instead you get one poison counter"
        ));
        assert!(!is_one_poison_counter_then_none("if you would get one or more +1/+1 counters, instead you get one poison counter and you can't get additional poison counters this turn"));
    }
}
