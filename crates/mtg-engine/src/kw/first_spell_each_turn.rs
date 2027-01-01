//! "The first [quality] spell you cast each turn has [keyword]" (Anhelo, the Painter's
//! casualty, CR 702.153a; also convoke, cascade, demonstrate, improvise) and "... costs
//! {N} less to cast" (Conduit of Ruin, CR 601.2f): a static ability affecting the spell
//! that is the first spell with that quality its controller cast this turn — not
//! necessarily the first spell they cast.
//!
//! The static ability's affected filter is `[quality] spell you control` and'ed with
//! [`FIRST_THIS_TURN`]: the other parts of that filter are the quality. Each ability has its
//! own, so a permanent with several of them (Serah Farron as a commander with Acolyte of
//! Bahamut's "the first Dragon spell you cast each turn costs {2} less to cast") counts the
//! spells of each quality separately (CR 113.2c). The filter checks the spells its
//! controller cast earlier this turn (a spell being cast isn't cast yet, CR 601.2i, and a
//! copy of a spell was never cast).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::types::*;

/// `Filter::Custom`: the spell is the first spell with the quality described by the other
/// parts of the [`Filter::And`] it's in that its controller cast this turn ([`is_first`]).
pub const FIRST_THIS_TURN: &str = "first spell each turn:first of its quality this turn";

pub(crate) fn is_marker(f: &Filter) -> bool {
    matches!(f, Filter::Custom(n) if n == FIRST_THIS_TURN)
}

/// The quality among the parts of a filter with [`FIRST_THIS_TURN`] (without the parts about
/// being a spell you control).
fn quality(parts: &[Filter]) -> Filter {
    Filter::and(
        parts
            .iter()
            .filter(|f| !is_marker(f) && !matches!(f, Filter::ControlledBy(_)))
            .map(without_spell)
            .collect(),
    )
}

/// The quality without "spell" (earlier spells may no longer be on the stack).
fn without_spell(f: &Filter) -> Filter {
    match f {
        Filter::Spell => Filter::Any,
        Filter::And(v) => Filter::and(v.iter().map(without_spell).collect()),
        other => other.clone(),
    }
}

/// Whether the spell (or a card that could be cast) `id` is the first its caster casts this
/// turn of the spells with the quality described by `parts`, the parts of the filter
/// [`FIRST_THIS_TURN`] is in.
pub(crate) fn is_first(g: &Game, id: ObjectId, parts: &[Filter], ctx: &Ctx) -> bool {
    let q = quality(parts);
    // (The spell's caster: "The first spell each player casts during each of their
    // turns".)
    let caster = match (g.obj(id).zone, ctx.iter_player) {
        (crate::object::Zone::Stack, _) => g.obj(id).controller,
        // The player whose ways of casting it are being determined.
        (_, Some(p)) | (crate::object::Zone::Hand(p), None) => p,
        _ => ctx.controller,
    };
    for (p, s) in &g.history.spells_cast {
        if *p != caster {
            continue;
        }
        if *s == id {
            return true;
        }
        if g.matches(*s, &q, ctx) {
            return false;
        }
    }
    // Not cast yet (being cast, or a card that could be cast), and no earlier spell of
    // that quality: it would be the first. A copy of a spell was never cast: it isn't.
    g.obj(id).kind != crate::object::ObjKind::SpellCopy
}

pub struct FirstSpellEachTurn;

impl KeywordRules for FirstSpellEachTurn {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    /// On its own, without other parts: "the first spell".
    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
        (name == FIRST_THIS_TURN).then(|| is_first(g, id, &[], ctx))
    }
}

inventory::submit! { KeywordRegistration(&FirstSpellEachTurn) }
