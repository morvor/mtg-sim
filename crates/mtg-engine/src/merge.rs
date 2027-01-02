//! Permanents represented by more than one card or token: merged permanents (CR 731,
//! from mutate, CR 702.140) and melded permanents (CR 701.42, 713.1).
//!
//! Such a permanent keeps its components in `merged_with`, topmost first: objects outside
//! every zone that carry each card or token. A merged permanent has the characteristics
//! of its topmost component and the abilities of all of them (CR 731.2a, 702.140e): each
//! merge is a copiable effect applied with the copy effects in timestamp order (CR 613.2a,
//! [`merges`]). A melded permanent (face `Melded`) has the characteristics of the meld
//! result's combined back face (CR 713.1a). When it leaves the battlefield, one permanent
//! leaves and each component is put into the new zone (CR 713.8, 731.3): its owner arranges
//! them in a graveyard or library, the player exiling it orders their timestamps (CR
//! 713.8a-b, 731.3a-b), a replacement effect applied to the move applies to each (CR 713.8d,
//! 731.3d), and an effect that finds the new object finds all of them (CR 713.8c, 731.3c,
//! [`found_objects`]). Stickers on it stay with only one of the objects it becomes, chosen by
//! its owner (CR 123.5c).

use crate::ability::{
    vars, Ability, Condition, Effect, Filter, LibraryPosition, Sel, Var, ZoneKind,
};
use crate::card::{CardDb, CardDef};
use crate::copy_rules::asks_for_cards;
use crate::eval::Ctx;
use crate::events::{Event, MoveCause};
use crate::game::{ContinuousEffect, Game};
use crate::object::{Characteristics, EventInfo, FaceState, GameObject, ObjKind, Zone};
use crate::replacement::{EtbInfo, MoveEv};
use crate::types::*;
use smol_str::SmolStr;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Bookkeeping for merged permanents, in `Game::merges`.
#[derive(Clone, Debug, Default)]
pub struct MergeState {
    /// The objects a merged permanent became as it left the battlefield (CR 731.3), by the
    /// first of them (the one `Game::current` follows).
    pub left_together: BTreeMap<ObjectId, Vec<ObjectId>>,
    /// A merged or melded commander is being put into the command zone instead of into
    /// this zone: its components that aren't commanders go there instead (CR 903.9c).
    pub commander_split: Option<(Zone, LibraryPosition)>,
}

/// `Event::Custom` name: a spell merged with a creature as a resolving mutating creature
/// spell (CR 702.140d). `obj` is the mutated permanent.
pub const MUTATES: &str = "mutates";
/// `TriggerCond::Custom` name of "Whenever this creature mutates".
pub const MUTATES_SELF: &str = "mutates:self";
/// `Effect::Custom` name prefix of "exile them, then meld them into [result]"; the
/// result's name follows (empty: the source's meld result).
pub const MELD_EFFECT: &str = "meld into:";
/// `Condition::Custom` name: "you both own and control [this] and its meld partner".
pub const MELD_PAIR_CONDITION: &str = "own and control meld pair";
/// `Effect::Custom`: "If ~ and a creature named [partner] are attacking, and you both own
/// and control them, exile them, then meld them into [result]." (Mishra, Claimed by Gix);
/// with [`MELD_ENTERS_ATTACKING`] after it, "It enters tapped and attacking."
pub const MELD_ATTACKING_PAIR: &str = "meld attacking pair";
/// Suffix of [`MELD_ATTACKING_PAIR`]: the melded permanent enters tapped and attacking.
pub const MELD_ENTERS_ATTACKING: &str = ":enters tapped and attacking";

/// The cards and tokens that represent `id`, topmost first. A melded component counts as
/// its two cards. Empty for an object represented by a single card or token.
pub fn physical_components(g: &Game, id: ObjectId) -> Vec<ObjectId> {
    let mut out = Vec::new();
    for c in &g.obj(id).merged_with {
        if g.obj(*c).merged_with.is_empty() {
            out.push(*c);
        } else {
            out.extend(physical_components(g, *c));
        }
    }
    out
}

/// Whether `id` is a merged permanent (represented by more than one card or token).
pub fn is_merged(g: &Game, id: ObjectId) -> bool {
    physical_components(g, id).len() > 1
}

/// A new component representing the card or token `obj` is (outside every zone). A
/// melded permanent becoming a component keeps its own components.
fn new_component(g: &mut Game, obj: ObjectId) -> ObjectId {
    let o = g.obj(obj).clone();
    let id = match (&o.card, o.kind) {
        (Some(card), ObjKind::Card) => g.create_card_object(card.clone(), o.owner, Zone::Nowhere),
        // Tokens, and copies of permanent spells (which become tokens, CR 608.3f).
        (_, ObjKind::Token) => g.create_token_object(o.base.clone(), o.owner),
        _ => g.create_token_object(o.copiable.clone(), o.owner),
    };
    let c = &mut g.objects[id.0 as usize];
    c.face_down = o.face_down;
    // What made it face down, which its characteristics go by (CR 708.2).
    if o.face_down {
        c.choices.text = o.choices.text.clone();
    }
    // CR 903.3: the commander designation is an attribute of the card; a choice made
    // for it before the game follows it (CR 607.2p).
    c.is_commander = o.is_commander;
    // A prototyped card stays one (CR 719.3b), above or under the others.
    if crate::kw::prototype::is_prototyped(&o) {
        c.cast = o.cast.clone();
    }
    if let Some(ch) = o.linked_choices.get(&crate::ability::PREGAME_LINK) {
        c.linked_choices
            .insert(crate::ability::PREGAME_LINK, ch.clone());
    }
    // A double-faced token (CR 707.8a) is a double-faced component (CR 731.2i, 731.2j).
    if o.kind == ObjKind::Token && double_faced_card(&o).is_some() {
        c.card = o.card.clone();
    }
    // A double-faced component keeps the face it has up; a flipped one stays flipped.
    if matches!(o.face, FaceState::Back | FaceState::Flipped) && c.card.is_some() {
        c.face = o.face;
    }
    if o.face == FaceState::Melded {
        c.face = FaceState::Melded;
        c.base = o.base.clone();
        c.merged_with = o.merged_with.clone();
    }
    id
}

/// The faces of a double-faced card or token (CR 712.1, 707.8a). A melded permanent isn't
/// one.
fn double_faced_card(o: &GameObject) -> Option<&Arc<CardDef>> {
    o.card.as_ref().filter(|card| {
        matches!(o.kind, ObjKind::Card | ObjKind::Token)
            && o.face != FaceState::Melded
            && card.layout.is_double_faced()
            && card.faces.len() > 1
    })
}

/// The same of a component that has one of the two faces up: a face-down one has neither, and
/// can't transform (CR 712.12a).
fn with_a_face_up(o: &GameObject) -> Option<&Arc<CardDef>> {
    double_faced_card(o).filter(|_| !o.face_down)
}

