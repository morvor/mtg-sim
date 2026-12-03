//! "Gain control of a land you don't control." (Herald of Leshrac's cumulative upkeep cost,
//! "Cumulative upkeep—Gain control of a land you don't control."): you choose one such
//! permanent as the instruction is performed (no target, CR 115.10) and gain control of it
//! for the rest of the game (CR 613.1b, 611.2a). As a repeated cost (CR 702.24a), the
//! repetitions choose that many different ones at once (`kw/cumulative_upkeep.rs`
//! `scaled`), and it can be paid only with that many (`cost_effects::payable`).

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::{end, parse_object_phrase};

fn gain_control_of_one(l: &str, _b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("gain control of ")?;
    let noun = r.strip_prefix("a ").or_else(|| r.strip_prefix("an "))?;
    // Only something "you don't control": a permanent another player controls.
    if !noun.ends_with(" you don't control") {
        return None;
    }
    let (f, false, tail) = parse_object_phrase(noun)? else {
        return None;
    };
    if !tail.trim().is_empty() {
        return None;
    }
    Some(Effect::GainControl {
        what: Sel::Choose {
            chooser: PlayerRef::You,
            filter: Filter::and(vec![f, Filter::Permanent]),
            count: Value::c(1),
            up_to: false,
            store: None,
        },
        who: PlayerRef::You,
        duration: Duration::Permanent,
    })
}

inventory::submit! { EffectPattern { name: "gain control of a [permanent] you don't control", priority: 100, parse: gain_control_of_one } }
