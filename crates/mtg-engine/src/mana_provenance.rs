//! What produced a mana (CR 106.3): the mana keeps what its source was as it made it.
//!
//! "Spend only mana produced by creatures" and "if mana from a Treasure was spent to cast it" ask
//! about something that has happened (CR 608.2i): a mana is from a creature if its source was one
//! as it made the mana, whatever has become of that object since. It may have been sacrificed for
//! the mana, turned face up as a land (Zoetic Cavern), or stopped being a creature (register
//! `mana-keeps-what-its-source-was`). A snow source is one as it makes the mana too
//! ([`Mana::snow`](crate::mana::Mana::snow), CR 107.4h).

use crate::ability::{Filter, ZoneKind};
use crate::eval::Ctx;
use crate::game::Game;
use crate::mana::Mana;
use crate::object::Zone;
use crate::types::*;
use serde::{Deserialize, Serialize};
use smallvec::SmallVec;
use std::sync::Arc;

/// What cards ask about the source of a mana, as it was when it made the mana. The mana of one
/// instruction shares it, so a pool is copied and compared as quickly as without it.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct SourceWas {
    /// It was a permanent ("mana from a creature": CR 109.2), one sacrificed for the mana
    /// included; not a card in a hand or a graveyard, or a spell.
    pub permanent: bool,
    pub card_types: CardTypeSet,
    pub supertypes: SupertypeSet,
    pub subtypes: SmallVec<[Subtype; 3]>,
    pub all_creature_types: bool,
}

impl SourceWas {
    /// What `id` is now, or was as it last existed (CR 113.7a, 608.2h).
    pub fn now(g: &Game, id: ObjectId) -> SourceWas {
        let o = g.obj(id);
        let c = &o.chars;
        SourceWas {
            permanent: o.zone == Zone::Battlefield || o.left_battlefield.is_some(),
            card_types: c.card_types,
            supertypes: c.supertypes,
            subtypes: c.subtypes.clone(),
            all_creature_types: c.all_creature_types,
        }
    }

    pub fn has_subtype(&self, s: &str) -> bool {
        let types = self.card_types;
        self.subtypes.iter().any(|x| x.as_str() == s)
            || (self.all_creature_types
                && (types.contains(CardType::Creature) || types.contains(CardType::Kindred))
                && is_creature_type(s))
    }

    /// Whether `f` describes the source `id` as it was; what isn't kept (who controls it, say) is
    /// as it is.
    fn matches(&self, g: &Game, id: ObjectId, f: &Filter, ctx: &Ctx) -> bool {
        match f {
            Filter::Any => true,
            Filter::And(v) => v.iter().all(|x| self.matches(g, id, x, ctx)),
            Filter::Or(v) => v.iter().any(|x| self.matches(g, id, x, ctx)),
            Filter::Not(x) => !self.matches(g, id, x, ctx),
            Filter::Type(t) => self.card_types.contains(*t),
            Filter::Supertype(s) => self.supertypes.contains(*s),
            Filter::Subtype(s) => self.has_subtype(s),
            Filter::Permanent | Filter::InZone(ZoneKind::Battlefield) => self.permanent,
            f => g.try_obj(id).is_some() && g.matches(id, f, ctx),
        }
    }
}

/// Where a mana came from: its source, and what that was then.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ManaFrom {
    pub source: ObjectId,
    pub was: Arc<SourceWas>,
}

impl Mana {
    /// Where it came from, if an object produced it.
    pub fn from(&self, g: &Game) -> Option<ManaFrom> {
        let source = self.source?;
        let was = match &self.source_was {
            Some(w) => w.clone(),
            None => {
                g.try_obj(source)?;
                Arc::new(SourceWas::now(g, source))
            }
        };
        Some(ManaFrom { source, was })
    }

    /// Whether its source was what `f` describes ("mana produced by creatures"), for `payer`.
    pub(crate) fn is_from(&self, g: &Game, payer: PlayerId, f: &Filter) -> bool {
        self.from(g).is_some_and(|m| {
            m.was
                .matches(g, m.source, f, &Ctx::new(Some(m.source), payer))
        })
    }
}
