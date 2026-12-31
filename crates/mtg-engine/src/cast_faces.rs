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
//!
//! So too for a prototype card cast as a prototyped spell, which isn't an alternative cost
//! and so combines with one (CR 719.3): only its prototype's power, toughness and mana cost
//! (and that cost's colors) count as it's cast (CR 719.3a). With Underworld Breach, a Blitz
//! Automaton in the graveyard can be cast as a prototyped spell for {2}{R} plus exiling three
//! other cards.

use crate::ability::{AbilityKind, Cost, Filter, Modification, StaticEffect, ZoneKind};
use crate::card::CardDef;
use crate::casting::{castable_faces, name_as, ways_to_cast, CastOption, NamedWay};
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::object::*;
use crate::types::*;
use std::sync::Arc;

/// The continuous effects of the static abilities that may give cards outside the
/// battlefield abilities: those of permanents, and of emblems and planes in the command
/// zone ("Instant and sorcery cards in your graveyard have retrace.").
fn continuous_effects(g: &Game) -> impl Iterator<Item = (&Filter, &[Modification])> + '_ {
    let command = g.command.iter().map(|id| g.obj(*id));
    let objects = g.permanents().chain(command);
    let abilities = objects.flat_map(|o| o.chars.abilities.iter().map(move |a| (o, a)));
    abilities.filter_map(|(o, a)| match &a.kind {
        AbilityKind::Static(s) if g.ability_functions(o, s.zone, s.is_cda) => match &s.effect {
            StaticEffect::Continuous { affected, mods } => Some((affected, mods.as_slice())),
            _ => None,
        },
        _ => None,
    })
}

/// Whether a static ability could give abilities to cards in `zone`, a zone other than the
/// battlefield. A cheap test before the game is copied (an effect for cards in graveyards
/// doesn't make it copy the game for a card in a hand).
fn grants_in_zone(g: &Game, zone: ZoneKind) -> bool {
    let in_zone = format!("InZone({zone:?})");
    let gives = |m: &Modification| {
        matches!(
            m,
            Modification::AddKeyword(_)
                | Modification::AddKeywordOwnCost(..)
                | Modification::AddAbility(_)
        )
    };
    let mut effects = continuous_effects(g);
    effects.any(|(to, mods)| mods.iter().any(gives) && format!("{to:?}").contains(&in_zone))
}

