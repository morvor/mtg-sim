//! Conditions of delayed triggered abilities about the objects they return (CR 603.4,
//! 603.7c): "At the beginning of the next end step, if you haven't cast the card, return
//! it to its owner's hand." is read as "if that card is still in exile" (see
//! `oracle/patterns/delayed_grammar_2.rs` and the interpretation
//! `delayed-if-not-played-means-still-exiled`).

use super::{KeywordRegistration, KeywordRules};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::Zone;

/// `Condition::Custom` prefix, followed by a variable number: one of the objects the
/// variable holds (followed to the card the creating ability moved, as the delayed
/// instruction finds it) is in exile.
pub const STILL_EXILED: &str = "still exiled:";

/// `Condition::Custom`: the ability's source is still on the battlefield as the same
/// object (CR 400.7): "at the beginning of the next end step if Shirei is still on the
/// battlefield" (Shirei, Shizo's Caretaker).
pub const SOURCE_STILL_ON_BATTLEFIELD: &str = "source still on the battlefield";

struct DelayedConditions;

impl KeywordRules for DelayedConditions {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_condition(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        if name == SOURCE_STILL_ON_BATTLEFIELD {
            // A phased-out permanent is treated as though it doesn't exist (CR 702.26b).
            return Some(ctx.source.is_some_and(|s| {
                g.is_live(s) && g.obj(s).zone == Zone::Battlefield && !g.obj(s).phased_out
            }));
        }
        let var: crate::ability::Var = name.strip_prefix(STILL_EXILED)?.parse().ok()?;
        let objs = ctx.vars.get(&var).cloned().unwrap_or_default();
        Some(objs.into_iter().any(|e| {
            let found = e.object().map(|o| g.all_found_after_move(o, ctx));
            let mut found = found.into_iter().flatten();
            found.any(|o| g.is_live(o) && g.obj(o).zone == Zone::Exile)
        }))
    }
}

inventory::submit! { KeywordRegistration(&DelayedConditions) }