/// The characteristics a component contributes (its printed ones, CR 731.2a): those of
/// the face it has up — a double-faced component turned to its other face (CR 731.2i).
fn component_chars(g: &Game, c: ObjectId) -> Characteristics {
    let o = g.obj(c);
    let faces = match &o.card {
        Some(card) if o.kind == ObjKind::Card && o.face != FaceState::Melded => Some(card),
        _ => double_faced_card(o),
    };
    match faces {
        Some(card) => {
            let face = match o.face {
                FaceState::Back | FaceState::Flipped => o.face,
                _ => FaceState::Front,
            };
            card.characteristics(face)
        }
        _ => o.base.clone(),
    }
}

/// Whether the component `c` of the permanent `id` is face down under a face-up one: nothing
/// of it shows, so the permanent, which is face up (CR 731.2e), has none of its abilities
/// (register `a-face-down-component-gives-a-face-up-permanent-no-abilities`). Turned face down
/// and up again, the permanent has them: each component is turned with it (CR 731.2f).
fn is_covered(g: &Game, id: ObjectId, c: ObjectId) -> bool {
    let top = g.obj(id).merged_with.first();
    g.obj(c).face_down && top.is_some_and(|t| !g.obj(*t).face_down)
}

/// What the component `c` contributes to the merged permanent `id` in layer 1a: its own
/// characteristics (those of its prototype if it was cast prototyped, CR 719.3b), with only the
/// abilities it has face down if it's face down under a face-up component.
fn contribution(g: &Game, id: ObjectId, c: ObjectId) -> Characteristics {
    let mut chars = component_chars(g, c);
    let o = g.obj(c);
    chars.printed = o.card.clone().map(crate::card::PrintedCard);
    crate::kw::prototype::component_characteristics(o, &mut chars);
    if is_covered(g, id, c) {
        cover(g, c, &mut chars);
    }
    chars
}

/// Takes away all abilities the face-down component `c` would give the permanent, those of the
/// other side of a flip card too ([`crate::flip::abilities_under`]), but for those it has face
/// down.
fn cover(g: &Game, c: ObjectId, chars: &mut Characteristics) {
    chars.abilities = abilities_face_down(g, c);
    chars.printed = None;
    chars.room_beneath = None;
}

/// The abilities the component `c` has face down: those listed by what made it face down (CR
/// 708.2), which is ward {2} for a card cast with disguise or cloaked (CR 702.168a, 701.58a;
/// register `a-disguised-or-cloaked-component-gives-ward`) and nothing otherwise.
fn abilities_face_down(g: &Game, c: ObjectId) -> Vec<Ability> {
    let kind = g.obj(c).choices.text.as_deref().unwrap_or("");
    crate::facedown::kind_characteristics(kind).abilities
}

/// One merge as layer 1a applies it: "a copiable effect whose timestamp is the time the objects
/// merged" (CR 731.2a, 613.2a).
pub(crate) struct Merge {
    pub at: Timestamp,
    permanent: ObjectId,
    pub component: ObjectId,
    /// It was put on top of the permanent, not under it.
    on_top: bool,
}

/// The merges of the permanents in `live`, for layer 1a, where each of those permanents starts
/// as the component it was before anything merged with it. A copy effect that applied to it by
/// then changes what the merge adds to ("If a creature that's a copy of another creature
/// mutates, the characteristics it gains from mutating apply after applying the copy effect.",
/// Ikoria release notes, 2020-04-10); a later one replaces what the merges had made of it.
pub(crate) fn merges(g: &mut Game, live: &[ObjectId]) -> Vec<Merge> {
    let mut out = Vec::new();
    for id in live {
        let comps = &g.obj(*id).merged_with;
        // (All of a melded permanent's own cards are what it was.)
        let when = |c: &ObjectId| g.obj(*c).merged_at;
        let Some(own) = comps.iter().position(|c| when(c).is_none()) else {
            continue;
        };
        let merged = comps.iter().enumerate().filter_map(|(i, c)| {
            Some(Merge {
                at: when(c)?,
                permanent: *id,
                component: *c,
                on_top: i < own,
            })
        });
        let before = out.len();
        out.extend(merged);
        if out.len() > before {
            let start = contribution(g, *id, comps[own]);
            g.objects[id.0 as usize].chars = start;
        }
    }
    out
}

/// Applies one of the [`merges`] to the permanent's characteristics as they are by then (CR
/// 731.2a, 702.140e): on top, those of the component with all abilities of what's under it;
/// under, the permanent's own with the component's abilities.
pub(crate) fn apply_merge(g: &mut Game, m: &Merge) {
    let added = contribution(g, m.permanent, m.component);
    let was = std::mem::take(&mut g.objects[m.permanent.0 as usize].chars);
    let (top, under) = if m.on_top { (added, was) } else { (was, added) };
    // (A Room under it gives the permanent its halves, `rooms.rs`.)
    let room = crate::rooms::room_in(&under).map(crate::card::PrintedCard);
    let under = crate::flip::abilities_under(under);
    let with_those_under = |mut c: Characteristics| {
        c.abilities.extend(under.iter().cloned());
        c.room_beneath = c.room_beneath.or_else(|| room.clone());
        c
    };
    let mut chars = with_those_under(top);
    // (A copy of the permanent has them whichever side of a flip card on top it uses, CR 707.3.)
    crate::flip::except_both_sides(&mut chars, with_those_under);
    g.objects[m.permanent.0 as usize].chars = chars;
}

/// A copy effect with the timestamp `at` has been applied to `id`. If what was on top of the
/// permanent then is face down under a face-up component now, that component isn't seen as the
/// copy either ([`is_covered`]).
pub(crate) fn cover_copy(g: &mut Game, id: ObjectId, at: Timestamp) {
    let there = |c: &&ObjectId| g.obj(**c).merged_at.is_none_or(|t| t <= at);
    let top = g.obj(id).merged_with.iter().find(there).copied();
    if let Some(c) = top.filter(|c| is_covered(g, id, *c)) {
        let mut chars = std::mem::take(&mut g.objects[id.0 as usize].chars);
        cover(g, c, &mut chars);
        g.objects[id.0 as usize].chars = chars;
    }
}

/// How many objects have merged with the permanent `id` (CR 731.2). A melded permanent's own
/// cards didn't.
pub fn times_merged(g: &Game, id: ObjectId) -> usize {
    let comps = &g.obj(id).merged_with;
    comps
        .iter()
        .filter(|c| g.obj(**c).merged_at.is_some())
        .count()
}

/// When something last merged with the permanent `id`.
pub fn last_merge(g: &Game, id: ObjectId) -> Option<Timestamp> {
    let comps = &g.obj(id).merged_with;
    comps.iter().filter_map(|c| g.obj(*c).merged_at).max()
}

/// The cards that represent a melded permanent, or the melded component on top of a merged
/// permanent, which is what gives that its characteristics (CR 731.2a).
pub fn melded_cards(g: &Game, id: ObjectId) -> &[ObjectId] {
    let comps = &g.obj(id).merged_with;
    match comps.first() {
        Some(top) if g.obj(*top).face == FaceState::Melded => &g.obj(*top).merged_with,
        _ => comps,
    }
}

