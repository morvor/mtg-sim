//! CR 701.27 Transform.
//!
//! * Only permanents represented by double-faced cards or double-faced tokens can
//!   transform (CR 701.27a, 701.27d, 712.7) — modal double-faced cards included
//!   (CR 712.3) — but not meld cards (CR 713.1c) or face-down permanents (CR 712.12a). If
//!   the face it would transform into is an instant or sorcery face, nothing happens
//!   (CR 701.27e).
//! * Transforming isn't turning face up or face down (CR 701.27b): it's a separate event
//!   (`Event::Transformed`).
//! * "Whenever [a permanent] transforms into [a quality]" triggers if it has that quality
//!   immediately after it transforms (CR 701.27f): the trigger's filter is checked against
//!   the permanent after the event.
//! * An activated or triggered ability of a permanent that tries to transform it does so
//!   only if it hasn't transformed since the ability was put onto the stack; for a delayed
//!   triggered ability, since that ability was created (CR 701.27g).
//! * A "transformed permanent" is a double-faced permanent with its back face up, and never
//!   a melded or merged permanent (CR 701.27h): the custom filter [`TRANSFORMED`]. (Older
//!   rulings also exclude modal double-faced permanents, from when those couldn't
//!   transform; the current rule doesn't.)

use crate::ability::*;
use crate::card::{CardDef, Layout};
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::*;
use crate::types::*;
use std::collections::BTreeMap;
use std::sync::Arc;

/// When each permanent last transformed.
#[derive(Clone, Debug, Default)]
pub struct TransformState {
    pub last: BTreeMap<ObjectId, Timestamp>,
}

/// `Ctx::nums` variable of a delayed triggered ability: the timestamp counter when it was
/// created (CR 701.27g).
pub const DELAYED_CREATED: Var = vars::USER + 730;

/// The variable an [`Effect::Transform`] sets to the permanents it transformed: "Then if ~
/// didn't transform this way, ..." (Enduring Angel) asks whether it is among them, not
/// whether its back face is up (a copy of Enduring Angel transformed back to its front face
/// transformed all the same).
pub const TRANSFORMED_THIS_WAY: Var = vars::USER + 731;

/// `Filter::Custom`: "transformed permanent" (CR 701.27h).
pub const TRANSFORMED: &str = "transformed";

/// A double-faced card or token (CR 712.7; not a meld card, CR 713.1, 713.1c).
fn transforming_layout(l: Layout) -> bool {
    l.is_double_faced()
}

/// The double-faced card that `o` is, or is a double-faced token copy of (CR 712.1, 707.8a).
pub fn double_faced_card(o: &GameObject) -> Option<&Arc<CardDef>> {
    let double_faced = |c: &&Arc<CardDef>| transforming_layout(c.layout) && c.faces.len() >= 2;
    o.card.as_ref().filter(double_faced)
}

/// The face the double-faced card or token `o` turns up as the permanent it represents, alone or
/// with others, transforms; `None` if it isn't one (CR 701.27d), or if that's an instant or
/// sorcery face (CR 701.27e).
pub fn other_face(o: &GameObject) -> Option<FaceState> {
    let card = double_faced_card(o)?;
    let (face, i) = match o.face {
        FaceState::Front => (FaceState::Back, 1),
        FaceState::Back => (FaceState::Front, 0),
        _ => return None,
    };
    let types = &card.faces[i].chars.card_types;
    let spell = types.contains(CardType::Instant) || types.contains(CardType::Sorcery);
    (!spell).then_some(face)
}

/// Whether the permanent `id` can transform now (CR 701.27a, 701.27d, 701.27e).
pub fn can_transform(g: &Game, id: ObjectId) -> bool {
    can_transform_by(g, id, false)
}

/// [`can_transform`], for a transformation caused by the permanent's own daybound or
/// nightbound ability when `day_night` is set: a permanent with daybound or nightbound
/// can't transform any other way (CR 702.145b, 702.145e).
pub fn can_transform_by(g: &Game, id: ObjectId, day_night: bool) -> bool {
    let o = g.obj(id);
    // A phased-out permanent can't be affected (CR 702.26b).
    if o.zone != Zone::Battlefield || !g.is_live(id) || o.face_down || o.phased_out {
        return false;
    }
    if !day_night && crate::kw::daybound::transforms_only_by_day_night(g, id) {
        return false;
    }
    // "Can't transform" (and so can't convert, CR 701.28g).
    if crate::kwa::convert::cant_transform(g, id) {
        return false;
    }
    // (A merged permanent, if one of its components can: CR 731.2i.)
    let cards = crate::merge::represented_by(g, id);
    cards.iter().any(|c| other_face(g.obj(*c)).is_some())
}

