//! "If a modular triggered ability would put one or more +1/+1 counters on a creature you
//! control, that many plus one +1/+1 counters are put on it instead." (Zabaz, the
//! Glimmerwasp; CR 614.1a, 702.43a)
//!
//! The counter replacement of "If one or more [kind] counters would be put on [permanent],
//! [change] ..." (`counters_resources_replace`), applying only to counters a resolving
//! triggered ability of the named keyword puts: the keyword's own triggered ability
//! (modular's "you may put a +1/+1 counter on target artifact creature for each +1/+1
//! counter on this permanent", CR 702.43a), not its replacement effect "enters with N
//! +1/+1 counters". The source with the replacement must be on the battlefield as the
//! counters are put, so a modular creature's own ability as it dies isn't affected
//! (Zabaz's ruling).

use super::StaticPattern;
use crate::ability::*;
use crate::keywords::KeywordKind;
use crate::oracle::phrases::*;
use crate::oracle::CompileContext;

/// `Condition::Custom` prefix, followed by the keyword's name: the spell or ability
/// resolving is a triggered ability of that keyword (`kw/resolving_object.rs`).
pub const KEYWORD_TRIGGER_RESOLVING: &str = "resolving: a triggered ability of the keyword ";

/// "a modular triggered ability" → modular.
fn keyword_triggered_ability(s: &str) -> Option<(KeywordKind, &str)> {
    let r = s.strip_prefix("a ").or_else(|| s.strip_prefix("an "))?;
    KeywordKind::ALL.iter().copied().find_map(|k| {
        let rest = r
            .strip_prefix(&k.name().to_lowercase())?
            .strip_prefix(" triggered ability ")?;
        Some((k, rest))
    })
}

/// "if a [keyword] triggered ability would put one or more [kind] counters on
/// [permanent], [change] [kind] counters are put on it instead".
pub(crate) fn keyword_trigger_counters(l: &str) -> Option<ReplacementDef> {
    let r = end(l).strip_prefix("if ")?;
    let (k, r) = keyword_triggered_ability(r)?;
    let r = r.strip_prefix("would put one or more ")?;
    let (kind, on) = r.split_once(" counters on ")?;
    let (event, action) = super::counters_resources_replace::counters_replacement(&format!(
        "if one or more {kind} counters would be put on {on}"
    ))?;
    Some(ReplacementDef {
        event: ReplacementEvent::Where {
            event: Box::new(event),
            cond: Condition::Custom(format!("{KEYWORD_TRIGGER_RESOLVING}{}", k.name()).into()),
        },
        action,
        self_replacement: false,
        optional: false,
    })
}

fn s_keyword_trigger_counters(l: &str, text: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Replacement(
            keyword_trigger_counters(l)?,
        ))),
        text,
    )])
}

inventory::submit! { StaticPattern { name: "if a [keyword] triggered ability would put counters, that many plus N instead", priority: 70, parse: s_keyword_trigger_counters } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wordings() {
        let d = keyword_trigger_counters("if a modular triggered ability would put one or more +1/+1 counters on a creature you control, that many plus one +1/+1 counters are put on it instead.").unwrap();
        assert!(
            matches!(&d.event, ReplacementEvent::Where { cond: Condition::Custom(c), .. } if c.ends_with("Modular"))
        );
        assert!(matches!(&d.action, ReplacementAction::Add(Value::Const(1))));
        let d = keyword_trigger_counters("if an evolve triggered ability would put one or more +1/+1 counters on a creature you control, twice that many +1/+1 counters are put on it instead").unwrap();
        assert!(
            matches!(&d.event, ReplacementEvent::Where { cond: Condition::Custom(c), .. } if c.ends_with("Evolve"))
        );
        assert!(matches!(&d.action, ReplacementAction::Multiply(2)));
        assert!(keyword_trigger_counters("if a blue triggered ability would put one or more +1/+1 counters on a creature you control, that many plus one +1/+1 counters are put on it instead").is_none());
    }
}
