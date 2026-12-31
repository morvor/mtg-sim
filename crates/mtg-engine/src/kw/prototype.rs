//! CR 702.160 Prototype, and prototype cards (CR 719).
//!
//! "Prototype [mana cost] — [power]/[toughness]" gives the card alternative
//! characteristics: a player casting it may cast it as a prototyped spell
//! (`CastMethod::Keyword(Prototype)`, CR 719.3, 702.160a). That isn't casting it for an
//! alternative cost: the spell's mana cost is the prototype's (CR 719.3a).
//!
//! * While casting it, only the prototype's power, toughness and mana cost are evaluated
//!   (CR 719.3a): the characteristics a card would have as a spell cast this way
//!   ([`KeywordRules::spell_text_change`] with the "prototype" payment tag).
//! * The prototyped spell and the permanent it becomes have only those power, toughness
//!   and mana cost characteristics, and the colors of that mana cost (CR 719.3b). They're
//!   its copiable values: a copy of the spell or the permanent has them too (CR 719.2a,
//!   718.3c, 718.3d). Everything else is the card's (CR 719.5).
//! * Elsewhere, or when not cast prototyped, it has only its normal characteristics
//!   (CR 719.4): a new object after a zone change doesn't remember how it was cast.
//! * Casting it prototyped isn't an alternative cost, so it combines with one: an effect
//!   that lets its player cast it without paying its mana cost, or has them cast it
//!   (CR 608.2g), lets them cast it prototyped too, as does one that gives it escape,
//!   foretell or another way to be cast (`cast_faces.rs`).

use super::{KeywordRegistration, KeywordRules};
use crate::card::CardDef;
use crate::casting::CastOption;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::mana::ManaCost;
use crate::object::*;
use crate::types::*;
use smol_str::SmolStr;

/// The name recorded in `CastInfo::paid` for a spell cast as a prototyped spell.
pub const PROTOTYPE: &str = "prototype";

/// The prototype's mana cost, power and toughness ("Prototype {1}{B} — 1/1").
pub fn prototype_values(kw: &Keyword) -> Option<(ManaCost, i32, i32)> {
    let mana = kw.cost.as_ref()?.mana.clone()?;
    let (p, t) = kw.text.as_deref()?.split_once('/')?;
    Some((mana, p.trim().parse().ok()?, t.trim().parse().ok()?))
}

/// The values of the prototype of a card or object with the characteristics `chars`.
fn values_of(chars: &Characteristics) -> Option<(ManaCost, i32, i32)> {
    let mut prototypes = chars
        .keywords()
        .filter(|k| k.kind == KeywordKind::Prototype);
    prototypes.next().and_then(prototype_values)
}

/// Gives `chars` the prototype's alternative characteristics (CR 719.3b).
fn apply(chars: &mut Characteristics) {
    if let Some(values) = values_of(chars) {
        set(chars, values);
    }
}

/// [`apply`] to `chars`, those of the card `o` where an effect took its abilities ("Cards in
/// graveyards lose all abilities."), for casting it from there as a prototyped spell: it has
/// prototype as a spell (CR 601.2a, 702.160a), and the values are part of its copiable values
/// (CR 719.2a).
pub fn apply_if_lost(o: &GameObject, chars: &mut Characteristics) {
    if let (None, Some(values)) = (values_of(chars), values_of(&o.base)) {
        set(chars, values);
    }
}

fn set(chars: &mut Characteristics, (mana, p, t): (ManaCost, i32, i32)) {
    // Its color is determined by that mana cost (CR 105.2, 719.3b).
    if chars.color_indicator.is_none() {
        chars.colors = mana.colors();
    }
    chars.mana_cost = Some(mana);
    chars.power = Some(p);
    chars.toughness = Some(t);
}

/// The prototype card `card` with its prototype's mana cost, power and toughness for its own;
/// `None` if it isn't one.
pub fn card_as_prototyped(card: &CardDef) -> Option<CardDef> {
    values_of(&card.front().chars)?;
    let mut card = card.clone();
    apply(&mut card.faces[0].chars);
    Some(card)
}

