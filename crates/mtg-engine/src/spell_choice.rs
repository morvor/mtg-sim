//! Choosing a card to cast "a spell with certain characteristics" during resolution
//! ("you may cast an instant or sorcery spell with mana value 2 or less from your
//! graveyard" — Sword of Once and Future). The characteristics considered are those of
//! the spell the card would become, not the card's (CR 601.3e): one half of a split card
//! (CR 709.3), an Adventure or Omen (CR 716.3, 721.3), either face of a modal
//! double-faced card. A card is a choice if any face or half it could be cast as has
//! them, and it's then cast as one of those.

use crate::ability::{Filter, Sel, TargetGroup, TotalStat, ZoneKind};
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::FaceState;
use crate::types::*;

/// The faces or halves `card` could be cast as whose characteristics as a spell match `f`
/// (CR 601.3e). For a card that can be cast only as itself, the card is checked; a land card
/// with an Adventure can be cast only as the Adventure, which is checked (CR 716.3a).
pub fn matching_faces(g: &Game, card: ObjectId, f: &Filter, ctx: &Ctx) -> Vec<FaceState> {
    // "Spells from your hand": the card isn't a spell yet, so the "is on the stack" part
    // of the filter doesn't apply.
    let f = &crate::casting::as_spell_filter(f);
    let faces = crate::casting::castable_faces(g, card);
    // CR 406.3b: a face-down card in exile has no characteristics; it's the spell it
    // would become that must have them.
    let only_itself = matches!(faces.as_slice(), [] | [FaceState::Front]);
    if only_itself && !g.obj(card).face_down {
        return if g.matches(card, f, ctx) {
            faces
        } else {
            vec![]
        };
    }
    let mut faces = faces;
    // CR 702.102a: a split card with fuse in its caster's hand may also be cast as both
    // halves, a spell with the combined characteristics (CR 702.102b).
    if let crate::object::Zone::Hand(p) = g.obj(card).zone {
        if crate::casting::fusable_from_hand(g, p, card) {
            faces.push(FaceState::Fused);
        }
    }
    faces
        .into_iter()
        .filter(|face| {
            let chars = g.face_characteristics(card, *face);
            crate::casting::matches_with_chars(g, card, &chars, f, ctx)
        })
        .collect()
}

/// The cards among which `what`, a choice among cards in a zone ("an instant or sorcery spell ...
/// from your graveyard"), lets its chooser choose what to cast now, with the faces each may be
/// cast as; none if the number to choose is 0. With `targets`, only those with a legal target now:
/// of the spells cast one after another, at least the first has to have one, or there's nothing to
/// offer. Returns None if `what` isn't such a choice.
pub(crate) fn castable_choices(
    g: &mut Game,
    what: &Sel,
    free: bool,
    targets: bool,
    ctx: &Ctx,
) -> Option<Vec<(ObjectId, Vec<FaceState>)>> {
    let Sel::Choose {
        chooser,
        filter,
        count,
        ..
    } = what
    else {
        return None;
    };
    let zones = choice_zones(filter);
    if zones.is_empty() {
        return None;
    }
    if g.eval_value(count, ctx) <= 0 {
        return Some(vec![]);
    }
    let p = g.eval_player(chooser, ctx).unwrap_or(ctx.controller);
    // CR 601.3: only the faces the player could begin to cast now are choices; the
    // spell's own timing restrictions ("Cast this spell only during combat") still apply
    // while the effect resolves (CR 608.2g), as do its costs (a mandatory additional cost
    // that can't be paid, Bankrupt in Blood with one creature). The targets of a card that's
    // chosen are judged as it's cast: a later spell may target one cast earlier (Twincast
    // after Lightning Strike).
    let cands: Vec<ObjectId> = zones
        .into_iter()
        .flat_map(|z| g.objects_in_zone_kind(z))
        .collect();
    let mut faces: Vec<(ObjectId, Vec<FaceState>)> = Vec::new();
    for o in cands {
        // CR 406.3b: a face-down card in exile is a choice only for a player allowed to
        // look at it (and then judged as the spell it would become).
        let ob = g.obj(o);
        if ob.face_down && ob.zone == crate::object::Zone::Exile && !crate::zones::may_look(g, p, o)
        {
            continue;
        }
        let mut f = matching_faces(g, o, filter, ctx);
        f.retain(|face| g.resolution_cast_allowed(p, o, &g.face_characteristics(o, *face)));
        let mut castable = Vec::new();
        for face in f {
            if crate::casting::could_cast_face_during_resolution(g, p, o, face, free, targets) {
                castable.push(face);
            }
        }
        if !castable.is_empty() {
            faces.push((o, castable));
        }
    }
    // "Any number of spells with total mana value 10 or less" (Primeval Spawn): no spell
    // with a greater mana value can be among them.
    if let Some(limit) = total_mana_value_limit(g, what, ctx) {
        for (card, f) in &mut faces {
            *f = faces_within_total(g, limit, 0, *card, std::mem::take(f), &[]);
        }
        faces.retain(|(_, f)| !f.is_empty());
    }
    // CR 724.4: a controlled player can't be made to choose cards from outside the game.
    let mut cands: Vec<ObjectId> = faces.iter().map(|(o, _)| *o).collect();
    crate::player_control::visible_choices(g, p, &mut cands);
    faces.retain(|(o, _)| cands.contains(o));
    Some(faces)
}

