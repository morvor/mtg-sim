//! The parts of a card that a permanent can be without: the halves of a Room, of which it has
//! those that are unlocked (CR 709.5), and the sides of a flip card, of which it uses one or the
//! other (CR 710.2).
//!
//! Which part a characteristic is in is copied along with it (CR 709.5, 707.3), and the abilities
//! of both parts come along as the permanent merges with others (CR 702.140e, 731.2h). The
//! unlocked designations and the flipped status that choose among the parts are each permanent's
//! own (CR 707.2, 709.5c, 110.5c). So every ability in such a part says which one it's in
//! ([`AbilityDef::part`]), and the choice is made once copy effects and merges have applied
//! ([`choose`]).
//!
//! [`AbilityDef::part`]: crate::ability::AbilityDef::part

use crate::ability::CardPart;
use crate::card::{CardDef, Layout};
use crate::game::Game;
use crate::object::{Characteristics, Zone};
use crate::rooms::{is_room_card, remove_locked_halves, unlocked};
use crate::types::*;
use std::sync::Arc;

/// Notes which part of the card each of its abilities is in.
pub(crate) fn note(card: &mut CardDef) {
    let parts = if is_room_card(card) {
        [CardPart::Half(0), CardPart::Half(1)]
    } else if card.layout == Layout::Flip {
        [CardPart::Unflipped, CardPart::Flipped]
    } else {
        return;
    };
    for (face, part) in card.faces.iter_mut().zip(parts) {
        for a in &mut face.chars.abilities {
            Arc::make_mut(a).part = Some(part);
        }
    }
}

/// Takes from the characteristics `c` of a permanent what's in the parts of its card that it's
/// without: the halves that aren't `unlocked` (CR 709.5), and the side of a flip card that it
/// isn't using (CR 710.2).
fn take_rest(c: &mut Characteristics, unlocked: [bool; 2], flipped: bool) {
    remove_locked_halves(c, unlocked);
    c.abilities.retain(|a| match a.part {
        None => true,
        Some(CardPart::Half(i)) => unlocked[usize::from(i)],
        Some(CardPart::Unflipped) => !flipped,
        Some(CardPart::Flipped) => flipped,
    });
}

/// Leaves each permanent only the parts of its card that its designations and status give it.
/// Called as characteristics are computed, after copy effects and merges.
pub(crate) fn choose(g: &mut Game, live: &[ObjectId]) {
    for id in live {
        let o = g.obj(*id);
        if o.zone == Zone::Battlefield && !o.face_down {
            let (halves, flipped) = (unlocked(g, *id), o.flipped);
            take_rest(&mut g.objects[id.0 as usize].chars, halves, flipped);
        }
    }
}

/// The copiable values of the permanent `id` with only the parts of its card that it has: what
/// it is before any effect that isn't copied.
pub(crate) fn values_in_use(g: &Game, id: ObjectId) -> Characteristics {
    let o = g.obj(id);
    let mut c = o.copiable.clone();
    take_rest(&mut c, unlocked(g, id), o.flipped);
    c
}