/// CR 731.2a, 702.140e: a merged permanent has only the characteristics of its topmost
/// component, and the abilities of each of its components. It's a token only if the
/// topmost component is (CR 731.2d). (The permanent's `base`: what the components' printed
/// characteristics make of it, before any copy effect, see [`merges`].)
fn refresh(g: &mut Game, id: ObjectId) {
    let comps = g.obj(id).merged_with.clone();
    let Some(top) = comps.first().copied() else {
        return;
    };
    let mut base = component_chars(g, top);
    base.abilities = comps
        .iter()
        .flat_map(|c| {
            if is_covered(g, id, *c) {
                abilities_face_down(g, *c)
            } else {
                component_chars(g, *c).abilities
            }
        })
        .collect();
    let t = g.obj(top);
    let (card, kind, face, face_down) = (t.card.clone(), t.kind, t.face, t.face_down);
    let o = &mut g.objects[id.0 as usize];
    o.base = base;
    o.card = card;
    o.kind = kind;
    // A merged permanent isn't a double-faced permanent (CR 731.2i): its components'
    // faces are kept on the components.
    o.face = match (face, o.face) {
        (FaceState::Melded, _) => face,
        // A flipped merged permanent stays flipped (CR 731.2h).
        (_, FaceState::Flipped) => FaceState::Flipped,
        _ => FaceState::Front,
    };
    // CR 731.2e: face up or face down as its topmost component is. A face-down permanent
    // that becomes face up this way isn't "turned face up".
    o.face_down = face_down;
    g.dirty = true;
}

/// The faces that are up of the double-faced components of a merged permanent whose
/// characteristics `has` holds for.
pub fn faces_up(g: &Game, id: ObjectId, has: impl Fn(&Characteristics) -> bool) -> Vec<FaceState> {
    let up = |c: ObjectId| {
        with_a_face_up(g.obj(c))?;
        has(&component_chars(g, c)).then(|| match g.obj(c).face {
            FaceState::Back => FaceState::Back,
            _ => FaceState::Front,
        })
    };
    (physical_components(g, id).into_iter())
        .filter_map(up)
        .collect()
}

/// Whether `id` contains a component that's a double-faced card or token (CR 731.2j).
fn has_double_faced_component(g: &Game, id: ObjectId) -> bool {
    physical_components(g, id)
        .iter()
        .any(|c| double_faced_card(g.obj(*c)).is_some())
}

/// `Effect::Custom` name: "flip [this permanent]" (CR 710).
pub const FLIP: &str = "flip this permanent";

/// Whether the component or object `c` is represented by a flip card (CR 710.1).
fn is_flip_card(g: &Game, c: ObjectId) -> bool {
    let o = g.obj(c);
    o.kind == ObjKind::Card
        && o.card
            .as_ref()
            .is_some_and(|card| card.layout == crate::card::Layout::Flip && card.faces.len() > 1)
}

/// The flip cards that represent the merged permanent `id`, if they can be flipped now (CR 731.2h).
fn flipping_components(g: &Game, id: ObjectId) -> Vec<ObjectId> {
    let o = g.obj(id);
    let there = g.is_live(id) && o.zone == Zone::Battlefield && !o.phased_out;
    if !is_merged(g, id) || !there || o.face_down || o.face == FaceState::Flipped {
        return vec![];
    }
    let components = physical_components(g, id);
    (components.into_iter())
        .filter(|c| is_flip_card(g, *c))
        .collect()
}

/// Whether the merged permanent `id` has a flip card that can be flipped now (CR 731.2h).
pub(crate) fn has_flipping_component(g: &Game, id: ObjectId) -> bool {
    !flipping_components(g, id).is_empty()
}

/// Flips the merged permanent `id`: it uses the alternative characteristics of each of its flip
/// cards from now on (CR 710.4, 731.2h). Returns true if it flipped.
pub fn flip(g: &mut Game, id: ObjectId) -> bool {
    let components = flipping_components(g, id);
    if components.is_empty() {
        return false;
    }
    for c in components {
        g.objects[c.0 as usize].face = FaceState::Flipped;
    }
    refresh(g, id);
    g.objects[id.0 as usize].face = FaceState::Flipped;
    true
}

/// Whether `id` contains a component represented by a meld card (CR 713.1).
fn has_meld_component(g: &Game, id: ObjectId) -> bool {
    physical_components(g, id).iter().any(|c| {
        let o = g.obj(*c);
        o.kind == ObjKind::Card
            && o.card
                .as_ref()
                .is_some_and(|card| card.layout == crate::card::Layout::Meld)
    })
}

/// CR 731.2j: a face-up merged permanent that contains a double-faced component can't be
/// turned face down. CR 713.7: nor can one with a meld card among its components, wherever
/// that card is in the pile: the meld card is on the battlefield as part of the permanent
/// (register `meld-component-of-a-merged-permanent-is-on-the-battlefield`).
pub fn cant_turn_face_down(g: &Game, id: ObjectId) -> bool {
    is_merged(g, id)
        && !g.obj(id).face_down
        && (has_double_faced_component(g, id) || has_meld_component(g, id))
}

/// CR 731.2g: a face-down merged permanent that contains an instant or sorcery card can't
/// be turned face up.
pub fn cant_turn_face_up(g: &Game, id: ObjectId) -> bool {
    is_merged(g, id)
        && physical_components(g, id).iter().any(|c| {
            let o = g.obj(*c);
            o.kind == ObjKind::Card
                && o.card.as_ref().is_some_and(|card| {
                    let f = card.characteristics(FaceState::Front);
                    f.is(crate::types::CardType::Instant) || f.is(crate::types::CardType::Sorcery)
                })
        })
}

/// CR 731.2f: a merged permanent turned face down has each of its face-up components
/// turned face down; turned face up, each face-down component turned face up. Either way
/// nothing lists characteristics for the components turned (CR 708.2a).
pub fn turned_face(g: &mut Game, id: ObjectId, face_down: bool) {
    if !is_merged(g, id) {
        return;
    }
    for c in physical_components(g, id) {
        let c = &mut g.objects[c.0 as usize];
        if c.face_down != face_down {
            c.face_down = face_down;
            c.choices.text = None;
        }
    }
    refresh(g, id);
}

/// The double-faced components of a merged permanent that transforming or converting it turns to
/// their other face, with that face (CR 731.2i): not one that's face down (CR 712.12a), nor one
/// whose other face is an instant or a sorcery (CR 701.27e). What says that the permanent can't
/// transform is asked by [`crate::transform_rules::can_transform_by`].
pub fn transforming_components(g: &Game, id: ObjectId) -> Vec<(ObjectId, FaceState)> {
    let other = |c: ObjectId| {
        let co = g.obj(c);
        let card = with_a_face_up(co)?;
        let (new_face, idx) = match co.face {
            FaceState::Back => (FaceState::Front, 0),
            _ => (FaceState::Back, 1),
        };
        let types = &card.faces[idx].chars.card_types;
        let spell = types.contains(CardType::Instant) || types.contains(CardType::Sorcery);
        (!spell).then_some((c, new_face))
    };
    (physical_components(g, id).into_iter())
        .filter_map(other)
        .collect()
}

/// CR 731.2i: transforming (or converting) a merged permanent turns each of its
/// double-faced components that can transform to its other face. Returns true if any
/// did.
pub fn transform_merged(g: &mut Game, id: ObjectId) -> bool {
    let turning = transforming_components(g, id);
    if turning.is_empty() {
        return false;
    }
    for (c, face) in turning {
        g.objects[c.0 as usize].face = face;
    }
    refresh(g, id);
    // (Only a double-faced permanent receives a new timestamp as it transforms, CR 613.7g.)
    let when = g.new_timestamp();
    crate::transform_rules::record(g, id, when);
    g.emit(Event::Transformed { obj: id });
    true
}

