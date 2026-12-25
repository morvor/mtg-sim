//! Oracle pattern for assimilate (CR 701.72, `kwa/assimilate.rs`): "assimilate [objects]"
//! (Borg Queen, Perfection Manifest: "When Borg Queen enters, assimilate target creature
//! card from an opponent's graveyard.").

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::{object_ref, Builder};
use crate::oracle::phrases::*;

/// "a creature card exiled with it" / "... with ~": one of the cards exiled with the source
/// (CR 607.2a), chosen as the ability resolves (Borg Cube, Assimilation Assessor).
fn exiled_with_source(s: &str, b: &Builder) -> Option<Sel> {
    let r = s.strip_prefix("a ").or_else(|| s.strip_prefix("an "))?;
    let (kind, with) = r.split_once(" exiled with ")?;
    let source = match with {
        "~" => true,
        "it" => matches!(b.it, Sel::This),
        _ => false,
    };
    let (f, false, rest) = parse_object_phrase(kind)? else {
        return None;
    };
    if !source || !kind.ends_with(" card") || !end(rest).is_empty() {
        return None;
    }
    Some(Sel::Choose {
        chooser: PlayerRef::You,
        filter: Filter::and(vec![
            f,
            Filter::In(Box::new(Sel::Linked)),
            Filter::InZone(ZoneKind::Exile),
        ]),
        count: Value::c(1),
        up_to: false,
        store: None,
    })
}

/// "assimilate [objects]".
fn assimilate(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("assimilate ")?;
    let what = match exiled_with_source(r, b) {
        Some(what) => what,
        None => {
            let (what, rest) = object_ref(r, b)?;
            if !end(&rest).is_empty() {
                return None;
            }
            what
        }
    };
    Some(Effect::KeywordAction {
        action: KeywordAction::Assimilate,
        who: PlayerRef::You,
        what,
        n: Value::c(1),
    })
}

inventory::submit! { EffectPattern { name: "a701 assimilate", priority: 60, parse: assimilate } }
