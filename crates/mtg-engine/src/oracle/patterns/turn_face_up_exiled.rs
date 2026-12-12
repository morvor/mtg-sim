//! "Each player turns face up all cards they own exiled with ~, then puts all permanent
//! cards among them onto the battlefield." (Pyxis of Pandemonium): the cards its linked
//! ability exiled face down (CR 406.3, 607.2a) are turned face up, then the permanent
//! cards among them are put onto the battlefield, each under its owner's control (each
//! player puts the cards they own). A card exiled by another Pyxis (or this one before it
//! left the battlefield) isn't exiled with this one (Pyxis's ruling).

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;

fn exiled_with_source(f: Filter) -> Filter {
    Filter::And(vec![
        f,
        Filter::In(Box::new(Sel::Linked)),
        Filter::InZone(ZoneKind::Exile),
    ])
}

fn turn_face_up_exiled(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix(
        "each player turns face up all cards they own exiled with ~, then puts all ",
    )?;
    let kind = r.strip_suffix(" cards among them onto the battlefield")?;
    let before = b.targets.len();
    let put = crate::oracle::effects::parse_clause(
        &format!(
            "put all {kind} cards exiled with ~ onto the battlefield under their owners' control"
        ),
        b,
    );
    let put = match put {
        Some(e @ (Effect::Move { .. } | Effect::ForEach { .. })) if b.targets.len() == before => e,
        _ => {
            b.targets.truncate(before);
            return None;
        }
    };
    Some(Effect::Seq(vec![
        Effect::TurnFaceUp {
            what: Sel::All(exiled_with_source(Filter::Card)),
        },
        put,
    ]))
}

inventory::submit! { EffectPattern { name: "each player turns face up all cards they own exiled with ~, then puts all [kind] cards among them onto the battlefield", priority: 100, parse: turn_face_up_exiled } }