/// Whether the permanent `id` has `face`, the front or the back one, up as a double-faced card or
/// token that can turn to its other face. A merged permanent has if its components that can turn
/// have (register `merged-permanent-has-the-face-up-that-its-component-has`).
pub fn has_face_up(g: &Game, id: ObjectId, face: FaceState) -> bool {
    let cards = crate::merge::represented_by(g, id);
    let can_turn = |c: &&GameObject| other_face(c).is_some();
    let mut faces = cards.iter().map(|c| g.obj(*c)).filter(can_turn);
    faces.next().is_some_and(|c| c.face == face) && faces.all(|c| c.face == face)
}

/// Whether `id` is represented by a double-faced card or a double-faced token, or by a
/// meld card or a melded permanent (no longer double-faced cards, CR 712.1, 713.1, but
/// alike for turning face down, CR 712.13, 713.7), as opposed to a single-faced object
/// that may be a copy of one (CR 712.7). A token copy of a meld card or of a melded
/// permanent is neither a double-faced token (CR 707.8a covers only double-faced objects)
/// nor a meld card, so it isn't one.
pub fn is_double_faced_permanent(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    let Some(card) = o.card.as_ref() else {
        return false;
    };
    match o.kind {
        ObjKind::Card => card.layout.is_double_faced_or_meld(),
        ObjKind::Token => card.layout.is_double_faced(),
        _ => false,
    }
}

/// Whether the card `id` can be put onto the battlefield transformed (with its back face
/// up): a double-faced card or token that can transform (not a meld card, CR 713.1c), or
/// a copy of one cast or copied as a spell (CR 712.8a, 701.27j). A card that isn't
/// double-faced stays in its current zone (CR 712.11a).
pub fn can_enter_transformed(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    matches!(
        o.kind,
        ObjKind::Card | ObjKind::Token | ObjKind::CardCopy | ObjKind::SpellCopy
    ) && o
        .card
        .as_ref()
        .is_some_and(|c| transforming_layout(c.layout) && c.faces.len() >= 2)
}

/// Whether the object `id` (off the battlefield) can be cast "transformed", with its back
/// face up (CR 712.8a): a double-faced card or a copy of one, but not a meld card, whose
/// back face is only part of a combined face (CR 713.1b, 713.5a), and never a token, which
/// can't move to the stack (CR 111.8).
pub fn can_be_cast_transformed(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    matches!(o.kind, ObjKind::Card | ObjKind::CardCopy)
        && o.card
            .as_ref()
            .is_some_and(|c| transforming_layout(c.layout) && c.faces.len() >= 2)
}

/// Records that `id` transformed, with the new timestamp it got.
pub fn record(g: &mut Game, id: ObjectId, ts: Timestamp) {
    g.transforms.last.insert(id, ts);
}

/// CR 701.27g: whether the resolving ability (`ctx`) may transform `id`.
pub fn ability_may_transform(g: &Game, id: ObjectId, ctx: &Ctx) -> bool {
    if ctx.source != Some(id) {
        return true;
    }
    let Some(so) = ctx.stack_obj else {
        return true;
    };
    let s = g.obj(so);
    let Some(si) = s.stack.as_deref() else {
        return true;
    };
    if !matches!(
        si.kind,
        StackKind::Activated { source, .. } | StackKind::Triggered { source, .. } if source == id
    ) {
        return true;
    }
    let since = match ctx.nums.get(&DELAYED_CREATED) {
        Some(t) => *t as Timestamp,
        None => s.timestamp,
    };
    !g.transforms.last.get(&id).is_some_and(|t| *t >= since)
}

/// The context saved with a delayed triggered ability as it's created (CR 701.27g).
pub fn delayed_ctx(g: &Game, ctx: &Ctx) -> Ctx {
    let mut c = ctx.clone();
    c.nums.insert(DELAYED_CREATED, g.next_timestamp as i64);
    c
}

/// A double-faced permanent with its back face up; never a melded or merged permanent
/// (CR 701.27h).
pub fn is_transformed(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    o.zone == Zone::Battlefield
        && o.face == FaceState::Back
        && o.merged_with.is_empty()
        && o.card
            .as_ref()
            .is_some_and(|c| transforming_layout(c.layout) && c.faces.len() >= 2)
}

pub fn custom_filter(g: &Game, name: &str, id: ObjectId, _ctx: &Ctx) -> Option<bool> {
    (name == TRANSFORMED).then(|| is_transformed(g, id))
}
