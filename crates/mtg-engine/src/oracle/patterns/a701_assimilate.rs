//! Oracle pattern for assimilate (CR 701.72, `kwa/assimilate.rs`): "assimilate [objects]"
//! (Borg Queen, Perfection Manifest: "When Borg Queen enters, assimilate target creature
//! card from an opponent's graveyard.").

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::{object_ref, Builder};
use crate::oracle::phrases::*;

/// "assimilate [objects]".
fn assimilate(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("assimilate ")?;
    let (what, rest) = object_ref(r, b)?;
    if !end(&rest).is_empty() {
        return None;
    }
    Some(Effect::KeywordAction {
        action: KeywordAction::Assimilate,
        who: PlayerRef::You,
        what,
        n: Value::c(1),
    })
}

inventory::submit! { EffectPattern { name: "a701 assimilate", priority: 60, parse: assimilate } }