/// The objects in `objs`, each followed by the other objects the merged permanent it came
/// from became as it left the battlefield, if they're still where they were put then: an effect
/// that can find the new object a merged permanent became finds all of them (CR 731.3c). That
/// may be another zone (cards that Leyline of the Void exiled of a token, CR 731.3e; the zone
/// the owner of a commander component didn't put it into, CR 903.9c), or the first of them a
/// token that has ceased to exist (Luminous Broodmoth's ruling). Of objects that have moved on
/// together (Hofri Ghostforge exiles both cards of a melded permanent from the graveyard),
/// those that went where `o` went.
pub fn with_components(g: &Game, objs: Vec<ObjectId>) -> Vec<ObjectId> {
    let mut out = Vec::with_capacity(objs.len());
    for o in objs {
        if !out.contains(&o) {
            out.push(o);
        }
        if let Some(sibs) = g.merges.left_together.get(&o) {
            let zone = g.obj(o).zone;
            let live = g.is_live(o);
            let now = g.obj(g.current(o)).zone;
            for s in sibs {
                let moved_on_together =
                    !live && g.obj(*s).zone == zone && g.obj(g.current(*s)).zone == now;
                if !out.contains(s) && (g.is_live(*s) || moved_on_together) {
                    out.push(*s);
                }
            }
        }
    }
    out
}

/// Carries out "If [`cond`], [`then`]. Otherwise, [`otherwise`]" when `cond` asks what the new
/// object is that a melded or merged permanent became as it left the battlefield ("If it's a
/// Spirit, put a +1/+1 counter on it"): an effect that finds that object finds each of its
/// cards and does the same for each (CR 713.8c, 731.3c), so it's asked of each, and "it" then
/// means those it's true of. What isn't done with "it" ("draw a card") is done once. (Register
/// `an-if-about-the-cards-of-one-permanent-is-asked-of-each`,
/// `one-card-drawn-though-both-cards-of-the-permanent-qualify`.)
/// Returns false, having done nothing, if `cond` isn't about several such cards.
pub(crate) fn if_for_each(
    g: &mut Game,
    cond: &Condition,
    then: &Effect,
    otherwise: &Effect,
    ctx: &mut Ctx,
) -> bool {
    if g.merges.left_together.is_empty() {
        return false;
    }
    let Some(it) = asked_about(cond) else {
        return false;
    };
    let cards = g.eval_sel_objects(it, ctx);
    let whole = |o: &ObjectId| was_part_of(g, *o, ctx);
    if cards.len() < 2
        || whole(&cards[0]).is_none()
        || cards.iter().any(|o| whole(o) != whole(&cards[0]))
    {
        return false;
    }
    let outer = ctx.left_out.clone();
    let but = |some: &[ObjectId]| -> Vec<ObjectId> {
        let others = cards.iter().filter(|o| !some.contains(o));
        outer.iter().chain(others).copied().collect()
    };
    let mut true_of = Vec::new();
    for card in &cards {
        ctx.left_out = but(&[*card]);
        if g.if_holds(cond, then, ctx) {
            true_of.push(*card);
        }
    }
    if true_of.is_empty() {
        ctx.left_out = outer;
        // (An instruction whose condition didn't hold wasn't done.)
        if matches!(otherwise, Effect::Noop) {
            ctx.prev_happened = false;
        }
        g.exec(otherwise, ctx);
        return true;
    }
    let before = ctx.vars.clone();
    ctx.left_out = but(&true_of);
    g.exec(then, ctx);
    let others: Vec<ObjectId> = but(&true_of)[outer.len()..].to_vec();
    if !others.is_empty() {
        // Each card's part starts with the same "it".
        let after_then = std::mem::replace(&mut ctx.vars, before);
        ctx.left_out = but(&others);
        // What's done otherwise with the card is done with the others. (Anything else isn't
        // done then: it was true of the object that was found.)
        if acts_on(otherwise, it) {
            g.exec(otherwise, ctx);
        }
        // What follows is about what each part made of its cards.
        let among = |es: &[ObjectId], e: &Entity| e.object().is_some_and(|o| es.contains(&o));
        for (v, mut es) in after_then {
            let now = ctx.vars.entry(v).or_default();
            if es != *now {
                es.retain(|e| !among(&others, e));
                now.retain(|e| !among(&true_of, e) && !es.contains(e));
                es.append(now);
                *now = es;
            }
        }
    }
    ctx.left_out = outer;
    true
}

/// What `cond` asks about, if it's what an instruction or the trigger event found ("it").
fn asked_about(cond: &Condition) -> Option<&Sel> {
    match cond {
        Condition::SelMatches(it @ (Sel::Var(_) | Sel::TriggerObject), _) => Some(it),
        Condition::Not(c) => asked_about(c),
        Condition::And(v) | Condition::Or(v) => v.iter().find_map(asked_about),
        _ => None,
    }
}

/// Whether `e` does something with `it`, what [`asked_about`] found.
fn acts_on(e: &Effect, it: &Sel) -> bool {
    let e = format!("{e:?}");
    let mut names = vec![format!("{it:?}")];
    if matches!(it, Sel::TriggerObject) {
        // ("Return that card": what the permanent became.)
        names.push(format!("{:?}", Sel::TriggerLki));
    }
    names.iter().any(|n| e.contains(n.as_str()))
}

/// The melded or merged permanent `o` is a card or token of: `o` is what that became as the
/// permanent left the battlefield, or what the resolving spell or ability then made of it
/// ("Exile target creature you control, then return that card to the battlefield").
fn was_part_of(g: &Game, mut o: ObjectId, ctx: &Ctx) -> Option<ObjectId> {
    loop {
        let before = g.obj(o).prev?;
        if g.obj(before).zone == Zone::Battlefield {
            return is_merged(g, before).then_some(before);
        }
        // (Found there only if that was a public zone, CR 400.7.)
        let moved_now = ctx.stack_obj.is_some_and(|s| o > s);
        if !moved_now || !g.obj(before).zone.is_public() {
            return None;
        }
        o = before;
    }
}

/// Whether "it" means `e`, one of the objects it could be: not one left out meanwhile
/// ([`if_for_each`]).
pub(crate) fn is_meant(e: &Entity, ctx: &Ctx) -> bool {
    ctx.left_out.is_empty() || e.object().is_none_or(|o| !ctx.left_out.contains(&o))
}

/// What each of `es` was before (`Sel::Before`), each object once: the cards a melded or
/// merged permanent became were one permanent, one object that moved (CR 713.8e, 731.3).
pub fn once_each(g: &Game, mut es: Vec<Entity>) -> Vec<Entity> {
    if !g.merges.left_together.is_empty() {
        let mut seen = std::collections::BTreeSet::new();
        es.retain(|e| e.object().is_none_or(|o| seen.insert(o)));
    }
    es
}