/// Whether the object was cast as a prototyped spell: the spell, a copy of it, or the
/// permanent either became (CR 719.3b–719.3d).
pub fn is_prototyped(o: &GameObject) -> bool {
    match o.zone {
        Zone::Stack => paid(o.stack.as_deref().map(|s| &s.cast)),
        Zone::Battlefield => paid(o.cast.as_deref()),
        _ => false,
    }
}

fn paid(cast: Option<&CastInfo>) -> bool {
    cast.is_some_and(|c| c.paid.iter().any(|p| p == PROTOTYPE))
}

/// Layer 1: prototyped spells and permanents have the prototype's power, toughness, mana
/// cost and color as their own characteristics, part of the copiable values (CR 719.2a,
/// 719.3b). Called as characteristics are computed, before copy effects.
pub fn prototyped_characteristics(g: &mut Game, live: &[ObjectId]) {
    for id in live {
        let o = &g.objects[id.0 as usize];
        if o.face_down || !is_prototyped(o) {
            continue;
        }
        // A merged permanent has only its topmost component's characteristics (CR 731.2a):
        // the prototype's only if the prototyped card is the one on top
        // (`merge::new_component` keeps how it was cast).
        if let Some(top) = o.merged_with.first() {
            if !paid(g.obj(*top).cast.as_deref()) {
                continue;
            }
        }
        let mut c = std::mem::take(&mut g.objects[id.0 as usize].chars);
        apply(&mut c);
        g.objects[id.0 as usize].chars = c;
    }
}

/// Casting a card with the prototype `kw` as a prototyped spell (CR 719.3).
fn prototyped(kw: &Keyword) -> Option<CastOption> {
    prototype_values(kw)?;
    let mut opt = CastOption::normal(FaceState::Front);
    opt.method = CastMethod::Keyword(KeywordKind::Prototype);
    opt.tag = Some(PROTOTYPE);
    Some(opt)
}

pub struct Prototype;

impl KeywordRules for Prototype {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Prototype]
    }

    /// CR 719.3: cast it normally or as a prototyped spell, from any zone it could be
    /// cast from.
    fn cast_options(&self, g: &Game, p: PlayerId, card: ObjectId, kw: &Keyword) -> Vec<CastOption> {
        let Some(opt) = prototyped(kw) else {
            return vec![];
        };
        let o = g.obj(card);
        if o.zone != Zone::Hand(p) {
            // A permission to cast it looks at the characteristics it would have
            // (CR 601.3e, 719.3a). Casting it prototyped isn't an alternative cost, so a
            // permission to cast it without paying its mana cost counts (see below).
            let chars = crate::spell_preview::spell_characteristics(g, p, card, &opt);
            if !g.permitted_cards(p).contains(&card)
                || !g.permission_allows_with(p, card, &chars, false, true)
            {
                return vec![];
            }
        }
        // Casting it prototyped isn't an alternative cost: an effect letting its player
        // cast it without paying its mana cost applies to it too (CR 118.9, 719.3), as
        // the permission it's cast with (see `permissions.rs`).
        vec![opt]
    }

    /// An effect that has a player cast it (CR 608.2g) lets them cast it prototyped.
    fn cast_options_with_any_cost(
        &self,
        _g: &Game,
        _p: PlayerId,
        _card: ObjectId,
        kw: &Keyword,
    ) -> Vec<CastOption> {
        prototyped(kw).into_iter().collect()
    }

    /// CR 719.3a: the characteristics evaluated while casting it this way.
    fn spell_text_change(
        &self,
        _g: &Game,
        _spell: ObjectId,
        _kw: &Keyword,
        paid: &[SmolStr],
        chars: &mut Characteristics,
    ) {
        if paid.iter().any(|p| p == PROTOTYPE) {
            apply(chars);
        }
    }
}

inventory::submit! { KeywordRegistration(&Prototype) }