/// Resolves the selection of cards an effect lets a player cast: for a choice among cards
/// in a zone ("an instant or sorcery spell ... from your graveyard"), the chosen cards
/// with the faces they may be cast as. Any other selection is resolved as usual (its
/// cards may be cast as any face). Returns None if `what` isn't such a choice.
pub fn choose_cards_to_cast(
    g: &mut Game,
    what: &Sel,
    free: bool,
    ctx: &mut Ctx,
) -> Option<Vec<(ObjectId, Vec<FaceState>)>> {
    // "You may cast the exiled card ... if it's an instant spell": each of the cards in a
    // zone that would be such a spell (judged as the spell, also for a face-down card).
    if let Sel::All(filter) = what {
        let zone = filter.zone().filter(|z| *z != ZoneKind::Battlefield)?;
        return Some(
            g.objects_in_zone_kind(zone)
                .into_iter()
                .map(|o| (o, matching_faces(g, o, filter, ctx)))
                .filter(|(_, f)| !f.is_empty())
                .collect(),
        );
    }
    let mut faces = castable_choices(g, what, free, false, ctx)?;
    let Sel::Choose {
        chooser,
        count,
        up_to,
        store,
        ..
    } = what
    else {
        return None;
    };
    let p = g.eval_player(chooser, ctx).unwrap_or(ctx.controller);
    let n = g.eval_value(count, ctx).max(0) as u32;
    let cands: Vec<ObjectId> = faces.iter().map(|(o, _)| *o).collect();
    let min = if *up_to { 0 } else { n.min(cands.len() as u32) };
    let prompt = if cands.is_empty() || n == 0 {
        String::new()
    } else {
        crate::prompts::choose(g, p, what, ctx)
    };
    let picked = crate::zones::choose_objects(g, p, ctx.source, &prompt, cands, min, n);
    if let Some(v) = store {
        ctx.vars
            .insert(*v, picked.iter().map(|o| Entity::Object(*o)).collect());
    }
    // The spells are cast one after another in the order the player chose them (CR
    // 608.2g; interpretation casting.cast-order-as-chosen).
    faces.retain(|(o, _)| picked.contains(o));
    faces.sort_by_key(|(o, _)| picked.iter().position(|x| x == o));
    // "Any number of spells with total mana value 10 or less" (Primeval Spawn): the cards
    // chosen must fit within the total as the spells they'd be cast as, the cheapest of
    // each (CR 601.3e); those that don't, in choice order, aren't cast.
    if let Some(limit) = total_mana_value_limit(g, what, ctx) {
        let mut total = 0;
        faces.retain(|c| {
            let m = cheapest(g, c);
            (total + m <= limit).then(|| total += m).is_some()
        });
    }
    Some(faces)
}

/// The limit of a choice of "spells with total mana value N or less" (`what`), if it is
/// one.
pub fn total_mana_value_limit(g: &Game, what: &Sel, ctx: &Ctx) -> Option<i64> {
    let Sel::Choose { filter, .. } = what else {
        return None;
    };
    crate::relational::groups_of(filter)
        .iter()
        .find_map(|grp| match grp {
            TargetGroup::TotalAtMost(TotalStat::ManaValue, v) => Some(g.eval_value(v, ctx)),
            _ => None,
        })
}

/// The mana value of `card` cast as `face` (X is 0: these spells are cast without paying
/// their mana costs, CR 107.3b).
fn face_mana_value(g: &Game, card: ObjectId, face: FaceState) -> i64 {
    g.face_characteristics(card, face)
        .mana_cost
        .as_ref()
        .map_or(0, |m| m.mana_value_with_x(0) as i64)
}

/// The smallest mana value of the spells a card could be cast as.
fn cheapest(g: &Game, (card, faces): &(ObjectId, Vec<FaceState>)) -> i64 {
    faces
        .iter()
        .map(|f| face_mana_value(g, *card, *f))
        .min()
        .unwrap_or(0)
}

/// The faces `card` may be cast as within a total mana value `limit` of which `spent` is
/// used by the spells cast so far, leaving room for the cheapest spells of the cards
/// still to be cast (`later`): "you may cast the back face of a modal double-faced card
/// or either face of a split card as long as the spells you are casting together have a
/// total mana value of 10 or less" (Primeval Spawn rulings, CR 601.3e).
pub fn faces_within_total(
    g: &Game,
    limit: i64,
    spent: i64,
    card: ObjectId,
    faces: Vec<FaceState>,
    later: &[(ObjectId, Vec<FaceState>)],
) -> Vec<FaceState> {
    let rest: i64 = later.iter().map(|c| cheapest(g, c)).sum();
    faces
        .into_iter()
        .filter(|f| spent + face_mana_value(g, card, *f) + rest <= limit)
        .collect()
}

/// The zones (other than the battlefield) a choice of cards to cast is made from: one
/// zone, or several ("from your hand, from your graveyard, or from among cards you own in
/// exile"). Empty when the filter names none, or names the battlefield.
fn choice_zones(f: &Filter) -> Vec<ZoneKind> {
    fn zones(f: &Filter) -> Vec<ZoneKind> {
        match f {
            Filter::Or(v) => {
                let each: Vec<Vec<ZoneKind>> = v.iter().map(zones).collect();
                if each.iter().any(|z| z.is_empty()) {
                    return vec![];
                }
                let mut out: Vec<ZoneKind> = Vec::new();
                for z in each.into_iter().flatten() {
                    if !out.contains(&z) {
                        out.push(z);
                    }
                }
                out
            }
            Filter::And(v) => v
                .iter()
                .map(zones)
                .find(|z| !z.is_empty())
                .unwrap_or_default(),
            _ => f.zone().into_iter().collect(),
        }
    }
    let z = zones(f);
    if z.contains(&ZoneKind::Battlefield) {
        return vec![];
    }
    z
}
