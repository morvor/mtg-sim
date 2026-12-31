//! Double-faced cards: transforming (CR 701.27, 712).

use crate::ability::*;
use crate::events::Event;
use crate::game::Game;
use crate::object::*;
use crate::types::*;

/// Transforms a double-faced permanent (CR 701.27a). Returns true if it transformed.
/// It stays the same object, so effects that applied to it keep applying (CR 712.15).
pub fn transform(g: &mut Game, id: ObjectId) -> bool {
    transform_by(g, id, false)
}

/// Transforms a permanent due to its own daybound or nightbound ability (CR 702.145b,
/// 702.145e), the only way such a permanent can transform.
pub fn transform_by_day_night(g: &mut Game, id: ObjectId) -> bool {
    transform_by(g, id, true)
}

fn transform_by(g: &mut Game, id: ObjectId, day_night: bool) -> bool {
    // CR 731.2i: a merged permanent's double-faced components transform.
    if crate::merge::is_merged(g, id) {
        // (Not by anything else than its daybound or nightbound ability, CR 702.145b.)
        if !day_night && crate::kw::daybound::transforms_only_by_day_night(g, id) {
            return false;
        }
        return crate::merge::transform_merged(g, id);
    }
    // CR 701.27d, 701.27e, 713.1c, 712.12a: otherwise nothing happens.
    if !crate::transform_rules::can_transform_by(g, id, day_night) {
        return false;
    }
    let o = g.obj(id);
    let Some(card) = o.card.clone() else {
        return false;
    };
    let new_face = if o.face == FaceState::Back {
        FaceState::Front
    } else {
        FaceState::Back
    };
    let ts = g.new_timestamp();
    let ob = &mut g.objects[id.0 as usize];
    ob.face = new_face;
    ob.base = card.characteristics(new_face);
    ob.timestamp = ts; // CR 613.7g
    g.dirty = true;
    crate::transform_rules::record(g, id, ts);
    as_transforms(g, id);
    // CR 701.27b: a transform event, not turning face up or down.
    g.emit(Event::Transformed { obj: id });
    true
}

/// CR 701.27i: an "As [this permanent] transforms into [this face] ..." ability of the face
/// it transformed into is applied while it's transforming, not afterward: before anything
/// can see it transformed.
fn as_transforms(g: &mut Game, id: ObjectId) {
    g.recompute();
    let effects: Vec<(crate::eval::Ctx, Effect)> = g
        .obj(id)
        .chars
        .abilities
        .iter()
        .filter_map(|a| match &a.kind {
            AbilityKind::Static(s) => match &s.effect {
                StaticEffect::Replacement(ReplacementDef {
                    event: ReplacementEvent::Transforms,
                    action: ReplacementAction::AsEnters(e),
                    ..
                }) => {
                    let mut ctx = crate::eval::Ctx::for_object(g, id);
                    ctx.link = a.link;
                    // Applied: the structure log's exercised abilities.
                    crate::structure::record(a, &g.obj(id).chars.name, "static");
                    Some((ctx, (**e).clone()))
                }
                _ => None,
            },
            _ => None,
        })
        .collect();
    for (mut ctx, e) in effects {
        let before = g.effects.len();
        g.exec(&e, &mut ctx);
        crate::layers::as_enters_copiable(g, id, before);
    }
}
