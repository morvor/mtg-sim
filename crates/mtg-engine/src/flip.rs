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

use crate::card::Layout;
use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::object::{Characteristics, FaceState, Zone};
use crate::types::*;
use smol_str::SmolStr;

/// `Event::Custom` name: a permanent flipped (`obj`).
pub const FLIPPED: &str = "flipped";

/// The flip card whose characteristics the permanent `id` has: its own card, or the flip
/// card it's a copy of (a Dimir Doppelganger that became a copy of Jushi Apprentice can
/// flip: CR 110.5c, 707.3).
fn flip_card_of(g: &Game, id: ObjectId) -> Option<std::sync::Arc<crate::card::CardDef>> {
    let o = g.obj(id);
    let c = o
        .chars
        .printed
        .as_ref()
        .map(|p| p.card.clone())
        .or_else(|| o.card.clone())?;
    (c.layout == Layout::Flip && c.faces.len() > 1).then_some(c)
}

/// Whether `id` is a permanent with a flip card's characteristics (its own, or copied)
/// that hasn't flipped yet, and isn't phased out (it can't be affected, CR 702.26b).
pub fn can_flip(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    g.is_live(id)
        && o.zone == Zone::Battlefield
        && !o.phased_out
        && !o.face_down
        && !o.flipped
        && o.face == FaceState::Front
        && flip_card_of(g, id).is_some()
}

/// The copiable values the permanent `t` gets from a copy effect copying `values`, those of a
/// flip card, as modified by its own status (CR 707.3): a flipped permanent has the card's
/// alternative characteristics (CR 710.2) with its color and mana cost (CR 710.1c), an
/// unflipped one its normal ones, whichever of them the copied object uses (an unflipped
/// Vesuvan Doppelganger that copies a flipped flip card "will copy both "sides" of that card
/// but use the unflipped side", its ruling). The exceptions of the copy effects that made the
/// copied object what it is hold for both sides ([`crate::card::PrintedCard::changes`]; a copy
/// of Planet Shore Leave copying Akki Lavarunner is an artifact creature, and flips into an
/// artifact creature). `None` if `values` aren't a flip card's.
pub fn copy_values_by_status(
    g: &Game,
    values: &Characteristics,
    t: ObjectId,
    ctx: &Ctx,
) -> Option<Characteristics> {
    let printed = values.printed.as_ref().filter(|p| p.is_flip())?;
    let side = if g.obj(t).flipped {
        FaceState::Flipped
    } else {
        FaceState::Front
    };
    let mut c = printed.card.characteristics(side);
    for changes in &printed.changes {
        c = g.with_copy_exceptions(c, changes, ctx, t, None);
    }
    c.printed = values.printed.clone();
    Some(c)
}

/// Flips the permanent `id` (CR 710): it keeps being the same object with the flipped
/// status, and has its alternative characteristics from now on. Returns false if it
/// can't flip (not a flip card, or already flipped: CR 710.4). A permanent that's a copy
/// of a flip card only gets the flipped status: the copy effect applies it
/// ([`copy_values_by_status`]), and it keeps it as it copies other objects (CR 110.5c).
pub fn flip(g: &mut Game, id: ObjectId) -> bool {
    if crate::merge::is_merged(g, id) {
        // CR 731.2h: a merged permanent flips its flip-card components. One that has a flip
        // card's characteristics from a copy effect (a Clone copying one, with a creature
        // merged under it) flips like any copy of a flip card.
        let copy = can_flip(g, id);
        if g.obj(id).flipped || !(crate::merge::flip(g, id) || copy) {
            return false;
        }
        g.dirty = true;
    } else {
        if !can_flip(g, id) {
            return false;
        }
        let own = g
            .obj(id)
            .card
            .clone()
            .filter(|c| c.layout == Layout::Flip && c.faces.len() > 1);
        let o = &mut g.objects[id.0 as usize];
        if let Some(card) = own {
            o.face = FaceState::Flipped;
            o.base = card.characteristics(FaceState::Flipped);
        }
        g.dirty = true;
        g.log(|g| format!("{} flips", g.describe(id)));
    }
    g.objects[id.0 as usize].flipped = true;
    g.emit(Event::Custom {
        name: SmolStr::new(FLIPPED),
        player: Some(g.obj(id).controller),
        obj: Some(id),
        amount: 0,
    });
    true
}
