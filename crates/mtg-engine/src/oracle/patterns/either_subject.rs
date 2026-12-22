//! "equipped creature or a creature you control named Vecna gets +X/+X until end of turn"
//! (Hand of Vecna): a subject naming one object by two descriptions, the first a specific
//! object ("equipped creature", "enchanted creature", "~") and the second a kind of object.
//! As the instruction is carried out, its controller chooses one object matching either
//! (CR 608.2d; Hand of Vecna's ruling: "you choose which creature to apply the bonus to as
//! the triggered ability resolves").

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;

/// The specific object of the first description.
fn specific(a: &str) -> Option<Sel> {
    Some(match a {
        "equipped creature" | "enchanted creature" => Sel::AttachedTo,
        "~" => Sel::This,
        _ => return None,
    })
}

fn either_subject(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let (subject, verb, rest) = [" gets ", " gains "]
        .iter()
        .find_map(|v| l.split_once(v).map(|(s, r)| (s, *v, r)))?;
    let (a, other) = subject.split_once(" or ")?;
    let sel = specific(a)?;
    let other = other
        .strip_prefix("a ")
        .or_else(|| other.strip_prefix("an "))?;
    let (f, plural, tail) = parse_object_phrase(other)?;
    if plural || !end(tail).is_empty() || f.zone().is_some_and(|z| z != ZoneKind::Battlefield) {
        return None;
    }
    let f = super::filters_relational::resolve_referent(f, b)?;
    let before = b.targets.len();
    let e = crate::oracle::effects::parse_clause(&format!("{a}{verb}{rest}"), b);
    let e = match e {
        Some(Effect::Modify {
            what,
            mods,
            duration,
        }) if format!("{what:?}") == format!("{sel:?}") && b.targets.len() == before => {
            Effect::Modify {
                what: Sel::Choose {
                    chooser: PlayerRef::You,
                    filter: Filter::Or(vec![Filter::In(Box::new(sel)), f]),
                    count: Value::Const(1),
                    up_to: false,
                    store: None,
                },
                mods,
                duration,
            }
        }
        _ => {
            b.targets.truncate(before);
            return None;
        }
    };
    Some(e)
}

inventory::submit! { EffectPattern { name: "[specific object] or a [kind of object] gets/gains ...", priority: 100, parse: either_subject } }
