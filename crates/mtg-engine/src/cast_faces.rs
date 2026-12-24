//! Casting a card as one of its faces or halves with the keywords it would have as that
//! face. Whether a split card, an adventurer or omen card, or a modal double-faced card may
//! be cast as one of its faces is judged by that face's characteristics alone (CR 709.3a,
//! 712.8c, 716.3a, 721.3a), and "Continuous effects that would apply to that object once it
//! has those characteristics are also considered." (CR 601.3e). So an ability granted to
//! cards with those characteristics where the card is offers a way to cast it as that face:
//! with Lier, Disciple of the Drowned ("Each instant and sorcery card in your graveyard has
//! flashback"), Bonecrusher Giant in the graveyard can be cast as Stomp with flashback,
//! though the creature card itself has no flashback (Lier's ruling). The card is given the
//! face's characteristics on a copy of the game, all layers applied, and the keywords it
//! has there offer the ways to cast it as that face. A cost "equal to its mana cost" is
//! that face's ("If a split card gains flashback, you pay only the cost of the half you're
//! casting.").

use crate::ability::{AbilityKind, Modification, StaticEffect, ZoneKind};
use crate::casting::{castable_faces, CastOption};
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::object::*;
use crate::types::*;

/// Whether a static ability of a permanent could grant abilities to cards in `zone`, a zone
/// other than the battlefield: a continuous effect that adds keywords or abilities to
/// objects in that zone. A cheap test before the game is copied (an effect for cards in
/// graveyards doesn't make it copy the game for a card in a hand).
fn grants_in_zone(g: &Game, zone: ZoneKind) -> bool {
    let in_zone = format!("InZone({zone:?})");
    g.permanents().any(|o| {
        o.chars.abilities.iter().any(|a| match &a.kind {
            AbilityKind::Static(s) => match &s.effect {
                StaticEffect::Continuous { affected, mods } => {
                    mods.iter().any(|m| {
                        matches!(
                            m,
                            Modification::AddKeyword(_)
                                | Modification::AddKeywordOwnCost(..)
                                | Modification::AddAbility(_)
                        )
                    }) && format!("{affected:?}").contains(&in_zone)
                }
                _ => false,
            },
            _ => false,
        })
    })
}

/// Whether an effect may give `card`, outside the battlefield and the stack, abilities: a
/// permanent's static ability could, or it has a keyword now that isn't its own.
fn may_have_granted_keywords(g: &Game, card: ObjectId) -> bool {
    let o = g.obj(card);
    if o.face != FaceState::Front
        || o.face_down
        || matches!(o.zone, Zone::Stack | Zone::Battlefield)
    {
        return false;
    }
    o.zone.kind().is_some_and(|z| grants_in_zone(g, z))
        || o.chars
            .keywords()
            .any(|k| !o.base.keywords().any(|b| b.kind == k.kind))
}

/// `card` with the characteristics of `face` where it is, on a copy of the game, all layers
/// applied; `None` if no effect would give it a keyword it doesn't have printed.
fn as_face(g: &Game, card: ObjectId, face: FaceState) -> Option<Game> {
    if !may_have_granted_keywords(g, card) {
        return None;
    }
    let def = g.obj(card).card.clone()?;
    let mut h = g.clone();
    {
        let x = &mut h.objects[card.0 as usize];
        x.face = face;
        x.base = def.characteristics(face);
    }
    h.dirty = true;
    h.recompute();
    Some(h)
}

/// The keywords `card` has where it is with the characteristics of `face` (CR 601.3e).
fn keywords_as(g: &Game, h: Option<&Game>, card: ObjectId, face: FaceState) -> Vec<Keyword> {
    match h {
        Some(h) => h.obj(card).chars.keywords().cloned().collect(),
        None => g
            .face_characteristics(card, face)
            .keywords()
            .cloned()
            .collect(),
    }
}

/// The characteristics `card` has where it is with `face`'s (CR 601.3e), with the effects
/// that would give it keywords; `None` if it doesn't have that face.
pub fn characteristics_as(g: &Game, card: ObjectId, face: FaceState) -> Option<Characteristics> {
    match as_face(g, card, face) {
        Some(h) => Some(h.obj(card).chars.clone()),
        None => Some(g.face_characteristics(card, face)),
    }
}

/// The keyword of kind `k` that `card` has with the characteristics of `face` where it is:
/// the ability a spell cast as that face with it keeps on the stack (CR 400.7g: "If an
/// effect grants a nonland card an ability that allows it to be cast, that ability will
/// continue to apply to the new object that card became after it moved to the stack as a
/// result of being cast this way."), so Skimming Strike cast with Lier's flashback is
/// exiled as flashback says.
pub fn keyword_as(g: &Game, card: ObjectId, face: FaceState, k: KeywordKind) -> Option<Keyword> {
    let h = as_face(g, card, face);
    keywords_as(g, h.as_ref(), card, face)
        .into_iter()
        .find(|x| x.kind == k)
}

/// The ways the keywords of `card` offer to cast it as each face or half other than its
/// front that it could be cast as. `out` holds the ways the card's own keywords offer: of
/// those, none that would cast a split card as neither half (CR 709.3) stays.
pub fn extend_cast_options(g: &Game, p: PlayerId, card: ObjectId, out: &mut Vec<CastOption>) {
    let faces = castable_faces(g, card);
    if faces.len() == 1 && faces[0] == FaceState::Front {
        return;
    }
    out.retain(|o| {
        !matches!(o.face, FaceState::Front)
            || matches!(o.method, CastMethod::FaceDown(_))
            || faces.contains(&FaceState::Front)
    });
    let key = |o: &CastOption| format!("{o:?}");
    let mut seen: Vec<String> = out.iter().map(key).collect();
    for face in faces {
        if face == FaceState::Front {
            continue;
        }
        let h = as_face(g, card, face);
        let mut kws = keywords_as(g, h.as_ref(), card, face);
        // Keywords static abilities give spells with those characteristics as they're cast
        // (Henzie "Toolbox" Torre's ruling, 2022-04-29: "If the back face of a modal
        // double-faced card is a creature with mana value 4 or greater, you may cast it
        // using the blitz ability granted by Henzie.").
        let chars = g.face_characteristics(card, face);
        kws.extend(crate::next_spell::cast_grant_keywords_as(
            g, p, card, &chars,
        ));
        for mut o in crate::kw::keyword_cast_options(h.as_ref().unwrap_or(g), p, card, &kws) {
            if o.face == FaceState::Front && !matches!(o.method, CastMethod::FaceDown(_)) {
                o.face = face;
            }
            let k = key(&o);
            if o.face == face && !seen.contains(&k) {
                seen.push(k);
                out.push(o);
            }
        }
    }
}

/// `opt` for each face or half `card` could be cast as: a permission to cast "this card"
/// or "it" lets its player choose (CR 709.3, 712.8b, 716.3, 721.3).
pub fn for_each_face(g: &Game, card: ObjectId, opt: CastOption) -> Vec<CastOption> {
    castable_faces(g, card)
        .into_iter()
        .map(|face| CastOption {
            face,
            ..opt.clone()
        })
        .collect()
}

/// The mana cost of `card` cast as `face`, for a keyword's cost that's "equal to its mana
/// cost": that face's; an unpayable cost if it has none (CR 118.6).
pub fn mana_cost_as(g: &Game, card: ObjectId, face: FaceState) -> crate::mana::ManaCost {
    g.face_characteristics(card, face)
        .mana_cost
        .unwrap_or_else(crate::cost_rules::unpayable)
}
