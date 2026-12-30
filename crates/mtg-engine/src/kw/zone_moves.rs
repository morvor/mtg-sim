//! Runtime support for the zone-move grammar (`oracle/patterns/zone_move_grammar.rs`):
//! "return a creature card at random from your graveyard to your hand" — the cards are
//! picked at random among those that match as the instruction is performed (CR 608.2c).

use super::{KeywordRegistration, KeywordRules};
use crate::eval::Ctx;
use crate::events::{Event, MoveCause};
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::oracle::patterns::zone_move_grammar::{
    ACTIVATED_ABILITIES_OF_EXILED, DEALT_DAMAGE_THIS_TURN, DISCARDED_BY_YOU_THIS_TURN,
    EVEN_MANA_VALUE, MILLED_THIS_TURN, ODD_MANA_VALUE, RANDOM_COUNT, RANDOM_PICK, RANDOM_POOL,
};
use crate::types::Entity;
use crate::types::ObjectId;

/// `Effect::Custom`: picks [`RANDOM_COUNT`] of the objects in [`RANDOM_POOL`] at random
/// (all of them if there are fewer) and stores them in [`RANDOM_PICK`].
pub const PICK_AT_RANDOM: &str = "zone move: pick at random";

pub struct ZoneMoves;

impl KeywordRules for ZoneMoves {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        if name != PICK_AT_RANDOM {
            return false;
        }
        use rand::seq::SliceRandom;
        let mut pool: Vec<Entity> = ctx.vars.get(&RANDOM_POOL).cloned().unwrap_or_default();
        let n = ctx.nums.get(&RANDOM_COUNT).copied().unwrap_or(0).max(0) as usize;
        let from = pool.clone();
        pool.shuffle(&mut g.rng);
        pool.truncate(n);
        let pool = g.picked_at_random(ctx.controller, &from, pool);
        ctx.vars.insert(RANDOM_PICK, pool);
        true
    }

    fn on_event(&self, g: &mut Game, ev: &Event) {
        if let Event::ZoneChange { new, cause, by, .. } = ev {
            match cause {
                MoveCause::Mill => g.history.milled.push(*new),
                MoveCause::Discard => {
                    if let Some(p) = by {
                        g.history.discarded.push((*p, *new));
                    }
                }
                _ => {}
            }
        }
    }

    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
        match name {
            DEALT_DAMAGE_THIS_TURN => Some(g.history.damage_sources.iter().any(|(s, _)| *s == id)),
            MILLED_THIS_TURN => Some(g.history.milled.contains(&id)),
            ODD_MANA_VALUE => Some(g.mana_value_of(id) % 2 == 1),
            EVEN_MANA_VALUE => Some(g.mana_value_of(id) % 2 == 0),
            // A card discarded into exile for madness and then put into a public zone
            // without being cast is still found (CR 702.35c, 400.7k).
            DISCARDED_BY_YOU_THIS_TURN => Some(g.history.discarded.iter().any(|(p, d)| {
                *p == ctx.controller
                    && (*d == id || crate::kw::madness::found_after_madness(g, *d) == Some(id))
            })),
            _ => None,
        }
    }

    /// "Has all activated abilities of all [kind] cards exiled with ~" (layer 6): the
    /// activated abilities of the cards the source's linked abilities exiled that are
    /// still in exile (CR 607.2a), including activated abilities of keywords.
    fn custom_modification(
        &self,
        g: &Game,
        name: &str,
        chars: &mut crate::object::Characteristics,
        ctx: &Ctx,
        _target: ObjectId,
    ) -> bool {
        let Some(kind) = name.strip_prefix(ACTIVATED_ABILITIES_OF_EXILED) else {
            return false;
        };
        let card_type = crate::types::CardType::from_word(kind);
        let mut gained = Vec::new();
        for e in g.eval_sel(&crate::ability::Sel::Linked, ctx) {
            let Entity::Object(c) = e else { continue };
            let o = g.obj(c);
            if !o.is_card() || !matches!(o.zone, crate::object::Zone::Exile) {
                continue;
            }
            let ok = kind.is_empty()
                || match card_type {
                    Some(t) => o.chars.card_types.contains(t),
                    None => o.chars.has_subtype(kind),
                };
            if !ok {
                continue;
            }
            for a in &o.chars.abilities {
                match &a.kind {
                    crate::ability::AbilityKind::Activated(_) => gained.push(a.clone()),
                    crate::ability::AbilityKind::Keyword(k) => gained.extend(
                        crate::keyword_impls::derived_abilities(k)
                            .into_iter()
                            .filter(|d| {
                                matches!(d.kind, crate::ability::AbilityKind::Activated(_))
                            }),
                    ),
                    _ => {}
                }
            }
        }
        chars.abilities.extend(gained);
        true
    }
}

inventory::submit! { KeywordRegistration(&ZoneMoves) }
