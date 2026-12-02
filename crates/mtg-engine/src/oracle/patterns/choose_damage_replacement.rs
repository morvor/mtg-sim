//! "Otherwise, target opponent may choose that for each 1 damage that would be dealt to you
//! until your next upkeep, you remove an echo counter from ~ instead." (Soul Echo): the
//! player may create a replacement effect (CR 614.1a) lasting until your next upkeep. Each
//! 1 damage that would be dealt to you is replaced by removing one counter, so damage is
//! replaced by removing that many; it keeps replacing damage after the counters run out
//! (Soul Echo's ruling: "the effect still replaces the damage and uselessly tries to
//! remove counters from the now empty card").

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;

fn choose_damage_replacement(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let (who, spec, r) = parse_player(l)?;
    let r = r.strip_prefix("may choose that for each 1 damage that would be dealt to you ")?;
    let (dur, r) = if let Some(r) = r.strip_prefix("until your next upkeep, ") {
        (Duration::UntilYourNextStep(TriggerStep::Upkeep), r)
    } else if let Some(r) = r.strip_prefix("this turn, ") {
        (Duration::EndOfTurn, r)
    } else {
        return None;
    };
    let r = r
        .strip_prefix("you remove an ")
        .or_else(|| r.strip_prefix("you remove a "))?;
    let (kind, r) = crate::oracle::costs::counter_kind(r)?;
    if r.trim() != "counter from ~ instead" {
        return None;
    }
    let who = match spec {
        Some(spec) => {
            if !matches!(who, PlayerRef::Target(0)) {
                return None;
            }
            let text = spec.text.clone();
            PlayerRef::Target(b.add_target(spec, &text))
        }
        None if matches!(who, PlayerRef::You) => who,
        None => return None,
    };
    Some(Effect::May {
        who,
        effect: Box::new(Effect::AddReplacement {
            def: ReplacementDef {
                event: ReplacementEvent::Damage {
                    source: Filter::Any,
                    to_players: Some(PlayerFilter::You),
                    to_objects: None,
                    combat_only: false,
                },
                action: ReplacementAction::Instead(Box::new(Effect::RemoveCounters {
                    what: Sel::This,
                    kind: Some(kind),
                    n: Value::EventAmount,
                })),
                self_replacement: false,
                optional: false,
            },
            duration: dur,
            uses: None,
        }),
    })
}

inventory::submit! { EffectPattern { name: "[player] may choose that for each 1 damage that would be dealt to you [duration], you remove a counter from ~ instead", priority: 100, parse: choose_damage_replacement } }
