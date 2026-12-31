//! Flip cards (CR 710).
//!
//! A flip card's normal characteristics are its top half; the alternative name, text box,
//! type line, power and toughness of its bottom half apply only while it's a flipped
//! permanent on the battlefield (CR 710.1a, 710.1b, 710.2). Its color and mana cost don't
//! change as it flips, and effects that applied to it keep applying (CR 710.1c): flipping
//! doesn't make it a new object. Flipping is one-way; a permanent that leaves the
//! battlefield forgets it was flipped (CR 710.4, 110.5). A merged permanent flips its
//! flip-card components (CR 731.2h, [`crate::merge::flip`]).
//!
//! "Flip [this permanent]" is the custom effect [`crate::merge::FLIP`], compiled in
//! `oracle/patterns/r730_flip.rs`.

use crate::card::{CardDef, Layout};
use crate::events::Event;
use crate::game::Game;
use crate::object::{Characteristics, FaceState, GameObject, Zone};
use crate::types::*;
use smol_str::SmolStr;
use std::sync::Arc;

/// `Event::Custom` name: a permanent flipped (`obj`).
pub const FLIPPED: &str = "flipped";

/// Whether the permanent `id` can flip: any that hasn't yet (CR 710.4), whatever its card, since
/// being flipped is a status (CR 110.5, 110.5c), unless it's phased out (it can't be affected,
/// CR 702.26b).
fn can_flip(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    g.is_live(id) && o.zone == Zone::Battlefield && !o.phased_out && !o.face_down && !o.flipped
}

/// The copiable values `values` of a flip card as a permanent that copies them has them, `flipped`
/// or not (CR 707.3: the copied information as modified by the copy's status): the flip card's
/// alternative characteristics if the copy is flipped, its normal ones if it isn't, whichever of
/// them what it copies has (CR 110.5c, 710.2; an unflipped Vesuvan Doppelganger that copies a
/// flipped flip card "will copy both "sides" of that card but use the unflipped side", its
/// ruling). What it has besides stays: its color and mana cost (CR 710.1c), the abilities of what's
/// merged with it (CR 731.2a), what another copy effect's exceptions gave it (CR 707.9b). `None`
/// if they aren't a flip card's, or are the ones wanted.
pub fn copied_side(values: &Characteristics, flipped: bool) -> Option<Characteristics> {
    let card = values.printed.as_ref().map(|p| &p.0).filter(is_flip_card)?;
    let normal = card.characteristics(FaceState::Front);
    let alternative = card.characteristics(FaceState::Flipped);
    let (used, other) = match flipped {
        true => (alternative, normal),
        false => (normal, alternative),
    };
    if values.name == used.name {
        return None;
    }
    let mut c = values.clone();
    if c.name == other.name {
        c.name = used.name.clone();
    }
    if c.rules_text == other.rules_text {
        c.rules_text = used.rules_text.clone();
    }
    if (c.power, c.toughness) == (other.power, other.toughness) {
        (c.power, c.toughness) = (used.power, used.toughness);
    }
    // Its type line, with the types it has "in addition to its other types".
    let types = |c: u16, o: u16, u: u16| if c & o == o { c & !o | u } else { c };
    c.card_types.0 = types(c.card_types.0, other.card_types.0, used.card_types.0);
    let [now, o, u] = [&c, &other, &used].map(|x| u16::from(x.supertypes.0));
    c.supertypes.0 = types(now, o, u) as u8;
    if other.subtypes.iter().all(|s| c.subtypes.contains(s)) {
        c.subtypes.retain(|s| !other.subtypes.contains(s));
        for s in &used.subtypes {
            if !c.subtypes.contains(s) {
                c.subtypes.push(s.clone());
            }
        }
    }
    // Its text box, then the other abilities.
    let mut others = std::mem::take(&mut c.abilities);
    for a in &other.abilities {
        if let Some(i) = others.iter().position(|b| b.text == a.text) {
            others.remove(i);
        }
    }
    c.abilities = used.abilities;
    c.abilities
        .retain(|a| !others.iter().any(|b| b.text == a.text));
    c.abilities.extend(others);
    Some(c)
}

/// Flips the permanent `id` (CR 710): it keeps being the same object with the flipped
/// status, and a flip card has its alternative characteristics from now on. Returns false if
/// it can't flip. A permanent that's a copy of a flip card only gets the flipped status: the
/// copy effect applies it ([`copied_side`]), and it keeps it as it copies other objects
/// (CR 110.5c).
pub fn flip(g: &mut Game, id: ObjectId) -> bool {
    if !can_flip(g, id) {
        return false;
    }
    g.objects[id.0 as usize].flipped = true;
    if crate::merge::is_merged(g, id) {
        // CR 731.2h: a merged permanent flips its flip-card components.
        crate::merge::flip(g, id);
    } else if let Some(card) = flip_card(g.obj(id)).cloned() {
        let o = &mut g.objects[id.0 as usize];
        o.face = FaceState::Flipped;
        o.base = card.characteristics(FaceState::Flipped);
    }
    g.dirty = true;
    g.log(|g| format!("{} flips", g.describe(id)));
    g.emit(Event::Custom {
        name: SmolStr::new(FLIPPED),
        player: Some(g.obj(id).controller),
        obj: Some(id),
        amount: 0,
    });
    true
}

/// The flip card `o` is, or is a token copy of (CR 710.1).
pub fn flip_card(o: &GameObject) -> Option<&Arc<CardDef>> {
    o.card.as_ref().filter(is_flip_card)
}

fn is_flip_card(card: &&Arc<CardDef>) -> bool {
    card.layout == Layout::Flip && card.faces.len() > 1
}