/// How many of what it moved an effect that asks for a number counts, given what `sel`
/// found (CR 713.8e, 731.3): a melded or merged permanent is one object that moved ("for
/// each creature destroyed this way"), but as many cards as represented it ("for each card
/// returned to your hand this way"). The cards themselves are as many objects in the zone the
/// permanent went to ("reveal any number of green cards in your hand").
pub fn count_moved(g: &Game, sel: &Sel, found: &[Entity], ctx: &Ctx) -> usize {
    if g.merges.left_together.is_empty() {
        return found.len();
    }
    if let Sel::Matching(of, f) = sel {
        let f = match f {
            Filter::And(v) => v.clone(),
            f => vec![f.clone()],
        };
        let (cards, rest): (Vec<Filter>, Vec<Filter>) =
            f.into_iter().partition(|x| matches!(x, Filter::Card));
        if !cards.is_empty() {
            // (What it was before: the card is one of those the permanent became.)
            let Sel::Before(moved) = &**of else {
                return found.len();
            };
            let rest = Filter::And(rest);
            return g
                .eval_sel_objects(moved, ctx)
                .into_iter()
                .filter(|o| g.obj(*o).is_card())
                .filter(|o| g.matches(g.obj(*o).prev.unwrap_or(*o), &rest, ctx))
                .count();
        }
    }
    // The permanent it was, if the effect moved it as one of those that represented it.
    let as_one = ctx.vars.get(&MOVED_AS_ONE).map_or(&[][..], Vec::as_slice);
    let whole = |e: &Entity| {
        let moved = e.object().filter(|_| as_one.contains(e));
        moved.and_then(|o| g.obj(o).prev)
    };
    let mut seen = std::collections::BTreeSet::new();
    found
        .iter()
        .filter(|e| whole(e).is_none_or(|p| seen.insert(p)))
        .count()
}

/// CR 731.2: merges `obj` with the permanent `target`, putting it on top of or under it.
/// The permanent stays the same object (CR 731.2c) and isn't considered to have entered
/// the battlefield (CR 731.2b). Stickers on `obj` are on the merged permanent (CR 123.5b).
pub fn merge(g: &mut Game, obj: ObjectId, target: ObjectId, on_top: bool) {
    let comp = new_component(g, obj);
    if times_merged(g, target) == 0 {
        // (A melded permanent's cards are one component.)
        let own = new_component(g, target);
        g.objects[target.0 as usize].merged_with = vec![own];
    }
    let at = g.new_timestamp();
    g.objects[comp.0 as usize].merged_at = Some(at);
    // CR 731.2h: a flip card merged into a flipped permanent uses its alternative
    // characteristics.
    if g.obj(target).face == FaceState::Flipped && is_flip_card(g, comp) {
        g.objects[comp.0 as usize].face = FaceState::Flipped;
    }
    let list = &mut g.objects[target.0 as usize].merged_with;
    if on_top {
        list.insert(0, comp);
    } else {
        list.push(comp);
    }
    crate::stickers::merge_into(g, obj, target);
    refresh(g, target);
    // CR 903.3c: a merged permanent with a commander component is that player's
    // commander.
    mark_commander(g, target);
    g.recompute();
}

/// A merged or melded permanent is a commander if one of its components is (CR 903.3b,
/// 903.3c).
fn mark_commander(g: &mut Game, id: ObjectId) {
    let any = physical_components(g, id)
        .iter()
        .any(|c| g.obj(*c).is_commander);
    if any {
        g.objects[id.0 as usize].is_commander = true;
    }
}

/// Called as the object `new` is created for `old` (CR 400.7). A merged or melded
/// permanent leaving the battlefield becomes its first component (the others follow in
/// [`after_leaving`]); a melded permanent entering keeps its components.
pub fn incarnation(g: &mut Game, old: ObjectId, new: ObjectId) {
    let o = g.obj(old);
    if o.merged_with.is_empty() {
        return;
    }
    if o.zone == Zone::Battlefield {
        let Some(first) = physical_components(g, old).first().copied() else {
            return;
        };
        let f = g.obj(first).clone();
        let n = &mut g.objects[new.0 as usize];
        n.card = f.card.clone();
        n.kind = f.kind;
        n.owner = f.owner;
        // Each card keeps its own commander designation (CR 903.3).
        n.is_commander = f.is_commander;
        n.face = FaceState::Front;
        n.base = match &f.card {
            Some(card) if f.kind == ObjKind::Card => card.characteristics(FaceState::Front),
            _ => f.base.clone(),
        };
        n.chars = n.base.clone();
        n.copiable = n.base.clone();
    } else {
        let (comps, face) = (o.merged_with.clone(), o.face);
        let n = &mut g.objects[new.0 as usize];
        n.merged_with = comps;
        n.face = face;
    }
}

/// CR 731.3: after the merged or melded permanent `old` left the battlefield as `new`,
/// each of its other components is put into the same zone: a replacement effect applied
/// to the permanent applied to all of them (CR 731.3d). If the merged permanent is a
/// token, a replacement effect that applies only to cards moves its components that are
/// cards (CR 731.3e). Their owner arranges cards put into a graveyard or library
/// (CR 731.3a); the player who exiles it orders their timestamps (CR 731.3b). If the zone
/// is public and it had stickers, its owner chooses which of the objects it became keeps
/// them (CR 123.5c).
pub fn after_leaving(g: &mut Game, old: ObjectId, new: ObjectId, m: &MoveEv) {
    let phys = physical_components(g, old);
    if phys.len() < 2 {
        return;
    }
    let token_permanent = g.obj(old).kind == ObjKind::Token;
    let mut news = vec![new];
    // CR 903.9c: a merged or melded commander put into the command zone instead of into
    // its owner's hand or library: the other components go there.
    let split = g.merges.commander_split.take();
    // Shuffled into a library together, they're one shuffle of it (CR 701.24a, 731.3).
    let shuffled_into = |to: Zone, pos: LibraryPosition| match to {
        Zone::Library(p) if pos == LibraryPosition::Shuffled => Some(p),
        _ => None,
    };
    let mut shuffled: Vec<PlayerId> = shuffled_into(m.to, m.pos).into_iter().collect();
    for c in &phys[1..] {
        let owner = g.obj(*c).owner;
        let dest = match split {
            Some((z, _)) if !g.obj(*c).is_commander => z,
            _ => m.to,
        };
        let pos = match split {
            Some((_, p)) if !g.obj(*c).is_commander => p,
            _ => m.pos,
        };
        let to = match dest {
            Zone::Graveyard(_) => Zone::Graveyard(owner),
            Zone::Hand(_) => Zone::Hand(owner),
            Zone::Library(_) => Zone::Library(owner),
            z => z,
        };
        let library = shuffled_into(to, pos);
        let ev = MoveEv {
            obj: *c,
            to,
            pos,
            cause: m.cause,
            by: m.by,
            etb: EtbInfo {
                face_down: m.etb.face_down,
                exiled_with: m.etb.exiled_with,
                link: m.etb.link,
                shuffled_by: m.etb.shuffled_by,
                shuffled_along: library.is_some_and(|p| shuffled.contains(&p)),
                // "Exile that card with an ice counter on it instead": each of them.
                counters: m.etb.counters.clone(),
                ..Default::default()
            },
            source: m.source,
        };
        let card = g.obj(*c).kind == ObjKind::Card;
        let moved = if token_permanent && card {
            // CR 731.3e: replacement effects that apply to cards (but not tokens) didn't
            // apply to the token permanent; they apply to its card components.
            g.move_object_ev(ev)
        } else {
            g.perform_move(ev, None)
        };
        if let Some(n) = moved {
            // One permanent left the battlefield (CR 713.8, 731.3): that's what each of them
            // was before ("a card that was put there from the battlefield this turn").
            g.objects[n.0 as usize].prev = Some(old);
            news.push(n);
            shuffled.extend(library);
        }
    }
    order_components(g, old, &news, m);
    if news.len() > 1 {
        g.merges.left_together.insert(new, news.clone());
    }
    if m.to.is_public() && crate::stickers::is_stickered(g, new) && news.len() > 1 {
        let owner = g.obj(old).owner;
        let options = news.iter().map(|n| g.describe(*n)).collect();
        let pick = g.ask_option(owner, Some(new), "Which card keeps the stickers?", options);
        if let Some(to) = news.get(pick).copied().filter(|to| *to != new) {
            crate::stickers::transfer(g, new, to);
        }
    }
}

