//! "... and it wasn't cycled" (Abandoned Sarcophagus): a condition on a zone-change event
//! (a replacement's `ReplacementEvent::Where`) that the card is being cycled — discarded
//! to pay the cost of an ability of its own while that ability is being activated (its
//! cycling or typecycling cost, CR 702.29a, 702.29c, 702.29f). Parsed in
//! `oracle/patterns/cast_cycled_replacement.rs`.

use crate::eval::Ctx;
use crate::events::MoveCause;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};

/// `Condition::Custom`: the card the event moves is being discarded to pay its own
/// ability's cost (it's being cycled).
pub const CYCLED: &str = "event: the card is being cycled";

struct Cycled;

impl KeywordRules for Cycled {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn custom_condition(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        if name != CYCLED {
            return None;
        }
        let Some(ev) = &ctx.event else {
            return Some(false);
        };
        Some(
            ev.cause == Some(MoveCause::Discard)
                && ev.object.is_some()
                && ev.other == ev.object
                && g.special.casting > 0,
        )
    }
}

inventory::submit! { KeywordRegistration(&Cycled) }
