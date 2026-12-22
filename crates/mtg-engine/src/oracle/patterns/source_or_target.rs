//! "Exile ~ or up to one target creature." (Kaya, Ghost Assassin): one object, chosen as
//! the instruction is carried out, from the source and the target. With a target, its
//! controller chooses as it resolves which of the two to exile; without one, the source is
//! exiled (Kaya's rulings: "You choose whether or not to target a creature as you activate
//! the first ability. If you chose a target creature, you choose whether to exile Kaya or
//! that creature as the ability resolves."). What the instruction exiles is "that card"
//! afterwards.

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;

fn source_or_target(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("exile ~ or up to one target ")?;
    let before = b.targets.len();
    let e = crate::oracle::effects::parse_clause(&format!("exile up to one target {r}"), b);
    let (face_down, link, slot) = match e {
        Some(Effect::Exile {
            what: Sel::Target(slot),
            face_down,
            link,
        }) if b.targets.len() == before + 1 => (face_down, link, slot),
        _ => {
            b.targets.truncate(before);
            return None;
        }
    };
    let exile = |what| Effect::Exile {
        what,
        face_down,
        link,
    };
    // "that card": the card the instruction exiled, whichever it was (CR 400.7j).
    b.it = Sel::Var(vars::IT);
    Some(Effect::If {
        cond: Condition::SelNonEmpty(Sel::Target(slot)),
        then: Box::new(Effect::ChooseOne {
            who: PlayerRef::You,
            options: vec![
                ("Exile ~".into(), exile(Sel::This)),
                ("Exile the target".into(), exile(Sel::Target(slot))),
            ],
        }),
        otherwise: Box::new(exile(Sel::This)),
    })
}

inventory::submit! { EffectPattern { name: "exile ~ or up to one target [object]", priority: 100, parse: source_or_target } }
