//! Mana value (CR 202.3): the total amount of mana in an object's mana cost, with the
//! special cases for objects with no mana cost (CR 202.3a): the back face of a nonmodal
//! double-faced card (CR 202.3b, 712.6b, 712.6d) and melded permanents (CR 202.3c,
//! 713.5c). X is 0 except on the stack (CR 202.3e); hybrid and Phyrexian symbols are
//! counted by [`crate::mana::ManaSymbol::mana_value`] (CR 202.3f, 202.3g); split cards
//! get their combined or half's mana cost from their characteristics (CR 202.3d).

use crate::ability::Modification;
use crate::card::Layout;
use crate::game::{Game, Layer1};
use crate::object::{Characteristics, FaceState, GameObject, ObjKind, Zone};
use crate::types::ObjectId;

/// The value of X for mana value purposes: the number chosen for it while the object is
/// on the stack, 0 anywhere else (CR 202.3e).
/// A permanent an "as [this] enters" effect is being applied to is judged as it would exist on
/// the battlefield (CR 614.12): X is 0 (Thunderous Velocipede with a Feral Hydra cast with X).
fn x_for(g: &Game, o: &GameObject) -> u32 {
    let recording = g.zones.recording_entry.as_ref();
    let enters = recording.is_some_and(|r| r.entering == o.id && !r.instead);
    if o.zone == Zone::Stack && !enters {
        o.stack.as_ref().and_then(|s| s.x).unwrap_or(0).max(0) as u32
    } else {
        0
    }
}

/// Whether a copy effect (CR 707), of a resolved spell or ability or of a static one
/// (`static_copy.rs`), sets the object's copiable values, or did as it last existed: the object
/// is a copy of something else rather than its own card.
pub fn is_copying(g: &Game, id: ObjectId) -> bool {
    let changes = g.obj(id).copiable_changes.as_deref();
    changes.is_some_and(|c| c.is_copy)
}

/// Whether the copy effect that made `o`, a double-faced copy, gave both its faces no mana
/// cost (CR 707.9b).
fn copied_without_mana_cost(o: &GameObject) -> bool {
    let changes = o.copiable_changes.iter().flat_map(|c| &c.changes);
    changes.into_iter().any(|change| match change {
        Layer1::FaceExceptions(mods) => mods.iter().any(|m| matches!(m, Modification::NoManaCost)),
        _ => false,
    })
}

/// Mana value of the object `id` with characteristics `c` (its current characteristics,
/// or those it would have as a spell, CR 601.3e).
pub fn mana_value_with(g: &Game, id: ObjectId, c: &Characteristics) -> u32 {
    let o = g.obj(id);
    let x = x_for(g, o);
    if let Some(mc) = &c.mana_cost {
        return mc.mana_value_with_x(x);
    }
    // CR 202.3a: no mana cost means 0, except for the back face of a nonmodal
    // double-faced object and a melded permanent. A copy of either has mana value 0 (CR
    // 202.3b, 202.3c), even if the object representing the copy is itself such a card.
    if o.face_down || is_copying(g, id) {
        return 0;
    }
    let Some(card) = &o.card else {
        return 0;
    };
    // CR 202.3b, 712.6b, 712.6d: the back face of a nonmodal double-faced card (up on the
    // battlefield or the stack, or the face a spell would have as it's cast transformed,
    // CR 601.3e) uses the mana cost of its front face. So does that of a copy that is itself
    // double-faced, each of its faces having what the same face of the original has (a token,
    // CR 707.8a; a copy of a permanent spell, CR 707.10g; register
    // `token-copy-with-its-back-face-up-has-its-front-faces-mana-value`), unless both faces
    // were copied without a mana cost (CR 707.9b).
    let nonmodal_dfc =
        matches!(card.layout, Layout::Transform | Layout::Battle) && card.faces.len() > 1;
    if nonmodal_dfc && (o.face == FaceState::Back || c.name == card.faces[1].chars.name) {
        if copied_without_mana_cost(o) {
            return 0;
        }
        return card
            .front()
            .chars
            .mana_cost
            .as_ref()
            .map_or(0, |m| m.mana_value_with_x(x));
    }
    // CR 202.3c, 713.5c: a melded permanent uses the combined mana cost of the front faces
    // of each card that represents it (not of what merged under it, CR 731.2a).
    if o.face == FaceState::Melded && o.kind == ObjKind::Card {
        return crate::merge::melded_cards(g, id)
            .iter()
            .map(|part| {
                let p = g.obj(*part);
                match &p.card {
                    Some(card) if p.kind == ObjKind::Card => card
                        .front()
                        .chars
                        .mana_cost
                        .as_ref()
                        .map_or(0, |m| m.mana_value()),
                    _ => 0,
                }
            })
            .sum();
    }
    0
}

/// The `Filter::Custom` predicates "with an even / odd mana value" (CR 202.3; 0 is even)
/// evaluated against the characteristics being viewed: those a card would have as the
/// spell proposed with its chosen X (CR 601.2e, 601.3a), not only its current ones.
pub fn custom_parity_filter(
    g: &Game,
    name: &str,
    id: ObjectId,
    c: &Characteristics,
) -> Option<bool> {
    use crate::kw::{combat_limits, companion};
    use crate::oracle::patterns::zone_move_grammar;
    let odd = match name {
        combat_limits::EVEN_MANA_VALUE
        | companion::EVEN_MANA_VALUE
        | zone_move_grammar::EVEN_MANA_VALUE => false,
        combat_limits::ODD_MANA_VALUE
        | companion::ODD_MANA_VALUE
        | zone_move_grammar::ODD_MANA_VALUE => true,
        _ => return None,
    };
    Some((mana_value_with(g, id, c) % 2 == 1) == odd)
}
