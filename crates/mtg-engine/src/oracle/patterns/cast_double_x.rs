//! "double the value of X" in a triggered ability whose trigger object is a spell
//! ("Whenever you cast a permanent spell with a mana cost that contains {X}, double the
//! value of X."): the X of that spell (see `kw/double_x.rs`).

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::end;

fn double_x(l: &str, b: &mut Builder) -> Option<Effect> {
    if end(l).trim() != "double the value of x" {
        return None;
    }
    // Only where X is the triggering spell's: in a triggered ability whose "it" is the
    // trigger object (a cast trigger's spell).
    if !b.in_trigger || !matches!(b.it, Sel::TriggerObject | Sel::TriggerSpell) {
        return None;
    }
    Some(Effect::Custom(crate::kw::double_x::DOUBLE_X.into()))
}

inventory::submit! { EffectPattern { name: "double the value of X (of the triggering spell)", priority: 100, parse: double_x } }