/// The objects an effect that finds `id` finds: if `id` is the new object a melded or
/// merged permanent became as it left the battlefield (or that permanent itself, found
/// through its last known information), each of the objects its cards and tokens became
/// that are still where they were put (CR 713.8c, 731.3c, [`with_components`]); otherwise
/// just `id`.
pub fn found_objects(g: &Game, id: ObjectId) -> Vec<ObjectId> {
    if g.merges.left_together.contains_key(&id) {
        return with_components(g, vec![id]);
    }
    let mut out = vec![id];
    if let Some(n) = g
        .obj(id)
        .next
        .filter(|n| g.merges.left_together.contains_key(n))
    {
        for o in with_components(g, vec![n]) {
            if o != n && !out.contains(&o) {
                out.push(o);
            }
        }
    }
    out
}

/// The objects a triggered ability finds as `o`, the new object of its trigger event: each of the
/// cards a melded or merged permanent became as it left the battlefield ([`found_objects`]). But
/// an ability that saw that card itself in the zone it was put into isn't about the permanent: a
/// card "put into a graveyard from anywhere" (never a leaves-the-battlefield ability, CR 603.6c)
/// is that card alone, whether it's the one the ability is on ("When ~ is put into a graveyard
/// from anywhere, shuffle it into its owner's library", CR 201.5) or another ("Whenever a creature
/// card is put into an opponent's graveyard from anywhere, ... put it onto the battlefield").
pub fn found_by_trigger(g: &Game, o: ObjectId, ctx: &Ctx) -> Vec<ObjectId> {
    let event = ctx.event.as_ref();
    if event.is_some_and(|e| e.seen_in_new_zone.contains(&o)) {
        return vec![o];
    }
    found_objects(g, o)
}

/// Whether `id` is one of the objects the melded or merged permanent `s` became as it left the
/// battlefield: an effect that finds what the permanent became finds each of them (CR 713.8c,
/// 731.3c), so none of them is "another card".
pub fn is_card_of(g: &Game, s: ObjectId, id: ObjectId) -> bool {
    let first = g.obj(s).next;
    let cards = first.and_then(|n| g.merges.left_together.get(&n));
    cards.is_some_and(|v| v.contains(&id))
}

/// The cards that melded and merged permanents moved by the spell or ability became
/// ([`found_moved`]).
pub(crate) const MOVED_AS_ONE: Var = vars::USER + 43_504;

/// [`found_all`] for the objects an instruction moved ("it", "those cards" for the ones after
/// it), noting for [`count_moved`] which of them were one permanent. What a spell or ability
/// stores is just that when it's read: a card it finds in a zone afterwards ("choose a creature
/// card in that player's graveyard", "look at the top card of your library") is that card
/// alone, even if it left the battlefield as part of a melded or merged permanent, because only
/// an effect that finds what the permanent became finds all of its cards (CR 713.8c, 731.3c).
pub fn found_moved(g: &Game, moved: Vec<ObjectId>, ctx: &mut Ctx) -> Vec<ObjectId> {
    let found = found_all(g, moved.clone());
    if found.len() > moved.len() {
        let one = moved.iter().map(|o| found_objects(g, *o));
        let one = one.filter(|cards| cards.len() > 1).flatten();
        let one: Vec<Entity> = one.map(Entity::Object).collect();
        ctx.vars.entry(MOVED_AS_ONE).or_default().extend(one);
    }
    found
}

/// Whether `f` is about the objects of the events a "one or more" ability triggered on ("one of
/// them", "a creature card from among them").
fn among_trigger_objects(f: &Filter) -> bool {
    match f {
        Filter::In(s) => matches!(**s, Sel::TriggerObjects),
        Filter::And(v) => v.iter().any(among_trigger_objects),
        _ => false,
    }
}

/// `ctx` for a choice of a card among the objects that made the ability trigger ("whenever one
/// or more creatures you control ... are put into exile, you may choose a creature card from
/// among them"), if a melded or merged permanent is one of them: each of its cards is among
/// them (CR 713.8c, 731.3c).
pub fn choosing_event_cards(g: &Game, f: &Filter, ctx: &Ctx) -> Option<Ctx> {
    let event = ctx.event.as_ref()?;
    let one_became_several = |o: &ObjectId| g.merges.left_together.contains_key(o);
    if !event.objects.iter().any(one_became_several)
        || !asks_for_cards(f)
        || !among_trigger_objects(f)
    {
        return None;
    }
    let mut cards = ctx.clone();
    if let Some(e) = cards.event.as_mut() {
        e.objects = found_all(g, std::mem::take(&mut e.objects));
    }
    Some(cards)
}

/// What a player chose with `f`. "Whenever one or more attacking creatures you control die, you
/// may return one of them to the battlefield": the creature chosen is each of the cards it
/// became if it was a melded or merged permanent (CR 713.8c, 731.3c), unlike a card chosen from
/// among them ([`choosing_event_cards`]).
pub fn found_chosen(g: &Game, f: &Filter, chosen: Vec<Entity>) -> Vec<Entity> {
    if g.merges.left_together.is_empty() || asks_for_cards(f) || !among_trigger_objects(f) {
        return chosen;
    }
    let cards = |e: Entity| match e {
        Entity::Object(o) if g.merges.left_together.contains_key(&o) => {
            let cards = with_components(g, vec![o]);
            cards.into_iter().map(Entity::Object).collect()
        }
        e => vec![e],
    };
    chosen.into_iter().flat_map(cards).collect()
}

/// [`found_objects`] for each of `ids`.
pub fn found_all(g: &Game, ids: Vec<ObjectId>) -> Vec<ObjectId> {
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        for o in found_objects(g, id) {
            if !out.contains(&o) {
                out.push(o);
            }
        }
    }
    out
}