/// The generic mana a static ability giving `card` the keyword `kind` "with a cost equal to
/// its mana cost reduced by {N}" (`Modification::AddKeywordOwnCost`) reduces it by, if the
/// cost `given` the card has is that one. (Whether the ability applies to the card isn't
/// asked again: "each nonland card in your hand without foretell" no longer matches a card it
/// gave foretell.)
pub fn own_cost_reduction(
    g: &Game,
    card: ObjectId,
    kind: KeywordKind,
    given: &Cost,
) -> Option<u32> {
    let chars = &g.obj(card).chars;
    let given = format!("{given:?}");
    let is_it = |m: &Modification| match m {
        Modification::AddKeywordOwnCost(k, n) if k.kind == kind => {
            let cost = crate::layers::own_cost_keyword(k, *n, chars).cost?;
            (format!("{cost:?}") == given).then_some(*n)
        }
        _ => None,
    };
    continuous_effects(g).find_map(|(_, mods)| mods.iter().find_map(is_it))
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

/// `card`, if it's a prototype card, with its prototype's characteristics for its own. The
/// prototype ability functions where the card is cast from, so it's needed there (Yixlid
/// Jailer); a foretold card, face down, is turned face up as it's cast (CR 702.143a).
fn prototype_of(g: &Game, card: ObjectId) -> Option<CardDef> {
    let o = g.obj(card);
    let has_it = o.face_down || o.chars.has_keyword(KeywordKind::Prototype);
    crate::kw::prototype::card_as_prototyped(o.card.as_ref().filter(|_| has_it)?)
}

/// `card` as the card `def` where it is, on a copy of the game, all layers applied: with its
/// prototype's mana cost, power, toughness and colors, what counts while it's cast as a
/// prototyped spell (CR 719.3a, 719.3b).
fn as_prototyped(g: &Game, card: ObjectId, def: CardDef) -> Game {
    let mut h = g.clone();
    let x = &mut h.objects[card.0 as usize];
    // (A face-down card shows none of it where it is.)
    if !x.face_down {
        x.base = def.characteristics(x.face);
    }
    x.card = Some(Arc::new(def));
    h.dirty = true;
    h.recompute();
    h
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

/// The keyword of kind `k` that `card` has where it is only with the characteristics `opt`
/// casts it with (another face's, or its prototype's): the ability a spell cast that way with
/// it keeps on the stack (CR 400.7g: "If an effect grants a nonland card an ability that
/// allows it to be cast, that ability will continue to apply to the new object that card
/// became after it moved to the stack as a result of being cast this way."), so Skimming
/// Strike cast with Lier's flashback is exiled as flashback says.
pub fn keyword_as(g: &Game, card: ObjectId, opt: &CastOption, k: KeywordKind) -> Option<Keyword> {
    let kws = if opt.prototyped {
        let h = as_prototyped(g, card, prototype_of(g, card)?);
        h.obj(card).chars.keywords().cloned().collect()
    } else if opt.face != FaceState::Front {
        let h = as_face(g, card, opt.face);
        keywords_as(g, h.as_ref(), card, opt.face)
    } else {
        return None;
    };
    kws.into_iter().find(|x| x.kind == k)
}

/// Adds the ways to cast `card`, a prototype card, as a prototyped spell that aren't just that
/// (CR 719.3): those it would have with its prototype's characteristics (CR 719.3a), their
/// costs "equal to its mana cost" that one's. `out` holds the ways it has with its own.
fn extend_prototyped(g: &Game, p: PlayerId, card: ObjectId, out: &mut Vec<CastOption>) {
    let Some(prototype) = prototype_of(g, card) else {
        return;
    };
    let prototype_itself = CastMethod::Keyword(KeywordKind::Prototype);
    let combines = |o: &CastOption| {
        o.method != prototype_itself && !matches!(o.method, CastMethod::FaceDown(_))
    };
    // The game is copied only if there could be any.
    let chars = prototype.characteristics(FaceState::Front);
    if !out.iter().any(combines)
        && !may_have_granted_keywords(g, card)
        && crate::next_spell::cast_grant_keywords_as(g, p, card, &chars).is_empty()
    {
        return;
    }
    let h = as_prototyped(g, card, prototype);
    let ways = crate::kw::cast_options_as_it_is(&h, p, card).into_iter();
    out.extend(ways.filter(combines).map(|mut o| {
        if o.method == CastMethod::Normal && o.tag.is_none() {
            o.method = prototype_itself.clone();
            o.tag = Some(crate::kw::prototype::PROTOTYPE);
        } else {
            o.prototyped = true;
        }
        o
    }));
}

/// The ways the keywords of `card` offer to cast it as each face or half other than its
/// front that it could be cast as, or as a prototyped spell. `out` holds the ways the card's
/// own keywords offer: of those, none that would cast a split card as neither half (CR 709.3)
/// stays.
pub fn extend_cast_options(g: &Game, p: PlayerId, card: ObjectId, out: &mut Vec<CastOption>) {
    let faces = castable_faces(g, card);
    if faces.len() == 1 && faces[0] == FaceState::Front {
        extend_prototyped(g, p, card, out);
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

/// The ways `p` could cast `card` now as the ability of its keyword `k` that lets them cast "it"
/// resolves (madness, CR 702.35a; miracle, CR 702.94a), recorded as `tag`: as each of the spells
/// it could be ([`ways_to_cast`]), for what `cost` says that one costs.
pub fn ways_for_keyword(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    (k, tag): (KeywordKind, &'static str),
    cost: impl Fn(&CastOption) -> Option<Cost>,
) -> Vec<NamedWay> {
    let for_it = |mut way: CastOption| {
        let name = name_as(g, card, &way);
        // (Prototyped isn't an alternative cost, so it goes with the keyword's, CR 719.3.)
        way.prototyped = way.method == CastMethod::Keyword(KeywordKind::Prototype);
        way.alt_cost = cost(&way);
        way.method = CastMethod::Keyword(k);
        way.tag = Some(tag);
        (name, way)
    };
    let ways = ways_to_cast(g, p, card).into_iter().map(for_it);
    ways.filter(|(_, way)| g.can_begin_cast_checking(p, card, way, true))
        .collect()
}

/// The mana cost `card` has cast as `opt` has it (which face, whether prototyped), for a
/// keyword's cost that's "equal to its mana cost"; an unpayable cost if it has none
/// (CR 118.6).
pub fn mana_cost_as(g: &Game, card: ObjectId, opt: &CastOption) -> crate::mana::ManaCost {
    g.option_characteristics(card, opt)
        .mana_cost
        .unwrap_or_else(crate::cost_rules::unpayable)
}
