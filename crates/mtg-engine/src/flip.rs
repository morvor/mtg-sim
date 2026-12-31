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

/// Whether the permanent `id` can flip: any that hasn't yet (CR 710.4), whatever its card and
/// whether it's face up or face down, since being flipped is a status (CR 110.5, 110.5c), unless
/// it's phased out (it can't be affected, CR 702.26b).
fn can_flip(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    g.is_live(id) && o.zone == Zone::Battlefield && !o.phased_out && !o.flipped
}

/// The copiable values of a flip card, or of a permanent that contains one, as they are unflipped
/// and flipped (CR 710.2, 731.2h; [`Characteristics::sides`]). A copy has both and uses those of
/// its own status, whichever of them what it copies has (CR 110.5c, 707.3): an unflipped Vesuvan
/// Doppelganger that copies a flipped flip card "will copy both "sides" of that card but use the
/// unflipped side" (its ruling).
#[derive(Clone)]
pub struct Sides(Arc<[Characteristics; 2]>);

impl std::fmt::Debug for Sides {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Sides({:?}, {:?})", self.0[0].name, self.0[1].name)
    }
}

impl Sides {
    /// `side(flipped)`: the values as they are unflipped or flipped.
    pub(crate) fn of(side: impl Fn(bool) -> Characteristics) -> Sides {
        Sides(Arc::new([side(false), side(true)]))
    }
}

/// The copiable values `values` as a permanent has them that's flipped, or isn't.
pub(crate) fn side(values: &Characteristics, flipped: bool) -> Characteristics {
    match &values.sides {
        Some(Sides(both)) => Characteristics {
            printed: values.printed.clone(),
            sides: values.sides.clone(),
            ..both[usize::from(flipped)].clone()
        },
        None => values.clone(),
    }
}

/// Makes a change to the copiable values `values` of a permanent that's `flipped` or isn't, and to
/// what they are with the other status: that's as much part of them (CR 707.9b).
/// `change(values, flipped)` makes it to the values with one status.
pub(crate) fn change(
    values: &mut Characteristics,
    flipped: bool,
    change: impl Fn(&mut Characteristics, bool),
) {
    if values.sides.is_some() {
        let both = Sides::of(|flipped| {
            let mut side = side(values, flipped);
            side.sides = None;
            change(&mut side, flipped);
            side
        });
        values.sides = Some(both);
        *values = side(values, flipped);
    } else {
        change(values, flipped);
    }
}

/// Flips the permanent `id` (CR 710): it keeps being the same object with the flipped
/// status, and a flip card has its alternative characteristics from now on. Returns false if
/// it can't flip. A permanent that's a copy of a flip card only gets the flipped status: the
/// copy effect applies it ([`side`]), and it keeps it as it copies other objects (CR 110.5c).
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