/// What an effect finds of `moved`, the new objects of earlier events, that were put into `zone`:
/// those still there, and each of the cards a melded or merged permanent among them became (CR
/// 713.8c, 731.3c) that's still where it was put. That may be another zone, and the permanent a
/// token that has ceased to exist: Leyline of the Void exiles the cards under a token that dies
/// (CR 731.3e).
pub(crate) fn found_where_put(g: &Game, moved: Vec<ObjectId>, zone: ZoneKind) -> Vec<ObjectId> {
    let put_there = |o: &ObjectId| {
        let o = g.obj(*o);
        o.zone.kind().or(o.ceased_in) == Some(zone)
    };
    let moved = moved.into_iter().filter(put_there).collect();
    let mut found = found_all(g, moved);
    found.retain(|o| g.is_live(*o));
    found
}

/// CR 731.3a, 731.3b: the owner of a merged permanent put into their graveyard or library
/// arranges its cards in any order there; the player who exiles one determines the
/// relative timestamp order of its cards.
fn order_components(g: &mut Game, old: ObjectId, news: &[ObjectId], m: &MoveEv) {
    let zone = g.obj(news[0]).zone;
    let mut here: Vec<ObjectId> = news
        .iter()
        .copied()
        .filter(|n| g.is_live(*n) && g.obj(*n).zone == zone)
        .collect();
    // A token component ceases to exist there (CR 111.7): it takes no place among a
    // library's cards.
    if let Some(list) = g.zone_list_mut(zone) {
        here.retain(|n| list.contains(n));
    }
    if here.len() < 2 {
        return;
    }
    let names: Vec<String> = here
        .iter()
        .map(|n| {
            g.obj(*n)
                .card
                .as_ref()
                .map_or_else(|| g.describe(*n), |c| c.name.to_string())
        })
        .collect();
    match zone {
        Zone::Graveyard(p) | Zone::Library(p)
            if !matches!(
                m.pos,
                LibraryPosition::Shuffled | LibraryPosition::BottomRandom
            ) =>
        {
            let order = g.ask_order(
                p,
                "Arrange the cards of the merged permanent (in the order they're put there)",
                names,
            );
            let Some(list) = g.zone_list_mut(zone) else {
                return;
            };
            let mut slots: Vec<usize> = list
                .iter()
                .enumerate()
                .filter(|(_, x)| here.contains(x))
                .map(|(i, _)| i)
                .collect();
            slots.sort_unstable();
            for (k, slot) in slots.into_iter().enumerate() {
                list[slot] = here[order[k]];
            }
        }
        Zone::Exile => {
            // The player who exiled it: the one responsible for the move, or the
            // controller of the effect that exiled it.
            let who =
                m.by.or_else(|| m.etb.exiled_with.or(m.source).map(|s| g.obj(s).controller))
                    .unwrap_or_else(|| g.obj(old).controller);
            let order = g.ask_order(
                who,
                "Choose the timestamp order of the exiled cards (earliest first)",
                names,
            );
            let mut stamps: Vec<Timestamp> = here.iter().map(|n| g.obj(*n).timestamp).collect();
            stamps.sort_unstable();
            for (k, ts) in stamps.into_iter().enumerate() {
                g.objects[here[order[k]].0 as usize].timestamp = ts;
            }
        }
        _ => {}
    }
}

/// Merges a resolving mutating creature spell with its target (CR 702.140c): its
/// controller chooses whether it goes on top or under; the spell leaves the stack and
/// effects referring to it refer to the mutated permanent (CR 702.140f).
pub fn mutate(g: &mut Game, spell: ObjectId, target: ObjectId) {
    let controller = g.obj(spell).controller;
    let on_top = g.ask_option(
        controller,
        Some(spell),
        "Put the mutating spell on top of the creature or under it?",
        vec!["On top".into(), "Under".into()],
    ) == 0;
    merge(g, spell, target, on_top);
    g.remove_from_stack(spell);
    let s = &mut g.objects[spell.0 as usize];
    s.zone = Zone::Nowhere;
    s.next = Some(target);
    // CR 702.140f: effects that modified the mutating creature spell (from resolved spells
    // and abilities, CR 400.7a) modify the mutated permanent. (The exceptions a copy of a spell
    // was made with are part of its copiable values, so of the component it is now, not of the
    // whole permanent: CR 707.9b, 731.2a.)
    let is_copy = g.obj(spell).kind != ObjKind::Card;
    let of_component = |e: &ContinuousEffect| is_copy && e.layer1.is_some();
    for e in g.effects.iter_mut().filter(|e| !of_component(e)) {
        if let crate::game::Affected::Objects(v) = &mut e.affected {
            for x in v.iter_mut().filter(|x| **x == spell) {
                *x = target;
            }
        }
    }
    for e in g.rule_effects.iter_mut() {
        if let Some(v) = e.objects.as_mut() {
            for x in v.iter_mut().filter(|x| **x == spell) {
                *x = target;
            }
        }
    }
    g.dirty = true;
    g.log(|g| format!("{} mutates", g.describe(target)));
    g.emit(Event::Custom {
        name: SmolStr::new(MUTATES),
        player: Some(controller),
        obj: Some(target),
        amount: 0,
    });
    g.emit(Event::SpellResolved { spell });
}

/// "Whenever this creature mutates" (CR 702.140d).
pub fn custom_trigger(name: &str, src: ObjectId, ev: &Event) -> Option<Vec<EventInfo>> {
    if name != MUTATES_SELF {
        return None;
    }
    Some(match ev {
        Event::Custom {
            name: n,
            player,
            obj: Some(o),
            ..
        } if n == MUTATES && *o == src => vec![EventInfo {
            object: Some(src),
            player: *player,
            ..Default::default()
        }],
        _ => vec![],
    })
}

/// Whether the card named `name` is one of the two meld cards of `result`.
fn is_meld_part(result: &CardDef, name: &str) -> bool {
    result
        .related
        .iter()
        .any(|(k, n)| k == "meld_part" && n.eq_ignore_ascii_case(name))
}

fn card_name(g: &Game, id: ObjectId) -> Option<SmolStr> {
    g.obj(id).card.as_ref().map(|c| c.name.clone())
}

/// CR 701.42a: melds two cards of a meld pair: they're put onto the battlefield as one
/// permanent with their back faces up and combined, under `controller`'s control. Only
/// two cards of the same meld pair can be melded (CR 701.42b); otherwise they stay where
/// they are (CR 701.42c). Stickers on them are on the melded permanent, keeping their
/// relative timestamp order (CR 123.5a). Returns the melded permanent.
pub fn meld(
    g: &mut Game,
    a: ObjectId,
    b: ObjectId,
    result: Arc<CardDef>,
    controller: PlayerId,
) -> Option<ObjectId> {
    meld_entering(g, a, b, result, controller, false)
}

