//! "Return it to the battlefield flipped." (Homura, Human Ascendant: "When Homura, Human
//! Ascendant dies, return it to the battlefield flipped."): a flip card put onto the
//! battlefield with its alternative characteristics from the start (CR 710.2;
//! [`Destination::flipped`]). Only on a flip card's own text; a copy of it has the ability
//! too, and returns its own card, which enters flipped whatever card it is (CR 110.5b).

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::{parse_sentence, Builder};
use crate::oracle::phrases::end;

/// Marks the instruction's moves onto the battlefield as entering flipped.
fn mark(e: &mut Effect) -> bool {
    match e {
        Effect::Move { to, .. } if to.zone == ZoneKind::Battlefield => {
            to.flipped = true;
            true
        }
        Effect::Seq(v) => v.iter_mut().fold(false, |a, x| mark(x) || a),
        Effect::May { effect, .. } => mark(effect),
        _ => false,
    }
}

fn return_flipped(l: &str, b: &mut Builder) -> Option<Effect> {
    if b.ctx.layout != crate::card::Layout::Flip {
        return None;
    }
    let head = end(l).strip_suffix(" flipped")?;
    if !head.starts_with("return ") || !head.ends_with(" to the battlefield") {
        return None;
    }
    let saved = (b.targets.len(), b.it.clone(), b.it_player.clone());
    let Some(mut e) = parse_sentence(head, b) else {
        b.targets.truncate(saved.0);
        (b.it, b.it_player) = (saved.1, saved.2);
        return None;
    };
    if !mark(&mut e) {
        b.targets.truncate(saved.0);
        (b.it, b.it_player) = (saved.1, saved.2);
        return None;
    }
    Some(e)
}

inventory::submit! { EffectPattern { name: "return [it] to the battlefield flipped", priority: 100, parse: return_flipped } }
