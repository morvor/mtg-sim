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

use crate::ability::{Ability, CardPart};
use crate::card::{CardDef, Layout, PrintedCard};
use crate::events::Event;
use crate::game::Game;
use crate::object::{Characteristics, FaceState, Zone};
use crate::types::*;
use smol_str::SmolStr;
use std::sync::Arc;

/// `Event::Custom` name: a permanent flipped (`obj`).
pub const FLIPPED: &str = "flipped";

/// The flip card whose characteristics the permanent `id` has: its own card, or the flip
/// card it's a copy of (a Dimir Doppelganger that became a copy of Jushi Apprentice can
/// flip: CR 110.5c, 707.3).
fn flip_card_of(g: &Game, id: ObjectId) -> Option<Arc<CardDef>> {
    let o = g.obj(id);
    let c = o
        .chars
        .printed
        .as_ref()
        .map(|p| p.0.clone())
        .or_else(|| o.card.clone())?;
    (c.layout == Layout::Flip && c.faces.len() > 1).then_some(c)
}

/// Whether `id` is a permanent with a flip card's characteristics (its own, or copied), or the
/// abilities of one under its topmost component (CR 731.2h), that hasn't flipped yet, and isn't
/// phased out (it can't be affected, CR 702.26b).
pub fn can_flip(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    let under = |a: &Ability| a.part == Some(CardPart::Flipped);
    g.is_live(id)
        && o.zone == Zone::Battlefield
        && !o.phased_out
        && !o.face_down
        && !o.flipped
        && (flip_card_of(g, id).is_some() || o.copiable.abilities.iter().any(under))
}

/// The abilities a permanent has from a component with the characteristics `c` under its topmost
/// one (CR 702.140e). Those of both sides of a flip card: the permanent uses one side or the other
/// as it's flipped or not (CR 731.2h), and so does a copy of it (CR 707.3;
/// [`crate::card_parts`]).
pub(crate) fn abilities_under(c: Characteristics) -> Vec<Ability> {
    let mut abilities = c.abilities;
    let Some(PrintedCard(card)) = c.printed.filter(|p| p.0.layout == Layout::Flip) else {
        return abilities;
    };
    for (side, part) in card
        .faces
        .iter()
        .zip([CardPart::Unflipped, CardPart::Flipped])
    {
        // (It has those of the side in use, from a copy effect or its own.)
        if !abilities.iter().any(|a| a.part == Some(part)) {
            let others = side.chars.abilities.iter().filter(|a| a.part == Some(part));
            abilities.extend(others.cloned());
        }
    }
    abilities
}

/// The copiable values a flipped permanent gets from a copy effect copying `values`
/// (CR 707.3: the copied information as modified by the copy's status): a copy of an
/// unflipped flip card has that card's alternative characteristics (CR 710.2), with the
/// flip card's color and mana cost (CR 710.1c). `None` if `values` aren't a flip card's.
pub fn flipped_copy_values(values: &Characteristics) -> Option<Characteristics> {
    let card = &values.printed.as_ref()?.0;
    if card.layout != Layout::Flip || card.faces.len() < 2 {
        return None;
    }
    let mut c = card.characteristics(FaceState::Flipped);
    c.printed = values.printed.clone();
    Some(c)
}

/// The copiable values an unflipped permanent gets from a copy effect copying `values`,
/// the values of a flipped flip card (CR 707.3, 110.5b): the flip card's normal
/// characteristics, since the copy's status is unflipped (an unflipped Vesuvan
/// Doppelganger that copies a flipped flip card "will copy both "sides" of that card but
/// use the unflipped side", its ruling). `None` if `values` aren't a flipped flip card's.
pub fn unflipped_copy_values(values: &Characteristics) -> Option<Characteristics> {
    let card = &values.printed.as_ref()?.0;
    if card.layout != Layout::Flip || card.faces.len() < 2 {
        return None;
    }
    if values.name != card.characteristics(FaceState::Flipped).name {
        return None;
    }
    let mut c = card.characteristics(FaceState::Front);
    c.printed = values.printed.clone();
    Some(c)
}

/// The copiable values `values` are those of a copy "except ..." of a flip card: `copied`
/// gives the copy's values from those copied, and the exceptions are part of them whichever
/// side of the card the copy uses (CR 707.9b, 710.1c), so an object copying it has them on both
/// sides too (CR 707.3; see [`flipped_copy_values`], [`unflipped_copy_values`]). Does nothing
/// for another card.
pub fn except_both_sides(
    values: &mut Characteristics,
    copied: impl Fn(Characteristics) -> Characteristics,
) {
    let Some(PrintedCard(card)) = &values.printed else {
        return;
    };
    if card.layout != Layout::Flip || card.faces.len() < 2 {
        return;
    }
    let mut both = CardDef::clone(card);
    for (i, side) in [FaceState::Front, FaceState::Flipped]
        .into_iter()
        .enumerate()
    {
        both.faces[i].chars = copied(card.characteristics(side));
    }
    values.printed = Some(PrintedCard(Arc::new(both)));
}

/// Flips the permanent `id` (CR 710): it keeps being the same object with the flipped
/// status, and has its alternative characteristics from now on. Returns false if it
/// can't flip (not a flip card, or already flipped: CR 710.4). A permanent that's a copy
/// of a flip card only gets the flipped status: the copy effect applies it
/// ([`flipped_copy_values`]), and it keeps it as it copies other objects (CR 110.5c).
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

/// "You may flip it" (Callow Jushi) isn't offered for a permanent that can't flip: one that has left
/// the battlefield by then or phased out, or has flipped already (CR 608.2d, 710.4).
struct OnlyIfItCanFlip;

impl crate::kw::KeywordRules for OnlyIfItCanFlip {
    fn kinds(&self) -> &'static [crate::keywords::KeywordKind] {
        &[]
    }

    fn custom_effect_possible(&self, g: &Game, name: &str, ctx: &crate::eval::Ctx) -> Option<bool> {
        let able = |id: ObjectId| {
            let merged = crate::merge::has_flipping_component(g, id) && !g.obj(id).flipped;
            merged || can_flip(g, id)
        };
        (name == crate::merge::FLIP).then(|| ctx.source.is_some_and(able))
    }
}

inventory::submit! { crate::kw::KeywordRegistration(&OnlyIfItCanFlip) }