/// [`meld`]; `attacking`: the melded permanent enters tapped and attacking what its
/// controller chooses (CR 508.4).
fn meld_entering(
    g: &mut Game,
    a: ObjectId,
    b: ObjectId,
    result: Arc<CardDef>,
    controller: PlayerId,
    attacking: bool,
) -> Option<ObjectId> {
    let part = |g: &Game, x: ObjectId| {
        g.is_live(x)
            && g.obj(x).kind == ObjKind::Card
            && card_name(g, x).is_some_and(|n| is_meld_part(&result, &n))
    };
    if a == b
        || !part(g, a)
        || !part(g, b)
        || card_name(g, a) == card_name(g, b)
        || g.obj(a).owner != g.obj(b).owner
    {
        return None;
    }
    let owner = g.obj(a).owner;
    let ca = new_component(g, a);
    let cb = new_component(g, b);
    let m = g.create_card_object(result.clone(), owner, Zone::Nowhere);
    {
        let o = &mut g.objects[m.0 as usize];
        o.face = FaceState::Melded;
        o.base = result.characteristics(FaceState::Melded);
        o.merged_with = vec![ca, cb];
    }
    // CR 903.3b: melded with a commander, the melded permanent is that commander.
    mark_commander(g, m);
    crate::stickers::redirect(g, &[a, b], m);
    let attack = if attacking {
        crate::combat::choose_attack_target_for_new_attacker(g, controller)
    } else {
        None
    };
    let new = g.move_object_ev(MoveEv {
        obj: m,
        to: Zone::Battlefield,
        pos: LibraryPosition::Top,
        cause: MoveCause::Effect,
        by: Some(controller),
        etb: EtbInfo {
            controller: Some(controller),
            tapped: attacking,
            attacking: attack,
            ..Default::default()
        },
        source: None,
    })?;
    // The two cards are now the melded permanent.
    for x in [a, b] {
        let zone = g.obj(x).zone;
        if let Some(list) = g.zone_list_mut(zone) {
            list.retain(|y| *y != x);
        }
        let o = &mut g.objects[x.0 as usize];
        o.zone = Zone::Nowhere;
        o.next = Some(new);
    }
    g.dirty = true;
    Some(new)
}

/// The meld result of `src`, and the permanents on the battlefield that `p` both owns and
/// controls named as its meld partner, if `src` is also a permanent `p` owns and
/// controls. "If you both own and control [this] and a creature named [partner]" looks at
/// names (CR 201.2): a token or a copy with the partner's name counts, though it can't be
/// melded (CR 701.42b).
fn meld_pair(
    g: &Game,
    src: ObjectId,
    p: PlayerId,
    result_name: &str,
) -> Option<(Arc<CardDef>, Vec<ObjectId>)> {
    let owned_and_controlled =
        |x: ObjectId| g.is_live(x) && g.obj(x).owner == p && g.obj(x).controller == p;
    if !owned_and_controlled(src) || g.obj(src).zone != Zone::Battlefield {
        return None;
    }
    // The ability names its own source (CR 201.5); the other name is the partner's.
    let own = g.obj(src).chars.name.clone();
    let meld_result = |c: &CardDef| {
        c.related
            .iter()
            .find(|(k, _)| k == "meld_result")
            .and_then(|(_, n)| CardDb::global().get(n))
    };
    // A copy of a meld card (a Clone, a token) has the ability but not the card: its
    // result is the one of the meld card it's named after. It can't be melded (CR
    // 701.42b), but the instruction still exiles both (CR 701.42c).
    let result = g
        .obj(src)
        .card
        .as_deref()
        .and_then(meld_result)
        .or_else(|| CardDb::global().get(result_name))
        .or_else(|| CardDb::global().get(&own).and_then(|c| meld_result(&c)))?;
    if !is_meld_part(&result, &own) {
        return None;
    }
    let partner = result
        .related
        .iter()
        .find(|(k, n)| k == "meld_part" && !n.eq_ignore_ascii_case(&own))
        .map(|(_, n)| n.clone())?;
    let partners: Vec<ObjectId> = g
        .battlefield
        .iter()
        .copied()
        .filter(|x| {
            *x != src
                && owned_and_controlled(*x)
                && g.obj(*x).chars.name.eq_ignore_ascii_case(&partner)
        })
        .collect();
    (!partners.is_empty()).then_some((result, partners))
}

/// "If you both own and control [this] and [its meld partner], exile them, then meld
/// them into [result]" (CR 701.42a). With more than one permanent with the partner's
/// name, the player chooses which one to exile. Cards that can't be melded (a token, a
/// card that isn't of the pair) stay in exile (CR 701.42c).
pub fn meld_effect(g: &mut Game, result_name: &str, ctx: &Ctx) {
    let Some(src) = ctx.source else {
        return;
    };
    let p = ctx.controller;
    let Some((result, partners)) = meld_pair(g, src, p, result_name) else {
        return;
    };
    let partner = if partners.len() > 1 {
        g.ask_objects(
            p,
            Some(src),
            "Choose the permanent to meld",
            partners.clone(),
            1,
            1,
        )
        .first()
        .copied()
        .unwrap_or(partners[0])
    } else {
        partners[0]
    };
    let a = g.move_object(src, Zone::Exile, MoveCause::Effect, Some(p));
    let b = g.move_object(partner, Zone::Exile, MoveCause::Effect, Some(p));
    // "Exile them, then meld them": two instructions (CR 608.2c, 701.42a).
    g.sequential_step();
    if let (Some(a), Some(b)) = (a, b) {
        meld(g, a, b, result, p);
    }
}

/// [`MELD_ATTACKING_PAIR`]: if the source and a permanent named as its meld partner are
/// both attacking and their controller owns and controls both, they're exiled and melded
/// (CR 701.42a); the melded permanent may enter tapped and attacking.
fn meld_attacking_pair(g: &mut Game, enters_attacking: bool, ctx: &Ctx) {
    let Some(src) = ctx.source else {
        return;
    };
    let p = ctx.controller;
    if !g.is_attacking(src) {
        return;
    }
    let Some((result, partners)) = meld_pair(g, src, p, "") else {
        return;
    };
    let partners: Vec<ObjectId> = partners
        .into_iter()
        .filter(|x| g.is_attacking(*x))
        .collect();
    let partner = match partners.as_slice() {
        [] => return,
        [one] => *one,
        _ => g
            .ask_objects(
                p,
                Some(src),
                "Choose the permanent to meld",
                partners.clone(),
                1,
                1,
            )
            .first()
            .copied()
            .unwrap_or(partners[0]),
    };
    let a = g.move_object(src, Zone::Exile, MoveCause::Effect, Some(p));
    let b = g.move_object(partner, Zone::Exile, MoveCause::Effect, Some(p));
    // "Exile them, then meld them": two instructions (CR 608.2c, 701.42a).
    g.sequential_step();
    if let (Some(a), Some(b)) = (a, b) {
        meld_entering(g, a, b, result, p, enters_attacking);
    }
}

/// "you both own and control [this] and its meld partner".
pub fn custom_condition(g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
    (name == MELD_PAIR_CONDITION).then(|| {
        ctx.source
            .is_some_and(|s| meld_pair(g, s, ctx.controller, "").is_some())
    })
}

/// Custom effects for melding and flipping. Returns true if handled.
pub fn custom_effect(g: &mut Game, name: &str, ctx: &Ctx) -> bool {
    if name == FLIP {
        if let Some(src) = ctx.source {
            // CR 710, 731.2h.
            crate::flip::flip(g, src);
        }
        return true;
    }
    if let Some(rest) = name.strip_prefix(MELD_ATTACKING_PAIR) {
        meld_attacking_pair(g, rest == MELD_ENTERS_ATTACKING, ctx);
        return true;
    }
    match name.strip_prefix(MELD_EFFECT) {
        Some(result) => {
            meld_effect(g, result, ctx);
            true
        }
        None => false,
    }
}
